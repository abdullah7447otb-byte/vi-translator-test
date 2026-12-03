//! "Why wasn't it translated?": what became of each line the app read, for the last minute — asked of the
//! translator, answered (from the memory, or by which translator, in how long), shown, or dropped, and why.
//! The window's badge lists it (the app's `line_trace` command). Before this the player saw English stay
//! on screen and nothing said whether it was read at all, still on its way, or turned down.
//! Kept in memory only: nothing is written or sent anywhere.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// What happened to a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// read, settled and sent to the translator
    Asked,
    /// its translation is ready (`why`: "memory" or the translator's name)
    Answered,
    /// drawn over the game
    Shown,
    /// not drawn (`why` says which of the reasons below)
    Dropped,
}

/// Why a line was dropped: a word the window has a sentence for, in every language.
pub const REPLACED: &str = "replaced";
pub const FAILED: &str = "failed";
pub const GONE: &str = "gone";
pub const HALF: &str = "half";

struct Entry {
    at: Instant,
    area: String,
    seq: u64,
    en: String,
    step: Step,
    why: String,
    ms: u64,
}

const KEPT: Duration = Duration::from_secs(60);
const MOST: usize = 600;
static LOG: Mutex<VecDeque<Entry>> = Mutex::new(VecDeque::new());

fn push(e: Entry) {
    let mut log = LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    while log.front().is_some_and(|f| f.at.elapsed() > KEPT) || log.len() >= MOST {
        log.pop_front();
    }
    log.push_back(e);
}

/// A step of the line `seq` of `area`. `en`: its English when the caller has it (kept from its first step
/// otherwise). `ms`: how long the step took, when that says something (the translator's answer).
pub fn note(area: &str, seq: u64, en: &str, step: Step, why: &str, ms: u64) {
    // (the menu's, the cards' and the phone's text are asked by the hundred: of those only the ones that failed,
    // so "why wasn't it translated?" can say so — the read areas' lines step by step)
    if area.starts_with("__") && !(step == Step::Dropped && why.starts_with(FAILED)) {
        return;
    }
    let en: String = en.chars().take(160).collect();
    push(Entry { at: Instant::now(), area: area.to_string(), seq, en, step, why: why.to_string(), ms });
}

/// The last `secs` seconds, a line each (its steps in order), the newest first:
/// `[{ area, en, ago_ms, steps: [{ step, why, ms, after_ms }], state, why }]`. `state` is what became of the
/// line, the weightiest of its steps whatever their order (the threads that note them run apart): "shown";
/// else "dropped" with `why` the translator's failure, else that it was replaced, else that it left the screen;
/// else "answered"; else "waiting".
pub fn recent(secs: u64) -> serde_json::Value {
    struct Line {
        area: String,
        seq: u64,
        en: String,
        at: Instant,
        steps: Vec<serde_json::Value>,
        shown: bool,
        answered: bool,
        failed: Option<String>,
        replaced: bool,
        gone: bool,
    }
    let log = LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lines: Vec<Line> = Vec::new();
    for e in log.iter().filter(|e| e.at.elapsed() <= Duration::from_secs(secs)) {
        let i = match lines.iter().position(|l| l.area == e.area && l.seq == e.seq) {
            Some(i) => i,
            None => {
                lines.push(Line { area: e.area.clone(), seq: e.seq, en: e.en.clone(), at: e.at, steps: Vec::new(), shown: false, answered: false, failed: None, replaced: false, gone: false });
                lines.len() - 1
            }
        };
        let l = &mut lines[i];
        if l.en.is_empty() && !e.en.is_empty() {
            l.en = e.en.clone();
        }
        let name = match e.step {
            Step::Asked => "asked",
            Step::Answered => "answered",
            Step::Shown => "shown",
            Step::Dropped => "dropped",
        };
        // (once each: shown again while it stays up, gone after it was already dropped or shown — every line
        // leaves the screen in the end, and that is no fault)
        let again = match e.step {
            Step::Shown => l.shown,
            Step::Dropped if e.why == GONE => l.shown || l.gone || l.replaced || l.failed.is_some(),
            _ => false,
        };
        match e.step {
            Step::Asked => {}
            Step::Answered => l.answered = true,
            Step::Shown => l.shown = true,
            Step::Dropped if e.why.starts_with(FAILED) => l.failed = Some(e.why.clone()),
            Step::Dropped if e.why == GONE => l.gone = true,
            Step::Dropped => l.replaced = true,
        }
        if !again {
            l.steps.push(serde_json::json!({ "step": name, "why": e.why, "ms": e.ms, "after_ms": e.at.saturating_duration_since(l.at).as_millis() as u64 }));
        }
    }
    lines.reverse();
    // (the same words read again under a new number — a recoloured word, a line that came back: the newest only)
    let mut told = std::collections::HashSet::new();
    serde_json::Value::Array(
        lines
            .into_iter()
            .filter(|l| !l.en.is_empty() && told.insert((l.area.clone(), l.en.clone())))
            .map(|l| {
                let (state, why) = if l.shown {
                    ("shown", String::new())
                } else if let Some(f) = l.failed {
                    ("dropped", f)
                } else if l.replaced {
                    ("dropped", REPLACED.to_string())
                } else if l.gone {
                    ("dropped", GONE.to_string())
                } else if l.answered {
                    ("answered", String::new())
                } else {
                    ("waiting", String::new())
                };
                serde_json::json!({ "area": l.area, "en": l.en, "ago_ms": l.at.elapsed().as_millis() as u64, "steps": l.steps, "state": state, "why": why })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lines_steps_in_order_and_why_it_was_dropped() {
        note("trace-test", 1, "Get in the car.", Step::Asked, "", 0);
        note("trace-test", 1, "", Step::Answered, "memory", 2);
        note("trace-test", 1, "", Step::Shown, "", 0);
        note("trace-test", 1, "", Step::Shown, "", 0);
        note("trace-test", 1, "", Step::Dropped, GONE, 0);
        note("trace-test", 2, "Where are you goi", Step::Asked, "", 0);
        note("trace-test", 2, "", Step::Dropped, REPLACED, 0);
        note("trace-test", 3, "Where are you going?", Step::Asked, "", 0);
        note("__menu_text", 9, "Settings", Step::Asked, "", 0);
        let all = recent(30);
        let mine: Vec<&serde_json::Value> = all.as_array().unwrap().iter().filter(|l| l["area"] == "trace-test").collect();
        // the newest first; a line shown and then ended is shown; one replaced says so; one still out is waiting
        assert_eq!(mine.len(), 3);
        assert_eq!((mine[0]["en"].as_str(), mine[0]["state"].as_str()), (Some("Where are you going?"), Some("waiting")));
        assert_eq!((mine[1]["state"].as_str(), mine[1]["why"].as_str()), (Some("dropped"), Some(REPLACED)));
        assert_eq!(mine[2]["state"], "shown");
        assert_eq!(mine[2]["steps"].as_array().unwrap().len(), 3);
        assert_eq!(mine[2]["steps"][1]["why"], "memory");
        assert!(!all.as_array().unwrap().iter().any(|l| l["area"] == "__menu_text"));
        // a menu's, a card's or the phone's text is listed only when its translation failed, with the reason
        note("__menu", 77, "Upgrade the brakes", Step::Dropped, &format!("{FAILED}: HTTP 429"), 0);
        let all2 = recent(30);
        let menu: Vec<&serde_json::Value> = all2.as_array().unwrap().iter().filter(|l| l["area"] == "__menu").collect();
        assert_eq!(menu.len(), 1);
        assert_eq!((menu[0]["en"].as_str(), menu[0]["state"].as_str()), (Some("Upgrade the brakes"), Some("dropped")));
        assert!(menu[0]["why"].as_str().unwrap().starts_with(FAILED));
        // a failure stays the reason when the text then leaves; gone before its answer is gone, not "answered";
        // replaced and gone in either order is replaced; the same words under a new number are listed once
        note("trace-order", 1, "Fail then leave.", Step::Asked, "", 0);
        note("trace-order", 1, "", Step::Dropped, &format!("{FAILED}: HTTP 429"), 0);
        note("trace-order", 1, "", Step::Dropped, GONE, 0);
        note("trace-order", 2, "Left before its answer.", Step::Asked, "", 0);
        note("trace-order", 2, "", Step::Dropped, GONE, 0);
        note("trace-order", 2, "", Step::Answered, "claude", 900);
        note("trace-order", 3, "Gone then replaced.", Step::Asked, "", 0);
        note("trace-order", 3, "", Step::Dropped, GONE, 0);
        note("trace-order", 3, "", Step::Dropped, REPLACED, 0);
        note("trace-order", 4, "Said twice.", Step::Asked, "", 0);
        note("trace-order", 4, "", Step::Dropped, REPLACED, 0);
        note("trace-order", 5, "Said twice.", Step::Asked, "", 0);
        note("trace-order", 5, "", Step::Answered, "memory", 1);
        note("trace-order", 5, "", Step::Shown, "", 0);
        let all = recent(30);
        let of = |en: &str| all.as_array().unwrap().iter().filter(|l| l["area"] == "trace-order" && l["en"] == en).map(|l| (l["state"].as_str().unwrap().to_string(), l["why"].as_str().unwrap().to_string())).collect::<Vec<_>>();
        assert_eq!(of("Fail then leave."), vec![("dropped".to_string(), format!("{FAILED}: HTTP 429"))]);
        assert_eq!(of("Left before its answer."), vec![("dropped".to_string(), GONE.to_string())]);
        assert_eq!(of("Gone then replaced."), vec![("dropped".to_string(), REPLACED.to_string())]);
        assert_eq!(of("Said twice."), vec![("shown".to_string(), String::new())]);
    }
}
