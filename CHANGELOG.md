# Changelog

All notable changes to Kestrel are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Dates use UTC.

## [Unreleased]

## [0.2.0] - 2026-12-22

### Added

- Kestrel Desktop for macOS arm64, Windows x64 and Linux x64. The Tauri 2 app
  bundles the CLI, guides first-time setup, starts and stops the gateway,
  provides client commands and edits budgets and duplicate detection.
- A loopback-only `GET /kestrel/status` endpoint and dashboard showing task
  budgets, upstream connectivity, latency percentiles and recent requests.
- Eight languages across the README, website and desktop app, with system
  light and dark themes, new artwork, a terminal demo and desktop screenshots.
- `kestrel init` writes the environment file, Codex profile and OpenCode
  configuration. Local replay tests cover Claude Code, Codex and OpenCode.
- A reproducible benchmark. On one Apple M5 with a local mock, median overhead
  was +51 µs p50 JSON and +82 µs p50 SSE, with 15.3k / 7.4k req/s respectively
  and 3.6–5.8 MiB RSS. See the [methodology](README.md#overhead).
- A combined CLI and desktop release with per-archive checksums and a shared
  SHA256SUMS.txt, plus contribution and security guides.

### Changed

- CLI archives use platform names within each release. The installer still
  supports the v0.1.0 and v0.1.1 asset names and explains how to update PATH.
- Rust 1.88 is the declared minimum and is checked in CI.
- Budget and duplicate rejections now return HTTP 400 with actionable flag
  guidance and `x-should-retry: false` to avoid client retry loops.
  Connection failures return 502 when retries run out.

### Fixed

- Count input tokens reported by Anthropic at the start of an SSE stream.
- Explain missing upstream settings, redundant URL suffixes and busy ports
  on startup, and warn when the upstream cannot be reached.

## [0.1.1] - 2026-12-21

### Fixed

- Include `x-api-key` alongside `Authorization` when isolating task budgets
  and duplicate request digests. Clients using different Anthropic keys
  no longer share a task budget or block one another's identical requests.

## [0.1.0] - 2026-12-21

### Added

- Initial Rust gateway for one OpenAI- or Anthropic-compatible upstream.
  Loopback binding by default, credential forwarding, request and task
  limits, duplicate detection and bounded connection retries.
- JSON and SSE forwarding, interrupted-stream and empty tool-call checks,
  structured usage logs, a health endpoint and local integration tests.
- CLI archives for three platforms, checksums, shell installer, Docker
  Compose, deployment documentation and a static website.

[Unreleased]: https://github.com/wunianze666-netizen/kestrel/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/wunianze666-netizen/kestrel/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/wunianze666-netizen/kestrel/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.1.0
