// The Arabic window on a Mac says nothing of Windows: node tools/ar_mac_check.js (run from the repository's root).
// Fails on an Arabic text that names the Ctrl key, "this PC / computer", a Windows path, or the app by the
// developer's name where Barqawi's own window is meant (the developer's server, TV app and the .app's file name aside).
const fs = require("fs");
global.I18N = { dicts: {}, add(l, d) { this.dicts[l] = d; } };
eval(fs.readFileSync(require("path").join(__dirname, "../core/web/i18n/ar.js"), "utf8"));
const bad = [];
for (const [en, ar] of Object.entries(I18N.dicts.ar)) {
  const own = !/TV|server/i.test(en);
  if (/Ctrl|هذا الكمبيوتر|هذا الحاسوب|[A-Za-z]\\[A-Za-z]/.test(ar)) bad.push([en, ar]);
  else if (own && /VI Translator(?!\.app| ‹)/.test(ar)) bad.push([en, ar]);
  else if (/Windows/.test(ar) && !/Windows/.test(en)) bad.push([en, ar]);
}
for (const [en, ar] of bad) console.error(`${en.slice(0, 70)} => ${ar.slice(0, 120)}`);
if (bad.length) process.exit(1);
console.log("ar_mac_check: ok");
