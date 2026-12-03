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
