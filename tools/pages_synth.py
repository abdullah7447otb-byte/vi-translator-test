#!/usr/bin/env python3
"""Made-up game pages in the page script's own output format, for the build machines: the player's pictures and
what was read from them never leave the machine that has them (tools/pages_fit.py), so the pages drawn on every
build are these — one of each kind the app draws (a pause menu with tabs, rows, a selected row and its buttons; a
mission card with a checklist; a card with a picture's place, sub rows and a long text; the corner buttons alone; a
page with a title and a reason), their texts invented, with no picture in them.

  python3 tools/pages_synth.py <out dir>      then      python3 tools/pages_fit.py <out dir> webkit"""
import json, os, sys

R = lambda x, y, w, h: {"x": x, "y": y, "w": w, "h": h}

def row(en, y, selected=False, heading=False, x=0.045, w=0.2, h=0.045, right=False):
    return {"align": "left", "ar": "", "bg": "#ffffff" if selected else "", "en": en, "fg": "#1d1d23" if selected else "#f4f4f6", "fixed": True, "font": "Tajawal", "heading": heading,
            "icons": [], "item": not heading, "line_h": 0.025, "lines": 1, "missed": 0, "name": "", "name_fg": "", "outline": "", "patch": "", "private": False, "rect": R(x, y, w, h),
            "right": right, "shadow": False, "size": 1.0, "soft": False, "weight": 0, "wrap": "no"}

def text(en, x, y, w, h, lines=3):
    r = row(en, y, x=x, w=w, h=h)
    r.update({"item": False, "fixed": False, "lines": lines, "wrap": "yes"})
    return r

def button(en, x, y, beside=False):
    w = 0.012 * len(en) + 0.012
    return {"ar": "", "beside": beside, "bg": "#000000", "cover": R(x, y - 0.004, w, 0.026), "cover_all": R(x, y - 0.007, w + 0.03, 0.031), "en": en, "fg": "#ffffff", "icon": "",
            "icon_at": R(x + w + 0.004, y - 0.008, 0.014, 0.033), "icon_rect": R(x + w + 0.006, y - 0.003, 0.014, 0.024), "more_icons": [], "outline": False, "patch": "", "text_rect": R(x + 0.002, y, w - 0.004, 0.018)}

def label(en, x, selected=False):
    return {"ar": "", "bg": "#fefeff" if selected else "#121320", "en": en, "fg": "#121320" if selected else "#fefeff", "rect": R(x, 0.03, 0.012 * len(en) + 0.02, 0.035), "selected": selected}

def card(title, body, rect, rows=(), sub=(), head=""):
    return {"bg": "rgba(12, 14, 26, 0.92)", "border": "#e96da3", "border_h": 0.004, "head_ar": "", "head_bg": "rgba(18, 17, 30, 0.9)", "head_en": head, "head_h": 0.03 if head else 0.0,
            "in_place": True, "pic": "", "rect": rect, "rows": [{"after": False, "ar": "", "caps": False, "en": r, "h": 0.022, "icon": ""} for r in rows], "rows_h": 0.022 * len(rows),
            "sub": [{"after": True, "ar": "", "caps": False, "en": s, "h": 0.02, "icon": ""} for s in sub], "text_ar": "", "text_en": body, "text_h": 0.02, "title_ar": "", "title_en": title,
            "title_fixed": False, "title_h": 0.022, "twin": False, "twin_right": 0.0}

def layout(pid, **k):
    base = {"beside": False, "buttons": [], "buttons_rect": None, "buttons_row": None, "cards": [], "content_rect": None, "follow": "", "id": pid, "keep_areas": [], "labels": [], "menu": [],
            "player": None, "reason": None, "reason_en": "", "reason_line_h": 0.0, "title": R(0, 0, 0, 0), "title_ar": "", "title_color": "", "title_en": ""}
    base.update(k)
    return base

PAGES = {
    "pause_menu": layout("gta6_pause", content_rect=R(0.01, 0.09, 0.27, 0.55), buttons_rect=R(0.45, 0.935, 0.535, 0.05),
        labels=[label("MAP", 0.2), label("MISSIONS", 0.27, True), label("SETTINGS", 0.4), label("JASON & LUCIA", 0.53), label("STORE", 0.72)],
        menu=[row("Story", 0.14, heading=True)] + [row(t, 0.2 + i * 0.05, selected=(i == 1)) for i, t in enumerate(["Resume the last mission", "Replay a mission", "Strangers and oddities", "Vehicle storage", "Save the game", "Quit to the main menu"])]
             + [text("Pick a mission you have finished to play it again. Your medals are kept, and what you earn the second time is added to your total.", 0.3, 0.2, 0.3, 0.12)],
        buttons=[button("BACK", 0.93, 0.952), button("SELECT", 0.84, 0.952), button("RECENTER", 0.72, 0.952)]),
    "mission_card": layout("gta6_pause", content_rect=R(0.01, 0.09, 0.27, 0.55), labels=[label("MAP", 0.2, True)],
        cards=[card("A QUIET NIGHT IN", "Meet the crew behind the marina and keep the engine running until they are back.", R(0.52, 0.3, 0.3, 0.3), rows=["Reach the marina", "Wait for the crew", "Lose the cops: 2 stars"], head="MISSION")],
        buttons=[button("SET WAYPOINT", 0.78, 0.952)]),
    "picture_card": layout("gta6_pause", beside=True,
        cards=[card("HOW DOES IT LOOK?", "A long description of the thing on show that runs over more than one line, the way the game writes them under the picture of what is for sale.", R(0.536, 0.381, 0.281, 0.239), sub=["Top speed", "Acceleration", "Brakes", "None"])],
        buttons=[button("BUY", 0.93, 0.756, beside=True)]),
    "corner_buttons": layout("gta6_buttons", buttons_row=R(0.761, 0.952, 0.205, 0.018), buttons=[button("BACK", 0.93, 0.952), button("SKIP", 0.86, 0.952), button("NEXT PAGE", 0.75, 0.952)]),
    "title_and_reason": layout("gta6_failed", title=R(0.3, 0.4, 0.4, 0.09), title_en="MISSION FAILED", title_color="#e04040", reason_en="The crew was spotted before you reached the marina.", reason_line_h=0.03,
        buttons=[button("RETRY", 0.9, 0.9), button("QUIT", 0.8, 0.9)]),
}

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
for name, L in PAGES.items():
    json.dump({L["id"]: {"layout": L, "present": {"key": name}}}, open(os.path.join(out, name + ".json"), "w"), ensure_ascii=False, indent=1)
print(f"{len(PAGES)} made-up pages in {out}")
