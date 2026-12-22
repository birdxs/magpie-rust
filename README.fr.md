<div align="center">

<img src="assets/icon.png" width="108" alt="Kestrel" />

# Kestrel

[Android · debug APK / PWA](https://github.com/wunianze666-netizen/kestrel/actions/workflows/mobile.yml?query=branch%3Av0.5.1)

[**v0.5.1**](docs/releases/v0.5.1.md) · Conversion Messages → Chat, zone de notification et vue mobile avec commandes optionnelles sur le réseau local. Seule l’interface reste disponible hors ligne.

### Veiller. Aiguiller. Protéger.

**Une alternative légère à Magpie. Gardez votre catalogue à jour et connectez vos outils en un clic réversible.**

**v0.5.0 mock · +61 µs** JSON p50 · **&lt;6 MiB RAM** (au repos) · **3.90 MiB** macOS arm64

[![Release](https://img.shields.io/badge/Release-v0.5.1-blue?style=for-the-badge)](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.5.1) [![CI](https://img.shields.io/github/actions/workflow/status/wunianze666-netizen/kestrel/ci.yml?style=for-the-badge)](https://github.com/wunianze666-netizen/kestrel/actions/workflows/ci.yml) [![Binary](https://img.shields.io/badge/CLI-3.90_MiB-ca7439?style=for-the-badge)](docs/releases/v0.5.1.md) [![RAM](https://img.shields.io/badge/idle_RAM-3.8_MiB-287967?style=for-the-badge)](docs/releases/v0.5.1.md) [![Latency](https://img.shields.io/badge/p50-%2B61_µs-315c85?style=for-the-badge)](docs/releases/v0.5.1.md) [![License](https://img.shields.io/badge/license-MIT-596376?style=for-the-badge)](LICENSE)

<h4><a href="https://wunianze666-netizen.github.io/kestrel/?lang=fr">🌐 Site officiel</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-macos-arm64.dmg">🍎 Télécharger Mac (.dmg)</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-windows-x64.msi">🪟 Télécharger Windows (.msi)</a> · <a href="https://github.com/wunianze666-netizen/kestrel/releases/download/v0.5.1/kestrel-desktop-linux-x64.AppImage">🐧 Télécharger Linux</a> · <a href="https://github.com/wunianze666-netizen/kestrel/discussions">💬 Discussions</a></h4>

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · **Français**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.png" />
  <img src="assets/hero-light.png" alt="Kestrel · Veiller. Aiguiller. Protéger." width="1200" />
</picture>

<img src="assets/desktop-demo.gif" width="1060" alt="Kestrel Desktop · Claude Code + Codex · 200 → 503 → 200 → 400" />

<sub>Kestrel Desktop · mock API · 12 fps</sub>

</div>

- Un second catalogue devient obsolète
- Les modifications manuelles se perdent
- Les nouvelles tentatives masquent les pannes et coûtent cher

| 🔴 Heavy Magpie / Raw API | 🦅 Kestrel |
| --- | --- |
| Un second catalogue devient obsolète | Identifiant du modèle inchangé |
| Les modifications manuelles se perdent | Sauvegarde et restauration à l’octet près |
| Les nouvelles tentatives masquent les pannes et coûtent cher | Historique des bascules et limites locales |
| CLI + UI | 3.90 MiB CLI · Tauri 2 |

## 🤖 Installation en une phrase avec votre agent IA

> Installe Kestrel depuis github.com/wunianze666-netizen/kestrel, vérifie la somme de contrôle, demande-moi le serveur et le client, lance init et up, connecte le client fermé et vérifie healthz et status sans appel payant.

### ⚡ Kestrel CLI

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel up
kestrel connect codex
kestrel doctor
kestrel status --json
```

**Fournisseur Codex personnalisé** → `codex --profile kestrel` · `OPENAI_API_KEY`

```sh
kestrel disconnect codex
kestrel down
```

[macOS arm64 · v0.5.0 mock](docs/releases/v0.5.1.md) · JSON **+61 µs** p50 · SSE **+91 µs** p50 · RSS **3.8 → 5.6 MiB**

[Site web](https://wunianze666-netizen.github.io/kestrel/?lang=fr) · [Démarrage rapide](#start) · [Kestrel Desktop](#desktop) · [Dépannage](#help) · [Performances](#performance) · [Versions](https://github.com/wunianze666-netizen/kestrel/releases)

[Historique des versions](CHANGELOG.md) · [Contribuer](CONTRIBUTING.md) · [Sécurité](SECURITY.md)

## Pourquoi un périmètre plus restreint que Magpie ?

Kestrel transmet les noms de modèles et /v1/models tels quels. Aucun catalogue à synchroniser, marché d’extensions, MCP Hub ou classement automatique. Une API suffit, avec séparation par protocole si nécessaire.

L’application et la CLI partagent la même configuration. Fermez les clients. La connexion crée une sauvegarde .kestrel.bak et un marqueur .kestrel.json par fichier. La déconnexion restaure l’original exact ou supprime le nouveau fichier. Fusionnez manuellement les modifications ultérieures. doctor vérifie le port, la latence TCP et les clients. Utilisez --home DIR pour isoler le test.

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | Variable d’environnement | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |

Basculement dans l’ordre uniquement en cas d’échec de connexion, délai dépassé, HTTP 429/5xx ou quota explicitement épuisé (402/422). Jamais après le début du flux ni sur un HTTP 200 vide. Le premier serveur peut avoir traité la requête malgré le délai dépassé. **Utilisez uniquement des cibles de confiance. Chaque serveur sollicité reçoit le corps initial et Authorization ou x-api-key. Aucune télémétrie.** Après envoi du POST, le basculement exige --shared-idempotency et une déduplication commune par Idempotency-Key entre serveurs de confiance.

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md)

Deux appels réels à la Responses API ont renvoyé OK. Les durées en direct et avec basculement incluent la latence du fournisseur et restent des mesures ponctuelles.

2026-12-22 · codex/gpt-6.2-sol · HTTP 200 × 2 · 1.71 s / 8.91 s · input 5507 + output 5 · HTTP 400 ≤ 3 ms · x-should-retry: false


- **Quotas** — Limite la taille du corps par requête et le cumul des octets et des requêtes par X-Kestrel-Task-Id. La réponse HTTP 400 indique dans error.message l’option à modifier et fournit reason, estimate et limit.
- **Blocage des doublons** — Au-delà du seuil dans la fenêtre prévue, les requêtes de méthode, chemin, paramètres, identifiants, tâche et corps identiques sont bloquées avant transmission (duplicate_request).
- **JSON / SSE** — L’ordre des octets JSON et SSE est préservé. Une fin tool_calls sans fragment d’appel d’outil ou une déconnexion du serveur interrompt le flux avec une erreur. Un flux commencé n’est jamais relancé.

> Les quotas portent sur le nombre de requêtes et les octets du corps. Octets de sortie et jetons déclarés servent aux statistiques. Les estimations ne chiffrent ni facture ni économies. La mémoire est vidée au redémarrage. Maximum de 4096 tâches et 4096 empreintes actives. Aucune authentification intégrée ni répartition de charge.



<a id="start"></a>

## Démarrage rapide

### 1. Installation

Linux x86_64 · macOS arm64 — Le script vérifie la dernière version avec .sha256 et l’installe dans ~/.local/bin.

```sh
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh
kestrel --version
```

Si nécessaire, ajoutez `~/.local/bin` avec la commande `export PATH=...` affichée. Pour fixer la version, utilisez `... | sh -s -- v0.5.1`

Windows x86_64 — Téléchargez le ZIP et le fichier .sha256 puis vérifiez avec Get-FileHash. [Déploiement](docs/deployment.md#install-a-github-release)

Compiler avec Rust stable et Cargo — `cargo install --locked --git https://github.com/wunianze666-netizen/kestrel`

### 2. Configurer et démarrer

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` écrit `~/.config/kestrel/kestrel.env`, le profil Codex et la configuration OpenCode dans le même dossier, puis indique la suite. Omettez `/v1` dans l’URL de base, les clients envoient déjà `/v1/...`. `kestrel serve` écrit une ligne JSON par requête sur stderr.

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz renvoie 200 ok si la passerelle fonctionne, sans vérifier le serveur cible ni les identifiants.

Kestrel transmet les noms de modèles et /v1/models tels quels. Aucun catalogue à synchroniser, marché d’extensions, MCP Hub ou classement automatique. Une API suffit, avec séparation par protocole si nécessaire.



### 3. Connecter les clients

Utilisez uniquement des cibles de confiance. Chaque serveur sollicité reçoit le corps initial et Authorization ou x-api-key. Aucune télémétrie.

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

Copiez le profil généré dans le dossier de configuration de Codex.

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

Vous pouvez aussi intégrer `provider.kestrel` au fichier `opencode.json` du projet.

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

Choisissez un modèle disponible sur la cible pour Codex et OpenCode avec `kestrel init --model <name>`. Un échange en flux avec appel d’outil a été vérifié pour chaque client sur un serveur simulé local.

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### Quotas par tâche

`X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` — L’ID et les identifiants isolent chaque tâche. Sans ID, la limite individuelle et le blocage des doublons restent actifs. Envoyez l’en-tête une seule fois.

| CLI | X-Kestrel-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

### Docker

Compose publie uniquement sur la boucle locale de l’hôte (127.0.0.1:8787). Choisissez une cible accessible depuis le conteneur. Ajoutez une authentification et TLS avant toute exposition externe.

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[Déploiement](docs/deployment.md) · [Plateformes prises en charge](docs/support-matrix.md) · [Architecture](docs/architecture.md)

<a id="desktop"></a>

## Kestrel Desktop

[`app/`](app/) — L’application Tauri 2 démarre et arrête le même binaire kestrel et écrit la configuration comme kestrel init. Copiez les commandes de connexion et ajustez les quotas et la fenêtre de détection. Chaque seconde, le tableau de bord interroge GET /kestrel/status pour afficher les quotas, la connectivité, la latence p50/p99 et les dernières requêtes. Les refus apparaissent en rouge avec leur motif. Le thème suit le système et le bandeau propose huit langues.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop · Tableau de bord" width="900" />
</picture>

[Kestrel Desktop v0.5.1](https://github.com/wunianze666-netizen/kestrel/releases/tag/v0.5.1) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

Les programmes d’installation ne sont pas signés. macOS Gatekeeper et Windows SmartScreen peuvent afficher un avertissement.

### Compilation locale

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — Ces commandes testent l’interface sans fenêtre, avec Chrome en mode sans interface et des données simulées pour les captures. Dans `app/src-tauri`, `cargo test` vérifie l’initialisation, le démarrage, l’état et l’arrêt du vrai binaire.

### `GET /kestrel/status`

Le client et `Host` doivent être sur la boucle locale, sinon le serveur renvoie `403` contre le rebinding DNS. Aucune clé, aucun corps, paramètre de requête ou texte du modèle. Test TCP toutes les 10 s, latence des seules requêtes transmises et historique des 200 dernières.

- `version`, `uptime_s`, `config` (`listen`, `upstream`, Quotas)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`

<a id="help"></a>

## Dépannage

Les clients interprètent 429 comme une limitation de débit et réessaient ou masquent le motif. Kestrel répond donc par 400 en cas de refus. `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | Cause et solution |
| --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | Configuration absente. `kestrel init --upstream <URL>` · `KESTREL_UPSTREAM` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | Port occupé. Arrêtez l’autre processus ou modifiez le port et l’URL du client. `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | Retirez le suffixe `/v1`. `--upstream` |
| `upstream_unreachable` · stderr → `502 Kestrel: could not connect to the upstream ...` | Démarrez le serveur ou corrigez son URL. Pour réessayer `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | Résumez la conversation ou augmentez la limite (premier échange Claude Code ≈ 90 KB). `--max-request-bytes` ≤ 64 MiB |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | Quota épuisé. Utilisez un nouvel ID ou augmentez les limites. `X-Kestrel-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | Quatre envois identiques en 2 s. Vérifiez la boucle de tentatives, augmentez le seuil ou désactivez la détection. `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | Corrigez la valeur et ne répétez pas l’en-tête. `X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## Performances

Apple M5 avec réponse locale simulée immédiate, hors temps de traitement du modèle. Le schéma est illustratif. Médiane de trois exécutions en mode release, en direct ou via Kestrel vers le simulateur dans le même processus. Un bloc par événement SSE.

Apple M5 (10 cœurs) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.5.1 ↗](docs/releases/v0.5.1.md#local-verification)

| API | p50 Direct | p50 Kestrel | p99 Direct | p99 Kestrel | Débit (Direct) | Débit (Kestrel) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Avec les réglages par défaut, 200 requêtes de chauffe puis 2000 en série. Débit sur 32 connexions simultanées pendant 5 s sans détection des doublons, car le seuil est de 4096 corps distincts en 2 s (environ 2000/s). `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.8 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## Paramètres

Priorité décroissante — CLI → `KESTREL_*` → `$KESTREL_CONFIG` (`~/.config/kestrel/kestrel.env`, `KEY=VALUE`) · `kestrel serve --help`

| Option | Variable d’environnement | Valeur par défaut |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | obligatoire |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 pour désactiver) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

## Confidentialité et limites

- Les journaux JSON sur stderr (request, response_usage) excluent paramètres de requête, corps, invites, texte du modèle, identifiants d’accès et ID de tâche bruts.
- Basculement dans l’ordre uniquement en cas d’échec de connexion, délai dépassé, HTTP 429/5xx ou quota explicitement épuisé (402/422). Jamais après le début du flux ni sur un HTTP 200 vide. Le premier serveur peut avoir traité la requête malgré le délai dépassé. Après envoi du POST, le basculement exige --shared-idempotency et une déduplication commune par Idempotency-Key entre serveurs de confiance.
- L’analyse de l’usage lit au plus 1 MiB de JSON non compressé. Chaque événement SSE est limité à 1 MiB. Un flux compressé entraîne unsupported_sse_encoding.
- HTTP → `x-kestrel-estimate-bytes`, `x-kestrel-limit-bytes` · `X-Kestrel-Task-Id` → `x-kestrel-task-requests`, `x-kestrel-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## Tests

```sh
cargo test --offline --locked
```

Après installation des dépendances, les tests locaux rejouent de vraies requêtes clientes sans modèle ni accès Internet. [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## Site statique et régénération des ressources

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

Aucune police externe, aucun script tiers ni traceur.

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`

- `python3 scripts/brand/hero.py`
- `sh scripts/brand/export.sh` (Chrome)
- `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`

[MIT](LICENSE)
