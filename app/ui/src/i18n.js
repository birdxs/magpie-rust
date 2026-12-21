// English and Simplified Chinese UI strings. The system language picks the
// default; the user can override it, and the choice is stored locally.

export const messages = {
  en: {
    appName: "Kestrel Desktop",
    tabDashboard: "Dashboard",
    tabSetup: "Connect clients",
    tabSettings: "Settings",
    start: "Start gateway",
    stop: "Stop gateway",
    starting: "Starting…",
    running: "Running on {address}",
    stopped: "Stopped",
    language: "Language",
    wizardTitle: "Set up Kestrel",
    wizardIntro: "Kestrel forwards to one upstream API. Enter its base URL without /v1, for example https://api.anthropic.com or http://127.0.0.1:8080.",
    upstreamUrl: "Upstream URL",
    listenAddress: "Listen address",
    model: "Model for Codex and OpenCode",
    saveAndContinue: "Save and continue",
    saved: "Saved {path}",
    connectTitle: "Point your agents at Kestrel",
    connectIntro: "Keys stay in the client. Kestrel passes x-api-key and Authorization through unchanged.",
    copy: "Copy",
    copied: "Copied",
    upstream: "Upstream",
    reachable: "Reachable",
    unreachable: "Unreachable",
    unknown: "Checking…",
    connectTime: "connect {ms} ms",
    latency: "Latency",
    latencyValue: "p50 {p50} · p99 {p99}",
    noSamples: "no forwarded requests yet",
    uptime: "Uptime",
    tasks: "Task budgets",
    noTasks: "No tasks yet. Send X-Kestrel-Task-Id to get a per-task budget.",
    requests: "requests",
    inputBytes: "input bytes",
    remaining: "{n} left",
    recent: "Recent requests",
    noRequests: "No requests yet.",
    colTime: "Time",
    colMethod: "Method",
    colPath: "Path",
    colStatus: "Status",
    colDuration: "Duration",
    colResult: "Result",
    forwarded: "forwarded",
    blocked: "blocked: {reason}",
    settingsTitle: "Gateway settings",
    settingsIntro: "Saved to the Kestrel config file. Restart the gateway to apply.",
    maxRequestBytes: "Max request body (bytes)",
    maxTaskRequests: "Requests per task",
    maxTaskInputBytes: "Input bytes per task",
    duplicateWindowMs: "Duplicate window (ms, 0 disables)",
    maxIdenticalRequests: "Identical requests allowed in window",
    maxAttempts: "Max connection attempts",
    retries: "Retries after connect failure",
    saveSettings: "Save settings",
    restartToApply: "Saved. Restart the gateway to apply.",
    gatewayNotRunning: "Start the gateway to see live status.",
    errorPrefix: "Error: {message}",
  },
  "zh-CN": {
    appName: "Kestrel 桌面版",
    tabDashboard: "面板",
    tabSetup: "接入客户端",
    tabSettings: "设置",
    start: "启动网关",
    stop: "停止网关",
    starting: "正在启动…",
    running: "运行中：{address}",
    stopped: "已停止",
    language: "语言",
    wizardTitle: "设置 Kestrel",
    wizardIntro: "Kestrel 转发到一个上游 API。填写不带 /v1 的基地址，例如 https://api.anthropic.com 或 http://127.0.0.1:8080。",
    upstreamUrl: "上游地址",
    listenAddress: "监听地址",
    model: "Codex 和 OpenCode 使用的模型",
    saveAndContinue: "保存并继续",
    saved: "已写入 {path}",
    connectTitle: "让客户端经过 Kestrel",
    connectIntro: "密钥留在客户端，Kestrel 原样转发 x-api-key 和 Authorization。",
    copy: "复制",
    copied: "已复制",
    upstream: "上游",
    reachable: "可连接",
    unreachable: "不可达",
    unknown: "检测中…",
    connectTime: "连接 {ms} ms",
    latency: "延迟",
    latencyValue: "p50 {p50} · p99 {p99}",
    noSamples: "还没有转发过的请求",
    uptime: "运行时长",
    tasks: "任务预算",
    noTasks: "还没有任务。请求带上 X-Kestrel-Task-Id 即可获得任务级预算。",
    requests: "请求数",
    inputBytes: "请求体字节",
    remaining: "剩余 {n}",
    recent: "最近请求",
    noRequests: "还没有请求。",
    colTime: "时间",
    colMethod: "方法",
    colPath: "路径",
    colStatus: "状态码",
    colDuration: "耗时",
    colResult: "结果",
    forwarded: "已转发",
    blocked: "已拦截：{reason}",
    settingsTitle: "网关参数",
    settingsIntro: "保存到 Kestrel 配置文件，重启网关后生效。",
    maxRequestBytes: "单请求最大字节",
    maxTaskRequests: "每个任务的请求数",
    maxTaskInputBytes: "每个任务的请求体字节",
    duplicateWindowMs: "重复窗口（毫秒，0 表示关闭）",
    maxIdenticalRequests: "窗口内允许的相同请求数",
    maxAttempts: "最大连接尝试次数",
    retries: "连接失败后的重试次数",
    saveSettings: "保存设置",
    restartToApply: "已保存，重启网关后生效。",
    gatewayNotRunning: "启动网关后显示实时状态。",
    errorPrefix: "出错：{message}",
  },
};

export const LOCALES = ["en", "zh-CN"];
const STORAGE_KEY = "kestrel.locale";

/** Picks zh-CN for any Chinese system language, English otherwise. */
export function systemLocale(languages = globalThis.navigator?.languages ?? []) {
  return languages.some((lang) => /^zh\b/i.test(lang)) ? "zh-CN" : "en";
}

export function initialLocale(storage = globalThis.localStorage, languages) {
  const saved = storage?.getItem(STORAGE_KEY);
  return LOCALES.includes(saved) ? saved : systemLocale(languages);
}

export function saveLocale(locale, storage = globalThis.localStorage) {
  storage?.setItem(STORAGE_KEY, locale);
}

export function translate(locale, key, vars = {}) {
  const text = messages[locale]?.[key] ?? messages.en[key] ?? key;
  return text.replace(/\{(\w+)\}/g, (_, name) => String(vars[name] ?? ""));
}
