# Kestrel

**A local Rust gateway for OpenAI-compatible APIs that enforces request budgets, blocks runaway duplicate requests, and guards SSE streams.**

[中文文档](README.zh-CN.md) · [Website](https://wunianze666-netizen.github.io/kestrel/) · [Offline demo](demo/index.html) · [Releases](https://github.com/wunianze666-netizen/kestrel/releases) · [CI](.github/workflows/ci.yml) · [MIT License](LICENSE)

![Kestrel console (demo data)](assets/console.svg)

- **Local only by default.** It binds to `127.0.0.1:8787`, runs as a single binary, and has no GUI. It never starts a model.
- **Budget guardrails.** It sets per-request and per-task caps on request-body bytes and request count, and over-budget requests get a `400` whose `error.message` says which flag to change, plus `reason`, `estimate`, and `limit`.
- **Duplicate blocking.** Identical requests that repeat inside a time window are rejected before they reach the upstream.
- **Stream protection.** SSE events are forwarded in their original byte order. A `tool_calls` finish that has no tool deltas, or an upstream disconnect, ends the stream with an error instead of a silent success.

> Kestrel measures **request-body bytes**, plus model tokens when the upstream reports them. These are usage estimates for guardrails. They are not a bill or a cost figure.

Kestrel is not a full replacement for Magpie. It covers local forwarding, budgets, duplicate blocking, and SSE checks, and nothing more. By default it listens on `127.0.0.1` only and never logs full prompts or request bodies.

## Install

From a [GitHub Release](https://github.com/wunianze666-netizen/kestrel/releases) on Linux x86_64 or macOS arm64 (the script verifies the `.sha256` checksum and installs to `~/.local/bin`):

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
sh scripts/install.sh
```

From source:

```sh
cargo build --release --locked
./target/release/kestrel serve --upstream http://127.0.0.1:8080
```

With Docker Compose (published on host loopback `127.0.0.1:8787` only):

```sh
KESTREL_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

Kestrel prints the address it actually bound to as a JSON event on stderr, for example `{"event":"listening","address":"127.0.0.1:53817"}`. Point your client's base URL at that address. The client's `Authorization` or `x-api-key` header is passed through, and Kestrel does not read any key files.

See [deployment](docs/deployment.md) for release installation, containers, and health checks, [support matrix](docs/support-matrix.md) for platform coverage, and [architecture](docs/architecture.md) for the request path.

## Configuration

| CLI flag | Env var | Default |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | required |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 disables) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

To get a cross-request budget, send `X-Kestrel-Task-Id: <1-64 chars of [A-Za-z0-9._-]>`. Tasks are isolated by the ID together with the client credentials (`Authorization` and `x-api-key`). The full behavior reference, privacy boundary, and limitations are in [README.zh-CN.md](README.zh-CN.md).

## Behavior summary

- Forwarded responses carry `x-kestrel-estimate-bytes` and `x-kestrel-limit-bytes`, and task requests also carry `x-kestrel-task-requests` and `x-kestrel-task-input-bytes`.
- Rejections use `400` with `x-should-retry: false` (Claude Code, Codex, and OpenCode treat `429` as an upstream rate limit and retry or hide the reason) and these reasons: `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, and `duplicate_tracker_capacity`.
- Only connection failures are retried, bounded by both `--max-attempts` and `1 + --retries`. Once they are exhausted, Kestrel returns `502`. Upstream HTTP errors pass through unchanged, and a stream is never retried after it starts.
- The stderr JSON logs (`request`, `response_usage`) omit query strings, bodies, `Authorization`, `x-api-key`, raw task IDs, and model text.
- All state lives in process memory, with at most 4096 tasks and 4096 active duplicate digests, and it resets on restart.

## Tests

```sh
cargo test --offline --locked
```

The integration tests in `tests/gateway.rs` use localhost mock upstreams. Once dependencies are available, they need no internet connection or model.

## Website

The static site lives in [`site/`](site/index.html): one self-contained HTML file with inline CSS and SVG, no external fonts, scripts, or network requests. The [Pages workflow](.github/workflows/pages.yml) publishes it with [`assets/social-preview.png`](assets/social-preview.png) once GitHub Pages is enabled for the repository.

## License

[MIT](LICENSE)
