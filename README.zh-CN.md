# Kestrel（中文）

**本地运行的 Rust AI 网关，转发 OpenAI-compatible 请求，提供预算护栏、重复请求阻断和 SSE 流式协议保护。**

[English](README.md) · [官网](https://wunianze666-netizen.github.io/kestrel/) · [离线演示](demo/index.html) · [Releases](https://github.com/wunianze666-netizen/kestrel/releases) · [CI](.github/workflows/ci.yml) · [MIT 许可证](LICENSE)

![Kestrel 控制台（演示数据）](assets/console.svg)

> Kestrel 统计的是**请求体字节数**，以及上游主动报告的模型 token。这些都是用于护栏的用量估算，不是真实账单，也不代表费用。

Kestrel 不是 Magpie 的完整替代品。它只覆盖本地转发、预算、重复阻断和 SSE 检查。默认只监听本机 `127.0.0.1`，不记录完整 prompt 或请求体。

## 安装

需要 Rust 工具链（edition 2024）和 Cargo。

```sh
git clone https://github.com/wunianze666-netizen/kestrel.git && cd kestrel
cargo build --release --locked
```

也可以直接用 `cargo install --path . --locked`，把二进制装到 `~/.cargo/bin`。

Linux x86_64 和 macOS arm64 可以安装 [GitHub Release](https://github.com/wunianze666-netizen/kestrel/releases) 预编译版本，脚本会校验 `.sha256` 后装到 `~/.local/bin`：

```sh
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh             # 最新版本
curl -fsSL https://raw.githubusercontent.com/wunianze666-netizen/kestrel/main/scripts/install.sh | sh -s v0.1.1  # 指定版本
```

如果提示 `~/.local/bin` 不在 `PATH` 中，按提示执行那行 `export PATH=...`。

Docker Compose 只在宿主机回环地址 `127.0.0.1:8787` 上发布端口：

```sh
KESTREL_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

更多预编译安装、容器和健康检查细节见[部署说明](docs/deployment.md)，各平台的验证范围见[支持矩阵](docs/support-matrix.md)。

## 最小命令

```sh
kestrel init --upstream http://127.0.0.1:8080   # 写入 ~/.config/kestrel/kestrel.env 和 Codex、OpenCode 配置
kestrel serve                                   # 监听 http://127.0.0.1:8787
```

把客户端的 base URL 指向 `http://127.0.0.1:8787`（Codex 和 OpenCode 用 `http://127.0.0.1:8787/v1`）。三种客户端的具体配置见 [README.md](README.md#3-point-your-agent-at-kestrel)。上游地址不要带 `/v1`，客户端路径和查询串会接在上游基地址之后。

## 配置示例

参数优先级为 CLI 参数、`KESTREL_*` 环境变量、配置文件（`$KESTREL_CONFIG`，默认 `~/.config/kestrel/kestrel.env`）：

```sh
export KESTREL_UPSTREAM=http://127.0.0.1:8080
export KESTREL_LISTEN=127.0.0.1:8787
export KESTREL_MAX_TASK_REQUESTS=16
export KESTREL_DUPLICATE_WINDOW_MS=2000
kestrel serve
```

| CLI 参数 | 环境变量 | 默认值 |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | 必填 |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000（0 表示关闭） |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

任务级预算需要请求带上 `X-Kestrel-Task-Id`。标识由 1 到 64 个 ASCII 字母、数字、点、连字符或下划线组成，无效标识返回 400。

```sh
curl -s http://127.0.0.1:8787/v1/chat/completions \
  -H "Authorization: Bearer $YOUR_KEY" \
  -H "X-Kestrel-Task-Id: refactor-42" \
  -H "Content-Type: application/json" \
  -d '{"model":"local","messages":[{"role":"user","content":"hi"}]}'
```

## 默认本机绑定

默认监听 `127.0.0.1:8787`，只接受本机连接。端口被占用时会提示改用 `--listen`；传 `--listen 127.0.0.1:0` 可让系统分配端口。如需监听其他地址，必须显式设置 `--listen`。网关本身没有鉴权，绑定到非回环地址前请自行评估风险。

## 隐私边界

- Kestrel 不读取密钥文件。`Authorization` 或 `x-api-key` 由客户端请求头传入，并原样转发给上游。
- stderr 日志只记录时间、路径、状态码、估算字节、尝试次数、错误原因和响应用量，不记录查询串、请求体、`Authorization`、`x-api-key`、原始任务标识和模型文本。
- 任务与客户端凭据（`Authorization` 和 `x-api-key`）绑定隔离，响应统计用进程内编号关联任务。
- 网关只向 `--upstream` 指定的地址发请求，没有遥测，也没有其他外部连接。

## 行为说明

- **单请求预算**：按请求体字节计量。正常转发的响应带 `x-kestrel-estimate-bytes` 和 `x-kestrel-limit-bytes`。超限返回 400 和 `x-should-retry: false`，错误 JSON 含可读的 `error.message`（说明该调哪个参数）以及 `reason`、`estimate`、`limit` 和 `unit`。返回 400 而不是 429，是因为 Claude Code、Codex 和 OpenCode 会把 429 当作上游限流反复重试或隐藏原因。没有 Content-Length 时，拒绝响应里的字节估算是已知下界。
- **任务预算**：同一任务的并发请求共用累计请求次数和请求体字节额度。额度在连接上游前扣除，连接失败后不退回。被预算或重复检测拒绝的请求不计入额度。超限时 `reason` 为 `task_requests_exceeded` 或 `task_input_bytes_exceeded`。
- **重复阻断**：摘要由方法、路径与查询串、客户端凭据（`Authorization` 和 `x-api-key`）、任务身份和原始请求体组成。窗口从首次收到该摘要时起算，达到 `--max-identical-requests` 后返回 400（`duplicate_request`）。最多跟踪 4096 个活跃摘要，容量用尽时返回 `duplicate_tracker_capacity`。
- **重试**：只有上游连接失败会重试，次数同时受 `--max-attempts` 和 `1 + --retries` 约束，耗尽后返回带计数的 502。上游的 HTTP 错误码和响应体原样转发。
- **SSE 保护**：逐事件转发，保留原始字节顺序。如果某个 choice 以 `tool_calls` 结束但没有可用的工具增量，网关会丢弃该结束事件，并以响应体错误中断连接（`empty_tool_calls`）。上游中途断开也会以响应体错误传给客户端。流开始后不再重试。
- **用量统计**：stderr 的 `response_usage` 事件记录写出的响应体字节数、响应是否完整、上游报告的 token，以及任务累计值。缺失字段记为 `null`。输出字节和 token 只做统计，不参与额度判断。

## 当前限制

- 所有状态只存在进程内存中，重启即清零。最多接纳 4096 个任务。
- 预算单位是请求体字节，不是 token，也不是金额。
- JSON 用量解析最多检查 1 MiB 未压缩响应体。SSE 要求未压缩，且单个事件不超过 1 MiB，压缩的 SSE 会返回 `unsupported_sse_encoding`。
- 没有 GUI、没有持久化、没有多上游路由或负载均衡，也不自带鉴权。
- 不是 Magpie 的完整替代品。

## 测试

```sh
cargo test --offline --locked
```

`tests/gateway.rs` 中的集成测试只连接本机 mock 上游。依赖下载后，测试不需要互联网或模型。

## 官网

静态官网在 [`site/`](site/index.html)，是单个内嵌 CSS/SVG 的 HTML 文件，不加载外部字体、脚本或发起网络请求。仓库启用 GitHub Pages 后，[Pages workflow](.github/workflows/pages.yml) 会连同 [`assets/social-preview.png`](assets/social-preview.png) 一起发布。
