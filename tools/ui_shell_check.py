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
  default_settings:()=>DEF,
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
    pg.add_init_script("Object.defineProperty(navigator,'platform',{get:()=>'MacIntel'});try{localStorage.setItem('lang','ar')}catch(e){};window.BARQAWI_FIRST_START=true;")
    pg.goto(base + "/index.html"); pg.wait_for_timeout(3000)
    # the first start: three steps, three presses to the game (the PS5 already linked) — then never again
    if not pg.evaluate("!!document.getElementById('bq-wizard')"): fails.append("the first start did not open its three steps")
    else:
        clicks = 0
        for step in (1, 2, 3):
            pg.screenshot(path=str(OUT / f"first-start-{step}.png"))
            seen_step = pg.evaluate("document.querySelector('.bq-wizard-card').innerText")
            if not seen_step.strip().startswith(("%d." % step, "\n%d." % step)) and ("%d." % step) not in seen_step[:40]: fails.append(f"first start, step {step}: {seen_step[:60]!r}")
            if pg.evaluate("document.activeElement && document.activeElement.classList.contains('bq-next')") is not True: fails.append(f"first start, step {step}: the next button is not where the keyboard is")
            pg.evaluate("document.querySelector('.bq-wizard .bq-next').click()"); clicks += 1; pg.wait_for_timeout(700)
        if pg.evaluate("!!document.getElementById('bq-wizard')"): fails.append("the first start is still up after its third step")
        if clicks > 3: fails.append(f"{clicks} presses from the first start to the game")
        if pg.evaluate("localStorage.getItem('bq.wizard')") != "done": fails.append("the first start would open again next time")
        pg.evaluate("document.querySelector('[data-mode=setup]').click()"); pg.wait_for_timeout(300)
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
    # every text against what it lies on, on every tab, in the dark look and the light one: 4.5 to 1 (3 to 1 for
    # big or bold text); a screenshot of each tab in the light look too
    CONTRAST = r"""(()=>{const lum=(c)=>{const a=c.map(v=>{v/=255;return v<=0.03928?v/12.92:Math.pow((v+0.055)/1.055,2.4)});return 0.2126*a[0]+0.7152*a[1]+0.0722*a[2]};
const parse=(s)=>{const m=s.match(/rgba?\(([^)]+)\)/);if(!m)return null;const p=m[1].split(/[, /]+/).map(Number);return [p[0],p[1],p[2],p.length>3?p[3]:1]};
const over=(top,bot)=>{const a=top[3];return [top[0]*a+bot[0]*(1-a),top[1]*a+bot[1]*(1-a),top[2]*a+bot[2]*(1-a),1]};
const bgOf=(e)=>{let stack=[];for(let x=e;x;x=x.parentElement){const cs=getComputedStyle(x);if(cs.backgroundImage&&cs.backgroundImage!=='none')return null;const c=parse(cs.backgroundColor);if(c&&c[3]>0){stack.push(c);if(c[3]>=1)break}}
 let base=[255,255,255,1];const root=parse(getComputedStyle(document.body).backgroundColor);if(root&&root[3]>0)base=root;let out=base;for(const c of stack.reverse())out=over(c,out);return out};
const bad=[];for(const e of document.querySelectorAll('body *')){if(!e.offsetParent)continue;if(e.closest('#layer,#screen-layer,#viewport,.bq-wizard,#tab-debug'))continue;if(![...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim().length>1))continue;
 const cs=getComputedStyle(e);if(+cs.opacity<1)continue;const fg=parse(cs.color);const bg=bgOf(e);if(!fg||!bg)continue;if(e.disabled||e.closest('[disabled]'))continue;const f=over(fg,bg);const L1=lum(f),L2=lum(bg);const r=(Math.max(L1,L2)+0.05)/(Math.min(L1,L2)+0.05);
 const big=parseFloat(cs.fontSize)>=18.66||(parseFloat(cs.fontSize)>=14&&+cs.fontWeight>=700);if(r<(big?3:4.5))bad.push((e.id||e.className||e.tagName).toString().slice(0,30)+' '+r.toFixed(2)+' '+cs.color+' on '+bg.slice(0,3).map(Math.round).join(',')+' "'+e.textContent.trim().slice(0,18)+'"')}
return [...new Set(bad)]})()"""
    low = {}
    for theme in ("dark", "light"):
        if pg.evaluate("document.documentElement.dataset.theme") != theme: pg.evaluate("document.getElementById('theme').click()"); pg.wait_for_timeout(300)
        for tab in tabs:
            pg.evaluate("t=>document.querySelector('nav.rail [data-tab=\"'+t+'\"]').click()", tab); pg.wait_for_timeout(350)
            if theme == "light": pg.screenshot(path=str(OUT / f"light-{tab}.png"))
            for x in pg.evaluate(CONTRAST): low.setdefault(theme, set()).add(x)
    for theme, xs in low.items():
        fails.append(f"{theme} look: {len(xs)} texts too faint to read: {sorted(xs)[:40]}")
    if pg.evaluate("document.documentElement.dataset.theme") != "dark": pg.evaluate("document.getElementById('theme').click()"); pg.wait_for_timeout(300)
    # no screen with a blank box on it: a list with nothing in it says so (and what to do next)
    blank = set()
    for tab in tabs:
        pg.evaluate("t=>document.querySelector('nav.rail [data-tab=\"'+t+'\"]').click()", tab); pg.wait_for_timeout(300)
        for x in pg.evaluate("""[...document.querySelectorAll('aside div, aside ul, aside section, .log, .bq-pop')].filter(e=>{if(!e.offsetParent)return false;const r=e.getBoundingClientRect();if(r.width<160||r.height<40)return false;
          if(e.textContent.trim()||e.querySelector('img,canvas,svg,input,select,textarea,button'))return false;const cs=getComputedStyle(e);return cs.borderTopWidth!=='0px'||(cs.backgroundColor!=='rgba(0, 0, 0, 0)')}).map(e=>t+': '+(e.id||e.className||e.tagName).toString().slice(0,40))""".replace("t+': '", "'%s: '" % tab)): blank.add(x)
    if blank: fails.append(f"a box with nothing in it and no word why: {sorted(blank)}")
    # whatever answers the mouse is reached by the keyboard too: nothing clickable outside a button, a link, a field
    # or its label (the picture's own boxes are for the mouse: placing an area)
    mouse_only = set()
    for tab in tabs:
        pg.evaluate("t=>document.querySelector('nav.rail [data-tab=\"'+t+'\"]').click()", tab); pg.wait_for_timeout(300)
        for x in pg.evaluate("""[...document.querySelectorAll('body *')].filter(e=>e.offsetParent&&getComputedStyle(e).cursor==='pointer'&&!e.closest('button,a[href],input,select,textarea,label,summary,[tabindex],#viewport,#split')&&!e.querySelector('button,a[href],input,select,textarea')).map(e=>(e.id||e.className||e.tagName).toString().slice(0,40)+' "'+e.textContent.trim().slice(0,20)+'"')"""): mouse_only.add(x)
    if mouse_only: fails.append(f"reached by the mouse only: {sorted(mouse_only)[:20]}")
    # "Start playing": the stage says it is waiting, then — no picture — why, with a way out in one press
    pg.evaluate("window.BARQAWI_WAIT_MS=1200;document.getElementById('bq-start').click()"); pg.wait_for_timeout(700)
    st = pg.evaluate("(()=>{const n=document.getElementById('bq-start-note');return n?[n.className,n.innerText]:null})()")
    if not st or "bq-busy" not in st[0] or not st[1].strip(): fails.append(f"after Start playing the stage does not say it is waiting: {st}")
    pg.screenshot(path=str(OUT / "start-waiting.png")); pg.wait_for_timeout(1800)
    st = pg.evaluate("(()=>{const n=document.getElementById('bq-start-note');return n?[n.className,n.innerText,n.querySelectorAll('button').length]:null})()")
    if not st or "bq-failed" not in st[0] or st[2] < 2: fails.append(f"no picture after the wait: the stage does not say why with a way out: {st}")
    pg.screenshot(path=str(OUT / "start-failed.png")); seen["start-failed"] = st[1] if st else ""
    pg.evaluate("document.querySelector('[data-mode=setup]').click()"); pg.wait_for_timeout(200)
    # the quick switches: the four of them behind one button, each with what it does in words
    pg.evaluate("document.getElementById('bq-quick').click()"); pg.wait_for_timeout(400)
    pg.screenshot(path=str(OUT / "pop-quick.png"))
    n = pg.evaluate("document.querySelectorAll('#bq-quick-pop label.switch input').length")
    if n != 4 or pg.evaluate("document.getElementById('bq-quick-pop').hidden"): fails.append(f"the quick switches: {n} of 4 in the open list")
    seen["pop-quick"] = pg.evaluate("document.getElementById('bq-quick-pop').innerText")
    pg.evaluate("document.body.click()")
    # Play: the picture takes the window (nothing beside it) until the drawer is opened
    pg.evaluate("document.querySelector('[data-mode=play]').click()"); pg.wait_for_timeout(600)
    pg.screenshot(path=str(OUT / "play.png"))
    geo = "(()=>{const v=document.getElementById('viewport').getBoundingClientRect(),m=document.querySelector('main').getBoundingClientRect();return [v.width,v.height,m.width,m.height]})()"
    v = pg.evaluate(geo)
    if v[0] < v[2] - 2 or v[1] < v[3] - 2: fails.append(f"Play: the picture does not take the window: {v}")
    pg.evaluate("document.getElementById('bq-drawer-btn').click()"); pg.wait_for_timeout(500)
    pg.screenshot(path=str(OUT / "play-drawer.png"))
    d = pg.evaluate("(()=>{const l=document.getElementById('log-wrap').getBoundingClientRect(),v=document.getElementById('viewport').getBoundingClientRect();return [l.width,l.height,v.width,innerWidth]})()")
    if d[0] < 200 or d[1] < 100 or d[2] > d[3] - 200: fails.append(f"Play: the drawer did not open beside the picture: {d}")
    seen["drawer"] = pg.evaluate("document.getElementById('play-side').innerText + ' ' + document.getElementById('log-wrap').innerText")
    pg.evaluate("document.getElementById('bq-drawer-btn').click()"); pg.wait_for_timeout(300)
    if pg.evaluate(geo)[0] < v[2] - 2: fails.append("Play: the drawer did not close")
    # "back to the best" beside the settings that have their own control: there, hidden at the best value, shown and
    # working once the setting is changed
    resets = pg.evaluate("window.BARQAWI.resets ? window.BARQAWI.resets() : []")
    if len(resets) < 30: fails.append(f"'back to the best' is beside {len(resets)} settings only: {resets}")
    pg.evaluate("document.querySelector('[data-mode=setup]').click()"); pg.wait_for_timeout(200)
    pg.evaluate("document.querySelector('nav.rail [data-tab=show]').click()"); pg.wait_for_timeout(400)
    probe = pg.evaluate("""(async()=>{
      const box=[...document.querySelectorAll('input[type=checkbox]')].find(i=>i.closest('label')&&i.closest('label').nextElementSibling&&i.closest('label').nextElementSibling.classList.contains('bq-reset-any')&&i.closest('label').nextElementSibling.hidden&&!i.disabled&&i.offsetParent);
      if(!box) return 'no checkbox with a reset';const link=box.closest('label').nextElementSibling;const was=box.checked;const hiddenBefore=link.hidden;
      box.click();await new Promise(r=>setTimeout(r,200));const shown=!link.hidden;link.click();await new Promise(r=>setTimeout(r,200));
      return (hiddenBefore&&shown&&box.checked===was&&link.hidden)?'ok':('before '+hiddenBefore+' shown '+shown+' back '+(box.checked===was)+' hidden '+link.hidden+' '+box.id)})()""")
    if probe != "ok": fails.append(f"'back to the best': {probe}")
    print("  'back to the best' beside:", len(resets), resets)
    pg.evaluate("document.querySelector('[data-mode=play]').click()"); pg.wait_for_timeout(200)
    # a translation event for one area leaves the other areas' boxes as they are (the very elements), and a new line
    # for an area replaces that area's box only
    keepq = pg.evaluate("""(async()=>{shown.w=1280;shown.h=720;const E=window.MOCK_EMIT;const on=cfg.areas.filter(a=>a.enabled).map(a=>a.id);const own=on.filter(id=>!AS.fxOf(cfg.fx_view||cfg.area_fx,id).ride);if(!own.length||on.length<2)return 'no area that stands on its own: '+on;const ids=[own[0],own[1]||on.find(x=>x!==own[0])];const two=own.length>1;
      const ev=(area,text)=>E('translation',{area,segments:[[text,null]],en:'x',line_h:0.03,text_box:[0.3,0.8,0.4,0.05],game_box:null,at:Date.now()});
      const wait=()=>new Promise(r=>setTimeout(r,120));const band=(id)=>document.querySelector('#layer [data-band-id="'+id+'"]');
      ev(ids[0],'السطر الأول');await wait();const a=band(ids[0]);if(!a)return 'no box for '+ids[0];a.__mark=1;
      ev(ids[1],'سطر في منطقة ثانية');await wait();if(!band(ids[0])||!band(ids[0]).__mark)return 'the first area was built again by the line of the second area';
      if(!band(ids[1]))return 'no box for '+ids[1];band(ids[1]).__mark=1;
      ev(ids[0],'سطر جديد');await wait();if(band(ids[0]).__mark)return 'a new line did not replace its box';if(two&&!band(ids[1]).__mark)return 'the second area was built again';
      if(!band(ids[0]).innerText.includes('سطر جديد'))return 'the new line is not drawn: '+band(ids[0]).innerText;
      for(const id of ids){lastSegs[id]=[];}drawLayer();return 'ok'})()""")
    if keepq != "ok": fails.append(f"the picture's translations: {keepq}")
    # the phone's chat stays the very element through ten events that are not its own, and is drawn anew by its own
    phoneq = pg.evaluate("""(async()=>{shown.w=1280;shown.h=720;const E=window.MOCK_EMIT;const wait=()=>new Promise(r=>setTimeout(r,60));
      const P={screen:[0.42,0.12,0.2,0.76],screen_bg:'#dfe3ea',look:'glass',wait:false,read:{items:[{k:'msg',from:'كال',text:'وينك؟',en:'a'},{k:'me',text:'جاي بالطريق',en:'b'}]}};
      E('phone',P);await wait();const el=()=>document.querySelector('#layer [data-part="phone"]');if(!el())return 'no phone layer';el().__mark=1;const kids=el().querySelectorAll('*').length;if(kids<3)return 'the chat was not drawn';
      const a=cfg.areas.find(a=>a.enabled).id;for(let i=0;i<10;i++){E('translation',{area:a,segments:[['سطر '+i,null]],en:'x',line_h:0.03,text_box:[0.3,0.8,0.4,0.05],game_box:null,at:Date.now()});await wait();}
      if(!el()||!el().__mark)return 'the chat was built again by other events';
      E('phone',P);await wait();if(!el().__mark)return 'the same chat sent again built it again';
      const Q=JSON.parse(JSON.stringify(P));Q.read.items.push({k:'msg',from:'كال',text:'لا تتأخر',en:'c'});E('phone',Q);await wait();if(el().__mark)return 'a new message did not draw the chat anew';
      E('phone',null);await new Promise(r=>setTimeout(r,900));const gone=!el();lastSegs[a]=[];shown.w=0;shown.h=0;drawLayer();return gone?'ok':'the chat stayed after the phone went'})()""")
    if phoneq != "ok": fails.append(f"the phone's chat on the picture: {phoneq}")
    # "why?" by pressing the game's text on the picture: the lines of the read area under the pointer
    here = pg.evaluate("""(async()=>{shown.w=1280;shown.h=720;const a=cfg.areas.find(a=>a.id==='subtitles'&&a.enabled)||cfg.areas.find(a=>a.enabled);const fw=document.getElementById('frame-wrap');const old=fw.style.cssText;fw.style.cssText+=';display:block;width:800px;height:450px;position:relative';const fr=fw.getBoundingClientRect();
      if(fr.width<50)return 'no picture box';const x=fr.left+(a.x+a.w/2)*fr.width,y=fr.top+(a.y+a.h/2)*fr.height;
      document.getElementById('viewport').dispatchEvent(new MouseEvent('click',{bubbles:true,clientX:x,clientY:y}));await new Promise(r=>setTimeout(r,500));
      const p=document.getElementById('bq-why-here');if(!p||p.hidden)return 'a press on the area\u2019s text opened nothing';const r=p.getBoundingClientRect();
      if(r.left<0||r.top<0||r.right>innerWidth+1||r.bottom>innerHeight+1)return 'the list runs off the window';
      const t=p.innerText;shown.w=0;shown.h=0;fw.style.cssText=old;document.body.click();return p.dataset.area+'|'+t})()""")
    if "|" not in here: fails.append(f"why by pressing the text: {here}")
    else:
        area, text = here.split("|", 1); seen["pop-why-here"] = text
        if area == "subtitles" and ("Where are you going?" not in text or "Press X to enter" in text): fails.append(f"why by pressing the dialogue: not that area's lines alone: {text[:200]!r}")
    # the picture loop: a frame that can't be drawn (an error made up here, twice) is passed over and the picture is
    # back within a second; and the graphics context taken away and given back draws again
    before = len(errs)
    loop = pg.evaluate("""(async()=>{let n=0,calls=0;const real=window.fetch,draw=window.i420Draw;const frame=new Uint8Array(16*16*3/2).fill(128);
      window.fetch=async(u,o)=>{if(String(u).includes('/preview')){n++;await new Promise(r=>setTimeout(r,30));return new Response(frame,{status:200,headers:{'Content-Type':'application/x-i420','X-Seq':String(n),'X-Width':'16','X-Height':'16','X-Time':'0'}})}return real(u,o)};
      window.i420Draw=()=>{calls++;if(calls<=2)throw new Error('made up');return true};
      const c=document.getElementById('frame-gl');c.hidden=true;const t0=performance.now();pullPreview('http://127.0.0.1:1/preview',++pullRun);
      while(c.hidden&&performance.now()-t0<3000)await new Promise(r=>setTimeout(r,20));const took=performance.now()-t0;pullRun++;window.fetch=real;window.i420Draw=draw;
      let ctx='no webgl2 here';try{if(draw(frame,16,16,true,false,false)){const gl=c.getContext('webgl2');const ext=gl&&gl.getExtension('WEBGL_lose_context');
        if(ext){ext.loseContext();await new Promise(r=>setTimeout(r,150));
          // (while it is away a frame is passed over: not thrown, not "drawn")
          if(draw(frame,16,16,true,false,false))ctx='a frame counted as drawn while the context was away';
          else{ext.restoreContext();const t1=performance.now();let ok=false;
            while(!ok&&performance.now()-t1<4000){await new Promise(r=>setTimeout(r,100));ok=draw(frame,16,16,true,false,false)}
            ctx=ok?'ok':(gl.isContextLost()?'the context was not given back here':'not drawn after the context came back')}}}}catch(e){ctx='threw: '+e}
      c.hidden=true;document.getElementById('frame').hidden=false;shown.w=0;shown.h=0;return [calls,Math.round(took),ctx]})()""")
    told = [e for e in errs[before:] if "picture frame not drawn" in e[1]]
    errs[before:] = [e for e in errs[before:] if "picture frame not drawn" not in e[1] and "made up" not in e[1] and "WebGL" not in e[1] and "CONTEXT_LOST" not in e[1]]
    print("  the picture loop:", loop)
    # the picture's own buttons in Play: not there over the game's corner until the pointer moves over the picture
    tools = pg.evaluate("""(async()=>{const mode=document.body.dataset.mode;document.body.dataset.mode='play';document.body.classList.remove('bq-tools-on');
      const b=document.getElementById('fullscreen'),vp=document.getElementById('viewport');if(!b||!vp)return 'no buttons';
      await new Promise(r=>setTimeout(r,250));const before=[getComputedStyle(b).opacity,getComputedStyle(b).pointerEvents];
      vp.dispatchEvent(new MouseEvent('mousemove',{bubbles:true}));await new Promise(r=>setTimeout(r,250));
      const after=[getComputedStyle(b).opacity,getComputedStyle(b).pointerEvents];document.body.dataset.mode=mode;return JSON.stringify([before,after])})()""")
    print("  the picture's buttons:", tools)
    if tools != '[["0","none"],["0.75","auto"]]': fails.append(f"the picture's buttons over the game's corner: {tools}")
    # the night lift: on for a dark scene, off on one of the game's pages however dark (the pause menu's map went grey)
    night = pg.evaluate("() => typeof nightTarget === 'function' ? [nightTarget(0.1, 0, false), nightTarget(0.1, 1, true), nightTarget(0.3, 1, false), nightTarget(0.2, 0.4, false)] : null")
    print("  the night lift:", night)
    if night != [1, 0, 0, 0.4]: fails.append(f"the night lift on a game page: {night}")
    if loop[0] < 3 or loop[1] > 1000: fails.append(f"a frame that could not be drawn: the picture was not back within a second: {loop}")
    if not told: fails.append("a frame that could not be drawn was passed over without a word in the log")
    # ("not given back here": this machine's browser never restored it in four seconds — nothing to judge, said in the log)
    if loop[2] not in ("ok", "no webgl2 here", "the context was not given back here"): fails.append(f"the graphics context lost and given back: {loop[2]}")
    # every control has a name, and nothing the player reads is under 12 px
    small = pg.evaluate("""[...document.querySelectorAll('body *')].filter(e=>e.offsetParent&&[...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim().length>1)&&parseFloat(getComputedStyle(e).fontSize)<11.5&&!e.closest('#tab-debug,.fps-badge,.stream-stats,#layer,#screen-layer')).map(e=>(e.id||e.className||e.tagName)+':'+getComputedStyle(e).fontSize+':'+e.textContent.trim().slice(0,24)).slice(0,8)""")
    if small: fails.append(f"text under 12 px: {small}")
    unnamed = pg.evaluate("""[...document.querySelectorAll('button')].filter(e=>e.offsetParent&&!(e.innerText.trim()||e.title||e.getAttribute('aria-label'))).map(e=>e.id||e.className).slice(0,8)""")
    if unnamed: fails.append(f"buttons without a name: {unnamed}")
    # the header with a long status line (a stream's: who plays, frames, lost, late) in a window of the player's width:
    # nothing of it over anything else — the status ran under the quick switches and the lights
    vp = pg.viewport_size
    pg.set_viewport_size({"width": 1393, "height": 878})
    over = pg.evaluate("""() => { const pill = document.querySelector('.hd-mid .pill'); if (!pill) return ['no status line in the header'];
      const was = pill.innerHTML; pill.textContent = 'Playing on PS5-042 (1 controller(s)) · 61 fps · lost on the network: 0 · too late to decode: 0 (last 10 s) · lighter: reading 30 a second';
      const shown = (e) => { const r = e.getBoundingClientRect(); return r.width > 1 && r.height > 1 && getComputedStyle(e).visibility !== 'hidden'; };
      const parts = [...document.querySelectorAll('header .hd-start > *, header .hd-mid > *, header .hd-end > *')].filter(shown);
      const out = [];
      for (let i = 0; i < parts.length; i++) for (let j = i + 1; j < parts.length; j++) { const a = parts[i].getBoundingClientRect(), b = parts[j].getBoundingClientRect();
        if (Math.min(a.right, b.right) - Math.max(a.left, b.left) > 2 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 2) out.push((parts[i].id || parts[i].className) + ' over ' + (parts[j].id || parts[j].className)); }
      const h = document.querySelector('header').getBoundingClientRect(); for (const e of parts) { const r = e.getBoundingClientRect(); if (r.left < h.left - 1 || r.right > h.right + 1) out.push((e.id || e.className) + ' out of the header'); }
      pill.innerHTML = was; return out; }""")
    print("  the header with a long status:", over or "nothing over anything")
    if over: fails.append(f"the header's parts over each other: {over}")
    pg.set_viewport_size(vp)
    seen["header"] = pg.evaluate("document.querySelector('header').innerText + ' ' + [...document.querySelectorAll('.update-bar:not(.hidden)')].map(e=>e.innerText).join(' ')")
    b.close()

# the Arabic window on a Mac: nothing of Windows in what the player reads (the debug tab is the developer's)
for where, text in seen.items():
    if where == "debug": continue
    for bad in re.findall(r"Ctrl\b|Windows|ويندوز|هذا الكمبيوتر|\bthis PC\b|\bBarqawi\b|[A-Za-z]\\[A-Za-z]", text):
        fails.append(f"{where}: Windows wording in the Arabic window: {bad!r}")
# (the developer's name for the app only where it is a real name on disk or on the TV: the folder under Pictures,
# the app in Applications, the TV app)
for where, text in seen.items():
    for m in re.finditer(r"VI Translator", text):
        around = text[max(0, m.start() - 60):m.end() + 40]
        if not re.search(r"‹|›|\.app|تلفاز|التلفزيون|TV|مجلد", around): fails.append(f"{where}: the old name in the Arabic window: {around!r}")
# the app's own read areas are named in Arabic wherever they are listed
for where in ("drawer", "areas"):
    for bad in re.findall(r"Instructions \((?:top left|bottom)\)|Subtitles", seen.get(where, "")):
        fails.append(f"{where}: an area's name in English: {bad!r}")
# one word for each thing across the Arabic window: الجوال، التلفزيون، يد التحكم، الإطار، ملّي ثانية
AR = (UI / "i18n" / "ar.js").read_text(encoding="utf-8")
for bad in sorted(set(re.findall(r"تلفاز|أذرع التحكم|ذراع التحكم|الهاتف|الفريم|حاسوب|(?<!ّ)ملي ثانية|مللي ثانية|ميلي ثانية", AR))):
    fails.append(f"the Arabic strings: a second word for one thing: {bad!r}")
if "9.9.9" not in seen.get("header", ""): fails.append("the newer-Barqawi notice did not show")
if "Where are you going?" not in seen.get("pop-why", ""): fails.append("the why list did not list the traced lines")

print(f"{ENGINE}: tabs {tabs}; {len(errs)} script errors; {len(fails)} failures")
for e in errs[:20]: print("  error:", e)
for f in fails[:30]: print("  fail:", f)
sys.exit(1 if errs or fails else 0)
