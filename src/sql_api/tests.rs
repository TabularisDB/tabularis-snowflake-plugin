use std::{net::TcpListener, thread, time::Duration};

use mockito::{Matcher, Server};
use serde_json::json;

use super::*;
use crate::connection::Token;

const TOKEN: &str = "secret-token";

fn config(base_url: String) -> Config {
    Config {
        base_url,
        token: Token::new(TOKEN),
        database: Some("ANALYTICS".into()),
        connect_timeout: Duration::from_secs(5),
        statement_timeout: Duration::from_secs(5),
    }
}

fn client(server: &Server) -> Client {
    Client::new(config(server.url())).unwrap()
}

#[test]
fn sends_the_statement_with_token_headers() {
    let mut server = Server::new();
    let mock = server
        .mock("POST", "/api/v2/statements")
        .match_header("authorization", "Bearer secret-token")
        .match_header(
            "x-snowflake-authorization-token-type",
            "PROGRAMMATIC_ACCESS_TOKEN",
        )
        .match_header("accept", "application/json")
        .match_body(Matcher::Json(json!({
            "statement": "SELECT 1",
            "timeout": 5,
            "database": "ANALYTICS"
        })))
        .with_status(200)
        .with_body(json!({"code": "090001", "data": [["1", null]]}).to_string())
        .create();

    let rows = client(&server).query("SELECT 1").unwrap();

    mock.assert();
    assert_eq!(rows, vec![vec![Some("1".to_owned()), None]]);
}

#[test]
fn omits_the_database_when_none_is_selected() {
    let mut server = Server::new();
    let mock = server
        .mock("POST", "/api/v2/statements")
        .match_body(Matcher::Json(
            json!({"statement": "SELECT 1", "timeout": 5}),
        ))
        .with_body(json!({"data": []}).to_string())
        .create();
    let mut config = config(server.url());
    config.database = None;

    assert!(Client::new(config)
        .unwrap()
        .query("SELECT 1")
        .unwrap()
        .is_empty());
    mock.assert();
}

#[test]
fn maps_snowflake_error_statuses() {
    let cases = [
        (
            401,
            json!({"code": "390303", "message": "Invalid OAuth access token."}),
            Error::Auth("Invalid OAuth access token.".into()),
        ),
        (
            403,
            json!({"message": "Forbidden"}),
            Error::Permission("Forbidden".into()),
        ),
        (
            422,
            json!({
                "code": "002003",
                "message": "Database 'ANALYTICS' does not exist or not authorized."
            }),
            Error::Statement {
                code: "002003".into(),
                message: "Database 'ANALYTICS' does not exist or not authorized.".into(),
            },
        ),
        (202, json!({"code": "333334"}), Error::Pending),
        (408, json!({"code": "000630"}), Error::Timeout),
        (
            503,
            json!({"message": "Service unavailable"}),
            Error::Http {
                status: 503,
                message: "Service unavailable".into(),
            },
        ),
    ];
    for (status, body, expected) in cases {
        let mut server = Server::new();
        server
            .mock("POST", "/api/v2/statements")
            .with_status(status)
            .with_body(body.to_string())
            .create();
        let error = client(&server).query("SELECT 1").unwrap_err();
        assert!(!error.to_string().contains(TOKEN));
        assert_eq!(error, expected, "status {status}");
    }
}

#[test]
fn falls_back_to_the_body_text_without_a_message() {
    let mut server = Server::new();
    server
        .mock("POST", "/api/v2/statements")
        .with_status(500)
        .with_body("upstream failure")
        .create();
    assert_eq!(
        client(&server).query("SELECT 1").unwrap_err(),
        Error::Http {
            status: 500,
            message: "upstream failure".into()
        }
    );
}

#[test]
fn unknown_accounts_and_html_pages_get_a_readable_message() {
    let mut server = Server::new();
    server
        .mock("POST", "/api/v2/statements")
        .with_status(404)
        .with_body("<!DOCTYPE html><title>File not Found</title>")
        .create();
    let error = client(&server).query("SELECT 1").unwrap_err();
    assert!(matches!(&error, Error::Config(message) if message.contains("account identifier")));

    let mut server = Server::new();
    server
        .mock("POST", "/api/v2/statements")
        .with_status(502)
        .with_body("<html>Bad gateway</html>")
        .create();
    assert_eq!(
        client(&server).query("SELECT 1").unwrap_err(),
        Error::Http {
            status: 502,
            message: "no details".into()
        }
    );
}

#[test]
fn rejects_unreadable_results() {
    for body in ["not json", r#"{"code":"090001"}"#, r#"{"data":[[1]]}"#] {
        let mut server = Server::new();
        server
            .mock("POST", "/api/v2/statements")
            .with_body(body)
            .create();
        assert!(
            matches!(
                client(&server).query("SELECT 1"),
                Err(Error::InvalidResponse(_))
            ),
            "body {body}"
        );
    }
}

#[test]
fn times_out_when_snowflake_does_not_answer() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    // Accept the connection and hold it open without answering.
    let holder = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        thread::sleep(Duration::from_secs(3));
        drop(stream);
    });
    let mut config = config(format!("http://{address}"));
    config.connect_timeout = Duration::from_millis(500);
    config.statement_timeout = Duration::from_millis(500);

    assert_eq!(
        Client::new(config).unwrap().query("SELECT 1").unwrap_err(),
        Error::Timeout
    );
    holder.join().unwrap();
}

#[test]
fn reports_unreachable_hosts() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let error = Client::new(config(format!("http://{address}")))
        .unwrap()
        .query("SELECT 1")
        .unwrap_err();
    assert!(matches!(error, Error::Network(_)), "{error:?}");
}
