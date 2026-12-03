#!/usr/bin/env python3
"""One design system for the whole window, old pages and new: every text size in the window's two stylesheets is
a step of the scale defined once (--fs-*), the new layer names its colours by the tokens only, and the old
sheet's colours written out by hand (the things drawn over the game picture: area boxes, badges) may not grow.

  python3 tools/design_tokens_check.py"""
import pathlib, re, sys
UI = pathlib.Path(__file__).resolve().parent.parent / "ui"
fails = []
strip = lambda s: re.sub(r"/\*.*?\*/", "", s, flags=re.S)
style, layer = strip((UI / "style.css").read_text(encoding="utf-8")), strip((UI / "barqawi.css").read_text(encoding="utf-8"))
root = re.search(r":root\s*\{([^}]*)\}", style).group(1)
for tok in ("--fs-xs", "--fs-sm", "--fs-md", "--fs-lg", "--fs-xl", "--fs-2xl", "--gap-1", "--radius", "--ok", "--warn", "--err", "--accent-ui", "--panel", "--line", "--text", "--muted"):
    if tok + ":" not in root: fails.append(f"the token {tok} is not defined in :root")
if float(re.search(r"--fs-xs:\s*([0-9.]+)px", root).group(1)) < 12: fails.append("the smallest text size is under 12 px")
for name, css in (("style.css", style), ("barqawi.css", layer)):
    body = re.sub(r":root[^{]*\{[^}]*\}", "", css)
    for m in re.finditer(r"font-size:\s*([^;}]+)", body):
        v = m.group(1).strip()
        if v.startswith('max(var(--fs-') and v.endswith(', 1em)'): continue
        if not re.fullmatch(r"var\(--fs-[a-z0-9]+\)|max\\(var\\(--fs-[a-z0-9]+\\), 1em\\)|inherit|[0-9.]+em|[0-9.]+%", v): fails.append(f"{name}: a text size off the scale: {v}")
    used = set(re.findall(r"var\((--[a-z0-9-]+)", body))
    for u in sorted(used):
        if u + ":" not in style: fails.append(f"{name}: uses {u}, which is defined nowhere")
hexes = re.findall(r"#[0-9a-fA-F]{3,8}\b", layer)
if [h for h in hexes if h.lower() not in ("#fff", "#000")]: fails.append(f"barqawi.css: colours written out instead of tokens: {sorted(set(hexes))}")
old = len(re.findall(r"#[0-9a-fA-F]{3,8}\b", re.sub(r":root[^{]*\{[^}]*\}", "", style)))
if old > 72: fails.append(f"style.css: {old} colours written out by hand (72 when this check was written): name the new ones by tokens")
print(f"design tokens: {len(fails)} failures")
for f in fails: print("  fail:", f)
sys.exit(1 if fails else 0)
