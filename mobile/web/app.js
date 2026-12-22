const token = location.hash.slice(1);
history.replaceState(null, "", "/");
const el = id => document.getElementById(id);
const zh = navigator.language.startsWith("zh");
if (zh) {
  document.documentElement.lang = "zh";
  const labels = {label:"网关 · 只读", route:"最近使用的上游", uptime:"运行时长", switches:"故障转移", refresh:"刷新", revoke:"撤销访问", note:"扫描新二维码配对。离线时仅保留界面。"};
  for (const [id, label] of Object.entries(labels)) el(id).textContent = label;
}
navigator.serviceWorker?.register("/sw.js");
let pending = 0;
async function update(action, body) {
  const request = ++pending;
  for (const id of ["host","seconds","count"]) el(id).textContent = "—";
  const status = (en, cn) => { if (request === pending) el("state").textContent = zh ? cn : en; };
  try {
    if (action) {
      const r = await fetch(action, {method:"POST",body});
      if (!r.ok) return status("Pair again", "请重新配对");
      if (action === "/revoke") return status("Revoked", "已撤销");
    }
    const r = await fetch("/status", {cache:"no-store"});
    if (r.status === 403) return status("Pair to begin", "请扫码配对");
    if (!r.ok) return status("Gateway unavailable", "网关不可用");
    const data = await r.json();
    if (request !== pending) return;
    status("Connected", "已连接");
    el("host").textContent = data.host ?? "—";
    el("seconds").textContent = data.uptime + " s";
    el("count").textContent = data.failovers;
  } catch { status("Offline", "离线"); }
}
el("refresh").onclick = () => update();
el("revoke").onclick = () => update("/revoke");
window.addEventListener("offline", () => update());
window.addEventListener("online", () => update());
update(token ? "/pair" : null, token);
