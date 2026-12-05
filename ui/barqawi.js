// Barqawi 2.0's own layer over the window (app.js stays the engine room): a "Basics" page with the few settings a
// player needs, each with its way back to the best value; one "Start playing" button; four status lights that say
// what is wrong and offer the fix; and "Why wasn't it translated?" — what became of each line read in the last
// half minute. Loaded after app.js: it uses its `cfg`, `save`, `openTab`, `setMode`, `invoke`, `t`.
(function () {
  "use strict";
  const el = (tag, attrs, ...kids) => {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (k === "class") n.className = v;
      else if (k === "text") n.textContent = v;
      else if (k.startsWith("on")) n.addEventListener(k.slice(2), v);
      else if (v !== false && v != null) n.setAttribute(k, v === true ? "" : v);
    }
    for (const kid of kids) if (kid != null) n.append(kid);
    return n;
  };
  const call = (name, args) => invoke(name, args).catch(() => null);
  const LLM = ["claude", "openai"];
  // (marks a text for the translations' check, tools/ui_mock/missing.js: it is put through `t` where it is shown)
  const T = (s) => s;

  // ---------------------------------------------------------------- the best settings
  // What "Back to the best" puts each basic setting to: the values Barqawi ships for a Mac with a PS5.
  const BEST = { cards_in_place: true, phone_look: "glass" };

  // ---------------------------------------------------------------- the Basics page
  function field(label, help, control, reset) {
    const head = el("div", { class: "bq-field-head" }, el("label", { text: label }));
    if (reset) head.append(el("button", { class: "link bq-reset", type: "button", text: t("Back to the best"), onclick: reset }));
    return el("div", { class: "field bq-field" }, head, control, help ? el("p", { class: "muted small", text: help }) : null);
  }
  function select(options, value, onchange) {
    const s = el("select", { onchange: (e) => onchange(e.target.value) });
    for (const [v, label] of options) s.add(new Option(label, v, false, v === value));
    return s;
  }

  function renderBasics() {
    const page = document.getElementById("tab-basic");
    if (!page || !cfg) return;
    page.textContent = "";
    page.append(el("h3", { text: t("Basics") }), el("p", { class: "muted small", text: t("All you need to play. Everything is already set to what works best on a Mac with a PS5: change something only if you want to.") }));

    // (what 2.0 changed in this player's settings, once, with the way back)
    const before = cfg.barqawi_before || {};
    if (Object.keys(before).length) {
      const names = { cards_in_place: t("Mission cards: now in the game's own place (they were a copy beside it)") };
      const list = el("ul", { class: "bq-changes" });
      for (const k of Object.keys(before)) list.append(el("li", { text: names[k] || k }));
      page.append(el("div", { class: "bq-card bq-note" },
        el("b", { text: t("We set your settings to the best ones.") }), list,
        el("div", { class: "row" },
          el("button", { class: "btn", type: "button", text: t("Keep them"), onclick: () => { cfg.barqawi_before = {}; save(false); renderBasics(); } }),
          el("button", { class: "link", type: "button", text: t("Put my old settings back"), onclick: () => { Object.assign(cfg, before); cfg.barqawi_before = {}; save(); syncOld(); renderBasics(); } }))));
    }

    // the translator, and the dialect when it can write one
    const engines = (typeof ENGINES !== "undefined" ? ENGINES : []).filter((e) => e.id === cfg.engine || !e.apple || ["installed", "supported"].includes(typeof appleStatus !== "undefined" ? appleStatus : ""));
    page.append(field(t("Translator"), t("Claude and ChatGPT understand who is speaking and write a dialect (they need a key, about a dollar a game). Apple's is free and works offline."),
      select([["", t("Automatic: {name}", { name: t((engines.find((e) => e.id === autoEngine()) || { name: autoEngine() }).name) })], ...engines.map((e) => [e.id, t(e.name)])], cfg.engine_auto ? "" : cfg.engine,
        (v) => { cfg.engine_auto = !v; cfg.engine = v || autoEngine(); save(false); if (typeof renderEngines === "function") renderEngines(); renderBasics(); }),
      cfg.engine_auto ? null : () => { cfg.engine_auto = true; cfg.engine = autoEngine(); save(false); if (typeof renderEngines === "function") renderEngines(); renderBasics(); }));
    // (the small offline translator chosen — what a new install starts with — while Apple's, far better, is on this
    // Mac with its Arabic downloaded: offered, a click to take)
    if (!cfg.engine_auto && cfg.engine === "local" && typeof appleStatus !== "undefined" && appleStatus === "installed" && engines.some((e) => e.id === "apple")) {
      page.append(el("div", { class: "bq-card" }, el("span", { text: t("Apple's translator is on this Mac and translates better than the small offline one, free and without the internet.") }), " ",
        el("button", { class: "btn", type: "button", text: t("Use Apple's translator"), onclick: () => { cfg.engine = "apple"; save(false); if (typeof renderEngines === "function") renderEngines(); renderBasics(); } })));
    }
    if (LLM.includes(cfg.engine) && !(cfg[`${cfg.engine}_key`] || "").trim()) {
      page.append(el("div", { class: "bq-card bq-warn" }, el("span", { text: t("This translator needs its key before it can translate.") }), " ",
        el("button", { class: "link", type: "button", text: t("Enter the key"), onclick: () => openTab("translator") })));
    }
    if (LLM.includes(cfg.engine) && cfg.target_lang === "ar") {
      const dialects = [["msa", t("Standard Arabic")], ["saudi", t("Saudi")], ["gulf", t("Gulf")], ["egyptian", t("Egyptian")], ["levantine", t("Levantine")]];
      page.append(field(t("Dialect"), t("Lines already translated are shown as they are and made again in the new dialect in the background."),
        select(dialects, cfg.dialect || "msa", (v) => { cfg.dialect = v; save(false); if (typeof renderEngines === "function") renderEngines(); }), null));
    }

    // the dialogue's size: over a built-in game profile (whose areas are the app's) the app's own setting, with a
    // profile of the player's the area's own size
    {
      const builtin = (cfg.builtins || []).find((p) => p.id === cfg.profile);
      const area = (cfg.areas || []).find((a) => a.id === "subtitles");
      const base = builtin ? ((builtin.areas || []).find((a) => a.id === "subtitles") || {}).font_scale || 1 : 1;
      if (area) {
        const now = () => (builtin ? cfg.subtitle_scale || 1 : area.font_scale || 1);
        const val = el("span", { class: "val", text: `${Math.round(now() * 100)}%` });
        const set = (v) => {
          if (builtin) { cfg.subtitle_scale = v; area.font_scale = Math.min(2, Math.max(0.5, base * v)); } else area.font_scale = v;
          val.textContent = `${Math.round(v * 100)}%`;
          save();
        };
        const range = el("input", { type: "range", min: "0.7", max: "1.6", step: "0.05", value: String(now()), "aria-label": t("Subtitle size"), oninput: (e) => set(+e.target.value) });
        page.append(field(t("Subtitle size"), t("100% is the size the game profile gives the dialogue: the size of the game's own subtitles."), el("div", { class: "bq-range" }, range, val),
          () => { set(1); renderBasics(); }));
      }
    }

    // cards and buttons; the phone's bubbles
    page.append(field(t("Mission cards and buttons"), t("In the game's place: the Arabic instead of the English. Beside it: a translated copy, the English still readable."),
      select([["inplace", t("In the game's own place")], ["copy", t("A copy beside the game's")]], cfg.cards_in_place ? "inplace" : "copy", (v) => { cfg.cards_in_place = v === "inplace"; save(false); syncOld(); }),
      () => { cfg.cards_in_place = BEST.cards_in_place; save(false); syncOld(); renderBasics(); }));
    page.append(field(t("Phone messages"), t("The translated messages beside the game's phone."),
      select([["glass", t("Dark glass, white words")], ["phone", t("The game's colours")]], cfg.phone_look === "phone" ? "phone" : "glass", (v) => { cfg.phone_look = v; save(false); syncOld(); }),
      () => { cfg.phone_look = BEST.phone_look; save(false); syncOld(); renderBasics(); }));

    // streaming to Twitch
    const stream = el("input", { type: "checkbox", onchange: (e) => { if (typeof setStreamMode === "function") setStreamMode(e.target.checked); } });
    stream.checked = cfg.stream_mode === true;
    page.append(field(t("I'm streaming (Twitch)"), t("Turns off what costs frames and puts the translation on a solid box that survives the stream's compression."),
      el("label", { class: "check" }, stream, " ", el("span", { text: t("Stream mode") })), null));

    page.append(el("p", { class: "muted small bq-more", text: t("Everything else is under Advanced, on the side.") }));
  }
  // (the same settings' older controls, on their own pages, follow)
  function syncOld() {
    const cp = document.getElementById("cards-place"), pl = document.getElementById("phone-look");
    if (cp) cp.value = cfg.cards_in_place ? "inplace" : "copy";
    if (pl) pl.value = cfg.phone_look === "phone" ? "phone" : "glass";
  }

  // ---------------------------------------------------------------- start playing
  async function startPlaying(btn) {
    btn.disabled = true;
    try {
      const sel = document.getElementById("window_title");
      const ps = await call("ps5_status");
      const linked = ps && ps.console;
      const value = typeof ps5Value !== "undefined" ? ps5Value : null;
      if (!linked || !value) {
        // (no PS5 linked yet: its page, where the link is made)
        setMode("setup");
        openTab("source");
        return;
      }
      if (sel && sel.value !== value) {
        sel.value = value;
        sel.dispatchEvent(new Event("change", { bubbles: true }));
      }
      call("ps5_wake");
      setMode("play");
      waitForPicture();
    } finally {
      btn.disabled = false;
    }
  }

  // After "Start playing": the stage says it is waiting, and — no picture after a while — why, with the way out.
  // (Before, the stage went on saying "No picture yet" whatever happened.)
  let waiting = 0;
  function waitForPicture() {
    const empty = document.getElementById("empty");
    if (!empty) return;
    let note = document.getElementById("bq-start-note");
    if (!note) { note = el("div", { id: "bq-start-note", class: "bq-start-note", role: "status", "aria-live": "polite", dir: document.documentElement.dir || "ltr" }); empty.append(note); }
    const run = ++waiting, t0 = Date.now(), limit = window.BARQAWI_WAIT_MS || 30000;
    const has = () => typeof shown !== "undefined" && shown.w > 0;
    note.className = "bq-start-note bq-busy";
    note.replaceChildren(el("i", { class: "bq-spin", "aria-hidden": "true" }), el("span", { text: t("Waking the PS5 and waiting for its picture…") }));
    const tick = async () => {
      if (run !== waiting) return;
      if (has()) { note.replaceChildren(); note.className = "bq-start-note"; return; }
      if (Date.now() - t0 < limit) return setTimeout(tick, 500);
      const board = (await call("status_board")) || [];
      if (run !== waiting || has()) return;
      const s = board.find((l) => l.id === "stream" && l.level !== "ok");
      const why = s ? t(WHY[s.why] || s.why) : t("The PS5 did not send its picture. It may be off at the wall, or on another network.");
      const fix = s && s.fix && FIX[s.fix] && FIX[s.fix][1] ? el("button", { class: "btn", type: "button", text: t(FIX[s.fix][0]), onclick: FIX[s.fix][1] }) : null;
      note.className = "bq-start-note bq-failed";
      note.replaceChildren(el("b", { text: t("No picture came.") }), el("span", { text: ` ${why}` }),
        el("div", { class: "row" }, fix, el("button", { class: "btn", type: "button", text: t("Try again"), onclick: () => startPlaying(document.getElementById("bq-start")) }),
          el("button", { class: "link", type: "button", text: t("Open the PS5's page"), onclick: () => { setMode("setup"); openTab("source"); } })));
    };
    setTimeout(tick, 500);
  }

  // ---------------------------------------------------------------- the status lights
  const WHY = {
    no_ps5: T("No PS5 is linked yet."), network: T("The Mac's network could be better for the stream."), soft_decoder: T("The picture is decoded by the processor, not the graphics chip: it may stutter."),
    stream_ok: T("The stream is fine."), not_streaming: T("The PS5 is linked but its picture isn't playing."), ps5_error: T("The PS5 connection reported an error."), port_busy: T("Another program (or a second Barqawi) is using the port the picture comes through: there will be no picture."), not_reading: T("Nothing is being read yet."), read_slow: T("Reading the text is slow on this Mac right now."), read_stalls: T("The reading stopped a few times."),
    read_ok: T("The text is read quickly."), apple_pack: T("Apple's Arabic isn't downloaded: the weak offline translator is translating."), translate_slow: T("The translator answers slowly."),
    translator_ok: T("The translator answers quickly."), memory_high: T("Barqawi is using a lot of memory."), system_ok: T("The Mac is fine."), no_memory_figure: T("The memory can't be read."),
  };
  const NAMES = { stream: T("Stream"), read: T("Reading"), translator: T("Translator"), system: T("Mac") };
  const FIX = {
    link_ps5: [T("Link a PS5"), () => { setMode("setup"); openTab("source"); }],
    perf_light: [T("Open performance settings"), () => { setMode("setup"); openTab("profile"); }],
    apple_get: [T("Download Arabic for Apple translation"), () => call("open_translation_settings")],
    translator: [T("Choose another translator"), () => { setMode("setup"); openTab("basic"); }],
    restart: [T("How to fix: quit Barqawi and open it again"), null],
  };
  let lights = [];
  function drawLights() {
    const bar = document.getElementById("bq-lights");
    if (!bar) return;
    bar.textContent = "";
    for (const l of lights) {
      bar.append(el("span", { class: `bq-light bq-${l.level}`, title: `${t(NAMES[l.id] || l.id)}: ${t(WHY[l.why] || l.why)}` }, el("i"), el("span", { text: t(NAMES[l.id] || l.id) })));
    }
    const worst = lights.some((l) => l.level === "bad") ? "bad" : lights.some((l) => l.level === "warn") ? "warn" : "ok";
    bar.dataset.worst = worst;
    if (!document.getElementById("bq-status-pop").hidden) drawStatusPop();
  }
  let popDrawn = "";
  function drawStatusPop() {
    const pop = document.getElementById("bq-status-pop");
    // (only when something changed: a button rebuilt under the pointer loses its click)
    const sig = JSON.stringify(lights);
    if (sig === popDrawn && pop.childElementCount) return;
    popDrawn = sig;
    pop.textContent = "";
    pop.append(el("h4", { text: t("What's going on") }));
    for (const l of lights) {
      const fix = l.fix && FIX[l.fix];
      const row = el("div", { class: `bq-row bq-${l.level}` }, el("i"),
        el("div", {}, el("b", { text: t(NAMES[l.id] || l.id) }), el("div", { class: "small", text: t(WHY[l.why] || l.why) }),
          l.detail ? el("div", { class: "muted small", dir: "auto", text: l.why === "network" ? t(l.detail) : l.detail }) : null,
          fix ? (fix[1] ? el("button", { class: "btn", type: "button", text: t(fix[0]), onclick: () => { pop.hidden = true; fix[1](); } }) : el("div", { class: "small", text: t(fix[0]) })) : null));
      pop.append(row);
    }
  }
  async function pollLights() {
    // (not while the window is hidden or minimised)
    if (document.hidden) return;
    const b = await call("status_board");
    if (Array.isArray(b) && JSON.stringify(b) !== JSON.stringify(lights)) { lights = b; drawLights(); }
  }

  // ---------------------------------------------------------------- why wasn't it translated?
  const AREA = { subtitles: T("Subtitles"), notes: T("Notifications"), prompts: T("Prompts"), instructions: T("Instructions"), help: T("Help"), objective: T("Objective"), __menu: T("Menu, card or phone text"), __screen_reason: T("Game page text") };
  function whyText(line) {
    const last = line.steps[line.steps.length - 1] || {};
    if (line.state === "shown") {
      const a = line.steps.find((s) => s.step === "answered") || {};
      return [t("Translated and shown"), a.why === "memory" ? t("from the memory, at once") : t("by {engine} in {ms} ms", { engine: a.why || "?", ms: a.ms || 0 })];
    }
    if (line.state === "answered") return [t("Translated, waiting its turn to show"), ""];
    if (line.state === "waiting") return [line.ago_ms > 1500 ? t("Still at the translator: it is slow to answer") : t("At the translator"), ""];
    const why = String(line.why || last.why || "");
    if (why === "half") return [t("Read in pieces: its full line is translated instead"), ""];
    if (why === "replaced") return [t("Not translated: the text changed before the translation was ready"), t("Usually a line read in pieces while it was still appearing. Its full line is translated instead.")];
    if (why === "gone") return [t("Not shown: the text left the screen before its translation came"), t("The translation is kept, so it shows at once the next time.")];
    if (why.startsWith("failed")) return [t("The translator failed on this line"), why.replace(/^failed:\s*/, "")];
    return [t("Not shown"), why];
  }
  // (`only`: one read area's lines — the one whose text was clicked on the picture)
  async function drawWhy(pop = document.getElementById("bq-why-pop"), only = null) {
    let lines = (await call("line_trace", { secs: 30 })) || [];
    if (only) lines = lines.filter((l) => l.area === only);
    const checks = (await call("area_debug")) || {};
    pop.textContent = "";
    pop.append(el("h4", { text: t("Why wasn't it translated?") }), el("p", { class: "muted small", text: only ? t("What the app read here in the last 30 seconds, and what became of it.") : t("Every line the app read in the last 30 seconds, and what became of it.") }));
    // (text on screen now that the reader left out, with the reason, when the check mode is on)
    for (const [id, a] of Object.entries(checks)) {
      if (!a || !a.drop || !a.read || (only && id !== only)) continue;
      const reason = typeof DROP_WHY !== "undefined" && DROP_WHY[a.drop] ? t(DROP_WHY[a.drop]) : a.drop;
      pop.append(el("div", { class: "bq-line bq-bad" }, el("div", { class: "bq-en", dir: "ltr", text: String(a.read).slice(0, 140) }), el("b", { text: t("Read but left out: {reason}", { reason }) }), el("div", { class: "muted small", text: t(AREA[id] || id) })));
    }
    if (!lines.length) pop.append(el("p", { class: "bq-empty", text: t("Nothing was read in the last 30 seconds. If English is on screen now, the app did not see it as text to translate: check that its area is on, under Advanced › Read areas.") }));
    for (const l of lines.slice(0, 40)) {
      const [head, more] = whyText(l);
      const level = l.state === "shown" ? "ok" : l.state === "dropped" && String(l.why || "").startsWith("failed") ? "bad" : l.state === "dropped" ? "warn" : "off";
      pop.append(el("div", { class: `bq-line bq-${level}` },
        el("div", { class: "bq-en", dir: "ltr", text: l.en }),
        el("b", { text: head }), more ? el("div", { class: "small", dir: "auto", text: more }) : null,
        el("div", { class: "muted small", text: `${t(AREA[l.area] || l.area)} · ${t("{s} s ago", { s: Math.round(l.ago_ms / 1000) })}` })));
    }
  }

  // ---------------------------------------------------------------- putting it in the window
  function popover(id, anchor, draw) {
    const pop = el("div", { id, class: "bq-pop", hidden: true });
    document.body.append(pop);
    let timer = null;
    anchor.addEventListener("click", (e) => {
      e.stopPropagation();
      const open = pop.hidden;
      document.querySelectorAll(".bq-pop").forEach((p) => { p.hidden = true; });
      clearInterval(timer);
      if (!open) return;
      pop.hidden = false;
      const r = anchor.getBoundingClientRect();
      // (under its button, or over it when the button is low in the window)
      const below = innerHeight - r.bottom > 360 || r.top < innerHeight / 2;
      pop.style.top = below ? `${r.bottom + 8}px` : "auto";
      pop.style.bottom = below ? "auto" : `${innerHeight - r.top + 8}px`;
      pop.style.maxHeight = `${Math.max(200, (below ? innerHeight - r.bottom : r.top) - 24)}px`;
      pop.style.left = `${Math.max(8, Math.min(innerWidth - 446, r.left + r.width / 2 - 215))}px`;
      draw();
      timer = setInterval(() => (pop.hidden ? clearInterval(timer) : draw()), 1500);
    });
    pop.addEventListener("click", (e) => e.stopPropagation());
    document.addEventListener("click", () => { pop.hidden = true; });
    document.addEventListener("keydown", (e) => { if (e.key === "Escape") pop.hidden = true; });
    return pop;
  }

  function build() {
    // the Basics page, first in the rail; the rest under "Advanced"
    const rail = document.querySelector("nav.rail");
    const aside = document.querySelector("aside");
    if (rail && aside && !document.getElementById("tab-basic")) {
      const b = el("button", { "data-tab": "basic" });
      b.innerHTML = '<svg viewBox="0 0 24 24"><path d="M12 3l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.4 6.8 19.1l1-5.8L3.5 9.2l5.9-.9z"/></svg>';
      b.append(el("span", { text: t("Basics") }));
      // (drawn anew each time it is opened: the translator, the stream mode and the rest may have been changed
      // on their own pages since)
      b.addEventListener("click", () => { renderBasics(); openTab("basic"); });
      rail.prepend(b, el("div", { class: "bq-rail-label", text: t("Advanced") }));
      aside.prepend(el("div", { class: "tab hidden", id: "tab-basic" }));
      // (the window opens on Basics)
      openTab("basic");
      // (and when what it shows changes under it: Apple's state arriving, the translator or the stream mode
      // changed from elsewhere)
      for (const name of ["renderEngines", "setStreamMode"]) {
        const was = window[name];
        if (typeof was !== "function") continue;
        window[name] = function (...a) {
          const r = was.apply(this, a);
          Promise.resolve(r).finally(() => { try { if (document.body.dataset.tab === "basic") renderBasics(); } catch {} });
          return r;
        };
      }
    }
    renderBasics();

    // one button on the empty stage
    const empty = document.getElementById("empty");
    if (empty && !document.getElementById("bq-start")) {
      const start = el("button", { id: "bq-start", class: "bq-start", type: "button" }, el("span", { text: t("Start playing") }));
      start.addEventListener("click", () => startPlaying(start));
      empty.append(start, el("div", { class: "muted small", dir: "auto", text: t("Wakes the PS5, shows its picture here and translates.") }));
    }

    // the lights and the "why?" button, in the header's middle
    const mid = document.querySelector(".hd-mid");
    if (mid && !document.getElementById("bq-lights")) {
      const bar = el("button", { id: "bq-lights", class: "bq-lights", type: "button", title: t("What's going on") });
      mid.append(bar);
      popover("bq-status-pop", bar, drawStatusPop);
      // ("why?" where the translations are listed: beside their heading, and in the Play view's too)
      const why = el("button", { id: "bq-why", class: "link bq-why", type: "button", text: t("Why wasn't it translated?") });
      const head = document.querySelector(".log-head");
      (head || mid).append(why);
      popover("bq-why-pop", why, () => drawWhy());
      // a newer Barqawi (its own releases, asked once): said at the top, with a button to its page
      call("barqawi_news").then((n) => {
        if (!n || !n.version) return;
        document.getElementById("news-text").textContent = t("Barqawi {version} is out.", { version: n.version });
        document.getElementById("news-open").onclick = () => call("open_barqawi_release", { page: n.page });
        document.getElementById("news-later").onclick = () => document.getElementById("news-bar").classList.add("hidden");
        document.getElementById("news-bar").classList.remove("hidden");
      });
      pollLights();
      setInterval(pollLights, 8000);
    }
  }

  // ---------------------------------------------------------------- the window's shell (2.1)
  const stored = (k, v) => { try { if (v === undefined) return localStorage.getItem(k); localStorage.setItem(k, v); } catch {} return null; };

  function buildShell() {
    // the name, in the window's language
    const name = document.querySelector(".brand .name");
    if (name) name.textContent = t("Barqawi");

    // Play: the picture takes the window; the translations and what is running are a drawer beside it, opened
    // from a button over the picture's corner and remembered
    const vp = document.getElementById("viewport");
    if (vp && !document.getElementById("bq-drawer-btn")) {
      const btn = el("button", { id: "bq-drawer-btn", class: "bq-drawer-btn", type: "button", "aria-pressed": "false" });
      btn.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h10M4 18h13"/></svg>';
      btn.append(el("span", { text: t("Translations and status") }));
      const set = (on) => { document.body.classList.toggle("bq-drawer", on); btn.setAttribute("aria-pressed", String(on)); stored("bq.drawer", on ? "1" : "0"); window.dispatchEvent(new Event("resize")); };
      btn.addEventListener("click", () => set(!document.body.classList.contains("bq-drawer")));
      vp.append(btn);
      set(stored("bq.drawer") === "1");
    }

    // "why?" by pressing the game's text on the picture: the read area under the pointer, its lines of the last
    // half minute and what became of each (not while the areas are being placed: there a press moves a box)
    // the picture's own buttons (bottom right, where the game keeps its button hints: they sat over "EXIT") show
    // while the pointer moves over the picture, a panel of theirs is open or one of them has the keyboard, and go
    // two and a half seconds after: a game played with a controller has nothing of the app's over its corner
    if (vp && !vp.dataset.bqTools) {
      vp.dataset.bqTools = "1";
      let gone = 0;
      const open = () => [...vp.querySelectorAll(".pic-panel, .report-note")].some((p) => !p.hidden) || !!vp.querySelector(".fs-btn:focus-visible, .fs-btn:hover"); // (nor from under a pointer resting on one)
      const show = () => {
        document.body.classList.add("bq-tools-on");
        clearTimeout(gone);
        gone = setTimeout(function hide() { if (open()) gone = setTimeout(hide, 1000); else document.body.classList.remove("bq-tools-on"); }, 2500);
      };
      vp.addEventListener("mousemove", show);
      vp.addEventListener("focusin", show);
    }
    if (vp && !document.getElementById("bq-why-here")) {
      const pop = el("div", { id: "bq-why-here", class: "bq-pop", hidden: true });
      document.body.append(pop);
      pop.addEventListener("click", (e) => e.stopPropagation());
      document.addEventListener("click", () => { pop.hidden = true; });
      document.addEventListener("keydown", (e) => { if (e.key === "Escape") pop.hidden = true; });
      vp.addEventListener("click", (e) => {
        if (typeof editingAreas === "function" && editingAreas()) return;
        if (e.target.closest("button, .pic-panel, .bq-start-note, #empty") || typeof shown === "undefined" || !shown.w) return;
        const fr = document.getElementById("frame-wrap").getBoundingClientRect();
        const [x, y] = [(e.clientX - fr.left) / fr.width, (e.clientY - fr.top) / fr.height];
        const under = (cfg.areas || []).filter((a) => a.enabled && x >= a.x && x <= a.x + a.w && y >= a.y && y <= a.y + a.h).sort((a, b) => a.w * a.h - b.w * b.h)[0];
        if (!under || e.detail > 1) return;
        e.stopPropagation();
        // (a moment's wait: the first press of a double press — the picture's full screen — opens nothing)
        const [cx, cy] = [e.clientX, e.clientY];
        clearTimeout(vp.bqWhy);
        vp.bqWhy = setTimeout(() => openWhy(cx, cy, under.id), 260);
      });
      vp.addEventListener("dblclick", () => clearTimeout(vp.bqWhy));
      const openWhy = (clientX, clientY, areaId) => {
        const e = { clientX, clientY }, under = { id: areaId };
        document.querySelectorAll(".bq-pop").forEach((p) => { p.hidden = true; });
        pop.hidden = false;
        pop.style.left = `${Math.max(8, Math.min(innerWidth - 446, e.clientX - 215))}px`;
        const below = e.clientY < innerHeight / 2;
        pop.style.top = below ? `${e.clientY + 14}px` : "auto";
        pop.style.bottom = below ? "auto" : `${innerHeight - e.clientY + 14}px`;
        pop.style.maxHeight = `${Math.max(200, (below ? innerHeight - e.clientY : e.clientY) - 30)}px`;
        pop.dataset.area = under.id;
        drawWhy(pop, under.id);
      };
    }

    // the header's four switches behind one button: the header keeps the name, Play / Setup, the lights
    const chips = document.querySelector(".hd-end .chips"), end = document.querySelector(".hd-end");
    if (chips && end && !document.getElementById("bq-quick")) {
      const quick = el("button", { id: "bq-quick", class: "bq-quick", type: "button", title: t("Quick switches") });
      quick.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="6" rx="3"/><circle cx="8" cy="8" r="1.6"/><rect x="3" y="13" width="18" height="6" rx="3"/><circle cx="16" cy="16" r="1.6"/></svg>';
      quick.append(el("span", { text: t("Quick switches") }));
      end.insertBefore(quick, chips);
      const pop = popover("bq-quick-pop", quick, () => {});
      pop.classList.add("bq-quick-pop");
      pop.append(el("h4", { text: t("Quick switches") }), chips);
      // (each switch says what it does under its name: its tooltip, in words)
      chips.querySelectorAll("label.switch").forEach((l) => { if (l.title && !l.querySelector(".bq-switch-help")) l.append(el("small", { class: "bq-switch-help muted", text: l.title })); });
    }

    // "Back to the best" beside every setting that has a control of its own in the window and isn't at the value a
    // new install has: the control is set back and told so, and its own code saves as if the player had done it
    call("default_settings").then((def) => {
      if (!def) return;
      const same = (a, b) => (typeof a === "number" || typeof b === "number" ? Math.abs(Number(a) - Number(b)) < 1e-9 : String(a ?? "") === String(b ?? ""));
      // (not what is the player's own and has no "best": the picture's source, the language, their glossary and
      // notes, a shortcut, a device)
      const OWN = ["window_title", "target_lang", "ui_lang", "glossary", "llm_notes", "overlay_window", "card_sound_input", "virtual_camera", "profile", "snap_hotkey", "obs_password", "openai_url", "openai_model", "libre_url", "dialect"];
      const controls = [];
      // (the PS5's own panel: its controls are the stream's, set through the PS5's commands and not the settings
      // file — their best values are the plan's table: sound on at full, the smooth order, no added motion, no
      // whole picture asked at every network slip, the Mac's own decoder, 1080p at 60)
      const PANEL = { "ps5-sound": true, "ps5-volume": 100, "ps5-smooth": true, "ps5-motion": false, "ps5-recovery": false, "ps5-ride-loss": false, "ps5-read-only": false, "ps5-quality": "1080", "ps5-fps": "60", "ps5-decode": "auto" };
      for (const [id, best] of Object.entries(PANEL)) def[`#${id}`] = best;
      const scan = () => { for (let i = controls.length - 1; i >= 0; i--) if (!controls[i][1].isConnected) controls.splice(i, 1);
        for (const key of Object.keys(def)) {
        if ((def[key] !== null && typeof def[key] === "object") || OWN.includes(key) || /_key$/.test(key)) continue;
        const c = key[0] === "#" ? document.getElementById(key.slice(1)) : document.getElementById(key) || document.getElementById(key.replace(/_/g, "-")) || document.querySelector(`aside [data-key="${key}"]`);
        // (a list that has no such choice — the PS5 offers another set of sizes — has no "best" to go back to here)
        if (c && c.tagName === "SELECT" && ![...c.options].some((o) => o.value === String(def[key]))) continue;
        if (!c || c.dataset.bqReset || !/^(INPUT|SELECT|TEXTAREA)$/.test(c.tagName) || c.type === "password" || c.closest("#tab-basic, #tab-debug, .bq-quick-pop, header")) continue;
        c.dataset.bqReset = "1";
        const link = el("button", { class: "link bq-reset bq-reset-any", type: "button", text: t("Back to the best"), hidden: true });
        link.addEventListener("click", (e) => {
          e.preventDefault();
          if (c.type === "checkbox") c.checked = !!def[key]; else c.value = String(def[key] ?? "");
          for (const ev of ["input", "change"]) c.dispatchEvent(new Event(ev, { bubbles: true }));
          sync();
        });
        (c.closest("label") || c).insertAdjacentElement("afterend", link);
        controls.push([key, c, link]);
      } };
      const sync = () => { scan(); for (const [key, c, link] of controls) link.hidden = !c.isConnected || same(c.type === "checkbox" ? c.checked : c.value, c.type === "checkbox" ? !!def[key] : def[key]); };
      sync();
      // (pages drawn when they are opened, or drawn again after a change: their controls are found then)
      document.addEventListener("change", () => setTimeout(sync, 60), true);
      document.addEventListener("click", () => setTimeout(sync, 120), true);
      const ever = new Set();
      window.BARQAWI.resets = () => { controls.forEach(([k]) => ever.add(k)); return [...ever].sort(); };
      setInterval(() => window.BARQAWI.resets(), 500);
    });

    // on a Mac: what only works on Windows is not shown (the virtual camera: its switch did nothing here but say so)
    if (/Mac/.test(navigator.platform)) {
      const lab = document.getElementById("virtual_camera")?.closest("label");
      const hint = lab?.previousElementSibling, head = hint?.previousElementSibling;
      for (const e of [head && head.tagName === "H3" ? head : null, hint, lab, document.getElementById("vcam-status")]) if (e) { e.hidden = true; e.style.display = "none"; e.classList.add("bq-not-on-mac"); }
    }

    // the first start: three steps to the game
    // (not for a player who already has a picture source chosen: they are past it)
    if (stored("bq.wizard") !== "done") { if ((cfg.window_title || "").trim() && !window.BARQAWI_FIRST_START) stored("bq.wizard", "done"); else wizard(); }
  }

  // ---------------------------------------------------------------- the first start
  function wizard() {
    if (document.getElementById("bq-wizard")) return;
    const box = el("div", { class: "bq-wizard-card", role: "dialog", "aria-modal": "true", "aria-labelledby": "bq-wizard-title" });
    const veil = el("div", { id: "bq-wizard", class: "bq-wizard" }, box);
    document.body.append(veil);
    let step = 0;
    const done = (play) => { stored("bq.wizard", "done"); veil.remove(); if (play) { const b = document.getElementById("bq-start"); if (b) startPlaying(b); } };
    const check = (level, text, fix) => el("div", { class: `bq-row bq-${level}` }, el("i"), el("div", {}, el("span", { text }), fix || null));
    const dots = () => el("div", { class: "bq-steps", "aria-hidden": "true" }, ...[0, 1, 2].map((i) => el("i", { class: i === step ? "on" : i < step ? "was" : "" })));
    const nav = (next, nextText, skip) => el("div", { class: "bq-wizard-nav" },
      el("button", { class: "bq-start bq-next", type: "button", text: nextText, onclick: next }),
      step > 0 ? el("button", { class: "link", type: "button", text: t("Back"), onclick: () => { step--; draw(); } }) : null,
      skip ? el("button", { class: "link", type: "button", text: t("Skip the setup"), onclick: () => done(false) }) : null);
    async function draw() {
      box.replaceChildren(dots());
      if (step === 0) {
        box.append(el("h2", { id: "bq-wizard-title", text: t("1. Link your PS5") }), el("p", { class: "muted", text: t("Barqawi shows the PS5's picture in its own window and translates it. The PS5 and this Mac must be on the same network: a cable is best.") }));
        const list = el("div", { class: "bq-checks" }, check("warn", t("Checking…")));
        box.append(list);
        const [ps, board] = await Promise.all([call("ps5_status"), call("status_board")]);
        if (step !== 0) return;
        const linked = ps && ps.console;
        const net = (board || []).find((l) => l.id === "stream");
        list.replaceChildren(
          linked ? check("ok", t("Linked: {name}", { name: ps.console.name || "PS5" }))
            : check("bad", t("No PS5 is linked yet."), el("button", { class: "btn", type: "button", text: t("Link a PS5"), onclick: () => { done(false); setMode("setup"); openTab("source"); } })),
          net && net.why === "network" ? check("warn", t("The Mac's network could be better for the stream."), net.detail ? el("div", { class: "muted small", dir: "auto", text: t(net.detail) }) : null) : check("ok", t("The network looks fine for the stream.")));
        box.append(nav(() => { step = 1; draw(); }, t("Next"), true));
      } else if (step === 1) {
        box.append(el("h2", { id: "bq-wizard-title", text: t("2. Choose the translator") }), el("p", { class: "muted", text: t("You can change it at any time on the Basics page.") }));
        const apple = typeof appleStatus !== "undefined" ? appleStatus : "missing";
        const pick = (auto, engine) => { cfg.engine_auto = auto; cfg.engine = auto ? autoEngine() : engine; save(false); if (typeof renderEngines === "function") renderEngines(); draw(); };
        const option = (on, title, help, onclick) => el("button", { class: `bq-choice${on ? " on" : ""}`, type: "button", "aria-pressed": String(on), onclick }, el("b", { text: title }), el("span", { class: "muted small", text: help }));
        box.append(el("div", { class: "bq-choices" },
          option(!!cfg.engine_auto, t("Let the app choose"), t("Recommended. Apple's free translator on this Mac; the smart translator as soon as you enter its key."), () => pick(true)),
          option(!cfg.engine_auto && LLM.includes(cfg.engine), t("A smart translator (Claude or ChatGPT)"), t("Understands who is speaking and writes your dialect. Needs a key: about a dollar a game."), () => { pick(false, "claude"); }),
          option(!cfg.engine_auto && cfg.engine === "local", t("The small offline translator"), t("Always works, without the internet. The weakest of the three."), () => pick(false, "local"))));
        const checks = el("div", { class: "bq-checks" });
        if (cfg.engine === "apple" && apple === "supported") checks.append(check("bad", t("Apple's Arabic isn't downloaded: the weak offline translator is translating."), el("button", { class: "btn", type: "button", text: t("Download Arabic for Apple translation"), onclick: () => call("open_translation_settings") })));
        else if (cfg.engine === "apple") checks.append(check("ok", t("Apple's Arabic is on this Mac.")));
        if (LLM.includes(cfg.engine) && !(cfg[`${cfg.engine}_key`] || "").trim() && !(cfg.engine === "openai" && (cfg.openai_url || "").trim())) checks.append(check("warn", t("This translator needs its key before it can translate."), el("button", { class: "btn", type: "button", text: t("Enter the key"), onclick: () => { done(false); setMode("setup"); openTab("translator"); } })));
        box.append(checks, nav(() => { step = 2; draw(); }, t("Next"), true));
      } else {
        box.append(el("h2", { id: "bq-wizard-title", text: t("3. Play") }), el("p", { class: "muted", text: t("That's all. From now on the window opens ready: one button starts the PS5 and the translation. Everything else is already set to what works best on a Mac with a PS5.") }));
        box.append(nav(() => done(true), t("Start playing"), false));
      }
      const first = box.querySelector(".bq-next");
      if (first) first.focus();
    }
    veil.addEventListener("keydown", (e) => { if (e.key === "Escape") done(false); });
    draw();
  }

  // Built once app.js has finished starting: its settings loaded, its translators listed (they come with the
  // settings' schema, after `cfg`) and the window's language set (after that again) — built a moment sooner, this
  // whole layer came out in English with no translator to choose, for good.
  const wait = setInterval(() => {
    if (typeof cfg === "undefined" || !cfg || typeof ENGINES === "undefined" || !ENGINES.length) return;
    if ((document.documentElement.lang || "en") !== (cfg.ui_lang || "en")) return;
    clearInterval(wait);
    try { build(); } catch (e) { console.error("barqawi.js", e); }
    try { buildShell(); } catch (e) { console.error("barqawi.js shell", e); }
  }, 100);
  window.BARQAWI = { renderBasics, whyText, BEST, wizard };
})();
