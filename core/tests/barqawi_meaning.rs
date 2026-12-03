//! Who speaks, the numbers, "not", and left or right, on the whole path — the real engine with its memory and a
//! stand-in smart translator (the Chat Completions protocol on a local port): a line a woman says is hers and
//! not the same words from a man, and a line one number, one "n't" or one direction away from a remembered one
//! is translated for itself, never answered from the memory by the other's Arabic.
#![allow(clippy::all)]
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vi_translator_core as core;
use core::engine::{self, AreaRead, Input};
use core::ocr::{Crop, Word};

/// Every English word as the same letters in Arabic script (numbers kept), "مؤنث" first when the prompt says a
/// woman speaks: what comes back tells exactly which line was asked, and how.
fn pseudo(line: &str, woman: bool) -> String {
    const AR: [&str; 26] = ["ا", "ب", "ك", "د", "ي", "ف", "غ", "ه", "ي", "ج", "ك", "ل", "م", "ن", "و", "ب", "ق", "ر", "س", "ت", "و", "ف", "و", "كس", "ي", "ز"];
    let words: Vec<String> = line
        .split_whitespace()
        .map(|w| if w.chars().any(|c| c.is_ascii_digit()) { w.to_string() } else { w.chars().map(|c| match c.to_ascii_lowercase() { l @ 'a'..='z' => AR[(l as u8 - b'a') as usize].to_string(), '\'' => "ء".into(), c if c.is_alphanumeric() => c.to_string(), c => c.to_string() }).collect() })
        .collect();
    format!("{}{}", if woman { "مؤنث " } else { "" }, words.join(" "))
}

fn translator(asked: Arc<AtomicU64>) -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let asked = asked.clone();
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
                    let prompt = body["messages"][1]["content"].as_str().unwrap_or("").to_string();
                    // (the line asked for is what follows the last "NEW line…:")
                    let at = prompt.rfind("NEW line").unwrap_or(0);
                    let head_line = prompt[at..].lines().next().unwrap_or("");
                    let line = prompt[at..].lines().nth(1).unwrap_or("").trim().to_string();
                    asked.fetch_add(1, Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(60));
                    let out = serde_json::json!({ "choices": [{ "message": { "content": pseudo(&line, head_line.contains("a woman")) }, "finish_reason": "stop" }] }).to_string();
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
fn who_speaks_the_numbers_not_and_left_or_right_on_the_whole_path() {
    let asked = Arc::new(AtomicU64::new(0));
    let mut cfg = core::config::Config::default();
    cfg.target_lang = "ar".into();
    cfg.engine_auto = false;
    cfg.engine = "openai".into();
    cfg.openai_url = format!("http://127.0.0.1:{}/v1", translator(asked.clone()));
    cfg.openai_model = "stand-in".into();
    let tmp = std::env::temp_dir().join(format!("barqawi-meaning-{}", std::process::id()));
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
    let lines = [
        "Lucia: I am good to go.",
        "Jason: I am good to go.",
        "Lucia: I am good to go.",
        "Jason: You have 3 minutes to get there.",
        "Jason: You have 5 minutes to get there.",
        "Jason: Turn left at the next light.",
        "Jason: Turn right at the next light.",
        "Jason: I can do this without you.",
        "Jason: I can't do this without you.",
    ];
    // each line up for 1.3 s, nothing for 0.5 s; what the window was told while each was up
    let mut shown: Vec<String> = Vec::new();
    for line in lines {
        let from = sink.0.lock().unwrap().len();
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_millis(1800) {
            let mut reads = HashMap::new();
            if t0.elapsed() < Duration::from_millis(1300) {
                reads.insert("subtitles".to_string(), area_read(&area, fw, fh, line));
            }
            let w = reader.step(Input::Areas { w: fw, h: fh, reads });
            std::thread::sleep(w.clamp(Duration::from_millis(8), Duration::from_millis(40)));
        }
        let ev = sink.0.lock().unwrap();
        let ar = ev[from..].iter().rev().find(|(_, n, v)| n == "translation" && v["area"] == "subtitles" && v["error"].is_null() && v["segments"].as_array().is_some_and(|s| !s.is_empty()))
            .map(|(_, _, v)| v["segments"].as_array().unwrap().iter().map(|s| s[0].as_str().unwrap_or("")).collect::<String>())
            .unwrap_or_default();
        println!("{line}  ->  {ar}");
        shown.push(ar);
    }
    let said = |en: &str| pseudo(en, false);
    assert!(shown.iter().all(|a| !a.is_empty()), "a line without its Arabic: {shown:?}");
    // who speaks: Lucia's line is a woman's, Jason's same words are not answered by hers, and hers comes back hers
    assert!(shown[0].contains("مؤنث"), "Lucia's line was not asked as a woman's: {}", shown[0]);
    assert!(!shown[1].contains("مؤنث"), "Jason's line was answered by Lucia's from the memory: {}", shown[1]);
    assert!(shown[2].contains("مؤنث"), "Lucia's line the second time: {}", shown[2]);
    // the numbers
    assert!(shown[3].contains('3') && !shown[3].contains('5'), "{}", shown[3]);
    assert!(shown[4].contains('5') && !shown[4].contains('3'), "5 minutes answered by 3 minutes' Arabic: {}", shown[4]);
    // left and right
    assert!(shown[5].contains(&said("left")) && shown[6].contains(&said("right")) && !shown[6].contains(&said("left")), "{} / {}", shown[5], shown[6]);
    // can and can't
    assert!(shown[8].contains(&said("can't")) && shown[7] != shown[8], "{} / {}", shown[7], shown[8]);
    // (and the translator was really asked: these are not nine answers from the memory)
    let n = asked.load(Ordering::Relaxed);
    println!("{n} requests for 9 lines");
    assert!(n >= 7 && n <= 16, "{n} requests for 9 lines");
    assert_eq!(shown[0], shown[2], "the same line from the same speaker, the same Arabic");
    let _ = std::fs::remove_dir_all(&tmp);
}
