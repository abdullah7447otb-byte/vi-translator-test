//! Live translations on other devices: a small read-only web page on the home network
//! (http://<this device>:<port>/, ui/live.html), for a phone, tablet or another computer, served by
//! the same server as the TV page (tv_server.rs) — the desktop's, or a phone's `TvServer`.
//!
//! It serves only the page, its fonts and drawing code, the list of recent translations and, when
//! the settings allow it, a few switches ("Allow changes from that page") and snapshots: never
//! settings beyond those, or the picture.

use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::config::Config;
use crate::live::Live;
use crate::net::{Request, lan_ip, respond};
use crate::snapshot::Snapshot;
use crate::{Paths, Sink};

/// What the page needs from its host: the settings and what's shown, where the settings are saved,
/// where events go ("lan-control", "config", "snapshot"), and how a snapshot is made.
pub struct LivePage {
    pub cfg: Arc<Mutex<Config>>,
    pub live: Arc<Live>,
    pub paths: Paths,
    pub sink: Arc<dyn Sink>,
    pub snapshot: Box<dyn Fn() -> anyhow::Result<Snapshot> + Send + Sync>,
    /// the translation memory, for a line corrected on the page (none: no corrections there)
    pub memory: Option<Arc<Mutex<crate::memory::Memory>>>,
}

/// How long a `live.json?wait=1` waits for a new line before answering with none.
const LONG_POLL: std::time::Duration = std::time::Duration::from_secs(20);

#[derive(Serialize, Clone, Debug)]
pub struct LanInfo {
    pub enabled: bool,
    pub running: bool,
    pub url: Option<String>,
    /// QR code of the address, as SVG
    pub qr: Option<String>,
    /// why the page isn't running although it's on (the port is taken …)
    pub error: Option<String>,
    /// the pairing code a device types before it may change anything (while changes are allowed)
    pub code: Option<String>,
}

/// The device a request came from, by its address.
fn peer(s: &TcpStream) -> String {
    s.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default()
}

/// Wrong pairing codes in a row from each device (its address), and until when that device's codes are not
/// listened to: five wrong ones close the door to it for a minute, so the million codes can't be tried one after
/// another — and one device guessing never shuts out another that is paired. No code at all is not a guess.
static WRONG: Mutex<Option<HashMap<String, (u8, Option<std::time::Instant>)>>> = Mutex::new(None);
const WRONG_MAX: u8 = 5;
const WRONG_REST: std::time::Duration = std::time::Duration::from_secs(60);

/// Whether a change asked for by `who` with `given` as its code goes through: Err with the answer's status and
/// words otherwise. (`now` given so a test needn't wait.)
pub fn paired(who: &str, code: &str, given: &str, now: std::time::Instant) -> Result<(), (&'static str, &'static str)> {
    const NEEDED: (&str, &str) = ("401 Unauthorized", "The pairing code is needed: it is shown in the app, under Show on.");
    let mut all = WRONG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let all = all.get_or_insert_with(HashMap::new);
    // (devices long gone are forgotten)
    if all.len() > 256 {
        all.retain(|_, (_, until)| until.is_some_and(|u| now < u));
    }
    let w = all.entry(who.to_string()).or_insert((0, None));
    if let Some(until) = w.1 {
        if now < until {
            return Err(("429 Too Many Requests", "Too many wrong codes. Wait a minute."));
        }
        *w = (0, None);
    }
    if given.is_empty() {
        return Err(NEEDED);
    }
    // (compared whole, without stopping at the first wrong digit)
    let same = code.len() == 6 && given.len() == code.len() && code.bytes().zip(given.bytes()).fold(0u8, |d, (a, b)| d | (a ^ b)) == 0;
    if same {
        all.remove(who);
        return Ok(());
    }
    w.0 += 1;
    if w.0 >= WRONG_MAX {
        *w = (0, Some(now + WRONG_REST));
    }
    Err(NEEDED)
}

/// The page's address (with a QR code of it) while it's on and served.
pub fn info(c: &Config, live: &Live) -> LanInfo {
    let running = live.lan_running.load(Ordering::Relaxed);
    let url = (c.lan_page && running).then(|| lan_ip().map(|ip| format!("http://{ip}:{}/", c.lan_port))).flatten();
    let qr = url.as_ref().and_then(|u| {
        let code = qrcode::QrCode::new(u.as_bytes()).ok()?;
        Some(code.render::<qrcode::render::svg::Color>().min_dimensions(180, 180).quiet_zone(true).build())
    });
    let error = (c.lan_page && !running).then(|| live.lan_error.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()).flatten();
    LanInfo { enabled: c.lan_page, running, url, qr, error, code: (c.lan_page && c.lan_control).then(|| c.lan_code.clone()) }
}

impl LivePage {
    /// The line `id` of the list is `ar` (see `correct_line`).
    fn correct(&self, id: u64, ar: &str) -> Option<serde_json::Value> {
        correct_line(&self.cfg, &self.live, &*self.sink, self.memory.as_ref(), id, ar)
    }

    /// The page's routes (after the host check, and the TV routes). `serve` answers with one of the
    /// page's files by name ("live.html"). The stream back when the request is for something else.
    pub fn route(&self, req: &Request, s: TcpStream, serve: &dyn Fn(TcpStream, &str)) -> Option<TcpStream> {
        let (cfg, shared) = (&*self.cfg, &*self.live);
        let (path, query) = (req.path.as_str(), req.query.as_str());
        match path {
            "/" | "/live" => serve(s, "live.html"),
            "/manifest.webmanifest" | "/icon-180.png" | "/icon-512.png" => serve(s, path.trim_start_matches('/')),
            "/live.json" => {
                let after: u64 = query.split('&').find_map(|kv| kv.strip_prefix("after=")).and_then(|v| v.parse().ok()).unwrap_or(0);
                // (`wait=1`: answered as soon as a new line is there, or after LONG_POLL with none — the
                // page then has each line the moment it's ready, not up to 700 ms later)
                let wait = query.split('&').any(|kv| kv == "wait=1");
                let newer = || -> Vec<serde_json::Value> {
                    shared.live_log.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().filter(|l| l["id"].as_u64().unwrap_or(0) > after).cloned().collect()
                };
                // (the phone's chat on the game's screen now, for the page's chat view: sent when it
                // changed since `ph`, the version the page has; a change answers the long poll too)
                let have_phone: u64 = query.split('&').find_map(|kv| kv.strip_prefix("ph=")).and_then(|v| v.parse().ok()).unwrap_or(0);
                let phone_now = || -> (u64, Option<serde_json::Value>) {
                    let p = shared.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().map(chat_view);
                    let h = p.as_ref().map(|v| {
                        use std::hash::{Hash, Hasher};
                        let mut x = std::collections::hash_map::DefaultHasher::new();
                        v.to_string().hash(&mut x);
                        x.finish() | 1
                    });
                    (h.unwrap_or(0), p)
                };
                let started = std::time::Instant::now();
                let mut lines = newer();
                let mut phone = phone_now();
                // (a line id below `after`: the app started again, its ids with it — answered at once)
                let restarted = shared.live_seq.load(Ordering::Relaxed) < after;
                while wait && lines.is_empty() && phone.0 == have_phone && !restarted && started.elapsed() < LONG_POLL {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                    lines = newer();
                    phone = phone_now();
                }
                let live = !shared.live_off.load(Ordering::Relaxed);
                // ("run": new each time the app starts; line ids start again then, and the page with it)
                let (snap, control, ui) = {
                    let c = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    (c.snap_lan, c.lan_control.then(|| self.controls(&c)), c.ui_lang.clone())
                };
                // ("ui": the app's own interface language, which the page takes for its buttons and notices)
                let (ph, chat) = phone;
                let body = serde_json::json!({ "ph": ph, "phone": if ph != have_phone { chat } else { None }, "run": crate::net::build_id(), "lang": shared.live_lang.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone(), "lines": lines, "live": live, "snap": snap, "control": control, "ui": ui, "perf": crate::perf::perf_status() });
                respond(s, "200 OK", "application/json; charset=utf-8", body.to_string().as_bytes());
            }
            "/common.js" => serve(s, "common.js"),
            "/snapshot.js" => serve(s, "snapshot.js"),
            // the interface's words, in the app's languages (for the page's own text)
            "/i18n.js" => serve(s, "i18n.js"),
            p if p.starts_with("/i18n/") && p.ends_with(".js") && p[6..p.len() - 3].chars().all(|c| c.is_ascii_alphanumeric() || c == '-') && p.len() <= 20 => {
                serve(s, p.trim_start_matches('/'))
            }
            // a switch changed on this page (a POST from its own address, when the app allows it):
            // {"what": "overlays" | "live" | "area" | "page" | "lang", "id": "...", "on": true}
            "/control" if req.method == "POST" && req.origin == format!("http://{}", req.host) => {
                let Ok(v) = serde_json::from_slice::<serde_json::Value>(&req.body) else {
                    respond(s, "400 Bad Request", "text/plain", b"bad request");
                    return None;
                };
                let (what, id, on) = (v["what"].as_str().unwrap_or(""), v["id"].as_str().unwrap_or(""), v["on"].as_bool());
                let Some(on) = on else {
                    respond(s, "400 Bad Request", "text/plain", b"bad request");
                    return None;
                };
                let mut c = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if !c.lan_control {
                    respond(s, "403 Forbidden", "text/plain; charset=utf-8", b"Changes from this page are switched off in Barqawi.");
                    return None;
                }
                if let Err((status, why)) = paired(&peer(&s), &c.lan_code, v["code"].as_str().unwrap_or(""), std::time::Instant::now()) {
                    respond(s, status, "text/plain; charset=utf-8", why.as_bytes());
                    return None;
                }
                let ok = match what {
                    "overlays" => {
                        c.overlays_enabled = on;
                        true
                    }
                    "lang" if crate::langs::LANGS.iter().any(|l| l.code == id) => {
                        c.target_lang = id.to_string();
                        true
                    }
                    "live" => {
                        c.live_translations = on;
                        shared.live_off.store(!on, Ordering::Relaxed);
                        true
                    }
                    // (only the profile's own areas, and the switches its game's script declares)
                    "area" if c.areas.iter().any(|a| a.id == id) => c.set_shown("area", id, on),
                    "page" if crate::pagescript::options_for(&c.game(), &self.paths.data).iter().any(|o| o.id == id) => c.set_shown("page", id, on),
                    _ => false,
                };
                if !ok {
                    respond(s, "404 Not Found", "text/plain", b"not found");
                    return None;
                }
                let _ = c.save(&self.paths.config);
                // (the app's window keeps its own copy of the settings: told, so its next save doesn't undo this)
                self.sink.emit(
                    "lan-control",
                    serde_json::json!({
                        "overlays_enabled": c.overlays_enabled, "live_translations": c.live_translations, "shown": c.shown, "target_lang": c.target_lang,
                        "profile": c.profile, "areas": c.areas.iter().map(|a| (a.id.clone(), a.enabled)).collect::<std::collections::BTreeMap<_, _>>(),
                        "more": c.profile_opts.more,
                    }),
                );
                self.sink.emit("config", serde_json::to_value(c.redacted()).unwrap_or_default());
                respond(s, "200 OK", "application/json; charset=utf-8", self.controls(&c).to_string().as_bytes())
            }
            // a line corrected on this page (a POST from its own address, when the app allows changes
            // from it): {"id": <the line's id>, "ar": "the right translation"}. It goes into the
            // translation memory as the player's own (above every other translation, never replaced),
            // and on screen at once if the line is still up.
            "/correct" if req.method == "POST" && req.origin == format!("http://{}", req.host) => {
                if !cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).lan_control {
                    respond(s, "403 Forbidden", "text/plain; charset=utf-8", b"Changes from this page are switched off in Barqawi.");
                    return None;
                }
                let v: serde_json::Value = serde_json::from_slice(&req.body).unwrap_or_default();
                let code = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).lan_code.clone();
                if let Err((status, why)) = paired(&peer(&s), &code, v["code"].as_str().unwrap_or(""), std::time::Instant::now()) {
                    respond(s, status, "text/plain; charset=utf-8", why.as_bytes());
                    return None;
                }
                let (Some(id), Some(ar)) = (v["id"].as_u64(), v["ar"].as_str().map(str::trim).filter(|a| !a.is_empty() && a.chars().count() <= 500)) else {
                    respond(s, "400 Bad Request", "text/plain", b"bad request");
                    return None;
                };
                match self.correct(id, ar) {
                    Some(line) => respond(s, "200 OK", "application/json; charset=utf-8", line.to_string().as_bytes()),
                    None => respond(s, "404 Not Found", "text/plain; charset=utf-8", b"That line isn't in the list any more."),
                }
            }
            // a snapshot (the whole picture translated), asked for by this page (a POST from its own
            // address: another website can't make one), when the app allows it
            "/snapshot" if req.method == "POST" && req.origin == format!("http://{}", req.host) => {
                if !cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).snap_lan {
                    respond(s, "403 Forbidden", "text/plain; charset=utf-8", b"Snapshots from this page are switched off in Barqawi.");
                    return None;
                }
                match (self.snapshot)() {
                    Ok(snap) => {
                        // (the app keeps it and shows it in its Snapshot tab)
                        self.sink.emit("snapshot", serde_json::to_value(&snap).unwrap_or_default());
                        respond(s, "200 OK", "application/json; charset=utf-8", serde_json::to_string(&snap).unwrap_or_default().as_bytes())
                    }
                    Err(e) => respond(s, "500 Internal Server Error", "text/plain; charset=utf-8", format!("{e:#}").as_bytes()),
                }
            }
            // the pages' fonts and nothing else
            p if p.starts_with("/fonts/") && !p.contains("..") || p == "/fonts.css" => serve(s, p.trim_start_matches('/')),
            _ => return Some(s),
        }
        None
    }

    /// What the page can switch: the overlays, the live translations, the profile's read areas and
    /// its game's pages (with each one's state).
    pub fn controls(&self, c: &Config) -> serde_json::Value {
        let opts = crate::pagescript::options_for(&c.game(), &self.paths.data);
        serde_json::json!({
            // the language the game is translated into, and the ones it can be
            "lang": c.target_lang,
            "langs": crate::langs::LANGS.iter().map(|l| serde_json::json!({ "code": l.code, "name": l.name, "native": l.native })).collect::<Vec<_>>(),
            "overlays": c.overlays_enabled,
            "live": c.live_translations,
            "areas": c.areas.iter().map(|a| serde_json::json!({ "id": a.id, "name": a.name, "on": a.enabled })).collect::<Vec<_>>(),
            // (a page's name as the script gives it: text, or {"en": …, "ar": …} for the page to pick from)
            "pages": opts.iter().map(|o| serde_json::json!({ "id": o.id, "name": o.name, "on": crate::pagescript::option_on(&opts, &c.profile_opts.more, &o.id) })).collect::<Vec<_>>(),
        })
    }
}

/// A correction's Arabic as segments: each 🎮 (the page's icon, kept or moved by the player) is
/// the line's next icon slot, so the corrected line still shows the game's own buttons.
pub fn corrected_segments(ar: &str) -> crate::translate::Segments {
    let mut out: crate::translate::Segments = Vec::new();
    for (n, part) in ar.split('🎮').enumerate() {
        if n > 0 {
            out.push(("🎮".into(), Some(format!("icon:{n}"))));
        }
        if !part.is_empty() {
            out.push((part.to_string(), None));
        }
    }
    out
}

/// The game phone's screen as the page's chat view shows it: its messages top to bottom, each
/// with its side (the player's own on the right, as on the phone), its sender and its Arabic; the
/// chat's title; a chat list's rows with their pictures; a "New messages" line as a divider. None
/// of the picture's own positions.
pub fn chat_view(phone: &serde_json::Value) -> serde_json::Value {
    let nums = |v: &serde_json::Value| v.as_array().map(|a| a.iter().filter_map(|v| v.as_f64()).collect::<Vec<_>>()).unwrap_or_default();
    let screen = nums(&phone["screen"]);
    let (sx, sw) = if screen.len() == 4 { (screen[0], screen[2].max(1e-6)) } else { (0.0, 1.0) };
    // (a bubble's colour as blue minus red: the player's own are bluer than the rest, whatever
    // light the phone is in)
    let blue = |p: &serde_json::Value| -> Option<f64> {
        let h = p["bg"].as_str()?.strip_prefix('#')?;
        let c = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok().map(f64::from);
        Some(c(4)? - c(0)?)
    };
    let mut title = String::new();
    let mut msgs: Vec<(Vec<f64>, &serde_json::Value)> = Vec::new();
    for p in phone["pieces"].as_array().into_iter().flatten() {
        let r = nums(&p["rect"]);
        if r.len() != 4 {
            continue;
        }
        let ar = p["ar"].as_str().unwrap_or("").trim();
        if p["title"].as_bool() == Some(true) {
            if title.is_empty() {
                title = ar.to_string();
            }
            continue;
        }
        if !ar.is_empty() {
            msgs.push((r, p));
        }
    }
    let mut tints: Vec<f64> = msgs.iter().filter_map(|(_, p)| blue(p)).collect();
    tints.sort_by(f64::total_cmp);
    let usual = (tints.len() >= 3).then(|| tints[tints.len() / 2]);
    let mut items: Vec<(f64, serde_json::Value)> = Vec::new();
    for (r, p) in msgs {
        let (left, right) = ((r[0] - sx) / sw, (sx + sw - r[0] - r[2]) / sw);
        let mid = left + r[2] / sw / 2.0;
        let en = p["en"].as_str().unwrap_or("");
        // ("New messages", a day: short, alone in the middle, no bubble round it)
        let divider = (mid - 0.5).abs() < 0.06 && r[2] / sw < 0.45 && en.split_whitespace().count() <= 3 && p["box_uv"].is_null();
        // (the phone's own rules first, phone_chat: incoming / outgoing / note; a message leaning
        // on neither side, or none known, goes by its colour)
        let role = p["role"].as_str().unwrap_or("");
        let divider = divider || role == "note";
        let me = match role {
            "outgoing" => true,
            "incoming" | "note" | "header" | "contact" | "preview" | "heading" | "home" => false,
            _ => match (usual, blue(p)) {
                (Some(u), Some(b)) => b - u > 15.0,
                _ => left > right * 2.0 && left > 0.08,
            },
        };
        items.push((
            r[1],
            serde_json::json!({
                "ar": p["ar"].as_str().unwrap_or("").trim(),
                "en": p["en"],
                "name": p["name"],
                "me": me && !divider,
                "divider": divider,
                "pending": p["pending"].as_bool() == Some(true),
                "avatar": p["avatar"],
                // (the emoji drawn in the message, as pictures from the phone)
                "emoji": p["emoji"],
            }),
        ));
    }
    items.sort_by(|a, b| a.0.total_cmp(&b.0));
    serde_json::json!({ "title": title, "list": phone["list"].as_bool() == Some(true), "items": items.into_iter().map(|(_, v)| v).collect::<Vec<_>>() })
}


/// The line `id` of the live list is `ar`: into the memory as the player's, in the list, and on screen
/// if it's still up there. The line as the list now has it (None: no such line any more).
pub fn correct_line(cfg: &Mutex<Config>, live: &Live, sink: &dyn Sink, memory: Option<&Arc<Mutex<crate::memory::Memory>>>, id: u64, ar: &str) -> Option<serde_json::Value> {
    let (area, en) = {
        let log = live.live_log.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let l = log.iter().find(|l| l["id"].as_u64() == Some(id))?;
        (l["area"].as_str()?.to_string(), l["en"].as_str()?.to_string())
    };
    let segs = corrected_segments(ar);
    if let Some(m) = memory {
        let lang = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).target_lang.clone();
        let mut m = m.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if m.lang() == lang {
            m.put(&en, &segs, "player");
        }
    }
    crate::vlog!("[lan] corrected: {en:?} -> {ar:?}");
    // the list: this line, and any other line of the same English
    let mut out = None;
    for l in live.live_log.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter_mut() {
        if l["en"].as_str() == Some(en.as_str()) {
            l["text"] = serde_json::json!(ar);
            l["segs"] = serde_json::json!([[ar, null]]);
            l["corrected"] = serde_json::json!(true);
            if l["id"].as_u64() == Some(id) {
                out = Some(l.clone());
            }
        }
    }
    // on screen now: shown corrected at once (the overlays, the TV and OBS pages)
    let shown = {
        let mut shown = live.shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        shown.get_mut(&area).filter(|ev| ev["en"].as_str() == Some(en.as_str())).map(|ev| {
            ev["segments"] = serde_json::json!([[ar, null]]);
            ev.clone()
        })
    };
    if let Some(ev) = shown {
        sink.emit("translation", ev);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chat_view_is_the_messages_in_order_with_their_side() {
        let phone = serde_json::json!({
            "screen": [0.4, 0.2, 0.2, 0.6],
            "list": false,
            "pieces": [
                { "rect": [0.47, 0.50, 0.12, 0.04], "ar": "وينك؟", "en": "Where are you?" },
                { "rect": [0.42, 0.22, 0.16, 0.03], "ar": "لوسيا", "title": true },
                { "rect": [0.41, 0.30, 0.10, 0.04], "ar": "تعال المطعم", "en": "Come to the diner", "name": "جيسون" },
                { "rect": [0.41, 0.40, 0.10, 0.04], "ar": "", "en": "" },
                { "rect": [0.475, 0.45, 0.05, 0.02], "ar": "رسائل جديدة", "en": "New messages" },
            ],
        });
        let v = chat_view(&phone);
        assert_eq!(v["title"], "لوسيا");
        let items = v["items"].as_array().cloned().unwrap_or_default();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0]["ar"], "تعال المطعم");
        assert_eq!(items[0]["me"], false);
        assert_eq!(items[1]["divider"], true);
        assert_eq!(items[2]["ar"], "وينك؟");
        assert_eq!(items[2]["me"], true);
    }

    #[test]
    fn a_corrected_line_with_icons_keeps_them_and_its_memory_entry() {
        let segs = corrected_segments("اضغط 🎮 ثم 🎮 للدخول");
        let icons: Vec<_> = segs.iter().filter(|(_, c)| c.as_deref().is_some_and(|c| c.starts_with("icon:"))).collect();
        assert_eq!(icons.len(), 2);
        assert_eq!(crate::memory::slot_text(&segs), "اضغط {1} ثم {2} للدخول");
        // (the live list's English, "Press 🎮 then 🎮 to enter", is the game's line's key)
        assert_eq!(crate::memory::key_of("Press 🎮 then 🎮 to enter."), crate::memory::key_of("Press ⟦1⟧ then ⟦2⟧ to enter."));
        assert_eq!(corrected_segments("بدون أيقونات"), vec![("بدون أيقونات".to_string(), None)]);
    }

    #[test]
    fn the_players_own_bubble_is_the_bluer_one() {
        // (GTA VI's chat with Donnie at sunset, as the app reads it: the player's message is bluish)
        let phone = serde_json::json!({
            "screen": [0.591, 0.156, 0.238, 0.7],
            "pieces": [
                { "rect": [0.621, 0.265, 0.121, 0.068], "ar": "لكرفاني! فاهم؟", "en": "TO MY TRAILER! Comprendo?", "bg": "#cbb3b2" },
                { "rect": [0.651, 0.354, 0.119, 0.03], "ar": "بيت دوني", "en": "Casa De Donnie", "bg": "#cdb3b5" },
                { "rect": [0.639, 0.436, 0.141, 0.069], "ar": "وصّلت لك الأغراض", "en": "Dropped that stuff off for you", "bg": "#bdb1c2" },
                { "rect": [0.653, 0.594, 0.105, 0.027], "ar": "رسالة جديدة", "en": "New message", "bg": "#d0b7b6" },
                { "rect": [0.625, 0.661, 0.151, 0.139], "ar": "مشكور يا صاحبي!", "en": "Thx amigo!", "bg": "#cfb6b5", "box_uv": [0, 0, 1, 1] },
            ],
        });
        let v = chat_view(&phone);
        let items = v["items"].as_array().cloned().unwrap_or_default();
        let me: Vec<bool> = items.iter().map(|i| i["me"].as_bool() == Some(true)).collect();
        let div: Vec<bool> = items.iter().map(|i| i["divider"].as_bool() == Some(true)).collect();
        assert_eq!(me, vec![false, false, true, false, false]);
        assert_eq!(div, vec![false, false, false, true, false]);
    }

    #[test]
    fn a_change_needs_the_pairing_code_and_guessing_is_shut_out() {
        let t0 = std::time::Instant::now();
        assert!(paired("a", "123456", "123456", t0).is_ok());
        assert_eq!(paired("a", "123456", "", t0).unwrap_err().0, "401 Unauthorized", "no code: no change");
        assert!(paired("a", "", "", t0).is_err() && paired("a", "", "000000", t0).is_err(), "no code made yet: nothing matches it");
        for _ in 0..20 {
            assert_eq!(paired("guest", "123456", "", t0).unwrap_err().0, "401 Unauthorized", "asking without a code is not a guess, however often");
        }
        for _ in 0..WRONG_MAX {
            assert_eq!(paired("guest", "123456", "000000", t0).unwrap_err().0, "401 Unauthorized");
        }
        assert_eq!(paired("guest", "123456", "123456", t0).unwrap_err().0, "429 Too Many Requests", "five wrong: even the right one waits");
        assert!(paired("owner", "123456", "123456", t0).is_ok(), "another device is not shut out by the one that guessed");
        assert!(paired("guest", "123456", "123456", t0 + WRONG_REST).is_ok(), "and is taken again after the minute");
        // the code is made when changes are first allowed, and never leaves with the settings other pages get
        let mut c = Config::default();
        c.normalize();
        assert!(c.lan_code.is_empty());
        c.lan_control = true;
        c.normalize();
        assert!(c.lan_code.len() == 6 && c.lan_code.bytes().all(|b| b.is_ascii_digit()), "{}", c.lan_code);
        let kept = c.lan_code.clone();
        c.normalize();
        assert_eq!(c.lan_code, kept, "the same code from then on");
        assert!(c.redacted().lan_code.is_empty());
    }

    #[test]
    fn qr_code_for_the_address() {
        let c = Config { lan_page: true, ..Config::default() };
        let live = Live::default();
        live.lan_running.store(true, Ordering::Relaxed);
        let i = info(&c, &live);
        if i.url.is_some() {
            assert!(i.qr.as_deref().is_some_and(|s| s.starts_with("<?xml") || s.contains("<svg")));
        }
        let off = info(&Config::default(), &live);
        assert!(off.url.is_none() && off.qr.is_none());
    }
}
