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
    // (the menu's and the phone's text are asked by the hundred: the lines of the read areas only)
    if area.starts_with("__") {
        return;
    }
    let en: String = en.chars().take(160).collect();
    push(Entry { at: Instant::now(), area: area.to_string(), seq, en, step, why: why.to_string(), ms });
}

/// The last `secs` seconds, a line each (its steps in order), the newest first:
/// `[{ area, en, ago_ms, steps: [{ step, why, ms, after_ms }], state }]` — `state` the last step's name, or
/// "waiting" for a line asked and not answered yet.
pub fn recent(secs: u64) -> serde_json::Value {
    let log = LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lines: Vec<(String, u64, String, Instant, Vec<serde_json::Value>, Step)> = Vec::new();
    for e in log.iter().filter(|e| e.at.elapsed() <= Duration::from_secs(secs)) {
        let name = match e.step {
            Step::Asked => "asked",
            Step::Answered => "answered",
            Step::Shown => "shown",
            Step::Dropped => "dropped",
        };
        let at = lines.iter().position(|l| l.0 == e.area && l.1 == e.seq);
        let i = match at {
            Some(i) => i,
            None => {
                lines.push((e.area.clone(), e.seq, e.en.clone(), e.at, Vec::new(), e.step));
                lines.len() - 1
            }
        };
        let l = &mut lines[i];
        if l.2.is_empty() && !e.en.is_empty() {
            l.2 = e.en.clone();
        }
        // (shown again and again while it stays up: once)
        if e.step == Step::Shown && l.5 == Step::Shown && !l.4.is_empty() {
            continue;
        }
        // (dropped after it was shown is a line that ended, as every line does: not a fault)
        if e.step == Step::Dropped && l.5 == Step::Shown {
            continue;
        }
        l.4.push(serde_json::json!({ "step": name, "why": e.why, "ms": e.ms, "after_ms": e.at.saturating_duration_since(l.3).as_millis() as u64 }));
        l.5 = e.step;
    }
    lines.reverse();
    serde_json::Value::Array(
        lines
            .into_iter()
            .filter(|l| !l.2.is_empty())
            .map(|(area, _, en, at, steps, last)| {
                let state = match last {
                    Step::Asked => "waiting",
                    Step::Answered => "answered",
                    Step::Shown => "shown",
                    Step::Dropped => "dropped",
                };
                serde_json::json!({ "area": area, "en": en, "ago_ms": at.elapsed().as_millis() as u64, "steps": steps, "state": state })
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
        assert_eq!((mine[1]["state"].as_str(), mine[1]["steps"][1]["why"].as_str()), (Some("dropped"), Some(REPLACED)));
        assert_eq!(mine[2]["state"], "shown");
        assert_eq!(mine[2]["steps"].as_array().unwrap().len(), 3);
        assert_eq!(mine[2]["steps"][1]["why"], "memory");
        assert!(!all.as_array().unwrap().iter().any(|l| l["area"] == "__menu_text"));
    }
}
