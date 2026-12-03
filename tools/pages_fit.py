#!/usr/bin/env python3
"""The player's own game pictures, replayed: every page the page script read from them (the JSON files written by
core's `page_bench` example) drawn with the app's drawing code, each in both card modes, with stand-in Arabic the
length of the English — and every piece of text measured. Fails on text under 9 px, text outside the picture, text
wider than its own box, or a script error.

The pictures are the player's and stay on the machine that has them: neither they nor what was read from them go
into the repository or to the build machines. So this is run by hand:

  cd core && cargo build --release --example page_bench
  cat core/pages/gta6.js core/pages/gta6-plus.js > /tmp/all.js
  BENCH_SCRIPT=/tmp/all.js target/release/examples/page_bench <ocr server .py> <out dir> <frame.png>...
  python3 tools/pages_fit.py <out dir> [chromium|webkit]
"""
import json,glob,os,sys
from playwright.sync_api import sync_playwright
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
web=os.path.join(ROOT,"core","web")
OUT=sys.argv[1]
TMP=os.path.join(OUT,"_fit.html")
AR="اضغط للدخول إلى القائمة الرئيسية ثم اختر الإعدادات والخريطة والمهمات المتاحة في المدينة الآن".split()
def fake(en):
    n=max(1,round(len(en.split())*1.0)); 
    return " ".join(AR[(i*3+len(en))%len(AR)] for i in range(n))
def fill(x):
    if isinstance(x,dict):
        for k in list(x.keys()):
            if k.endswith('_en') and isinstance(x[k],str) and x[k].strip():
                a=k[:-3]+'_ar'
                if a in x and not x[a]: x[a]=fake(x[k])
        if 'en' in x and isinstance(x.get('en'),str) and x['en'].strip() and 'ar' in x and not x['ar']: x['ar']=fake(x['en'])
        for v in x.values(): fill(v)
    elif isinstance(x,list):
        for v in x: fill(v)
html=f"""<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="file://{web}/fonts.css"><style>html,body{{margin:0}}#root{{position:relative;width:1920px;height:1080px;overflow:hidden;background:#123}}</style></head><body><div id="root"></div><script src="file://{web}/common.js"></script></body></html>"""
open(TMP,"w").write(html)
JS="""(L)=>{const r=document.getElementById('root');r.innerHTML='';AS.setLang('ar');AS.renderScreen(r,L,[],{title_font:'Lalezar',text_font:'Tajawal'});
 const out={n:0,tiny:[],off:[],clip:[]};
 for(const e of r.querySelectorAll('*')){ if(e.children.length||!e.textContent.trim())continue; out.n++;
  const cs=getComputedStyle(e),fs=parseFloat(cs.fontSize),b=e.getBoundingClientRect();
  if(fs<9) out.tiny.push([e.textContent.slice(0,30),fs]);
  if(b.right>1922||b.left<-2||b.bottom>1082||b.top<-2) out.off.push([e.textContent.slice(0,30),Math.round(b.left),Math.round(b.right)]);
  if(e.scrollWidth>e.clientWidth+3) out.clip.push([e.textContent.slice(0,30),e.scrollWidth,e.clientWidth]);}
 return out;}"""
tot={'pages':0,'n':0,'tiny':0,'off':0,'clip':0}; worst=[]
with sync_playwright() as p:
  b=getattr(p,sys.argv[2] if len(sys.argv)>2 else 'chromium').launch(); pg=b.new_page(viewport={"width":1920,"height":1080}); errs=[]; pg.on("pageerror",lambda e:errs.append(str(e)[:200]))
  pg.goto("file://"+os.path.abspath(TMP)); pg.wait_for_timeout(600)
  for f in sorted(glob.glob(os.path.join(OUT,'**','*.json'),recursive=True)):
    d=json.load(open(f))
    for k,v in d.items():
      L=v.get('layout')
      if not L: continue
      for mode in (True,False):
        L2=json.loads(json.dumps(L)); fill(L2)
        for c in L2.get('cards',[]): c['in_place']=mode
        o=pg.evaluate(JS,L2); tot['pages']+=1
        for key in ('n',): tot[key]+=o['n']
        for key in ('tiny','off','clip'):
            tot[key]+=len(o[key])
            if o[key]: worst.append((os.path.basename(os.path.dirname(f))+'/'+os.path.basename(f),k,key,o[key][:2]))
  b.close()
print(tot, 'errors',len(errs), errs[:3])
for w in worst[:25]: print(w)
sys.exit(1 if (errs or tot['tiny'] or tot['off'] or tot['clip'] or not tot['pages']) else 0)
