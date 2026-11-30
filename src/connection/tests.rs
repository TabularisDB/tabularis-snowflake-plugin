use serde_json::json;

use super::*;

#[test]
fn account_identifiers_become_sql_api_urls() {
    for (input, expected) in [
        (
            "myorg-myaccount",
            "https://myorg-myaccount.snowflakecomputing.com",
        ),
        (
            " MyOrg-MyAccount ",
            "https://myorg-myaccount.snowflakecomputing.com",
        ),
        (
            "xy12345.eu-central-1",
            "https://xy12345.eu-central-1.snowflakecomputing.com",
        ),
        (
            "myorg-myaccount.snowflakecomputing.com",
            "https://myorg-myaccount.snowflakecomputing.com",
        ),
        (
            "https://myorg-myaccount.snowflakecomputing.com/",
            "https://myorg-myaccount.snowflakecomputing.com",
        ),
        (
            "xy12345.cn-north-1.snowflakecomputing.cn",
            "https://xy12345.cn-north-1.snowflakecomputing.cn",
        ),
        (
            "myorg-myaccount.privatelink.snowflakecomputing.com",
            "https://myorg-myaccount.privatelink.snowflakecomputing.com",
        ),
    ] {
        assert_eq!(account_url(input).unwrap(), expected, "input {input:?}");
    }
}

#[test]
fn rejects_missing_plaintext_and_malformed_accounts() {
    for input in [
        "",
        "   ",
        "http://myorg-myaccount.snowflakecomputing.com",
        "https://",
        "myorg myaccount",
        "user@myorg-myaccount",
        "myorg-myaccount.snowflakecomputing.com/path",
        "myorg-myaccount:443",
    ] {
        assert!(
            matches!(account_url(input), Err(Error::Config(_))),
            "input {input:?}"
        );
    }
}

#[test]
fn reads_connection_params() {
    let config = Config::from_params(&json!({
        "driver": "snowflake",
        "host": "myorg-myaccount",
        "password": " secret-token ",
        "database": "ANALYTICS",
        "connect_timeout_secs": 5
    }))
    .unwrap();
    assert_eq!(
        config.base_url,
        "https://myorg-myaccount.snowflakecomputing.com"
    );
    assert_eq!(config.token.expose(), "secret-token");
    assert_eq!(config.database.as_deref(), Some("ANALYTICS"));
    assert_eq!(config.connect_timeout, Duration::from_secs(5));
}

#[test]
fn database_is_optional_and_accepts_a_single_selection() {
    for (database, expected) in [
        (json!(null), None),
        (json!(""), None),
        (json!(["SALES"]), Some("SALES")),
        (json!(["SALES", "HR"]), None),
    ] {
        let config = Config::from_params(&json!({
            "host": "myorg-myaccount",
            "password": "token",
            "database": database
        }))
        .unwrap();
        assert_eq!(config.database.as_deref(), expected);
        assert_eq!(config.connect_timeout, DEFAULT_CONNECT_TIMEOUT);
    }
}

#[test]
fn requires_a_token() {
    for password in [json!(null), json!(""), json!("  ")] {
        let error = Config::from_params(&json!({"host": "myorg-myaccount", "password": password}))
            .unwrap_err();
        assert!(matches!(error, Error::Config(_)));
    }
}

#[test]
fn debug_output_redacts_the_token() {
    let config =
        Config::from_params(&json!({"host": "myorg-myaccount", "password": "secret-token"}))
            .unwrap();
    let debug = format!("{config:?}");
    assert!(!debug.contains("secret-token"));
    assert!(debug.contains("<redacted>"));
}
