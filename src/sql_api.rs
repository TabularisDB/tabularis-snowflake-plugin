//! Minimal client for the Snowflake SQL API (`/api/v2/statements`).

use reqwest::{blocking, StatusCode};
use serde_json::{json, Value};

use crate::{connection::Config, error::Error};

const STATEMENTS_PATH: &str = "/api/v2/statements";
const TOKEN_TYPE_HEADER: &str = "X-Snowflake-Authorization-Token-Type";
const TOKEN_TYPE: &str = "PROGRAMMATIC_ACCESS_TOKEN";
const MAX_ERROR_BODY: usize = 300;

/// One row of a result set. The SQL API returns every value as a string or null.
pub type Row = Vec<Option<String>>;

pub struct Client {
    http: blocking::Client,
    config: Config,
}

impl Client {
    pub fn new(config: Config) -> Result<Self, Error> {
        // reqwest is built without a default crypto provider; use ring like the
        // other Tabularis drivers. Installing twice is harmless.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let http = blocking::Client::builder()
            .connect_timeout(config.connect_timeout)
            .timeout(config.connect_timeout + config.statement_timeout)
            .user_agent(concat!(
                "tabularis-snowflake-plugin/",
                env!("CARGO_PKG_VERSION")
            ))
            .build()
            .map_err(|error| Error::Network(describe(&error)))?;
        Ok(Self { http, config })
    }

    /// Runs one statement and returns the rows of its first result partition.
    pub fn query(&self, statement: &str) -> Result<Vec<Row>, Error> {
        let mut body = json!({
            "statement": statement,
            "timeout": self.config.statement_timeout.as_secs(),
        });
        if let Some(database) = &self.config.database {
            body["database"] = json!(database);
        }
        let response = self
            .http
            .post(format!("{}{STATEMENTS_PATH}", self.config.base_url))
            .bearer_auth(self.config.token.expose())
            .header(TOKEN_TYPE_HEADER, TOKEN_TYPE)
            .header(reqwest::header::ACCEPT, "application/json")
            .json(&body)
            .send()
            .map_err(|error| request_error(&error))?;
        let status = response.status();
        let text = response.text().map_err(|error| request_error(&error))?;
        let payload: Option<Value> = serde_json::from_str(&text).ok();
        match status {
            StatusCode::OK => rows(payload),
            StatusCode::ACCEPTED => Err(Error::Pending),
            StatusCode::REQUEST_TIMEOUT => Err(Error::Timeout),
            StatusCode::NOT_FOUND => Err(Error::Config(format!(
                "No Snowflake account answers at {}. Check the account identifier.",
                self.config.base_url
            ))),
            StatusCode::UNAUTHORIZED => Err(Error::Auth(message(payload.as_ref(), &text))),
            StatusCode::FORBIDDEN => Err(Error::Permission(message(payload.as_ref(), &text))),
            StatusCode::UNPROCESSABLE_ENTITY => Err(Error::Statement {
                code: payload
                    .as_ref()
                    .and_then(|payload| payload["code"].as_str())
                    .unwrap_or("unknown")
                    .to_owned(),
                message: message(payload.as_ref(), &text),
            }),
            status => Err(Error::Http {
                status: status.as_u16(),
                message: message(payload.as_ref(), &text),
            }),
        }
    }
}

fn rows(payload: Option<Value>) -> Result<Vec<Row>, Error> {
    let payload = payload.ok_or_else(|| Error::InvalidResponse("the body is not JSON".into()))?;
    let Some(data) = payload["data"].as_array() else {
        return Err(Error::InvalidResponse("the result has no data".into()));
    };
    data.iter()
        .map(|row| {
            row.as_array()
                .ok_or_else(|| Error::InvalidResponse("a row is not an array".into()))?
                .iter()
                .map(|value| match value {
                    Value::Null => Ok(None),
                    Value::String(value) => Ok(Some(value.clone())),
                    _ => Err(Error::InvalidResponse("a value is not a string".into())),
                })
                .collect()
        })
        .collect()
}

/// Snowflake's own error message, or the start of a plain-text body when it
/// sent none. HTML error pages are not shown.
fn message(payload: Option<&Value>, text: &str) -> String {
    if let Some(message) = payload.and_then(|payload| payload["message"].as_str()) {
        return message.trim().to_owned();
    }
    let text = text.trim();
    if text.is_empty() || text.starts_with('<') {
        return "no details".into();
    }
    text.chars().take(MAX_ERROR_BODY).collect()
}

fn request_error(error: &reqwest::Error) -> Error {
    if error.is_timeout() {
        Error::Timeout
    } else {
        Error::Network(describe(error))
    }
}

/// reqwest's top-level message is generic; append the underlying causes.
fn describe(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

#[cfg(test)]
mod tests;
