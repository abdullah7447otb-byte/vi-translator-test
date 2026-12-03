#!/usr/bin/env python3
"""The app's window opened in a real browser engine with the app's commands mocked (tools/ui_mock), in Arabic:
every tab opened, Barqawi's status lights and "why wasn't it translated?" list opened, a screenshot of each
saved, and the run fails on any script error or console error, on Windows wording in the Arabic window, or when
the new shell's parts are missing.

  python3 tools/ui_shell_check.py <schema.json> <out dir> [chromium|webkit]

<schema.json>: `cargo run --release --example schema_dump` in core/. On a Mac the engine to pass is webkit:
the app's own window is drawn by it there."""
import http.server, json, pathlib, re, socketserver, sys, threading
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
UI, MOCK = ROOT / "ui", ROOT / "tools" / "ui_mock"
D = json.load(open(sys.argv[1], encoding="utf-8"))
OUT = pathlib.Path(sys.argv[2]); OUT.mkdir(parents=True, exist_ok=True)
ENGINE = sys.argv[3] if len(sys.argv) > 3 else "chromium"

EXTRA = """
(function(){
 const inv=window.__TAURI__.core.invoke; const SC=%s; const DEF=%s;
 const R={
  settings_schema:()=>SC,
  get_config:async()=>{const c=Object.assign({},DEF,await inv('get_config'));c.window_title='PS5 — Barqawi';c.cards_in_place=true;c.barqawi_before={cards_in_place:false};return c;},
  list_fonts:()=>[{name:'Noto Sans Arabic Medium',covers:['ar']}],
  recent_lines:()=>[], list_recordings:()=>[], video_state:()=>null, glossary_built_in:()=>[{en:'Vice City',ar:'فايس سيتي'}], apple_status:()=>'supported', area_debug:()=>({}),
  ps5_status:()=>({signed_in:true,account_id:'AAAAAAAAAAA=',console:{name:'PS5-042',host:'192.168.1.20'},resolution:1080,high_bitrate:false,sound:true,volume:100,smooth:true,fps:60,motion:false,fast_recovery:false,ride_loss:false,motion_supported:true,motion_state:0,motion_ms:0,software_decode:false,read_only:false,hevc:false,decoder:'VideoToolbox',pin_wanted:null}),
  status_board:()=>[{id:'stream',level:'ok',why:'stream_ok',fix:null,detail:'VideoToolbox'},{id:'read',level:'ok',why:'read_ok',fix:null,detail:'42 ms'},{id:'translator',level:'bad',why:'apple_pack',fix:'apple_get',detail:'apple'},{id:'system',level:'warn',why:'memory_high',fix:null,detail:'1900 MB'}],
  line_trace:()=>[{area:'subtitles',en:'Where are you going?',ago_ms:1200,state:'waiting',steps:[{step:'asked',why:'',ms:0,after_ms:0}]},{area:'subtitles',en:'Lucia: I am good to go.',ago_ms:4200,state:'shown',steps:[{step:'asked'},{step:'answered',why:'claude',ms:640},{step:'shown'}]},{area:'instructions',en:'Press X to enter the veh',ago_ms:9000,state:'dropped',steps:[{step:'asked'},{step:'dropped',why:'replaced'}]},{area:'subtitles',en:'Get out of here!',ago_ms:15000,state:'dropped',steps:[{step:'asked'},{step:'dropped',why:'failed: HTTP 429 quota'}]}],
  barqawi_news:()=>({version:'9.9.9',page:'https://github.com/abdullah7447otb-byte/vi-translator-test/releases/tag/barqawi-9.9.9'}),
 };
 window.__TAURI__.core.invoke=async(n,a)=>R[n]?R[n](a):inv(n,a);
})();
""" % (json.dumps(D["schema"]), json.dumps(D["config"]))


class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s, *a, **k): super().__init__(*a, directory=str(UI), **k)
    def log_message(s, *a): pass
    def do_GET(s):
        p = s.path.split("?")[0]
        if p in ("/", "/index.html"):
            h = (UI / "index.html").read_bytes().replace(b'<script src="app.js"></script>', b'<script src="/__c.js"></script><script src="/__m.js"></script><script src="/__x.js"></script><script src="app.js"></script>')
            return s.out(h, "text/html; charset=utf-8")
        if p == "/__m.js": return s.out((MOCK / "mock.js").read_bytes(), "text/javascript")
        if p == "/__c.js": return s.out((MOCK / "mockcfg.js").read_bytes(), "text/javascript")
        if p == "/__x.js": return s.out(EXTRA.encode(), "text/javascript")
        return super().do_GET()
    def out(s, b, ct):
        s.send_response(200); s.send_header("Content-Type", ct); s.send_header("Content-Length", str(len(b))); s.end_headers(); s.wfile.write(b)


srv = socketserver.ThreadingTCPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
base = f"http://127.0.0.1:{srv.server_address[1]}"
errs, fails = [], []
with sync_playwright() as p:
    b = getattr(p, ENGINE).launch()
    pg = b.new_page(viewport={"width": 1440, "height": 900})
    pg.on("console", lambda m: errs.append(("console." + m.type, m.text[:300])) if m.type == "error" else None)
    pg.on("pageerror", lambda e: errs.append(("pageerror", str(e)[:500])))
    pg.add_init_script("Object.defineProperty(navigator,'platform',{get:()=>'MacIntel'});try{localStorage.setItem('lang','ar')}catch(e){}")
    pg.goto(base + "/index.html"); pg.wait_for_timeout(3000)
    tabs = pg.evaluate("[...document.querySelectorAll('nav.rail [data-tab]')].filter(e=>!e.hidden).map(e=>e.dataset.tab)")
    if tabs[:1] != ["basic"]: fails.append(f"the Basics page is not first in the rail: {tabs}")
    for want in ("bq-start", "bq-lights", "bq-why", "tab-basic"):
        if not pg.evaluate("i=>!!document.getElementById(i)", want): fails.append(f"missing #{want}")
    if pg.evaluate("document.documentElement.dir") != "rtl": fails.append("the window is not right-to-left in Arabic")
    seen = {}
    for tab in tabs:
        pg.evaluate("t=>document.querySelector('nav.rail [data-tab=\"'+t+'\"]').click()", tab); pg.wait_for_timeout(600)
        pg.screenshot(path=str(OUT / f"tab-{tab}.png"))
        seen[tab] = pg.evaluate("document.getElementById('tab-'+document.body.dataset.tab)?.innerText || ''")
    for name, btn in (("why", "bq-why"), ("status", "bq-lights")):
        pg.evaluate("i=>document.getElementById(i).click()", btn); pg.wait_for_timeout(600)
        pg.screenshot(path=str(OUT / f"pop-{name}.png"))
        box = pg.evaluate("i=>{const r=document.getElementById(i).getBoundingClientRect();return [r.left,r.top,r.right,r.bottom,innerWidth,innerHeight]}", f"bq-{name}-pop")
        if box[0] < 0 or box[1] < 0 or box[2] > box[4] + 1 or box[3] > box[5] + 1: fails.append(f"the {name} list runs off the window: {box}")
        seen["pop-" + name] = pg.evaluate("i=>document.getElementById(i).innerText", f"bq-{name}-pop")
    pg.evaluate("document.body.click()")
    pg.evaluate("document.querySelector('[data-mode=play]').click()"); pg.wait_for_timeout(600)
    pg.screenshot(path=str(OUT / "play.png"))
    seen["header"] = pg.evaluate("document.querySelector('header').innerText + ' ' + [...document.querySelectorAll('.update-bar:not(.hidden)')].map(e=>e.innerText).join(' ')")
    b.close()

# the Arabic window on a Mac: nothing of Windows in what the player reads (the debug tab is the developer's)
for where, text in seen.items():
    if where == "debug": continue
    for bad in re.findall(r"Ctrl\b|Windows|هذا الكمبيوتر|\bthis PC\b|[A-Za-z]\\[A-Za-z]", text):
        fails.append(f"{where}: Windows wording in the Arabic window: {bad!r}")
if "9.9.9" not in seen.get("header", ""): fails.append("the newer-Barqawi notice did not show")
if "Where are you going?" not in seen.get("pop-why", ""): fails.append("the why list did not list the traced lines")

print(f"{ENGINE}: tabs {tabs}; {len(errs)} script errors; {len(fails)} failures")
for e in errs[:20]: print("  error:", e)
for f in fails[:30]: print("  fail:", f)
sys.exit(1 if errs or fails else 0)
