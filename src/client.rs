//! The API client and its builder.

use std::fmt;
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::{RequestBuilder, Url};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::query::Query;

/// The default API base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.stadiamaps.com";

/// The base URL that keeps traffic within the EU, for [`ClientBuilder::base_url`].
pub const EU_BASE_URL: &str = "https://api-eu.stadiamaps.com";

const USER_AGENT: &str = concat!("stadiamaps-rs/", env!("CARGO_PKG_VERSION"));

/// A Stadia Maps API client.
///
/// It is cheap to clone and can be shared across tasks. The endpoints are methods of the API
/// traits, which have to be in scope.
///
/// The API key is sent in the `Authorization` header, never in the URL, and doesn't appear in
/// `Debug` output.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: Url,
    authorization: HeaderValue,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &without_credentials(&self.base_url))
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Builds a client with default settings. Shorthand for `Client::builder(api_key).build()`.
    ///
    /// # Errors
    ///
    /// As for [`ClientBuilder::build`].
    pub fn new(api_key: impl Into<SecretString>) -> Result<Self> {
        Self::builder(api_key).build()
    }

    /// Starts building a client.
    ///
    /// ```
    /// # fn run() -> stadiamaps::Result<()> {
    /// let client = stadiamaps::Client::builder("api-key")
    ///     .base_url(stadiamaps::EU_BASE_URL)
    ///     .timeout(std::time::Duration::from_secs(10))
    ///     .build()?;
    /// # Ok(()) }
    /// ```
    pub fn builder(api_key: impl Into<SecretString>) -> ClientBuilder {
        ClientBuilder {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: None,
        }
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        endpoint: &'static str,
        query: &Query,
    ) -> Result<T> {
        let mut url = self.url(endpoint);
        url.query_pairs_mut().extend_pairs(query.pairs());
        self.send(endpoint, self.http.get(url)).await
    }

    pub(crate) async fn post<T: DeserializeOwned>(
        &self,
        endpoint: &'static str,
        body: &(impl Serialize + Sync + ?Sized),
    ) -> Result<T> {
        let request = self.http.post(self.url(endpoint)).json(body);
        self.send(endpoint, request).await
    }

    fn url(&self, endpoint: &'static str) -> Url {
        let mut url = self.base_url.clone();
        url.set_path(&format!("{}{endpoint}", self.base_url.path()));
        url
    }

    async fn send<T: DeserializeOwned>(
        &self,
        endpoint: &'static str,
        request: RequestBuilder,
    ) -> Result<T> {
        let response = request
            .header(AUTHORIZATION, self.authorization.clone())
            .send()
            .await
            .map_err(|source| Error::http(endpoint, source))?;
        let status = response.status();
        let headers = response.headers().clone();
        let body = response
            .bytes()
            .await
            .map_err(|source| Error::http(endpoint, source))?;
        if !status.is_success() {
            return Err(Error::api(endpoint, status, &headers, &body));
        }
        serde_json::from_slice(&body).map_err(|source| Error::Decode { endpoint, source })
    }
}

/// Configures and builds a [`Client`]. Created by [`Client::builder`].
#[must_use]
pub struct ClientBuilder {
    api_key: SecretString,
    base_url: String,
    timeout: Option<Duration>,
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let base_url = parse_base_url(&self.base_url)
            .map_or_else(|_| "[invalid]".to_owned(), |url| without_credentials(&url));
        f.debug_struct("ClientBuilder")
            .field("api_key", &self.api_key)
            .field("base_url", &base_url)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl ClientBuilder {
    /// Overrides the API base URL (default [`DEFAULT_BASE_URL`]): [`EU_BASE_URL`], a proxy or a
    /// mock server.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Sets a timeout for each request, covering connecting, sending the request and reading the
    /// whole response body. No timeout is set by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Builds the client.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if the API key is empty or can't be sent in a header, if the base
    /// URL isn't an http(s) URL, or if the HTTP client can't be built.
    pub fn build(self) -> Result<Client> {
        let api_key = self.api_key.expose_secret();
        if api_key.is_empty() {
            return Err(Error::InvalidInput("the API key is empty".into()));
        }
        let mut authorization = HeaderValue::from_str(&format!("Stadia-Auth {api_key}"))
            .map_err(|_| Error::InvalidInput("the API key has invalid characters".into()))?;
        authorization.set_sensitive(true);

        let mut http = reqwest::Client::builder().user_agent(USER_AGENT);
        if let Some(timeout) = self.timeout {
            http = http.timeout(timeout);
        }
        Ok(Client {
            http: http
                .build()
                .map_err(|e| Error::InvalidInput(format!("can't build the HTTP client: {e}")))?,
            base_url: parse_base_url(&self.base_url)?,
            authorization,
        })
    }
}

/// Parses a base URL, dropping any query and making sure the path ends with a slash.
fn parse_base_url(raw: &str) -> Result<Url> {
    let mut url =
        Url::parse(raw).map_err(|e| Error::InvalidInput(format!("invalid base URL: {e}")))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::InvalidInput("the base URL must be http(s)".into()));
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    url.set_query(None);
    url.set_fragment(None);
    Ok(url)
}

/// The URL without the username and password that one for a proxy can hold.
fn without_credentials(url: &Url) -> String {
    let mut url = url.clone();
    // These only fail for a URL that can't have credentials.
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.into()
}
