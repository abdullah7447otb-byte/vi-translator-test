#!/usr/bin/env python3
"""A translation drawn over the game's own text stays inside that text's box.

An instruction by the minimap ("Turn left at the lights") came out a third bigger than its English and
as wide as it liked, over the map. This draws such lines with the app's own drawing code (ui/common.js,
the "over the game's text" look) in a headless browser and fails when a box leaves its text's own box,
reaches the minimap beside it, or goes under 70 % of the size it started at.

    python3 tools/fit_over_test.py [chromium|webkit]
"""
import http.server, json, os, socketserver, sys, threading
from playwright.sync_api import sync_playwright

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UI = os.path.join(ROOT, "ui")
PAGE = """<!doctype html><html dir="rtl"><head><meta charset="utf-8"><link rel="stylesheet" href="fonts.css">
<style>html,body{margin:0;background:#223}#pic{position:relative;width:1920px;height:1080px;overflow:hidden}</style>
</head><body><div id="pic"></div><script src="/__c.js"></script><script src="common.js"></script></body></html>"""

CASES = [
    # (area id, English text box [x, y, w, h] as fractions, line height, Arabic[, True when it is too
    #  long for any fair fit and may be cut at a whole line with "…"])
    ("notes", [0.018, 0.655, 0.150, 0.024], 0.024, "انعطف يسارًا عند الإشارة"),
    ("notes", [0.018, 0.655, 0.150, 0.024], 0.024, "انعطف يسارًا عند الإشارة ثم واصل السير"),
    ("notes", [0.018, 0.655, 0.105, 0.024], 0.024, "انعطف يسارًا عند الإشارة ثم واصل السير حتى نهاية الشارع الطويل", True),
    ("notes", [0.018, 0.630, 0.160, 0.052], 0.024, "اتجه إلى الموقع المحدد على الخريطة وانتظر وصول لوسيا قبل أن تبدأ المهمة"),
    ("notes", [0.018, 0.560, 0.150, 0.110], 0.024, "اتجه إلى الموقع المحدد على الخريطة وانتظر وصول لوسيا قبل أن تبدأ المهمة ثم عد إلى السيارة"),
    ("prompts", [0.800, 0.700, 0.060, 0.022], 0.022, "اضغط مطولًا للخروج من المركبة والاحتماء خلفها فورًا", True),
    ("prompts", [0.800, 0.700, 0.120, 0.022], 0.022, "اضغط للتحدث مع البائع"),
    ("instructions", [0.380, 0.900, 0.240, 0.026], 0.026, "اذهب إلى السجن"),
]
# the minimap, bottom left of the picture (frame fractions)
MAP = [0.018, 0.700, 0.150, 0.260]

JS = """([id, tb, lh, ar, map]) => {
  const cfg = window.MOCK_CFG;
  const pic = document.getElementById('pic');
  pic.innerHTML = '';
  const W = 1920, H = 1080, k = 1;
  const a = Object.assign({}, (cfg.areas || []).find((x) => x.id === id) || { id, font_scale: 1, placement: 'above_text' }, { id });
  const opts = { more: { translation_cover: true } };
  const box = document.createElement('div');
  pic.appendChild(box);
  const ev = { segments: [[ar, null]], text_box: tb, line_h: lh };
  AS.drawLine(box, a, cfg.style, opts, cfg.area_fx || {}, ev, null, k, H, { W, H, ox: 0, oy: 0, areaW: a.w * W || 400, areaH: a.h * H || 60 });
  // (the size it starts at: the game's own line, by the app's rule for text over the game's)
  const start = AS.matchedPx(a, lh, H, AS.coverMatch(a));
  return new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => {
    const r = box.getBoundingClientRect();
    const m = lh * H;
    const room = { x: tb[0] * W - 0.65 * m, y: tb[1] * H - 0.35 * m, w: tb[2] * W + 1.3 * m, h: tb[3] * H + 0.7 * m };
    const inner = box.firstElementChild;
    const cut = box.scrollHeight > box.clientHeight + 1 || box.scrollWidth > box.clientWidth + 1 || !!(inner && inner.style.webkitLineClamp);
    done({ cut, r: [r.x, r.y, r.width, r.height], room: [room.x, room.y, room.w, room.h], start, size: parseFloat(box.style.fontSize), lineH: m,
           map: [map[0] * W, map[1] * H, map[2] * W, map[3] * H], scroll: box.scrollHeight });
  })));
}"""


def main():
    kind = sys.argv[1] if len(sys.argv) > 1 else "chromium"

    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **k):
            super().__init__(*a, directory=UI, **k)

        def log_message(self, *a):
            pass

        def do_GET(self):
            p = self.path.split("?")[0]
            if p in ("/", "/t.html"):
                return self.out(PAGE.encode(), "text/html; charset=utf-8")
            if p == "/__c.js":
                return self.out(open(os.path.join(ROOT, "tools", "ui_mock", "mockcfg.js"), "rb").read(), "text/javascript")
            return super().do_GET()

        def out(self, b, ct):
            self.send_response(200)
            self.send_header("Content-Type", ct)
            self.send_header("Content-Length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)

    srv = socketserver.ThreadingTCPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    bad = []
    with sync_playwright() as p:
        b = getattr(p, kind).launch()
        page = b.new_page(viewport={"width": 1920, "height": 1080})
        page.goto(f"http://127.0.0.1:{srv.server_address[1]}/t.html")
        page.evaluate("document.fonts.ready")
        page.evaluate("AS.setLang && AS.setLang('ar')")
        for i, case in enumerate(CASES):
            aid, tb, lh, ar = case[:4]
            may_cut = len(case) > 4 and case[4]
            o = page.evaluate(JS, [aid, tb, lh, ar, MAP])
            x, y, w, h = o["r"]
            rx, ry, rw, rh = o["room"]
            mx, my, mw, mh = o["map"]
            why = []
            # (its width: the text's box, and half as much again at the most)
            if w > rw * 1.5 + 2:
                why.append(f"wider than its text's box and a half ({w:.0f} > {rw * 1.5:.0f})")
            if o["cut"] and not may_cut:
                why.append("its text is cut")
            # (its height: the text's box, and 12 % more at the most)
            if h > max(rh, o["lineH"] * 1.2) * 1.12 + 3:
                why.append(f"taller than its text's box ({h:.0f} > {rh:.0f})")
            if o["size"] < o["start"] * 0.7 - 0.1:
                why.append(f"smaller than 70 % of its size ({o['size']:.1f} of {o['start']:.1f})")
            if o["start"] > o["lineH"] * 1.25:
                why.append(f"starts bigger than the game's text ({o['start']:.1f} px for a {o['lineH']:.1f} px line)")
            if x < mx + mw and x + w > mx and y < my + mh and y + h > my:
                why.append("over the minimap")
            print(f"{'FAIL' if why else 'ok  '} {aid:13} text {tb[2]*1920:.0f}x{tb[3]*1080:.0f} -> box {w:.0f}x{h:.0f} at {o['size']:.1f}px (from {o['start']:.1f}) {'; '.join(why)}")
            if why:
                bad.append(i)
            page.screenshot(path=f"/tmp/fit_over_{i}.png", clip={"x": max(0, rx - 60), "y": max(0, ry - 60), "width": rw + 400, "height": rh + 200})
        b.close()
    srv.shutdown()
    if bad:
        sys.exit(f"{len(bad)} of {len(CASES)} lines left their text's box")
    print(f"all {len(CASES)} lines stay inside their text's box")


if __name__ == "__main__":
    main()
