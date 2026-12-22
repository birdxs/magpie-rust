const token = location.hash.slice(1);
history.replaceState(null, "", "/");
const el = id => document.getElementById(id);
const zh = navigator.language.startsWith("zh");
if (zh) {
  document.documentElement.lang = "zh";
  const labels = {recent:"最近请求",rate:"成功率",pause:"暂停",resume:"恢复",trip:"熔断",label:"网关 · 局域网", route:"最近使用的上游", uptime:"运行时长", switches:"故障转移", refresh:"刷新", revoke:"撤销访问", note:"扫描新二维码配对。离线时仅保留界面。"};
  for (const [id, label] of Object.entries(labels)) el(id).textContent = label;
}
navigator.serviceWorker?.register("/sw.js");
const stats = WebAssembly.instantiateStreaming(fetch("/stats.wasm"))
  .then(({instance}) => instance.exports).catch(() => null);
let pending = 0;
async function update(action, body) {
  const request = ++pending;
  el("controls").hidden = true;
  for (const id of ["host","seconds","count","requests","percent"]) el(id).textContent = "—";
  const status = (en, cn) => { if (request === pending) el("state").textContent = zh ? cn : en; };
  try {
    if (action) {
      const r = await fetch(action, {method:"POST",body});
      if (r.status === 503) return status("Control unconfirmed", "操作未确认");
      if (!r.ok) return status("Pair again", "请重新配对");
      if (action === "/revoke") return status("Revoked", "已撤销");
    }
    const r = await fetch("/status", {cache:"no-store"});
    if (r.status === 403) return status("Pair to begin", "请扫码配对");
    if (!r.ok) return status("Gateway unavailable", "网关不可用");
    const data = await r.json();
    const wasm = await stats;
    if (request !== pending) return;
    const modes = {active:["Connected","已连接"], paused:["Paused","已暂停"], open:["Circuit open","已熔断"]};
    status(...modes[data.mode]);
    el("controls").hidden = !data.controls;
    el("requests").textContent = data.requests;
    if (wasm && data.requests) el("percent").textContent = wasm.success_percent(data.requests, data.errors) + "%";
    el("host").textContent = data.host ?? "—";
    el("seconds").textContent = data.uptime + " s";
    el("count").textContent = data.failovers;
  } catch { status("Offline", "离线"); }
}
for (const action of ["pause","resume","trip"]) el(action).onclick = () => update("/"+action);
el("refresh").onclick = () => update();
el("revoke").onclick = () => update("/revoke");
window.addEventListener("offline", () => update());
window.addEventListener("online", () => update());
update(token ? "/pair" : null, token);
