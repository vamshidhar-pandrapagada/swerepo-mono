# swerepo-mono

What swerepo-mono does, in one or two sentences.

## Install

```bash
uv sync --directory services/orchestrator
uv sync --directory services/cron-service
(cd services/harness-service && cargo build --workspace --locked)
(cd services/sidecar && go mod download)
```

## Test

```bash
uv run --directory services/orchestrator pytest
uv run --directory services/cron-service pytest
(cd services/harness-service && cargo test --workspace --locked)
(cd services/sidecar && go test ./...)
uv run --directory services/orchestrator ruff check .
uv run --directory services/orchestrator ruff format --check .
uv run --directory services/cron-service ruff check .
uv run --directory services/cron-service ruff format --check .
(cd services/harness-service && cargo fmt --all --check)
(cd services/harness-service && cargo clippy --workspace --all-targets --locked -- -D warnings)
(cd services/sidecar && gofmt -l .)
(cd services/sidecar && golangci-lint run)
```

## Contributing

Changes go through branches and pull requests. See [CONTRIBUTING.md](CONTRIBUTING.md).
