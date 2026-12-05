// Checks of the pure helpers of core/pages/gta6-plus.js (no game picture needed): node tools/plus_test.js
const fs = require("fs");
const src = fs.readFileSync(require("path").join(__dirname, "../core/pages/gta6-plus.js"), "utf8");
// (a checkout on Windows may have its lines end in CR LF)
const fn = /function vitMoney[\s\S]*?\n}\r?\n/.exec(src);
if (!fn) throw new Error("vitMoney not found in gta6-plus.js");
const vitMoney = new Function(fn[0] + "; return vitMoney;")();
const cases = [
  ["S1.000", "$1,000"], ["$1,800 - $2,200", "$1,800 - $2,200"], ["S1.8OO - S2.2OO", "$1,800 - $2,200"], ["LOW", "LOW"],
  ["$175,540 LOW", "$175,540 LOW"], ["Sl,500", "$1,500"], ["SOLD", "SOLD"], ["3.5", "3.5"], ["$3.50", "$3.50"],
  ["OFF-ROAD", "OFF-ROAD"], ["Il", "Il"], ["2 Oz", "2 Oz"], ["S", "S"], ["$12.345.678", "$12,345,678"],
  ["S10", "S10"], ["S2000", "S2000"], ["I5", "I5"], ["V8", "V8"], ["$5OO", "$500"], ["1.000", "1.000"],
];
let bad = 0;
for (const [a, want] of cases) {
  const got = vitMoney(a);
  if (got !== want) { bad++; console.error(`vitMoney(${JSON.stringify(a)}) = ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`); }
}
if (bad) process.exit(1);
console.log(`plus_test: ${cases.length} cases ok`);

// The base script's functions the add-on replaces by name are still there, each still a plain `function name(`: a new
// version of the developer's script that renames or drops one would leave Barqawi's fix for it silently unused.
const base = fs.readFileSync(require("path").join(__dirname, "../core/pages/gta6.js"), "utf8");
const replaced = new Set();
for (const m of src.matchAll(/globalThis\.([A-Za-z_]\w*) = function/g)) replaced.add(m[1]);
for (const m of src.matchAll(/for \(const \w+ of \[([^\]]+)\]\) \{\s*(?:const \w+ = globalThis\[\w+\];)?/g)) for (const n of m[1].matchAll(/"([A-Za-z_]\w*)"/g)) replaced.add(n[1]);
for (const m of src.matchAll(/const names = \[([^\]]+)\]/g)) for (const n of m[1].matchAll(/"([A-Za-z_]\w*)"/g)) replaced.add(n[1]);
const gone = [...replaced].filter((n) => !new RegExp(`(^|\\n)\\s*(async\\s+)?function\\s+${n}\\s*\\(`).test(base));
if (replaced.size < 5) { console.error(`only ${replaced.size} replaced functions found in gta6-plus.js: the check itself is broken`); process.exit(1); }
if (gone.length) { console.error(`gta6.js no longer defines: ${gone.join(", ")} (replaced by gta6-plus.js)`); process.exit(1); }
console.log(`plus_test: ${replaced.size} replaced functions still defined by gta6.js (${[...replaced].join(", ")})`);

// The Store's page of a pack: read as a page (its name, its description, the row's name), and a real yes / no dialog —
// its line in the upper half, or no big name at the top left — is left to the dialog's own reader.
{
  const sfn = /function vitStore[\s\S]*?\n}\r?\n/.exec(src);
  if (!sfn) throw new Error("vitStore not found in gta6-plus.js");
  // (stand-ins for the base script's readers: what an area holds, by where it is)
  const make = (areas) => new Function("textBoxes", "segments", sfn[0] + "; return vitStore;")((f, segs) => segs, (f, a) => areas(a));
  const f = { w: 1920, h: 1080 };
  const box = (en, y, h) => ({ en, rect: { x: 0.016, y, w: 0.3, h }, words: en.split(" ").map((text) => ({ text })) });
  const store = make((a) => (a.y < 100 ? [box("VINTAGE VICE CITY PACK", 0.066, 0.054)] : a.y < 300 ? [box("Featuring a timeless sedan and garage alongside Ocean Beach.", 0.135, 0.18), box("ok", 0.4, 0.02)] : a.y > 720 ? [] : [box("VINTAGE VICE CITY PACK PURCHASED", 0.606, 0.05)]));
  // (the same page with a question written under its line: a dialog over a page with a big name, left to the dialog's reader)
  const asked = make((a) => (a.y < 100 ? [box("GAME", 0.066, 0.054)] : a.y < 300 ? [box("Featuring a timeless sedan and garage alongside Ocean Beach.", 0.135, 0.18)] : a.y > 720 ? [box("Are you sure you want to quit?", 0.7, 0.03)] : [box("QUIT", 0.606, 0.05)]));
  if (asked(f, { line: { x: 76, y: 720, w: 350 } }) !== null) { console.error("vitStore: a dialog with its question under the line was taken for the Store"); process.exit(1); }
  const page = store(f, { line: { x: 76, y: 720, w: 350 } });
  const fail = (m) => { console.error("vitStore: " + m); process.exit(1); };
  if (!page || page.menu.length !== 3) fail("the pack's page was not read: " + JSON.stringify(page));
  if (!(page.menu[0].heading && page.menu[0].en === "VINTAGE VICE CITY PACK" && !page.menu[1].heading && page.menu[2].heading)) fail("its name, description and row are not what was read: " + JSON.stringify(page.menu));
  if (page.menu.some((m) => m.item)) fail("a text of the page is drawn as a list row");
  if (store(f, { line: { x: 600, y: 400, w: 700 } }) !== null) fail("a dialog (its line in the upper half) was taken for the Store");
  const dialog = make((a) => (a.y < 100 ? [box("Quit the game?", 0.07, 0.02)] : [box("Are you sure you want to quit to the main menu?", 0.2, 0.05)]));
  if (dialog(f, { line: { x: 76, y: 720, w: 350 } }) !== null) fail("a page with no big name at the top left was taken for the Store");
  if (store(f, null) !== null || store(f, {}) !== null) fail("no line: not the Store");
  console.log("plus_test: the Store's pack page ok");
}

// A card's figures: a value that is a figure alone is cut out of the picture (the game's own digits), a value with a
// word in it stays text for the translator, and a figure found at two places or none is left as it was.
{
  const grab = (name) => { const m = new RegExp("function " + name + "[\\s\\S]*?\\n}\\r?\\n").exec(src); if (!m) throw new Error(name + " not found in gta6-plus.js"); return m[0]; };
  const cuts = [];
  const mk = new Function("shapeIcon", grab("vitMoney") + grab("vitFigure") + grab("vitFigures") + "; return { vitFigure, vitFigures };");
  const { vitFigure, vitFigures } = mk((f, r) => { cuts.push(r); return "data:image/png;base64,AAAA"; });
  const fail = (m) => { console.error("vitFigures: " + m); process.exit(1); };
  for (const [t, want] of [["$1,000", true], ["S1.000", true], ["$1,800 - $2,200", true], ["3/4", true], ["LOW", false], ["$175,540 LOW", false], ["3.5 mi", false], ["OFF-ROAD", false], ["", false], ["S", false]])
    if (vitFigure(t) !== want) fail(`vitFigure(${JSON.stringify(t)}) is not ${want}`);
  const seg = (t, x0) => ({ words: t.split(" ").map((w) => ({ text: w })), x0, y0: 100, x1: x0 + 80, y1: 120 });
  const rows = [{ en: "PRICE", value_en: "S1.000", value_ar: "S1.000", value_icons: [] }, { en: "CLASS", value_en: "LOW", value_ar: "منخفض", value_icons: [] }, { en: "RANGE", value_en: "12", value_ar: "12", value_icons: [] }, { en: "FEATURES", value_en: "", value_icons: ["x"] }];
  vitFigures({}, rows, [seg("PRICE", 10), seg("S1.000", 300), seg("12", 300), seg("12", 500), seg("LOW", 300)]);
  if (!(rows[0].value_cut && rows[0].value_icons.length === 1 && rows[0].value_en === "" && rows[0].value_ar === "")) fail("a price read with a slip was not replaced by the picture's own: " + JSON.stringify(rows[0]));
  if (cuts.length !== 1 || cuts[0].x !== 298 || cuts[0].w !== 84) fail("cut from the wrong place: " + JSON.stringify(cuts));
  if (rows[1].value_cut || rows[1].value_ar !== "منخفض") fail("a word was taken for a figure");
  if (rows[2].value_cut || rows[2].value_en !== "12") fail("a figure read at two places was cut from one of them on a guess");
  if (rows[3].value_icons[0] !== "x") fail("a row of icons was touched");
  console.log("plus_test: a card's figures come from the picture");
}

// The pause menu's "JASON & LUCIA" read as two tabs is one tab again, its box over both; other rows are left alone.
{
  const jfn = /function vitJoinTabs[\s\S]*?\n}\r?\n/.exec(src);
  if (!jfn) throw new Error("vitJoinTabs not found in gta6-plus.js");
  const join = new Function(jfn[0] + "; return vitJoinTabs;")();
  const word = (en) => "ar:" + en;
  const r = (x, w) => ({ x, y: 0.02, w, h: 0.05 });
  const two = [{ en: "JASON", ar: "j", rect: r(0.35, 0.054), selected: false, fg: "#fff" }, { en: "LUCIA", ar: "l", rect: r(0.396, 0.077), selected: false, fg: "#fff" }, { en: "MAP", ar: "m", rect: r(0.46, 0.06), selected: true, fg: "#f9c" }];
  const got = join(two, word);
  const ok = got.length === 2 && got[0].en === "JASON & LUCIA" && got[0].ar === "ar:JASON & LUCIA" && Math.abs(got[0].rect.x - 0.35) < 1e-9 && Math.abs(got[0].rect.w - 0.123) < 1e-9 && got[1].en === "MAP" && got[1].selected;
  // (the Settings row's own "JASON" and "LUCIA" tabs, apart from each other, stay two)
  const apart = join([{ en: "JASON", ar: "j", rect: r(0.2, 0.05) }, { en: "LUCIA", ar: "l", rect: r(0.26, 0.05) }], word);
  // (the Progress page's GENERAL / JASON / LUCIA, even with boxes that touch)
  const progress = join([{ en: "GENERAL", ar: "g", rect: r(0.1, 0.06) }, { en: "JASON", ar: "j", rect: r(0.2, 0.06) }, { en: "LUCIA", ar: "l", rect: r(0.25, 0.06) }], word);
  if (progress.length !== 3) { console.error("vitJoinTabs joined the Progress page's tabs:", JSON.stringify(progress)); process.exit(1); }
  const sel = join([{ en: "JASON", ar: "j", rect: r(0.35, 0.05), selected: false, fg: "#fff" }, { en: "LUCIA", ar: "l", rect: r(0.39, 0.07), selected: true, fg: "#f9c" }], word);
  if (!ok || apart.length !== 2 || sel.length !== 1 || !sel[0].selected || sel[0].fg !== "#f9c" || join(null, word) !== null) { console.error("vitJoinTabs:", JSON.stringify(got), JSON.stringify(apart), JSON.stringify(sel)); process.exit(1); }
  console.log("plus_test: the two halves of JASON & LUCIA are one tab");
}
