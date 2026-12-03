#!/usr/bin/env python3
"""Every setting in the settings file has a control in the window, or a written reason why it has none.

  python3 tools/settings_covered.py <schema.json>     (<schema.json>: `cargo run --release --example schema_dump` in core/)

A setting counts as having a control when the window's own code names it (cfg.<key>, or "<key>" as a control's
id or in the settings' schema). The ones that have none are listed below with the reason; a setting added to the
code without either fails this check, and so does a reason left behind for a setting that has gone or that has
since got a control."""
import json, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
D = json.load(open(sys.argv[1], encoding="utf-8"))
keys = set(D["config"].keys())

NO_CONTROL = {
    "barqawi_version": "a counter: which of Barqawi's one-time setting changes this file has had",
    "defaults_version": "a counter: which of the developer's default changes this file has had",
    "profiles_version": "a counter: the settings moved into game profiles once",
    "layout_version": "the version of the page layouts last fetched",
    "games_version": "the version of the games list last fetched",
    "game_profiles": "data fetched for the games list, not a choice",
    "server_games": "data fetched for the games list, not a choice",
    "fx_defaults": "a marker of which built-in looks the file has seen",
    "bare_mac_noticed": "a notice shown once (the app opened outside the Applications folder)",
    "server_url": "the layout server's address: the developer's, never the player's to change",
    "update_check": "the developer's updater is off in Barqawi; its own news check has no switch (it only reads a public page)",
    "lan_port": "the home-network page's port: fixed so the address a phone saved keeps working; changed in the file only",
    "paddle_pages": "replaced by the reader switch on each game page; kept so an old file still loads",
    "lan_code": "the pairing code: made by the app and shown beside the home-network page's address, never typed here",
}

text = "".join((ROOT / "ui" / f).read_text(encoding="utf-8") for f in ("app.js", "barqawi.js", "index.html"))
schema = json.dumps(D["schema"])
def named(k):
    return bool(re.search(r"cfg\.%s\b" % re.escape(k), text) or re.search(r"""["'`]%s["'`]""" % re.escape(k), text) or ('"key": "%s"' % k) in schema or ('"key":"%s"' % k) in schema or re.search(r'id="%s"' % re.escape(k.replace("_", "-")), text))

fails = []
for k in sorted(keys):
    has = named(k)
    if not has and k not in NO_CONTROL: fails.append(f"{k}: no control in the window and no written reason")
    if has and k in NO_CONTROL and k != "lan_code": fails.append(f"{k}: has a control now; take its reason out of the list")
for k in NO_CONTROL:
    if k not in keys: fails.append(f"{k}: a reason for a setting that is no longer there")
print(f"settings: {len(keys)}; with a control {sum(named(k) for k in keys)}; without, by a written reason {sum(1 for k in keys if not named(k) and k in NO_CONTROL)}; {len(fails)} failures")
for f in fails: print("  fail:", f)
sys.exit(1 if fails else 0)
