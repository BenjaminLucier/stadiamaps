//! Error types.

use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{CONTENT_TYPE, HeaderMap, RETRY_AFTER};
use serde_json::Value;

/// A `Result` alias using this crate's [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong when calling the Stadia Maps API.
///
/// No variant holds the API key or the request's query string, so errors are safe to log.
///
/// ```
/// # fn handle(err: stadiamaps::Error) {
/// match err {
///     stadiamaps::Error::Api { status, message, .. } => eprintln!("{status}: {message:?}"),
///     other => eprintln!("{other}"),
/// }
/// # }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The request couldn't be sent or the response couldn't be read (connection failure, timeout,
    /// TLS error, ...).
    #[error("request to {endpoint} failed")]
    #[non_exhaustive]
    Http {
        /// The path of the endpoint, such as `geocoding/v1/search`.
        endpoint: &'static str,
        /// The underlying error, with its URL removed.
        #[source]
        source: reqwest::Error,
    },

    /// Stadia Maps returned an error: a non-2xx status, or a geocoding response that lists errors.
    #[error(
        "Stadia Maps API error from {endpoint} (HTTP {status}): {}",
        message.as_deref().unwrap_or("no error details")
    )]
    #[non_exhaustive]
    Api {
        /// The path of the endpoint, such as `geocoding/v1/search`.
        endpoint: &'static str,
        /// The HTTP status code.
        status: u16,
        /// What the API said went wrong, if the body had a message. A plain-text body is its own
        /// message, cut to 200 characters.
        message: Option<String>,
        /// The `Retry-After` header, if present and given in seconds.
        retry_after: Option<Duration>,
    },

    /// The response body didn't have the expected shape.
    #[error("failed to decode the response from {endpoint}")]
    #[non_exhaustive]
    Decode {
        /// The path of the endpoint, such as `geocoding/v1/search`.
        endpoint: &'static str,
        /// The underlying deserialization error.
        #[source]
        source: serde_json::Error,
    },

    /// The input was rejected before anything was sent, for example an invalid base URL.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// A test double was asked for a method it doesn't implement. [`Client`](crate::Client) never
    /// returns this.
    #[error("{0} is not implemented by this type")]
    Unimplemented(&'static str),
}

impl Error {
    /// The HTTP status code, if the API answered.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// `true` for HTTP 429: too many requests, or the account is out of credits.
    pub fn is_rate_limited(&self) -> bool {
        self.status() == Some(429)
    }

    /// `true` for HTTP 401 (missing or invalid API key) or 403 (not included in the plan).
    pub fn is_unauthorized(&self) -> bool {
        matches!(self.status(), Some(401 | 403))
    }

    /// How long to wait before retrying, from the `Retry-After` header.
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Api { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    pub(crate) fn http(endpoint: &'static str, source: reqwest::Error) -> Self {
        // reqwest puts the whole URL in its message, and with it what the user searched for.
        Self::Http {
            endpoint,
            source: source.without_url(),
        }
    }

    pub(crate) fn api(
        endpoint: &'static str,
        status: StatusCode,
        headers: &HeaderMap,
        body: &[u8],
    ) -> Self {
        Self::Api {
            endpoint,
            status: status.as_u16(),
            message: match serde_json::from_slice(body) {
                Ok(body) => message(&body),
                Err(_) => plain_text(headers, body),
            },
            retry_after: headers
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok()?.trim().parse().ok())
                .map(Duration::from_secs),
        }
    }
}

/// Finds the message in an error body. Each API has its own shape: `error` (authentication and
/// Valhalla), `geocoding.errors` (geocoding v1), `geocoding.error` (v2) and `message` (OSRM).
fn message(body: &Value) -> Option<String> {
    if let Some(errors) = body["geocoding"]["errors"].as_array() {
        let errors: Vec<_> = errors.iter().filter_map(Value::as_str).collect();
        if !errors.is_empty() {
            return Some(errors.join(", "));
        }
    }
    [
        &body["error"],
        &body["geocoding"]["error"],
        &body["message"],
    ]
    .into_iter()
    .find_map(|value| value.as_str().map(str::to_owned))
}

/// The start of a plain-text body, such as a proxy's `error code: 1015`. Other types, such as an
/// HTML error page, say nothing useful in their first characters.
fn plain_text(headers: &HeaderMap, body: &[u8]) -> Option<String> {
    const MAX_CHARS: usize = 200;
    let content_type = headers.get(CONTENT_TYPE)?.to_str().ok()?;
    let essence = content_type.split(';').next()?.trim();
    if !essence.eq_ignore_ascii_case("text/plain") {
        return None;
    }
    let text = String::from_utf8_lossy(body);
    let text = text.trim();
    match text.char_indices().nth(MAX_CHARS) {
        Some((end, _)) => Some(format!("{}…", &text[..end])),
        None => (!text.is_empty()).then(|| text.to_owned()),
    }
}

/// The default body of the API traits' methods. Takes the request only so that it counts as used.
pub(crate) fn unimplemented<T, R: ?Sized>(
    method: &'static str,
    _request: &R,
) -> std::future::Ready<Result<T>> {
    std::future::ready(Err(Error::Unimplemented(method)))
}
