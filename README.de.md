<div align="center">

<img src="assets/icon.png" width="108" alt="Kestrel" />

# Kestrel

[Android · debug APK / PWA](https://github.com/wunianze666-netizen/kestrel/actions/workflows/mobile.yml?query=branch%3Av0.5.1)

[**v0.5.1**](docs/releases/v0.5.1.md) · Messages → Chat, Tray-Steuerung und mobile LAN-Ansicht mit optionaler Steuerung. Offline bleibt nur die Oberfläche verfügbar.

### Wachen. Leiten. Schützen.

**Die schlanke Magpie-Alternative. Deine Modellliste bleibt aktuell und die Verbindung lässt sich rückgängig machen.**

**v0.5.0 mock · +61 µs** JSON p50 · **&lt;6 MiB RAM** (im Leerlauf) · **3.90 MiB** macOS arm64

[![Release](https://img.shields.io/badge/Release-v0.5.1-blue?style=for-the-badge)](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.5.1) [![CI](https://img.shields.io/github/actions/workflow/status/wunianze666-netizen/kestrel/ci.yml?style=for-the-badge)](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml) [![Binary](https://img.shields.io/badge/CLI-3.90_MiB-ca7439?style=for-the-badge)](docs/releases/v0.5.1.md) [![RAM](https://img.shields.io/badge/idle_RAM-3.8_MiB-287967?style=for-the-badge)](docs/releases/v0.5.1.md) [![Latency](https://img.shields.io/badge/p50-%2B61_µs-315c85?style=for-the-badge)](docs/releases/v0.5.1.md) [![License](https://img.shields.io/badge/license-MIT-596376?style=for-the-badge)](LICENSE)

<h4><a href="https://wunianze666-netizen.github.io/kestrel/?lang=de">🌐 Website</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-macos-arm64.dmg">🍎 Herunterladen Mac (.dmg)</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-windows-x64.msi">🪟 Herunterladen Windows (.msi)</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-linux-x64.AppImage">🐧 Herunterladen Linux</a> · <a href="https://github.com/wunianze666-netizen/kestrel/discussions">💬 Diskussionen</a></h4>

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Deutsch** · [Français](README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.png" />
  <img src="assets/hero-light.png" alt="Kestrel · Wachen. Leiten. Schützen." width="1200" />
</picture>

<img src="assets/desktop-demo.gif" width="1060" alt="Kestrel Desktop · Claude Code + Codex · 200 → 503 → 200 → 400" />

<sub>Kestrel Desktop · mock API · 12 fps</sub>

</div>

- Ein zweiter Modellkatalog veraltet
- Manuelle Änderungen gehen leicht verloren
- Wiederholungen verdecken Ausfälle und kosten Geld

| 🔴 Heavy Magpie / Raw API | 🦅 Kestrel |
| --- | --- |
| Ein zweiter Modellkatalog veraltet | Originale Modell-ID weiterleiten |
| Manuelle Änderungen gehen leicht verloren | Bytegenau sichern und wiederherstellen |
| Wiederholungen verdecken Ausfälle und kosten Geld | Protokollierte Ausweichrouten und lokale Limits |
| CLI + UI | 3.90 MiB CLI · Tauri 2 |

## 🤖 Ein Satz für die Einrichtung per KI-Agent

> Installiere Kestrel von github.com/wunianze666-netizen/kestrel, prüfe die Prüfsumme, frage nach Upstream und Client, führe init und up aus, verbinde den geschlossenen Client und prüfe healthz und status ohne kostenpflichtige Aufrufe.

### ⚡ Kestrel CLI

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel up
kestrel connect codex
kestrel doctor
kestrel status --json
```

**Eigener Codex-Anbieter** → `codex --profile kestrel` · `OPENAI_API_KEY`

```sh
kestrel disconnect codex
kestrel down
```

[macOS arm64 · v0.5.0 mock](docs/releases/v0.5.1.md) · JSON **+61 µs** p50 · SSE **+91 µs** p50 · RSS **3.8 → 5.6 MiB**

[Website](https://wunianze666-netizen.github.io/kestrel/?lang=de) · [Schnellstart](#start) · [Kestrel Desktop](#desktop) · [Fehlerbehebung](#help) · [Messwerte](#performance) · [Versionen](https://github.com/wunianze666-netizen/kestrel/releases)

[Änderungsprotokoll](CHANGELOG.md) · [Mitwirken](CONTRIBUTING.md) · [Sicherheit](SECURITY.md)

## Warum weniger Funktionen als bei Magpie?

Kestrel reicht Modellnamen und /v1/models unverändert durch. Ein eigener, potenziell veralteter Katalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierung entfallen. Eine API genügt, bei Bedarf lassen sich Protokolle trennen.

Desktop und CLI verwenden dieselbe Einrichtung. Schließe zuerst die Clients. Pro Datei entstehen eine Sicherung .kestrel.bak und eine Markierung .kestrel.json. Beim Trennen wird das Original bytegenau wiederhergestellt oder die neue Datei entfernt. Spätere Änderungen musst du manuell zusammenführen. doctor prüft Port, TCP-Latenz und Clientkonfiguration. --home DIR isoliert den Test.

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | Umgebungsvariable | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |

Wechsel in Reihenfolge nur bei Verbindungsfehler, Zeitüberschreitung, HTTP 429/5xx oder ausdrücklich erschöpftem Kontingent (402/422). Kein Wechsel bei leerem HTTP 200 oder nach Streambeginn. Trotz Zeitüberschreitung kann die erste Anfrage verarbeitet worden sein. **Nur vertrauenswürdige Ziele eintragen. Jeder angefragte Server erhält den ursprünglichen Inhalt und Authorization oder x-api-key. Keine Telemetrie.** Nach dem POST-Versand erfordert der Wechsel --shared-idempotency und gemeinsame Deduplizierung per Idempotency-Key bei vertrauenswürdigen Zielen.

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md)

Zwei echte Responses-API-Aufrufe ergaben OK. Die Einzelmessungen für direkte Weiterleitung und Ausweichziel enthalten die Anbieterzeit.

2026-12-22 · codex/gpt-6.2-sol · HTTP 200 × 2 · 1.71 s / 8.91 s · input 5507 + output 5 · HTTP 400 ≤ 3 ms · x-should-retry: false


- **Budgets** — Begrenzt die Größe des Anfragekörpers sowie Gesamtbytes und Anfragen pro X-Kestrel-Task-Id. HTTP 400 nennt in error.message die anzupassende Option und liefert reason, estimate und limit.
- **Duplikaterkennung** — Stimmen Methode, Pfad, Abfrage, Zugangsdaten, Aufgabe und Inhalt überein, blockiert Kestrel weitere Anfragen über dem Limit im Zeitfenster vor der Weiterleitung (duplicate_request).
- **JSON / SSE** — Die Bytereihenfolge bleibt bei JSON und SSE erhalten. Ein Abschluss mit tool_calls ohne Tool-Deltas oder ein Verbindungsabbruch beendet den Stream mit einem Fehler. Laufende Streams werden nie erneut gestartet.

> Budgets zählen Anfragen und Bytes des Anfragekörpers. Ausgabebytes und gemeldete Tokens dienen nur der Statistik. Schätzwerte geben weder Kosten noch Einsparungen an. Beim Neustart wird der Speicher geleert. Maximal 4096 Aufgaben und 4096 aktive Hashwerte. Keine integrierte Authentifizierung oder Lastverteilung.



<a id="start"></a>

## Schnellstart

### 1. Installation

Linux x86_64 · macOS arm64 — Das Skript prüft die neueste Version anhand von .sha256 und installiert sie in ~/.local/bin.

```sh
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh
kestrel --version
```

Füge bei Bedarf `~/.local/bin` mit der angezeigten Zeile `export PATH=...` hinzu. Für eine feste Version nutze `... | sh -s -- v0.5.1`

Windows x86_64 — Lade ZIP und .sha256 herunter und prüfe die Datei mit Get-FileHash. [Bereitstellung](docs/deployment.md#install-a-github-release)

Mit stabilem Rust und Cargo aus dem Quellcode bauen — `cargo install --locked --git https://github.com/wunianze666-netizen/kestrel`

### 2. Einrichten und starten

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` schreibt `~/.config/kestrel/kestrel.env`, das Codex-Profil und die OpenCode-Konfiguration ins gleiche Verzeichnis und zeigt die nächsten Schritte. Lass `/v1` an der Basis-URL weg, da Clients bereits `/v1/...` senden. `kestrel serve` schreibt pro Anfrage eine JSON-Zeile auf stderr.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz meldet 200 ok, wenn das Gateway läuft. Zielserver und Zugangsdaten werden nicht geprüft.

Kestrel reicht Modellnamen und /v1/models unverändert durch. Ein eigener, potenziell veralteter Katalog, Plugin-Marktplatz, MCP Hub und automatische Klassifizierung entfallen. Eine API genügt, bei Bedarf lassen sich Protokolle trennen.



### 3. Clients verbinden

Nur vertrauenswürdige Ziele eintragen. Jeder angefragte Server erhält den ursprünglichen Inhalt und Authorization oder x-api-key. Keine Telemetrie.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

Kopiere das erzeugte Profil in das Konfigurationsverzeichnis von Codex.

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

Alternativ kannst du `provider.kestrel` in die `opencode.json` des Projekts übernehmen.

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

Wähle mit `kestrel init --model <name>` ein am Ziel verfügbares Modell für Codex und OpenCode. Für jede Version wurde ein Streaming-Durchlauf mit Werkzeugaufruf gegen einen lokalen Testserver geprüft.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### Aufgabenbudgets

`X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` — ID und Zugangsdaten trennen Aufgaben voneinander. Auch ohne ID gelten Größenlimit und Duplikaterkennung. Sende den Header nur einmal.

| CLI | X-Kestrel-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

### Docker

Compose bindet nur an die Loopback-Adresse des Hosts (127.0.0.1:8787). Wähle ein vom Container erreichbares Ziel. Richte vor externem Zugriff Authentifizierung und TLS ein.

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[Bereitstellung](docs/deployment.md) · [Unterstützte Plattformen](docs/support-matrix.md) · [Architektur](docs/architecture.md)

<a id="desktop"></a>

## Kestrel Desktop

[`app/`](app/) — Die Tauri-2-App startet und stoppt dieselbe kestrel-Binärdatei und schreibt die Konfiguration wie kestrel init. Du kannst Clientbefehle kopieren, Budgets und Zeitfenster ändern. Die Übersicht ruft jede Sekunde über GET /kestrel/status Aufgabenbudgets, Erreichbarkeit, p50/p99-Latenz und letzte Anfragen ab. Blockierte Anfragen erscheinen rot mit Begründung. Das Design folgt dem System, die Kopfzeile bietet acht Sprachen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop · Übersicht" width="900" />
</picture>

[Kestrel Desktop v0.5.1](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.5.1) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

Die Installationspakete sind nicht signiert. macOS Gatekeeper und Windows SmartScreen können Warnungen anzeigen.

### Lokal bauen

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — Beide prüfen die Oberfläche ohne Fenster, die Aufnahmen nutzen Chrome im Headless-Modus mit Testdaten. In `app/src-tauri` prüft `cargo test` Initialisierung, Start, Status und Stopp der echten Binärdatei.

### `GET /kestrel/status`

Client und `Host` müssen Loopback-Adressen verwenden, sonst folgt `403` zum Schutz vor DNS-Rebinding. Ohne Schlüssel, Inhalte, Abfrageparameter oder Modelltext. TCP-Prüfung alle 10 s, Latenz nur für weitergeleitete Anfragen, Verlauf der letzten 200.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, Budgets)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`

<a id="help"></a>

## Fehlerbehebung

Bei 429 vermuten Clients eine Ratenbegrenzung, wiederholen Anfragen oder verbergen den Grund. Deshalb antwortet Kestrel bei Ablehnung mit 400. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | Ursache und Lösung |
| --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | Konfiguration fehlt. `kestrel init --upstream <URL>` · `KESTREL_UPSTREAM` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | Port belegt. Beende den anderen Prozess oder ändere Port und Client-URL. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | Entferne das abschließende `/v1`. `--upstream` |
| `upstream_unreachable` · stderr → `502 Kestrel: could not connect to the upstream ...` | Starte den Zielserver oder korrigiere die URL. Für weitere Versuche `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | Kürze den Verlauf oder erhöhe das Limit (erste Claude-Code-Anfrage ≈ 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | Budget verbraucht. Verwende eine neue ID oder erhöhe die Limits. `X-Kestrel-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | Vier identische Anfragen in 2 s. Prüfe die Wiederholungsschleife, erhöhe das Limit oder deaktiviere die Prüfung. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | Prüfe Wert und Anzahl der Header. `X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## Messwerte

Apple M5 mit sofort antwortendem lokalem Testserver, ohne Modelllaufzeit. Die Grafik zeigt den Ablauf schematisch. Median aus drei Läufen im Release-Modus, direkt oder über Kestrel zum Testserver im selben Prozess. Pro SSE-Ereignis ein eigener Chunk.

Apple M5 (10 Kerne) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.5.1 ↗](docs/releases/v0.5.1.md#local-verification)

| API | p50 Direkt | p50 Kestrel | p99 Direkt | p99 Kestrel | Durchsatz (Direkt) | Durchsatz (Kestrel) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Mit Standardwerten 200 Anfragen zum Aufwärmen, danach 2000 nacheinander. Durchsatz mit 32 parallelen Verbindungen über 5 s ohne Duplikatprüfung, da sonst über 4096 verschiedene Inhalte in 2 s (etwa 2000/s) abgelehnt werden. `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.8 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## Einstellungen

Priorität in absteigender Reihenfolge — CLI → `KESTREL_*` → `$KESTREL_CONFIG` (`~/.config/kestrel/kestrel.env`, `KEY=VALUE`) · `kestrel serve --help`

| Option | Umgebungsvariable | Standardwert |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | erforderlich |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 deaktiviert) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

## Datenschutz und Grenzen

- Die JSON-Protokolle auf stderr (request, response_usage) enthalten weder Abfrageparameter, Inhalte, Prompts oder Modelltext noch Zugangsdaten oder ursprüngliche Aufgaben-IDs.
- Wechsel in Reihenfolge nur bei Verbindungsfehler, Zeitüberschreitung, HTTP 429/5xx oder ausdrücklich erschöpftem Kontingent (402/422). Kein Wechsel bei leerem HTTP 200 oder nach Streambeginn. Trotz Zeitüberschreitung kann die erste Anfrage verarbeitet worden sein. Nach dem POST-Versand erfordert der Wechsel --shared-idempotency und gemeinsame Deduplizierung per Idempotency-Key bei vertrauenswürdigen Zielen.
- Die Nutzungsanalyse liest bis zu 1 MiB unkomprimiertes JSON. SSE-Ereignisse dürfen höchstens 1 MiB groß sein. Komprimiertes SSE führt zu unsupported_sse_encoding.
- HTTP → `x-kestrel-estimate-bytes`, `x-kestrel-limit-bytes` · `X-Kestrel-Task-Id` → `x-kestrel-task-requests`, `x-kestrel-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## Tests

```sh
cargo test --offline --locked
```

Nach Installation der Abhängigkeiten spielen lokale Tests echte Clientanfragen ohne Modell und Internetzugang nach. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## Statische Website und Erzeugung der Grafiken

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

Keine externen Schriftarten, externen Skripte oder Tracker.

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`

- `python3 scripts/brand/hero.py`
- `sh scripts/brand/export.sh` (Chrome)
- `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`

[MIT](LICENSE)
