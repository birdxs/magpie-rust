"""Writes assets/hero.svg and assets/hero-dark.svg from one layout.

Run: python3 scripts/brand/hero.py
Numbers are from the overhead benchmark in README.md (examples/overhead.rs).
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
MARK = (ROOT / "assets/logo-mark.svg").read_text()
MARK_BODY = MARK[MARK.index("<rect"):MARK.rindex("</svg>")]
MARK_BODY = "\n".join(l for l in MARK_BODY.splitlines() if "<!--" not in l)

THEMES = {
    "hero.svg": dict(bg="#FBF7F1", panel="#FFFFFF", line="#E4DACB", text="#1C2733", muted="#55606B",
                     accent="#C4521F", ok="#1A7F37", err="#B42318", flow="#7E93A8", chip="#F3EBDF"),
    "hero-dark.svg": dict(bg="#0F1620", panel="#17212C", line="#2C3A49", text="#F5E6CF", muted="#A9B4BF",
                          accent="#EE8A4E", ok="#3FB950", err="#FF7B72", flow="#7E93A8", chip="#1F2B38"),
}
FONT = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
CLIENTS = [("Claude Code", "Anthropic Messages · x-api-key"),
           ("Codex", "OpenAI Responses · Bearer"),
           ("OpenCode", "Chat Completions · Bearer")]
STATS = [("+51 µs", "p50 added · JSON"), ("+82 µs", "p50 added · SSE"),
         ("15.3k / 7.4k", "req/s JSON / SSE"), ("3.6–5.8 MiB", "resident memory")]


def svg(t):
    out = [f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 530" width="1200" height="530" role="img" aria-labelledby="title desc">
  <title id="title">Kestrel: Claude Code, Codex and OpenCode pass through Kestrel on 127.0.0.1 before reaching the upstream API</title>
  <desc id="desc">Three client boxes on the left flow into the Kestrel gateway in the middle, which checks request budget, task budget, duplicates and SSE streams, then forwards to one upstream on the right. Over-budget requests are stopped with HTTP 400 and a message naming the flag to change. Measured overhead on an Apple M5 with a local mock upstream: p50 added latency 51 microseconds for JSON and 82 for SSE, throughput 15.3 thousand and 7.4 thousand requests per second, memory 3.6 to 5.8 MiB.</desc>
  <defs>
    <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
      <path d="M0 0 L10 5 L0 10 Z" fill="{t['flow']}"/>
    </marker>
    <marker id="stop" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">
      <path d="M0 0 L10 5 L0 10 Z" fill="{t['err']}"/>
    </marker>
  </defs>
  <rect width="1200" height="530" rx="24" fill="{t['bg']}"/>
  <g font-family="{FONT}">
    <text x="60" y="74" font-size="34" font-weight="700" fill="{t['text']}">Hover over every request before it reaches the model.</text>
    <text x="60" y="108" font-size="18" fill="{t['muted']}">Local Rust gateway · budgets · duplicate blocking · SSE checks · listens on 127.0.0.1:8787</text>
''']
    # clients
    for i, (name, api) in enumerate(CLIENTS):
        y = 160 + i * 92
        out.append(f'''    <rect x="60" y="{y}" width="296" height="68" rx="12" fill="{t['panel']}" stroke="{t['line']}"/>
    <text x="82" y="{y + 30}" font-size="20" font-weight="600" fill="{t['text']}">{name}</text>
    <text x="82" y="{y + 52}" font-size="12.5" font-family="{MONO}" fill="{t['muted']}">{api}</text>
    <path d="M356 {y + 34} C 392 {y + 34}, 392 284, 418 284" fill="none" stroke="{t['flow']}" stroke-width="2.5" marker-end="url(#arrow)"/>''')
    # gateway
    out.append(f'''    <rect x="424" y="150" width="352" height="268" rx="18" fill="{t['panel']}" stroke="{t['accent']}" stroke-width="2.5"/>
    <g transform="translate(446 170) scale(0.8125)">
{MARK_BODY}
    </g>
    <text x="510" y="198" font-size="26" font-weight="700" fill="{t['accent']}">kestrel</text>
    <text x="510" y="220" font-size="13.5" font-family="{MONO}" fill="{t['muted']}">127.0.0.1:8787</text>''')
    checks = ["request bytes ≤ --max-request-bytes", "task budget per X-Kestrel-Task-Id",
              "identical requests in 2 s window", "SSE tool calls and disconnects"]
    for i, c in enumerate(checks):
        y = 262 + i * 34
        out.append(f'''    <path d="M450 {y - 5} l5 5 l10 -11" fill="none" stroke="{t['ok']}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>
    <text x="476" y="{y}" font-size="15.5" fill="{t['text']}">{c}</text>''')
    # upstream + rejection
    out.append(f'''    <path d="M776 250 L 868 250" fill="none" stroke="{t['flow']}" stroke-width="2.5" marker-end="url(#arrow)"/>
    <text x="792" y="238" font-size="13" font-family="{MONO}" fill="{t['muted']}">forward</text>
    <rect x="874" y="200" width="286" height="100" rx="12" fill="{t['panel']}" stroke="{t['line']}"/>
    <text x="894" y="236" font-size="20" font-weight="600" fill="{t['text']}">Upstream API</text>
    <text x="894" y="260" font-size="13.5" font-family="{MONO}" fill="{t['muted']}">one --upstream URL</text>
    <text x="894" y="282" font-size="13.5" font-family="{MONO}" fill="{t['muted']}">JSON or SSE, bytes unchanged</text>
    <path d="M776 366 L 868 366" fill="none" stroke="{t['err']}" stroke-width="2.5" stroke-dasharray="6 5" marker-end="url(#stop)"/>
    <text x="792" y="356" font-size="13" font-family="{MONO}" fill="{t['err']}">stop</text>
    <rect x="874" y="322" width="286" height="88" rx="12" fill="{t['panel']}" stroke="{t['err']}"/>
    <text x="894" y="352" font-size="14.5" font-weight="700" font-family="{MONO}" fill="{t['err']}">400 · x-should-retry: false</text>
    <text x="894" y="376" font-size="13.5" fill="{t['text']}">"over the per-request limit.</text>
    <text x="894" y="396" font-size="13.5" fill="{t['text']}">Raise --max-request-bytes"</text>''')
    # stats
    for i, (num, label) in enumerate(STATS):
        x = 60 + i * 272
        out.append(f'''    <rect x="{x}" y="444" width="252" height="62" rx="10" fill="{t['chip']}"/>
    <text x="{x + 18}" y="472" font-size="22" font-weight="700" fill="{t['accent']}">{num}</text>
    <text x="{x + 18}" y="494" font-size="13.5" fill="{t['muted']}">{label}</text>''')
    out.append(f'''    <text x="1160" y="434" font-size="12" text-anchor="end" fill="{t['muted']}">measured: Apple M5, local mock upstream, release build</text>
  </g>
</svg>
''')
    return "\n".join(out)


for name, theme in THEMES.items():
    (ROOT / "assets" / name).write_text(svg(theme))
    print("wrote assets/" + name)
