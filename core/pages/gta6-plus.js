// pages-extension: 1
// GTA VI's pages, added to the app's own script (core/pages/gta6.js, which stays as it is): run after
// it, in the same engine. Each change replaces one of its functions by name, falling back to it.

// The map's objective card: GTA VI draws its top line in the colour of the mission's character or kind,
// not only Lucia's pink — Jason's blue, a stranger's yellow, green, orange, white. The card is the same box
// whatever the line's colour: tried in the base script's pink first, then in the others.
(function () {
  if (typeof objectiveCard !== "function") return;
  const base = objectiveCard;
  const COLORS = [
    [90, 170, 255], [120, 200, 255], [255, 210, 80], [250, 170, 60], [120, 220, 120], [80, 220, 200],
    [190, 140, 255], [255, 90, 90],
  ];
  function objectiveCardIn(f, color) {
    const zone = pxRect(f, { x: 0.05, y: 0.06, w: 0.36, h: 0.1 });
    // (its top: the picture under it may be pink too; the line itself measured in a thin band there)
    const any = f.pixels(zone, { step: 1, near: color, tol: 55 });
    if (!any.box) return null;
    const line = f.pixels({ x: zone.x, y: any.box.y, w: zone.w, h: Math.ceil(f.h * 0.008) }, { step: 1, near: color, tol: 55, median: true });
    if (!line.box || line.box.w < f.w * 0.15) return null;
    const x0 = line.box.x, x1 = line.box.x + line.box.w, top = line.box.y + line.box.h;
    // (the card's own dark body under the line: the map's green land or a blue sea matched a line's colour,
    // and an index row under it became a card with a name and no text)
    const under = f.median({ x: x0 + 4, y: top + 3, w: x1 - x0 - 8, h: Math.max(6, Math.round(f.h * 0.02)) }, { step_x: 3, step_y: 2 });
    // (the body is four fifths dark over whatever the map shows: 24 + a fifth of the ground, under 80 even
    // over white — and well under the land's own green or the sea's blue. With some room: 110.)
    if (!under || Math.max(under.r, under.g, under.b) > 110) return null;
    const segs = segments(f, { x: x0 + 2, y: top + 2, w: x1 - x0 - 4, h: Math.floor(f.h * 0.2) }, { scale: 2 }, 3)
      .filter((s) => s.words.some((w) => /\p{L}{2}/u.test(w.text)));
    if (!segs.length) return null;
    // the lines that belong to it: each a line's pitch under the one before (the map's own names further down don't)
    const lines = [segs[0]];
    for (const s of segs.slice(1)) {
      const prev = lines[lines.length - 1];
      if (s.y0 - prev.y1 > prev.h * 1.4) break;
      lines.push(s);
    }
    const words = (s) => s.words.map((w) => w.text).join(" ");
    // (the picture before the name reads as a stray letter, "n COMING HOME": the name's own words only)
    const tw = lines[0].words.filter((w) => /\p{L}{2}/u.test(w.text));
    if (!tw.length) return null;
    const title = { words: tw, y0: Math.min(...tw.map((w) => w.y)), y1: Math.max(...tw.map((w) => w.y + w.h)) };
    title.h = title.y1 - title.y0;
    const body = lines.slice(1);
    const tx = Math.min(...tw.map((w) => w.x));
    const bottom = Math.max(...lines.map((s) => s.y1)) + Math.round(title.h * 0.9);
    // the character's picture: left of the name, about as tall as two of its lines
    const s = Math.round((tx - x0) * 0.66), py = Math.round((title.y0 + title.y1) / 2 - s / 2);
    const pic = s >= 8 ? f.icon({ x: x0 + Math.round((tx - x0) * 0.24), y: py, w: s, h: s }, 0) : null;
    const hs = body.map((b) => b.h).sort((a, b) => a - b);
    return {
      rect: f.box(x0, line.box.y, x1 - x0, bottom - line.box.y),
      bg: "rgba(14, 16, 30, 0.8)",
      border: hex(line.median || { r: color[0], g: color[1], b: color[2] }),
      border_h: line.box.h / f.h,
      pic: pic || "",
      title_en: words(title),
      title_h: title.h / f.h,
      text_en: body.map(words).join(" "),
      text_h: (hs.length ? hs[Math.floor(hs.length / 2)] : title.h) / f.h,
    };
  }

  globalThis.objectiveCard = function (f) {
    const pink = base(f);
    if (pink) return pink;
    // (a downloaded base script that renamed a helper: the base's card only, the map page unharmed)
    try {
      // (the map's index open: its rows are no card)
      if (typeof mapIndexOpen === "function" && typeof mapStrip === "function" && mapStrip(f) && mapIndexOpen(f)) return null;
      for (const c of COLORS) {
        const card = objectiveCardIn(f, c);
        if (card) return card;
      }
    } catch (e) {
      return null;
    }
    return null;
  };
})();

// ------------------------------------------------------------------ a scanned car's card
// Scanning a car with the phone's WAiNK app (Moses' garage) puts its card bottom right: a dark navy band with the
// make and model ("VAPID / MONTAGNE XL"), then rows of a name and a value ("ACCESS — LOCKED 🔑", "SECURITY —
// ALARMED", "TRACKER — NONE", "SELL VALUE — $550", "COST TO REGISTER — $3,400"). The names and the words among
// the values are written over the English, in their places; the make, the model and the prices stay. A card
// beside the game: the subtitles go on under it (`beside`).
(function () {
  const CAR_WORDS = {
    ar: {
      "ACCESS": "الوصول", "SECURITY": "الحماية", "TRACKER": "جهاز التتبّع", "SELL VALUE": "قيمة البيع",
      "COST TO REGISTER": "رسوم التسجيل", "CONDITION": "الحالة", "VALUE": "القيمة", "OWNER": "المالك",
      "LOCKED": "مقفلة", "UNLOCKED": "غير مقفلة", "ALARMED": "بإنذار", "NO ALARM": "بلا إنذار", "NONE": "لا يوجد",
      "FITTED": "مركّب", "YES": "نعم", "NO": "لا", "STOLEN": "مسروقة", "REGISTERED": "مسجّلة", "UNREGISTERED": "غير مسجّلة",
      "DAMAGED": "متضررة", "GOOD": "جيدة", "POOR": "سيئة", "EXCELLENT": "ممتازة", "UNKNOWN": "غير معروف",
    },
  };
  const NAMES = ["ACCESS", "SECURITY", "TRACKER", "SELL VALUE", "COST TO REGISTER", "CONDITION", "VALUE", "OWNER"];
  const word = (en) => {
    const t = CAR_WORDS[vi.lang()] || {};
    // (the condensed capitals read with digits or a stray letter now and then: "L0CKED", "NONE.")
    const k = en.toUpperCase().replace(/0/g, "O").replace(/[^A-Z ]/g, "").replace(/\s+/g, " ").trim();
    return t[k] || "";
  };

  // the navy band: dark, a little blue, a band of rows tall, with white letters in it
  function carCard(f) {
    const x0 = Math.round(f.w * 0.772), sw = Math.round(f.w * 0.08);
    const navy = (y) => {
      const m = f.median({ x: x0, y, w: sw, h: 2 }, { step_x: 3, step_y: 1 });
      return !!m && Math.max(m.r, m.g, m.b) < 48 && m.b - m.r >= 4;
    };
    const step = 2, want = Math.round(f.h * 0.045);
    let run = 0;
    for (let y = Math.round(f.h * 0.3); y < Math.round(f.h * 0.86); y += step) {
      if (navy(y)) {
        run += step;
        continue;
      }
      // (a band of one row's height: a night sky or the map's sea is far taller)
      if (run >= want && run <= f.h * 0.09) {
        const top = y - run;
        const head = { x: x0 - Math.round(f.w * 0.008), y: top, w: Math.round(f.w * 0.2), h: run };
        const ink = f.pixels(head, { step: 2, bright: [190, 255], spread: [0, 40] });
        // (and white names under it, at its left: the rows)
        const rows = f.pixels({ x: head.x, y: y + 4, w: Math.round(f.w * 0.06), h: Math.round(f.h * 0.2) }, { step: 2, bright: [190, 255], spread: [0, 40] });
        // (the rows a lighter grey than the band: a dark scene under a dark band is not the card)
        const band = f.median(head, { step_x: 3, step_y: 2 });
        const under = f.median({ x: x0, y: y + Math.round(f.h * 0.02), w: sw, h: Math.round(f.h * 0.1) }, { step_x: 3, step_y: 2 });
        const lighter = !!band && !!under && under.r + under.g + under.b >= band.r + band.g + band.b + 45;
        if (lighter && ink.count >= 20 && rows.count >= 30) return { x: head.x, top, band: y, right: Math.min(Math.round(f.w * 0.995), f.w - 1) };
      }
      run = 0;
    }
    return null;
  }

  pages.add({
    id: "gta6_car_card",
    option: "game_notices",
    beside: true,
    present(f) {
      return carCard(f);
    },
    read(f, k) {
      if (!k) return null;
      const area = { x: k.x, y: k.band, w: k.right - k.x, h: Math.min(Math.round(f.h * 0.34), f.h - k.band - 2) };
      const segs = segments(f, area, { scale: 2 }, 2.5);
      const menu = [];
      let names = 0;
      const mid = k.x + (k.right - k.x) * 0.5;
      for (const s of segs) {
        const en = s.words.map((w) => w.text).join(" ").trim();
        const ar = word(en);
        if (!ar) continue;
        const isName = s.x0 < mid && NAMES.includes(en.toUpperCase().replace(/0/g, "O").replace(/[^A-Z ]/g, "").replace(/\s+/g, " ").trim());
        if (isName) names++;
        const h = s.y1 - s.y0, pad = Math.round(h * 0.35);
        // a name's box reaches to the card's middle (a longer word has room); a value's covers its word only
        const x0 = s.x0 - pad, x1 = isName ? Math.max(s.x1 + pad, Math.round(mid)) : s.x1 + pad;
        const box = { x: x0, y: s.y0 - pad, w: x1 - x0, h: h + 2 * pad };
        const bg = f.median(box, { step_x: 2, step_y: 2, exclude: [s.x0 - 1, s.y0 - 1, s.x1 + 1, s.y1 + 1] });
        if (!bg) continue;
        // (its letters' own colour: a value the game writes pale — "NONE", greyed out — was drawn in full white,
        // the brightest thing on the card)
        const fg = f.contrast({ x: s.x0, y: s.y0, w: s.x1 - s.x0, h: s.y1 - s.y0 }, bg, 0.15) || { r: 255, g: 255, b: 255 };
        menu.push({
          en, ar, fixed: true, icons: [], lines: 1,
          rect: f.box(box.x, box.y, box.w, box.h), bg: hex(bg), fg: hex(fg),
          line_h: h / f.h, size: 1.25, font: "title", weight: 700, align: isName ? "left" : "right", wrap: "no",
          item: false, right: !isName, missed: 0,
        });
      }
      // (two of its names at least: a car's card, not words that happen to be on a dark band)
      if (names < 2) return null;
      this.at = k.band;
      const buttons = readButtons(f);
      return { id: "gta6_car_card", title: { x: 0, y: 0, w: 0, h: 0 }, menu, buttons, buttons_row: buttonsRow(buttons) };
    },
    // still up: the band where it was (another car's card is read again)
    same(f) {
      const k = carCard(f);
      return !!k && Math.abs(k.band - this.at) <= 4;
    },
  });
})();

// ------------------------------------------------------------------ the menu's own words, exactly
// The base script's word list is looked up by letters only ("Game" = "GAME /", "On" = "ON"), so when two of
// its entries share their letters the last one wins: the settings' "On" / "Off" read as the items wheel's
// worn / not worn (مرتدى / منزوع), "Game" kept the slash of "GAME /", "Save Game" the question mark of
// "SAVE GAME?". Here the entry written most like what was read wins: the very same text, else the same
// punctuation and the same capitals. And a heading in capitals with one letter misread ("CAME", "JAME") is
// the one word of its length it can be, when only one is.
(function () {
  if (typeof ownWord !== "function" || typeof WORDS !== "object") return;
  const base = ownWord;
  const BY_KEY = {};
  const index = (lang) => {
    if (BY_KEY[lang]) return BY_KEY[lang];
    const m = {};
    for (const src of [(typeof HELP_TOPICS === "object" && HELP_TOPICS[lang]) || {}, WORDS[lang] || {}]) {
      for (const [en, t] of Object.entries(src)) (m[wordKey(en)] = m[wordKey(en)] || []).push([en, t]);
    }
    return (BY_KEY[lang] = m);
  };
  const marks = (s) => String(s).replace(/[\p{L}\p{N}\s]/gu, "");
  const shape = (s) => (/\p{Ll}/u.test(s) ? "mixed" : "caps");
  // one letter apart, same length
  const oneOff = (a, b) => {
    if (a.length !== b.length) return false;
    let d = 0;
    for (let i = 0; i < a.length && d < 2; i++) if (a[i] !== b[i]) d++;
    return d === 1;
  };
  // (built now, while the script loads with time to spare: built in a page's first read, the word lists
  // took that read past its time limit now and then, and the first page opened showed nothing)
  try {
    index(vi.lang());
    base("MAP");
  } catch (e) {
    // (built on first use instead)
  }
  globalThis.ownWord = function (en, exact) {
    try {
      const lang = vi.lang();
      const s = String(en).trim();
      const list = index(lang)[wordKey(s)] || [];
      if (list.length > 1) {
        const same = list.find(([e]) => e === s) ||
          list.find(([e]) => marks(e) === marks(s) && shape(e) === shape(s)) ||
          list.find(([e]) => marks(e) === marks(s));
        if (same) return same[1];
      }
      const got = base(en, exact);
      if (got || exact) return got;
      // (a place or a name the names dictionary has: the map's "KELLY COUNTY", "Gulf of Leonida")
      const named = typeof vi.name === "function" ? vi.name(s) : "";
      if (named) return named;
      // (a capitals heading, 3–6 letters, one misread: "CAME" for "GAME")
      if (/^\p{Lu}{3,6}$/u.test(s)) {
        const k = wordKey(s);
        const near = Object.entries(index(lang)).filter(([key, l]) => oneOff(key, k) && l.some(([e]) => shape(e) === "caps"));
        if (near.length === 1) {
          const w = near[0][1].find(([e]) => marks(e) === "" && shape(e) === "caps") || near[0][1][0];
          return w[1];
        }
      }
      return got;
    } catch (e) {
      return base(en, exact);
    }
  };
})();

// ------------------------------------------------------------------ the selected row, settled
// The pause menu's read waits while its white selection bar slides between rows: a row's middle must be
// within a fifth of the bar's height of the bar's middle. Apple's Vision boxes a line a little higher or
// lower than the letters, so on the Mac a settled bar was taken for a sliding one on the first page and
// on Help (nothing translated there). A row the bar covers for most of its height has the bar's middle.
(function () {
  const names = ["readHome", "readPlain", "readTabsPage", "readHub", "readDialog"];
  if (typeof selectionBar !== "function") return;
  const settle = (f, r) => {
    if (!r || !Array.isArray(r.menu)) return r;
    const bar = selectionBar(f);
    if (!bar) return r;
    const mid = bar.y + bar.h / 2;
    for (const m of r.menu) {
      if (!m || !m.rect || m.rect.x >= 0.4) continue;
      const y0 = m.rect.y * f.h, y1 = (m.rect.y + m.rect.h) * f.h, h = y1 - y0;
      const over = Math.min(y1, bar.y + bar.h) - Math.max(y0, bar.y);
      if (h > 0 && over >= h * 0.6) m.mid = mid;
      else if (typeof m.mid !== "number") m.mid = (y0 + y1) / 2;
    }
    return r;
  };
  for (const n of names) {
    const base = globalThis[n];
    if (typeof base !== "function") continue;
    globalThis[n] = function () {
      const r = base.apply(this, arguments);
      try {
        return settle(arguments[0], r);
      } catch (e) {
        return r;
      }
    };
  }
})();

// ------------------------------------------------------------------ the hub's selected tab
// On the hub (Map, Brief, Progress, Jason & Lucia) the open tab is dark letters on pink, and OCR often misses
// it ("RIEF" or nothing): the tab row then has no selected tab. It is named by the tabs either side, as the
// Settings and Help pages name theirs, and drawn on the pink box.
(function () {
  if (typeof readHub !== "function" || typeof byNeighbours !== "function") return;
  const base = readHub;
  globalThis.readHub = function (f, k) {
    const r = base(f, k);
    try {
      const pink = k && k.pink;
      if (!r || !pink || !Array.isArray(r.tabs) || r.tabs.some((t) => t.selected)) return r;
      // (a misread of the open tab under the pink: dropped, named again below)
      const tabs = r.tabs.filter((t) => !(t.rect && Math.abs((t.rect.x + t.rect.w / 2) * f.w - (pink.x + pink.w / 2)) < pink.w * 0.6));
      const xs = tabs.map((t) => (t.rect.x + t.rect.w / 2) * f.w);
      const order = tabs.map((t, i) => [t, xs[i]]).sort((a, b) => a[1] - b[1]);
      const i = order.filter(([, x]) => x < pink.x + pink.w / 2).length;
      const names = order.map(([t]) => t.en);
      names.splice(i, 0, null);
      const en = byNeighbours(names, i, TAB_ROWS);
      if (!en) return r;
      const bg = f.median(pink, { step_x: 2, step_y: 2 }) || { r: 255, g: 255, b: 255 };
      const fg = f.contrast(pink, bg, 0.1) || { r: 0, g: 0, b: 0 };
      const sel = { en, ar: ownWord(en), rect: f.box(pink.x, pink.y, pink.w, pink.h), bg: hex(bg), fg: hex(fg), selected: true };
      const out = order.map(([t]) => t);
      out.splice(i, 0, sel);
      return Object.assign({}, r, { tabs: out });
    } catch (e) {
      return r;
    }
  };
})();

// ------------------------------------------------------------------ a tab row read as one word
// A reader can give a whole row of tabs as one word or one box ("CONTROL SCHEMECONTROLLERGAMEPLAY…",
// "JASON & LUCIA MAP BRIEF PROGRESS" in one place): the row then has one "tab" and the page is dropped.
// When a piece of the row spells two or more tabs of a known row in order, the tabs are found again by
// their ink: the row's bright shapes, grouped until there are as many groups as names, each group a tab.
(function () {
  if (typeof readTabs !== "function" || typeof TAB_ROWS === "undefined") return;
  const base = readTabs;
  const caps = (s) => String(s).toUpperCase().replace(/[^A-Z0-9]/g, "");
  // the tab names a run of letters spells, in a known row's order: between two names up to two stray
  // letters (an icon read as "G", "NO"), a name's first or last letter may be lost ("RIEF"), and what's left
  // at the end is a name cut by the fade ("ACCO") or an icon ("RI")
  function spell(text) {
    const s = caps(text);
    let best = null;
    const at = (n, pos) => {
      for (let skip = 0; skip <= 2; skip++) {
        const p = pos + skip;
        if (s.startsWith(n, p)) return p + n.length;
        if (n.length >= 4 && s.startsWith(n.slice(1), p)) return p + n.length - 1;
        if (n.length >= 4 && s.startsWith(n.slice(0, -1), p)) return p + n.length - 1;
      }
      return -1;
    };
    for (const row of TAB_ROWS) {
      for (let start = 0; start < row.length; start++) {
        let pos = 0;
        const got = [];
        let j = start;
        for (; j < row.length && pos < s.length; j++) {
          const end = at(caps(row[j]), pos);
          if (end < 0) break;
          got.push(row[j]);
          pos = end;
        }
        const left = s.slice(pos);
        const cut = j < row.length && left.length >= 2 && caps(row[j]).startsWith(left.slice(0, Math.min(left.length, 3)));
        if (got.length >= 2 && (left.length <= 4 || cut) && (!best || got.length > best.length)) best = got;
      }
    }
    return best;
  }
  // The row's shapes matched to the names, left to right: each name takes one to four shapes side by side
  // (its words), a shape no name was read from (an icon, a tab cut by the fade) is left out; the match whose
  // widths best fit the names' letters wins (one letter's width from all the shapes and all the letters).
  // None when even the best fits badly: then the reader's own tabs stand.
  function place(blobs, names) {
    const n = names.length, m = blobs.length;
    if (!n || m < n) return null;
    const chars = names.map((t) => caps(t).length + (String(t).trim().split(/\s+/).length - 1));
    const ink = blobs.reduce((a, b) => a + b.w, 0);
    const letter = ink / chars.reduce((a, b) => a + b, 0);
    const SKIP = 0.5, GROUP = 4;
    const cost = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(Infinity));
    const from = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(null));
    cost[0][0] = 0;
    for (let jj = 1; jj <= m; jj++) { cost[0][jj] = cost[0][jj - 1] + SKIP; from[0][jj] = [0, jj - 1]; }
    for (let ii = 1; ii <= n; ii++) {
      for (let jj = 1; jj <= m; jj++) {
        let best = [cost[ii][jj - 1] + SKIP, [ii, jj - 1]];
        for (let k = 1; k <= GROUP && k <= jj; k++) {
          const a = blobs[jj - k], b = blobs[jj - 1];
          const w = b.x + b.w - a.x;
          const c = cost[ii - 1][jj - k] + Math.abs(Math.log(Math.max(w, 1) / Math.max(chars[ii - 1] * letter, 1)));
          if (c < best[0]) best = [c, [ii - 1, jj - k]];
        }
        cost[ii][jj] = best[0];
        from[ii][jj] = best[1];
      }
    }
    if (cost[n][m] / n > 0.45) return null;
    const out = new Array(n);
    let ii = n, jj = m;
    while (ii > 0) {
      const [pi, pj] = from[ii][jj];
      if (pi < ii) out[pi] = { x0: blobs[pj].x, x1: blobs[jj - 1].x + blobs[jj - 1].w };
      ii = pi;
      jj = pj;
    }
    return out;
  }
  globalThis.readTabs = function (f, area, tabBox, selected, names, minH, own, fades) {
    const labels = vitJoinTabs(base.apply(this, arguments), ownWord);
    try {
      // (only a row the reader gave as fewer than two tabs: the page is dropped then, its whole body read
      // and thrown away. The Settings and Help rows — boxed tabs side by side, an icon at each end, a tab cut
      // by the fade — Vision mostly reads as tabs of their own, and those stand; when it doesn't — a fade, a
      // compressed frame — the tabs found by their ink keep the page, a name one box off now and then being
      // far better than a page left in English.)
      if (labels.length >= 2) return labels;
      for (const s of segments(f, area, { scale: 2 }, 0.9)) {
        const want = spell(s.words.map((w) => w.text).join(" "));
        if (!want) continue;
        // the bright letters (and the open tab's light box) on the row's text lines, not its underline
        // (the middle of the text's height only: the open tab's box edges and the row's rule are above and below it)
        const cy = (s.y0 + s.y1) / 2, half = Math.max(Math.round(s.h * 0.25), 2);
        const bx0 = Math.max(area.x, s.x0 - Math.round(s.h * 2)), bx1 = Math.min(area.x + area.w, s.x1 + Math.round(s.h * 2));
        const band = { x: bx0, y: Math.round(cy - half), w: bx1 - bx0, h: 2 * half };
        const blobs = f.blobs(band, { gap: Math.max(2, Math.round(s.h * 0.2)), bright: [150, 255], spread: [0, 60] })
          .filter((b) => b.h >= half * 0.6);
        // (the L1 / R1 button icons at the row's ends: a square-ish shape set apart from the rest)
        const icon = (b, gap) => b.w <= s.h * 1.3 && gap > s.h * 0.5;
        let trimmed = blobs.slice();
        if (trimmed.length > want.length && icon(trimmed[0], trimmed[1] ? trimmed[1].x - (trimmed[0].x + trimmed[0].w) : 0)) trimmed = trimmed.slice(1);
        const last = trimmed.length - 1;
        if (trimmed.length > want.length && icon(trimmed[last], trimmed[last - 1] ? trimmed[last].x - (trimmed[last - 1].x + trimmed[last - 1].w) : 0)) trimmed = trimmed.slice(0, -1);
        // (the open tab's light box, when the page found it, is one shape: the open tab)
        let shapes = trimmed;
        if (own) {
          const inPill = (b) => b.x + b.w > own.x && b.x < own.x + own.w;
          shapes = trimmed.filter((b) => !inPill(b));
          shapes.push({ x: own.x, y: own.y, w: own.w, h: own.h, pill: true });
          shapes.sort((a, b) => a.x - b.x);
        }
        const g = place(shapes, want);
        if (!g) continue;
        // (with the open tab's box known, the match must give it one name, about its width)
        if (own) {
          const hit = g.filter((t) => t && t.x0 <= own.x + 2 && t.x1 >= own.x + own.w - 2);
          if (hit.length !== 1 || hit[0].x1 - hit[0].x0 > own.w * 1.15) continue;
        }
        const out = [];
        want.forEach((en, i) => {
          if (!g[i]) return;
          const { x0, x1 } = g[i];
          const y0 = s.y0, y1 = s.y1;
          if (y1 - y0 < minH) return;
          const box = tabBox(x0, y0, x1, y1);
          const bg = f.median(box, { step_x: 2, step_y: 2, exclude: [x0 - 2, y0 - 2, x1 + 2, y1 + 2] });
          if (!bg) return;
          const fg = f.contrast({ x: x0, y: y0, w: x1 - x0, h: y1 - y0 }, bg, 0.15) || { r: 255, g: 255, b: 255 };
          const isSel = selected({ x: x0, y: y0, w: x1 - x0, h: y1 - y0 });
          out.push({ en, ar: ownWord(en), rect: f.box(box.x, box.y, box.w, box.h), bg: hex(bg), fg: hex(fg), selected: isSel });
        });
        if (out.length >= 2) return out;
      }
    } catch (e) {
      // (the reader's own tabs, whatever they are)
    }
    return labels;
  };
})();

// ------------------------------------------------------------------ painting a word out
// Whether the ground round a box is one flat colour (a menu's band): then the word is painted out with that
// colour. Over the scene (gravel, a wall, a car) it is not, and the word is painted out with the scene behind it
// made again from the rows round it (f.patch): a flat box showed there as a smudge.
function vitFlatAround(f, r, bg) {
  if (!bg) return false;
  // (the ground on the word's own line, just left of it, and just under it: a menu's band can end right above
  // its words, the menu's shading over it, and still be one colour where the words are)
  const band = Math.max(2, Math.round(r.h * 0.3));
  // (each of the two flat on its own: a textured ground has a darker or a lighter patch here and there)
  const rule = { step: 1, near: [bg.r, bg.g, bg.b], tol: 12 };
  for (const s of [{ x: r.x - Math.round(r.h * 0.5), y: r.y, w: Math.round(r.h * 0.45), h: r.h }, { x: r.x, y: r.y + r.h, w: r.w, h: band }]) {
    const all = f.pixels(s, { step: 1 }).count;
    if (!all || f.pixels(s, rule).count / all < 0.9) return false;
  }
  return true;
}
// (`reach`: how far above and below it the rows are taken from, no further than the gap to the next line)
function vitPaint(f, r, bg, reach) {
  return vitFlatAround(f, r, bg) || typeof f.patch !== "function" ? "" : f.patch(r, reach) || "";
}

// ------------------------------------------------------------------ the actions, bottom right
// (Barqawi's own page for the corner's actions is gone: the developer's script reads them now — gta6_buttons,
// a page up alongside whatever else is, looked for on every frame. Its buttons are drawn in their place by the
// wrappers below, as the map's are.)


// ------------------------------------------------------------------ the buttons, in place
// The menus' buttons ("BACK ○", "SELECT ✕", a failed mission's "RETRY CHECKPOINT ✕"): their Arabic was drawn
// just above (or beside) the English, both showing. Now each button gets the colour round it (`bg`) and the box
// of its word and icon (`cover`): the overlay paints the English out and draws the Arabic in its place, the
// game's icon where it was, as a game made in Arabic shows them.
(function () {
  function withPlace(f, b) {
    if (!b || !b.text_rect) return b;
    const t = b.text_rect, ic = b.icon_rect;
    const x0 = t.x * f.w, y0 = t.y * f.h, x1 = (t.x + t.w) * f.w, y1 = (t.y + t.h) * f.h;
    const h = y1 - y0, pad = Math.max(2, Math.round(h * 0.45));
    // (the word and its icon together: what is painted out)
    const cx0 = x0, cx1 = ic ? Math.max(x1, (ic.x + ic.w) * f.w) : x1;
    const cy0 = Math.min(y0, ic ? ic.y * f.h : y0), cy1 = Math.max(y1, ic ? (ic.y + ic.h) * f.h : y1);
    const ring = { x: Math.round(cx0 - pad), y: Math.round(cy0 - pad), w: Math.round(cx1 - cx0 + 2 * pad), h: Math.round(cy1 - cy0 + 2 * pad) };
    const bg = f.median(ring, { step_x: 2, step_y: 1, exclude: [Math.round(cx0 - 1), Math.round(cy0 - 1), Math.round(cx1 + 1), Math.round(cy1 + 1)] });
    if (!bg) return b;
    b.bg = hex(bg);
    // (the word alone, short of its icon: the game's own icon stays as it is drawn; and the word with its icon,
    // for a row whose labels need the room the icons are in)
    // (where the word's ink ends and the icon's begins, by columns: OCR's box can run a few pixels past the
    // word, and the icon's place is where the game draws it as a rule, not measured)
    let wx1 = ic ? Math.min(x1 + pad * 0.5, ic.x * f.w - 1) : x1 + pad * 0.5;
    if (ic) {
      const zx = Math.round(x0 + (x1 - x0) * 0.5), zw = Math.round((ic.x + ic.w) * f.w + h - zx);
      // (the icon's full height, its ring's top and bottom: a ring is hollow at the word's height)
      const cols = f.profile({ x: zx, y: Math.round(y0 - h * 0.45), w: zw, h: Math.round(h * 1.9) }, { axis: "cols", step: 1, bright: [80, 255], spread: [0, 45] });
      // runs of ink left to right; the icon is the first run an icon's width (a ring about a letter and a half
      // tall: 0.9 to 2.4 word heights) after a gap wider than a space between letters (half a word height)
      const runs = [];
      for (let i = 0; i < cols.length; i++) {
        if (!cols[i]) continue;
        const r = runs[runs.length - 1];
        if (r && i - r.b <= 2) Object.assign(r, { b: i + 1, top: Math.max(r.top, cols[i]) });
        else runs.push({ a: i, b: i + 1, top: cols[i] });
      }
      // (and taller than the letters: its outline's sides run the ring's whole height, a letter's only the word's)
      for (let k = 1; k < runs.length; k++) {
        const gap = runs[k].a - runs[k - 1].b, w = runs[k].b - runs[k].a;
        if (gap >= h * 0.45 && w >= h * 0.9 && w <= h * 2.4 && runs[k].top >= h * 1.12) {
          wx1 = Math.min(zx + runs[k - 1].b + gap * 0.45, zx + runs[k].a - 2);
          // (the icon as measured: where the next button's label may reach)
          b.icon_at = f.box(zx + runs[k].a, Math.round(y0 - h * 0.45), w, Math.round(h * 1.9));
          break;
        }
      }
    }
    const word = { x: Math.round(x0 - pad * 0.5), y: Math.round(y0 - pad * 0.5), w: Math.round(wx1 - x0 + pad * 0.5), h: Math.round(h + pad) };
    b.cover = f.box(word.x, word.y, word.w, word.h);
    // (what is behind the word, made again from the rows round it: the screen itself, not a flat colour)
    b.patch = vitPaint(f, word, bg, pad);
    b.cover_all = f.box(Math.round(cx0 - pad * 0.5), Math.round(cy0 - pad * 0.4), Math.round(cx1 - cx0 + pad), Math.round(cy1 - cy0 + pad * 0.8));
    return b;
  }
  // (the map's column of buttons too, read by mapPieces since page script 13)
  for (const name of ["readButtons", "readStackedButtons", "mapPieces"]) {
    const base = globalThis[name];
    if (typeof base !== "function") continue;
    globalThis[name] = function (f) {
      const out = base(f);
      try {
        if (Array.isArray(out)) for (const b of out) withPlace(f, b);
      } catch (e) {
        // (as before: drawn beside the English)
      }
      return out;
    };
  }
})();


/** "S1.000 - S2.2OO" -> "$1,000 - $2,200": a figure of money's reading slips put right — one that starts with the
 *  dollar sign, or with an "S" read for it before a figure with its thousands' mark. Words and other figures are left
 *  as they are: a model's name, "S10", is no price. */
// The pause menu's first tab is one tab, "JASON & LUCIA": read as the two names (the "&" lost, or read as a word of
// its own), it came out as two tabs, "JASON" and "LUCIA", their boxes over each other. Two tabs side by side that
// are the two halves of one name the game has are that one tab: its box from the first's left to the second's right.
function vitJoinTabs(labels, word) {
  if (!Array.isArray(labels)) return labels;
  // (not the Progress page's row, where "JASON" and "LUCIA" are tabs of their own beside "GENERAL")
  if (labels.some((l) => l && l.en === "GENERAL")) return labels;
  const out = [];
  for (const l of labels) {
    const p = out[out.length - 1];
    const whole = p && p.en === "JASON" && l && l.en === "LUCIA" ? "JASON & LUCIA" : "";
    // (the two halves of one name: their boxes run into each other — two tabs of a row have room between them)
    if (whole && p.rect && l.rect && l.rect.x <= p.rect.x + p.rect.w) {
      const x1 = Math.max(p.rect.x + p.rect.w, l.rect.x + l.rect.w);
      out[out.length - 1] = Object.assign({}, p, { en: whole, ar: word(whole), rect: Object.assign({}, p.rect, { w: x1 - p.rect.x }), selected: !!(p.selected || l.selected), fg: p.selected ? p.fg : l.selected ? l.fg : p.fg });
      continue;
    }
    out.push(l);
  }
  return out;
}

function vitMoney(t) {
  return String(t).split(/(\s+)/).map((w) => {
    if (!/^[S$][\dOoIl.,]+$/.test(w) || !/\d/.test(w)) return w;
    if (w[0] === "S" && !/[.,][\dOoIl]{3}/.test(w)) return w;
    return "$" + w.slice(1).replace(/[Oo]/g, "0").replace(/[Il]/g, "1").replace(/\.(?=\d{3}(?:\D|$))/g, ",");
  }).join("");
}

// The map's info box of a mission with a checklist ("HOW DO I LOOK?": "☐ Top", "☐ Pants or shorts"): the base script
// ran the checklist's rows into the sentence ("… at Bargain World. Top Pants or shorts") and their boxes were gone;
// the name, not starting with one of its verbs, was kept in English as a place's is. Here: each row with a box before
// it is a row of its own under the sentence, its box cut from the game's picture; a name beside a character's picture
// with no heading over it, or one that asks or exclaims, is a mission's and is translated; and the sentence's letters
// are no bigger than the name's (measured over tall and hanging letters, they came out a third too big).
(function () {
  if (typeof infoCard !== "function") return;
  const base = infoCard;
  globalThis.infoCard = function (f, box, part) {
    // (what the card's reader was given for each piece of text, kept as it reads: a figure's place in the picture)
    const seen = [];
    const realSegments = typeof segments === "function" ? segments : null;
    if (realSegments) {
      globalThis.segments = function () {
        const r = realSegments.apply(this, arguments);
        try {
          for (const s of r) seen.push(s);
        } catch (e) {
          // (not kept)
        }
        return r;
      };
    }
    let out;
    try {
      out = base(f, box, part);
    } finally {
      if (realSegments) globalThis.segments = realSegments;
    }
    if (!out) return out;
    try {
      // (a figure in the card's table — a price, a distance, a count — is not typed again from its reading, where
      // "$1,000" comes out "S1.000": the game's own figure is cut out of the picture and shown as it is)
      vitFigures(f, out.rows, seen);
      if (out.title_fixed && ((out.pic && !out.head_en) || /[?!]$/.test(String(out.title_en).trim()))) {
        out.title_fixed = false;
        out.title_ar = "";
      }
      if (out.text_h && out.title_h && out.text_h > out.title_h * 1.05) out.text_h = out.title_h * 1.05;
      // (a value of money read with a slip, "S1.000" for "$1,000", was drawn so in the card's place over the game's
      // own figure: the dollar sign and the thousands' comma put back, a letter among digits made the digit it is)
      for (const r of out.rows || []) {
        if (r.value_en) r.value_en = vitMoney(r.value_en);
        if (r.value_ar) r.value_ar = vitMoney(r.value_ar);
      }
      if (!out.text_en) return out;
      const W = box.x1 - box.x0, H = box.y1 - box.y0;
      const th = Math.max(8, Math.round((out.text_h || out.title_h) * f.h));
      // (the boxes: hollow squares a little taller than the letters, one under the other at the text's left edge)
      const zone = { x: box.x0 + 2, y: box.y0 + Math.round(H * 0.3), w: Math.round(W * 0.2), h: Math.round(H * 0.7) - 2 };
      // (their outline is dim, about 85 of 255 on the box's 25, grey: found by its top and bottom edges — rows of the
      // picture that are grey from one side of the square to the other — a square's height apart. `blobs` made one
      // shape of the boxes and the letters over them)
      const grey = { step: 1, bright: [62, 125], spread: [0, 26] };
      const edges = [];
      for (let y = zone.y; y < zone.y + zone.h; y++) {
        const p = f.pixels({ x: zone.x, y, w: zone.w, h: 1 }, grey);
        if (!p.box || p.count < th * 0.8 || p.box.w > th * 2.4 || p.count < p.box.w * 0.85) continue;
        const last = edges[edges.length - 1];
        if (last && y - last.y1 <= 1 && Math.abs(last.x - p.box.x) <= 2) last.y1 = y;
        else edges.push({ y0: y, y1: y, x: p.box.x, w: p.box.w });
      }
      const boxes = [];
      for (let a = 0; a + 1 < edges.length; a++) {
        const t = edges[a], b = edges[a + 1], h = b.y1 - t.y0 + 1;
        if (h >= th * 0.9 && h <= th * 2.2 && Math.abs(t.x - b.x) <= 2 && Math.abs(t.w - b.w) <= 3 && Math.abs(t.w - h) <= Math.max(3, h * 0.25)) {
          boxes.push({ x: t.x, y: t.y0, w: t.w, h });
          a++;
        }
      }
      if (!boxes.length || boxes.some((b) => Math.abs(b.x - boxes[0].x) > th * 0.5)) return out;
      const rows = [];
      for (const b of boxes) {
        const r = { x: b.x + b.w + 3, y: b.y - 3, w: box.x1 - (b.x + b.w + 3) - 4, h: b.h + 6 };
        const en = segments(f, r, { scale: 2, accurate: true, part: part || "pause_map_box" }, 3)
          .flatMap((s) => s.words).filter((w) => /\p{L}|\d/u.test(w.text)).map((w) => w.text).join(" ").replace(/\s+/g, " ").trim();
        if (!en) return out;
        rows.push({ en, b });
      }
      // (the rows off the sentence's end, as the base script read them on: only when they're there, word for word)
      const norm = (t) => String(t).toLowerCase().replace(/[^\p{L}\d]+/gu, " ").trim();
      let text = out.text_en;
      for (let i = rows.length - 1; i >= 0; i--) {
        const tw = text.split(" "), rw = norm(rows[i].en).split(" ");
        const tail = tw.slice(-rw.length);
        if (tw.length <= rw.length || norm(tail.join(" ")) !== rw.join(" ")) return out;
        text = tw.slice(0, -rw.length).join(" ");
      }
      out.text_en = text.trim();
      for (const { en, b } of rows) {
        out.sub.push({ en, ar: (typeof ownWord === "function" && ownWord(en, true)) || "", icon: f.icon({ x: b.x - 1, y: b.y - 1, w: b.w + 2, h: b.h + 2 }, 0) || "", h: out.text_h, caps: false, after: true });
      }
    } catch (e) {}
    return out;
  };
})();

// ------------------------------------------------------------------ the Store's page of a pack
// A pack in the Store (its name big at the top left, what it holds in a paragraph under it, a row of picture
// tiles along the bottom) was taken for a yes / no dialog by the line over its tiles: only the row's name
// was read, the pack's name and its description stayed English. Read here for what it is: the name, the
// description, and the row's name — not the captions on the tiles, whose pictures would be boxed over.
function vitStore(f, k) {
  const L = k && k.line;
  if (!L || L.y < f.h * 0.5 || typeof textBoxes !== "function" || typeof segments !== "function") return null;
  const px = (x, y, w, h) => ({ x: Math.round(f.w * x), y: Math.round(f.h * y), w: Math.round(f.w * w), h: Math.round(f.h * h) });
  const title = textBoxes(f, segments(f, px(0.008, 0.055, 0.5, 0.08), { scale: 2 }), 0);
  // (the pack's name: capitals, far bigger than a menu's text)
  const big = title.filter((t) => t && t.en && t.en === t.en.toUpperCase() && /\p{Lu}{3}/u.test(t.en) && t.rect && t.rect.h >= 0.03);
  if (!big.length) return null;
  const text = textBoxes(f, segments(f, px(0.008, 0.135, 0.36, 0.33), { scale: 2 }), 0).filter((t) => t && t.en && t.en.length > 20);
  if (!text.length) return null;
  const x0 = Math.max(L.x - Math.round(f.w * 0.05), 0);
  // (a question written under the line is a dialog's, whatever stands above it: the Store has its tiles there)
  const under = segments(f, { x: x0, y: L.y + 3, w: Math.round(f.w * 0.6), h: Math.round(f.h * 0.1) }, { scale: 2 });
  if (under.reduce((n, s) => n + s.words.filter((w) => /\p{L}{2}/u.test(w.text)).length, 0) >= 3) return null;
  const row = textBoxes(f, segments(f, { x: x0, y: Math.max(L.y - Math.round(f.h * 0.075), 0), w: Math.round(L.w * 1.4), h: Math.round(f.h * 0.07) }, { scale: 2 }), 0);
  return {
    tabs: [],
    menu: [...big.map((b) => Object.assign(b, { item: false, heading: true, weight: 700 })), ...text.map((b) => Object.assign(b, { item: false })), ...row.map((b) => Object.assign(b, { item: false, heading: true, weight: 700 }))],
  };
}
(function () {
  if (typeof readDialog !== "function") return;
  const base = readDialog;
  globalThis.readDialog = function (f, k) {
    try {
      const store = vitStore(f, k);
      if (store) return store;
    } catch (e) {
      // (read as before)
    }
    return base(f, k);
  };
})();

// ------------------------------------------------------------------ a card's figures, from the picture
// A value in a card's table that is a figure and nothing else ("$1,800 - $2,200", "3.5 mi" is not: it has a word):
// the piece of the picture it was read from is found among what the reader was given (`seen`: the segments, each
// with its words and its box), cut out to its shape and put in the row in the text's place.
function vitFigure(t) {
  const s = String(t || "").trim();
  return /\d/.test(s) && /^[\s$€£¥\d.,:%+\-–×x/#SsOoIl]+$/.test(s) && /^[\s$€£¥\d.,:%+\-–×x/#]+$/.test(vitMoney(s));
}
function vitFigures(f, rows, seen) {
  for (const r of rows || []) {
    if (!r || !r.value_en || (r.value_icons || []).length || !vitFigure(r.value_en)) continue;
    const text = (s) => s.words.map((w) => w.text).join(" ").replace(/\s+/g, " ").trim();
    const at = (seen || []).filter((s) => s && s.words && text(s) === r.value_en);
    if (at.length !== 1) continue;
    const s = at[0];
    const cut = typeof shapeIcon === "function" ? shapeIcon(f, { x: s.x0 - 2, y: s.y0 - 3, w: s.x1 - s.x0 + 4, h: s.y1 - s.y0 + 6 }) : "";
    if (!cut) continue;
    r.value_icons = [cut];
    r.value_cut = true;
    r.value_en = "";
    r.value_ar = "";
  }
}
