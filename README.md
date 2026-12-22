<div align="center">

<img src="assets/logo-mark.svg" alt="Kestrel logo: a kestrel hovering over a gate bar" width="88" />

# Kestrel

### A local gateway that hovers over every AI request before it reaches the model.

**Single Rust binary for Claude Code, Codex, and OpenCode: per-task budgets, duplicate-request blocking, and SSE stream checks in front of one OpenAI- or Anthropic-compatible upstream.**

[![CI](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/wunianze666-netizen/kestrel?sort=semver&color=C4521F)](https://github.com/wunianze666-netizen/kestrel/releases/latest) [![License](https://img.shields.io/github/license/wunianze666-netizen/kestrel?color=7E93A8)](LICENSE) [![Rust](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fwunianze666-netizen%2Fkestrel%2Fmain%2FCargo.toml&query=%24.package%5B%27rust-version%27%5D&prefix=%E2%89%A5%20&label=rust&logo=rust&color=1C2733)](Cargo.toml)

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

[Website](https://wunianze666-netizen.github.io/kestrel/) · [Quick start](#quick-start) · [Desktop app](#desktop-app) · [Troubleshooting](#troubleshooting) · [Overhead](#overhead) · [Releases](https://github.com/wunianze666-netizen/kestrel/releases)

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <img src="assets/hero.svg" alt="Claude Code, Codex and OpenCode flow through Kestrel on 127.0.0.1:8787 to one upstream. Kestrel checks request bytes, task budgets, duplicates and SSE streams, and stops over-budget requests with HTTP 400. Measured overhead: +51 µs p50 for JSON, +82 µs p50 for SSE, 15.3k / 7.4k req/s, 3.6–5.8 MiB memory." width="1200" />
</picture>
</div>

- **Local only by default.** It binds to `127.0.0.1:8787`, runs as a single binary, and needs no GUI. It never starts a model.
- **Budget guardrails.** It sets per-request and per-task caps on request-body bytes and request count, and over-budget requests get a `400` whose `error.message` says which flag to change, plus `reason`, `estimate`, and `limit`.
- **Duplicate blocking.** Identical requests that repeat inside a time window are rejected before they reach the upstream.
- **Stream protection.** SSE events are forwarded in their original byte order. A `tool_calls` finish that has no tool deltas, or an upstream disconnect, ends the stream with an error instead of a silent success.

> Kestrel measures **request-body bytes**, plus model tokens when the upstream reports them. These are usage estimates for guardrails. They are not a bill or a cost figure.

Kestrel is not a full replacement for Magpie. It covers local forwarding, budgets, duplicate blocking, and SSE checks, and nothing more. By default it listens on `127.0.0.1` only and never logs full prompts or request bodies.

<div align="center">
<img src="assets/demo.svg" alt="Terminal session: kestrel init writes the config, kestrel serve starts on 127.0.0.1:8787, a request returns HTTP 200, an over-budget request gets HTTP 400 telling you to raise --max-request-bytes, and /healthz returns ok." width="900" />
<br /><sub>Recorded headlessly from a real session by <a href="scripts/brand/demo.py"><code>scripts/brand/demo.py</code></a> against a local mock upstream.</sub>
</div>

## Quick start

Kestrel sits between your coding agent and one upstream API. Three steps get it running.

### 1. Install

On Linux x86_64 or macOS arm64, this downloads the latest [GitHub Release](https://github.com/wunianze666-netizen/kestrel/releases), checks its `.sha256`, and installs to `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh
kestrel --version
```

If the installer says `~/.local/bin` is not on your `PATH`, run the `export PATH=...` line it prints. To pin a version, pass the tag: `... | sh -s v0.2.0`. Windows: download the `.zip` from the release and follow [deployment](docs/deployment.md#install-a-github-release). From source: `cargo install --locked --git https://github.com/wunianze666-netizen/kestrel`.

### 2. Configure and start

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` writes `~/.config/kestrel/kestrel.env` plus a Codex profile and an OpenCode config next to it, and prints the next steps. Use the upstream's base URL **without** `/v1`: clients already send `/v1/...` paths. `kestrel serve` listens on `http://127.0.0.1:8787` and logs one JSON line per request to stderr. Check it with `curl http://127.0.0.1:8787/healthz`.

Kestrel forwards to exactly one upstream. Claude Code speaks the Anthropic API, while Codex and OpenCode speak the OpenAI API, so to use both kinds against their vendors, run two instances: `kestrel serve --listen 127.0.0.1:8788 --upstream https://api.openai.com`. An upstream that serves both APIs (a local gateway, for example) needs only one.

### 3. Point your agent at Kestrel

Keys stay with the client. Kestrel passes `x-api-key` (Anthropic) and `Authorization: Bearer` (OpenAI) through unchanged and never reads key files.

**Claude Code** (Anthropic Messages API, `x-api-key`):

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`). `kestrel init` wrote the profile, so copy it into Codex's config directory:

```sh
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

The profile contains:

```toml
model = "gpt-5.5"
model_provider = "kestrel"

[model_providers.kestrel]
name = "Kestrel"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`):

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/kestrel/opencode.json opencode
```

Or merge its `provider.kestrel` block into your project's `opencode.json`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "provider": {
    "kestrel": {
      "npm": "@ai-sdk/openai-compatible",
      "name": "Kestrel",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "kestrel/gpt-5.5"
}
```

Pass `kestrel init --model <name>` to write a different model into the Codex and OpenCode files. The model must be one your upstream serves.

These setups were checked against Claude Code 2.1.332, codex-cli 0.179.0, and opencode 1.19.6 on 2026-12-22, each running a streamed turn with a tool call through Kestrel to a local mock. Their captured requests are replayed in [`tests/clients.rs`](tests/clients.rs).

### Per-task budgets

Budgets on request count and total bytes apply per `X-Kestrel-Task-Id` header (1-64 characters of `A-Za-z0-9._-`). Each client can send one:

| Client | How to add the header |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | in the profile's `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | in `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

Tasks are isolated by the ID together with the client credentials. The per-request byte limit and duplicate blocking apply to every request, with or without a task ID.

### Docker

Compose publishes the gateway on host loopback `127.0.0.1:8787` only:

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

See [deployment](docs/deployment.md) for release installation, containers, and health checks, [support matrix](docs/support-matrix.md) for platform coverage, and [architecture](docs/architecture.md) for the request path.

## Desktop app

Kestrel Desktop (`app/`, Tauri 2) wraps the same `kestrel` binary. It starts and stops the gateway, writes the config the way `kestrel init` does, shows copyable setup commands for Claude Code, Codex and OpenCode, and edits budgets and the duplicate window. The dashboard polls the gateway's local `GET /kestrel/status` every second: per-task budget bars, upstream reachability, p50/p99 latency, and recent requests with blocked ones in red and their reason. It follows the system light/dark theme and language (eight languages, switchable in the header).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop dashboard: upstream reachable, latency p50 and p99, three task budget bars with one full, and a request list with two blocked requests highlighted in red with their reasons." width="900" />
</picture>

[Kestrel Desktop v0.2.0](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.2.0) is available for macOS arm64 (`.dmg`), Windows x64 (`.msi` and setup `.exe`) and Linux x64 (`.AppImage` and `.deb`). The installers are unsigned. macOS Gatekeeper and Windows SmartScreen may show warnings. To build locally:

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (vitest) and `npm run screenshots` (headless Chrome with mock status data) test the UI without opening a window; `cargo test` in `app/src-tauri` drives the real binary through init, start, status and stop.

### Status API

`GET /kestrel/status` answers only loopback clients with a loopback `Host` header (other requests get `403`, which also blocks DNS-rebinding pages). It returns `version`, `uptime_s`, `config` (listen address, upstream and every budget setting), `upstream` (`reachable`, `target`, `connect_ms`, `error`, from a TCP probe every 10 s), `latency` (`samples`, `p50_ms`, `p99_ms` of forwarded requests), `tasks` (per task ID: `requests` and `input_bytes` as `used` / `limit` / `remaining`, plus `output_bytes` and `model_tokens`), and `recent_requests` (the last 200: `method`, `path` without query string, `status`, `duration_ms`, `blocked`, `reason`, `task`). It never contains API keys, request bodies, query strings, or model text.

## Troubleshooting

Every message below is what Kestrel prints. Rejections reach the client as HTTP `400` (or `502` for upstream failures) with `x-should-retry: false`, so Claude Code, Codex, and OpenCode show the message and stop instead of retrying.

| You see | Cause | Fix |
| --- | --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | No config file, `--upstream`, or `KESTREL_UPSTREAM` | Run `kestrel init --upstream <URL>` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | Port taken | Stop the other process or pass `--listen 127.0.0.1:<port>` (then update the client base URL) |
| `drop the trailing /v1: clients already send /v1/... paths` | `--upstream` ended in `/v1` | Use the base URL it suggests |
| stderr `upstream_unreachable` at start; client shows `502 Kestrel: could not connect to the upstream ...` | Upstream down or wrong URL | Start the upstream or fix `--upstream`. Add `--retries 2 --max-attempts 3` to retry connection failures |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | Long conversation exceeded `--max-request-bytes` (Claude Code's first turn is already about 90 KB) | Raise `--max-request-bytes` (up to 64 MiB), or compact the conversation |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | Task budget used up | Start a new `X-Kestrel-Task-Id`, or raise `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | The client sent the same body 4 times in 2 s, usually a retry loop | Investigate the loop. Raise `--max-identical-requests`, or set `--duplicate-window-ms 0` to disable |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | Bad task header | Fix the header value |

## Overhead

Measured on an Apple M5 (10 cores), macOS 26.5, release build of this commit, against an in-process mock upstream that replies instantly. Each request carries a 4 KiB body with `x-api-key`. The streaming reply is 22 Anthropic-style SSE events, each sent as its own chunk. "Direct" is the same client hitting the mock without Kestrel. Medians of three runs:

| Scenario | p50 direct | p50 via Kestrel | p99 direct | p99 via Kestrel | Throughput direct | Throughput via Kestrel |
| --- | --- | --- | --- | --- | --- | --- |
| Non-streaming JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| Streaming SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Latency is 2,000 sequential requests after 200 warm-up requests, with default settings. Throughput is 32 concurrent connections for 5 s with `--duplicate-window-ms 0`, because the default duplicate tracker holds 4,096 distinct bodies per 2 s window and rejects with `duplicate_tracker_capacity` above about 2,000 new requests per second. Kestrel's resident memory was 3.6 MiB idle and 5.8 MiB after the load runs. Next to a model call that takes hundreds of milliseconds, the added 50 to 90 µs is negligible.

Reproduce:

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## Configuration

Settings come from command-line flags first, then `KESTREL_*` environment variables, then the config file (`$KESTREL_CONFIG`, default `~/.config/kestrel/kestrel.env`, one `KEY=VALUE` per line). Run `kestrel serve --help` for descriptions.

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

The full behavior reference, privacy boundary, and limitations are in [README.zh-CN.md](README.zh-CN.md).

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

The integration tests in `tests/gateway.rs` and `tests/clients.rs` use localhost mock upstreams. Once dependencies are available, they need no internet connection or model.

## Website

The static site lives in [`site/`](site/index.html): HTML with inline CSS and a local [language bundle](site/languages.js), without third-party scripts or fonts. The [Pages workflow](.github/workflows/pages.yml) publishes it with the logo, favicon, hero, demo, desktop screenshots and [`assets/social-preview.png`](assets/social-preview.png).

Brand assets live in [`assets/`](assets): hand-written `logo.svg`, `logo-mark.svg`, `hero.svg`, `hero-dark.svg` and `social-preview.svg`, plus PNG and `favicon.ico` exports. Regenerate them with `python3 scripts/brand/hero.py`, `sh scripts/brand/export.sh` (headless Chrome), and `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`.

## License

[MIT](LICENSE)
