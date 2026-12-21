import { beforeEach, describe, expect, it } from "vitest";
import { createBridge } from "../ui/src/bridge.js";
import { bytes, ms, percent } from "../ui/src/format.js";
import { initialLocale, messages, systemLocale, translate } from "../ui/src/i18n.js";
import { snippets } from "../ui/src/snippets.js";
import { firstRunMock, runningMock } from "./mock-status.js";

globalThis.__KESTREL_NO_AUTOSTART__ = true;
const { createApp } = await import("../ui/src/main.js");

const memoryStorage = () => {
  const data = new Map();
  return { getItem: (k) => data.get(k) ?? null, setItem: (k, v) => data.set(k, v) };
};

async function mount(mock, languages = ["en-US"]) {
  document.body.innerHTML = '<div id="root"></div>';
  const root = document.getElementById("root");
  const app = createApp(root, { bridge: createBridge(mock), storage: memoryStorage(), languages, pollMs: 0 });
  await app.start();
  return { app, root };
}

describe("i18n", () => {
  it("uses Simplified Chinese for any zh system language, English otherwise", () => {
    expect(systemLocale(["zh-CN"])).toBe("zh-CN");
    expect(systemLocale(["zh-Hans-CN", "en"])).toBe("zh-CN");
    expect(systemLocale(["fr-FR", "en-US"])).toBe("en");
    expect(systemLocale([])).toBe("en");
  });
  it("prefers a saved choice over the system language", () => {
    const storage = memoryStorage();
    storage.setItem("kestrel.locale", "zh-CN");
    expect(initialLocale(storage, ["en-US"])).toBe("zh-CN");
  });
  it("has the same keys in both languages", () => {
    expect(Object.keys(messages["zh-CN"]).sort()).toEqual(Object.keys(messages.en).sort());
  });
  it("fills placeholders", () => {
    expect(translate("en", "running", { address: "127.0.0.1:8787" })).toBe("Running on 127.0.0.1:8787");
  });
});

describe("format", () => {
  it("formats bytes, durations and percentages", () => {
    expect(bytes(512)).toBe("512 B");
    expect(bytes(1048576)).toBe("1.0 MiB");
    expect(ms(0.21)).toBe("210 µs");
    expect(ms(412.6)).toBe("413 ms");
    expect(percent(29, 32)).toBe(91);
    expect(percent(40, 32)).toBe(100);
  });
});

describe("client snippets", () => {
  it("match the README setup for each client", () => {
    const [claude, codex, opencode] = snippets({ listen: "127.0.0.1:9000", model: "m", configDir: "~/.config/kestrel" });
    expect(claude.code).toContain("ANTHROPIC_BASE_URL=http://127.0.0.1:9000");
    expect(codex.code).toContain("kestrel.config.toml");
    expect(codex.code).toContain("codex --profile kestrel");
    expect(opencode.code).toContain("OPENCODE_CONFIG=~/.config/kestrel/opencode.json");
  });
});

describe("app", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
  });

  it("shows the setup wizard on first run, then the client commands", async () => {
    const { root } = await mount(firstRunMock);
    expect(root.querySelector('[data-testid="wizard"]')).not.toBeNull();
    expect(root.querySelector('[data-action="toggle"]').disabled).toBe(true);
    const form = root.querySelector('[data-form="setup"]');
    form.querySelector('[name="upstream"]').value = "http://127.0.0.1:8080";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="connect"]')).not.toBeNull();
    expect(root.textContent).toContain("ANTHROPIC_BASE_URL=http://127.0.0.1:8787");
    expect(root.textContent).toContain("~/.config/kestrel/kestrel.env");
  });

  it("starts and stops the gateway", async () => {
    const { root } = await mount({ ...runningMock, running: false });
    expect(root.querySelector('[data-testid="not-running"]')).not.toBeNull();
    root.querySelector('[data-action="toggle"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="gateway-state"]').textContent).toContain("Running on 127.0.0.1:8787");
    root.querySelector('[data-action="toggle"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="gateway-state"]').textContent).toBe("Stopped");
  });

  it("renders budgets, upstream, latency and blocked requests in red with the reason", async () => {
    const { root } = await mount(runningMock);
    expect(root.querySelectorAll('[data-testid="task"]')).toHaveLength(3);
    const bars = [...root.querySelectorAll('[role="progressbar"]')].map((b) => b.getAttribute("aria-valuenow"));
    expect(bars).toContain("100");
    expect(root.querySelector(".meter span.full")).not.toBeNull();
    expect(root.querySelector('[data-testid="upstream"]').textContent).toContain("Reachable");
    expect(root.querySelector('[data-testid="latency"]').textContent).toContain("p50 413 ms");
    const blocked = root.querySelectorAll("tr.blocked");
    expect(blocked).toHaveLength(2);
    expect(blocked[0].textContent).toContain("blocked: duplicate_request");
    expect(root.querySelectorAll('[data-testid="request-row"]')).toHaveLength(5);
  });

  it("switches language by hand and follows the system language by default", async () => {
    const zh = await mount(runningMock, ["zh-CN"]);
    expect(zh.root.textContent).toContain("任务预算");
    const select = zh.root.querySelector('[data-action="locale"]');
    select.value = "en";
    select.dispatchEvent(new Event("change", { bubbles: true }));
    expect(zh.root.textContent).toContain("Task budgets");
    expect(document.documentElement.lang).toBe("en");
  });

  it("saves settings", async () => {
    const bridge = createBridge(runningMock);
    document.body.innerHTML = '<div id="root"></div>';
    const root = document.getElementById("root");
    const app = createApp(root, { bridge, storage: memoryStorage(), languages: ["en"], pollMs: 0 });
    await app.start();
    root.querySelector('[data-tab="settings"]').click();
    const form = root.querySelector('[data-form="settings"]');
    form.querySelector('[name="max_task_requests"]').value = "8";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.setup.settings.max_task_requests).toBe(8);
    expect(root.textContent).toContain("Restart the gateway to apply");
  });
});
