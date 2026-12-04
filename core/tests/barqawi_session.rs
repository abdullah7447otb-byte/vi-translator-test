//! The play session, automated: the real engine (reader, translator and presenter threads) fed a sequence of
//! frames by a stand-in reader that returns noisy readings — a letter off now and then, a frame with nothing, a line
//! read twice — with a stand-in translator on a local port that takes 300 ms, fails one request in ten and answers
//! empty now and then. What the windows would have been told is timed against what the "game" showed. The complaint
//! this guards: the translation disappearing, blinking, or never coming while the English is up.
#![allow(dead_code, clippy::all)]

//! The missing "play session" test: a scripted sequence of subtitle lines fed to the real engine
//! (engine::start + Reader::step with Input::Areas: the host-read seam), a fake translator over HTTP
//! (LibreTranslate protocol) that is slow, fails and sometimes answers empty; what the sink was told
//! to show and clear, on a timeline.
/// A small generator with a fixed seed.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len() as u64) as usize]
    }
    pub fn chance(&mut self, pct: u64) -> bool {
        self.below(100) < pct
    }
}
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vi_translator_core as core;
use core::engine::{self, AreaRead, Input};
use core::ocr::{Crop, Word};

pub struct FakeTr {
    pub port: u16,
    pub requests: Arc<AtomicU64>,
    pub failed: Arc<AtomicU64>,
    pub empty: Arc<AtomicU64>,
    pub asked: Arc<Mutex<Vec<(Instant, String)>>>,
}

/// A LibreTranslate-compatible server: `delay_ms` per request, `fail_pct` answered HTTP 500, `empty_pct` answered "".
pub fn fake_translator(delay_ms: u64, fail_pct: u64, empty_pct: u64) -> FakeTr {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let (requests, failed, empty) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (rq, fl, em, ak) = (requests.clone(), failed.clone(), empty.clone(), asked.clone());
    std::thread::spawn(move || {
        let rng = Arc::new(Mutex::new(Rng(0xABCDEF12345)));
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let (rq, fl, em, ak, rng) = (rq.clone(), fl.clone(), em.clone(), ak.clone(), rng.clone());
            std::thread::spawn(move || {
                let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
                let mut buf = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    // one request: headers, then Content-Length bytes
                    let head_end = loop {
                        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            break Some(p + 4);
                        }
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => break None,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    };
                    let Some(he) = head_end else { return };
                    let head = String::from_utf8_lossy(&buf[..he]).to_lowercase();
                    let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    while buf.len() < he + len {
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    }
                    let body: serde_json::Value = serde_json::from_slice(&buf[he..he + len]).unwrap_or_default();
                    buf.drain(..he + len);
                    let is_get = head.starts_with("get");
                    let qs: Vec<String> = match &body["q"] {
                        serde_json::Value::Array(a) => a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect(),
                        serde_json::Value::String(x) => vec![x.clone()],
                        _ => vec![],
                    };
                    let (roll_f, roll_e) = {
                        let mut r = rng.lock().unwrap();
                        (r.below(100), r.below(100))
                    };
                    if !is_get {
                        rq.fetch_add(1, Ordering::Relaxed);
                        for q in &qs {
                            ak.lock().unwrap().push((Instant::now(), q.clone()));
                        }
                        std::thread::sleep(Duration::from_millis(delay_ms));
                    }
                    let (code, out) = if is_get {
                        ("200 OK", serde_json::json!([{ "code": "en", "name": "English" }, { "code": "ar", "name": "Arabic" }]).to_string())
                    } else if roll_f < fail_pct {
                        fl.fetch_add(1, Ordering::Relaxed);
                        ("500 Internal Server Error", "{\"error\":\"on purpose\"}".to_string())
                    } else {
                        let tr: Vec<String> = qs
                            .iter()
                            .map(|q| {
                                if roll_e < empty_pct {
                                    em.fetch_add(1, Ordering::Relaxed);
                                    String::new()
                                } else {
                                    // (each line its own Arabic, as a real translator's: two lines with the same number of
                                    // words had the same "translation", and the engine — rightly — takes a reading whose
                                    // remembered Arabic is the Arabic up for the line up, not a new line to show)
                                    let h = q.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
                                    let tag: String = (0..4).map(|i| char::from_u32(0x0628 + ((h >> (i * 8)) % 20) as u32).unwrap_or('ب')).collect();
                                    format!("ترجمة {} {tag}", q.split_whitespace().count())
                                }
                            })
                            .collect();
                        ("200 OK", if body["q"].is_array() { serde_json::json!({ "translatedText": tr }) } else { serde_json::json!({ "translatedText": tr.first().cloned().unwrap_or_default() }) }.to_string())
                    };
                    let resp = format!("HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{out}", out.len());
                    if s.write_all(resp.as_bytes()).is_err() {
                        return;
                    }
                }
            });
        }
    });
    FakeTr { port, requests, failed, empty, asked }
}

pub struct Capture(pub Mutex<Vec<(Instant, String, serde_json::Value)>>);
impl core::Sink for Capture {
    fn emit(&self, event: &str, payload: serde_json::Value) {
        self.0.lock().unwrap().push((Instant::now(), event.to_string(), payload));
    }
}

pub fn context(tr_port: u16, tag: &str) -> (engine::Context, Arc<Capture>, std::path::PathBuf) {
    let mut cfg = core::config::Config::default();
    cfg.target_lang = "ar".into();
    cfg.engine_auto = false;
    cfg.engine = "libre".into();
    cfg.libre_url = format!("http://127.0.0.1:{tr_port}");
    let tmp = std::env::temp_dir().join(format!("audit-session-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let sink = Arc::new(Capture(Mutex::new(Vec::new())));
    let ctx = engine::Context {
        cfg: Arc::new(Mutex::new(cfg.clone())),
        live: Arc::new(core::live::Live::default()),
        memory: Arc::new(Mutex::new(core::memory::Memory::load(tmp.clone(), &cfg.target_lang))),
        sink: sink.clone(),
        paths: core::sync::Paths { data: tmp.clone(), db: tmp.clone(), config: tmp.join("config.json") },
    };
    (ctx, sink, tmp)
}

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:").and_then(|v| v.split_whitespace().next()).and_then(|v| v.parse().ok()))).unwrap_or(0)
}

const SUBJ: &[&str] = &["We", "You", "They", "I", "The cops", "Those guys", "My brother", "The boss", "Your friend", "Everybody"];
const VERB: &[&str] = &["need to", "should", "can not", "will", "must", "want to", "have to", "might", "never", "always"];
const ACT: &[&str] = &["leave the city", "find the money", "call the lawyer", "steal a boat", "watch the road", "open the gate", "start the engine", "check the trunk", "hide the truck", "cross the bridge", "meet the dealer", "follow the van"];
const TAIL: &[&str] = &["tonight.", "right now.", "before sunrise.", "without them.", "again.", "for real.", "this time.", "tomorrow morning."];
const NAMES: &[&str] = &["Jason", "Lucia", "Cal", "Boobie", "Raul", "Brian"];

/// An instruction as the game writes them at the bottom of the picture: a sentence, nobody's name before it.
fn make_instruction(r: &mut Rng) -> String {
    // (no word of two letters: the stand-in picture draws a word as a plain block, and a block as wide as it is
    // tall is what the game's button icons look like — the engine rightly takes it for one)
    const DO: &[&str] = &["Drive toward", "Walk toward", "Follow the truck toward", "Take the boat toward", "Bring the car near", "Head back toward", "Meet the crew near", "Lose the cops near"];
    const PLACE: &[&str] = &["the docks", "the marina", "the airport", "the hotel", "the bridge", "the garage", "the beach", "the station"];
    const HOW: &[&str] = &["before sunrise.", "without being seen.", "and then stop.", "and wait there.", "with the lights off.", "and park behind the wall."];
    format!("{} {} {}", r.pick(DO), r.pick(PLACE), r.pick(HOW))
}

fn make_line(r: &mut Rng, k: usize) -> String {
    let body = format!("{} {} {} {}", r.pick(SUBJ), r.pick(VERB), r.pick(ACT), r.pick(TAIL));
    // (every fifth line a short thing said: "No.", "Go!", "Hey!")
    if k % 5 == 4 {
        return ["No.", "Go!", "Hey!", "Why?", "Oh no!"][k / 5 % 5].to_string();
    }
    if k % 3 == 0 { format!("{}: {}", r.pick(NAMES), body) } else { body }
}

/// The subtitle area's crop with the line's words in it (white blocks on dark), centred in the picture.
fn area_read(area: &core::config::Area, fw: u32, fh: u32, text: &str, noise: Option<&str>, sure: bool) -> AreaRead {
    let (cw, ch) = (((area.w.min(1.0 - area.x)) * fw as f64) as u32, ((area.h.min(1.0 - area.y)) * fh as f64) as u32);
    let mut rgba = vec![0u8; (cw * ch * 4) as usize];
    for px in rgba.chunks_exact_mut(4) {
        px.copy_from_slice(&[24, 28, 30, 255]);
    }
    let shown = noise.unwrap_or(text);
    let toks: Vec<&str> = shown.split_whitespace().collect();
    let (lh, cwid) = (34u32, 17u32);
    let total: u32 = toks.iter().map(|t| t.chars().count() as u32 * cwid + cwid).sum();
    // centred in the frame: the crop starts at area.x
    let cx0 = (area.x * fw as f64) as i64;
    let mut x = (fw as i64 / 2 - total as i64 / 2 - cx0).max(2) as u32;
    let y = ch.saturating_sub(lh + 30);
    let mut words = Vec::new();
    for t in toks {
        let w = t.chars().count() as u32 * cwid;
        if x + w + 2 >= cw {
            break;
        }
        for yy in y + 4..(y + lh - 4).min(ch) {
            for xx in x..x + w {
                if (xx + yy) % 3 != 0 {
                    let i = ((yy * cw + xx) * 4) as usize;
                    rgba[i..i + 3].copy_from_slice(&[240, 240, 240]);
                }
            }
        }
        words.push(Word { text: t.to_string(), rect: (x, y, w, lh), line: 0 });
        x += w + cwid;
    }
    AreaRead { crop: Crop { w: cw, h: ch, rgba }, words, sure }
}

fn noisy(r: &mut Rng, text: &str) -> String {
    let mut c: Vec<char> = text.chars().collect();
    if c.is_empty() {
        return String::new();
    }
    for _ in 0..1 + r.below(2) {
        let i = r.below(c.len() as u64) as usize;
        if c[i].is_alphabetic() {
            c[i] = *r.pick(&['l', 'I', '1', 'f', 'o', '0', 'r', 'c']);
        }
    }
    c.into_iter().collect()
}

struct Line {
    text: String,
    on: Instant,
    off: Instant,
    shown_at: Vec<Instant>,
    cleared_at: Vec<Instant>,
    errors: u32,
}

pub struct Opts {
    pub frames: u64,
    pub delay_ms: u64,
    pub fail_pct: u64,
    pub empty_pct: u64,
    pub noise_pct: u64,
    pub dropout_pct: u64,
    pub repeat_pct: u64,
    pub label: String,
    /// the read area the lines come up in: "subtitles", or "instructions" (lines no reviewed list has: taken once
    /// they have held, see engine::learn_ok)
    pub area: &'static str,
    /// the shortest a line stays up, ms (a spoken line may be gone in 1.2 s; the game leaves an instruction up
    /// for seconds)
    pub min_up_ms: u64,
}

/// One session at a time: the engine's translators share state across the process, and two sessions against the
/// clock at once would each slow the other.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

pub fn run(o: Opts) -> Stats {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    println!("\n===== SESSION [{}]: {} frames, translator {} ms, fails {} %, empty {} %, noisy re-reads {} %, single-frame dropouts {} %, repeated lines {} % =====", o.label, o.frames, o.delay_ms, o.fail_pct, o.empty_pct, o.noise_pct, o.dropout_pct, o.repeat_pct);
    let tr = fake_translator(o.delay_ms, o.fail_pct, o.empty_pct);
    let (ctx, sink, tmp) = context(tr.port, &o.label);
    let cfg = ctx.cfg.lock().unwrap().clone();
    let (interval, stable, clear) = cfg.timing();
    let area = cfg.areas.iter().find(|a| a.id == o.area).expect("the area").clone();
    println!("timing: interval {interval} ms, stable {stable} ms, clear_after {clear} ms; subtitles area {:?} stacks={} centered_only={}", (area.x, area.y, area.w, area.h), cfg.fx("subtitles").stacks("subtitles"), area.centered_only);
    let (fw, fh) = (1920u32, 1080u32);
    let mut reader = engine::start(ctx.clone());
    let mut r = Rng(0x5E55101);
    let mut lines: Vec<Line> = Vec::new();
    let mut pool: Vec<String> = Vec::new();
    let start = Instant::now();
    let rss0 = rss_kb();
    let mut rss_marks = vec![(0u64, rss0)];
    let (mut cur, mut until, mut gap_until): (Option<usize>, Instant, Instant) = (None, start, start + Duration::from_millis(500));
    let mut step_ms: Vec<f64> = Vec::new();
    let mut panics = 0u32;
    let mut k = 0usize;
    for f in 0..o.frames {
        let now = Instant::now();
        if let Some(i) = cur {
            if now >= until {
                lines[i].off = now;
                cur = None;
                gap_until = now + Duration::from_millis(150 + r.below(900));
            }
        }
        if cur.is_none() && now >= gap_until {
            let text = if !pool.is_empty() && r.chance(o.repeat_pct) { r.pick(&pool).clone() } else if o.area == "subtitles" { make_line(&mut r, k) } else { make_instruction(&mut r) };
            k += 1;
            pool.push(text.clone());
            lines.push(Line { text, on: now, off: now, shown_at: vec![], cleared_at: vec![], errors: 0 });
            cur = Some(lines.len() - 1);
            until = now + Duration::from_millis(o.min_up_ms + r.below(2800));
        }
        let mut reads = HashMap::new();
        if let Some(i) = cur {
            let age = now - lines[i].on;
            let dropout = age > Duration::from_millis(200) && r.chance(o.dropout_pct);
            if !dropout {
                let nz = (age > Duration::from_millis(200) && r.chance(o.noise_pct)).then(|| noisy(&mut r, &lines[i].text));
                // (fading in for the first 60 ms: an unsure reading)
                reads.insert(o.area.to_string(), area_read(&area, fw, fh, &lines[i].text, nz.as_deref(), age > Duration::from_millis(60)));
            }
        }
        let t = Instant::now();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reader.step(Input::Areas { w: fw, h: fh, reads })));
        step_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        let wait = match res {
            Ok(w) => w,
            Err(_) => {
                panics += 1;
                reader = engine::start(ctx.clone());
                Duration::from_millis(16)
            }
        };
        std::thread::sleep(wait.clamp(Duration::from_millis(8), Duration::from_millis(50)));
        // (SESSION_SLOW_MS: a slow build machine — the Mac runner takes about 75 ms a frame — played here)
        if let Some(ms) = std::env::var("SESSION_SLOW_MS").ok().and_then(|v| v.parse::<u64>().ok()) {
            std::thread::sleep(Duration::from_millis(ms));
        }
        if f % 2000 == 1999 {
            rss_marks.push((f + 1, rss_kb()));
        }
    }
    if let Some(i) = cur {
        lines[i].off = Instant::now();
        // (the session's last line, cut off by the session's own end before it had been up as long as the game
        // leaves one: not a line to judge)
        if lines[i].off.duration_since(lines[i].on) < Duration::from_millis(o.min_up_ms) {
            lines.pop();
        }
    }
    // (let the last line clear)
    let end_feed = Instant::now();
    while end_feed.elapsed() < Duration::from_millis(2500) {
        let w = reader.step(Input::Areas { w: fw, h: fh, reads: HashMap::new() });
        std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(50)));
    }
    let total = start.elapsed();
    rss_marks.push((o.frames, rss_kb()));
    drop(reader);
    // ---- the timeline
    let ev = sink.0.lock().unwrap();
    let mut kinds: HashMap<String, u64> = HashMap::new();
    let key = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    // what the subtitles overlay shows over time: (t, Some(en) | None)
    let mut shown_tl: Vec<(Instant, Option<String>, bool)> = Vec::new();
    let (mut errors, mut wrong_text, mut empties) = (0u64, 0u64, 0u64);
    let mut error_samples: Vec<String> = Vec::new();
    for (t, name, v) in ev.iter() {
        *kinds.entry(name.clone()).or_default() += 1;
        if name != "translation" || v["area"] != o.area {
            continue;
        }
        if std::env::var_os("SESSION_DEBUG").is_some() { println!("EV {} en={} segs={} err={}", t.duration_since(start).as_millis(), v["en"], v["segments"], v["error"]); }
        if !v["error"].is_null() {
            errors += 1;
            if error_samples.len() < 3 {
                error_samples.push(format!("{} -> {}", v["en"], v["error"]));
            }
            let en = key(v["en"].as_str().unwrap_or(""));
            if let Some(l) = lines.iter_mut().rev().find(|l| key(&l.text) == en) {
                l.errors += 1;
            }
            continue;
        }
        let segs = v["segments"].as_array().map(|a| a.len()).unwrap_or(0);
        if segs == 0 {
            empties += 1;
            shown_tl.push((*t, None, false));
        } else {
            let ar: String = v["segments"].as_array().unwrap().iter().map(|s| s[0].as_str().unwrap_or("")).collect();
            shown_tl.push((*t, Some(v["en"].as_str().unwrap_or("").to_string()), ar.trim().is_empty()));
        }
    }
    let blank_shown = shown_tl.iter().filter(|x| x.2).count();
    // per line
    let (mut never, mut late600, mut blinks, mut stale_after, mut shown_n) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0u32);
    let mut lat: Vec<f64> = Vec::new();
    let mut linger: Vec<f64> = Vec::new();
    let mut uncovered_ms = 0f64;
    let mut on_ms = 0f64;
    for (li, l) in lines.iter_mut().enumerate() {
        let lk = key(&l.text);
        let next_on = lines_next_on(li, &shown_tl, l.off);
        let _ = next_on;
        // the overlay's state through this line's time on screen (and 1.5 s after)
        let window_end = l.off + Duration::from_millis(1500);
        let mut state_at_on: Option<bool> = None; // is this line's translation up when it appears (a repeat)?
        for (t, what, _) in shown_tl.iter() {
            if *t < l.on {
                state_at_on = Some(what.as_ref().is_some_and(|e| key(e) == lk));
                continue;
            }
            if *t > window_end {
                break;
            }
            match what {
                Some(e) if key(e) == lk || close(&key(e), &lk) => l.shown_at.push(*t),
                Some(_) => {
                    if *t < l.off {
                        wrong_text += 1;
                        println!("ANOTHER line's text over #{li} {:?} (on {} ms, off {} ms): {:?} at {} ms", l.text, l.on.duration_since(start).as_millis(), l.off.duration_since(start).as_millis(), what, t.duration_since(start).as_millis());
                    }
                    l.cleared_at.push(*t)
                }
                None => l.cleared_at.push(*t),
            }
        }
        // (the same line back after a short gap, its translation never taken down in between: it is up from the
        // moment the line is — the engine, rightly, sends nothing new. Taken down in between, it must be shown again)
        if l.shown_at.is_empty() && state_at_on == Some(true) && l.cleared_at.iter().all(|t| *t >= l.off) {
            l.shown_at.push(l.on);
        }
        let dur = (l.off - l.on).as_secs_f64() * 1000.0;
        on_ms += dur;
        // covered time: from each show to the next clear (or the line's end)
        let mut covered = 0f64;
        let mut evs: Vec<(Instant, bool)> = l.shown_at.iter().map(|t| (*t, true)).chain(l.cleared_at.iter().map(|t| (*t, false))).collect();
        evs.sort();
        let mut up: Option<Instant> = None;
        let mut last_clear: Option<Instant> = None;
        let mut blink_here = 0;
        for (t, s) in &evs {
            if *s {
                if up.is_none() {
                    if let Some(c) = last_clear {
                        if *t < l.off && (*t - c) < Duration::from_millis(1000) {
                            blink_here += 1;
                        }
                    }
                    up = Some(*t);
                }
            } else if let Some(u) = up.take() {
                covered += (t.min(&l.off).saturating_duration_since(u)).as_secs_f64() * 1000.0;
                if *t < l.off {
                    last_clear = Some(*t);
                } else {
                    linger.push((*t - l.off).as_secs_f64() * 1000.0);
                }
            }
        }
        if let Some(u) = up {
            covered += l.off.saturating_duration_since(u).as_secs_f64() * 1000.0;
            stale_after.push((li, l.text.clone()));
        }
        uncovered_ms += (dur - covered).max(0.0);
        match l.shown_at.first() {
            None => never.push((li, l.text.clone(), dur, l.errors)),
            Some(t) => {
                shown_n += 1;
                let ms = (*t - l.on).as_secs_f64() * 1000.0;
                lat.push(ms);
                if ms > 600.0 {
                    late600.push((li, l.text.clone(), ms, l.errors));
                }
            }
        }
        if blink_here > 0 {
            blinks.push((li, l.text.clone(), blink_here));
        }
    }
    lat.sort_by(|a, b| a.partial_cmp(b).unwrap());
    linger.sort_by(|a, b| a.partial_cmp(b).unwrap());
    step_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |v: &Vec<f64>, p: f64| if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * p) as usize] };
    println!("ran {:.1} s, {} lines shown by the 'game', {} sink events {:?}", total.as_secs_f64(), lines.len(), ev.len(), kinds);
    println!("translator: {} requests, {} failed (HTTP 500), {} answered empty", tr.requests.load(Ordering::Relaxed), tr.failed.load(Ordering::Relaxed), tr.empty.load(Ordering::Relaxed));
    println!("engine: {} error events ({:?}), {} clear events, {} 'shown' events with blank Arabic, {} shows of ANOTHER line's text while a line was up, step panics {}", errors, error_samples, empties, blank_shown, wrong_text, panics);
    println!("lines translated on screen: {}/{} ({:.1} %)", shown_n, lines.len(), 100.0 * shown_n as f64 / lines.len().max(1) as f64);
    println!("latency English->Arabic (ms): p50 {:.0}, p90 {:.0}, p99 {:.0}, max {:.0}", pct(&lat, 0.5), pct(&lat, 0.9), pct(&lat, 0.99), pct(&lat, 1.0));
    println!("English on screen with no translation: {:.1} s of {:.1} s ({:.1} %)", uncovered_ms / 1000.0, on_ms / 1000.0, 100.0 * uncovered_ms / on_ms.max(1.0));
    println!("NEVER translated while on screen: {} lines", never.len());
    for (i, t, d, e) in never.iter().take(8) {
        println!("   #{i} on {d:.0} ms, {e} error event(s): {t:?}");
    }
    println!("translation later than 600 ms: {} lines", late600.len());
    for (i, t, ms, e) in late600.iter().take(6) {
        println!("   #{i} after {ms:.0} ms, {e} error event(s): {t:?}");
    }
    println!("BLINKS (shown -> cleared/replaced -> shown again within 1 s, English still up): {} lines", blinks.len());
    for (i, t, n) in blinks.iter().take(6) {
        println!("   #{i} x{n}: {t:?}");
    }
    println!("translation still up 1.5 s after its English went (never cleared in window): {} lines", stale_after.len());
    println!("time the Arabic stays after the English went (ms): p50 {:.0}, p90 {:.0}, max {:.0}", pct(&linger, 0.5), pct(&linger, 0.9), pct(&linger, 1.0));
    println!("step time (ms): p50 {:.2}, p99 {:.2}, max {:.2}", pct(&step_ms, 0.5), pct(&step_ms, 0.99), pct(&step_ms, 1.0));
    println!("RSS (frames, MB): {:?}", rss_marks.iter().map(|(f, k)| (*f, *k / 1024)).collect::<Vec<_>>());
    drop(ev);
    let _ = std::fs::remove_dir_all(&tmp);
    Stats { lines: lines.len(), shown: shown_n as usize, never: never.len(), blinks: blinks.len(), wrong_text: wrong_text as usize, blank_shown: blank_shown as usize, panics: panics as usize, p50_ms: pct(&lat, 0.5), p99_ms: pct(&lat, 0.99), linger_p90_ms: pct(&linger, 0.9) }
}

/// What a session came to.
pub struct Stats {
    pub lines: usize,
    pub shown: usize,
    pub never: usize,
    pub blinks: usize,
    pub wrong_text: usize,
    pub blank_shown: usize,
    pub panics: usize,
    pub p50_ms: f64,
    pub p99_ms: f64,
    pub linger_p90_ms: f64,
}

fn lines_next_on(_li: usize, _tl: &[(Instant, Option<String>, bool)], off: Instant) -> Instant {
    off
}

/// Near enough the same line (a noisy re-read sent to the translator shows as the same line).
pub fn close(a: &str, b: &str) -> bool {
    if a.len().abs_diff(b.len()) > 3 {
        return false;
    }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let diff = a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len());
    diff <= 4
}


/// What a session got wrong, in words; nothing when it went well.
fn faults(s: &Stats) -> Vec<String> {
    let mut f = Vec::new();
    if s.lines < 6 {
        f.push(format!("the session showed {} lines only", s.lines));
    }
    if s.panics != 0 {
        f.push(format!("the reader panicked {} times", s.panics));
    }
    if s.never != 0 {
        f.push(format!("{} lines never translated while on screen", s.never));
    }
    if s.blinks != 0 {
        f.push(format!("{} translations blinked while their English stayed up", s.blinks));
    }
    if s.wrong_text != 0 {
        f.push(format!("another line's translation shown over a line {} times", s.wrong_text));
    }
    if s.blank_shown != 0 {
        f.push(format!("{} translations shown with nothing in them", s.blank_shown));
    }
    if s.shown != s.lines {
        f.push(format!("{} of {} lines translated", s.shown, s.lines));
    }
    // (the stand-in answers in 300 ms; a build machine is slow and uneven, so a wide allowance: the fault this
    // catches is seconds, not tens of milliseconds)
    if s.p50_ms >= 1200.0 || s.p99_ms >= 4000.0 {
        f.push(format!("English to Arabic took p50 {:.0} ms, p99 {:.0} ms", s.p50_ms, s.p99_ms));
    }
    f
}

#[test]
fn a_session_with_a_flaky_translator_and_a_noisy_reader() {
    // (the session runs against the clock: a build machine that stops this process for a third of a second —
    // longer than a line may be gone before its translation is cleared — makes a blink that isn't the engine's. A
    // session with a fault is run once more, and must then be clean; a real fault shows both times)
    let opts = || Opts { frames: 1500, delay_ms: 300, fail_pct: 10, empty_pct: 5, noise_pct: 5, dropout_pct: 2, repeat_pct: 15, label: "ci".into(), area: "subtitles", min_up_ms: 1200 };
    let first = faults(&run(opts()));
    if first.is_empty() {
        return;
    }
    println!("first run: {first:?}; run again");
    let second = faults(&run(opts()));
    assert!(second.is_empty(), "twice: first {first:?}, then {second:?}");
}

/// The same session with a translator that fails three requests in ten: every line still gets its Arabic while
/// it is up (asked again, never left with nothing), none blinks.
#[test]
fn a_session_with_a_translator_that_fails_three_times_in_ten() {
    let opts = || Opts { frames: 1500, delay_ms: 300, fail_pct: 30, empty_pct: 5, noise_pct: 5, dropout_pct: 2, repeat_pct: 15, label: "fail30".into(), area: "subtitles", min_up_ms: 1200 };
    let first = faults(&run(opts()));
    if first.is_empty() {
        return;
    }
    println!("first run: {first:?}; run again");
    let second = faults(&run(opts()));
    assert!(second.is_empty(), "twice: first {first:?}, then {second:?}");
}

/// The same session in the instructions' area (the bottom of the picture): lines of a mission no reviewed list
/// has, taken once they have held — each gets its Arabic while it is up, none blinks, none shows another's.
#[test]
fn a_session_of_instructions() {
    let opts = || Opts { frames: 2600, delay_ms: 300, fail_pct: 10, empty_pct: 5, noise_pct: 5, dropout_pct: 2, repeat_pct: 15, label: "instructions".into(), area: "instructions", min_up_ms: 3000 };
    let first = faults(&run(opts()));
    if first.is_empty() {
        return;
    }
    println!("first run: {first:?}; run again");
    let second = faults(&run(opts()));
    assert!(second.is_empty(), "twice: first {first:?}, then {second:?}");
}

/// An instruction that follows another with one word of it changed, before the first counts as gone: its own
/// line, translated — it was taken for the first for all its stay, the first one's Arabic over it.
#[test]
fn an_instruction_with_one_word_changed_is_translated() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for gap in [0u64, 120, 250, 400] {
        let tr = fake_translator(300, 0, 0);
        let (ctx, sink, _tmp) = context(tr.port, &format!("scratch{gap}"));
        let cfg = ctx.cfg.lock().unwrap().clone();
        let area = cfg.areas.iter().find(|a| a.id == "instructions").unwrap().clone();
        let (fw, fh) = (1920u32, 1080u32);
        let mut reader = engine::start(ctx.clone());
        let start = Instant::now();
        let feed = |reader: &mut engine::Reader, line: &str, ms: u64| {
            let from = Instant::now();
            while from.elapsed() < Duration::from_millis(ms) {
                let mut reads = HashMap::new();
                if !line.is_empty() { reads.insert("instructions".to_string(), area_read(&area, fw, fh, line, None, true)); }
                let w = reader.step(Input::Areas { w: fw, h: fh, reads });
                std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(50)));
            }
        };
        feed(&mut reader, "Meet the crew near the hotel and wait there.", 3000);
        feed(&mut reader, "", gap);
        let b_on = start.elapsed().as_millis();
        feed(&mut reader, "Meet the crew near the garage and wait there.", 5000);
        feed(&mut reader, "", 1000);
        let ev = sink.0.lock().unwrap();
        let at = ev.iter().find(|(_, n, v)| n == "translation" && v["en"].as_str().is_some_and(|e| e.contains("garage")) && v["segments"].as_array().is_some_and(|a| !a.is_empty())).map(|(t, _, _)| t.duration_since(start).as_millis());
        println!("gap {gap} ms: the second line on at {b_on} ms, its Arabic at {at:?}");
        assert!(at.is_some_and(|t| t < b_on + 1500), "gap {gap} ms: the line with one word changed was not translated ({at:?})");
    }
}
