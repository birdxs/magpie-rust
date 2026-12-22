<div align="center">

<img src="assets/logo-mark.svg" alt="Kestrel" width="88" />

# Kestrel

### モデルに届く前に、すべての AI リクエストをローカルでチェック。

**Rust 製の単一バイナリで Claude Code、Codex、OpenCode を OpenAI または Anthropic 互換の API 1 つに接続します。タスクごとに上限を設け、重複リクエストを拒否し、SSE ストリームの異常を検出します。**

[![CI](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/wunianze666-netizen/kestrel?sort=semver&color=C4521F)](https://github.com/wunianze666-netizen/kestrel/releases/latest) [![License](https://img.shields.io/github/license/wunianze666-netizen/kestrel?color=7E93A8)](LICENSE) [![Rust](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fwunianze666-netizen%2Fkestrel%2Fmain%2FCargo.toml&query=%24.package%5B%27rust-version%27%5D&prefix=%E2%89%A5%20&label=rust&logo=rust&color=1C2733)](Cargo.toml)

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

[公式サイト](https://wunianze666-netizen.github.io/kestrel/?lang=ja) · [クイックスタート](#start) · [Kestrel Desktop](#desktop) · [トラブルシューティング](#help) · [実測結果](#performance) · [リリース](https://github.com/wunianze666-netizen/kestrel/releases)

[変更履歴](CHANGELOG.md) · [貢献ガイド](CONTRIBUTING.md) · [セキュリティ](SECURITY.md)

</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <img src="assets/hero.svg" alt="Rust 製の単一バイナリで Claude Code、Codex、OpenCode を OpenAI または Anthropic 互換の API 1 つに接続します。タスクごとに上限を設け、重複リクエストを拒否し、SSE ストリームの異常を検出します。 JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · 3.6–5.8 MiB RSS" width="1200" />
</picture>
</div>

- **利用上限** — 本文のバイト数をリクエストごとに、合計バイト数と回数を X-Kestrel-Task-Id ごとに制限します。HTTP 400 の error.message に変更すべき引数を示し、reason、estimate、limit を返します。
- **重複の防止** — メソッド、パス、クエリ、認証情報、タスク、本文が同じリクエストが一定期間内の上限を超えると、転送前に拒否します（duplicate_request）。
- **JSON / SSE** — JSON と SSE はバイト順を維持します。ツールの差分がないまま tool_calls で終了した場合や転送先との接続が切れた場合はエラーで終了し、配信開始後は再試行しません。

> 上限はリクエスト数と本文のバイト数で判定します。出力バイト数と報告されたトークン数は統計専用です。推定値は請求額や削減額を示すものではありません。 メモリ上限は 4096 タスクと 4096 件の有効なダイジェストで、再起動時に消去します。複数の転送先への振り分け、負荷分散、組み込み認証、モデル実行には対応せず、Magpie の全機能は代替できません。

<div align="center">
<img src="assets/demo.svg" alt="kestrel init → kestrel serve → HTTP 200 / HTTP 400 → /healthz" width="900" />
<br /><sub>ローカルのモックサーバーで記録 · <a href="scripts/brand/demo.py"><code>scripts/brand/demo.py</code></a></sub>
</div>

<a id="start"></a>

## クイックスタート

### 1. インストール

Linux x86_64 · macOS arm64 — 最新リリースを .sha256 で検証して ~/.local/bin にインストールします。

```sh
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh
kestrel --version
```

必要に応じて表示された `export PATH=...` で `~/.local/bin` を追加してください。バージョン指定は `... | sh -s v0.2.0`

Windows x86_64 — ZIP と .sha256 をダウンロードし、Get-FileHash で検証します。 [デプロイ手順](docs/deployment.md#install-a-github-release)

安定版 Rust と Cargo でソースからビルド — `cargo install --locked --git https://github.com/wunianze666-netizen/kestrel`

### 2. 設定と起動

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` は `~/.config/kestrel/kestrel.env` と同じ場所に Codex プロファイルと OpenCode 設定を作成し、次の手順を表示します。クライアントが `/v1/...` を送るため、ベース URL の末尾に `/v1` は不要です。`kestrel serve` はリクエストごとに JSON を 1 行 stderr に出力します。

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz の 200 ok はゲートウェイの稼働のみを示し、転送先や認証情報は検証しません。

既定ではローカルのみです。Claude Code（Anthropic）と Codex / OpenCode（OpenAI）を別々の提供元に接続するには、もう 1 つ起動します。両 API 対応の転送先なら 1 つで十分です。

`kestrel serve --listen 127.0.0.1:8788 --upstream https://api.openai.com`

### 3. クライアント接続

キーはクライアントで管理します。キーファイルは読まず、Authorization と x-api-key は --upstream にだけそのまま転送します。テレメトリはありません。

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

生成されたプロファイルを Codex の設定ディレクトリにコピーします。

```sh
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

`codex.config.toml`

```toml
model = "gpt-5.5"
model_provider = "kestrel"

[model_providers.kestrel]
name = "Kestrel"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`)

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/kestrel/opencode.json opencode
```

または以下の `provider.kestrel` をプロジェクトの `opencode.json` に統合します。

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

Codex と OpenCode には転送先で使えるモデルを `kestrel init --model <name>` で指定します。以下の各版でローカルモックへのツール呼び出しを含むストリーミングを確認しました。

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### タスク別の上限

`X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` — タスクは ID と認証情報で区別します。ID がなくても本文上限と重複判定は有効です。ヘッダーは 1 回だけ送信してください。

| CLI | X-Kestrel-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

### Docker

Compose はホストのループバック（127.0.0.1:8787）にのみ公開します。コンテナから届く転送先を指定し、外部公開前に認証と TLS を追加してください。

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[デプロイ手順](docs/deployment.md) · [対応環境](docs/support-matrix.md) · [仕組み](docs/architecture.md)

<a id="desktop"></a>

## Kestrel Desktop

[`app/`](app/) — Tauri 2 から同じ kestrel を起動・停止し、kestrel init と同じ設定を書き込めます。接続コマンドのコピーや上限と重複判定期間の変更も可能です。毎秒 GET /kestrel/status でタスク別の利用状況、接続状態、p50/p99 レイテンシ、最近のリクエストを取得し、拒否したものは理由付きで赤く表示します。テーマは OS に連動し、上部で 8 言語を選べます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop · ダッシュボード" width="900" />
</picture>

[Kestrel Desktop v0.2.0](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.2.0) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

インストーラーは未署名のため、macOS Gatekeeper や Windows SmartScreen で警告が表示される場合があります。

### ローカルビルド

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — 画面を開かずに UI を確認します。後者はモックデータを使うヘッドレス Chrome です。実バイナリの初期化、起動、状態取得、停止は `app/src-tauri` で `cargo test` を実行します。

### `GET /kestrel/status`

クライアントと `Host` の両方がループバックの場合のみ許可し、それ以外は DNS リバインディング対策で `403` を返します。キー、本文、クエリ、モデル出力は含みません。TCP 検査は 10 秒ごと、レイテンシは転送分のみ、履歴は直近 200 件です。

- `version`, `uptime_s`, `config` (`listen`, `upstream`, 利用上限)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`

<a id="help"></a>

## トラブルシューティング

クライアントは 429 をレート制限と解釈して再試行したり理由を隠したりするため、拒否時は 400 を使います。 `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | 原因と対処 |
| --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | 設定がありません。 `kestrel init --upstream <URL>` · `KESTREL_UPSTREAM` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | ポート使用中。使用中のプロセスを停止するか、ポートとクライアント URL を変更します。 `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | 末尾の `/v1` を削除します。 `--upstream` |
| `upstream_unreachable` · stderr → `502 Kestrel: could not connect to the upstream ...` | 転送先を起動するか URL を修正します。接続再試行の例 `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | 会話を要約するか上限を上げます（Claude Code の初回だけで約 90 KB）。 `--max-request-bytes` ≤ 64 MiB |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | タスク上限に達しました。新しい ID を使うか上限を上げます。 `X-Kestrel-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | 2 秒で同じ本文を 4 回受信。再試行ループを調べ、上限を上げるか検査を無効にします。 `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | ヘッダーの値と重複を確認します。 `X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## 実測結果

Apple M5 で即時応答するローカルモックを使用。モデル処理時間は含みません。図は処理の概略です。 リリースビルドで同一プロセス内のモックに直接または Kestrel 経由で接続した 3 回の中央値です。各 SSE イベントは個別のチャンクです。

Apple M5 (10 コア) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

| API | p50 直結 | p50 Kestrel | p99 直結 | p99 Kestrel | スループット (直結) | スループット (Kestrel) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

既定値で 200 回の予熱後に 2000 回逐次測定。スループットは 32 並列で 5 秒間測定します。既定では 2 秒に 4096 種類（約 2000 件/秒）を超えると拒否されるため重複判定を無効にします。 `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.8 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## 設定

設定の優先順位（高い順） — CLI → `KESTREL_*` → `$KESTREL_CONFIG` (`~/.config/kestrel/kestrel.env`, `KEY=VALUE`) · `kestrel serve --help`

| オプション | 環境変数 | 既定値 |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | 必須 |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 で無効) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

## プライバシーと制限

- stderr の JSON ログ（request、response_usage）にクエリ、本文、プロンプト、モデル出力、認証情報、生のタスク ID は残しません。
- 接続失敗だけを再試行し、試行回数は --max-attempts と 1 + --retries の小さい方までです。上限で 502 を返し、転送先の HTTP エラーはそのまま中継します。
- 使用量の解析対象は非圧縮 JSON の先頭 1 MiB までです。SSE は各イベント最大 1 MiB で、圧縮時は unsupported_sse_encoding を返します。
- HTTP → `x-kestrel-estimate-bytes`, `x-kestrel-limit-bytes` · `X-Kestrel-Task-Id` → `x-kestrel-task-requests`, `x-kestrel-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## テスト

```sh
cargo test --offline --locked
```

依存関係の導入後はモデルやネット接続なしで実際のクライアントのリクエストを再生できます。 [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## 静的サイトと画像の再生成

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

外部フォント、外部スクリプト、トラッカーは使用していません。

`logo.svg` · `logo-mark.svg` · `hero.svg` · `hero-dark.svg` · `social-preview.svg` · PNG · `favicon.ico`

- `python3 scripts/brand/hero.py`
- `sh scripts/brand/export.sh` (Chrome)
- `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`

[MIT](LICENSE)
