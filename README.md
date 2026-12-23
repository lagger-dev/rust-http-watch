# Rust HTTP Watch

A small cross-platform HTTP endpoint health checker.

## Features

- Request timeout control
- HTTP status code output
- Request latency measurement
- Optional JSON-line log file

## Run

```bash
cargo run -- https://example.com
cargo run -- https://example.com --timeout 10 --log checks.jsonl
```

## Build

```bash
cargo build --release
```

## License

MIT
