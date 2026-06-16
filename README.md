# Simple Database

A small Redis-like in-memory database server written in Rust.

The server speaks Redis RESP over TCP and stores data in memory for the life of
the process. It is useful as a learning project for async Rust, TCP servers, and
basic database command handling.

## Features

- Redis-compatible TCP server
- Concurrent client handling with Tokio
- In-memory key/value storage
- Optional key expiration with seconds or milliseconds
- Basic Redis-style commands:
  - `PING`
  - `GET`
  - `SET`
  - `DEL`
  - `EXISTS`
  - `QUIT`

## Requirements

- Rust toolchain
- Optional: `redis-cli` for manual testing

## Run The Server

Start the server on the default address, `127.0.0.1:6379`:

```bash
cargo run --bin database_cli
```

You can also use the explicit `serve` command:

```bash
cargo run --bin database_cli -- serve
```

Bind to a different address:

```bash
cargo run --bin database_cli -- serve --addr 127.0.0.1:6380
```

Or set the address with an environment variable:

```bash
SIMPLE_DATABASE_ADDR=127.0.0.1:6380 cargo run --bin database_cli
```

## Use It With redis-cli

In one terminal, start the server:

```bash
cargo run --bin database_cli
```

In another terminal, connect with `redis-cli`:

```bash
redis-cli -h 127.0.0.1 -p 6379
```

Try a few commands:

```redis
PING
SET name adam
GET name
EXISTS name
DEL name
GET name
```

Use expiration options:

```redis
SET temp hello EX 10
GET temp
```

or:

```redis
SET temp hello PX 5000
GET temp
```

## CLI Commands

Show help:

```bash
cargo run --bin database_cli -- --help
```

Print the generated OpenAPI document:

```bash
cargo run --bin database_cli -- openapi
```

Note: the app currently runs a Redis-style TCP protocol server, not an HTTP API,
so the generated OpenAPI document does not describe database endpoints yet.

## Project Layout

```text
.
├── database_cli/   # CLI entry point and command-line parsing
├── database_lib/   # Server, command parsing, and in-memory database logic
├── Cargo.toml      # Workspace manifest
└── Cargo.lock
```

## Development

Build the workspace:

```bash
cargo build
```

Check the workspace:

```bash
cargo check
```
