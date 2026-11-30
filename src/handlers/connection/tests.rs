use std::time::Duration;

use mockito::{Matcher, Server};
use serde_json::json;

use super::*;
use crate::connection::Token;

fn client(server: &Server) -> Client {
    Client::new(Config {
        base_url: server.url(),
        token: Token::new("token"),
        database: None,
        connect_timeout: Duration::from_secs(5),
        statement_timeout: Duration::from_secs(5),
    })
    .unwrap()
}

#[test]
fn reads_the_session_context() {
    let mut server = Server::new();
    server
        .mock("POST", "/api/v2/statements")
        .match_body(Matcher::PartialJson(json!({"statement": CONTEXT_QUERY})))
        .with_body(json!({"data": [["ANALYST", "COMPUTE_WH", "ANALYTICS", null]]}).to_string())
        .create();

    assert_eq!(
        context(&client(&server)).unwrap(),
        Context {
            role: Some("ANALYST".into()),
            warehouse: Some("COMPUTE_WH".into()),
            database: Some("ANALYTICS".into()),
            schema: None,
        }
    );
}

#[test]
fn rejects_a_missing_context_row() {
    for data in [json!([]), json!([["ANALYST"]])] {
        let mut server = Server::new();
        server
            .mock("POST", "/api/v2/statements")
            .with_body(json!({"data": data}).to_string())
            .create();
        assert!(matches!(
            context(&client(&server)),
            Err(Error::InvalidResponse(_))
        ));
    }
}

#[test]
fn test_connection_validates_params_before_any_request() {
    let error = test_connection(&json!({"host": "", "password": "token"})).unwrap_err();
    assert!(matches!(error, Error::Config(_)));
}

/// Opt-in check against a real account:
/// `SNOWFLAKE_ACCOUNT=myorg-myaccount SNOWFLAKE_PAT=... cargo test -- --ignored`
/// (optionally `SNOWFLAKE_DATABASE`). Prints the resolved session context.
#[test]
#[ignore = "needs a Snowflake account and a programmatic access token"]
fn live_connection_context() {
    let params = json!({
        "host": std::env::var("SNOWFLAKE_ACCOUNT").expect("SNOWFLAKE_ACCOUNT"),
        "password": std::env::var("SNOWFLAKE_PAT").expect("SNOWFLAKE_PAT"),
        "database": std::env::var("SNOWFLAKE_DATABASE").ok(),
    });
    assert_eq!(test_connection(&params).unwrap(), json!({"success": true}));
    ping(&params).unwrap();
    let client = Client::new(Config::from_params(&params).unwrap()).unwrap();
    println!("{:?}", context(&client).unwrap());
}
