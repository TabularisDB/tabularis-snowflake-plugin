<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/TabularisDB/tabularis/main/.github/assets/banner-dark.png" />
    <img src="https://raw.githubusercontent.com/TabularisDB/tabularis/main/.github/assets/banner-light.png" alt="Tabularis" width="600" />
  </picture>
  <br/>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/snowflake-banner-dark.svg" />
    <img src="./assets/snowflake-banner-light.svg" alt="Snowflake driver" width="600" />
  </picture>
</div>

# tabularis-snowflake-plugin

<p align="center">
  <a href="https://github.com/TabularisDB/tabularis-snowflake-plugin/actions/workflows/ci.yml"><img src="https://github.com/TabularisDB/tabularis-snowflake-plugin/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
</p>

A [Snowflake](https://www.snowflake.com/) database driver in development for
[Tabularis](https://github.com/TabularisDB/tabularis), the open-source database client.

> **Development status:** The driver can test a connection with a programmatic
> access token. Browsing and query execution are planned. See the
> [implementation plan](docs/IMPLEMENTATION_PLAN.md) and
> [feature request](https://github.com/TabularisDB/tabularis/issues/1018).

## Table of Contents

- [Features](#features)
- [Connection Configuration](#connection-configuration)
- [Snowflake Data Types](#snowflake-data-types)
- [Installation](#installation)
- [How It Works](#how-it-works)
- [Supported Operations](#supported-operations)
- [Building from Source](#building-from-source)
- [Development](#development)
- [Changelog](#changelog)
- [Maintainers](#maintainers)
- [License](#license)

## Features

The scaffold can be built and exercised locally without a Snowflake account.
The first release targets three workflows:

- Test a connection with a documented authentication method and execution context.
- Browse the databases, schemas, tables, columns and views visible to the selected role.
- Run SQL in the editor and notebooks, fetch all result partitions and cancel a running statement.

## Connection Configuration

The driver calls the [Snowflake SQL API](https://docs.snowflake.com/en/developer-guide/sql-api)
over HTTPS and authenticates with a
[programmatic access token](https://docs.snowflake.com/en/user-guide/programmatic-access-tokens)
(PAT). OAuth and key-pair authentication are planned.

| Field | Value |
| --- | --- |
| Account identifier | `myorg-myaccount`, a legacy locator such as `xy12345.eu-central-1`, or the full `https://….snowflakecomputing.com` URL |
| Programmatic access token | The token secret. Tabularis stores it in the OS keychain. |
| Database (optional) | Database for new sessions. Leave it empty to use the user's default. |

Port and username are not used. Statements run with the role the token is
restricted to, or the user's default role, and the user's default warehouse.
Per-connection role, warehouse and schema fields are planned.

### Creating a token

1. By default, the user must be subject to a
   [network policy](https://docs.snowflake.com/en/user-guide/network-policies)
   to generate or use a PAT. An administrator can relax this with an
   [authentication policy](https://docs.snowflake.com/en/user-guide/programmatic-access-tokens#label-pat-prerequisites-authentication).
2. Generate the token, optionally restricted to a role:

   ```sql
   ALTER USER my_user ADD PROGRAMMATIC ACCESS TOKEN tabularis
     ROLE_RESTRICTION = 'ANALYST'
     DAYS_TO_EXPIRY = 30;
   ```

3. Copy the `token_secret` value from the result. Snowflake shows it only once.

The role needs `USAGE` on the database you enter. Test Connection reads
`CURRENT_ROLE()`, `CURRENT_WAREHOUSE()`, `CURRENT_DATABASE()` and
`CURRENT_SCHEMA()`, which needs no running warehouse.

## Snowflake Data Types

Type support is planned alongside query execution. Test fixtures will cover
exact numbers up to 38 digits, binary values, dates and timestamps, SQL NULL
and nested VARIANT, OBJECT and ARRAY values.

## Installation

There is no published release yet. To try the protocol scaffold locally, follow
[Building from Source](#building-from-source). The release workflow targets Linux
and macOS on x64 and ARM64, and Windows on x64. Each ZIP contains the executable
and its `.tabularium` manifest.

## How It Works

Tabularis starts the standalone Rust executable and sends one JSON-RPC 2.0
message per line over stdin. The driver writes responses to stdout and uses
the request ID to identify each reply. The
[plugin guide](https://github.com/TabularisDB/tabularis/blob/main/plugins/PLUGIN_GUIDE.md)
defines the host contract.

## Supported Operations

| Method | Current behavior |
| --- | --- |
| `initialize`, `shutdown` | Acknowledge the request with a null result. |
| `test_connection` | Authenticate with the token and read the session's role, warehouse, database and schema. Returns `{ "success": true }`. |
| `ping` | Run `SELECT 1` with the token. |
| Errors | Return `-32000` with a readable message: invalid or expired token, missing grants, unknown account, timeout. The token never appears in messages. |
| Other methods, including `execute_query` | Return JSON-RPC error `-32601` (method not found). |

## Building from Source

With stable Rust installed, run this command from the repository root:

```sh
cargo build --locked --release
```

The executable is written to `target/release/snowflake-plugin` (`.exe` on Windows).

## Development

### Running tests

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

CI uses a local mock of the SQL API. To check a real account, run the ignored
live test with your own token:

```sh
SNOWFLAKE_ACCOUNT=myorg-myaccount SNOWFLAKE_PAT=... cargo test -- --ignored
```

`SNOWFLAKE_DATABASE` is optional. The test prints the resolved role,
warehouse, database and schema.

### Manual JSON-RPC test

```sh
echo '{"jsonrpc":"2.0","id":1,"method":"initialize"}' | ./target/release/snowflake-plugin
```

The reply contains the same ID and a null result.

### Contributing and releases

Open a focused PR against `main` with a Conventional Commits title such as
`feat(connection): test an OAuth connection`. Describe how to verify the change
and any account privileges it needs. The
[PostgreSQL plugin](https://github.com/TabularisDB/tabularis-postgresql-plugin)
is the reference for project structure, CI and packaging.

For a release, align the versions in `Cargo.toml` and `.tabularium`, update
`Cargo.lock` and add a versioned changelog entry. Pushing a matching `v*` tag
builds the platform archives and attaches them and the manifest to the release.

## Changelog

See the [changelog](CHANGELOG.md) for changes by version.

## Maintainers

Coordinate with the [TabularisDB team](https://github.com/TabularisDB) on the
[Snowflake issue](https://github.com/TabularisDB/tabularis/issues/1018) or
[Tabularis Discord](https://discord.com/invite/K2hmhfHRSt).

## License

[Apache License 2.0](LICENSE)
