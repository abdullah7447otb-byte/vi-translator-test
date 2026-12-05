// Made by tools/legacy-tv-page/build.mjs from web/tv.html and web/common.js (sha256 cfc783cd83f9611a23f6727c14d9ae45a2b957681deb773f8ef7e07c9d8727bf): don't edit by hand
function _typeof(o) { "@babel/helpers - typeof"; return _typeof = "function" == typeof Symbol && "symbol" == typeof Symbol.iterator ? function (o) { return typeof o; } : function (o) { return o && "function" == typeof Symbol && o.constructor === Symbol && o !== Symbol.prototype ? "symbol" : typeof o; }, _typeof(o); }
var _excluded = ["tail"];
function _callSpread(a, e, l) { return a.apply(e, l); }
function _toConsumableArray(r) { var a = _iterableToArray(r); return a === r ? _arrayLikeToArray(r) : a || _unsupportedIterableToArray(r) || _nonIterableSpread(); }
function _nonIterableSpread() { throw new TypeError("Invalid attempt to spread non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method."); }
function _iterableToArray(r) { var e = "undefined" != typeof Symbol && r[Symbol.iterator] || r["@@iterator"]; if (Array.isArray(r) && (null == e || e === ("undefined" != typeof Symbol && [][Symbol.iterator]) || e === []["@@iterator"])) return r; if (null != e) { for (var t, o = [], a = e.call(r); !(t = a.next()).done;) o.push(t.value); return o; } }
function _objectWithoutProperties(e, t) { if (null == e) return {}; var o, r, i = _objectWithoutPropertiesLoose(e, t); if (Object.getOwnPropertySymbols) { var n = Object.getOwnPropertySymbols(e); for (r = 0; r < n.length; r++) o = n[r], -1 === t.indexOf(o) && {}.propertyIsEnumerable.call(e, o) && (i[o] = e[o]); } return i; }
function _objectWithoutPropertiesLoose(r, e) { if (null == r) return {}; var t = {}; for (var n in r) if ({}.hasOwnProperty.call(r, n)) { if (-1 !== e.indexOf(n)) continue; t[n] = r[n]; } return t; }
function ownKeys(e, r) { var t = Object.keys(e); if (Object.getOwnPropertySymbols) { var o = Object.getOwnPropertySymbols(e); r && (o = o.filter(function (r) { return Object.getOwnPropertyDescriptor(e, r).enumerable; })), t.push.apply(t, o); } return t; }
function _objectSpread(e) { for (var r = 1; r < arguments.length; r++) { var t = null != arguments[r] ? arguments[r] : {}; r % 2 ? ownKeys(Object(t), !0).forEach(function (r) { _defineProperty(e, r, t[r]); }) : Object.getOwnPropertyDescriptors ? Object.defineProperties(e, Object.getOwnPropertyDescriptors(t)) : ownKeys(Object(t)).forEach(function (r) { Object.defineProperty(e, r, Object.getOwnPropertyDescriptor(t, r)); }); } return e; }
function _createForOfIteratorHelper(r, e) { var t = "undefined" != typeof Symbol && r[Symbol.iterator] || r["@@iterator"]; if (!t) { if (Array.isArray(r) || (t = _unsupportedIterableToArray(r)) || e && r && "number" == typeof r.length) { t && (r = t); var _n = 0, F = function F() {}; return { s: F, n: function n() { return _n >= r.length ? { done: !0 } : { done: !1, value: r[_n++] }; }, e: function e(r) { throw r; }, f: F }; } throw new TypeError("Invalid attempt to iterate non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method."); } var o, a = !0, u = !1; return { s: function s() { t = t.call(r); }, n: function n() { var r = t.next(); return a = r.done, r; }, e: function e(r) { u = !0, o = r; }, f: function f() { try { a || null == t.return || t.return(); } finally { if (u) throw o; } } }; }
function _defineProperty(e, r, t) { return (r = _toPropertyKey(r)) in e ? Object.defineProperty(e, r, { value: t, enumerable: !0, configurable: !0, writable: !0 }) : e[r] = t, e; }
function _toPropertyKey(t) { var i = _toPrimitive(t, "string"); return "symbol" == _typeof(i) ? i : i + ""; }
function _toPrimitive(t, e) { if ("object" != _typeof(t) || !t) return t; var r; if ("undefined" != typeof Symbol && void 0 !== (r = t[Symbol.toPrimitive])) { var i = r.call(t, e || "default"); if ("object" != _typeof(i)) return i; throw new TypeError("@@toPrimitive must return a primitive value."); } return ("string" === e ? String : Number)(t); }
function _slicedToArray(r, e) { return _iterableToArrayLimit(r, e) || _unsupportedIterableToArray(r, e) || _nonIterableRest(); }
function _nonIterableRest() { throw new TypeError("Invalid attempt to destructure non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method."); }
function _unsupportedIterableToArray(r, a) { if (r) { if ("string" == typeof r) return _arrayLikeToArray(r, a); var t = {}.toString.call(r).slice(8, -1); return "Object" === t && r.constructor && (t = r.constructor.name), "Map" === t || "Set" === t ? Array.from(r) : "Arguments" === t || /^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$/.test(t) ? _arrayLikeToArray(r, a) : void 0; } }
function _arrayLikeToArray(r, a) { (null == a || a > r.length) && (a = r.length); for (var e = 0, n = Array(a); e < a; e++) n[e] = r[e]; return n; }
function _iterableToArrayLimit(r, t) { var e = null == r ? null : "undefined" != typeof Symbol && r[Symbol.iterator] || r["@@iterator"]; if (Array.isArray(r) && (null == e || e === ("undefined" != typeof Symbol && [][Symbol.iterator]) || e === []["@@iterator"])) return r; if (null != e) { var l, n, i, a, u = [], o = !0, f = !1; try { if (i = (e = e.call(r)).next, 0 === t) { if (Object(e) !== e) return; o = !1; } else for (; !(o = (l = i.call(e)).done) && (u.push(l.value), u.length !== t); o = !0); } catch (r) { f = !0, n = r; } finally { try { if (!o && null != e.return && (a = e.return(), Object(a) !== a)) return; } finally { if (f) throw n; } } return u; } }
window.AS = function () {
  var RTL = new Set(["ar", "ur", "fa"]);
  var SCRIPT_FONTS = {
    hi: '"Nirmala UI"',
    bn: '"Nirmala UI"',
    ta: '"Nirmala UI"',
    te: '"Nirmala UI"',
    mr: '"Nirmala UI"',
    th: '"Leelawadee UI"'
  };
  var lang = "ar";
  var setLang = function setLang(code) {
    lang = code || "ar";
  };
  var rtl = function rtl() {
    return RTL.has(lang);
  };
  var dir = function dir() {
    return rtl() ? "rtl" : "ltr";
  };
  var hasRtl = function hasRtl(t) {
    return /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFC]/.test(String(t == null ? "" : t));
  };
  var rtlLine = function rtlLine(t) {
    return rtl() && hasRtl(t);
  };
  var bidi = function bidi(t) {
    return rtlLine(t) ? "isolate" : "plaintext";
  };
  var lineDir = function lineDir(t) {
    return rtlLine(t) ? "rtl" : "";
  };
  var bidiCss = function bidiCss(t) {
    return rtlLine(t) ? "direction:rtl;unicode-bidi:isolate" : "unicode-bidi:plaintext";
  };
  var fonts = function fonts() {
    return "".concat(SCRIPT_FONTS[lang] ? SCRIPT_FONTS[lang] + ", " : "", "\"Segoe UI\", Tahoma, sans-serif");
  };
  try {
    if (typeof document !== "undefined" && document.fonts && document.fonts.load) {
      for (var _i = 0, _arr = ["Noto Sans Arabic", "Noto Sans Arabic Condensed", "Noto Sans Arabic Medium", "Tajawal", "Lalezar"]; _i < _arr.length; _i++) {
        var f = _arr[_i];
        for (var _i2 = 0, _arr2 = ["", "bold ", "800 "]; _i2 < _arr2.length; _i2++) {
          var w = _arr2[_i2];
          document.fonts.load("".concat(w, "16px \"").concat(f, "\""), "ابجد هوز").catch(function () {});
        }
      }
    }
  } catch (e) {}
  var famOf = function famOf(name) {
    var n = String(name || "");
    var narrow = /\sCondensed$/.test(n);
    return {
      fontFamily: "\"".concat(narrow ? n.replace(/\sCondensed$/, "") : n, "\", ").concat(fonts()),
      fontStretch: narrow ? "75%" : ""
    };
  };
  var esc = function esc(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return {
        "&": "&amp;",
        "<": "&lt;",
        ">": "&gt;",
        '"': "&quot;",
        "'": "&#39;"
      }[c];
    });
  };
  var ltrRuns = function ltrRuns(s) {
    var text = String(s).replace(/[⁦⁩]/g, "");
    var re = /[A-Za-z0-9](?:[A-Za-z0-9$+\/™%&_-]|[.,](?=[A-Za-z0-9])|['’](?=\s*[A-Za-z0-9])|\s+(?=['’]?[A-Za-z0-9]))*[$+%™]?/g;
    var out = "",
      last = 0,
      m;
    while (m = re.exec(text)) {
      out += esc(text.slice(last, m.index)) + "<bdi dir=\"ltr\">".concat(esc(m[0]), "</bdi>");
      last = m.index + m[0].length;
    }
    return out + esc(text.slice(last));
  };
  var withIcons = function withIcons(s, icons) {
    return String(s).split(/(⟦\d+⟧)/).map(function (part) {
      var m = /^⟦(\d+)⟧$/.exec(part);
      var src = m && icons && icons[Number(m[1]) - 1];
      if (m) return src && /^data:image\/png;base64,/.test(src) ? "<img src=\"".concat(esc(src), "\" alt=\"\" style=\"height:1.15em;width:auto;vertical-align:-0.25em;margin:0 0.12em\">") : "";
      return ltrRuns(part);
    }).join("");
  };
  var hexToRgb = function hexToRgb(hex) {
    var m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex || "");
    return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [0, 0, 0];
  };
  var DIM = "#9a9a9a";
  var STEADY = {
    on: true,
    dx: 0.005,
    dy: 0.007,
    holdMs: 300
  };
  var steadyAt = {},
    steadyCount = 0;
  function steady(key, r) {
    if (!STEADY.on || !r) return r;
    var arr = Array.isArray(r);
    var _ref = arr ? r : [r.x, r.y, r.w, r.h],
      _ref2 = _slicedToArray(_ref, 4),
      x = _ref2[0],
      y = _ref2[1],
      w = _ref2[2],
      h = _ref2[3];
    var was = steadyAt[key];
    if (was && Math.abs(was.v[0] - x) < STEADY.dx && Math.abs(was.v[1] - y) < STEADY.dy && Math.abs(was.v[0] + was.v[2] - (x + w)) < STEADY.dx && Math.abs(was.v[1] + was.v[3] - (y + h)) < STEADY.dy) {
      return arr ? was.v.slice() : {
        x: was.v[0],
        y: was.v[1],
        w: was.v[2],
        h: was.v[3]
      };
    }
    if (!was && ++steadyCount > 4000) {
      steadyAt = {};
      steadyCount = 0;
    }
    steadyAt[key] = {
      v: [x, y, w, h]
    };
    return r;
  }
  function segHtml(segments) {
    var keepColors = arguments.length > 1 && arguments[1] !== undefined ? arguments[1] : true;
    return segments.map(function (_ref3) {
      var _ref4 = _slicedToArray(_ref3, 2),
        t = _ref4[0],
        c = _ref4[1];
      if (t === "\n" && !c) return "<br>";
      if (c === "dim") return "<span style=\"color:".concat(DIM, "\">").concat(esc(t), "</span>");
      if (c && c.startsWith("name:")) return "<span style=\"color:".concat(esc(c.slice(5)), "\">").concat(esc(t), "</span>");
      if (c && c.startsWith("icon:")) {
        var src = c.slice(5);
        var h = 1.2;
        var bar = src.indexOf("|");
        if (bar > 0 && !src.startsWith("data:")) {
          var rel = parseFloat(src.slice(0, bar));
          if (rel > 0) h = Math.min(Math.max(rel / MATCH_FACTOR, 0.4), 1.6);
          src = src.slice(bar + 1);
        }
        var drop = (0.35 - h / 2).toFixed(3);
        return "<img src=\"".concat(esc(src), "\" alt=\"\" style=\"height:").concat(h.toFixed(3), "em;width:auto;vertical-align:").concat(drop, "em;margin:0 0.15em\">");
      }
      return c && keepColors ? "<span style=\"color:".concat(esc(c), "\">").concat(esc(t), "</span>") : esc(t);
    }).join("");
  }
  function rectFor(placement, a, cw, ch, area) {
    if (placement === "custom" && area) {
      var _w = Math.min(Math.max(area.out_w * cw, 20), cw);
      var _h = Math.min(Math.max(area.out_h * ch, 20), ch);
      return {
        x: Math.min(Math.max(area.out_x * cw, 0), cw - _w),
        y: Math.min(Math.max(area.out_y * ch, 0), ch - _h),
        w: _w,
        h: _h
      };
    }
    if (placement === "under_text") {
      var _h2 = Math.min(a.h + Math.floor(ch * 0.4), ch);
      var _w2 = Math.min(Math.max(a.w, 50), cw);
      return {
        x: Math.min(Math.max(a.x, 0), cw - _w2),
        y: Math.min(Math.max(a.y, 0), ch - _h2),
        w: _w2,
        h: _h2
      };
    }
    if (placement === "above_text") {
      var _h3 = Math.min(a.h + Math.floor(ch * 0.4), ch);
      var _w3 = Math.min(Math.max(a.w, 50), cw);
      return {
        x: Math.min(Math.max(a.x, 0), cw - _w3),
        y: Math.min(Math.max(a.y + a.h - _h3, 0), ch - _h3),
        w: _w3,
        h: _h3
      };
    }
    var band = Math.floor(ch * 0.4);
    var side = Math.floor(cw * 0.35);
    var r;
    switch (placement) {
      case "below":
        r = [a.x, a.y + a.h, a.w, band];
        break;
      case "right":
        r = [a.x + a.w, a.y, side, band];
        break;
      case "left":
        r = [a.x - side, a.y, side, band];
        break;
      case "over":
        r = [a.x, a.y + a.h - band, a.w, band];
        break;
      default:
        r = [a.x, a.y - band, a.w, band];
    }
    var _r = r,
      _r2 = _slicedToArray(_r, 4),
      x = _r2[0],
      y = _r2[1],
      w = _r2[2],
      h = _r2[3];
    w = Math.min(Math.max(w, 50), cw);
    h = Math.min(Math.max(h, 50), ch);
    x = Math.min(Math.max(x, 0), cw - w);
    y = Math.min(Math.max(y, 0), ch - h);
    return {
      x: x,
      y: y,
      w: w,
      h: h
    };
  }
  function alignOf(placement, area) {
    if (placement === "under_text") return {
      v: "top",
      h: "left"
    };
    if (placement === "on_text") return {
      v: "top",
      h: "center"
    };
    if (placement === "above_text") return {
      v: "bottom",
      h: "center"
    };
    if (placement === "custom" && area) return {
      v: area.out_valign || "bottom",
      h: area.out_halign || "center"
    };
    if (area && area.text_pos) {
      var _area$text_pos$split = area.text_pos.split("-"),
        _area$text_pos$split2 = _slicedToArray(_area$text_pos$split, 2),
        v = _area$text_pos$split2[0],
        h = _area$text_pos$split2[1];
      if (v && h) return {
        v: v,
        h: h
      };
    }
    return {
      v: placement === "above" || placement === "over" ? "bottom" : "top",
      h: placement === "right" ? "left" : placement === "left" ? "right" : "center"
    };
  }
  function anchor(container, placement, area) {
    var al = alignOf(placement, area);
    var s = container.style;
    if (atText(placement)) {
      s.display = "block";
      return;
    }
    s.display = "flex";
    s.flexDirection = "column";
    s.alignItems = {
      left: "flex-start",
      center: "center",
      right: "flex-end"
    }[al.h];
    s.justifyContent = {
      top: "flex-start",
      middle: "center",
      bottom: "flex-end"
    }[al.v];
  }
  var MATCH_FACTOR = 1.2;
  var lastText = {};
  function renderBox(box, segments, style, k, fontScale, placement, area, fontPx, o) {
    o = o || {};
    var key = area && area.id || "";
    var plain = segments.map(function (s) {
      return s[1] && s[1].startsWith("icon:") ? "🎮" : s[0];
    }).join("").trim();
    if (!plain && !(o.empty && placement === "on_text")) {
      box.style.display = "none";
      box.innerHTML = "";
      if (!o.probe) lastText[key] = "";
      return;
    }
    var onText = placement === "on_text";
    box.innerHTML = onText ? "<span class=\"vt-t\" style=\"display:block\">".concat(segHtml(segments, style.keep_colors), "</span>") : segHtml(segments, style.keep_colors);
    var _hexToRgb = hexToRgb(style.bg_color),
      _hexToRgb2 = _slicedToArray(_hexToRgb, 3),
      r = _hexToRgb2[0],
      g = _hexToRgb2[1],
      b = _hexToRgb2[2];
    var ow = style.outline_width * k;
    var shadows = [];
    if (ow > 0) {
      for (var i = 0; i < 16; i++) {
        var a = i / 16 * Math.PI * 2;
        shadows.push("".concat((Math.cos(a) * ow).toFixed(2), "px ").concat((Math.sin(a) * ow).toFixed(2), "px 0 ").concat(style.outline_color));
      }
    }
    if (style.shadow) shadows.push("0 ".concat(2 * k, "px ").concat(6 * k, "px rgba(0,0,0,0.85)"));
    var fs = Math.max(8, fontPx || style.font_size * fontScale * k);
    var bgMode = area && area.background || "";
    Object.assign(box.style, _defineProperty({
      position: "",
      left: "",
      top: "",
      transform: "",
      width: "",
      minWidth: "",
      minHeight: "",
      maxHeight: "",
      overflow: "",
      overflowWrap: "",
      wordBreak: "",
      display: "block",
      direction: dir(),
      unicodeBidi: bidi((segments || []).map(function (g) {
        return g[0];
      }).join(" ")),
      textAlign: alignOf(placement, area).h === "center" ? "center" : rtl() ? "right" : "left",
      fontFamily: "\"".concat(area && area.font_family || style.font_family, "\", ").concat(fonts()),
      fontSize: "".concat(fs, "px"),
      fontWeight: style.bold ? "700" : "400",
      lineHeight: String(style.line_height),
      color: style.text_color,
      background: "rgba(".concat(r, ",").concat(g, ",").concat(b, ",").concat(style.bg_opacity, ")"),
      padding: "".concat(style.padding * k, "px ").concat(style.padding * 1.8 * k, "px"),
      borderRadius: "".concat(style.radius * k, "px"),
      border: "none",
      borderImage: "none",
      boxShadow: "none",
      textShadow: shadows.join(", ") || "none",
      maxWidth: "calc(100% - 8px)",
      margin: "4px",
      boxSizing: "border-box",
      whiteSpace: "pre-wrap"
    }, "overflowWrap", "anywhere"));
    if (onText) Object.assign(box.style, {
      display: "flex",
      flexDirection: "column",
      justifyContent: "center",
      alignItems: "center"
    });
    var target = onText ? box.firstElementChild : box;
    if (o.probe) {} else if (plain && o.fadeMs > 0 && lastText[key] !== plain) {
      target.style.transition = "none";
      target.style.opacity = "0";
      void target.offsetWidth;
      target.style.transition = "opacity ".concat(o.fadeMs, "ms ease-out");
      target.style.opacity = "1";
    } else if (!(o.fadeMs > 0)) {
      Object.assign(target.style, {
        transition: "",
        opacity: ""
      });
    }
    if (!o.probe) lastText[key] = plain;
    if (bgMode === "none") {
      var _o = style.outline_width * k;
      var ring = [];
      for (var _i3 = 0; _o > 0 && _i3 < 16; _i3++) {
        var _a = _i3 / 16 * Math.PI * 2;
        ring.push("".concat((Math.cos(_a) * _o).toFixed(2), "px ").concat((Math.sin(_a) * _o).toFixed(2), "px 0 ").concat(style.outline_color || "#000"));
      }
      if (style.shadow) ring.push("0 ".concat(2 * k, "px ").concat(5 * k, "px rgba(0,0,0,0.9)"));
      if (_o <= 0) ring.push("0 0 ".concat(2 * k, "px rgba(0,0,0,0.6)"));
      Object.assign(box.style, {
        background: "transparent",
        padding: "".concat(2 * k, "px ").concat(4 * k, "px"),
        borderRadius: "0",
        textShadow: ring.join(", ")
      });
    } else if (bgMode === "game") {
      Object.assign(box.style, {
        background: "linear-gradient(90deg, rgba(3,3,6,0.98) 0%, rgba(7,7,10,0.97) 20%, rgba(10,10,14,0.91) 35%, rgba(14,14,18,0.885) 50%, rgba(19,19,23,0.85) 65%, rgba(21,21,26,0.83) 80%, rgba(26,26,32,0.81) 100%)",
        border: "".concat(Math.max(1, 1.5 * k), "px solid rgba(255,255,255,0.035)"),
        borderRadius: "0",
        padding: "".concat(12 * k, "px ").concat(14 * k, "px"),
        textShadow: "none"
      });
    }
    if (o.accent) {
      var bw = Math.max(1.5, 2 * k);
      Object.assign(box.style, {
        border: "".concat(bw, "px solid transparent"),
        borderImage: "linear-gradient(90deg, #ff2d95 0%, #ff7a45 30%, #ffc94a 50%, #b45cff 72%, #2fd6ff 100%) 1",
        borderRadius: "0",
        boxShadow: "0 0 ".concat(8 * k, "px rgba(255, 45, 149, 0.35), 0 0 ").concat(14 * k, "px rgba(47, 214, 255, 0.18)")
      });
      if (bgMode === "none") Object.assign(box.style, {
        background: "rgba(10, 6, 20, 0.5)",
        padding: "".concat(5 * k, "px ").concat(12 * k, "px")
      });
    }
  }
  function withEmoji(text, pics) {
    return esc(text).replace(/(?:\{\d+\}\s*)+/g, function (run) {
      var imgs = run.match(/\d+/g).map(function (n) {
        var src = (pics || [])[Number(n) - 1];
        return src ? "<img src=\"".concat(src, "\" style=\"height:1.2em;vertical-align:-0.25em;margin:0 0.08em\">") : "";
      });
      return "<span style=\"white-space:nowrap\">".concat(imgs.join(""), "</span>").concat(/\s$/.test(run) ? " " : "");
    });
  }
  function renderHelp(root, Hb) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!Hb || !Hb.ar || !W || !H) return;
    var k = H / 1080;
    var gx = Hb.rect[0] * W,
      gy = Hb.rect[1] * H,
      gw = Hb.rect[2] * W,
      gh = Hb.rect[3] * H;
    var pitch = (Hb.pitch || 33 / 1080) * H;
    var d = document.createElement("div");
    Object.assign(d.style, {
      position: "absolute",
      left: "".concat(gx, "px"),
      top: "".concat(gy + gh + 6 * k, "px"),
      width: "".concat(gw, "px"),
      boxSizing: "border-box",
      background: "linear-gradient(90deg, rgba(3,3,6,0.98) 0%, rgba(7,7,10,0.97) 20%, rgba(10,10,14,0.91) 35%, rgba(14,14,18,0.885) 50%, rgba(19,19,23,0.85) 65%, rgba(21,21,26,0.83) 80%, rgba(26,26,32,0.81) 100%)",
      border: "".concat(Math.max(1, 1.5 * k), "px solid rgba(255,255,255,0.035)"),
      padding: "".concat(9 * k, "px ").concat(14 * k, "px ").concat(10 * k, "px"),
      direction: dir(),
      textAlign: rtl() ? "right" : "left",
      unicodeBidi: "plaintext",
      fontFamily: "\"Tajawal\", ".concat(fonts()),
      fontSize: "".concat((0.7 * pitch).toFixed(1), "px"),
      lineHeight: "".concat(pitch.toFixed(1), "px"),
      color: Hb.fg || "#ececec",
      whiteSpace: "pre-wrap",
      pointerEvents: "none"
    });
    d.innerHTML = withEmoji(Hb.ar, Hb.icons);
    root.appendChild(d);
  }
  function renderChat(root, C) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!C || !C.ar || !W || !H) return;
    var gx = C.rect[0] * W,
      gy = C.rect[1] * H,
      gw = C.rect[2] * W;
    var fs = Math.max(11, 0.0185 * H);
    var pad = 0.6 * fs;
    var d = document.createElement("div");
    Object.assign(d.style, {
      position: "absolute",
      right: "".concat(W - (gx + gw), "px"),
      bottom: "".concat(H - gy + 0.45 * fs, "px"),
      width: "".concat(gw, "px"),
      boxSizing: "border-box",
      padding: "".concat(0.55 * pad, "px ").concat(pad, "px ").concat(0.75 * pad, "px"),
      background: C.bg || "#c8c9cc",
      opacity: "0.97",
      borderRadius: "".concat(0.45 * fs, "px"),
      borderBottomLeftRadius: "0",
      direction: dir(),
      fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
      fontSize: "".concat(fs, "px"),
      lineHeight: "1.5",
      color: C.fg || "#1e1f24"
    });
    var av = 1.75 * fs;
    var pic = C.avatar ? "<img src=\"".concat(C.avatar, "\" style=\"width:").concat(av, "px;height:").concat(av, "px;border-radius:50%;object-fit:cover;flex:none\">") : "";
    var mark = C.badge ? "<img src=\"".concat(C.badge, "\" style=\"height:").concat((1.3 * fs).toFixed(1), "px;flex:none;margin-inline-start:auto\">") : "";
    d.innerHTML = (C.name || mark ? "<div style=\"display:flex;align-items:center;gap:".concat((0.45 * fs).toFixed(1), "px;margin-bottom:").concat((0.2 * fs).toFixed(1), "px\">").concat(pic).concat(C.name ? "<span style=\"font-weight:700;color:".concat(C.name_fg || "#15161a", ";unicode-bidi:plaintext\">").concat(esc(C.name), "</span>") : "").concat(mark, "</div>") : "") + "<div style=\"".concat(bidiCss(C.ar), ";text-align:").concat(rtl() ? "right" : "left", ";white-space:pre-wrap\">").concat(withEmoji(C.ar, C.emoji), "</div>");
    var tail = document.createElement("div");
    Object.assign(tail.style, {
      position: "absolute",
      left: "".concat(-0.5 * fs, "px"),
      bottom: "0",
      width: "0",
      height: "0",
      borderTop: "".concat(0.7 * fs, "px solid transparent"),
      borderRight: "".concat(0.52 * fs, "px solid ").concat(C.bg || "#c8c9cc")
    });
    d.appendChild(tail);
    root.appendChild(d);
  }
  var PHONE_BUTTON_AT = {};
  var PHONE_TILT = {
    turn: 0,
    slant: 0,
    at: 0,
    side: null
  };
  var PHONE_QUAD = {
    q: null
  };
  var PHONE_FIT = {};
  var PHONE_WIDE = {};
  var PHONE_END = {};
  var PHONE_BOX = {};
  var PHONE_LAST = {
    P: null,
    at: 0
  };
  var PHONE_TITLE = {
    p: null,
    at: 0
  };
  var PHONE_PIECE = {};
  var PHONE_CARDS = {};
  var PHONE_SCROLL = {
    y: {},
    at: 0
  };
  var PHONE_CARD_ICON = {};
  var PHONE_STK = {};
  var PHONE_SIZE = {};
  function nearKey(base, b, colW) {
    var best = null,
      bestD = colW * 0.08;
    for (var _i4 = 0, _Object$keys = Object.keys(PHONE_BOX); _i4 < _Object$keys.length; _i4++) {
      var k = _Object$keys[_i4];
      if (!k.startsWith(base + "#")) continue;
      var c = PHONE_BOX[k].b;
      var d = Math.max(Math.abs(c[0] - b[0]), Math.abs(c[1] - b[1]));
      if (d <= bestD) {
        best = k;
        bestD = d;
      }
    }
    return best || base + "#" + Object.keys(PHONE_BOX).length + "-" + Math.round(b[1]);
  }
  function holdBox(key, b, colW) {
    var near = function near(a, c) {
      return a.every(function (v, i) {
        return Math.abs(v - c[i]) <= colW * 0.04;
      });
    };
    var H0 = PHONE_BOX[key];
    if (!H0) {
      PHONE_BOX[key] = {
        b: b.slice(),
        cand: null,
        n: 0
      };
      return b;
    }
    if (near(b, H0.b)) {
      H0.cand = null;
      H0.n = 0;
      return H0.b;
    }
    if (H0.cand && near(b, H0.cand)) H0.n++;else {
      var _ref5 = [b.slice(), 1];
      H0.cand = _ref5[0];
      H0.n = _ref5[1];
    }
    if (H0.n >= 5) {
      var _ref6 = [H0.cand, null, 0];
      H0.b = _ref6[0];
      H0.cand = _ref6[1];
      H0.n = _ref6[2];
    }
    return H0.b;
  }
  var PHONE_PHOTOS = {};
  function matrix3d(src, dst) {
    var A = [],
      bv = [];
    for (var i = 0; i < 4; i++) {
      var _src$i = _slicedToArray(src[i], 2),
        x = _src$i[0],
        y = _src$i[1],
        _dst$i = _slicedToArray(dst[i], 2),
        u = _dst$i[0],
        v = _dst$i[1];
      A.push([x, y, 1, 0, 0, 0, -u * x, -u * y]);
      bv.push(u);
      A.push([0, 0, 0, x, y, 1, -v * x, -v * y]);
      bv.push(v);
    }
    for (var c = 0; c < 8; c++) {
      var _m = c;
      for (var r = c + 1; r < 8; r++) if (Math.abs(A[r][c]) > Math.abs(A[_m][c])) _m = r;
      var _ref7 = [A[_m], A[c]];
      A[c] = _ref7[0];
      A[_m] = _ref7[1];
      var _ref8 = [bv[_m], bv[c]];
      bv[c] = _ref8[0];
      bv[_m] = _ref8[1];
      if (Math.abs(A[c][c]) < 1e-12) return "none";
      for (var _r3 = 0; _r3 < 8; _r3++) {
        if (_r3 === c) continue;
        var _f = A[_r3][c] / A[c][c];
        for (var k = c; k < 8; k++) A[_r3][k] -= _f * A[c][k];
        bv[_r3] -= _f * bv[c];
      }
    }
    var h = bv.map(function (b, i) {
      return b / A[i][i];
    });
    var m = [h[0], h[3], 0, h[6], h[1], h[4], 0, h[7], 0, 0, 1, 0, h[2], h[5], 0, 1];
    return "matrix3d(".concat(m.map(function (n) {
      return +n.toFixed(8);
    }).join(","), ")");
  }
  var PHONE_ROWS = {};
  function phoneButtons(root, P, W, H) {
    var _iterator = _createForOfIteratorHelper(P.buttons || []),
      _step;
    try {
      for (_iterator.s(); !(_step = _iterator.n()).done;) {
        var b = _step.value;
        var key = b.en || b.ar;
        var was = PHONE_BUTTON_AT[key];
        var near = was && Math.abs(was[0] - b.rect[0]) < 0.006 && Math.abs(was[1] - b.rect[1]) < 0.01 && Math.abs(was[3] - b.rect[3]) < 0.006;
        var r = near ? was : PHONE_BUTTON_AT[key] = b.rect;
        var capH = r[3] * H;
        var d = document.createElement("div");
        Object.assign(d.style, {
          position: "absolute",
          right: "".concat(W - r[0] * W + capH * 1.2, "px"),
          top: "".concat((r[1] + r[3] / 2) * H, "px"),
          transform: "translateY(-50%)",
          display: "flex",
          alignItems: "center",
          gap: "".concat(capH * 0.45, "px"),
          whiteSpace: "nowrap",
          direction: dir(),
          fontFamily: "\"Noto Sans Arabic\", ".concat(fonts()),
          fontWeight: "700",
          fontSize: "".concat(capH * 1.3, "px"),
          lineHeight: "1",
          color: "#ffffff",
          textShadow: "0 1px 3px rgba(0,0,0,0.85)"
        });
        if (b.icon) {
          var img = document.createElement("img");
          img.src = b.icon;
          var ih = b.icon_rect ? b.icon_rect[3] * H : capH * 1.3;
          Object.assign(img.style, {
            height: "".concat(ih, "px"),
            width: "".concat(ih, "px"),
            objectFit: "contain",
            flex: "none",
            display: "block"
          });
          d.appendChild(img);
        }
        var label = document.createElement("span");
        label.textContent = b.ar;
        d.appendChild(label);
        root.appendChild(d);
      }
    } catch (err) {
      _iterator.e(err);
    } finally {
      _iterator.f();
    }
  }
  var COLOUR_FONT;
  function colourEmojiFont() {
    if (COLOUR_FONT === undefined) {
      try {
        COLOUR_FONT = !!(window.CSS && CSS.supports && CSS.supports("font-tech(color-COLRv1)"));
      } catch (e) {
        COLOUR_FONT = false;
      }
      if (COLOUR_FONT && !document.getElementById("vt-emoji-font")) {
        var st = document.createElement("style");
        st.id = "vt-emoji-font";
        st.textContent = '@font-face { font-family: "VT Emoji"; src: url("fonts/NotoColorEmoji-COLRv1.ttf") format("truetype"); font-display: block; }';
        document.head.appendChild(st);
      }
    }
    return COLOUR_FONT;
  }
  var EMOJI_RUN = /((?:\uD83C[\uDF00-\uDFFF]|\uD83D[\uDC00-\uDEFF]|\uD83E[\uDD00-\uDEFF]|[\u2600-\u27BF])\uFE0F?)/;
  function emojiText(parent, text) {
    var parts = String(text || "").split(EMOJI_RUN);
    for (var i = 0; i < parts.length; i++) {
      if (!parts[i]) continue;
      if (i % 2 === 1 && colourEmojiFont()) {
        var e = document.createElement("span");
        Object.assign(e.style, {
          fontFamily: '"VT Emoji"',
          fontSize: "1.1em",
          lineHeight: "1"
        });
        e.textContent = parts[i];
        parent.appendChild(e);
      } else {
        parent.appendChild(document.createTextNode(parts[i]));
      }
    }
  }
  function renderPhoneRead(root, P) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!W || !H) return;
    var R = P.read;
    var items = (R && R.items || []).filter(function (it) {
      return (it.text || (it.emojis || []).length || /^photo/.test(it.k)) && ["msg", "me", "choice", "note", "card", "card_alone", "contact", "contact_alone", "link", "photo", "photo_in", "photo_me"].includes(it.k);
    });
    if (!items.length) return;
    var sx = P.screen[0] * W,
      sy = P.screen[1] * H,
      sw = P.screen[2] * W,
      sh = P.screen[3] * H;
    var gap = 0.02 * W;
    var x = sx > W - sx - sw ? sx - gap - sw : sx + sw + gap;
    var el = function el(parent, css, text) {
      var d = document.createElement("div");
      Object.assign(d.style, css);
      if (text != null) d.textContent = text;
      parent.appendChild(d);
      return d;
    };
    var fs = 0.058 * sw;
    var tilt = Math.max(-30, Math.min(30, +(R.tilt || 0)));
    var placed = false;
    var screenBottom = Array.isArray(R.box) ? (R.box[1] + R.box[3]) * H : null;
    var t = tilt * Math.PI / 180,
      _ref9 = [Math.cos(t), Math.sin(t)],
      ct = _ref9[0],
      st = _ref9[1];
    var piv = [0, 0],
      half = 0;
    if (placed) {
      var bx = R.box[0] * W,
        by = R.box[1] * H,
        bw = R.box[2] * W,
        bh = R.box[3] * H;
      var a = Math.abs(t),
        c2 = Math.pow(Math.cos(a), 2) - Math.pow(Math.sin(a), 2);
      var wr = c2 > 0.3 ? (bw * Math.cos(a) - bh * Math.sin(a)) / c2 : bw;
      var hr = c2 > 0.3 ? (bh * Math.cos(a) - bw * Math.sin(a)) / c2 : bh;
      if (!(wr > 0.3 * bw && hr > 0.3 * bh)) {
        wr = bw;
        hr = bh;
      }
      var cx = bx + bw / 2,
        cy = by + bh / 2;
      piv = [cx + wr / 2 * ct + 0.015 * W, cy + wr / 2 * st];
      half = hr / 2 + 0.25 * hr;
    }
    var down = function down(it) {
      return -(it.x * W - piv[0]) * st + (it.y * H - piv[1]) * ct + half;
    };
    var list = el(root, {
      position: "absolute",
      left: "".concat(placed ? piv[0] : x, "px"),
      top: "".concat(placed ? piv[1] : screenBottom != null ? Math.max(0, screenBottom - sh) : sy, "px"),
      width: "".concat(sw, "px"),
      height: "".concat(placed ? half + (H - piv[1]) / Math.max(0.5, ct) : sh, "px"),
      boxSizing: "border-box",
      display: "flex",
      flexDirection: "column",
      justifyContent: placed ? "flex-start" : screenBottom != null ? "flex-end" : "center",
      gap: placed ? "0" : "0.4em",
      padding: "0.3em 0.7em",
      overflow: "hidden",
      fontFamily: "\"Noto Sans Arabic\", ".concat(fonts()),
      fontSize: "".concat(fs, "px"),
      lineHeight: "1.45",
      color: "#14151a",
      transform: placed ? "rotate(".concat(tilt, "deg) translateY(").concat(-half, "px)") : "rotate(".concat(tilt, "deg)"),
      transformOrigin: placed ? "0 0" : screenBottom != null ? "left bottom" : "center center",
      pointerEvents: "none"
    });
    var glassLook = P.look !== "phone";
    var WHITE = glassLook ? "rgba(22,24,34,0.66)" : "rgba(255,255,255,0.72)",
      BLUE = glassLook ? "rgba(64,58,140,0.66)" : "rgba(196,219,247,0.72)";
    var INK = glassLook ? {
      color: "#fbfbfd",
      textShadow: "0 1px 2px rgba(0,0,0,.55)"
    } : {};
    var LOOK = {
      msg: _objectSpread(_objectSpread({
        alignSelf: "flex-start",
        background: "none",
        boxShadow: "none"
      }, INK), {}, {
        tail: [WHITE, "left"]
      }),
      me: _objectSpread(_objectSpread({
        alignSelf: "flex-end",
        background: "none",
        boxShadow: "none"
      }, INK), {}, {
        tail: [BLUE, "right"]
      }),
      choice: {
        alignSelf: "flex-end",
        background: "rgba(28,44,150,0.85)",
        color: "#ffffff",
        border: "1.5px solid rgba(255,255,255,0.85)"
      },
      note: {
        alignSelf: "center",
        background: "rgba(255,255,255,0.8)",
        color: "#3348c8",
        fontSize: "0.78em",
        padding: "0.12em 0.6em",
        borderRadius: "0.45em",
        boxShadow: "none"
      }
    };
    var embed = function embed(parent, kind, text) {
      var box = el(parent, {
        display: "flex",
        alignItems: "center",
        gap: "0.45em",
        marginTop: parent.childNodes.length ? "0.35em" : "0",
        padding: "0.3em 0.5em",
        borderRadius: "0.45em",
        background: "rgba(150,152,160,0.38)",
        border: "1px solid rgba(0,0,0,0.12)",
        fontWeight: "700",
        fontSize: "0.92em",
        direction: dir(),
        textAlign: "start"
      });
      icon(box, kind);
      el(box, {}, text);
    };
    var NS0 = "http://www.w3.org/2000/svg";
    var icon = function icon(parent, kind) {
      var svg = document.createElementNS(NS0, "svg");
      svg.setAttribute("viewBox", "0 0 24 24");
      Object.assign(svg.style, {
        width: "1.2em",
        height: "1.2em",
        flex: "none",
        maxWidth: "none"
      });
      var p = document.createElementNS(NS0, "path");
      if (kind === "photo") {
        p.setAttribute("d", "M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zm0 12h16l-5-6-4 5-3-3-4 4zm4-7.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z");
        p.setAttribute("fill", "#6b6f7a");
      } else if (kind === "person") {
        p.setAttribute("d", "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zm0 2c-4.4 0-8 2.2-8 5v1h16v-1c0-2.8-3.6-5-8-5z");
        p.setAttribute("fill", "#c2477a");
      } else if (kind === "lock") {
        p.setAttribute("d", "M7 10V7a5 5 0 0 1 10 0v3h1a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V11a1 1 0 0 1 1-1h1zm2 0h6V7a3 3 0 0 0-6 0v3z");
        p.setAttribute("fill", "#3348c8");
      } else if (kind === "pin") {
        p.setAttribute("d", "M12 2a7 7 0 0 0-7 7c0 5 7 13 7 13s7-8 7-13a7 7 0 0 0-7-7zm0 9.5a2.5 2.5 0 1 1 0-5 2.5 2.5 0 0 1 0 5z");
        p.setAttribute("fill", "#3a8fd6");
      } else {
        p.setAttribute("d", "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zm2 4v2h10V7H7zm0 4v2h10v-2H7zm0 4v2h6v-2H7z");
        p.setAttribute("fill", "#d23a3a");
      }
      svg.appendChild(p);
      parent.appendChild(svg);
    };
    var lastBubble = null;
    var tailed = [];
    var _iterator2 = _createForOfIteratorHelper(items),
      _step2;
    try {
      for (_iterator2.s(); !(_step2 = _iterator2.n()).done;) {
        var it = _step2.value;
        var kindIcon = /^card/.test(it.k) ? "pin" : /^contact/.test(it.k) || /^@/.test(it.en || "") ? "person" : "news";
        if ((it.k === "link" || it.k === "card" || it.k === "contact") && lastBubble) {
          embed(lastBubble, kindIcon, it.text);
          continue;
        }
        if (/^photo/.test(it.k)) {
          var holder = it.k === "photo_in" && lastBubble ? lastBubble : null;
          var mine = it.k === "photo_me";
          var host = holder || el(list, {
            position: "relative",
            zIndex: "0",
            flex: "none",
            width: "72%",
            boxSizing: "border-box",
            padding: "0.35em",
            alignSelf: mine ? "flex-end" : "flex-start",
            background: "none"
          });
          if (!holder) tailed.push([host, mine ? [BLUE, "right"] : [WHITE, "left"]]);
          var ph = el(host, {
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            marginTop: holder ? "0.35em" : "0",
            width: "100%",
            minWidth: "6em",
            boxSizing: "border-box",
            height: "5em",
            borderRadius: "0.45em",
            background: "rgba(150,152,160,0.38)",
            border: "1px solid rgba(0,0,0,0.12)"
          });
          icon(ph, "photo");
          ph.lastChild.style.width = ph.lastChild.style.height = "1.8em";
          if (!holder) lastBubble = null;
          continue;
        }
        var kind = /^(card|contact|link)/.test(it.k) ? "msg" : it.k;
        var _LOOK$kind = LOOK[kind],
          tail = _LOOK$kind.tail,
          _look = _objectWithoutProperties(_LOOK$kind, _excluded);
        var _d = el(list, Object.assign({
          position: "relative",
          zIndex: "0",
          flex: "none",
          maxWidth: "92%",
          padding: "0.3em 0.6em",
          borderRadius: "0.7em",
          direction: dir(),
          textAlign: "start",
          overflowWrap: "anywhere",
          boxShadow: "0 1px 4px rgba(0,0,0,0.25)"
        }, _look));
        if (tail) tailed.push([_d, tail]);
        if (placed) _d.dataset.down = String(down(it));
        lastBubble = it.k === "msg" || it.k === "me" ? _d : null;
        if (/^(card|contact|link)/.test(it.k)) {
          _d.style.padding = "0.35em";
          embed(_d, kindIcon, it.text);
          continue;
        }
        if (it.from) el(_d, {
          fontWeight: "700",
          fontSize: "0.9em",
          color: /^#[0-9a-f]{6}$/i.test(it.color || "") ? it.color : glassLook ? "#d6ccff" : "#5b46b0"
        }, it.from);
        if (it.k === "note" && /encrypt/i.test(it.en || "")) {
          Object.assign(_d.style, {
            display: "flex",
            alignItems: "center",
            gap: "0.3em"
          });
          icon(_d, "lock");
          _d.lastChild.style.width = _d.lastChild.style.height = "0.95em";
        }
        var words = el(_d, {});
        emojiText(words, it.text);
        var alone = !it.text;
        var _iterator3 = _createForOfIteratorHelper(it.emojis || []),
          _step3;
        try {
          for (_iterator3.s(); !(_step3 = _iterator3.n()).done;) {
            var em = _step3.value;
            var big = alone ? "1.6em" : "1.1em";
            if (em.ch && colourEmojiFont()) {
              el(words, {
                display: "inline",
                fontFamily: '"VT Emoji"',
                marginInlineStart: alone ? "0.1em" : "0.2em",
                fontSize: big,
                lineHeight: "1"
              }, em.ch);
            } else if (em.img) {
              var img = document.createElement("img");
              img.src = em.img;
              Object.assign(img.style, {
                height: alone ? "1.8em" : "1.25em",
                width: "auto",
                verticalAlign: "-0.25em",
                marginInlineStart: "0.2em"
              });
              words.appendChild(img);
            }
          }
        } catch (err) {
          _iterator3.e(err);
        } finally {
          _iterator3.f();
        }
      }
    } catch (err) {
      _iterator2.e(err);
    } finally {
      _iterator2.f();
    }
    for (var i = 0; i < 12 && list.scrollHeight > list.clientHeight + 1; i++) {
      fs *= 0.94;
      list.style.fontSize = "".concat(fs, "px");
    }
    if (list.scrollHeight > list.clientHeight + 1 && list.children.length > 1) {
      var more = document.createElement("div");
      more.className = "vit-older";
      more.textContent = lang === "ar" ? "↑ رسائل أقدم" : "↑ …";
      Object.assign(more.style, {
        flex: "none",
        alignSelf: "center",
        fontSize: "0.8em",
        opacity: "0.75",
        padding: "0.1em 0.7em",
        borderRadius: "0.7em",
        background: "rgba(0,0,0,0.28)",
        color: "#fff",
        position: "relative",
        zIndex: "0"
      });
      list.insertBefore(more, list.firstChild);
      for (var _i5 = 0; _i5 < 60 && list.children.length > 2 && list.scrollHeight > list.clientHeight + 1; _i5++) list.removeChild(list.children[1]);
    }
    if (placed) {
      var gapPx = 0.4 * fs;
      var bottom = 0;
      Array.prototype.slice.call(list.children).forEach(function (d, i) {
        var want = d.dataset.down ? +d.dataset.down : bottom;
        var top = Math.max(want, bottom + (i ? gapPx : 0));
        d.style.marginTop = "".concat(Math.max(0, top - bottom), "px");
        bottom = top + d.offsetHeight;
      });
    }
    var NS = "http://www.w3.org/2000/svg";
    for (var _i6 = 0, _tailed = tailed; _i6 < _tailed.length; _i6++) {
      var _tailed$_i = _slicedToArray(_tailed[_i6], 2),
        d = _tailed$_i[0],
        _tailed$_i$ = _slicedToArray(_tailed$_i[1], 2),
        colour = _tailed$_i$[0],
        side = _tailed$_i$[1];
      var _w4 = d.offsetWidth,
        h = d.offsetHeight;
      var rr = Math.min(0.7 * fs, h / 2),
        _t = 0.55 * fs,
        ty = Math.min(1.3 * _t, h - rr);
      var path = side === "left" ? "M".concat(_t + rr, ",0 H").concat(_t + _w4 - rr, " A").concat(rr, ",").concat(rr, " 0 0 1 ").concat(_t + _w4, ",").concat(rr, " V").concat(h - rr, " A").concat(rr, ",").concat(rr, " 0 0 1 ").concat(_t + _w4 - rr, ",").concat(h, " H0 Q").concat(_t, ",").concat(h, " ").concat(_t, ",").concat(h - ty, " V").concat(rr, " A").concat(rr, ",").concat(rr, " 0 0 1 ").concat(_t + rr, ",0 Z") : "M".concat(rr, ",0 H").concat(_w4 - rr, " A").concat(rr, ",").concat(rr, " 0 0 1 ").concat(_w4, ",").concat(rr, " V").concat(h - ty, " Q").concat(_w4, ",").concat(h, " ").concat(_w4 + _t, ",").concat(h, " H").concat(rr, " A").concat(rr, ",").concat(rr, " 0 0 1 0,").concat(h - rr, " V").concat(rr, " A").concat(rr, ",").concat(rr, " 0 0 1 ").concat(rr, ",0 Z");
      var svg = document.createElementNS(NS, "svg");
      svg.setAttribute("width", _w4 + _t);
      svg.setAttribute("height", h);
      svg.setAttribute("viewBox", "0 0 ".concat(_w4 + _t, " ").concat(h));
      Object.assign(svg.style, {
        position: "absolute",
        top: "0",
        left: side === "left" ? "".concat(-_t, "px") : "0",
        width: "".concat(_w4 + _t, "px"),
        height: "".concat(h, "px"),
        maxWidth: "none",
        zIndex: "-1",
        overflow: "visible",
        filter: "drop-shadow(0 1px 2px rgba(0,0,0,0.3))"
      });
      var p = document.createElementNS(NS, "path");
      p.setAttribute("d", path);
      p.setAttribute("fill", colour);
      svg.appendChild(p);
      d.appendChild(svg);
    }
  }
  function renderPhone(root, P, fit, again) {
    root.innerHTML = "";
    if (P && "read" in P) {
      if (P.chat) renderChat(root, P.chat);
      return renderPhoneRead(root, P);
    }
    if (!(typeof window !== "undefined" && window.VIT_SIDE_PHONE)) {
      var chat = P && P.pieces && !P.list && P.pieces.some(function (p) {
        return !p.title && p.ar && ["incoming", "outgoing", "message", "note"].includes(p.role);
      });
      var mode = chat || !P || !P.pieces || !P.pieces.length ? P && P.display || "panel" : "inplace";
      if (P && P.chat) renderChatInPlace(root, P.chat);
      if (mode !== "panel" && P && P.pieces && P.pieces.length) renderPhoneInPlace(root, P);
      if (mode !== "inplace") renderPhonePanel(root, P);
      return;
    }
    if (P && P.chat) renderChat(root, P.chat);
    if (P && "read" in P) return renderPhoneRead(root, P);
    var replay = false;
    if (!P || !P.pieces || !P.pieces.length) {
      if (!PHONE_LAST.P || Date.now() - PHONE_LAST.at > 700) return;
      P = PHONE_LAST.P;
      replay = true;
    } else if (!again) {
      var tP = P.pieces.find(function (p) {
        return p.title;
      });
      if (tP) {
        var _ref0 = [tP, Date.now()];
        PHONE_TITLE.p = _ref0[0];
        PHONE_TITLE.at = _ref0[1];
      } else if (P.list) PHONE_TITLE.p = null;else if (PHONE_TITLE.p) P = Object.assign({}, P, {
        pieces: [PHONE_TITLE.p].concat(P.pieces)
      });
      PHONE_LAST.P = P;
      PHONE_LAST.at = Date.now();
    }
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!W || !H) return;
    var sx = P.screen[0] * W,
      sy = P.screen[1] * H,
      sw = P.screen[2] * W,
      sh = P.screen[3] * H;
    var Q = P.quad && P.pieces.every(function (p) {
      return p.uv;
    }) ? P.quad.map(function (c) {
      return [c[0] * W, c[1] * H];
    }) : null;
    var dist = function dist(a, b) {
      return Math.hypot(a[0] - b[0], a[1] - b[1]);
    };
    var qw0 = Q ? (dist(Q[0], Q[1]) + dist(Q[3], Q[2])) / 2 : 0,
      qh0 = Q ? (dist(Q[0], Q[3]) + dist(Q[1], Q[2])) / 2 : 0;
    if (Q && (!PHONE_QUAD.aspect || Math.abs(qh0 / qw0 - PHONE_QUAD.aspect) > PHONE_QUAD.aspect * 0.03)) PHONE_QUAD.aspect = qh0 / qw0;
    var qw = Q ? 360 : 0,
      qh = Q ? 360 * PHONE_QUAD.aspect : 0;
    if (Q && !P._flat) {
      var tops = P.pieces.filter(function (p) {
        return p.title && p.uv[1] <= 0.07;
      }).sort(function (a, b) {
        return a.uv[1] - b.uv[1];
      });
      var keepTitle = tops[0];
      P = Object.assign({}, P, {
        _flat: true,
        pieces: P.pieces.filter(function (p) {
          return !p.title || p === keepTitle;
        }).map(function (p) {
          return Object.assign({}, p, {
            rect: [p.uv[0] * qw / W, p.uv[1] * qh / H, p.uv[2] * qw / W, p.uv[3] * qh / H],
            box: p.box_uv ? [p.box_uv[0] * qw, p.box_uv[1] * qh, p.box_uv[2] * qw, p.box_uv[3] * qh] : null
          });
        })
      });
    }
    var gap = 0.012 * W;
    var colW, th, panelTop;
    if (Q) {
      colW = qw;
      th = qh;
      panelTop = 0;
    } else if (P.screen_own) {
      colW = P.screen_own[2] * W;
      th = P.screen_own[3] * H;
      panelTop = P.screen_own[1] * H;
    } else {
      var tr = Math.abs(+P.turn || 0) > 0.3 ? Math.abs(+P.turn) * Math.PI / 180 : 0;
      var _ref1 = [Math.cos(tr), Math.sin(tr)],
        ct = _ref1[0],
        st2 = _ref1[1];
      var c2 = ct * ct - st2 * st2;
      colW = sw;
      th = sh;
      if (tr && c2 > 0.3) {
        colW = (sw * ct - sh * st2) / c2;
        th = (sh * ct - sw * st2) / c2;
        if (!(colW > 0.3 * sw && th > 0.3 * sh)) {
          colW = sw;
          th = sh;
        }
      }
      panelTop = sy + sh / 2 - th / 2;
    }
    var side = 0.045 * colW,
      topB = 0.09 * colW,
      botB = 0.1 * colW;
    var roomLeft = sx - gap * 2 - (Q ? qw0 * 1.1 : 2 * side),
      roomRight = W - (sx + sw) - gap * 2 - (Q ? qw0 * 1.1 : 2 * side);
    var T0 = PHONE_TILT;
    var onLeft = T0.side === "left" ? roomLeft * 1.25 >= roomRight : T0.side === "right" ? roomLeft > roomRight * 1.25 : roomLeft >= roomRight;
    T0.side = onLeft ? "left" : "right";
    var x = Q ? 0 : onLeft ? sx - gap - side - colW : sx + sw + gap + side;
    var ys = P.pieces.filter(function (p) {
      return p.avatar || p.name;
    }).map(function (p) {
      return p.rect[1] * H;
    }).sort(function (a, b) {
      return a - b;
    });
    var pitches = ys.slice(1).map(function (y, i) {
      return y - ys[i];
    }).filter(function (d) {
      return d > 4;
    }).sort(function (a, b) {
      return a - b;
    });
    var pitch0 = pitches.length ? pitches[Math.floor(pitches.length / 2)] : 0;
    var pitch = pitch0 && Q ? holdBox((P.list ? "list" : "chat") + "|pitch", [pitch0], 360 * 2)[0] : pitch0;
    var chatId = P.list ? "list" : (P.pieces.find(function (p) {
      return p.title;
    }) || {}).ar || "";
    if (Q && !again && !replay) {
      var prevY = PHONE_SCROLL.y[chatId] || {};
      var nowY = {};
      var shifts = [];
      var _iterator4 = _createForOfIteratorHelper(P.pieces),
        _step4;
      try {
        for (_iterator4.s(); !(_step4 = _iterator4.n()).done;) {
          var p = _step4.value;
          if (p.title) continue;
          var _k = (p.name || "") + "|" + p.ar;
          nowY[_k] = p.rect[1] * H;
          if (_k in prevY) shifts.push(nowY[_k] - prevY[_k]);
        }
      } catch (err) {
        _iterator4.e(err);
      } finally {
        _iterator4.f();
      }
      PHONE_SCROLL.y[chatId] = nowY;
      shifts.sort(function (a, b) {
        return a - b;
      });
      var med = shifts.length ? shifts[Math.floor(shifts.length / 2)] : 0;
      if (Math.abs(med) > 0.015 * qh) {
        for (var _i7 = 0, _Object$keys2 = Object.keys(PHONE_BOX); _i7 < _Object$keys2.length; _i7++) {
          var k = _Object$keys2[_i7];
          if (k.startsWith(chatId + "|")) delete PHONE_BOX[k];
        }
        PHONE_PIECE[chatId] = [];
        delete PHONE_SIZE[chatId];
        PHONE_SCROLL.at = Date.now();
      }
    }
    var chatKey = chatId + "|" + P.pieces.length + "|" + P.pieces.reduce(function (n, p) {
      return n + (p.ar || "").length;
    }, 0);
    if (!again) fit = PHONE_FIT[chatKey] || 1;
    var base = Q ? 0.045 * colW : Math.max(11, 0.04 * colW);
    var fs = Math.max(Q ? 0.025 * colW : 8, Math.min(base, P.list && pitch ? pitch / 4.3 : 1e9) * (fit || 1));
    var pad = 0.5 * fs;
    var body = document.createElement("div");
    body.className = "phone-body";
    root.appendChild(body);
    var r0 = Math.max(6, 0.12 * colW);
    Object.assign(body.style, {
      position: "absolute",
      left: "".concat(x - side, "px"),
      top: "".concat(panelTop - topB, "px"),
      width: "".concat(colW + 2 * side, "px"),
      height: "".concat(th + topB + botB, "px"),
      borderRadius: "".concat(r0, "px"),
      background: "linear-gradient(135deg, #3a3b3f 0%, #1d1e21 45%, #0e0f11 100%)",
      boxShadow: "0 ".concat(0.04 * colW, "px ").concat(0.12 * colW, "px rgba(0,0,0,0.55), inset 0 0 0 ").concat(Math.max(1, 0.008 * colW), "px rgba(255,255,255,0.10)")
    });
    var dot = function dot(css) {
      var d = document.createElement("div");
      Object.assign(d.style, {
        position: "absolute"
      }, css);
      body.appendChild(d);
    };
    dot({
      left: "".concat(side + colW * 0.38, "px"),
      top: "".concat(topB * 0.38, "px"),
      width: "".concat(colW * 0.24, "px"),
      height: "".concat(Math.max(2, topB * 0.22), "px"),
      borderRadius: "9px",
      background: "#050506"
    });
    dot({
      left: "".concat(side + colW * 0.66, "px"),
      top: "".concat(topB * 0.34, "px"),
      width: "".concat(Math.max(3, topB * 0.3), "px"),
      height: "".concat(Math.max(3, topB * 0.3), "px"),
      borderRadius: "50%",
      background: "#0b0c10"
    });
    dot({
      left: "".concat(side + colW * 0.42, "px"),
      top: "".concat(topB + th + botB * 0.38, "px"),
      width: "".concat(colW * 0.16, "px"),
      height: "".concat(Math.max(2, botB * 0.22), "px"),
      borderRadius: "9px",
      background: "#050506"
    });
    var panel = document.createElement("div");
    panel.className = "phone-panel";
    body.appendChild(panel);
    Object.assign(panel.style, {
      position: "absolute",
      left: "".concat(side, "px"),
      top: "".concat(topB, "px"),
      width: "".concat(colW, "px"),
      height: "".concat(th, "px"),
      overflow: "hidden",
      background: P.screen_bg || "#f2f3f6",
      borderRadius: "".concat(Math.max(2, 0.025 * colW), "px")
    });
    var T = PHONE_TILT;
    if (!again && !replay) {
      var _k2 = T.at ? 0.35 : 1;
      T.turn += ((+P.turn || 0) - T.turn) * _k2;
      T.slant += ((+P.slant || 0) - T.slant) * _k2;
      T.at = 1;
    }
    if (Q) {
      var ux = [(Q[1][0] - Q[0][0]) / dist(Q[0], Q[1]), (Q[1][1] - Q[0][1]) / dist(Q[0], Q[1])];
      var shift = (qw0 * (1 + 2 * side / qw) + gap) * (onLeft ? -1 : 1);
      var target = Q.map(function (c) {
        return [c[0] + ux[0] * shift, c[1] + ux[1] * shift];
      });
      var E = PHONE_QUAD;
      if (!again && !replay) {
        var _k3 = E.q ? 0.4 : 1;
        E.q = target.map(function (c, i) {
          return E.q ? [E.q[i][0] + (c[0] - E.q[i][0]) * _k3, E.q[i][1] + (c[1] - E.q[i][1]) * _k3] : c;
        });
      }
      var src = [[side, topB], [side + colW, topB], [side + colW, topB + th], [side, topB + th]];
      Object.assign(body.style, {
        left: "0px",
        top: "0px",
        transformOrigin: "0 0",
        transform: matrix3d(src, E.q || target)
      });
    } else if (Math.abs(T.turn) > 0.3 || Math.abs(T.slant) > 0.3) {
      var r = function r(d) {
        return d * Math.PI / 180;
      };
      var _ref10 = [Math.cos(r(T.turn)), Math.sin(r(T.turn)), -Math.sin(r(T.turn + T.slant)), Math.cos(r(T.turn + T.slant))],
        a = _ref10[0],
        b = _ref10[1],
        c = _ref10[2],
        d2 = _ref10[3];
      Object.assign(body.style, {
        transformOrigin: "".concat(sx + sw / 2 - (x - side), "px ").concat(sy + sh / 2 - (panelTop - topB), "px"),
        transform: "matrix(".concat(a.toFixed(4), ", ").concat(b.toFixed(4), ", ").concat(c.toFixed(4), ", ").concat(d2.toFixed(4), ", 0, 0)")
      });
    }
    var put = function put(d, left, top) {
      return Object.assign(d.style, {
        left: "".concat(left - x, "px"),
        top: "".concat(top - panelTop, "px")
      });
    };
    var below = -1e9;
    var fitList = [];
    var margins = {
      left: null
    };
    var photoFlat = Q ? (P.photos || []).map(function (u) {
      return [u[0] * qw, u[1] * qh, u[2] * qw, u[3] * qh];
    }) : [];
    if (Q) {
      var _iterator5 = _createForOfIteratorHelper(photoFlat),
        _step5;
      try {
        for (_iterator5.s(); !(_step5 = _iterator5.n()).done;) {
          var ph = _step5.value;
          var best = null,
            bestD = Infinity;
          var _iterator6 = _createForOfIteratorHelper(P.pieces),
            _step6;
          try {
            for (_iterator6.s(); !(_step6 = _iterator6.n()).done;) {
              var _p = _step6.value;
              if (_p.title || _p.label) continue;
              var ty = _p.rect[1] * H,
                _tb = (_p.rect[1] + _p.rect[3]) * H;
              var across = Math.min((_p.rect[0] + _p.rect[2]) * W, ph[0] + ph[2]) - Math.max(_p.rect[0] * W, ph[0]) > 0;
              var bb = _p.box || [_p.rect[0] * W - 0.7 * fs, 0, _p.rect[2] * W + 1.4 * fs, 0];
              var within = ph[0] >= bb[0] - 0.08 * colW && ph[0] + ph[2] <= bb[0] + bb[2] + 0.08 * colW;
              if (!across || !within || ty > ph[1] + ph[3] * 0.5) continue;
              var dd = Math.abs(ph[1] - _tb);
              if (dd < bestD && dd <= 3 * fs) {
                best = _p;
                bestD = dd;
              }
            }
          } catch (err) {
            _iterator6.e(err);
          } finally {
            _iterator6.f();
          }
          if (best) {
            ph.owner = best;
            var tb = (best.rect[1] + best.rect[3]) * H + 0.3 * fs;
            if (ph[1] < tb) {
              var _ref11 = [ph[3] - (tb - ph[1]), tb];
              ph[3] = _ref11[0];
              ph[1] = _ref11[1];
            }
          }
        }
      } catch (err) {
        _iterator5.e(err);
      } finally {
        _iterator5.f();
      }
    }
    var isOwn = function isOwn(p) {
      var m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(p.bg || "");
      return m ? parseInt(m[3], 16) - parseInt(m[1], 16) > 14 : !!p.end;
    };
    if (Q) {
      var _iterator7 = _createForOfIteratorHelper(P.pieces),
        _step7;
      try {
        for (_iterator7.s(); !(_step7 = _iterator7.n()).done;) {
          var _p2 = _step7.value;
          if (_p2.title || _p2.label) continue;
          var _b = _p2.box || [_p2.rect[0] * W - 0.7 * fs, 0, _p2.rect[2] * W + 1.4 * fs, 0];
          if (!isOwn(_p2)) margins.left = margins.left == null ? _b[0] : Math.min(margins.left, _b[0]);
        }
      } catch (err) {
        _iterator7.e(err);
      } finally {
        _iterator7.f();
      }
      if (margins.left != null) margins.left = Math.max(0.3 * pad, margins.left);
    }
    var nowT = Date.now();
    var rowKey = function rowKey(p) {
      return (p.name || "") + "|" + (p.label ? p.ar : "");
    };
    var overHeld = function overHeld(q) {
      return !q.name && Object.keys(PHONE_ROWS).some(function (k) {
        var r = PHONE_ROWS[k];
        return r.p.name && nowT - r.at <= 700 && q.rect[1] < r.p.rect[1] + r.p.rect[3] && r.p.rect[1] < q.rect[1] + q.rect[3];
      });
    };
    var pieces = P.list ? P.pieces.filter(function (q) {
      return !overHeld(q);
    }) : P.pieces.slice();
    if (Q) {
      var held = PHONE_PIECE[chatId] = PHONE_PIECE[chatId] || [];
      var tol = 0.05 * colW;
      pieces = pieces.map(function (p) {
        if (p.title) return p;
        var y = p.rect[1] * H;
        var h = held.find(function (k) {
          return Math.abs(k.y - y) <= tol;
        });
        if (!h) {
          h = {
            y: y,
            ar: p.ar,
            label: !!p.label,
            name: p.name || "",
            pending: !!p.pending,
            hist: []
          };
          held.push(h);
        }
        h.y = y;
        if (h.pending && !p.pending) {
          var _ref12 = [[], p.ar, !!p.label, p.name || "", false];
          h.hist = _ref12[0];
          h.ar = _ref12[1];
          h.label = _ref12[2];
          h.name = _ref12[3];
          h.pending = _ref12[4];
        }
        if (p.pending && !h.pending) {
          h.p = Object.assign({}, p, {
            ar: h.ar,
            label: h.label,
            name: h.name || null,
            pending: false
          });
          h.at = Date.now();
          h.seen = true;
          return h.p;
        }
        h.hist.push((p.label ? "L" : "B") + p.ar + "\x01" + (p.name || ""));
        if (h.hist.length > 10) h.hist.shift();
        var tally = {};
        var _iterator8 = _createForOfIteratorHelper(h.hist),
          _step8;
        try {
          for (_iterator8.s(); !(_step8 = _iterator8.n()).done;) {
            var _k5 = _step8.value;
            tally[_k5] = (tally[_k5] || 0) + 1;
          }
        } catch (err) {
          _iterator8.e(err);
        } finally {
          _iterator8.f();
        }
        var cur = (h.label ? "L" : "B") + h.ar + "\x01" + h.name;
        var best = cur;
        for (var _k4 in tally) if (tally[_k4] > (tally[best] || 0)) best = _k4;
        if (best !== cur) {
          var _best$slice$split = best.slice(1).split("\x01"),
            _best$slice$split2 = _slicedToArray(_best$slice$split, 2),
            w0 = _best$slice$split2[0],
            n0 = _best$slice$split2[1];
          var _ref13 = [best[0] === "L", w0, n0];
          h.label = _ref13[0];
          h.ar = _ref13[1];
          h.name = _ref13[2];
        }
        h.p = Object.assign({}, p, {
          ar: h.ar,
          label: h.label,
          name: h.name || null,
          pending: h.pending
        });
        h.at = Date.now();
        h.seen = true;
        return h.p;
      });
      var nowH = Date.now();
      var _iterator9 = _createForOfIteratorHelper(held),
        _step9;
      try {
        var _loop = function _loop() {
          var h = _step9.value;
          if (!h.seen && h.p && nowH - h.at < 700) {
            var _ty = h.p.rect[1] * H,
              _tb2 = (h.p.rect[1] + h.p.rect[3]) * H;
            if (!pieces.some(function (q) {
              return !q.title && q.rect[1] * H < _tb2 && _ty < (q.rect[1] + q.rect[3]) * H;
            })) pieces.push(h.p);
          }
          h.seen = false;
        };
        for (_iterator9.s(); !(_step9 = _iterator9.n()).done;) {
          _loop();
        }
      } catch (err) {
        _iterator9.e(err);
      } finally {
        _iterator9.f();
      }
      for (var i = held.length - 1; i >= 0; i--) if (nowH - held[i].at > 3000) held.splice(i, 1);
      pieces.sort(function (a, b) {
        return a.title ? -1 : b.title ? 1 : a.rect[1] - b.rect[1];
      });
    }
    var seenNow = new Set(pieces.map(rowKey));
    if (P.list) {
      var _loop2 = function _loop2() {
          var r = PHONE_ROWS[_k6];
          if (seenNow.has(_k6)) return 0;
          if (nowT - r.at > 700) {
            delete PHONE_ROWS[_k6];
            return 0;
          }
          var _ref14 = [r.p.rect[1], r.p.rect[3]],
            ry = _ref14[0],
            rh = _ref14[1];
          if (!pieces.some(function (q) {
            return q.rect[1] < ry + rh && ry < q.rect[1] + q.rect[3];
          })) pieces.push(r.p);
        },
        _ret;
      for (var _k6 in PHONE_ROWS) {
        _ret = _loop2();
        if (_ret === 0) continue;
      }
      var _iterator0 = _createForOfIteratorHelper(pieces),
        _step0;
      try {
        for (_iterator0.s(); !(_step0 = _iterator0.n()).done;) {
          var _p3 = _step0.value;
          if (_p3.name || _p3.label) PHONE_ROWS[rowKey(_p3)] = {
            p: _p3,
            at: nowT
          };
        }
      } catch (err) {
        _iterator0.e(err);
      } finally {
        _iterator0.f();
      }
      pieces.sort(function (a, b) {
        return a.rect[1] - b.rect[1];
      });
    }
    var cardOf = new Map();
    if (Q && !P.list) {
      var latin = function latin(t) {
        return /^[\x20-\x7E]+$/.test(t || "") && (t || "").trim().split(/\s+/).length <= 5;
      };
      var msgs = pieces.filter(function (p) {
        return !p.title && !p.label;
      });
      var _iterator1 = _createForOfIteratorHelper(pieces.filter(function (p) {
          return !p.title;
        })),
        _step1;
      try {
        var _loop3 = function _loop3() {
          var c = _step1.value;
          if (!latin(c.ar)) return 1;
          var above = msgs.filter(function (m) {
            return m !== c && !latin(m.ar) && (m.rect[1] + m.rect[3]) * H <= c.rect[1] * H + 0.2 * fs;
          }).sort(function (a, b) {
            return b.rect[1] + b.rect[3] - (a.rect[1] + a.rect[3]);
          })[0];
          var known = PHONE_CARDS[chatId] = PHONE_CARDS[chatId] || new Set();
          if (above && (known.has(c.ar) || c.rect[1] * H - (above.rect[1] + above.rect[3]) * H <= 3 * fs)) {
            cardOf.set(c, above);
            known.add(c.ar);
          }
        };
        for (_iterator1.s(); !(_step1 = _iterator1.n()).done;) {
          if (_loop3()) continue;
        }
      } catch (err) {
        _iterator1.e(err);
      } finally {
        _iterator1.f();
      }
    }
    var _iterator10 = _createForOfIteratorHelper(pieces),
      _step10;
    try {
      for (_iterator10.s(); !(_step10 = _iterator10.n()).done;) {
        var _p4 = _step10.value;
        if (!_p4.ar && !(P.list && (_p4.name || _p4.avatar))) continue;
        if (P.list && Q) {
          var _d3 = document.createElement("div");
          var rowH = pitch ? Math.max(pitch * 0.9, 2.6 * fs) : 3.4 * fs;
          var cy = (_p4.rect[1] + _p4.rect[3] / 2) * H;
          Object.assign(_d3.style, {
            position: "absolute",
            boxSizing: "border-box",
            direction: "ltr",
            fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
            fontSize: "".concat(fs, "px"),
            lineHeight: "1.3"
          });
          var bx = void 0;
          if (_p4.name || _p4.avatar) {
            var top0 = _p4.rect[1] * H - 0.27 * rowH;
            bx = holdBox(chatId + "|row|" + Math.round(top0 / (0.08 * colW)), [0.03 * colW, top0, 0.94 * colW, rowH], colW);
            var av = rowH * 0.72;
            var card = "rgba(255,255,255,0.55)";
            Object.assign(_d3.style, {
              width: "".concat(bx[2], "px"),
              height: "".concat(bx[3], "px"),
              display: "flex",
              alignItems: "center",
              gap: "".concat(0.55 * fs, "px"),
              padding: "0 ".concat(0.55 * fs, "px"),
              background: card,
              borderRadius: "".concat(0.2 * fs, "px"),
              boxShadow: "0 1px 2px rgba(0,0,0,0.12)",
              border: _p4.edge ? "".concat(Math.max(2, 0.12 * fs).toFixed(1), "px solid ").concat(_p4.edge) : "none"
            });
            var pic = _p4.avatar ? "<img src=\"".concat(_p4.avatar, "\" style=\"width:").concat(av, "px;height:").concat(av, "px;border-radius:50%;object-fit:cover;flex:none\">") : "<div style=\"width:".concat(av, "px;height:").concat(av, "px;border-radius:50%;background:#c9cad3;flex:none\"></div>");
            var one = "white-space:nowrap;overflow:hidden;text-overflow:ellipsis;unicode-bidi:plaintext";
            var msg = _p4.ar ? withEmoji(_p4.ar, _p4.emoji) : _p4.preview ? "<img src=\"".concat(_p4.preview, "\" style=\"height:").concat((0.95 * fs).toFixed(1), "px;vertical-align:middle\">") : "&nbsp;";
            var mark = _p4.badge ? "<img src=\"".concat(_p4.badge, "\" style=\"height:").concat((1.1 * fs).toFixed(1), "px;flex:none;align-self:flex-start;margin-top:").concat((0.45 * fs).toFixed(1), "px\">") : "";
            _d3.innerHTML = pic + "<div style=\"min-width:0;flex:1;direction:".concat(dir(), ";text-align:left\">") + (_p4.name ? "<div style=\"".concat(one, ";font-weight:700;color:#24252c\">").concat(esc(_p4.name), "</div>") : "") + "<div style=\"".concat(one, ";color:#6a6c77;font-size:").concat((0.92 * fs).toFixed(1), "px\">").concat(msg, "</div></div>") + mark;
          } else {
            bx = holdBox(chatId + "|head|" + _p4.ar, [_p4.rect[0] * W, cy - 0.7 * fs, 0, 0], colW);
            Object.assign(_d3.style, {
              color: "#7a7c88",
              fontSize: "".concat(0.9 * fs, "px"),
              display: "flex",
              alignItems: "center",
              gap: "".concat(0.35 * fs, "px"),
              whiteSpace: "nowrap"
            });
            _d3.innerHTML = (_p4.badge ? "<img src=\"".concat(_p4.badge, "\" style=\"height:").concat((1.1 * fs).toFixed(1), "px;flex:none\">") : "") + "<span style=\"direction:".concat(dir(), ";unicode-bidi:plaintext\">").concat(esc(_p4.ar), "</span>");
          }
          panel.appendChild(_d3);
          put(_d3, x + bx[0], panelTop + bx[1]);
          below = panelTop + bx[1] + _d3.offsetHeight;
          continue;
        }
        if (P.list) {
          var _d4 = document.createElement("div");
          var rowW = colW - 2 * pad;
          Object.assign(_d4.style, {
            position: "absolute",
            boxSizing: "border-box",
            direction: dir(),
            fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
            fontSize: "".concat(fs, "px"),
            lineHeight: "1.3",
            width: "".concat(rowW, "px")
          });
          if (_p4.name || _p4.avatar) {
            var _av = 2.9 * fs;
            Object.assign(_d4.style, {
              display: "flex",
              alignItems: "center",
              gap: "".concat(0.6 * fs, "px"),
              padding: "".concat(0.3 * fs, "px ").concat(0.6 * fs, "px"),
              background: _p4.bg || "#f4f4f7",
              borderRadius: "".concat(0.12 * fs, "px"),
              border: _p4.edge ? "".concat(Math.max(2, 0.12 * fs).toFixed(1), "px solid ").concat(_p4.edge) : "none"
            });
            var _pic = _p4.avatar ? "<img src=\"".concat(_p4.avatar, "\" style=\"width:").concat(_av, "px;height:").concat(_av, "px;flex:none\">") : "<div style=\"width:".concat(_av, "px;height:").concat(_av, "px;border-radius:50%;background:#c9cad3;flex:none\"></div>");
            var _one = "white-space:nowrap;overflow:hidden;text-overflow:ellipsis;unicode-bidi:plaintext";
            var lineH = 1.3 * fs;
            var _msg = _p4.ar ? withEmoji(_p4.ar, _p4.emoji) : _p4.preview ? "<img src=\"".concat(_p4.preview, "\" style=\"height:").concat((0.95 * fs).toFixed(1), "px;vertical-align:middle\">") : "&nbsp;";
            var _mark = _p4.badge ? "<img src=\"".concat(_p4.badge, "\" style=\"height:").concat((1.15 * fs).toFixed(1), "px;flex:none;align-self:flex-start;margin-top:").concat((0.15 * fs).toFixed(1), "px\">") : "";
            _d4.innerHTML = _pic + "<div style=\"min-width:0;flex:1;text-align:".concat(rtl() ? "right" : "left", "\">") + (_p4.name ? "<div style=\"".concat(_one, ";font-weight:700;color:#24252c\">").concat(esc(_p4.name), "</div>") : "") + "<div style=\"".concat(_one, ";color:#6a6c77;min-height:").concat(lineH.toFixed(1), "px\">").concat(_msg, "</div></div>") + _mark;
          } else {
            Object.assign(_d4.style, {
              color: "#7a7c88",
              fontSize: "".concat(0.9 * fs, "px"),
              padding: "0 ".concat(0.2 * fs, "px"),
              display: "flex",
              alignItems: "center",
              gap: "".concat(0.35 * fs, "px")
            });
            _d4.innerHTML = (_p4.badge ? "<img src=\"".concat(_p4.badge, "\" style=\"height:").concat((1.1 * fs).toFixed(1), "px;flex:none\">") : "") + "<span style=\"unicode-bidi:plaintext\">".concat(esc(_p4.ar), "</span>");
          }
          panel.appendChild(_d4);
          var _top = holdBox(chatId + "|row|" + (_p4.name || _p4.ar), [Math.max(_p4.rect[1] * H - 0.6 * fs, below + 0.3 * fs)], colW)[0];
          put(_d4, x + pad, _top);
          below = _top + _d4.offsetHeight;
          continue;
        }
        if (_p4.title) {
          var bar = document.createElement("div");
          var bh = 2.6 * fs;
          Object.assign(bar.style, {
            position: "absolute",
            left: "0",
            top: "0",
            width: "".concat(colW, "px"),
            height: "".concat(bh, "px"),
            boxSizing: "border-box",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            padding: "0 ".concat(pad, "px"),
            background: _p4.bg || "#f4f4f7",
            borderBottom: "1px solid rgba(0,0,0,0.08)",
            direction: "ltr",
            fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
            fontSize: "".concat(fs, "px"),
            color: _p4.fg || "#26272d"
          });
          var _pic2 = _p4.avatar ? "<img src=\"".concat(_p4.avatar, "\" style=\"width:").concat((1.9 * fs).toFixed(1), "px;height:").concat((1.9 * fs).toFixed(1), "px;border-radius:50%;object-fit:cover;flex:none\">") : "<span style=\"width:".concat((1.9 * fs).toFixed(1), "px;flex:none\"></span>");
          bar.innerHTML = "<span style=\"color:#3d6fe0;font-size:".concat((1.6 * fs).toFixed(1), "px;line-height:1;flex:none;width:").concat((1.9 * fs).toFixed(1), "px\">\u2039</span><b style=\"unicode-bidi:plaintext;direction:").concat(dir(), "\">").concat(esc(_p4.ar), "</b>").concat(_pic2);
          panel.appendChild(bar);
          below = panelTop + bh;
          continue;
        }
        if (cardOf.has(_p4) && _p4.cardBox !== undefined || cardOf.has(_p4)) {
          continue;
        }
        var _d5 = document.createElement("div");
        _d5.innerHTML = (_p4.name ? "<div style=\"font-weight:700;margin-bottom:".concat((0.15 * fs).toFixed(1), "px\">").concat(esc(_p4.name), "</div>") : "") + withEmoji(_p4.ar, _p4.emoji);
        Object.assign(_d5.style, {
          position: "absolute",
          boxSizing: "border-box",
          direction: dir(),
          unicodeBidi: "plaintext",
          textAlign: rtl() ? "right" : "left",
          fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
          fontSize: "".concat(fs * 0.94, "px"),
          lineHeight: "1.4",
          whiteSpace: "pre-wrap",
          color: _p4.fg || "#2b2d34",
          maxWidth: "".concat(colW - 2 * pad, "px"),
          width: "max-content"
        });
        var wide = Math.round(Math.min(colW - 2 * pad, _p4.rect[2] * W * (Q ? 1 : colW / sw) + 1.4 * fs));
        var wk = chatId + "|" + _p4.ar;
        var was = PHONE_WIDE[wk];
        if (was && Math.abs(was - wide) <= was * 0.15) wide = was;else PHONE_WIDE[wk] = wide;
        if (_p4.boxed) {
          Object.assign(_d5.style, {
            width: "".concat(colW - 2 * pad, "px"),
            background: _p4.bg || "#e9e9ee",
            border: "1px solid rgba(0,0,0,0.18)",
            borderRadius: "".concat(0.25 * fs, "px"),
            padding: "".concat(0.55 * fs, "px ").concat(0.8 * fs, "px"),
            fontWeight: "600"
          });
          var pin = "<span style=\"display:inline-block;width:".concat((0.9 * fs).toFixed(1), "px;height:").concat((0.9 * fs).toFixed(1), "px;border-radius:50%;background:#d3e3f6;border:1px solid #a9c5e8;vertical-align:-0.1em;margin-inline-end:").concat((0.5 * fs).toFixed(1), "px\"></span>");
          _d5.innerHTML = pin + _d5.innerHTML;
        } else if (_p4.label) {
          Object.assign(_d5.style, {
            fontSize: "".concat(0.85 * fs, "px"),
            fontWeight: "600",
            textAlign: "center"
          });
        } else {
          Object.assign(_d5.style, {
            background: _p4.bg || "#f8f9fb",
            borderRadius: "".concat((_p4.end ? 0.9 : 0.45) * fs, "px"),
            padding: "".concat(0.35 * fs, "px ").concat(0.7 * fs, "px"),
            width: "".concat(wide, "px"),
            border: _p4.edge ? "".concat(Math.max(2, 0.12 * fs).toFixed(1), "px solid ").concat(_p4.edge) : "none",
            boxShadow: _p4.edge ? "none" : "0 1px 1px rgba(0,0,0,0.06)"
          });
        }
        panel.appendChild(_d5);
        if (false) {
          var send = document.createElement("div");
          var ss = 1.3 * fs;
          Object.assign(send.style, {
            position: "absolute",
            width: "".concat(ss, "px"),
            height: "".concat(ss, "px"),
            borderRadius: "50%",
            background: "#4d8ff0",
            color: "#fff",
            fontSize: "".concat((0.7 * fs).toFixed(1), "px"),
            display: "flex",
            alignItems: "center",
            justifyContent: "center"
          });
          send.textContent = "▶";
          _d5._send = send;
          panel.appendChild(send);
        }
        var room = 0;
        var sk = chatId + "|" + _p4.ar;
        var S = PHONE_END[sk] || (PHONE_END[sk] = {
          end: !!_p4.end,
          other: 0
        });
        if (!!_p4.end !== S.end) {
          if (++S.other >= 3) {
            S.end = !!_p4.end;
            S.other = 0;
          }
        } else S.other = 0;
        var left = _p4.label ? x + (colW - _d5.offsetWidth) / 2 : S.end ? x + colW - pad - room - _d5.offsetWidth : x + pad;
        var top = Math.max(_p4.rect[1] * H - 0.4 * fs, below + 0.25 * fs);
        if (Q && _p4.label) top = holdBox(chatId + "|label|" + _p4.ar, [top], colW)[0];
        if (Q && !_p4.label) {
          var bpx = 0.7 * fs,
            bpy = 0.4 * fs;
          var _bx = _p4.box ? _p4.box.slice() : [_p4.rect[0] * W - bpx, _p4.rect[1] * H - bpy, _p4.rect[2] * W + 2 * bpx, _p4.rect[3] * H + 2 * bpy];
          var _iterator16 = _createForOfIteratorHelper(photoFlat),
            _step16;
          try {
            for (_iterator16.s(); !(_step16 = _iterator16.n()).done;) {
              var _ph2 = _step16.value;
              if (_ph2.owner === _p4) {
                var _ref17 = [Math.min(_bx[0], _ph2[0] - 0.4 * fs), Math.max(_bx[0] + _bx[2], _ph2[0] + _ph2[2] + 0.4 * fs)],
                  x0 = _ref17[0],
                  x1 = _ref17[1];
                _bx = [x0, _bx[1], x1 - x0, _ph2[1] + _ph2[3] + 0.4 * fs - _bx[1]];
                _d5.dataset.photo = "1";
                _ph2.taken = true;
              }
            }
          } catch (err) {
            _iterator16.e(err);
          } finally {
            _iterator16.f();
          }
          var _iterator17 = _createForOfIteratorHelper(cardOf),
            _step17;
          try {
            for (_iterator17.s(); !(_step17 = _iterator17.n()).done;) {
              var _step17$value = _slicedToArray(_step17.value, 2),
                _c = _step17$value[0],
                owner = _step17$value[1];
              if (owner !== _p4) continue;
              var cb = [_c.rect[0] * W - 0.9 * fs, _c.rect[1] * H - 0.55 * fs, _c.rect[2] * W + 1.8 * fs, _c.rect[3] * H + 1.1 * fs];
              var _ref18 = [Math.min(_bx[0], cb[0] - 0.5 * fs), Math.max(_bx[0] + _bx[2], cb[0] + cb[2] + 0.5 * fs)],
                _x = _ref18[0],
                _x2 = _ref18[1];
              _bx = [_x, _bx[1], _x2 - _x, cb[1] + cb[3] + 0.5 * fs - _bx[1]];
              _d5.dataset.photo = "1";
              _c.cardBox = cb;
            }
          } catch (err) {
            _iterator17.e(err);
          } finally {
            _iterator17.f();
          }
          _bx[0] = Math.max(0.3 * pad, _bx[0]);
          if (_bx[0] + _bx[2] > colW - 0.3 * pad) _bx[2] = colW - 0.3 * pad - _bx[0];
          var ownB = isOwn(_p4);
          if (ownB && margins.left != null) _bx[0] = Math.max(0.3 * pad, colW - margins.left - _bx[2]);else if (!ownB && margins.left != null) _bx[0] = margins.left;
          _bx = holdBox(chatId + "|" + _p4.ar, _bx, colW);
          _d5.innerHTML = "<div style=\"min-width:0;max-width:100%\">".concat(_d5.innerHTML, "</div>");
          Object.assign(_d5.style, {
            width: "".concat(_bx[2], "px"),
            height: "".concat(_bx[3], "px"),
            maxWidth: "none",
            overflow: "hidden",
            display: "flex",
            alignItems: _d5.dataset.photo ? "flex-start" : "center",
            justifyContent: "flex-start",
            padding: "".concat((_d5.dataset.photo ? 1.2 : 0.3) * bpy, "px ").concat(0.8 * bpx, "px")
          });
          if (_p4.pending) {
            _d5.dataset.pending = "1";
            _d5.style.direction = "ltr";
            _d5.style.opacity = "0.75";
          }
          fitList.push(_d5);
          left = x + _bx[0];
          top = panelTop + _bx[1];
          if (!_p4.boxed) {
            var _own = ownB;
            var _ref15 = [_bx[2], _bx[3]],
              _w5 = _ref15[0],
              h = _ref15[1];
            var _r4 = Math.min(0.45 * fs, h / 2, _w5 / 2);
            var _ref16 = [0.6 * fs, Math.min(0.8 * fs, h - _r4)],
              tw = _ref16[0],
              th2 = _ref16[1];
            var sw2 = _p4.edge ? Math.max(1.5, 0.1 * fs) : 0;
            var path = _own ? "M".concat(_r4, ",0 H").concat(_w5 - _r4, " Q").concat(_w5, ",0 ").concat(_w5, ",").concat(_r4, " V").concat(h - th2, " L").concat(_w5 + tw, ",").concat(h, " H").concat(_r4, " Q0,").concat(h, " 0,").concat(h - _r4, " V").concat(_r4, " Q0,0 ").concat(_r4, ",0 Z") : "M".concat(_r4, ",0 H").concat(_w5 - _r4, " Q").concat(_w5, ",0 ").concat(_w5, ",").concat(_r4, " V").concat(h - _r4, " Q").concat(_w5, ",").concat(h, " ").concat(_w5 - _r4, ",").concat(h, " H").concat(-tw, " L0,").concat(h - th2, " V").concat(_r4, " Q0,0 ").concat(_r4, ",0 Z");
            var shape = document.createElement("div");
            var _m2 = tw + Math.max(1.5, 0.1 * fs) + 1;
            Object.assign(shape.style, {
              position: "absolute",
              width: "".concat(_w5 + 2 * _m2, "px"),
              height: "".concat(h + 2 * _m2, "px"),
              pointerEvents: "none"
            });
            shape.innerHTML = "<svg width=\"".concat(_w5 + 2 * _m2, "\" height=\"").concat(h + 2 * _m2, "\" style=\"display:block;overflow:visible\">") + "<path transform=\"translate(".concat(_m2, ",").concat(_m2, ")\" d=\"").concat(path, "\" style=\"fill:").concat(_p4.bg || "#f8f9fb", ";stroke:").concat(_p4.edge || "none", ";stroke-width:").concat(sw2, "px;stroke-linejoin:round\"/>") + "</svg>";
            panel.insertBefore(shape, _d5);
            put(shape, left - _m2, top - _m2);
            Object.assign(_d5.style, {
              background: "transparent",
              border: "none",
              boxShadow: "none",
              borderRadius: "0"
            });
          }
        }
        put(_d5, left, top);
        if (_d5._send) put(_d5._send, left + _d5.offsetWidth + 0.3 * fs, top + _d5.offsetHeight / 2 - 0.65 * fs);
        below = top + _d5.offsetHeight;
      }
    } catch (err) {
      _iterator10.e(err);
    } finally {
      _iterator10.f();
    }
    var _iterator11 = _createForOfIteratorHelper(cardOf),
      _step11;
    try {
      var _loop5 = function _loop5() {
        var _step11$value = _slicedToArray(_step11.value, 1),
          c = _step11$value[0];
        if (!c.cardBox) return 1;
        var cb = holdBox(chatId + "|card|" + c.ar, c.cardBox, colW);
        var card = document.createElement("div");
        Object.assign(card.style, {
          position: "absolute",
          boxSizing: "border-box",
          width: "".concat(cb[2], "px"),
          height: "".concat(cb[3], "px"),
          display: "flex",
          alignItems: "center",
          padding: "0 ".concat(0.7 * fs, "px"),
          direction: "ltr",
          borderRadius: "".concat(0.3 * fs, "px"),
          background: "rgba(0,0,0,0.045)",
          border: "1px solid rgba(0,0,0,0.07)",
          fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
          fontWeight: "700",
          fontSize: "".concat(0.95 * fs, "px"),
          color: "#2b2d34",
          whiteSpace: "nowrap",
          overflow: "hidden"
        });
        var ic = (P.stickers || []).find(function (st) {
          var iy = st.uv[1] * qh,
            ih = st.uv[3] * qh;
          return iy < cb[1] + cb[3] && cb[1] < iy + ih && st.uv[0] * qw < c.rect[0] * W;
        });
        var iz = cb[3] * 0.72;
        var ik = chatId + "|" + c.ar;
        if (ic) PHONE_CARD_ICON[ik] = ic.png;
        var icPng = PHONE_CARD_ICON[ik];
        card.innerHTML = (icPng ? "<img src=\"".concat(icPng, "\" style=\"width:").concat(iz, "px;height:").concat(iz, "px;object-fit:contain;flex:none;margin-right:").concat(0.5 * fs, "px\">") : "") + "<span>".concat(esc(c.ar), "</span>");
        panel.appendChild(card);
        put(card, x + cb[0], panelTop + cb[1]);
      };
      for (_iterator11.s(); !(_step11 = _iterator11.n()).done;) {
        if (_loop5()) continue;
      }
    } catch (err) {
      _iterator11.e(err);
    } finally {
      _iterator11.f();
    }
    if (Q) {
      var otherBgP = (P.pieces.find(function (p) {
        return !p.title && !p.label && !isOwn(p);
      }) || {}).bg || P.screen_bg || "#f4f4f6";
      var _iterator12 = _createForOfIteratorHelper(photoFlat),
        _step12;
      try {
        for (_iterator12.s(); !(_step12 = _iterator12.n()).done;) {
          var _ph = _step12.value;
          if (_ph.taken) continue;
          var m = 0.45 * fs;
          var _kept = holdBox(nearKey(chatId + "|photo", _ph, colW), _ph.slice(0, 4), colW);
          var _kept2 = _slicedToArray(_kept, 4);
          _ph[0] = _kept2[0];
          _ph[1] = _kept2[1];
          _ph[2] = _kept2[2];
          _ph[3] = _kept2[3];
          var bub = document.createElement("div");
          Object.assign(bub.style, {
            position: "absolute",
            boxSizing: "border-box",
            width: "".concat(_ph[2] + 2 * m, "px"),
            height: "".concat(_ph[3] + 2 * m, "px"),
            borderRadius: "".concat(0.45 * fs, "px"),
            background: otherBgP
          });
          panel.insertBefore(bub, panel.firstChild.nextSibling);
          put(bub, x + _ph[0] - m, panelTop + _ph[1] - m);
        }
      } catch (err) {
        _iterator12.e(err);
      } finally {
        _iterator12.f();
      }
    }
    if (Q && !P.list) {
      var ks = PHONE_STK[chatId];
      if (P.stickers && P.stickers.length) PHONE_STK[chatId] = {
        list: P.stickers,
        at: Date.now()
      };else if (ks && Date.now() - ks.at < 1500) P = Object.assign({}, P, {
        stickers: ks.list
      });
    }
    if (Q && !P.list && P.stickers && P.stickers.length) {
      var otherBg = (P.pieces.find(function (p) {
        return !p.title && !p.label && !isOwn(p);
      }) || {}).bg || P.screen_bg || "#f4f4f6";
      var _iterator13 = _createForOfIteratorHelper(P.stickers),
        _step13;
      try {
        var _loop4 = function _loop4() {
          var st = _step13.value;
          var u = st.uv;
          var sy1 = u[1] * qh,
            sy2 = (u[1] + u[3]) * qh;
          if (pieces.some(function (p) {
            return !p.title && p.rect[1] * H < sy2 && sy1 < (p.rect[1] + p.rect[3]) * H;
          })) return 1;
          var ub = [u[0] * qw, u[1] * qh, u[2] * qw, u[3] * qh];
          var _holdBox = holdBox(nearKey(chatId + "|sticker", ub, colW), ub, colW),
            _holdBox2 = _slicedToArray(_holdBox, 4),
            sx0 = _holdBox2[0],
            sy0 = _holdBox2[1],
            sw0 = _holdBox2[2],
            sh0 = _holdBox2[3];
          var padS = 0.45 * fs;
          var bub = document.createElement("div");
          Object.assign(bub.style, {
            position: "absolute",
            boxSizing: "border-box",
            width: "".concat(sw0 + 2 * padS, "px"),
            height: "".concat(sh0 + 2 * padS, "px"),
            borderRadius: "".concat(0.45 * fs, "px"),
            background: otherBg,
            display: "flex",
            alignItems: "center",
            justifyContent: "center"
          });
          bub.innerHTML = "<img src=\"".concat(st.png, "\" style=\"width:").concat(sw0, "px;height:").concat(sh0, "px;object-fit:contain\">");
          panel.appendChild(bub);
          put(bub, x + sx0 - padS, panelTop + sy0 - padS);
        };
        for (_iterator13.s(); !(_step13 = _iterator13.n()).done;) {
          if (_loop4()) continue;
        }
      } catch (err) {
        _iterator13.e(err);
      } finally {
        _iterator13.f();
      }
    }
    if (fitList.length) {
      var fits = function fits(d, z) {
        d.style.fontSize = "".concat(z, "px");
        return d.scrollHeight <= d.clientHeight + 1 && d.scrollWidth <= d.clientWidth + 1;
      };
      var full = fs * 1.15,
        floor = 0.75 * full;
      var size = PHONE_SIZE[chatId] || full;
      var measured = fitList.filter(function (d) {
        return !d.dataset.photo && !d.dataset.pending;
      });
      if (size < full) {
        var up = Math.min(full, size * 1.12);
        if (measured.every(function (d) {
          return fits(d, up);
        })) size = up;
      }
      var own = new Map();
      var _iterator14 = _createForOfIteratorHelper(measured),
        _step14;
      try {
        for (_iterator14.s(); !(_step14 = _iterator14.n()).done;) {
          var d = _step14.value;
          if (fits(d, size)) continue;
          var lo = fs * 0.4,
            hi = size;
          for (var _i8 = 0; _i8 < 9; _i8++) {
            var mid = (lo + hi) / 2;
            if (fits(d, mid)) lo = mid;else hi = mid;
          }
          if (lo >= floor) size = lo;else own.set(d, lo);
        }
      } catch (err) {
        _iterator14.e(err);
      } finally {
        _iterator14.f();
      }
      PHONE_SIZE[chatId] = size;
      var _iterator15 = _createForOfIteratorHelper(fitList),
        _step15;
      try {
        for (_iterator15.s(); !(_step15 = _iterator15.n()).done;) {
          var _d2 = _step15.value;
          _d2.style.fontSize = "".concat(own.has(_d2) && own.get(_d2) < size ? own.get(_d2) : size, "px");
        }
      } catch (err) {
        _iterator15.e(err);
      } finally {
        _iterator15.f();
      }
    }
    var over = (below - panelTop + pad) / th;
    if (over > 1.02 && (fit || 1) > 0.55) {
      var next = (fit || 1) * Math.max(0.55, Math.min(0.95, 1 / Math.sqrt(over)));
      PHONE_FIT[chatKey] = next;
      return renderPhone(root, P, next, true);
    }
  }
  var INK = {};
  function inkFit(text, family, weight, px, lo, hi) {
    var key = "".concat(weight, " ").concat(family, "|").concat(text);
    var k = INK[key];
    if (!k) {
      try {
        var cx = (inkFit.c = inkFit.c || document.createElement("canvas")).getContext("2d");
        cx.font = "".concat(weight, " 100px ").concat(family);
        var m = cx.measureText(text || "");
        var tall = (m.actualBoundingBoxAscent || 0) + (m.actualBoundingBoxDescent || 0);
        k = tall > 10 ? tall / 100 : 0.75;
      } catch (e) {
        k = 0.75;
      }
      if (!document.fonts || document.fonts.status === "loaded") INK[key] = k;
    }
    return Math.max(lo, Math.min(hi, px / k));
  }
  function renderButtons(root, L, opts) {
    renderScreen(root, L && L.buttons && L.buttons.length ? L : null, [], opts);
  }
  var CARD_SEEN = new Map();
  function renderScreen(root, L, reasonSegs, opts) {
    root.innerHTML = "";
    if (!L) return;
    var nth = {};
    var sk = function sk(kind, it, i) {
      var id = "".concat(L.id, "|").concat(kind, "|").concat(it.en || "#" + i);
      nth[id] = (nth[id] || 0) + 1;
      return "".concat(id, "|").concat(nth[id]);
    };
    var _loop6 = function _loop6() {
      var kind = _arr3[_i9];
      (L[kind] || []).forEach(function (it, i) {
        if (it.rect) it.rect = steady(sk(kind, it, i), it.rect);
      });
    };
    for (var _i9 = 0, _arr3 = ["labels", "menu", "cards"]; _i9 < _arr3.length; _i9++) {
      _loop6();
    }
    (L.buttons || []).forEach(function (b, i) {
      if (b.text_rect) b.text_rect = steady(sk("button-text", b, i), b.text_rect);
      if (b.icon_rect) b.icon_rect = steady(sk("button-icon", b, i), b.icon_rect);
    });
    if (L.title) L.title = steady("".concat(L.id, "|title"), L.title);
    var W = root.clientWidth;
    var H = root.clientHeight;
    var shadow = function shadow(fs) {
      return "0 ".concat((fs * 0.05).toFixed(1), "px ").concat((fs * 0.08).toFixed(1), "px rgba(0,0,0,0.8)");
    };
    var outlined = function outlined(fs) {
      var d = Math.max(1, fs * 0.06).toFixed(1);
      return [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]].map(function (p) {
        return "".concat(p[0] * d, "px ").concat(p[1] * d, "px 0 #000");
      }).join(", ");
    };
    var mk = function mk(css, html) {
      var d = document.createElement("div");
      Object.assign(d.style, {
        position: "absolute",
        whiteSpace: "nowrap",
        direction: dir(),
        lineHeight: "1.15"
      }, css);
      d.innerHTML = html;
      root.appendChild(d);
      return d;
    };
    var solidBg = function solidBg(css, fallback) {
      return !css ? fallback : css.replace(/rgba\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*\)/g, function (_, r, g, b, a) {
        return "rgba(".concat(r, ", ").concat(g, ", ").concat(b, ", ").concat(Math.max(0.97, +a), ")");
      });
    };
    var cardWaits = function cardWaits(c) {
      if (!c.text_en || c.text_ar) return false;
      var k = "".concat(c.title_en, "\x01").concat(c.text_en),
        now = Date.now();
      var _iterator18 = _createForOfIteratorHelper(CARD_SEEN),
        _step18;
      try {
        for (_iterator18.s(); !(_step18 = _iterator18.n()).done;) {
          var _step18$value = _slicedToArray(_step18.value, 2),
            key = _step18$value[0],
            at = _step18$value[1];
          if (now - at > 60000) CARD_SEEN.delete(key);
        }
      } catch (err) {
        _iterator18.e(err);
      } finally {
        _iterator18.f();
      }
      if (!CARD_SEEN.has(k)) CARD_SEEN.set(k, now);
      return now - CARD_SEEN.get(k) < 2500;
    };
    var cardInPlace = function cardInPlace(card, c) {
      return Object.assign(card.style, {
        left: "".concat(c.rect.x * W, "px"),
        top: "".concat(c.rect.y * H, "px"),
        bottom: "auto",
        minHeight: "".concat(c.rect.h * H, "px"),
        background: solidBg(c.bg, "rgba(18, 17, 32, 0.97)"),
        backdropFilter: "blur(14px)",
        webkitBackdropFilter: "blur(14px)"
      });
    };
    var twinCard = function twinCard(c) {
      if (!(c.title_ar && !c.title_fixed) && !c.text_ar && !c.head_ar && !(c.title_ar && !c.text_en && !c.head_en)) return;
      if (cardWaits(c)) return;
      var gap = Math.max(2, H * 0.004);
      var th = c.title_h * H,
        xh = (c.text_h || c.title_h) * H,
        hh = (c.head_h || c.text_h || c.title_h) * H;
      var rh = (c.rows_h || c.head_h || c.text_h || c.title_h) * H;
      var pad = H * 0.0185;
      var font = "\"".concat(opts.text_font, "\", ").concat(fonts()),
        titleFont = "\"".concat(opts.title_font || opts.text_font, "\", ").concat(fonts());
      var card = mk({
        left: "".concat(c.rect.x * W, "px"),
        top: "".concat((c.rect.y + c.rect.h) * H + gap, "px"),
        width: "".concat(c.rect.w * W, "px"),
        minHeight: "".concat(c.rect.h * H, "px"),
        boxSizing: "border-box",
        padding: "".concat(pad * 0.6, "px ").concat(pad, "px ").concat(pad * 0.7, "px"),
        background: c.bg || "rgba(18, 17, 32, 0.85)",
        borderTop: c.border ? "".concat(Math.max(2, (c.border_h || 0.003) * H).toFixed(1), "px solid ").concat(c.border) : "none",
        whiteSpace: "normal",
        color: "#ffffff",
        textAlign: rtl() ? "right" : "left",
        fontFamily: font,
        lineHeight: "1.35"
      }, "");
      var el = function el(css, text) {
        var d = document.createElement("div");
        Object.assign(d.style, {
          unicodeBidi: bidi(text)
        }, rtlLine(text) ? {
          direction: "rtl"
        } : {}, css);
        if (text != null) d.textContent = text;
        return d;
      };
      var img = function img(src, w, h) {
        var i = document.createElement("img");
        i.src = src;
        Object.assign(i.style, {
          width: w ? "".concat(w, "px") : "auto",
          height: "".concat(h, "px"),
          objectFit: "contain",
          flex: "none",
          display: "block"
        });
        return i;
      };
      if (c.head_en) {
        card.appendChild(el({
          margin: "".concat(-pad * 0.6, "px ").concat(-pad, "px ").concat(pad * 0.45, "px"),
          padding: "".concat(pad * 0.45, "px ").concat(pad, "px"),
          background: c.head_bg || "transparent",
          fontFamily: titleFont,
          fontWeight: "700",
          fontSize: "".concat(hh * 1.3, "px"),
          lineHeight: "1.2"
        }, c.head_ar || c.head_en));
      }
      var head = el({
        display: "flex",
        alignItems: "center",
        gap: "".concat(xh * 0.5, "px"),
        margin: "".concat(xh * 0.2, "px 0 ").concat(xh * 0.35, "px")
      });
      if (c.pic) head.appendChild(img(c.pic, th * 1.75, th * 1.75));
      head.appendChild(el({
        fontFamily: titleFont,
        fontWeight: "700",
        fontSize: "".concat(th * 1.3, "px"),
        lineHeight: "1.2"
      }, c.title_ar || c.title_en));
      card.appendChild(head);
      var subLine = function subLine(s) {
        var sh = (s.h || c.text_h || c.title_h) * H;
        var line = el({
          display: "flex",
          alignItems: "center",
          gap: "".concat(sh * (s.after ? 0.9 : 0.5), "px"),
          margin: s.after ? "".concat(sh * 0.4, "px ").concat(sh * 0.3, "px") : "".concat(sh * 0.15, "px 0")
        });
        if (s.icon) line.appendChild(img(s.icon, 0, sh * (s.after ? 1.5 : 1.3)));
        line.appendChild(el({
          fontSize: "".concat(sh * (s.caps ? 1.15 : 1.25), "px"),
          fontWeight: s.caps ? "700" : "500"
        }, s.ar || s.en));
        card.appendChild(line);
      };
      var _iterator19 = _createForOfIteratorHelper(c.sub || []),
        _step19;
      try {
        for (_iterator19.s(); !(_step19 = _iterator19.n()).done;) {
          var s = _step19.value;
          if (!s.after) subLine(s);
        }
      } catch (err) {
        _iterator19.e(err);
      } finally {
        _iterator19.f();
      }
      if (c.text_en) card.appendChild(el({
        fontSize: "".concat(xh * 1.25, "px"),
        lineHeight: "1.45",
        margin: "".concat(xh * 0.25, "px 0")
      }, c.text_ar || c.text_en));
      var _iterator20 = _createForOfIteratorHelper(c.sub || []),
        _step20;
      try {
        for (_iterator20.s(); !(_step20 = _iterator20.n()).done;) {
          var _s = _step20.value;
          if (_s.after) subLine(_s);
        }
      } catch (err) {
        _iterator20.e(err);
      } finally {
        _iterator20.f();
      }
      (c.rows || []).forEach(function (r, i) {
        var row = el({
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: "".concat(rh, "px"),
          padding: "".concat(rh * 0.3, "px 0"),
          borderTop: i ? "1px solid rgba(255, 255, 255, 0.12)" : "none",
          marginTop: i ? "0" : "".concat(rh * 0.4, "px")
        });
        row.appendChild(el({
          fontFamily: titleFont,
          fontWeight: "700",
          fontSize: "".concat(rh * 1.25, "px")
        }, r.ar || r.en));
        if ((r.value_icons || []).length) {
          var icons = el({
            display: "flex",
            alignItems: "center",
            gap: "".concat(rh * 0.45, "px"),
            direction: "ltr"
          });
          var _iterator21 = _createForOfIteratorHelper(r.value_icons),
            _step21;
          try {
            for (_iterator21.s(); !(_step21 = _iterator21.n()).done;) {
              var src = _step21.value;
              icons.appendChild(img(src, 0, rh * (r.value_cut ? 0.95 : 1.3)));
            }
          } catch (err) {
            _iterator21.e(err);
          } finally {
            _iterator21.f();
          }
          row.appendChild(icons);
        } else if (r.value_en) row.appendChild(el({
          fontFamily: titleFont,
          fontWeight: "700",
          fontSize: "".concat(rh * 1.25, "px"),
          color: r.value_fg || "#ffffff",
          direction: "ltr"
        }, r.value_ar || r.value_en));
        card.appendChild(row);
      });
      if (c.in_place) {
        cardInPlace(card, c);
        return;
      }
      var cw = c.rect.w * W,
        ch = card.offsetHeight,
        gx = c.rect.x * W,
        gy = c.rect.y * H,
        gb = (c.rect.y + c.rect.h) * H;
      var avoid = [];
      var bs = (L.buttons || []).filter(function (b) {
        return b.text_rect;
      });
      if (bs.length) {
        var x0 = Math.min.apply(null, bs.map(function (b) {
          return b.text_rect.x - b.text_rect.w * 1.4 - 0.03;
        }));
        var y0 = Math.min.apply(null, bs.map(function (b) {
            return b.text_rect.y;
          })),
          y1 = Math.max.apply(null, bs.map(function (b) {
            return b.text_rect.y + b.text_rect.h;
          }));
        avoid.push({
          x: x0 * W,
          y: y0 * H - gap,
          w: W,
          h: (y1 - y0) * H + 2 * gap
        });
      }
      var _iterator22 = _createForOfIteratorHelper(L.labels || []),
        _step22;
      try {
        for (_iterator22.s(); !(_step22 = _iterator22.n()).done;) {
          var lb = _step22.value;
          avoid.push({
            x: lb.rect.x * W,
            y: lb.rect.y * H,
            w: lb.rect.w * W,
            h: lb.rect.h * H
          });
        }
      } catch (err) {
        _iterator22.e(err);
      } finally {
        _iterator22.f();
      }
      var _iterator23 = _createForOfIteratorHelper(L.menu || []),
        _step23;
      try {
        for (_iterator23.s(); !(_step23 = _iterator23.n()).done;) {
          var m = _step23.value;
          if (m.rect.x < 0.3) avoid.push({
            x: 0,
            y: m.rect.y * H,
            w: 0.285 * W,
            h: m.rect.h * H
          });
        }
      } catch (err) {
        _iterator23.e(err);
      } finally {
        _iterator23.f();
      }
      var free = function free(x, y) {
        return x >= 0 && y >= 0 && x + cw <= W && y + ch <= H && !avoid.some(function (a) {
          return x < a.x + a.w && a.x < x + cw && y < a.y + a.h && a.y < y + ch;
        });
      };
      var spots = [[gx, gb + gap], [gx, gy - gap - ch], [gx - gap - cw, gy]];
      var left = c.twin_right > 0 ? c.twin_right * W - cw : -1;
      var spot = left >= 0 && gy + ch <= H ? [left, gy] : spots.find(function (p) {
        return free(p[0], p[1]);
      });
      var above = function above(y) {
        card.style.top = "auto";
        card.style.bottom = "".concat(H - (gy - gap), "px");
      };
      if (spot) {
        card.style.left = "".concat(spot[0], "px");
        if (spot === spots[1]) above();else card.style.top = "".concat(spot[1], "px");
      } else if (gb + gap + ch > H && gy - gap - ch >= 0) {
        above();
      }
    };
    var _iterator24 = _createForOfIteratorHelper(L.labels || []),
      _step24;
    try {
      var _loop9 = function _loop9() {
        var lb = _step24.value;
        var h = lb.rect.h * H;
        var tab = mk(_objectSpread(_objectSpread({
          left: "".concat(lb.rect.x * W, "px"),
          top: "".concat(lb.rect.y * H, "px"),
          width: "".concat(lb.rect.w * W, "px"),
          height: "".concat(h, "px"),
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          background: lb.bg,
          color: lb.fg
        }, famOf(opts.text_font)), {}, {
          fontWeight: "500",
          fontSize: "".concat(h * 0.55, "px"),
          lineHeight: "1",
          whiteSpace: "nowrap",
          overflow: "hidden"
        }), "<span>".concat(esc(lb.ar), "</span>"));
        var name = tab && tab.firstChild;
        var room = lb.rect.w * W * 0.92;
        var fit = function fit() {
          if (!name || !name.isConnected) return;
          tab.style.fontSize = "".concat(h * 0.55, "px");
          if (name.offsetWidth > room) tab.style.fontSize = "".concat(h * 0.55 * (room / name.offsetWidth), "px");
        };
        fit();
        if (document.fonts && document.fonts.ready) document.fonts.ready.then(fit);
        setTimeout(fit, 400);
      };
      for (_iterator24.s(); !(_step24 = _iterator24.n()).done;) {
        _loop9();
      }
    } catch (err) {
      _iterator24.e(err);
    } finally {
      _iterator24.f();
    }
    var _iterator25 = _createForOfIteratorHelper(L.menu || []),
      _step25;
    try {
      for (_iterator25.s(); !(_step25 = _iterator25.n()).done;) {
        var m = _step25.value;
        if (!m.ar) continue;
        var _lh = m.line_h * H;
        if (m.align || m.font || m.size || m.weight || m.shadow || m.outline || m.wrap) {
          var fs = _lh * (m.size || 1.2);
          var font = m.font === "title" ? opts.title_font : m.font || opts.text_font;
          var wrap = m.wrap ? m.wrap === "yes" : !m.item;
          var align = m.align || (m.right ? "right" : "left");
          mk(_objectSpread(_objectSpread({
            left: "".concat(m.rect.x * W, "px"),
            top: "".concat(m.rect.y * H, "px"),
            width: "".concat(m.rect.w * W, "px"),
            minHeight: "".concat(m.rect.h * H, "px"),
            boxSizing: "border-box",
            padding: m.bg && m.bg !== "transparent" ? "0 ".concat(_lh * 0.4, "px") : "0",
            display: "flex",
            alignItems: "center",
            justifyContent: align === "center" ? "center" : align === "right" === rtl() ? "flex-start" : "flex-end",
            textAlign: align,
            whiteSpace: wrap ? "normal" : "nowrap",
            background: m.bg || "transparent",
            color: m.fg || "#ffffff"
          }, famOf(font)), {}, {
            fontWeight: String(m.weight || 500),
            fontSize: "".concat(fs, "px"),
            lineHeight: "1.35",
            textShadow: m.shadow ? shadow(fs) : "",
            WebkitTextStroke: m.outline ? "".concat((fs * 0.06).toFixed(1), "px ").concat(m.outline) : "",
            paintOrder: m.outline ? "stroke fill" : ""
          }), "<span>".concat(m.name ? "<span style=\"color:".concat(esc(m.name_fg || "inherit"), "\">").concat(esc(m.name), ":</span> ") : "").concat(withIcons(m.ar, m.icons), "</span>"));
          if (m.patch) {
            Object.assign(root.lastChild.style, {
              background: "url(\"".concat(m.patch, "\") 0 0 / 100% 100% no-repeat"),
              padding: "0"
            });
          } else if (m.soft) {
            var d = root.lastChild,
              F = _lh * 0.6;
            var fade = "linear-gradient(to right, transparent 0, #000 ".concat(F, "px), linear-gradient(to bottom, transparent 0, #000 ").concat(F, "px, #000 calc(100% - ").concat(F, "px), transparent 100%)");
            Object.assign(d.style, {
              left: "".concat(m.rect.x * W - F, "px"),
              top: "".concat(m.rect.y * H - F, "px"),
              width: "".concat(m.rect.w * W + F, "px"),
              minHeight: "".concat(m.rect.h * H + 2 * F, "px"),
              paddingLeft: "".concat(F, "px"),
              webkitMaskImage: fade,
              maskImage: fade,
              webkitMaskComposite: "source-in",
              maskComposite: "intersect"
            });
          }
          continue;
        }
        mk(_objectSpread(_objectSpread({
          right: m.right ? "".concat(W - (m.rect.x + m.rect.w) * W, "px") : "",
          left: m.right ? "" : "".concat(m.rect.x * W, "px"),
          top: "".concat(m.rect.y * H, "px"),
          minWidth: "".concat(m.rect.w * W, "px"),
          minHeight: "".concat(m.rect.h * H, "px"),
          maxWidth: m.item ? "none" : (m.lines || 1) > 1 ? "".concat(m.rect.w * W, "px") : "".concat(Math.max(m.rect.w * W, (m.right ? m.rect.x + m.rect.w - 0.39 : 0.845 - m.rect.x) * W), "px"),
          boxSizing: "border-box",
          padding: "0 ".concat(_lh * 0.5, "px"),
          display: "flex",
          alignItems: "center",
          justifyContent: m.right === rtl() ? "flex-start" : "flex-end",
          textAlign: m.right ? "right" : "left",
          whiteSpace: m.item ? "nowrap" : "normal",
          background: m.bg,
          color: m.fg
        }, famOf(opts.text_font)), {}, {
          fontWeight: "500",
          fontSize: "".concat(_lh * 1.2, "px"),
          lineHeight: "1.35"
        }), "<span>".concat(withIcons(m.ar, m.icons), "</span>"));
      }
    } catch (err) {
      _iterator25.e(err);
    } finally {
      _iterator25.f();
    }
    var _iterator26 = _createForOfIteratorHelper(L.cards || []),
      _step26;
    try {
      for (_iterator26.s(); !(_step26 = _iterator26.n()).done;) {
        var c = _step26.value;
        if (c.twin) {
          twinCard(c);
          continue;
        }
        if (!c.title_ar && !c.text_ar) continue;
        if (cardWaits(c)) continue;
        var _th = c.title_h * H,
          xh = (c.text_h || c.title_h) * H;
        var pad = xh * 0.7;
        var card = mk(_objectSpread({
          left: "".concat(c.rect.x * W, "px"),
          top: "".concat((c.rect.y + c.rect.h) * H + xh * 0.5, "px"),
          width: "".concat(c.rect.w * W, "px"),
          boxSizing: "border-box",
          padding: "".concat(pad * 0.8, "px ").concat(pad, "px ").concat(pad, "px"),
          background: c.bg || "rgba(14, 16, 30, 0.8)",
          borderTop: "".concat(Math.max(2, (c.border_h || 0.004) * H).toFixed(1), "px solid ").concat(c.border || "#fd87b0"),
          whiteSpace: "normal",
          color: "#ffffff",
          textAlign: rtl() ? "right" : "left"
        }, famOf(opts.text_font)), "");
        var head = document.createElement("div");
        Object.assign(head.style, {
          display: "flex",
          alignItems: "center",
          gap: "".concat(xh * 0.5, "px"),
          marginBottom: "".concat(xh * 0.25, "px")
        });
        if (c.pic) {
          var _img = document.createElement("img");
          _img.src = c.pic;
          Object.assign(_img.style, {
            width: "".concat(_th * 1.9, "px"),
            height: "".concat(_th * 1.9, "px"),
            objectFit: "cover",
            flex: "none",
            display: "block"
          });
          head.appendChild(_img);
        }
        var name = document.createElement("span");
        Object.assign(name.style, {
          fontWeight: "700",
          fontSize: "".concat(_th * 1.25, "px"),
          lineHeight: "1.2",
          unicodeBidi: "plaintext"
        });
        name.textContent = c.title_ar || c.title_en;
        head.appendChild(name);
        card.appendChild(head);
        if (c.text_ar) {
          var text = document.createElement("div");
          Object.assign(text.style, {
            fontSize: "".concat(xh * 1.2, "px"),
            lineHeight: "1.45",
            unicodeBidi: bidi(c.text_ar),
            direction: lineDir(c.text_ar)
          });
          text.textContent = c.text_ar;
          card.appendChild(text);
        }
        if (c.in_place) cardInPlace(card, c);
      }
    } catch (err) {
      _iterator26.e(err);
    } finally {
      _iterator26.f();
    }
    if (L.player && L.player.ar.length) {
      var p = L.player;
      var lh = p.line_h * H;
      mk({
        right: "".concat(W - p.rect.x * W + lh * 0.8, "px"),
        top: "".concat(p.rect.y * H - lh * 0.25, "px"),
        textAlign: "right",
        fontFamily: "\"Noto Sans Arabic\", ".concat(fonts()),
        fontStretch: "62.5%",
        fontWeight: "300",
        fontSize: "".concat(lh * 1.25, "px"),
        lineHeight: "".concat(p.pitch * H, "px"),
        color: "#ffffff",
        textShadow: "".concat((lh * 0.1).toFixed(1), "px ").concat((lh * 0.1).toFixed(1), "px ").concat((lh * 0.08).toFixed(1), "px rgba(0,0,0,0.95)")
      }, p.ar.map(esc).join("<br>"));
    }
    var th = L.title.h * H;
    var tfs = th * 1.3;
    if (L.title_ar) mk(_objectSpread(_objectSpread({
      left: "".concat((L.title.x + L.title.w / 2) * W, "px"),
      top: "".concat(L.title.y * H - th * 0.1, "px"),
      transform: "translate(-50%, -100%)"
    }, famOf(opts.title_font)), {}, {
      fontWeight: "700",
      fontSize: "".concat(tfs, "px"),
      color: L.title_color,
      textShadow: shadow(tfs)
    }), esc(L.title_ar));
    var plainReason = (reasonSegs || []).map(function (s) {
      return s[0];
    }).join("").trim();
    if (L.reason && plainReason) {
      var rh = (L.reason_line_h || L.reason.h) * H;
      var rfs = rh * 1.35;
      mk(_objectSpread(_objectSpread({
        left: "".concat((L.reason.x + L.reason.w / 2) * W, "px"),
        top: "".concat((L.reason.y + L.reason.h) * H + rh * 0.35, "px"),
        transform: "translateX(-50%)",
        width: "max-content",
        maxWidth: "".concat(Math.min(Math.max(L.reason.w * 1.1, 0.25) * W, W * 0.9), "px"),
        whiteSpace: "normal",
        textAlign: "center",
        lineHeight: "1.4"
      }, famOf(opts.text_font)), {}, {
        fontWeight: "500",
        fontSize: "".concat(rfs, "px"),
        color: "#ffffff",
        textShadow: shadow(rfs)
      }), segHtml(reasonSegs));
    }
    var inPlace = L.buttons && L.buttons.length && L.buttons.every(function (b) {
      return b.bg && b.cover && b.text_rect;
    });
    if (inPlace) {
      var rows = [];
      var _iterator27 = _createForOfIteratorHelper(L.buttons.filter(function (b) {
          return b.ar;
        }).sort(function (a, b) {
          return b.cover.x + b.cover.w - (a.cover.x + a.cover.w);
        })),
        _step27;
      try {
        var _loop8 = function _loop8() {
          var b = _step27.value;
          var midY = (b.text_rect.y + b.text_rect.h / 2) * H,
            capH = b.text_rect.h * H;
          var row = rows.find(function (r) {
            return Math.abs(r.y - midY) < capH * 0.8;
          });
          if (!row) rows.push(row = {
            y: midY,
            list: []
          });
          row.list.push(b);
        };
        for (_iterator27.s(); !(_step27 = _iterator27.n()).done;) {
          _loop8();
        }
      } catch (err) {
        _iterator27.e(err);
      } finally {
        _iterator27.f();
      }
      var paint = function paint(c, bg, capH, soft, patch) {
        return patch ? mk({
          left: "".concat(c.x * W, "px"),
          top: "".concat(c.y * H, "px"),
          width: "".concat(c.w * W, "px"),
          height: "".concat(c.h * H, "px"),
          background: "url(\"".concat(patch, "\") 0 0 / 100% 100% no-repeat")
        }, "") : mk({
          left: "".concat(c.x * W - (soft ? 0 : capH * 0.7), "px"),
          top: "".concat(c.y * H, "px"),
          width: "".concat(c.w * W + (soft ? 0 : capH * 0.7), "px"),
          height: "".concat(c.h * H, "px"),
          background: bg,
          borderRadius: "".concat(capH * 0.3, "px"),
          boxShadow: soft ? "0 0 ".concat(capH * 0.4, "px ").concat(capH * 0.15, "px ").concat(bg) : "none",
          webkitMaskImage: soft ? "none" : "linear-gradient(to right, transparent 0, #000 ".concat(capH * 0.7, "px)"),
          maskImage: soft ? "none" : "linear-gradient(to right, transparent 0, #000 ".concat(capH * 0.7, "px)")
        }, "");
      };
      var label = function label(b, css, icons) {
        var t = b.text_rect,
          capH = t.h * H;
        var item = mk(Object.assign({
          top: "".concat((t.y + t.h / 2) * H, "px"),
          transform: "translateY(-50%)",
          display: "flex",
          alignItems: "center",
          fontWeight: "700",
          fontSize: "".concat(capH * 1.45, "px"),
          lineHeight: "1",
          color: b.fg || "#ffffff",
          background: b.bg,
          borderRadius: "".concat(capH * 0.3, "px"),
          paddingLeft: "".concat(capH * 0.25, "px"),
          textShadow: b.outline ? outlined(capH * 1.45) : ""
        }, famOf("Noto Sans Arabic Condensed"), css), "");
        var _iterator28 = _createForOfIteratorHelper(icons),
          _step28;
        try {
          for (_iterator28.s(); !(_step28 = _iterator28.n()).done;) {
            var src = _step28.value;
            var ic = b.icon_rect,
              img = document.createElement("img");
            img.src = src;
            Object.assign(img.style, {
              height: "".concat(ic.h * H, "px"),
              width: "".concat(ic.w * W, "px"),
              objectFit: "contain",
              flex: "none",
              display: "block"
            });
            item.appendChild(img);
          }
        } catch (err) {
          _iterator28.e(err);
        } finally {
          _iterator28.f();
        }
        var s = document.createElement("span");
        s.textContent = b.ar;
        item.appendChild(s);
        return item;
      };
      var _loop7 = function _loop7() {
        var row = _rows[_i0];
        var covers = row.list.map(function (b) {
          return paint(b.cover, b.bg, b.text_rect.h * H, !b.icon_rect, b.patch);
        });
        var items = [];
        var fits = true;
        row.list.forEach(function (b, i) {
          var t = b.text_rect,
            capH = t.h * H;
          var right = (b.cover.x + b.cover.w) * W - capH * 0.2;
          var next = row.list[i + 1];
          var ni = next && (next.icon_at || next.icon_rect);
          var stop = next ? (ni ? ni.x + ni.w : next.text_rect.x + next.text_rect.w) * W + capH * 0.6 : 0;
          var item = label(b, {
            right: "".concat(W - right, "px"),
            background: "transparent"
          }, []);
          var room = right - stop;
          if (item.offsetWidth > room) {
            var k = room / item.offsetWidth;
            if (k >= 0.8) item.style.fontSize = "".concat(capH * 1.45 * k, "px");else fits = false;
          }
          items.push(item);
        });
        if (fits) return 1;
        var _iterator29 = _createForOfIteratorHelper(covers.concat(items)),
          _step29;
        try {
          for (_iterator29.s(); !(_step29 = _iterator29.n()).done;) {
            var d = _step29.value;
            d.remove();
          }
        } catch (err) {
          _iterator29.e(err);
        } finally {
          _iterator29.f();
        }
        var _iterator30 = _createForOfIteratorHelper(row.list),
          _step30;
        try {
          for (_iterator30.s(); !(_step30 = _iterator30.n()).done;) {
            var b = _step30.value;
            paint(b.cover_all || b.cover, b.bg, b.text_rect.h * H, true);
          }
        } catch (err) {
          _iterator30.e(err);
        } finally {
          _iterator30.f();
        }
        var room = Infinity;
        var _iterator31 = _createForOfIteratorHelper(row.list),
          _step31;
        try {
          for (_iterator31.s(); !(_step31 = _iterator31.n()).done;) {
            var _b2 = _step31.value;
            var t = _b2.text_rect,
              ic = _b2.icon_rect,
              capH = t.h * H;
            var edge = Math.min(ic ? (ic.x + ic.w) * W : (t.x + t.w) * W, room - capH * 0.9);
            var gap = ic ? Math.max(2, (ic.x - (t.x + t.w)) * W) : 0;
            var icons = _b2.icon && ic ? [_b2.icon].concat(_b2.more_icons || []).reverse() : [];
            var item = label(_b2, {
              right: "".concat(W - edge, "px"),
              gap: "".concat(gap, "px"),
              paddingRight: ic && !_b2.icon ? "".concat(ic.w * W + gap, "px") : "0"
            }, icons);
            room = edge - item.offsetWidth;
          }
        } catch (err) {
          _iterator31.e(err);
        } finally {
          _iterator31.f();
        }
      };
      for (var _i0 = 0, _rows = rows; _i0 < _rows.length; _i0++) {
        if (_loop7()) continue;
      }
    }
    var beside = !inPlace && L.buttons && L.buttons.length && L.buttons.every(function (b) {
      return b.beside && b.text_rect;
    });
    if (beside) {
      var _iterator32 = _createForOfIteratorHelper(L.buttons),
        _step32;
      try {
        for (_iterator32.s(); !(_step32 = _iterator32.n()).done;) {
          var b = _step32.value;
          if (!b.ar) continue;
          var capH = b.text_rect.h * H;
          var family = "\"".concat(opts.text_font, "\", ").concat(fonts());
          var bfs = capH * 1.15;
          var item = mk({
            right: "".concat(W - b.text_rect.x * W + capH * 0.8, "px"),
            top: "".concat((b.text_rect.y + b.text_rect.h / 2) * H, "px"),
            transform: "translateY(-50%)",
            display: "flex",
            alignItems: "center",
            gap: "".concat(capH * 0.45, "px"),
            fontFamily: family,
            fontWeight: "700",
            fontSize: "".concat(bfs, "px"),
            lineHeight: "1",
            color: b.fg || "#ffffff",
            textShadow: b.outline ? outlined(bfs) : shadow(bfs)
          }, "");
          var _label = document.createElement("span");
          _label.textContent = b.ar;
          item.appendChild(_label);
        }
      } catch (err) {
        _iterator32.e(err);
      } finally {
        _iterator32.f();
      }
    }
    var placed = !inPlace && !beside && L.buttons && L.buttons.length && L.buttons.every(function (b) {
      return b.icon_rect && b.text_rect;
    });
    if (placed) {
      var rooms = {};
      var order = L.buttons.slice().sort(function (a, b) {
        return b.icon_rect.x - a.icon_rect.x;
      });
      var stdH = _callSpread(Math.min, Math, _toConsumableArray(order.map(function (b) {
        return b.icon_rect.h;
      })));
      var _iterator33 = _createForOfIteratorHelper(order),
        _step33;
      try {
        for (_iterator33.s(); !(_step33 = _iterator33.n()).done;) {
          var _b3 = _step33.value;
          var _capH = _b3.text_rect.h * H;
          var _family = "\"".concat(opts.text_font, "\", ").concat(fonts());
          var _bfs = _capH * 1.15;
          var rowKey = Math.round(_b3.icon_rect.y * 40);
          var room = rooms[rowKey] === undefined ? Infinity : rooms[rowKey];
          var iconRight = Math.min((_b3.text_rect.x + _b3.text_rect.w) * W, room - _capH * 0.8);
          var extra = (_b3.icon_rect.h - stdH) * H;
          var _item = mk({
            right: "".concat(W - iconRight, "px"),
            top: "".concat(_b3.icon_rect.y * H - _capH * 0.35 + extra, "px"),
            transform: "translateY(-100%)",
            display: "flex",
            alignItems: "center",
            gap: "".concat(Math.max(2, (_b3.icon_rect.x - (_b3.text_rect.x + _b3.text_rect.w)) * W), "px"),
            paddingRight: _b3.icon ? "0" : "".concat(_b3.icon_rect.w * W + Math.max(2, (_b3.icon_rect.x - (_b3.text_rect.x + _b3.text_rect.w)) * W), "px"),
            fontFamily: _family,
            fontWeight: "700",
            fontSize: "".concat(_bfs, "px"),
            lineHeight: "1",
            color: _b3.fg || "#ffffff",
            textShadow: shadow(_bfs)
          }, "");
          var _label2 = document.createElement("span");
          _label2.textContent = _b3.ar;
          _item.appendChild(_label2);
          rooms[rowKey] = iconRight - _item.offsetWidth;
        }
      } catch (err) {
        _iterator33.e(err);
      } finally {
        _iterator33.f();
      }
    }
    if (!inPlace && !placed && !beside && L.buttons && L.buttons.length && L.buttons_row) {
      var row = L.buttons_row;
      var _capH2 = _callSpread(Math.min, Math, _toConsumableArray(L.buttons.map(function (b) {
        return b.text_rect.h;
      }))) * H;
      var _bfs2 = _capH2 * 1.45;
      var iconGap = _callSpread(Math.max, Math, [2].concat(_toConsumableArray(L.buttons.filter(function (b) {
        return b.icon_rect;
      }).map(function (b) {
        return (b.icon_rect.x - (b.text_rect.x + b.text_rect.w)) * W;
      }))));
      var rowEl = mk(_objectSpread(_objectSpread({
        right: "".concat(W - (row.x + row.w) * W, "px"),
        top: "".concat(row.y * H - row.h * H * 0.35, "px"),
        transform: "translateY(-100%)",
        display: "flex",
        alignItems: "center",
        gap: "".concat(row.h * H * 0.9, "px")
      }, famOf(opts.text_font)), {}, {
        fontWeight: "500",
        fontSize: "".concat(_bfs2, "px"),
        color: "#ffffff"
      }), "");
      var _iterator34 = _createForOfIteratorHelper(L.buttons),
        _step34;
      try {
        for (_iterator34.s(); !(_step34 = _iterator34.n()).done;) {
          var _b4 = _step34.value;
          var _item2 = document.createElement("div");
          Object.assign(_item2.style, {
            display: "flex",
            alignItems: "center",
            gap: "".concat(iconGap, "px"),
            textShadow: shadow(_bfs2)
          });
          var icons = _b4.icon && _b4.icon_rect ? [_b4.icon].concat(_toConsumableArray(_b4.more_icons || [])) : [];
          var _iterator35 = _createForOfIteratorHelper(icons.reverse()),
            _step35;
          try {
            for (_iterator35.s(); !(_step35 = _iterator35.n()).done;) {
              var src = _step35.value;
              var img = document.createElement("img");
              img.src = src;
              Object.assign(img.style, {
                height: "".concat(_b4.icon_rect.h * H, "px"),
                width: "auto",
                display: "block"
              });
              _item2.appendChild(img);
            }
          } catch (err) {
            _iterator35.e(err);
          } finally {
            _iterator35.f();
          }
          var _label3 = document.createElement("span");
          _label3.textContent = _b4.ar;
          _item2.appendChild(_label3);
          rowEl.appendChild(_item2);
        }
      } catch (err) {
        _iterator34.e(err);
      } finally {
        _iterator34.f();
      }
    }
  }
  var tightOver = function tightOver(area, placement) {
    return placement === "on_text" && !!area && area.id !== "subtitles";
  };
  function matchedPx(area, lineH, frameH, factor) {
    if (!area || area.match_size === false || !lineH) return 0;
    return lineH * frameH * (factor || MATCH_FACTOR) * (area.font_scale || 1);
  }
  var COVER_MATCH = 0.92,
    COVER_LINE = 1.18;
  var coverMatch = function coverMatch(a) {
    return a && a.id === "subtitles" ? MATCH_FACTOR : COVER_MATCH;
  };
  var BOX_PAD = {
    left: 0.65,
    right: 1.2,
    bottom: 0.65,
    gap: 0.3
  };
  var atText = function atText(placement) {
    return placement === "under_text" || placement === "above_text" || placement === "on_text";
  };
  var COVER = "translation_cover";
  function placeOf(L, ev, tb) {
    return ev && tb && (ev.place === "above_text" || ev.place === "under_text") && L.placement !== ev.place ? Object.assign({}, L, {
      placement: ev.place
    }) : L;
  }
  function look(area, style, opts, tb) {
    if (!(opts && opts.more && opts.more[COVER] === true) || !tb || area.placement === "under_text") return {
      placement: area.placement,
      style: style,
      area: area
    };
    return {
      placement: "on_text",
      style: Object.assign({}, style, {
        bg_color: "#000000",
        bg_opacity: 1,
        line_height: COVER_LINE
      }),
      area: Object.assign({}, area, {
        background: ""
      })
    };
  }
  function placeAboveText(box, tb, lineH, W, H, ox, oy, maxW) {
    var lh = (lineH || tb[3]) * H;
    Object.assign(box.style, {
      position: "absolute",
      left: "".concat((tb[0] + tb[2] / 2) * W - ox, "px"),
      top: "".concat(tb[1] * H - BOX_PAD.gap * lh - oy, "px"),
      transform: "translate(-50%, -100%)",
      margin: "0",
      width: "max-content",
      maxWidth: "".concat(Math.max(maxW, 60), "px"),
      boxSizing: "border-box"
    });
  }
  function placeAtText(box, placement, tb, lineH, W, H, ox, oy, areaW, areaH, gb, cov) {
    if (placement === "on_text" && tb) {
      placeOnText(box, tb, lineH, W, H, ox, oy, gb, cov);
    } else if (placement === "under_text") {
      if (gb) placeUnderGameBox(box, gb, lineH || tb && tb[3] || 0.03, W, H, ox, oy);else if (tb) placeUnderText(box, tb, lineH, W, H, ox, oy);else Object.assign(box.style, {
        position: "absolute",
        left: "0",
        top: "".concat(areaH, "px"),
        margin: "0"
      });
    } else if (tb) {
      placeAboveText(box, tb, lineH, W, H, ox, oy, areaW);
    } else {
      Object.assign(box.style, {
        position: "absolute",
        left: "50%",
        bottom: "".concat(areaH, "px"),
        transform: "translateX(-50%)",
        margin: "0",
        width: "max-content",
        maxWidth: "".concat(Math.max(areaW, 60), "px")
      });
    }
  }
  function placeOnText(box, tb, lineH, W, H, ox, oy, gb, cov) {
    var lh = (lineH || tb[3]) * H;
    var around = function around(t, g, l) {
      if (g) return [g[0] * W, g[1] * H, g[2] * W, g[3] * H];
      var m = (l || t[3]) * H;
      return [t[0] * W - BOX_PAD.left * m, t[1] * H - 0.35 * m, t[2] * W + 2 * BOX_PAD.left * m, t[3] * H + 0.7 * m];
    };
    var r = [tb[0] * W - BOX_PAD.left * lh, tb[1] * H, tb[2] * W + 2 * BOX_PAD.left * lh, tb[3] * H];
    var minH = 0;
    if (cov && cov.min) {
      r = around(tb, gb, lineH);
      var a = cov.also && cov.also.text_box ? around(cov.also.text_box, cov.also.game_box, cov.also.line_h) : null;
      if (a) {
        var x0 = Math.min(r[0], a[0]),
          y0 = Math.min(r[1], a[1]);
        r = [x0, y0, Math.max(r[0] + r[2], a[0] + a[2]) - x0, Math.max(r[1] + r[3], a[1] + a[3]) - y0];
      }
      minH = r[3];
    }
    Object.assign(box.style, {
      position: "absolute",
      left: "".concat(r[0] + r[2] / 2 - ox, "px"),
      top: "".concat(r[1] + r[3] / 2 - oy, "px"),
      transform: "translate(-50%, -50%)",
      margin: "0",
      width: "max-content",
      minWidth: "".concat(r[2], "px"),
      minHeight: minH ? "".concat(minH, "px") : "",
      maxWidth: "".concat(cov && cov.tight ? Math.min(r[2] * 1.5, Math.max(W * 0.6, r[2])) : Math.max(W * 0.6, r[2]), "px"),
      boxSizing: "border-box"
    });
    var rows = Math.round(tb[3] / (lineH || tb[3]));
    var t = box.firstElementChild;
    if (rows >= 2 && t && !t.querySelector("br")) {
      Object.assign(t.style, {
        width: "max-content",
        maxWidth: "none"
      });
      var one = t.getBoundingClientRect().width;
      var line = parseFloat(getComputedStyle(t).lineHeight) || lh;
      var limit = Math.max(W * 0.6, r[2]);
      Object.assign(t.style, {
        width: "",
        textWrap: "balance"
      });
      if (one > 0 && lh > 0) {
        var cs = getComputedStyle(box);
        var inner = r[2] - (parseFloat(cs.paddingLeft) || 0) - (parseFloat(cs.paddingRight) || 0);
        for (var _w6 = Math.max(Math.ceil(one / rows), 4 * lh, inner);; _w6 += lh / 2) {
          t.style.maxWidth = "".concat(_w6, "px");
          if (t.getBoundingClientRect().height <= rows * line + 1 || _w6 >= limit) break;
        }
      }
    }
    if (cov && cov.tight) {
      box.dataset.fitH = String(Math.round(Math.max(r[3], lh * 1.2)));
      box.style.overflow = "hidden";
      box.style.padding = "0 ".concat((0.3 * lh).toFixed(1), "px");
      box.style.lineHeight = "1.3";
      box.style.overflowWrap = "normal";
      box.style.wordBreak = "normal";
    } else {
      delete box.dataset.fitH;
    }
  }
  function fitOver(box) {
    var fit = function fit() {
      var room = Number(box.dataset.fitH || 0);
      if (!room || !box.isConnected || box.style.display === "none") return;
      var start = parseFloat(box.style.fontSize) || 0;
      if (!start) return;
      box.style.maxHeight = "";
      var size = start;
      for (var i = 0; i < 8 && box.scrollHeight > room * 1.12 + 1 && size > start * 0.7; i++) {
        size = Math.max(start * 0.7, size * 0.94);
        box.style.fontSize = "".concat(size, "px");
      }
      var most = Math.round(room * 1.12 + 1);
      box.style.maxHeight = "".concat(most, "px");
      var inner = box.firstElementChild;
      if (inner && box.scrollHeight > most + 1) {
        var lines = Math.max(1, Math.floor(most / (size * 1.3)));
        Object.assign(inner.style, {
          display: "-webkit-box",
          webkitBoxOrient: "vertical",
          webkitLineClamp: String(lines),
          overflow: "hidden",
          maxWidth: "100%"
        });
      }
    };
    if (box.isConnected) fit();else if (typeof requestAnimationFrame === "function") requestAnimationFrame(fit);
  }
  function fxOf(all, id) {
    var own = all && all[id] || {};
    var f = {
      cover_min: true,
      cover_early: true,
      fade_ms: 0
    };
    for (var k in own) if (own[k] !== null && own[k] !== undefined) f[k] = own[k];
    f.fade_ms = Math.min(Math.max(Number(f.fade_ms) || 0, 0), 2000);
    if (typeof f.stack_up !== "boolean") f.stack_up = id === "subtitles";
    if (typeof f.ride !== "boolean") f.ride = id === "subtitles" || id === "instructions";
    if (typeof f.accent !== "boolean") f.accent = id === "instructions";
    if (typeof f.reviewed_only !== "boolean") f.reviewed_only = id === "instructions";
    return f;
  }
  var RIDE_GAP = 0.35;
  function ridePlace(a, areas, fxAll, opts, shown, seen, W, H, measure) {
    if (coverLook(opts) || !followLook(opts) || !fxOf(fxAll, a.id).ride) return null;
    var lead = areas.find(function (x) {
      return x.enabled && fxOf(fxAll, x.id).ride && fxOf(fxAll, x.id).stack_up;
    }) || a;
    var has = function has(e) {
      return !!(e && e.segments && e.segments.length);
    };
    var s = seen[lead.id],
      e = shown[lead.id];
    var src = s && s.text_box ? s : has(e) && e.text_box ? e : null;
    var lh = (src && src.line_h || 0.025) * H;
    var top = src ? src.text_box[1] * H : (lead.y + lead.h) * H - 2.2 * lh;
    var bottom = top - RIDE_GAP * lh;
    if (a.id === lead.id) {
      var _iterator36 = _createForOfIteratorHelper(areas),
        _step36;
      try {
        for (_iterator36.s(); !(_step36 = _iterator36.n()).done;) {
          var _f2 = _step36.value;
          if (_f2.id === lead.id || !_f2.enabled || !fxOf(fxAll, _f2.id).ride || !has(shown[_f2.id])) continue;
          bottom -= measure(_f2, shown[_f2.id]) + RIDE_GAP * lh;
        }
      } catch (err) {
        _iterator36.e(err);
      } finally {
        _iterator36.f();
      }
    }
    return {
      bottom: bottom,
      cx: (lead.x + lead.w / 2) * W,
      maxW: Math.max(lead.w * W, 60)
    };
  }
  function placeRide(box, R, P, fadeMs) {
    Object.assign(box.style, {
      position: "absolute",
      left: "".concat(R.cx - P.ox, "px"),
      top: "".concat(R.bottom - P.oy, "px"),
      transform: "translate(-50%, -100%)",
      margin: "0",
      width: "max-content",
      maxWidth: "".concat(R.maxW, "px"),
      textAlign: "center",
      boxSizing: "border-box",
      transition: "".concat(fadeMs > 0 ? "opacity ".concat(fadeMs, "ms ease-out, ") : "", "top 90ms ease-out")
    });
  }
  function measureBox(probe, a, baseStyle, opts, ev, k, sizeH, maxW) {
    var L = look(a, styleOf(a, baseStyle), opts, null);
    renderBox(probe, ev.segments, L.style, k, a.font_scale, L.placement, L.area, matchedPx(a, ev.line_h, sizeH, L.placement === "on_text" ? coverMatch(a) : 0), {
      probe: true
    });
    Object.assign(probe.style, {
      position: "absolute",
      visibility: "hidden",
      left: "0",
      top: "0",
      width: "max-content",
      maxWidth: "".concat(maxW, "px"),
      margin: "0"
    });
    var h = probe.offsetHeight;
    probe.style.display = "none";
    return h;
  }
  var coverLook = function coverLook(opts) {
    return !!(opts && opts.more && opts.more[COVER] === true);
  };
  var FOLLOW = "translation_follow";
  var followLook = function followLook(opts) {
    return !(opts && opts.more && opts.more[FOLLOW] === false);
  };
  var kept = {};
  function keptParts(ev) {
    var slots = ev && Array.isArray(ev.slots) ? ev.slots : [];
    if (!slots.length) return null;
    if (slots.length === 1) return [[slots[0], ev.segments]];
    var parts = [[]];
    var _iterator37 = _createForOfIteratorHelper(ev.segments),
      _step37;
    try {
      for (_iterator37.s(); !(_step37 = _iterator37.n()).done;) {
        var sg = _step37.value;
        if (sg[0] === "\n" && !sg[1]) parts.push([]);else parts[parts.length - 1].push(sg);
      }
    } catch (err) {
      _iterator37.e(err);
    } finally {
      _iterator37.f();
    }
    return parts.length === slots.length ? parts.map(function (p, i) {
      return [slots[i], p];
    }) : null;
  }
  var BOX_LOOK = ["background", "padding", "borderRadius", "border", "borderImage", "boxShadow"];
  function drawKept(box, a, parts, ev, style, R, P, fadeMs, lh) {
    var st = kept[a.id];
    if (!st || st.run !== ev.slot_run) st = kept[a.id] = {
      run: ev.slot_run,
      bottom: R.bottom,
      h: {},
      text: {}
    };
    st.bottom = Math.min(st.bottom, R.bottom);
    var boxLook = {};
    var _iterator38 = _createForOfIteratorHelper(BOX_LOOK),
      _step38;
    try {
      for (_iterator38.s(); !(_step38 = _iterator38.n()).done;) {
        var p = _step38.value;
        boxLook[p] = box.style[p];
      }
    } catch (err) {
      _iterator38.e(err);
    } finally {
      _iterator38.f();
    }
    Object.assign(box.style, {
      background: "transparent",
      padding: "0",
      border: "none",
      borderImage: "none",
      boxShadow: "none",
      borderRadius: "0"
    });
    var bySlot = {};
    var top = 0;
    var _iterator39 = _createForOfIteratorHelper(parts),
      _step39;
    try {
      for (_iterator39.s(); !(_step39 = _iterator39.n()).done;) {
        var _step39$value = _slicedToArray(_step39.value, 2),
          _slot2 = _step39$value[0],
          segs = _step39$value[1];
        bySlot[_slot2] = segs;
        top = Math.max(top, _slot2);
      }
    } catch (err) {
      _iterator39.e(err);
    } finally {
      _iterator39.f();
    }
    var gap = 0.2 * lh;
    box.innerHTML = "";
    var els = [];
    for (var slot = top; slot >= 0; slot--) {
      var el = document.createElement("div");
      el.style.margin = slot === top ? "0 auto" : "".concat(gap, "px auto 0");
      if (bySlot[slot]) {
        el.innerHTML = segHtml(bySlot[slot], style.keep_colors);
        Object.assign(el.style, boxLook, {
          display: "block",
          width: "fit-content",
          maxWidth: "100%",
          boxSizing: "border-box"
        });
        var plain = bySlot[slot].map(function (sg) {
          return sg[0];
        }).join("");
        if (fadeMs > 0 && st.text[slot] !== plain) {
          el.style.opacity = "0";
          el.style.transition = "opacity ".concat(fadeMs, "ms ease-out");
        }
        st.text[slot] = plain;
        els.push([slot, el, true]);
      } else {
        Object.assign(el.style, {
          height: "".concat(st.h[slot] || lh * 1.6, "px"),
          visibility: "hidden"
        });
        delete st.text[slot];
        els.push([slot, el, false]);
      }
      box.appendChild(el);
    }
    placeRide(box, {
      bottom: st.bottom,
      cx: R.cx,
      maxW: R.maxW
    }, P, 0);
    for (var _i1 = 0, _els = els; _i1 < _els.length; _i1++) {
      var _els$_i = _slicedToArray(_els[_i1], 3),
        _slot = _els$_i[0],
        _el = _els$_i[1],
        live = _els$_i[2];
      if (live) st.h[_slot] = _el.getBoundingClientRect().height;
      if (live && _el.style.opacity === "0") {
        void _el.offsetWidth;
        _el.style.opacity = "1";
      }
    }
  }
  var placed = {};
  var PLACE_KEYS = ["position", "left", "top", "transform", "width", "minWidth", "minHeight", "maxWidth"];
  function drawLine(box, a, baseStyle, opts, fxAll, ev, cover, k, sizeH, P) {
    var fx = fxOf(fxAll, a.id);
    var has = !!(ev && ev.segments && ev.segments.length);
    var early = !has && !!cover && coverLook(opts) && fx.cover_early && !P.noBoxes;
    var src = has ? ev : early ? cover : null;
    if (!src) {
      renderBox(box, [], baseStyle, k, 1, "", a);
      delete kept[a.id];
      return false;
    }
    var tb = P.noBoxes ? null : steady(a.id + "|text", src.text_box);
    var gbox = P.noBoxes ? null : steady(a.id + "|game", src.game_box);
    var L = placeOf(look(a, styleOf(a, baseStyle), opts, tb), has ? ev : null, tb);
    var parts = has && P.ride && !atText(L.placement) ? keptParts(ev) : null;
    if (!parts) delete kept[a.id];
    renderBox(box, has ? ev.segments : [], L.style, k, a.font_scale, L.placement, L.area, matchedPx(a, src.line_h, sizeH, L.placement === "on_text" ? coverMatch(a) : 0), {
      fadeMs: parts ? 0 : fx.fade_ms,
      empty: early,
      accent: fx.accent
    });
    if (parts) {
      drawKept(box, a, parts, ev, L.style, P.ride, P, fx.fade_ms, (src.line_h || 0.025) * P.H);
    } else if (atText(L.placement)) {
      placeAtText(box, L.placement, tb, src.line_h, P.W, P.H, P.ox, P.oy, P.areaW, P.areaH, gbox, {
        min: early || fx.cover_min,
        also: has && early === false && cover && coverLook(opts) && fx.cover_early && fx.stack_up ? cover : null,
        tight: tightOver(a, L.placement)
      });
      if (tightOver(a, L.placement)) fitOver(box);
    } else if (P.ride) {
      placeRide(box, P.ride, P, fx.fade_ms);
    } else if (P.whole) {
      var r = rectFor(a.placement, {
        x: a.x * P.W,
        y: a.y * P.H,
        w: a.w * P.W,
        h: a.h * P.H
      }, P.W, P.H, a);
      placeRide(box, {
        bottom: r.y + r.h,
        cx: r.x + r.w / 2,
        maxW: r.w
      }, P, fx.fade_ms);
    }
    if (has && !P.ride) {
      var key = ev.segments.map(function (s) {
        return s[0];
      }).join("") + "|" + P.W + "x" + P.H + "|" + ev.line_h;
      var was = placed[a.id];
      if (was && was.key === key) {
        var _iterator40 = _createForOfIteratorHelper(PLACE_KEYS),
          _step40;
        try {
          for (_iterator40.s(); !(_step40 = _iterator40.n()).done;) {
            var p = _step40.value;
            box.style[p] = was.style[p];
          }
        } catch (err) {
          _iterator40.e(err);
        } finally {
          _iterator40.f();
        }
      } else {
        var style = {};
        var _iterator41 = _createForOfIteratorHelper(PLACE_KEYS),
          _step41;
        try {
          for (_iterator41.s(); !(_step41 = _iterator41.n()).done;) {
            var _p5 = _step41.value;
            style[_p5] = box.style[_p5];
          }
        } catch (err) {
          _iterator41.e(err);
        } finally {
          _iterator41.f();
        }
        placed[a.id] = {
          key: key,
          style: style
        };
      }
    } else if (!has) {
      delete placed[a.id];
    }
    return box.style.display !== "none";
  }
  function placeUnderGameBox(box, gb, lineH, W, H, ox, oy) {
    var lh = lineH * H;
    Object.assign(box.style, {
      position: "absolute",
      left: "".concat(gb[0] * W - ox, "px"),
      top: "".concat((gb[1] + gb[3]) * H + BOX_PAD.gap * lh - oy, "px"),
      margin: "0",
      width: "".concat(Math.max(gb[2] * W, 60), "px"),
      maxWidth: "none",
      boxSizing: "border-box"
    });
  }
  function placeUnderText(box, tb, lineH, W, H, ox, oy) {
    var lh = (lineH || tb[3]) * H;
    var left = tb[0] * W - BOX_PAD.left * lh;
    var right = (tb[0] + tb[2]) * W + BOX_PAD.right * lh;
    var bottom = (tb[1] + tb[3]) * H + BOX_PAD.bottom * lh;
    Object.assign(box.style, {
      position: "absolute",
      left: "".concat(left - ox, "px"),
      top: "".concat(bottom + BOX_PAD.gap * lh - oy, "px"),
      margin: "0",
      width: "max-content",
      maxWidth: "".concat(Math.max(right - left, 60), "px"),
      boxSizing: "border-box"
    });
  }
  var styleOf = function styleOf(area, base) {
    return area && area.style || base;
  };
  var INPLACE = {
    anchor: null,
    layers: new Set(),
    raf: 0,
    last: {}
  };
  var INPLACE_W = 360;
  function quadOf(P) {
    var A = INPLACE.anchor;
    if (P && P.anchor != null && A && A.gen === P.anchor) return A.lost ? null : A.quad;
    return P && P.quad ? P.quad : null;
  }
  function placeLayer(L) {
    var q = quadOf(L.P);
    if (!q || !L.el.isConnected) {
      L.el.style.visibility = "hidden";
      return;
    }
    var W = L.root.clientWidth,
      H = L.root.clientHeight;
    var dst = q.map(function (c) {
      return [c[0] * W, c[1] * H];
    });
    L.el.style.transform = matrix3d([[0, 0], [INPLACE_W, 0], [INPLACE_W, L.fh], [0, L.fh]], dst);
    L.el.style.visibility = "visible";
  }
  var SYNC = {
    on: false,
    painted: 0,
    prev: 0,
    waiting: [],
    timer: 0
  };
  function phoneAnchor(A) {
    if (SYNC.on && A && A.t && A.t > SYNC.painted) {
      SYNC.waiting.push(A);
      if (SYNC.waiting.length > 8) SYNC.waiting.shift();
      clearTimeout(SYNC.timer);
      SYNC.timer = setTimeout(function () {
        var last = SYNC.waiting.pop();
        SYNC.waiting = [];
        if (last) moveTo(last);
      }, 250);
      return;
    }
    moveTo(A);
  }
  function picturePainted(t) {
    if (!t) return;
    SYNC.on = true;
    SYNC.prev = SYNC.painted;
    SYNC.painted = t;
    var due = null;
    while (SYNC.waiting.length && SYNC.waiting[0].t <= t) due = SYNC.waiting.shift();
    if (due) moveTo(due);
  }
  function pictureStopped() {
    SYNC.on = false;
    var last = SYNC.waiting.pop();
    SYNC.waiting = [];
    if (last) moveTo(last);
  }
  function moveTo(A) {
    INPLACE.anchor = A || null;
    if (INPLACE.raf) return;
    INPLACE.raf = requestAnimationFrame(function () {
      INPLACE.raf = 0;
      for (var _i10 = 0, _arr4 = _toConsumableArray(INPLACE.layers); _i10 < _arr4.length; _i10++) {
        var L = _arr4[_i10];
        if (!L.el.isConnected) INPLACE.layers.delete(L);else placeLayer(L);
      }
    });
  }
  function inplaceHtml(p) {
    var name = p.name ? "<div style=\"font-weight:700;unicode-bidi:plaintext;opacity:.85\">".concat(esc(p.name), "</div>") : "";
    return "".concat(name, "<div style=\"").concat(bidiCss(p.ar), ";white-space:pre-wrap;overflow-wrap:anywhere\">").concat(withEmoji(p.ar, p.emoji), "</div>");
  }
  function renderPhoneInPlace(root, P) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!W || !H || !P || !P.pieces) return;
    var q = quadOf(P);
    var corners = q || (P.screen ? [[P.screen[0], P.screen[1]], [P.screen[0] + P.screen[2], P.screen[1]], [P.screen[0] + P.screen[2], P.screen[1] + P.screen[3]], [P.screen[0], P.screen[1] + P.screen[3]]] : null);
    if (!corners) return;
    var px = corners.map(function (c) {
      return [c[0] * W, c[1] * H];
    });
    var dist = function dist(a, b) {
      return Math.hypot(a[0] - b[0], a[1] - b[1]);
    };
    var sw = (dist(px[0], px[1]) + dist(px[3], px[2])) / 2,
      sh = (dist(px[0], px[3]) + dist(px[1], px[2])) / 2;
    if (sw < 8 || sh < 8) return;
    var fh = Math.round(INPLACE_W * sh / sw);
    var flat = function flat(p) {
      if (p.box_uv) return [p.box_uv[0] * INPLACE_W, p.box_uv[1] * fh, p.box_uv[2] * INPLACE_W, p.box_uv[3] * fh];
      if (p.uv) {
        var x = p.uv[0] * INPLACE_W,
          y = p.uv[1] * fh,
          _w7 = p.uv[2] * INPLACE_W,
          h = p.uv[3] * fh;
        var pad = 0.022 * INPLACE_W;
        return [x - pad, y - pad * 0.6, _w7 + 2 * pad, h + 1.2 * pad];
      }
      if (!q && P.screen) {
        var _P$screen = _slicedToArray(P.screen, 4),
          sx = _P$screen[0],
          sy = _P$screen[1],
          sw0 = _P$screen[2],
          sh0 = _P$screen[3];
        return [(p.rect[0] - sx) / sw0 * INPLACE_W, (p.rect[1] - sy) / sh0 * fh, p.rect[2] / sw0 * INPLACE_W, p.rect[3] / sh0 * fh];
      }
      return null;
    };
    var shown = P.pieces.filter(function (p) {
      return !p.title && !p.pending && p.ar && p.ar.trim() && flat(p);
    });
    var key = shown.map(function (p) {
      return p.ar + "@" + flat(p).map(function (v) {
        return Math.round(v / 6);
      }).join(",");
    }).join("|") + "#" + fh;
    var keep = INPLACE.last.key === key && INPLACE.last.el && INPLACE.last.W === W && INPLACE.last.H === H;
    var el;
    if (keep) {
      el = INPLACE.last.el;
      root.appendChild(el);
    } else {
      el = document.createElement("div");
      el.className = "phone-inplace";
      Object.assign(el.style, {
        position: "absolute",
        left: "0",
        top: "0",
        width: "".concat(INPLACE_W, "px"),
        height: "".concat(fh, "px"),
        transformOrigin: "0 0",
        pointerEvents: "none",
        visibility: "hidden",
        direction: dir(),
        fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
        willChange: "transform"
      });
      var boxes = [];
      var _iterator42 = _createForOfIteratorHelper(shown),
        _step42;
      try {
        for (_iterator42.s(); !(_step42 = _iterator42.n()).done;) {
          var p = _step42.value;
          var _flat = flat(p),
            _flat2 = _slicedToArray(_flat, 4),
            x = _flat2[0],
            y = _flat2[1],
            _w8 = _flat2[2],
            h = _flat2[3];
          var d = document.createElement("div");
          Object.assign(d.style, {
            position: "absolute",
            left: "".concat(x, "px"),
            top: "".concat(y, "px"),
            width: "".concat(_w8, "px"),
            height: "".concat(h, "px"),
            boxSizing: "border-box",
            background: p.bg || "#f8f9fb",
            color: p.fg || "#16171b",
            borderRadius: p.label ? "".concat(0.02 * INPLACE_W, "px") : "".concat((p.end ? 0.05 : 0.035) * INPLACE_W, "px"),
            border: p.edge ? "".concat(0.006 * INPLACE_W, "px solid ").concat(p.edge) : "none",
            padding: "".concat(0.012 * INPLACE_W, "px ").concat(0.025 * INPLACE_W, "px"),
            overflow: "hidden",
            display: "flex",
            flexDirection: "column",
            justifyContent: "center",
            textAlign: p.label ? "center" : "start",
            fontWeight: p.label || p.boxed ? "600" : "500",
            lineHeight: "1.3"
          });
          d.innerHTML = inplaceHtml(p);
          el.appendChild(d);
          boxes.push(d);
        }
      } catch (err) {
        _iterator42.e(err);
      } finally {
        _iterator42.f();
      }
      root.appendChild(el);
      var base = 0.045 * INPLACE_W;
      var fits = function fits(d) {
        return d.scrollHeight <= d.clientHeight + 1 && d.scrollWidth <= d.clientWidth + 1;
      };
      var fit = function fit() {
        for (var _i11 = 0, _boxes = boxes; _i11 < _boxes.length; _i11++) {
          var d = _boxes[_i11];
          d.style.fontSize = "";
          d.style.padding = "".concat(0.012 * INPLACE_W, "px ").concat(0.025 * INPLACE_W, "px");
        }
        var fs = base;
        for (; fs >= base * 0.75; fs *= 0.95) {
          el.style.fontSize = "".concat(fs, "px");
          if (boxes.every(fits)) break;
        }
        fs = Math.max(fs, base * 0.75);
        el.style.fontSize = "".concat(fs, "px");
        for (var _i12 = 0, _boxes2 = boxes; _i12 < _boxes2.length; _i12++) {
          var _d6 = _boxes2[_i12];
          var own = fs;
          while (!fits(_d6) && own > base * 0.4) {
            own *= 0.93;
            _d6.style.fontSize = "".concat(own, "px");
          }
          if (!fits(_d6)) _d6.style.padding = "0";
          while (!fits(_d6) && own > base * 0.15) {
            own *= 0.93;
            _d6.style.fontSize = "".concat(own, "px");
          }
        }
        el.dataset.fs = fs.toFixed(2);
      };
      fit();
      if (document.fonts && document.fonts.status !== "loaded") document.fonts.ready.then(function () {
        if (el.isConnected) fit();
      });
      INPLACE.last = {
        key: key,
        el: el,
        W: W,
        H: H
      };
    }
    for (var _i13 = 0, _arr5 = _toConsumableArray(INPLACE.layers); _i13 < _arr5.length; _i13++) {
      var o = _arr5[_i13];
      if (o.el === el || !o.el.isConnected) INPLACE.layers.delete(o);
    }
    var L = {
      el: el,
      root: root,
      P: P,
      fh: fh
    };
    INPLACE.layers.add(L);
    placeLayer(L);
  }
  var PANEL = {
    side: null,
    top: null,
    at: 0,
    P: null,
    key: ""
  };
  var ORDER = {
    chat: null,
    keys: []
  };
  var pieceKey = function pieceKey(p) {
    return (p.name || "") + "|" + String(p.en || p.ar || "").trim().toLowerCase().replace(/\s+/g, " ");
  };
  function stableOrder(Q, body, title) {
    var chat = title ? String(title.en || title.ar || "") : "";
    if (ORDER.chat !== chat) {
      var _ref19 = [chat, []];
      ORDER.chat = _ref19[0];
      ORDER.keys = _ref19[1];
    }
    var byY = body.slice().sort(function (a, b) {
      return (a.rect ? a.rect[1] : 0) - (b.rect ? b.rect[1] : 0);
    });
    var count = {};
    var keys = byY.map(function (p) {
      var k = pieceKey(p);
      count[k] = (count[k] || 0) + 1;
      return count[k] > 1 ? k + "#" + count[k] : k;
    });
    keys.forEach(function (k, i) {
      if (ORDER.keys.includes(k)) return;
      var at = -1;
      for (var j = i - 1; j >= 0 && at < 0; j--) if (ORDER.keys.includes(keys[j])) at = ORDER.keys.indexOf(keys[j]) + 1;
      if (at < 0) for (var _j = i + 1; _j < keys.length && at < 0; _j++) if (ORDER.keys.includes(keys[_j])) at = ORDER.keys.indexOf(keys[_j]);
      if (at < 0) at = ORDER.keys.length;
      ORDER.keys.splice(at, 0, k);
    });
    if (ORDER.keys.length > 80) ORDER.keys.splice(0, ORDER.keys.length - 80);
    var rank = new Map(ORDER.keys.map(function (k, i) {
      return [k, i];
    }));
    return byY.map(function (p, i) {
      return [p, rank.has(keys[i]) ? rank.get(keys[i]) : 1e9 + i];
    }).sort(function (a, b) {
      return a[1] - b[1];
    }).map(function (_ref20) {
      var _ref21 = _slicedToArray(_ref20, 1),
        p = _ref21[0];
      return p;
    });
  }
  var hexRgb = function hexRgb(h) {
    var m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(h || "");
    return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : null;
  };
  var lumOf = function lumOf(c) {
    return (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255;
  };
  function glassOf(hex, fallback, sat) {
    var c = hexRgb(hex) || fallback;
    var k = lumOf(c) > 0.35 ? 0.45 : 0.85;
    var g = (c[0] + c[1] + c[2]) / 3,
      s = sat || 1;
    var ch = function ch(v, add) {
      return Math.max(0, Math.min(255, Math.round((g + (v - g) * s) * k + add)));
    };
    return "rgba(".concat(ch(c[0], 8), ", ").concat(ch(c[1], 8), ", ").concat(ch(c[2], 12), ", 0.72)");
  }
  var GLASS = {
    backdropFilter: "blur(10px) saturate(1.25)",
    webkitBackdropFilter: "blur(10px) saturate(1.25)",
    boxShadow: "0 2px 12px rgba(0,0,0,.32), inset 0 0 0 1px rgba(255,255,255,.10)",
    textShadow: "0 1px 2px rgba(0,0,0,.55)",
    color: "#fbfbfd"
  };
  function renderPhonePanel(root, P) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!W || !H) return;
    var has = P && P.pieces && P.pieces.some(function (p) {
      return !p.title && p.ar;
    });
    if (has) {
      var _ref22 = [P, Date.now()];
      PANEL.P = _ref22[0];
      PANEL.at = _ref22[1];
    } else if (!PANEL.P || Date.now() - PANEL.at > 3000) return;
    var Q = has ? P : PANEL.P;
    var scr = Q.screen || [0.6, 0.2, 0.2, 0.6];
    var mid = scr[0] + scr[2] / 2;
    var side = mid > 0.5 ? "left" : "right";
    if (PANEL.side === null || PANEL.side !== side && Math.abs(mid - 0.5) > 0.15 || PANEL.top === null || Math.abs(scr[1] - PANEL.top) > 0.15) {
      var _ref23 = [side, scr[1]];
      PANEL.side = _ref23[0];
      PANEL.top = _ref23[1];
    }
    var fs = Math.max(13, 0.022 * H);
    var pw = Math.min(0.3 * W, 26 * fs);
    var gap = 0.02 * W;
    var left = PANEL.side === "left" ? Math.max(gap, scr[0] * W - pw - gap) : Math.min(W - pw - gap, (scr[0] + scr[2]) * W + gap);
    var top = Math.max(0.04 * H, Math.min(PANEL.top * H, 0.55 * H));
    var glass = Q.look !== "phone";
    var d = document.createElement("div");
    d.className = "phone-panel" + (glass ? " phone-glass" : "");
    Object.assign(d.style, {
      position: "absolute",
      left: "".concat(left, "px"),
      top: "".concat(top, "px"),
      width: "".concat(pw, "px"),
      maxHeight: "".concat(0.9 * H - top, "px"),
      overflow: "hidden",
      boxSizing: "border-box",
      padding: "".concat(0.6 * fs, "px"),
      borderRadius: "".concat(0.8 * fs, "px"),
      background: glass ? "transparent" : "rgba(14, 16, 26, .86)",
      color: "#f2f2f5",
      fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
      fontSize: "".concat(fs, "px"),
      lineHeight: "1.45",
      direction: dir(),
      display: "flex",
      flexDirection: "column",
      gap: "".concat(0.45 * fs, "px"),
      boxShadow: glass ? "none" : "0 6px 24px rgba(0,0,0,.45)"
    });
    var title = Q.pieces.find(function (p) {
      return p.title;
    });
    if (title && glass) {
      var av = 2 * fs;
      var _pic3 = title.avatar ? "<img src=\"".concat(title.avatar, "\" style=\"width:").concat(av, "px;height:").concat(av, "px;border-radius:50%;object-fit:cover;flex:none;box-shadow:0 1px 4px rgba(0,0,0,.5)\">") : "";
      d.insertAdjacentHTML("beforeend", "<div style=\"display:flex;align-items:center;justify-content:center;gap:".concat((0.5 * fs).toFixed(1), "px;padding-bottom:").concat((0.2 * fs).toFixed(1), "px;font-weight:700;font-size:1.15em;color:#fff;text-shadow:0 1px 3px rgba(0,0,0,.75)\">").concat(_pic3, "<span style=\"unicode-bidi:plaintext\">").concat(esc(title.ar || title.en || ""), "</span></div>"));
    } else if (title) {
      var _av2 = 2.2 * fs;
      var _pic4 = title.avatar ? "<img src=\"".concat(title.avatar, "\" style=\"width:").concat(_av2, "px;height:").concat(_av2, "px;border-radius:50%;object-fit:cover;flex:none\">") : "<div style=\"width:".concat(_av2, "px;height:").concat(_av2, "px;border-radius:50%;background:#3a3d4a;flex:none\"></div>");
      var en = title.en && title.en !== title.ar ? "<div style=\"font-size:.7em;opacity:.65;direction:ltr;text-align:start\">".concat(esc(title.en), "</div>") : "";
      d.insertAdjacentHTML("beforeend", "<div style=\"display:flex;align-items:center;gap:".concat((0.6 * fs).toFixed(1), "px;padding-bottom:").concat((0.4 * fs).toFixed(1), "px;border-bottom:1px solid rgba(255,255,255,.12)\">").concat(_pic4, "<div><div style=\"font-weight:700;unicode-bidi:plaintext\">").concat(esc(title.ar || title.en || ""), "</div>").concat(en, "</div></div>"));
    }
    var body = Q.pieces.filter(function (p) {
      return !p.title && (p.ar || p.avatar);
    });
    var chatty = body.some(function (p) {
      return p.role === "incoming" || p.role === "outgoing";
    });
    var listy = !chatty && (Q.list || body.filter(function (p) {
      return p.avatar || p.role === "contact" || p.role === "preview";
    }).length >= 2);
    var kind = chatty ? "chat" : listy ? "list" : "app";
    var ordered = stableOrder(Q, body, title);
    var pic = function pic(src, size, round) {
      return src ? "<img src=\"".concat(src, "\" style=\"width:").concat(size, "px;height:").concat(size, "px;border-radius:").concat(round ? "50%" : "22%", ";object-fit:cover;flex:none\">") : "";
    };
    var _iterator43 = _createForOfIteratorHelper(ordered),
      _step43;
    try {
      for (_iterator43.s(); !(_step43 = _iterator43.n()).done;) {
        var m = _step43.value;
        var text = m.pending ? "<span style=\"opacity:.55\">".concat(esc(m.ar), "</span>") : m.photo ? "📷 " + esc(m.ar) : withEmoji(m.ar, m.emoji);
        var b = document.createElement("div");
        if (kind === "list") {
          var _av3 = 2 * fs;
          Object.assign(b.style, {
            display: "flex",
            alignItems: "center",
            gap: "".concat(0.55 * fs, "px"),
            padding: "".concat(0.25 * fs, "px 0"),
            borderBottom: "1px solid rgba(255,255,255,.07)"
          });
          if (glass) Object.assign(b.style, GLASS, {
            padding: "".concat(0.3 * fs, "px ").concat(0.55 * fs, "px"),
            borderRadius: "".concat(0.55 * fs, "px"),
            borderBottom: "none",
            background: "rgba(22, 24, 34, .66)"
          });
          var name = m.name ? "<div style=\"font-weight:700;font-size:.92em\"><bdi>".concat(esc(m.name), "</bdi></div>") : "";
          var line = m.ar ? "<div style=\"opacity:.9;".concat(bidiCss(m.ar), ";white-space:pre-wrap\">").concat(text, "</div>") : "";
          b.innerHTML = "".concat(pic(m.avatar, _av3, true) || "<div style=\"width:".concat(_av3, "px;height:").concat(_av3, "px;border-radius:50%;background:#3a3d4a;flex:none\"></div>"), "<div style=\"min-width:0;flex:1\">").concat(name).concat(line, "</div>").concat(pic(m.badge, fs, false));
        } else if (kind === "app") {
          var head = m.role === "heading" || m.role === "header" || m.label;
          var card = m.boxed || m.edge || !m.label && m.bg && m.bg !== Q.screen_bg;
          Object.assign(b.style, {
            padding: card ? "".concat(0.35 * fs, "px ").concat(0.6 * fs, "px") : "".concat(0.1 * fs, "px 0"),
            borderRadius: "".concat(0.5 * fs, "px"),
            background: card ? "#2b2e3a" : "transparent",
            border: m.edge ? "1px solid ".concat(m.edge) : "none",
            fontWeight: head ? "700" : "500",
            unicodeBidi: bidi(m.ar || m.en),
            direction: lineDir(m.ar || m.en),
            whiteSpace: "pre-wrap",
            display: "flex",
            alignItems: "center",
            gap: "".concat(0.5 * fs, "px")
          });
          if (glass) Object.assign(b.style, GLASS, {
            background: card ? glassOf(m.bg, [60, 64, 80]) : "rgba(22, 24, 34, .5)",
            padding: "".concat(0.3 * fs, "px ").concat(0.6 * fs, "px"),
            boxShadow: card ? GLASS.boxShadow : "none"
          });
          b.innerHTML = "".concat(pic(m.avatar, 1.6 * fs, true), "<div style=\"flex:1\">").concat(text, "</div>").concat(pic(m.badge, fs, false));
        } else {
          var mine = m.role === "outgoing";
          var note = m.role === "note" || m.role === "heading";
          var mineBg = mine ? m.bg || "#2f7cf6" : "";
          var mineFg = mine && hexRgb(mineBg) && lumOf(hexRgb(mineBg)) > 0.6 ? "#1d1e24" : "#fff";
          Object.assign(b.style, note ? {
            alignSelf: "center",
            fontSize: ".75em",
            opacity: ".7"
          } : {
            alignSelf: mine ? "flex-end" : "flex-start",
            maxWidth: "85%",
            padding: "".concat(0.35 * fs, "px ").concat(0.6 * fs, "px"),
            borderRadius: "".concat(0.7 * fs, "px"),
            background: mine ? mineBg : "#2b2e3a",
            color: mine ? mineFg : "#eef0f4",
            unicodeBidi: bidi(m.ar || m.en),
            direction: lineDir(m.ar || m.en),
            whiteSpace: "pre-wrap"
          });
          if (glass && note) Object.assign(b.style, {
            opacity: ".85",
            color: "#fff",
            textShadow: GLASS.textShadow
          });else if (glass) Object.assign(b.style, GLASS, {
            background: mine ? glassOf(m.bg, [140, 120, 220], 3) : glassOf(m.bg, [200, 196, 190])
          });
          if (glass && m.boxed) b.style.boxShadow = "0 2px 12px rgba(0,0,0,.32), inset 0 0 0 1.5px rgba(160,180,255,.45)";
          b.innerHTML = text;
        }
        d.appendChild(b);
      }
    } catch (err) {
      _iterator43.e(err);
    } finally {
      _iterator43.f();
    }
    root.appendChild(d);
    d.scrollTop = d.scrollHeight;
    if (d.scrollHeight > d.clientHeight) {
      while (d.children.length > 2 && d.scrollHeight > d.clientHeight) d.removeChild(d.children[title ? 1 : 0]);
    }
  }
  function renderChatInPlace(root, C) {
    var W = root.clientWidth,
      H = root.clientHeight;
    if (!C || !C.ar || !W || !H) return;
    var x = C.rect[0] * W,
      y = C.rect[1] * H,
      w = C.rect[2] * W,
      h = C.rect[3] * H;
    var d = document.createElement("div");
    var fs = Math.max(11, 0.0185 * H);
    Object.assign(d.style, {
      position: "absolute",
      left: "".concat(x, "px"),
      top: "".concat(y, "px"),
      width: "".concat(w, "px"),
      minHeight: "".concat(h, "px"),
      boxSizing: "border-box",
      background: C.bg || "#c8c9cc",
      color: C.fg || "#1e1f24",
      borderRadius: "".concat(0.45 * fs, "px"),
      borderBottomLeftRadius: "0",
      padding: "".concat(0.4 * fs, "px ").concat(0.6 * fs, "px"),
      direction: dir(),
      fontFamily: "\"Noto Sans Arabic Medium\", ".concat(fonts()),
      fontSize: "".concat(fs, "px"),
      lineHeight: "1.45",
      overflow: "hidden"
    });
    var av = 1.75 * fs;
    var pic = C.avatar ? "<img src=\"".concat(C.avatar, "\" style=\"width:").concat(av, "px;height:").concat(av, "px;border-radius:50%;object-fit:cover;flex:none\">") : "";
    d.innerHTML = (C.name ? "<div style=\"display:flex;align-items:center;gap:".concat((0.45 * fs).toFixed(1), "px\">").concat(pic, "<span style=\"font-weight:700;color:").concat(C.name_fg || "#15161a", ";unicode-bidi:plaintext\">").concat(esc(C.name), "</span></div>") : "") + "<div style=\"unicode-bidi:plaintext;white-space:pre-wrap\">".concat(withEmoji(C.ar, C.emoji), "</div>");
    root.appendChild(d);
    if (d.offsetHeight > h) d.style.top = "".concat(y + h - d.offsetHeight, "px");
  }
  return {
    _phone: {
      PHONE_BOX: PHONE_BOX,
      PHONE_FIT: PHONE_FIT,
      PHONE_QUAD: PHONE_QUAD
    },
    STEADY: STEADY,
    steady: steady,
    setLang: setLang,
    styleOf: styleOf,
    esc: esc,
    segHtml: segHtml,
    rectFor: rectFor,
    alignOf: alignOf,
    anchor: anchor,
    renderBox: renderBox,
    renderScreen: renderScreen,
    matchedPx: matchedPx,
    placeUnderText: placeUnderText,
    atText: atText,
    placeAtText: placeAtText,
    look: look,
    COVER: COVER,
    fxOf: fxOf,
    coverLook: coverLook,
    drawLine: drawLine,
    ridePlace: ridePlace,
    measureBox: measureBox,
    renderPhone: renderPhone,
    renderPhoneInPlace: renderPhoneInPlace,
    renderPhonePanel: renderPhonePanel,
    renderChatInPlace: renderChatInPlace,
    phoneAnchor: phoneAnchor,
    picturePainted: picturePainted,
    pictureStopped: pictureStopped,
    _inplace: INPLACE,
    _sync: SYNC,
    renderButtons: renderButtons,
    COVER_MATCH: COVER_MATCH,
    coverMatch: coverMatch,
    FOLLOW: FOLLOW,
    followLook: followLook,
    renderHelp: renderHelp
  };
}();
