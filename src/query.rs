//! Query parameters, for a URL or for one entry of a bulk request.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::models::Coordinate;

/// Named parameters in the order they were set.
#[derive(Debug, Default)]
pub(crate) struct Query(Map<String, Value>);

impl Query {
    /// Sets a parameter, unless the value is `None` or an empty list.
    pub(crate) fn set(&mut self, name: &str, value: impl Into<Value>) -> &mut Self {
        let value = value.into();
        if !value.is_null() && value.as_array().is_none_or(|items| !items.is_empty()) {
            self.0.insert(name.to_owned(), value);
        }
        self
    }

    /// Sets `{prefix}lat` and `{prefix}{lon}`.
    pub(crate) fn set_point(&mut self, prefix: &str, lon: &str, point: &Coordinate) -> &mut Self {
        self.set(&format!("{prefix}lat"), point.lat)
            .set(&format!("{prefix}{lon}"), point.lon)
    }

    /// The parameters as URL pairs, with lists joined by commas.
    pub(crate) fn pairs(&self) -> impl Iterator<Item = (&str, String)> {
        self.0.iter().map(|(name, value)| {
            let value = match value {
                Value::Array(items) => items.iter().map(plain).collect::<Vec<_>>().join(","),
                value => plain(value),
            };
            (name.as_str(), value)
        })
    }
}

impl Serialize for Query {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        // `2`, not `2.0`: geocoding v2 only takes whole numbers as a radius.
        Value::Number(number) if number.is_f64() => number.as_f64().unwrap_or_default().to_string(),
        value => value.to_string(),
    }
}
