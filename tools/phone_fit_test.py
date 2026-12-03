#!/usr/bin/env python3
"""The phone's translated chat with more messages than its screen holds (twelve long ones and more): every bubble
drawn is whole inside the screen, the newest message is there, and when older ones had to go a mark at the top
says so — before, the list was cut at the screen's edge without a word.

  python3 tools/phone_fit_test.py [chromium|webkit]"""
import json, pathlib, sys, tempfile
from playwright.sync_api import sync_playwright

WEB = pathlib.Path(__file__).resolve().parent.parent / "core" / "web"
ENGINE = sys.argv[1] if len(sys.argv) > 1 else "chromium"
LONG = "هذي رسالة طويلة تمتد على أكثر من سطر عشان نشوف وش يصير لما الرسائل تزيد عن مساحة شاشة الجوال في اللعبة"
fails = []

def page(n):
    items = [{"k": "msg" if i % 3 else "me", "from": "كال", "text": f"{i + 1}. {LONG}", "en": f"m{i}"} for i in range(n)]
    items[-1]["text"] = "الأخيرة: وينك؟"
    return {"screen": [0.42, 0.12, 0.2, 0.76], "screen_bg": "#dfe3ea", "look": "glass", "wait": False, "read": {"items": items}}

html = f"""<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="{WEB.as_uri()}/fonts.css"><style>html,body{{margin:0}}#root{{position:relative;width:1920px;height:1080px;overflow:hidden;background:#123}}</style></head><body><div id="root"></div><script src="{WEB.as_uri()}/common.js"></script></body></html>"""
with tempfile.TemporaryDirectory() as d, sync_playwright() as p:
    f = pathlib.Path(d) / "phone.html"; f.write_text(html, encoding="utf-8")
    b = getattr(p, ENGINE).launch(); pg = b.new_page(viewport={"width": 1920, "height": 1080})
    errs = []; pg.on("pageerror", lambda e: errs.append(str(e)))
    for n in (4, 12, 20):
        pg.goto(f.as_uri())
        pg.evaluate("(P)=>{AS.setLang('ar');AS.renderPhone(document.getElementById('root'),P,{})}", page(n)); pg.wait_for_timeout(500)
        r = pg.evaluate("""()=>{const all=[...document.querySelectorAll('#root *')];const last=all.filter(e=>e.children.length===0&&e.textContent.includes('الأخيرة')).pop();
          if(!last) return {err:'the newest message is not drawn'};
          let list=last; while(list&&!(getComputedStyle(list).display==='flex'&&getComputedStyle(list).flexDirection==='column'&&list.children.length>1)) list=list.parentElement;
          if(!list) return {err:'no list'};const L=list.getBoundingClientRect();
          const out=[...list.children].filter(c=>{const r=c.getBoundingClientRect();return r.bottom>L.bottom+1.5||r.top<L.top-1.5}).length;
          const lr=last.getBoundingClientRect();
          return {n:list.children.length,out,older:!!list.querySelector('.vit-older'),lastIn:lr.bottom<=L.bottom+1.5&&lr.top>=L.top-1.5,fs:parseFloat(getComputedStyle(list).fontSize),over:list.scrollHeight-list.clientHeight}}""")
        print(f"{ENGINE}: {n} messages -> {r}")
        if r.get("err"): fails.append(f"{n} messages: {r['err']}"); continue
        if r["out"] or r["over"] > 1: fails.append(f"{n} messages: {r['out']} bubbles reach out of the screen (overflow {r['over']} px)")
        if not r["lastIn"]: fails.append(f"{n} messages: the newest message is not whole on the screen")
        if n == 4 and r["older"]: fails.append("4 messages: an 'older messages' mark with nothing left out")
        if n == 20 and not r["older"]: fails.append("20 messages: older ones left out without a mark")
        if r["fs"] < 9: fails.append(f"{n} messages: text at {r['fs']} px")
    if errs: fails.append(f"script errors: {errs[:3]}")
    b.close()
for x in fails: print("  fail:", x)
sys.exit(1 if fails else 0)
