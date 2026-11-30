use std::fmt;

/// Failure of a Snowflake request, phrased for the Tabularis connection dialog.
///
/// No variant ever carries the access token.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The saved connection is incomplete or invalid.
    Config(String),
    /// Snowflake rejected the access token (HTTP 401).
    Auth(String),
    /// Snowflake refused the request for the token's role (HTTP 403).
    Permission(String),
    /// Snowflake rejected the statement (HTTP 422), for example a missing grant.
    Statement { code: String, message: String },
    /// The statement was still running when Snowflake answered (HTTP 202).
    Pending,
    /// No answer within the connect or statement timeout.
    Timeout,
    /// The HTTPS request could not be sent.
    Network(String),
    /// Any other HTTP status.
    Http { status: u16, message: String },
    /// Snowflake answered with a body this driver cannot read.
    InvalidResponse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(message) => f.write_str(message),
            Self::Auth(message) => write!(
                f,
                "Snowflake rejected the access token: {message}. Check that the programmatic access token is valid and has not expired."
            ),
            Self::Permission(message) => write!(
                f,
                "Snowflake denied the request: {message}. Check the grants of the token's role."
            ),
            Self::Statement { code, message } => write!(f, "Snowflake error {code}: {message}"),
            Self::Pending => f.write_str("Snowflake did not finish the statement in time."),
            Self::Timeout => f.write_str("Timed out waiting for Snowflake."),
            Self::Network(message) => write!(f, "Could not reach Snowflake: {message}"),
            Self::Http { status, message } => {
                write!(f, "Snowflake returned HTTP {status}: {message}")
            }
            Self::InvalidResponse(message) => {
                write!(f, "Unexpected response from Snowflake: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}
