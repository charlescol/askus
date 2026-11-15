# App Workspace

A Rust workspace containing backend services and reusable libraries for multiple applications.

## Structure

```text
.
├── Cargo.toml
├── services/
│   ├── askus-api/        # AskUs REST API
│   └── debate-api/       # Debate REST API
└── crates/
    ├── llm-client/       # LLM API client
    ├── telegram-client/  # Telegram Bot API client
    └── init-config/      # Environment configuration utilities
```

## Development

Build the workspace:

```bash
cargo build --workspace
```

Run tests:

```bash
cargo test --workspace
```

Run a specific service:

```bash
cargo run -p askus-api
```
