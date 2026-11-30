use std::{fmt, time::Duration};

use serde_json::Value;

use crate::error::Error;

const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_STATEMENT_TIMEOUT: Duration = Duration::from_secs(60);
const ACCOUNT_DOMAIN: &str = "snowflakecomputing.com";
/// Snowflake domains a host may already end with (global and China regions).
const ACCOUNT_DOMAINS: [&str; 2] = [ACCOUNT_DOMAIN, "snowflakecomputing.cn"];

/// A secret that never appears in `Debug` output or error messages.
pub struct Token(String);

impl Token {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

/// Everything needed to call the Snowflake SQL API for one saved connection.
#[derive(Debug)]
pub struct Config {
    /// `https://<account>.snowflakecomputing.com`, without a trailing slash.
    pub base_url: String,
    /// Programmatic access token.
    pub token: Token,
    /// Database to run statements in. `None` keeps the user's default.
    pub database: Option<String>,
    pub connect_timeout: Duration,
    pub statement_timeout: Duration,
}

impl Config {
    /// Reads the `ConnectionParams` object Tabularis sends with each request.
    pub fn from_params(params: &Value) -> Result<Self, Error> {
        let base_url = account_url(params["host"].as_str().unwrap_or_default())?;
        let token = params["password"]
            .as_str()
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| Error::Config("Enter a Snowflake programmatic access token.".into()))?;
        let connect_timeout = params["connect_timeout_secs"]
            .as_u64()
            .filter(|secs| *secs > 0)
            .map_or(DEFAULT_CONNECT_TIMEOUT, Duration::from_secs);
        Ok(Self {
            base_url,
            token: Token::new(token),
            database: database(&params["database"]),
            connect_timeout,
            statement_timeout: DEFAULT_STATEMENT_TIMEOUT,
        })
    }
}

/// Turns an account identifier (`myorg-myaccount`, or a legacy locator such as
/// `xy12345.eu-central-1`), an account host or an `https://` URL into the base
/// URL of the SQL API.
pub fn account_url(input: &str) -> Result<String, Error> {
    let input = input.trim();
    if input.is_empty() {
        return Err(Error::Config(
            "Enter the Snowflake account identifier, for example myorg-myaccount.".into(),
        ));
    }
    let lower = input.to_ascii_lowercase();
    if lower.starts_with("http://") {
        return Err(Error::Config(
            "Use an https:// account URL: the access token must not be sent unencrypted.".into(),
        ));
    }
    let host = lower.strip_prefix("https://").unwrap_or(&lower);
    let host = host.trim_end_matches('/');
    let valid = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if !valid {
        return Err(Error::Config(format!(
            "\"{input}\" is not a Snowflake account identifier or host."
        )));
    }
    let has_domain = ACCOUNT_DOMAINS.iter().any(|domain| {
        host.strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
    });
    if has_domain {
        Ok(format!("https://{host}"))
    } else {
        Ok(format!("https://{host}.{ACCOUNT_DOMAIN}"))
    }
}

/// The host sends one database name, or a list for drivers without schemas.
fn database(value: &Value) -> Option<String> {
    let name = match value {
        Value::String(name) => name.as_str(),
        Value::Array(names) if names.len() == 1 => names[0].as_str()?,
        _ => return None,
    };
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests;
