use serde_json::{json, Value};

use crate::{
    connection::Config,
    error::Error,
    sql_api::{Client, Row},
};

const CONTEXT_QUERY: &str =
    "SELECT CURRENT_ROLE(), CURRENT_WAREHOUSE(), CURRENT_DATABASE(), CURRENT_SCHEMA()";

/// The execution context Snowflake resolved for a connection.
#[derive(Debug, PartialEq, Eq)]
pub struct Context {
    pub role: Option<String>,
    pub warehouse: Option<String>,
    pub database: Option<String>,
    pub schema: Option<String>,
}

/// Reads the role, warehouse, database and schema of a new session.
pub fn context(client: &Client) -> Result<Context, Error> {
    let rows = client.query(CONTEXT_QUERY)?;
    let Some([role, warehouse, database, schema]) = rows
        .into_iter()
        .next()
        .and_then(|row: Row| <[Option<String>; 4]>::try_from(row).ok())
    else {
        return Err(Error::InvalidResponse(
            "the connection check returned no context row".into(),
        ));
    };
    Ok(Context {
        role,
        warehouse,
        database,
        schema,
    })
}

/// `test_connection`: authenticates and resolves the session context.
pub fn test_connection(params: &Value) -> Result<Value, Error> {
    let client = Client::new(Config::from_params(params)?)?;
    context(&client)?;
    Ok(json!({"success": true}))
}

/// `ping`: the cheapest statement that proves the token still works.
pub fn ping(params: &Value) -> Result<Value, Error> {
    Client::new(Config::from_params(params)?)?.query("SELECT 1")?;
    Ok(Value::Null)
}

#[cfg(test)]
mod tests;
