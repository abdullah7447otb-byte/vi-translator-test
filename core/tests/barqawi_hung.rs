//! One request that doesn't answer must not hold the lines after it (خ11): the real engine, a stand-in
//! translator over HTTP whose first request hangs for 30 s, and the next line's Arabic timed from the moment
//! its English came up. (A test file of its own: the engine's two translators share process-wide state.)
#![allow(clippy::all)]
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vi_translator_core as core;
use core::engine::{self, AreaRead, Input};
use core::ocr::{Crop, Word};

static SIX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static NEVER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BLANK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static THRICE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// One engine at a time in this process: its translators share state.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// LibreTranslate's protocol: a request whose text has "FIRST" in it is never answered in time; the others in 100 ms.
fn translator() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            std::thread::spawn(move || {
                let _ = s.set_read_timeout(Some(Duration::from_secs(40)));
                let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
                loop {
                    let he = loop {
                        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            break p + 4;
                        }
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    };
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
                    let out = if head.starts_with("get") {
                        serde_json::json!([{ "code": "en", "name": "English" }, { "code": "ar", "name": "Arabic" }]).to_string()
                    } else {
                        let qs: Vec<String> = match &body["q"] {
                            serde_json::Value::Array(a) => a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect(),
                            serde_json::Value::String(x) => vec![x.clone()],
                            _ => vec![],
                        };
                        std::thread::sleep(if qs.iter().any(|q| q.contains("FIRST")) { Duration::from_secs(30) } else { Duration::from_millis(100) });
                        // (a line with "SIXFOLD" in it: refused six times; one with "NEVER": always, and counted)
                        let six = qs.iter().any(|q| q.contains("SIXFOLD")) && SIX.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6;
                        let never = qs.iter().any(|q| q.contains("NEVER"));
                        if never {
                            NEVER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        if six || never {
                            let out = "{\"error\":\"on purpose\"}";
                            let resp = format!("HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{out}", out.len());
                            if s.write_all(resp.as_bytes()).is_err() {
                                return;
                            }
                            continue;
                        }
                        // (a line with "BLANK" in it: answered with nothing twice, then answered)
                        if qs.iter().any(|q| q.contains("BLANK")) && BLANK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 2 {
                            let out = if body["q"].is_array() { serde_json::json!({ "translatedText": qs.iter().map(|_| "").collect::<Vec<_>>() }) } else { serde_json::json!({ "translatedText": "" }) }.to_string();
                            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{out}", out.len());
                            if s.write_all(resp.as_bytes()).is_err() {
                                return;
                            }
                            continue;
                        }
                        // (a line with "THRICE" in it: refused three times, answered the fourth)
                        if qs.iter().any(|q| q.contains("THRICE")) && THRICE.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 {
                            let out = "{\"error\":\"on purpose\"}";
                            let resp = format!("HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{out}", out.len());
                            if s.write_all(resp.as_bytes()).is_err() {
                                return;
                            }
                            continue;
                        }
                        let tr: Vec<String> = qs.iter().map(|q| format!("ترجمة {}", q.split_whitespace().count())).collect();
                        if body["q"].is_array() { serde_json::json!({ "translatedText": tr }) } else { serde_json::json!({ "translatedText": tr.first().cloned().unwrap_or_default() }) }.to_string()
                    };
                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{out}", out.len());
                    if s.write_all(resp.as_bytes()).is_err() {
                        return;
                    }
                }
            });
        }
    });
    port
}

struct Capture(Mutex<Vec<(Instant, String, serde_json::Value)>>);
impl core::Sink for Capture {
    fn emit(&self, event: &str, payload: serde_json::Value) {
        self.0.lock().unwrap().push((Instant::now(), event.to_string(), payload));
    }
}

fn area_read(area: &core::config::Area, fw: u32, fh: u32, text: &str) -> AreaRead {
    let (cw, ch) = (((area.w.min(1.0 - area.x)) * fw as f64) as u32, ((area.h.min(1.0 - area.y)) * fh as f64) as u32);
    let mut rgba = vec![0u8; (cw * ch * 4) as usize];
    for px in rgba.chunks_exact_mut(4) {
        px.copy_from_slice(&[24, 28, 30, 255]);
    }
    let toks: Vec<&str> = text.split_whitespace().collect();
    let (lh, cwid) = (34u32, 17u32);
    let total: u32 = toks.iter().map(|t| t.chars().count() as u32 * cwid + cwid).sum();
    let mut x = (fw as i64 / 2 - total as i64 / 2 - (area.x * fw as f64) as i64).max(2) as u32;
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
    AreaRead { crop: Crop { w: cw, h: ch, rgba }, words, sure: true }
}

#[test]
fn a_request_that_hangs_does_not_hold_the_next_line() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut cfg = core::config::Config::default();
    cfg.target_lang = "ar".into();
    cfg.engine_auto = false;
    cfg.engine = "libre".into();
    cfg.libre_url = format!("http://127.0.0.1:{}", translator());
    let tmp = std::env::temp_dir().join(format!("barqawi-hung-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let sink = Arc::new(Capture(Mutex::new(Vec::new())));
    let ctx = engine::Context {
        cfg: Arc::new(Mutex::new(cfg.clone())),
        live: Arc::new(core::live::Live::default()),
        memory: Arc::new(Mutex::new(core::memory::Memory::load(tmp.clone(), "ar"))),
        sink: sink.clone(),
        paths: core::sync::Paths { data: tmp.clone(), db: tmp.clone(), config: tmp.join("config.json") },
    };
    let area = cfg.areas.iter().find(|a| a.id == "subtitles").expect("a subtitles area").clone();
    let (fw, fh) = (1920u32, 1080u32);
    let mut reader = engine::start(ctx.clone());
    let (first, second) = ("Jason: This is the FIRST thing I ever told you.", "Lucia: And here comes another one, right after it.");
    let start = Instant::now();
    let mut second_on = None;
    while start.elapsed() < Duration::from_millis(5200) {
        let t = start.elapsed().as_millis();
        // the first line for 1.5 s, nothing for 0.4 s, then the second
        let text = if t < 1500 { Some(first) } else if t < 1900 { None } else { Some(second) };
        if text == Some(second) && second_on.is_none() {
            second_on = Some(Instant::now());
        }
        let mut reads = HashMap::new();
        if let Some(text) = text {
            reads.insert("subtitles".to_string(), area_read(&area, fw, fh, text));
        }
        let w = reader.step(Input::Areas { w: fw, h: fh, reads });
        std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(40)));
    }
    let on = second_on.expect("the second line came up");
    let ev = sink.0.lock().unwrap();
    let shown = ev.iter().find(|(_, name, v)| name == "translation" && v["area"] == "subtitles" && v["error"].is_null() && v["en"].as_str().is_some_and(|e| e.contains("another one")));
    let all: Vec<String> = ev.iter().filter(|(_, n, _)| n == "translation").map(|(t, _, v)| format!("{} ms: {} / {}", t.duration_since(start).as_millis(), v["en"], v["error"])).collect();
    let (t, _, _) = shown.unwrap_or_else(|| panic!("the second line was never translated while the first request hung: {all:?}"));
    let took = t.saturating_duration_since(on);
    println!("the line after a hung request: its Arabic {} ms after its English", took.as_millis());
    assert!(took <= Duration::from_secs(2), "the line after a hung request took {} ms: {all:?}", took.as_millis());
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A line whose translator fails three times running, and that is still on screen, is asked again until it has
/// its Arabic: after its three first tries it was left without one for the rest of its stay.
#[test]
fn a_line_still_up_is_asked_again_after_three_failures() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut cfg = core::config::Config::default();
    cfg.target_lang = "ar".into();
    cfg.engine_auto = false;
    cfg.engine = "libre".into();
    cfg.libre_url = format!("http://127.0.0.1:{}", translator());
    let tmp = std::env::temp_dir().join(format!("barqawi-thrice-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let sink = Arc::new(Capture(Mutex::new(Vec::new())));
    let ctx = engine::Context {
        cfg: Arc::new(Mutex::new(cfg.clone())),
        live: Arc::new(core::live::Live::default()),
        memory: Arc::new(Mutex::new(core::memory::Memory::load(tmp.clone(), "ar"))),
        sink: sink.clone(),
        paths: core::sync::Paths { data: tmp.clone(), db: tmp.clone(), config: tmp.join("config.json") },
    };
    let area = cfg.areas.iter().find(|a| a.id == "subtitles").expect("a subtitles area").clone();
    let (fw, fh) = (1920u32, 1080u32);
    let mut reader = engine::start(ctx.clone());
    let line = "Jason: They refused me THRICE before they said yes.";
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(6000) {
        let mut reads = HashMap::new();
        reads.insert("subtitles".to_string(), area_read(&area, fw, fh, line));
        let w = reader.step(Input::Areas { w: fw, h: fh, reads });
        std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(40)));
    }
    let ev = sink.0.lock().unwrap();
    let all: Vec<String> = ev.iter().filter(|(_, n, _)| n == "translation").map(|(t, _, v)| format!("{} ms: {} / {}", t.duration_since(start).as_millis(), v["en"], v["error"])).collect();
    let shown = ev.iter().find(|(_, name, v)| name == "translation" && v["area"] == "subtitles" && v["error"].is_null() && v["segments"].as_array().is_some_and(|s| !s.is_empty()));
    let (t, _, _) = shown.unwrap_or_else(|| panic!("six seconds on screen and never its Arabic: {all:?}"));
    println!("refused three times: its Arabic {} ms after it came up", t.duration_since(start).as_millis());
    assert!(t.duration_since(start) <= Duration::from_millis(4500), "{all:?}");
    drop(ev);
    // (and a line refused six times: asked for as long as it is up, not three or six times only)
    let feed = |reader: &mut engine::Reader, line: &str, ms: u64| {
        let from = Instant::now();
        while from.elapsed() < Duration::from_millis(ms) {
            let mut reads = HashMap::new();
            reads.insert("subtitles".to_string(), area_read(&area, fw, fh, line));
            let w = reader.step(Input::Areas { w: fw, h: fh, reads });
            std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(40)));
        }
    };
    feed(&mut reader, "", 1200);
    let six = "Lucia: A SIXFOLD refusal and still they said yes.";
    let from = Instant::now();
    feed(&mut reader, six, 12000);
    {
        let ev = sink.0.lock().unwrap();
        let t = ev.iter().find(|(_, name, v)| name == "translation" && v["error"].is_null() && v["en"].as_str().is_some_and(|e| e.contains("SIXFOLD")) && v["segments"].as_array().is_some_and(|s| !s.is_empty())).map(|(t, _, _)| t.duration_since(from));
        println!("refused six times: its Arabic {:?} after it came up", t);
        assert!(t.is_some_and(|t| t <= Duration::from_millis(11000)), "twelve seconds up, refused six times, and no Arabic");
    }
    // (a line answered with nothing, twice: asked again like a failure — it was left without its Arabic, nothing said)
    feed(&mut reader, "", 1200);
    let from = Instant::now();
    feed(&mut reader, "Raul: A BLANK answer is no answer at all.", 4000);
    {
        let ev = sink.0.lock().unwrap();
        let t = ev.iter().find(|(_, name, v)| name == "translation" && v["error"].is_null() && v["en"].as_str().is_some_and(|e| e.contains("BLANK")) && v["segments"].as_array().is_some_and(|s| !s.is_empty())).map(|(t, _, _)| t.duration_since(from));
        println!("answered with nothing twice: its Arabic {:?} after it came up", t);
        assert!(t.is_some_and(|t| t <= Duration::from_millis(3000)), "four seconds up, answered with nothing twice, and no Arabic");
        assert!(BLANK.load(std::sync::atomic::Ordering::Relaxed) >= 3, "the translator was not asked three times: {}", BLANK.load(std::sync::atomic::Ordering::Relaxed));
    }
    // (a line that is always refused is asked for while it is up, and no more once it has gone)
    feed(&mut reader, "", 1200);
    feed(&mut reader, "Cal: They will NEVER say yes to this one.", 2500);
    feed(&mut reader, "", 1500);
    let asked = NEVER.load(std::sync::atomic::Ordering::Relaxed);
    feed(&mut reader, "", 5000);
    let after = NEVER.load(std::sync::atomic::Ordering::Relaxed);
    println!("always refused: asked {asked} times while up, {} more after it went", after - asked);
    assert!(asked >= 3 && after == asked, "asked {asked} times, then {} more after the line had gone", after - asked);
    let _ = std::fs::remove_dir_all(&tmp);
}
