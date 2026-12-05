//! The reading and translating, as the desktop app has always done it, for any host: the host
//! hands in the game picture (or each area's crop with the words its OCR read), and gets back,
//! through its `Sink`, the lines read and translated ("translation"), the game pages ("screen") and
//! status messages ("status-msg"), with the same timing as the desktop's overlays.
//!
//! - `Reader::step`: one pass over the areas of a frame (and the game's pages), as the desktop's
//!   reading thread does a few times a second;
//! - a translator thread: translation memory first, then the chosen translator (translate.rs);
//! - a presenter thread: decides when each area's translation is shown and hidden (`Presenter`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::frame::FrameData;
use crate::live::Live;
use crate::memory;
use crate::ocr::{self, Crop, Ocr, Word};
use crate::perf::{PerfKind, perf_note};
use crate::translate::{self, Segments, Translator};
use crate::{Paths, Sink, langs, pagescript, phrasebook, screens, speaker};

/// Translation-job id for the reason line of a profile screen.
pub const SCREEN_REASON: &str = "__screen_reason";
/// Translation jobs for pause-menu text (results go to Live::menu_cache).
pub const MENU_TEXT: &str = "__menu";

/// What the reading shares with the host and the other threads.
#[derive(Clone)]
pub struct Context {
    pub cfg: Arc<Mutex<Config>>,
    pub live: Arc<Live>,
    pub memory: Arc<Mutex<memory::Memory>>,
    pub sink: Arc<dyn Sink>,
    pub paths: Paths,
}


#[derive(Serialize, Clone)]
pub struct TranslationEvent {
    pub area: String,
    pub en: String,
    /// The English with the game's button icons in place of its "⟦n⟧" marks, drawn like the
    /// translation (`en` has 🎮 there instead)
    pub en_segments: Segments,
    pub segments: Segments,
    pub stats: String,
    pub error: Option<String>,
    /// Height of the English text line, as a fraction of the frame height (0 = unknown). The
    /// overlay sizes the Arabic from it so both look the same size.
    pub line_h: f64,
    /// The English text block (words + icons) as [x, y, w, h] fractions of the frame, so the Arabic
    /// can line up with the game's own box ("below the game's text box" placement).
    pub text_box: Option<[f64; 4]>,
    /// The game's own box around that text (GTA's help box) as [x, y, w, h] fractions, when its edges
    /// were found: the Arabic box below it takes exactly its left and right edges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_box: Option<[f64; 4]>,
    /// came from the translation memory (shown tinted while testing)
    pub cached: bool,
    /// when the English line appeared on screen (Unix ms; 0 = unknown)
    pub at: u64,
    /// Lines that keep their place (`LineSlots`): the slot of each of the block's parts, in the order
    /// of its lines ("\n" between them in `segments`; one slot: the whole translation). Slot 0 is the
    /// bottom of the translations above the game's lines, the next ones above it. Empty: drawn as one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slots: Vec<u32>,
    /// Which run of slots these are: a new one starts at slot 0 again (the lines before all gone).
    #[serde(skip_serializing_if = "is_zero")]
    pub slot_run: u64,
    /// Where this line's translation goes when not where its area's do ("above_text"): the satnav's direction
    /// above its box, the mini-map being right under it. None: the area's own placement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
}

/// The satnav's direction above the mini-map ("Turn Left", and under it "83 m"), read in the notifications' area:
/// the direction alone, without the distance that changes every second — each new number was a new line,
/// translated again, its Arabic blinking — and whose line the area's edge cuts ("00 m"). None: not one.
pub fn satnav_direction(text: &str) -> Option<String> {
    // (one of the satnav's own directions, and nothing else: "Exit the vehicle", "Continue Jason and Lucia's story
    // to learn more", "Arrive at the docks by 9" start the same way and are notifications)
    const SAYS: [&str; 20] = [
        "turn left", "turn right", "turn around", "keep left", "keep right", "bear left", "bear right", "slight left", "slight right", "sharp left", "sharp right", "continue", "continue straight",
        "go straight", "make a u-turn", "make a u turn", "u-turn", "merge", "merge left", "merge right",
    ];
    // (its arrow read as a button icon is no word of it)
    let mut words: Vec<&str> = text.split_whitespace().filter(|w| !w.starts_with('⟦') && *w != "🎮").collect();
    if words.is_empty() || words.len() > 6 {
        return None;
    }
    let number = |w: &str| w.chars().any(|c| c.is_ascii_digit()) && w.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',');
    let unit = |w: &str| matches!(w.to_lowercase().as_str(), "m" | "km" | "ft" | "mi" | "yd" | "yds" | "miles" | "mile" | "feet" | "meters" | "metres");
    // (the distance at its end: "83 m", "1.2 km", "1,2km", "300 ft" — or the number alone, its unit cut off)
    let n = words.len();
    let last = words[n - 1];
    let digits = last.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',').count(); // (ASCII: bytes too)
    if n >= 3 && number(words[n - 2]) && unit(last) {
        words.truncate(n - 2);
    } else if n >= 2 && digits > 0 && (digits == last.len() || unit(&last[digits..])) && number(&last[..digits]) {
        words.truncate(n - 1);
    }
    let said = words.join(" ");
    SAYS.contains(&said.to_lowercase().as_str()).then_some(said)
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

// ------------------------------------------------------------------------------------- line slots
//
// "Above the game's text", the translation following the game's lines (GTA VI's subtitles, stacking up
// from line 1): each line's translation keeps the place it first came in while its English is up. A line
// added to the block goes on top of the translations up; one gone leaves its place empty, the others
// staying where they are. Lines are known by their English (OCR's reading differences aside), never by
// their row: the block's rows all move when a line comes or goes.

/// How long a line gone from the block keeps its place for it to come back to (a reading that missed it
/// for a moment).
const SLOT_GRACE: Duration = Duration::from_millis(1500);

struct SlotLine {
    en: String,
    gone: Option<Instant>,
}

/// Which slot each line of a block of stacked lines is drawn in (see above).
#[derive(Default)]
pub struct LineSlots {
    /// by slot, bottom first: the line there (None: an empty place)
    slots: Vec<Option<SlotLine>>,
    /// goes up each time the slots start again from 0
    run: u64,
}

/// The same line of the game's, read twice: alike, or one going on from the other (a speaker's line
/// joined by the next, as one part). Compared in lower-case letters and digits.
fn same_line(a: &str, b: &str) -> bool {
    let norm = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (a, b) = (norm(a), norm(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a == b || ocr::similar(&a, &b) {
        return true;
    }
    let (short, long) = if a.chars().count() <= b.chars().count() { (&a, &b) } else { (&b, &a) };
    let n = short.chars().count();
    n >= 8 && ocr::similar(short, &long.chars().take(n).collect::<String>())
}

impl LineSlots {
    /// The block's lines (`parts`, its English, top to bottom) as read now -> each one's slot, and the run.
    pub fn assign(&mut self, parts: &[String], now: Instant) -> (Vec<u32>, u64) {
        let held = |l: &SlotLine| l.gone.is_none_or(|g| now.saturating_duration_since(g) < SLOT_GRACE);
        let mut taken = vec![false; self.slots.len()];
        let mut out: Vec<Option<u32>> = vec![None; parts.len()];
        // (the lines up first; a line gone a moment ago only for a part none of them is)
        for pass in 0..2 {
            for (i, p) in parts.iter().enumerate() {
                if out[i].is_some() {
                    continue;
                }
                let found = self.slots.iter().enumerate().position(|(k, l)| {
                    !taken[k] && l.as_ref().is_some_and(|l| (if pass == 0 { l.gone.is_none() } else { held(l) }) && same_line(&l.en, p))
                });
                if let Some(k) = found {
                    taken[k] = true;
                    out[i] = Some(k as u32);
                }
            }
        }
        if self.run == 0 || out.iter().all(Option::is_none) {
            // (none of the lines before is in this block: it starts again at the bottom)
            self.slots.clear();
            taken.clear();
            self.run += 1;
        }
        // the lines before not in this block: gone (their place kept for a moment, then empty)
        for (k, l) in self.slots.iter_mut().enumerate() {
            if !taken[k] {
                match l {
                    Some(line) if line.gone.is_none() => line.gone = Some(now),
                    Some(line) if !held(line) => *l = None,
                    _ => {}
                }
            }
        }
        // (empty places at the top go: nothing above them to keep where it is)
        while matches!(self.slots.last(), Some(None)) {
            self.slots.pop();
        }
        for (i, p) in parts.iter().enumerate() {
            match out[i] {
                // (its latest reading: a line joined by the next is compared as it reads now)
                Some(k) => self.slots[k as usize] = Some(SlotLine { en: p.clone(), gone: None }),
                None => {
                    // a new line: on top of the ones up
                    self.slots.push(Some(SlotLine { en: p.clone(), gone: None }));
                    out[i] = Some(self.slots.len() as u32 - 1);
                }
            }
        }
        (out.into_iter().map(|k| k.unwrap_or(0)).collect(), self.run)
    }
    /// Nothing up any more: the next lines start at the bottom.
    pub fn clear(&mut self) {
        self.slots.clear();
    }
}

/// A translation's parts, split where a "\n" segment stands alone between them (as the translating
/// joins a block's parts).
fn split_parts(segs: &Segments) -> Vec<String> {
    let mut out = vec![String::new()];
    for (t, c) in segs {
        if t == "\n" && c.is_none() {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push_str(t);
        }
    }
    out
}

/// The slots of a block's translation (see LineSlots): one for each of its parts when its English and
/// its translation have as many parts, else one for all of it.
fn slots_for(keeper: &mut LineSlots, ev: &TranslationEvent, now: Instant) -> (Vec<u32>, u64) {
    let en = split_parts(&ev.en_segments);
    let ar = split_parts(&ev.segments);
    if en.len() > 1 && en.len() == ar.len() {
        keeper.assign(&en, now)
    } else {
        keeper.assign(std::slice::from_ref(&ev.en), now)
    }
}

// ------------------------------------------------------------------------------------- size lock
//
// The game draws each kind of text (subtitles, instructions, the Mission Failed reason) in one fixed
// font size, but the measured height of a line changes with its letters ("we are" vs "Back off!").
// So the size is measured on the first few lines, then locked to their median — every Arabic line of
// that kind has the same size. Locked sizes are kept in text-sizes.json for the next sessions, with
// the picture's resolution: a picture of another resolution (another capture card or source, the
// card set to another mode) has its text at other sizes, so they're measured again. So are they
// when the player picks another subtitle size in the game (Small, Medium, Large): several lines in
// a row that are all clearly bigger, or all clearly smaller, than the locked size.

const SIZE_SAMPLES: usize = 5;
/// Lines in a row, all this much off the locked size on the same side, that lock a new size.
/// (A single line can be ~30% off by its letters alone: "we are" has no tall ones. Five in a row
/// aren't; GTA's subtitle sizes are ~20% apart.)
const SIZE_DRIFT_LINES: usize = 5;
const SIZE_DRIFT: f64 = 0.15;

#[derive(Serialize, Deserialize, Default)]
pub struct SizeLock {
    locked: HashMap<String, f64>,
    /// The picture's width and height the sizes were measured on (None: not known yet)
    #[serde(default)]
    res: Option<(u32, u32)>,
    #[serde(skip)]
    samples: HashMap<String, Vec<f64>>,
    /// Lines since the last one at the locked size, all off it on the same side
    #[serde(skip)]
    drift: HashMap<String, Vec<f64>>,
    /// where they are kept (None: nowhere)
    #[serde(skip)]
    path: Option<PathBuf>,
}

impl SizeLock {
    /// The sizes kept in `path` (text-sizes.json in the data folder), kept there from now on.
    pub fn load(path: PathBuf) -> Self {
        let mut s: Self = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        s.locked.retain(|_, v| Self::plausible(*v));
        s.path = Some(path);
        s
    }

    /// A line's height as a share of the frame that text can have (a script's mistake, or NaN, isn't).
    fn plausible(v: f64) -> bool {
        v > 0.0 && v <= 0.5
    }

    /// The size to use for this kind of text, given this line's measured height (fractions of the frame).
    fn size(&mut self, kind: &str, measured: f64) -> f64 {
        if !Self::plausible(measured) {
            return self.locked.get(kind).copied().unwrap_or(0.0);
        }
        if let Some(&v) = self.locked.get(kind) {
            let off = measured / v - 1.0;
            let d = self.drift.entry(kind.into()).or_default();
            if off.abs() < SIZE_DRIFT || d.last().is_some_and(|&p| (p / v - 1.0).signum() != off.signum()) {
                d.clear();
            }
            if off.abs() >= SIZE_DRIFT {
                d.push(measured);
            }
            if d.len() < SIZE_DRIFT_LINES {
                return v;
            }
            // the game's subtitle size changed: lock the new one
            let mut sorted = std::mem::take(d);
            sorted.sort_by(|a, b| a.total_cmp(b));
            let median = sorted[sorted.len() / 2];
            self.locked.insert(kind.into(), median);
            self.store();
            return median;
        }
        let v = self.samples.entry(kind.into()).or_default();
        v.push(measured);
        let mut sorted = v.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let median = sorted[sorted.len() / 2];
        if sorted.len() >= SIZE_SAMPLES {
            self.locked.insert(kind.into(), median);
            self.store();
        }
        median
    }

    /// This kind of text is `measured` tall now, locked at once: GTA VI's settings show "This is a subtitle." at
    /// the size just picked (five lines in a row, the usual way, took minutes of a slow conversation).
    fn set(&mut self, kind: &str, measured: f64) -> f64 {
        if !Self::plausible(measured) {
            return self.size(kind, measured);
        }
        self.drift.remove(kind);
        self.locked.insert(kind.into(), measured);
        self.store();
        measured
    }

    /// The picture now being read is `w`×`h`: sizes measured on a picture of another resolution are
    /// forgotten, and measured again on the next lines. True when they were.
    fn at_resolution(&mut self, w: u32, h: u32) -> bool {
        if w == 0 || h == 0 || self.res == Some((w, h)) {
            return false;
        }
        // (sizes saved before the resolution was kept: taken as measured on this picture)
        let other = self.res.is_some();
        if other {
            self.locked.clear();
            self.samples.clear();
            self.drift.clear();
        }
        self.res = Some((w, h));
        self.store();
        other
    }

    fn store(&self) {
        // (tests never touch the player's own file)
        if cfg!(test) {
            return;
        }
        let Some(path) = &self.path else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, serde_json::to_string_pretty(self).unwrap_or_default());
    }
}

struct Job {
    area: String,
    seq: u64,
    /// English text; may contain button-icon placeholders "⟦n⟧"
    en: String,
    phrases: Vec<(String, String)>,
    /// Button icons cut from the frame (PNG data URLs), in placeholder order
    icons: Vec<String>,
    /// English line height as a fraction of the frame height (0 = unknown)
    line_h: f64,
    /// When this English line first appeared on screen
    en_start: Instant,
    /// The English text block as [x, y, w, h] fractions of the frame
    text_box: Option<[f64; 4]>,
    /// The game's box around it (see TranslationEvent::game_box)
    game_box: Option<[f64; 4]>,
    /// What is round it on the same screen, for the language models (the phone's chat); see
    /// translate::LineContext
    context: Option<String>,
    /// Two speakers' lines (see ocr::speaker_lines): each part with its brightness; empty = one line
    parts: Vec<(String, f64)>,
}

#[derive(Default)]
struct AreaState {
    candidate: String,
    /// An area whose lines stack up: the candidate's and the current text's lines, top to bottom (a
    /// block is the same block when its lines are, one by one: as one text, a line added to or gone
    /// from three or more still read as "the same")
    candidate_lines: Vec<String>,
    current_lines: Vec<String>,
    candidate_since: Option<Instant>,
    /// the area's last three readings, newest last (see `near_swap_ok`)
    recent_reads: std::collections::VecDeque<String>,
    /// a reading taken for a misreading of the line up, and since when it has been read with nothing else between
    /// (see `closer_to_up`): one that holds is a line of its own
    fold: Option<(String, Instant)>,
    current: String,
    last_seen: Option<Instant>,
    /// translation-job seq of the English line now on screen (0 = none)
    current_seq: u64,
    /// when that line appeared
    current_start: Option<Instant>,
    /// The line on screen was sent without the game's coloured words: read on its first frame, while
    /// GTA VI's instructions still fade in with a white glow. Its colours are looked for again until then.
    colors_until: Option<Instant>,
    /// Where the game's own box was last found in this area (crop pixels), and when: its edges get
    /// lost over a dark scene, its place doesn't change (see ocr::in_game_box).
    game_box: Option<((u32, u32, u32, u32), Instant)>,
    /// The text read in it then.
    game_box_text: String,
    /// The line on screen's English box and game box, as first sent: the same line sent again (its
    /// colours seen) keeps them (a reading with a stray mark made its black box wider, then narrower)
    line_boxes: Option<(Option<[f64; 4]>, Option<[f64; 4]>)>,
    /// When the line on screen was last read (other text read since: it's gone, see the reading), and
    /// whether its end was told already.
    current_seen: Option<Instant>,
    current_ended: bool,
    /// The anchored box's text last read (its first line's left and top, crop pixels): the box's text
    /// stays still from one read to the next, a sign's moves with the camera.
    anchored_at: Option<(u32, u32)>,
    /// Reads in a row that gave the candidate as it is (an area of reviewed lines only takes a new line
    /// that holds steady: see `learn_ok`)
    candidate_reads: u32,
    /// Why this area's text was last dropped (the check mode shows it; see `drop_why`)
    last_drop: Option<(&'static str, Instant)>,
    /// Where the game's help box was really seen (crop pixels: left, top), at which picture size
    learned_anchor: Option<(u32, u32, (u32, u32))>,
    /// The area's place and size the anchor was learned in
    learned_area: Option<[f64; 4]>,
}


/// A small picture of a crop: its luma on a 48×12 grid (each cell its block's average).
pub fn crop_sig(c: &Crop) -> Vec<u8> {
    const GW: u32 = 48;
    const GH: u32 = 12;
    let mut out = Vec::with_capacity((GW * GH) as usize);
    for gy in 0..GH {
        for gx in 0..GW {
            let (x0, x1) = (gx * c.w / GW, ((gx + 1) * c.w / GW).max(gx * c.w / GW + 1).min(c.w));
            let (y0, y1) = (gy * c.h / GH, ((gy + 1) * c.h / GH).max(gy * c.h / GH + 1).min(c.h));
            let (mut sum, mut n) = (0u64, 0u64);
            for y in (y0..y1).step_by(2) {
                for x in (x0..x1).step_by(2) {
                    let (r, g, b) = c.px(x, y);
                    sum += ((r * 54 + g * 183 + b * 19) / 256).clamp(0, 255) as u64;
                    n += 1;
                }
            }
            out.push((sum / n.max(1)) as u8);
        }
    }
    out
}

/// The same picture: no cell more than 2 levels off, and on average under half a level (text fading in or
/// out, or a word changing, moves its cells far more).
pub fn same_picture(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && !a.is_empty() && {
        let mut sum = 0u32;
        for (x, y) in a.iter().zip(b) {
            let d = x.abs_diff(*y) as u32;
            if d > 2 {
                return false;
            }
            sum += d;
        }
        (sum as f64 / a.len() as f64) < 0.5
    }
}

/// Text read in an area left out, and why (only when there was text to leave out): for the check mode.
fn drop_why(last: &mut Option<(&'static str, Instant)>, text: &mut String, why: &'static str, now: Instant) {
    if !text.is_empty() {
        *last = Some((why, now));
        text.clear();
    }
}

/// A new line in an area of reviewed lines only (GTA VI's bottom instructions: the story's missions aren't
/// all in the reviewed list) is taken when it holds: read the same this many times, over this long, and
/// nearly all its words real English words or the game's names. A misreading over bright ground changes
/// from one read to the next, and has words that aren't words.
pub const LEARN_READS: u32 = 3;
pub const LEARN_HOLD: Duration = Duration::from_millis(400);
pub const LEARN_WORDS: f64 = 0.9;

/// New lines taken that way this session (their memory keys): shown at once when read again.
static LEARNED: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);

fn learned(line: &str) -> bool {
    LEARNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().is_some_and(|s| s.contains(&memory::key_of(line)))
}

/// The readings a new line counts as having: over a picture that hasn't changed (the reader isn't run again,
/// `fresh` false) the line holding still for `LEARN_HOLD` is what three readings would have said. Counted only
/// by real readings, an instruction that came up over a still scene — the game paused on a tutorial — was not
/// taken until the picture behind it moved, two seconds or more later.
pub fn reads_counted(reads: u32, fresh: bool, held: Duration) -> u32 {
    if !fresh && held >= LEARN_HOLD { reads.max(LEARN_READS) } else { reads }
}

/// Whether a new line not in the reviewed list may be taken now (see LEARN_READS).
pub fn learn_ok(line: &str, reads: u32, held: Duration) -> bool {
    let plain = strip_icon_tokens(line);
    let words: Vec<&str> = plain.split_whitespace().collect();
    // (a line cut short — the end of "Drive to the prison." lost in glare — ends on a little word, or has no
    // full stop and few words: never taken)
    let last = words.last().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).unwrap_or_default();
    const CUT: [&str; 16] = ["the", "to", "a", "an", "of", "at", "in", "on", "with", "and", "your", "for", "from", "into", "or", "by"];
    let ends = plain.trim_end().ends_with(['.', '!', '?', '…']);
    reads >= LEARN_READS
        && held >= LEARN_HOLD
        && words.len() >= 2
        && !CUT.contains(&last.as_str())
        && (ends || words.len() >= 4)
        && !ocr::mostly_capitals(line)
        && ocr::looks_like_words(line)
        && crate::english::word_share(&plain) >= LEARN_WORDS
}

/// Whether the line up is read now: the same text, or (a block of stacked lines) one of its lines at least.
fn line_still_up(text: &str, lines_now: &[String], current: &str, current_lines: &[String]) -> bool {
    same_text(text, lines_now, current, current_lines)
        || (!lines_now.is_empty() && current_lines.iter().any(|c| !c.is_empty() && lines_now.iter().any(|l| l == c || (ocr::similar(l, c) && !other_word(l, c)))))
}

/// Two readings that are one line read two ways: not alike enough to pass for the same text (`ocr::similar`),
/// yet the same speaker and within a few letters of each other — a word read wrong, a word missed.
pub fn near_reading(a: &str, b: &str) -> bool {
    let norm = |l: &str| l.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    let (x, y) = (norm(a), norm(b));
    let (nx, ny) = (x.chars().count(), y.chars().count());
    if x == y || nx.min(ny) < 8 || nx.abs_diff(ny) > nx.max(ny) / 4 {
        return false;
    }
    edit_distance(&x, &y) <= (nx.max(ny) / 5).max(3)
}

/// Whether a near reading of the line up may take its place: at once when the memory knows it; else after
/// `NEAR_HOLD` and with most of the last three readings saying it — all three when the memory knows the line up.
pub const NEAR_HOLD: Duration = Duration::from_millis(300);
pub fn near_swap_ok(known: bool, up_known: bool, held: Duration, votes: usize) -> bool {
    known || (held >= NEAR_HOLD && votes >= if up_known { 3 } else { 2 })
}

/// The phone not found in a picture — a hand over it, a frame of the stream gone soft — is still the phone for this
/// long after it was last seen: its translation stays up through a miss or two.
pub const PHONE_MISS_HOLD: Duration = Duration::from_millis(700);
pub fn phone_kept_through_a_miss(since_seen: Duration) -> bool {
    since_seen < PHONE_MISS_HOLD
}

/// A chat's messages for the language models: who wrote each (the player's character, or the contact by name),
/// in the order they are on the phone. None for a single message: its words are all there is.
pub fn chat_context(title: &str, items: &[(&str, &str, &str)]) -> Option<String> {
    let lines: Vec<String> = items
        .iter()
        .filter(|(k, _, en)| matches!(*k, "msg" | "me" | "choice") && en.chars().any(char::is_alphabetic))
        .map(|(k, from, en)| format!("{}: {}", if *k == "msg" { if from.trim().is_empty() { "them" } else { from.trim() } } else { "me" }, en.chars().take(160).collect::<String>()))
        .collect();
    if lines.len() < 2 {
        return None;
    }
    let with: String = title.trim().chars().filter(|c| c.is_alphanumeric() || *c == ' ').take(40).collect();
    let mut text = format!("A text conversation on the character's phone{}. Its messages, in order:", if with.is_empty() { String::new() } else { format!(" with {with}") });
    for l in lines.iter().rev().take(12).rev() {
        text.push('\n');
        text.push_str(l);
    }
    Some(text)
}

/// What a menu's row is shown among, for the language models: the screen's name and up to three rows on each
/// side of it (each cut to 60 letters). None for a row with no others: its words are all there is.
pub fn row_context(screen: &str, rows: &[String], row: &str) -> Option<String> {
    let at = rows.iter().position(|r| r == row)?;
    let near: Vec<String> = rows.iter().enumerate().filter(|(i, r)| *i != at && i.abs_diff(at) <= 3 && !r.trim().is_empty()).map(|(_, r)| r.chars().take(60).collect::<String>()).collect();
    if near.is_empty() {
        return None;
    }
    let screen: String = screen.trim().chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '/')).take(40).collect();
    Some(format!("A row of a menu in the game{}. The rows beside it: {}", if screen.is_empty() { String::new() } else { format!(" (screen: {screen})") }, near.join(" | ")))
}

/// A spoken line read wrong in a way its translation shouldn't outlive: cut before its end ("I'm going to
/// the" — a little word last and no full stop), or two speakers' lines run into one (a speaker's name and its
/// colon past the start: "…get in the car. Jason: Wait"). Shown, not kept: kept, it answered for the whole
/// line's near readings ever after.
pub fn half_read(line: &str) -> bool {
    let plain = strip_icon_tokens(line);
    let words: Vec<&str> = plain.split_whitespace().collect();
    let last = words.last().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).unwrap_or_default();
    const CUT: [&str; 22] = ["the", "to", "a", "an", "of", "at", "in", "on", "with", "and", "your", "for", "from", "into", "or", "by", "my", "his", "her", "their", "our", "but"];
    let open = !plain.trim_end().ends_with(['.', '!', '?', '…', '"', '\u{201d}', '-', '\u{2014}']);
    if words.len() >= 2 && open && CUT.contains(&last.as_str()) {
        return true;
    }
    // (the line's own speaker is its first one or two words; a third word on with a colon that names a speaker
    // of the game is another line's)
    words.iter().enumerate().skip(2).any(|(i, w)| {
        let Some(name) = w.strip_suffix(':') else { return false };
        let two = format!("{} {name}", words[i - 1].trim_matches(|c: char| !c.is_alphanumeric()));
        name.chars().next().is_some_and(char::is_uppercase) && (speaker::is_known(name) || speaker::is_known(&two))
    })
}

/// Spoken lines a machine translated into the memory in the last moments (the line, whether as a woman says it,
/// when): one that a longer line beginning with it follows within `GREW_WITHIN` was the start of that line,
/// read while the game was still drawing it, and is taken back out.
static JUST_KEPT: Mutex<std::collections::VecDeque<(String, bool, Instant)>> = Mutex::new(std::collections::VecDeque::new());
const GREW_WITHIN: Duration = Duration::from_millis(1000);

fn just_kept(en: &str, fem: bool) {
    let mut q = JUST_KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    q.push_back((en.to_string(), fem, Instant::now()));
    while q.len() > 8 {
        q.pop_front();
    }
}

/// A new line has come: what was kept a moment ago that it begins with (and goes on from) is forgotten.
fn forget_grown(memory: &Arc<Mutex<memory::Memory>>, en: &str, now: Instant) -> usize {
    let new = SeenLines::words(en);
    let mut q = JUST_KEPT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // (the list's lock let go before the memory's is taken: never the two at once, see `translate_line`)
    let mut grown = Vec::new();
    q.retain(|(old, fem, at)| {
        let w = SeenLines::words(old);
        let grew = now.saturating_duration_since(*at) <= GREW_WITHIN && w.split(' ').count() >= 2 && new.len() >= w.len() + 2 && new.starts_with(&w);
        if grew {
            grown.push((old.clone(), *fem));
        }
        !grew
    });
    drop(q);
    let mut gone = 0;
    for (old, fem) in grown {
        if memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).forget(&old, fem) {
            crate::vlog!("[memory] \"{old}\" was the start of \"{en}\": not kept");
            gone += 1;
        }
    }
    gone
}

/// Stacked lines in parts to translate (ocr::speaker_lines), one speaker's lines together: with the
/// speakers' names on, a line with no name of its own is the named one's above it going on (a sentence
/// ending a line split "I don't wanna go out like this, man, come on!" from "Just chill for a second,
/// please! Let me go!", translated alone and wrong, the whole line reviewed). Fewer than two: none.
fn stack_parts(cr: &Crop, words: &[ocr::Word]) -> Vec<(String, f64)> {
    let parts = ocr::speaker_lines(cr, words);
    // (a name of its own: "Name:", or one of the game's speakers with its colon misread — "Tourist.")
    let named = |t: &str| {
        ocr::split_name(t).is_some()
            || t.split_whitespace().next().is_some_and(|w| {
                let n = w.trim_end_matches(|c: char| matches!(c, '.' | ',' | ';' | '•' | '\'' | '?'));
                n.len() < w.len() && n.chars().next().is_some_and(|c| c.is_uppercase()) && speaker::is_known(n)
            })
    };
    if !parts.iter().any(|(t, _)| named(t)) {
        return parts;
    }
    let mut out: Vec<(String, f64)> = Vec::new();
    for (t, b) in parts {
        match out.last_mut() {
            Some((pt, pb)) if !named(&t) && (b - *pb).abs() < 0.1 => {
                pt.push(' ');
                pt.push_str(&t);
            }
            _ => out.push((t, b)),
        }
    }
    if out.len() < 2 { Vec::new() } else { out }
}

/// Levenshtein distance between two texts (characters).
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// Each area's highlight colours as last seen this session (for a line never seen in colour yet).
static AREA_COLORS: std::sync::LazyLock<Mutex<HashMap<String, Vec<String>>>> = std::sync::LazyLock::new(Default::default);

/// GTA VI's highlight pink (its instructions' "prison", measured on captured frames).
const GTA6_HIGHLIGHT: &str = "#ff7da7";

/// Each line's highlighted words and colours as last seen this session (its text in lower-case letters
/// and digits -> its phrases): a line that comes back is coloured from its first frame.
static LINE_COLORS: std::sync::LazyLock<Mutex<HashMap<String, Vec<(String, String)>>>> = std::sync::LazyLock::new(Default::default);

/// The same text (OCR's reading differences aside): for stacked lines (`la`, `lb`: their lines), the
/// same lines one by one; else the whole text alike.
/// GTA VI's settings' sample subtitle, "This is a subtitle.", shown at the size just picked (read at times
/// without its "a").
fn settings_sample(en: &str) -> bool {
    let n: String = en.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    n == "thisisasubtitle" || n == "thisissubtitle"
}

fn same_text(a: &str, la: &[String], b: &str, lb: &[String]) -> bool {
    if !la.is_empty() && !lb.is_empty() {
        // (a line too short to be kept as text — a wrapped tail, "do?", "it." — is empty on both sides:
        // the same; told unlike itself, a block with one never settled, and its translation never came)
        la.len() == lb.len() && la.iter().zip(lb).all(|(x, y)| x == y || (ocr::similar(x, y) && !other_word(x, y)))
    } else {
        ocr::similar(a, b) && !other_word(a, b)
    }
}

/// Two lines alike as a whole (`ocr::similar`: a long line with one word of it changed is 85 % the same letters)
/// that differ by a whole word — the same number of words, one of them another word altogether, not a letter or
/// two of it read wrong: "Meet the crew near the hotel…" and "…near the garage…". Not one line read two ways: the
/// second, coming within the time the first takes to count as gone, was taken for the first for all its stay —
/// the hotel's Arabic over it, never translated. It is a near reading (`near_reading`): the line up is left for
/// it once it holds.
fn other_word(a: &str, b: &str) -> bool {
    let words = |t: &str| t.split_whitespace().map(|w| w.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>()).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let (wa, wb) = (words(a), words(b));
    wa.len() == wb.len()
        && wa.iter().zip(&wb).any(|(x, y)| {
            let n = x.chars().count().max(y.chars().count());
            x != y && n >= 4 && {
                let d = edit_distance(x, y);
                d >= 3 && d * 2 > n
            }
        })
}

/// `reading` is `line` with a word or two missing (the OCR missing a faint word): the same speaker,
/// its other words all there, in order, and at least half of the line's. Words compared in lower-case
/// letters and digits.
fn words_dropped(reading: &str, line: &str) -> bool {
    let (Some(r_rest), Some(l_rest)) = (speaker::without_name(reading), speaker::without_name(line)) else { return false };
    let norm = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (r_name, l_name) = (norm(&reading[..reading.len() - r_rest.len()]), norm(&line[..line.len() - l_rest.len()]));
    if r_name.is_empty() || r_name != l_name {
        return false;
    }
    let words = |t: &str| t.split_whitespace().map(norm).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let (rw, lw) = (words(r_rest), words(l_rest));
    if rw.is_empty() || rw.len() >= lw.len() || rw.len() * 2 < lw.len() {
        return false;
    }
    // (in order: each of the reading's words found after the one before it)
    let mut it = lw.iter();
    rw.iter().all(|w| it.any(|l| l == w))
}

/// How long the game's box is remembered where it was found last.
const GAME_BOX_KEEP: Duration = Duration::from_secs(15);

/// Instant -> Unix milliseconds.
fn unix_ms(t: Instant) -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    now.saturating_sub(t.elapsed()).as_millis() as u64
}

// ------------------------------------------------------------------------------------- presenter
//
// Decides WHEN each area's Arabic is shown and hidden:
//  - an Arabic line stays up as long as its English line was on screen (so it ends as much after the
//    English as it started after it — the translation delay);
//  - when the next line's translation is ready and the current one has had its full time, it
//    switches straight away; if not, the next line waits only until it has;
//  - but a line never outstays its English by more than MAX_LAG: a translation that came very late
//    (e.g. menu text read minutes before it was translated) mustn't hold up the lines after it.

/// The most an Arabic line may stay up after its English left the screen.
const MAX_LAG: Duration = Duration::from_secs(3);

enum PMsg {
    /// A translation is ready to show.
    /// `now`: it replaces the area's translation at once (stacked lines: see Presenter::ready_now).
    /// `keep`: its lines keep their places (LineSlots: the translation follows the game's lines).
    Ready { seq: u64, en_start: Instant, ev: TranslationEvent, now: bool, keep: bool },
    /// The English line with this seq left the screen at `at` (gone, or replaced by the next line).
    /// (`gone`: nothing was read in its place — it left the screen, it wasn't replaced)
    Ended { area: String, seq: u64, at: Instant, gone: bool },
    /// A full-screen page took over (or the language changed): hide every area now, and drop the
    /// translations of every line read so far (seq up to `upto`) that are still on their way.
    ClearAll { upto: u64 },
}

struct Shown {
    seq: u64,
    shown_at: Instant,
    en_start: Instant,
}

/// What the presenter wants on screen.
#[derive(Debug, PartialEq)]
enum Act {
    Show { area: String, seq: u64 },
    Hide { area: String },
}

/// The timing rules, kept free of the app so they can be tested.
#[derive(Default)]
pub struct Presenter {
    showing: HashMap<String, Shown>,
    pending: HashMap<String, (u64, Instant)>,
    ended: HashMap<(String, u64), Instant>,
    /// translations of lines up to this seq come too late (a page took over since): dropped
    cleared_upto: u64,
    /// areas whose waiting translation goes up at once (see ready_now)
    now: std::collections::HashSet<String>,
    /// A translation leaves with its English (the app's): not held up for as long as it took to come
    /// (a line the translator took 600 ms for stayed 600 ms after its English left)
    follow: bool,
    /// lines whose English left the screen with nothing read in its place (not replaced by the next)
    left: std::collections::HashSet<(String, u64)>,
}

/// How long the end of an English line is remembered (a translation can come minutes late: the
/// first one, while the offline model downloads).
const ENDED_KEEP: Duration = Duration::from_secs(3600);

impl Presenter {
    /// A translation is ready; false (dropped) when its line was cleared by a page meanwhile.
    fn ready(&mut self, area: &str, seq: u64, en_start: Instant) -> bool {
        if seq <= self.cleared_upto {
            return false;
        }
        // (a line's translation that comes once a newer line of the area is up or waiting — a failed line asked
        // again, its answer coming just after the next line's: it went up over the next line, ended already, and
        // was taken down the same moment, a flash of the wrong Arabic)
        if self.showing.get(area).is_some_and(|s| s.seq > seq) || self.pending.get(area).is_some_and(|p| p.0 > seq) {
            return false;
        }
        self.pending.insert(area.into(), (seq, en_start)); // only the newest ready line waits
        true
    }
    /// A translation that replaces the area's at once, not after the one up has had its time: lines
    /// that stack up (GTA VI's subtitles) come and go as one block, the lines up already being part
    /// of the new block (a line added under them, or the top one gone): holding the old block up meant
    /// English on screen without its translation for a moment each time.
    fn ready_now(&mut self, area: &str, seq: u64, en_start: Instant) -> bool {
        let ok = self.ready(area, seq, en_start);
        if ok {
            self.now.insert(area.into());
        }
        ok
    }
    fn ended(&mut self, area: &str, seq: u64, at: Instant) {
        self.ended.insert((area.into(), seq), at);
        // (a line after the one up ended, the one up's end never told — stacked lines don't end the
        // block up when a line joins it: see the reading): it ended then too
        if let Some(s) = self.showing.get(area).filter(|s| s.seq < seq) {
            self.ended.entry((area.into(), s.seq)).or_insert(at);
        }
    }
    fn clear_all(&mut self, upto: u64) -> Vec<Act> {
        self.cleared_upto = self.cleared_upto.max(upto);
        self.pending.clear();
        self.showing.drain().map(|(area, _)| Act::Hide { area }).collect()
    }
    fn tick(&mut self, now: Instant) -> Vec<Act> {
        let mut acts = Vec::new();
        let areas: Vec<String> = self.showing.keys().chain(self.pending.keys()).cloned().collect();
        for area in areas {
            // Has the line on screen been up as long as its English was? Its time ends as long after the
            // English ended as the Arabic came after the English started (at most MAX_LAG).
            let done = match self.showing.get(&area) {
                None => true,
                Some(_) if self.now.contains(&area) && self.pending.contains_key(&area) => true,
                Some(s) => {
                    // (its end was never told — the record lost, or a path that forgot it: a newer line
                    // of this area waiting means its English had gone by the time that one started)
                    let end = self.ended.get(&(area.clone(), s.seq)).copied().or_else(|| self.pending.get(&area).filter(|p| p.0 > s.seq).map(|p| p.1));
                    end.is_some_and(|end| {
                        let lag = if self.follow { Duration::ZERO } else { s.shown_at.saturating_duration_since(s.en_start).min(MAX_LAG) };
                        // (a translation that came as its English was leaving, or after: up long enough to be
                        // read, not for the one tick it had — a short line was never seen at all. (Not when
                        // the next line is waiting to go up.
                        // Nor when its English was replaced by the next line's: it would sit over that line's
                        // English while its translation is still being made.)
                        let least = if self.pending.contains_key(&area) || !self.left.contains(&(area.clone(), s.seq)) { Duration::ZERO } else { MIN_SHOW };
                        now >= (end.max(s.shown_at) + lag.min(end.saturating_duration_since(s.en_start))).max(s.shown_at + least)
                    })
                }
            };
            if !done {
                continue;
            }
            if let Some((seq, en_start)) = self.pending.remove(&area) {
                self.now.remove(&area);
                self.showing.insert(area.clone(), Shown { seq, shown_at: now, en_start });
                acts.push(Act::Show { area, seq });
            } else if self.showing.remove(&area).is_some() {
                acts.push(Act::Hide { area });
            }
        }
        self.ended.retain(|_, at| now.saturating_duration_since(*at) < ENDED_KEEP);
        let ended = &self.ended;
        self.left.retain(|k| ended.contains_key(k));
        acts
    }
}

/// The shortest time between two readings (ms): about a frame of a 60 fps capture.
pub const MIN_INTERVAL_MS: u64 = 16;

/// An area whose lines stack up, read in parts from the bottom (`grown`: its whole height,
/// `stack_grown`): the area itself first, where line 1 and the next two are, then a band of about
/// three lines above it only when the lines read go up to the top of what's been read (another line
/// could be there), and so on up. Most of the time there's no text, or one or two lines: one small
/// picture for the OCR (about 10 ms at 1080p, against 55 for the whole height); each band above
/// costs about as much again, and only while the lines go on.
/// Parts overlap by OV (more than a line's height): a line across a border is taken from the part its
/// middle is in, where it's whole. Words come back in the whole height's pixels, with its crop (the
/// colours, icons and boxes are looked for there).
pub fn read_stacked(ocr: &ocr::Ocr, rgba: &[u8], fw: u32, fh: u32, base: &crate::config::Area, grown: &crate::config::Area) -> (Option<Crop>, Vec<ocr::Word>, bool) {
    const OV: f64 = 0.04;
    const BAND: f64 = 0.125; // (three of GTA VI's lines: 44 px apart at 1080p)
    let crop = Crop::from_frame(rgba, fw, fh, grown.x, grown.y, grown.w, grown.h);
    let Some(gh) = crop.as_ref().map(|c| c.h as f64) else { return (crop, Vec::new(), true) };
    let row = |f: f64| (f.clamp(0.0, 1.0) * fh as f64) as u32;
    let ov = row(OV).max(8);
    let mid = |w: &ocr::Word| w.rect.1 + w.rect.3 / 2;
    let shift = |w: ocr::Word, dy: u32, line: u32| ocr::Word { rect: (w.rect.0, w.rect.1 + dy, w.rect.2, w.rect.3), line: w.line + line, ..w };
    let (mut words, mut sure) = (Vec::new(), true);
    // (the part read last: its top, as a fraction of the picture and in the whole height's pixels)
    let mut top = base.y.max(grown.y);
    for n in 0u32.. {
        let (y, h) = if n == 0 { (top, grown.y + grown.h - top) } else { ((top - BAND).max(grown.y), (top - (top - BAND).max(grown.y)) + OV) };
        let Some(part) = Crop::from_frame(rgba, fw, fh, grown.x, y, grown.w, h) else { break };
        let (got, ok) = ocr.recognize_checked(&part).unwrap_or((Vec::new(), true));
        sure &= ok;
        let dy = row(y).saturating_sub(row(grown.y));
        let border = row(top).saturating_sub(row(grown.y)); // (the top of the part below, in the whole height)
        if n > 0 {
            // A line across the border: from this part when its middle is above the border's middle.
            // A word the border cut in the part below (its middle there is lower than the whole word's)
            // goes too when this part has it whole: read twice, "Tourists: Tourists: Okay now…".
            let above: Vec<ocr::Word> = got.into_iter().map(|w| shift(w, dy, 10_000 * n)).filter(|w| mid(w) < border + ov / 2).collect();
            let same = |a: &ocr::Word, b: &ocr::Word| {
                let x = (a.rect.0 + a.rect.2).min(b.rect.0 + b.rect.2).saturating_sub(a.rect.0.max(b.rect.0));
                let ys = a.rect.1 < b.rect.1 + b.rect.3 && b.rect.1 < a.rect.1 + a.rect.3;
                ys && x * 2 >= a.rect.2.min(b.rect.2)
            };
            words.retain(|w: &ocr::Word| mid(w) >= border + ov / 2 && !above.iter().any(|u| same(u, w)));
            words.extend(above);
        } else {
            words.extend(got.into_iter().map(|w| shift(w, dy, 0)));
        }
        top = y;
        if top <= grown.y + 1e-9 {
            break;
        }
        // Up again only when the lines read so far go up to near this part's top: a line above
        // joins one at most 2.4 line heights over it, and one lower than that was read whole here.
        let stack = ocr::bottom_stack(&words, gh);
        let mut hs: Vec<u32> = stack.iter().map(|w| w.rect.3).collect();
        hs.sort_unstable();
        let lh = hs.get(hs.len() * 9 / 10).or(hs.last()).copied().unwrap_or(0) as f64;
        let highest = stack.iter().map(|w| mid(w) as f64).fold(f64::MAX, f64::min);
        let part_top = row(top).saturating_sub(row(grown.y)) as f64;
        if stack.is_empty() || highest - part_top >= 3.0 * lh {
            break;
        }
    }
    (crop, words, sure)
}

/// The game's text seen in an area, not translated on screen yet (`Live::covers`): set (Some) or gone
/// (None), told to the overlays ("cover") when it changes.
fn set_cover(sink: &dyn Sink, live: &Live, area: &str, cover: Option<serde_json::Value>) {
    let changed = {
        let mut m = live.covers.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match cover {
            Some(v) => m.insert(area.to_string(), v.clone()).as_ref() != Some(&v),
            None => m.remove(area).is_some(),
        }
    };
    if changed {
        let v = live.covers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(area).cloned();
        sink.emit("cover", serde_json::json!({ "area": area, "cover": v }));
    }
}

/// The least time a translation stays up once shown (see `Presenter::tick`).
const MIN_SHOW: Duration = Duration::from_millis(800);

fn present_loop(sink: Arc<dyn Sink>, rx: &mpsc::Receiver<PMsg>, live: Arc<Live>) {
    let mut p = Presenter { follow: true, ..Presenter::default() };
    let mut events: HashMap<(String, u64), (TranslationEvent, bool)> = HashMap::new();
    let mut keepers: HashMap<String, LineSlots> = HashMap::new();
    loop {
        let mut msgs = Vec::new();
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(m) => msgs.push(m),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        msgs.extend(rx.try_iter());
        let mut acts = Vec::new();
        for m in msgs {
            match m {
                PMsg::Ready { seq, en_start, ev, now, keep } => {
                    if if now { p.ready_now(&ev.area, seq, en_start) } else { p.ready(&ev.area, seq, en_start) } {
                        events.retain(|(a, _), _| *a != ev.area); // keep only the newest waiting line
                        events.insert((ev.area.clone(), seq), (ev, keep));
                    }
                }
                PMsg::Ended { area, seq, at, gone } => {
                    crate::watchdog::dropped(&area, seq);
                    crate::trace::note(&area, seq, "", crate::trace::Step::Dropped, crate::trace::GONE, 0);
                    if gone {
                        p.left.insert((area.clone(), seq));
                    }
                    p.ended(&area, seq, at)
                }
                PMsg::ClearAll { upto } => {
                    events.clear();
                    let areas: Vec<String> = live.covers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).keys().cloned().collect();
                    for a in areas {
                        set_cover(&*sink, &live, &a, None);
                    }
                    acts.extend(p.clear_all(upto));
                }
            }
        }
        acts.extend(p.tick(Instant::now()));
        for act in acts {
            match act {
                Act::Show { area, seq } => {
                    crate::watchdog::shown(&area);
                    crate::trace::note(&area, seq, "", crate::trace::Step::Shown, "", 0);
                    if let Some((mut ev, keep)) = events.remove(&(area.clone(), seq)) {
                        // (its lines in the places they came in: see LineSlots)
                        if keep {
                            (ev.slots, ev.slot_run) = slots_for(keepers.entry(area.clone()).or_default(), &ev, Instant::now());
                        } else {
                            keepers.remove(&area);
                        }
                        // (the text seen there is this line, or one before it: its translation is up now)
                        let cover_seq = live.covers.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&area).map(|c| c["seq"].as_u64().unwrap_or(0));
                        if cover_seq.is_some_and(|s| s != 0 && s <= seq) {
                            set_cover(&*sink, &live, &area, None);
                        }
                        let ar: String = ev
                            .segments
                            .iter()
                            .map(|(t, c)| if c.as_deref().is_some_and(|c| c.starts_with("icon:")) { "🎮" } else { t.as_str() })
                            .collect();
                        live.on_screen.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(area.clone(), serde_json::json!({ "en": ev.en, "ar": ar.trim() }));
                        live.shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(area.clone(), serde_json::to_value(&ev).unwrap_or_default());
                        crate::live::push(&live, &area, &ev.en, &ev.en_segments, &ev.segments, ev.at);
                        sink.emit("translation", serde_json::to_value(&ev).unwrap_or_default());
                    }
                }
                Act::Hide { area } => {
                    if let Some(k) = keepers.get_mut(&area) {
                        k.clear();
                    }
                    live.on_screen.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&area);
                    live.shown.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&area);
                    let ev = TranslationEvent { area, en: String::new(), en_segments: Vec::new(), segments: Vec::new(), stats: String::new(), error: None, line_h: 0.0, text_box: None, game_box: None, cached: false, at: 0, slots: Vec::new(), slot_run: 0, place: None };
                    sink.emit("translation", serde_json::to_value(&ev).unwrap_or_default());
                }
            }
        }
    }
}

#[cfg(test)]
mod presenter_tests {
    use super::*;
    const A: &str = "subtitles";
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn arabic_stays_as_long_as_the_english_did() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t); // English appeared at 0
        assert_eq!(p.tick(t + ms(600)), vec![Act::Show { area: A.into(), seq: 1 }]); // translated after 0.6 s
        p.ended(A, 1, t + ms(3000)); // English was up 3 s
        assert_eq!(p.tick(t + ms(3100)), vec![]); // Arabic only up 2.5 s: stays
        assert_eq!(p.tick(t + ms(3590)), vec![]);
        assert_eq!(p.tick(t + ms(3600)), vec![Act::Hide { area: A.into() }]); // 3 s after it appeared
    }

    #[test]
    fn a_translation_that_comes_after_a_newer_line_is_up_is_not_shown() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ended(A, 1, t + ms(2000)); // line 1 up 0..2 s, its translation failing
        p.ready(A, 2, t + ms(2000)); // line 2 known: shown at once
        assert_eq!(p.tick(t + ms(2010)), vec![Act::Show { area: A.into(), seq: 2 }]);
        assert!(!p.ready(A, 1, t)); // line 1 asked again, its answer just now: not over line 2
        assert_eq!(p.tick(t + ms(2200)), vec![]);
        // (nor over a newer line still waiting)
        let mut p = Presenter::default();
        p.ready(A, 5, t + ms(1000));
        assert!(!p.ready(A, 4, t));
    }

    #[test]
    fn next_line_waits_until_the_current_one_had_its_time() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t);
        p.tick(t + ms(800)); // line 1 shown at 0.8 s
        p.ended(A, 1, t + ms(2000)); // replaced by line 2 at 2 s (line 1 was up 2 s)
        p.ready(A, 2, t + ms(2000));
        assert_eq!(p.tick(t + ms(2500)), vec![]); // line 2 ready, but line 1 only shown 1.7 s
        assert_eq!(p.tick(t + ms(2800)), vec![Act::Show { area: A.into(), seq: 2 }]); // switches, no gap
    }

    #[test]
    fn next_line_switches_immediately_when_the_current_one_had_its_time() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t);
        p.tick(t + ms(500)); // shown at 0.5 s
        p.ended(A, 1, t + ms(1000)); // English up 1 s
        // translation of the next line arrives late (at 3 s): line 1 has had its 1 s long ago
        p.ready(A, 2, t + ms(1000));
        assert_eq!(p.tick(t + ms(3000)), vec![Act::Show { area: A.into(), seq: 2 }]);
    }

    #[test]
    fn a_very_late_translation_does_not_block_the_next_lines() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t); // menu text seen at 0 ...
        p.tick(t + ms(320_000)); // ... but only translated and shown 320 s later
        p.ended(A, 1, t + ms(321_000)); // its English goes 1 s after that
        p.ready(A, 2, t + ms(321_000));
        assert_eq!(p.tick(t + ms(323_900)), vec![]); // line 1 stays at most MAX_LAG after its English left
        assert_eq!(p.tick(t + ms(324_000)), vec![Act::Show { area: A.into(), seq: 2 }]); // not 320 s later
    }

    #[test]
    fn page_takeover_hides_at_once() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t);
        p.tick(t + ms(500));
        p.ready(A, 2, t + ms(900));
        assert_eq!(p.clear_all(2), vec![Act::Hide { area: A.into() }]);
        assert_eq!(p.tick(t + ms(5000)), vec![]); // nothing left waiting
    }

    #[test]
    fn a_translation_of_a_line_cleared_by_a_page_is_dropped() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.clear_all(2); // a page took over while line 2 was being translated
        assert!(!p.ready(A, 2, t));
        assert_eq!(p.tick(t + ms(100)), vec![]);
        // a line read after the page
        assert!(p.ready(A, 3, t + ms(200)));
        assert_eq!(p.tick(t + ms(300)), vec![Act::Show { area: A.into(), seq: 3 }]);
    }

    #[test]
    fn a_line_whose_end_was_never_told_gives_way_to_the_next() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(500)), vec![Act::Show { area: A.into(), seq: 1 }]);
        // no Ended for 1; line 2's English started at 60 s
        p.ready(A, 2, t + ms(60_000));
        assert_eq!(p.tick(t + ms(60_000)), vec![]); // 1 still has its own time (its lag)
        assert_eq!(p.tick(t + ms(60_600)), vec![Act::Show { area: A.into(), seq: 2 }]);
    }

    #[test]
    fn a_very_late_translation_still_knows_when_its_english_ended() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ended(A, 1, t + ms(4_000));
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(200_000)), vec![Act::Show { area: A.into(), seq: 1 }]); // 200 s late: the end is still known
        assert_eq!(p.tick(t + ms(203_100)), vec![Act::Hide { area: A.into() }]); // gone at most MAX_LAG later
    }

    #[test]
    fn a_misreading_is_nearer_the_line_up_than_another_line() {
        assert_eq!(edit_distance("getinvehicle", "getinavehicle"), 1);
        assert_eq!(edit_distance("getinvehicle", "getinthevehicle"), 3);
        assert_eq!(edit_distance("getifvehicle", "getinavehicle"), 2);
        assert_eq!(edit_distance("", "abc"), 3);
    }

    #[test]
    fn a_block_of_stacked_lines_is_the_same_when_its_lines_are() {
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let three = l(&["Tourist: Eyes on the road, you're gonna get someone killed!", "Tourist: Oh! God... c'mon, now, sweetie... think of your momma...", "Tourist: Hey trust me, you don't wanna do this..."]);
        let moved = l(&["Tourist: Oh! God... c'mon, now, sweetie... think of your momma...", "Tourist: Hey trust me, you don't wanna do this...", "Cops: Stop right fucking now!"]);
        let noisy = l(&["Tourist: Eyes on the road, you're gonna get someone killed!", "Tourist. Ohl God... c'mon, now, sweetie... think of your momma...", "Tourist: Hey trust me, you don't wanna do this..."]);
        assert!(same_text(&three.join(" "), &three, &noisy.join(" "), &noisy)); // (a misread letter or two)
        // (a wrapped tail too short to be kept as a line's text: the block is still itself)
        let tail = vec!["What are we going to".to_string(), String::new()];
        assert!(same_text("What are we going to do?", &tail, "What are we going to do?", &tail));
        // (only the punctuation read differently: the same line)
        assert!(ocr::similar("Okay.", "Okay") && ocr::similar("What?", "What") && ocr::similar("Run!", "Run."));
        assert!(!ocr::similar("Okay.", "Stay.") && !ocr::similar("No", "Go"));
        for (a, b) in [("we're", "were"), ("we'll", "well"), ("$50", "50%"), ("+10", "-10"), ("1.5", "15"), ("10:30", "1030")] {
            assert!(!ocr::similar(a, b), "{a} / {b}");
        }
        assert!(!same_text(&three.join(" "), &three, &moved.join(" "), &moved)); // a line gone, one added
        assert!(!same_text(&three.join(" "), &three, &three[1..].join(" "), &three[1..])); // the top one gone
    }

    #[test]
    fn a_translation_that_follows_leaves_with_its_english() {
        let t = Instant::now();
        let mut p = Presenter { follow: true, ..Presenter::default() };
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(600)), vec![Act::Show { area: A.into(), seq: 1 }]); // 600 ms to translate
        p.ended(A, 1, t + ms(3000));
        assert_eq!(p.tick(t + ms(3001)), vec![Act::Hide { area: A.into() }]); // not 600 ms later
        // stacked: a line joined at 5 s (no end told for the block up), the new block's translation
        // replaces it when ready; the new block's English gone ends the old one too if it never came
        p.ready(A, 2, t + ms(4000));
        assert_eq!(p.tick(t + ms(4100)), vec![Act::Show { area: A.into(), seq: 2 }]);
        assert!(p.tick(t + ms(5050)).is_empty()); // (seq 3 seen at 5 s: no end for 2)
        p.ended(A, 3, t + ms(5500)); // seq 3's English gone before its translation came
        assert_eq!(p.tick(t + ms(5501)), vec![Act::Hide { area: A.into() }]);
    }

    #[test]
    fn a_translation_that_came_late_stays_long_enough_to_be_read() {
        let t = Instant::now();
        let mut p = Presenter { follow: true, ..Presenter::default() };
        // the English was up for half a second; its translation took 600 ms
        p.ended(A, 1, t + ms(500));
        p.left.insert((A.into(), 1));
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(600)), vec![Act::Show { area: A.into(), seq: 1 }]);
        assert!(p.tick(t + ms(640)).is_empty()); // (not gone on the next tick)
        assert!(p.tick(t + ms(1300)).is_empty());
        assert_eq!(p.tick(t + ms(1401)), vec![Act::Hide { area: A.into() }]);
        // (the next line waiting to go up isn't kept waiting by it)
        p.ended(A, 2, t + ms(2500));
        p.ready(A, 2, t + ms(2000));
        assert_eq!(p.tick(t + ms(2600)), vec![Act::Show { area: A.into(), seq: 2 }]);
        p.ready(A, 3, t + ms(2600));
        assert_eq!(p.tick(t + ms(2650)), vec![Act::Show { area: A.into(), seq: 3 }]);
        // (a line replaced by the next one's English leaves with its own: not left over the next line)
        let mut p = Presenter { follow: true, ..Presenter::default() };
        p.ended(A, 1, t + ms(500));
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(600)), vec![Act::Show { area: A.into(), seq: 1 }]);
        assert_eq!(p.tick(t + ms(640)), vec![Act::Hide { area: A.into() }]);
    }

    #[test]
    fn stacked_lines_replace_the_block_at_once() {
        let t = Instant::now();
        let mut p = Presenter::default();
        p.ready(A, 1, t);
        assert_eq!(p.tick(t + ms(300)), vec![Act::Show { area: A.into(), seq: 1 }]); // 300 ms after its English
        // a line added under it at 2 s: the new block's translation goes up as soon as it's ready, not
        // 300 ms later (the time the first block took)
        p.ended(A, 1, t + ms(2000));
        p.ready_now(A, 2, t + ms(2000));
        assert_eq!(p.tick(t + ms(2050)), vec![Act::Show { area: A.into(), seq: 2 }]);
        // (and a plain one waits as before)
        p.ended(A, 2, t + ms(4000));
        p.ready(A, 3, t + ms(4000));
        assert!(p.tick(t + ms(4010)).is_empty());
    }
}

// ------------------------------------------------------------------------------------- reading

/// What one pass of the reading looks at.
pub enum Input<'a> {
    /// No picture now (nothing captured yet, the source closed): what was up goes after a while.
    Nothing,
    /// The whole frame, read with the host's OCR: the areas, and the game's pages.
    Frame(&'a Arc<FrameData>, &'a Ocr),
    /// The frame's size, and each area's crop (by area id) with the words the host's own OCR read in
    /// it. No game pages (they need the whole frame and OCR of their own regions). An area missing
    /// here reads as empty.
    Areas { w: u32, h: u32, reads: HashMap<String, AreaRead> },
}

/// One area read by the host: its crop (as `Crop::from_frame` cuts it) and the words in it, in crop
/// pixels. `sure`: the reading is settled (false: text still animating in; it waits longer).
pub struct AreaRead {
    pub crop: Crop,
    pub words: Vec<Word>,
    pub sure: bool,
}

/// The reading's state from one pass to the next.
struct ReadState {
    sizes: SizeLock,
    states: HashMap<String, AreaState>,
    seq_counter: u64,
    screen: Option<screens::ScreenLayout>,
    screen_checked: Instant,
    // when the red title was last seen missing (None = it is on screen)
    title_missing_since: Option<Instant>,
    // pause-menu text already sent to the translator (once per session)
    menu_asked: std::collections::HashSet<String>,
    /// how many times each page text failed at the translator (see `menu_gave_up`)
    menu_fails: HashMap<String, (u8, Instant)>,
    // Every state of a pause-menu tab seen so far (tab, picture of the menu area, its lines with
    // Arabic). Some pages alternate by themselves — the Settings controller diagram switches
    // between its "press" and "hold" labels every ~3 s — and a state seen before comes back at
    // once, complete, without reading it again.
    menu_states: Vec<(String, Vec<u8>, Vec<screens::MenuText>)>,
    // target language of what is on screen and in the caches
    last_lang: String,
    // a profile page still has pieces waiting for the translator (other languages than Arabic)
    screen_missing: bool,
    // the game's pages script (pagescript.rs), loaded again when the game or the script changes
    pages: Option<pagescript::Pages>,
    pages_for: (String, u64),
    // a load that left the game without pages (a script that failed to load) is tried again a few
    // times, spaced out: how many so far, and when the last was
    pages_tries: (u32, Instant),
    // when a page followed like a menu was last read with OCR (see `settling` below)
    menu_read_at: Instant,
    // no picture since (the window closed, the card unplugged, OBS failing)
    no_frame_since: Option<Instant>,
    // pause-menu text the translator couldn't translate is asked again now and then
    menu_retry_at: Instant,
    // the page on screen last time round (to tell its script when it goes)
    ended_check: Option<String>,
}

impl ReadState {
    fn new(paths: &Paths) -> Self {
        ReadState {
            sizes: SizeLock::load(paths.data.join("text-sizes.json")),
            states: HashMap::new(),
            seq_counter: 0,
            screen: None,
            screen_checked: Instant::now() - Duration::from_secs(10),
            title_missing_since: None,
            menu_asked: std::collections::HashSet::new(),
            menu_fails: HashMap::new(),
            menu_states: Vec::new(),
            last_lang: String::new(),
            screen_missing: false,
            pages: None,
            pages_for: (String::new(), u64::MAX),
            pages_tries: (0, Instant::now()),
            menu_read_at: Instant::now() - Duration::from_secs(10),
            no_frame_since: None,
            menu_retry_at: Instant::now(),
            ended_check: None,
        }
    }
}

/// The reading, driven by the host: `step` a few times a second (it says how long to wait before
/// the next). Its translator and presenter threads end when it's dropped. Not `Send` (a game's pages
/// script lives in it): make it on the thread that steps it.
pub struct Reader {
    ctx: Context,
    latest: Arc<Mutex<HashMap<String, u64>>>,
    jobs: JobsTx,
    present: mpsc::Sender<PMsg>,
    state: Option<ReadState>,
    /// the last line number given: a reading started afresh after one that panicked goes on from it
    seq_floor: u64,
    /// readings that panicked and were skipped (see `step_safely`)
    pub panics: u64,
    panics_running: u64,
}

/// The way to the two translators. The first has the spoken lines and the instructions; the second (the "side"
/// one, with a translator over the network only — the offline ones answer in their own time and a second copy
/// of their model is memory for nothing) has the menus' and cards' text, whose requests may take long, and a
/// spoken line when the first has been held by one request for `HELD_LONG`: before, one request that didn't
/// answer kept every line after it waiting for as long as it was allowed.
#[derive(Clone)]
pub struct JobsTx {
    lines: mpsc::Sender<Job>,
    side: mpsc::Sender<Job>,
}

/// Whether the second translator is used (set by the first from the settings), when the first began the
/// request it is on (ms since `T0`; 0: none), and whether the second is on one.
/// When each area's text was last read on screen (`ms_now`): a translation that keeps failing is asked for again
/// only while its line is still being read — whichever way it went (gone, no picture, the area off, the reader
/// stopped), the reads stop. See the translator's loop.
static LINE_SEEN: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
fn line_seen(area: &str) {
    LINE_SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(HashMap::new).insert(area.to_string(), ms_now());
}
fn line_seen_lately(area: &str) -> bool {
    let at = LINE_SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().and_then(|m| m.get(area).copied());
    at.is_some_and(|at| ms_now().saturating_sub(at) < 1000)
}
/// When each area's line up was last read (`.0`), and when other text was last read in its place (`.1`), `ms_now`:
/// other text read since the line was — the next line, not yet taken as one — and a translation of the line up that
/// comes just then waits to see which it is. See `other_in_place`.
static UP_OR_OTHER: Mutex<Option<HashMap<String, (u64, u64)>>> = Mutex::new(None);
fn read_in_area(area: &str, the_line_up: bool) {
    let mut m = UP_OR_OTHER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let e = m.get_or_insert_with(HashMap::new).entry(area.to_string()).or_insert((0, 0));
    if the_line_up {
        e.0 = ms_now();
    } else {
        e.1 = ms_now();
    }
}
fn other_in_place(area: &str) -> bool {
    UP_OR_OTHER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().and_then(|m| m.get(area).copied()).is_some_and(|(up, other)| other > up)
}
/// An answer with nothing in it for a line that has words is a failure, asked for again like one: it went on as a
/// translation — nothing shown, nothing said, nothing asked again, the line without its Arabic for all its stay.
fn nothing_is_a_failure(r: (anyhow::Result<translate::Segments>, bool), en: &str) -> (anyhow::Result<translate::Segments>, bool) {
    let blank = r.0.as_ref().is_ok_and(|segs| segs.iter().all(|s| s.0.trim().is_empty()));
    if blank && en.chars().filter(|c| c.is_alphabetic()).count() >= 2 {
        return (Err(anyhow::anyhow!("the translator answered with nothing")), r.1);
    }
    r
}
/// Jobs put on the first translator's queue, and jobs it has taken off it: more sent than taken is a line waiting
/// behind the one in hand.
static LINES_SENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LINES_TAKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Whether a failed answer is worth asking for again for as long as its line is up: the network or the service for
/// a moment — not an answer that will be the same every time (not in the memory, no model, a bad request).
fn worth_asking_on(err: &str) -> bool {
    let m = err.to_lowercase();
    ["answered with nothing", "500", "502", "503", "504", "timed out", "timeout", "connection", "network", "dns", "reset", "unreachable", "temporar", "overloaded", "busy", "broken pipe", "eof"].iter().any(|w| m.contains(w))
}
static SIDE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LINES_BUSY_SINCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SIDE_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static T0: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
const HELD_LONG: Duration = Duration::from_millis(1200);

fn ms_now() -> u64 {
    T0.elapsed().as_millis() as u64 + 1
}

/// Which translator a job goes to (true: the second): see `JobsTx`.
fn to_side(menu: bool, side_on: bool, lines_busy_for: Option<Duration>, side_busy: bool) -> bool {
    side_on && (menu || (!side_busy && lines_busy_for.is_some_and(|d| d >= HELD_LONG)))
}

impl JobsTx {
    fn send(&self, j: Job) -> Result<(), mpsc::SendError<Job>> {
        use std::sync::atomic::Ordering::Relaxed;
        let since = LINES_BUSY_SINCE.load(Relaxed);
        let busy_for = (since != 0).then(|| Duration::from_millis(ms_now().saturating_sub(since)));
        if to_side(j.area == MENU_TEXT || j.area == SCREEN_REASON, SIDE_ON.load(Relaxed), busy_for, SIDE_BUSY.load(Relaxed)) {
            self.side.send(j)
        } else {
            LINES_SENT.fetch_add(1, Relaxed);
            self.lines.send(j)
        }
    }
}

/// Start the translator and presenter threads, and the reading that feeds them.
pub fn start(ctx: Context) -> Reader {
    let latest = Arc::new(Mutex::new(HashMap::new()));
    let (tx, rx) = mpsc::channel::<Job>();
    let (side_tx, side_rx) = mpsc::channel::<Job>();
    let (ptx, prx) = mpsc::channel::<PMsg>();
    // (each started again after an error, with the same queue: see log::supervise)
    {
        let (s, l) = (ctx.sink.clone(), ctx.live.clone());
        crate::log::spawn_supervised("present", move || present_loop(s.clone(), &prx, l.clone()));
    }
    {
        let (c, l, p) = (ctx.clone(), latest.clone(), ptx.clone());
        crate::log::spawn_supervised("translate", move || translate_loop(c.clone(), l.clone(), &rx, p.clone(), false));
        // (a second translator for the menus' text, and for a spoken line when the first is held by a request
        // that doesn't answer: see `JobsTx`)
        let (c, l, p) = (ctx.clone(), latest.clone(), ptx.clone());
        crate::log::spawn_supervised("translate-side", move || translate_loop(c.clone(), l.clone(), &side_rx, p.clone(), true));
        crate::watchdog::start();
        crate::log::spawn_supervised("words", crate::english::warm);
    }
    Reader { state: Some(ReadState::new(&ctx.paths)), ctx, latest, jobs: JobsTx { lines: tx, side: side_tx }, present: ptx, seq_floor: 0, panics: 0, panics_running: 0 }
}

impl Reader {
    pub fn context(&self) -> &Context {
        &self.ctx
    }

    /// `step`, a panic in it caught: that frame is skipped (the panic hook has logged what and where),
    /// and the next reading starts afresh. One bad picture — a message bubble at the picture's very
    /// edge — must not stop every translation for seconds, again and again while it stays up.
    pub fn step_safely(&mut self, input: Input) -> Duration {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.step(input))) {
            Ok(wait) => {
                self.panics_running = 0;
                wait
            }
            Err(_) => {
                self.panics += 1;
                self.panics_running += 1;
                crate::vlog!("[reading] a reading panicked and was skipped ({} so far)", self.panics);
                // (the same picture may panic again and again: the wait grows, to a second)
                Duration::from_millis((50 * self.panics_running).min(1000))
            }
        }
    }

    /// One pass: every enabled area of the input read; text that stays the same long enough goes
    /// to the translator; a game page found takes over. How long to wait before the next pass.
    pub fn step(&mut self, input: Input) -> Duration {
        let ReadState {
            mut sizes,
            mut states,
            mut seq_counter,
            mut screen,
            mut screen_checked,
            mut title_missing_since,
            mut menu_asked,
            mut menu_fails,
            mut menu_states,
            mut last_lang,
            mut screen_missing,
            mut pages,
            mut pages_for,
            mut pages_tries,
            mut menu_read_at,
            mut no_frame_since,
            mut menu_retry_at,
            mut ended_check,
        } = self.state.take().unwrap_or_else(|| {
            // The reading before this one panicked and left no state (see `step_safely`): start afresh,
            // line numbers going on from the last given, and what was up taken down — a translation or a
            // page whose state is lost would stay on the picture for good.
            let mut fresh = ReadState::new(&self.ctx.paths);
            fresh.seq_counter = self.seq_floor + 1000;
            let _ = self.present.send(PMsg::ClearAll { upto: fresh.seq_counter });
            let mut none = None;
            hide_screen(&*self.ctx.sink, &self.ctx.live, &self.latest, &mut none);
            fresh
        });
        let (ctx, latest, jobs, present) = (&self.ctx, &self.latest, &self.jobs, &self.present);
        macro_rules! done {
            ($wait:expr) => {{
                let wait = $wait;
                self.seq_floor = seq_counter;
                self.state = Some(ReadState {
                    sizes,
                    states,
                    seq_counter,
                    screen,
                    screen_checked,
                    title_missing_since,
                    menu_asked,
                    menu_fails,
                    menu_states,
                    last_lang,
                    screen_missing,
                    pages,
                    pages_for,
                    pages_tries,
                    menu_read_at,
                    no_frame_since,
                    menu_retry_at,
                    ended_check,
                });
                return wait;
            }};
        }
        let c = ctx.cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let t0 = Instant::now();
        // (the player's, or the game's own: see Config::timing)
        let (interval_ms, stable_ms, clear_after_ms) = c.timing();
        // (which translators the jobs of this pass go to: by the translator chosen now)
        SIDE_ON.store(translate::over_network(&c.engine), std::sync::atomic::Ordering::Relaxed);
        // (no more often than the performance mode allows now)
        let interval_ms = interval_ms.max(crate::perf::READ_FLOOR_MS.load(std::sync::atomic::Ordering::Relaxed));
        // (VI Translator's ready translations used or not: the memory takes them in or leaves them out)
        ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).use_shared(c.shared_translations);
        if c.target_lang != last_lang {
            // another language: everything shown and cached is in the old one
            last_lang = c.target_lang.clone();
            let l = langs::get(&c.target_lang);
            *ctx.live.live_lang.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::json!({ "code": l.code, "rtl": l.rtl });
            ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).set_lang(&c.target_lang);
            menu_asked.clear();
            menu_fails.clear();
            menu_states.clear();
            {
                let mut mc = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                mc.lang = c.target_lang.clone();
                mc.clear();
            }
            ctx.live.menu_steady.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
            ctx.live.menu_failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
            if screen.is_some() {
                hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
            }
            for st in states.values_mut() {
                st.current.clear();
                st.current_lines.clear();
                st.candidate.clear();
                st.candidate_lines.clear();
            }
            let _ = present.send(PMsg::ClearAll { upto: seq_counter });
        }
        // pause-menu text the translator failed on: asked again when it's read again (every 30 s at most)
        // (every 5 s while the translator has nothing to do: a failed word is asked again sooner)
        let retry_after = if crate::perf::translating_for().is_none() { Duration::from_secs(5) } else { Duration::from_secs(30) };
        // (the lines asked for are told apart from every new reading — each one compared with them all: a long
        // session's thousands of misread variants made every reading slower. The translations themselves are
        // kept in the menu cache, so a line asked again is found there first)
        if menu_asked.len() > 4000 {
            menu_asked.clear();
            menu_fails.clear();
        }
        if menu_retry_at.elapsed() >= retry_after {
            menu_retry_at = Instant::now();
            // (given up a while ago: asked again when it's next read)
            menu_fails.retain(|en, (n, at)| {
                let rested = *n >= MENU_TRIES && at.elapsed() >= MENU_REST;
                if rested {
                    menu_asked.remove(en);
                }
                !rested
            });
            for en in std::mem::take(&mut *ctx.live.menu_failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
                // (three times at the most: a text the translator turns down every time — a refusal, a note, nothing —
                // was asked again every five seconds for as long as its page stayed open, each a paid request)
                if menu_gave_up(&mut menu_fails, &en) {
                    continue;
                }
                menu_asked.remove(&en);
            }
        }
        screens::use_words_for(&c.game(), &c.target_lang);
        let (frame, ocr_now, mut reads, size) = match input {
            Input::Nothing => (None, None, HashMap::new(), None),
            Input::Frame(f, o) => (Some(f), Some(o), HashMap::new(), Some((f.w, f.h))),
            Input::Areas { w, h, reads } => (None, None, reads, Some((w, h))),
        };
        if size.is_none() {
            // No picture: once that has lasted as long as an English line may blink out, what was up
            // goes, as if the game took it away (else a page and the last line stay on the OBS page).
            let since = *no_frame_since.get_or_insert_with(Instant::now);
            // (a stream from a console drops frames now and then: a gap shorter than the floor isn't the
            // game taking its text away)
            if since.elapsed() >= Duration::from_millis(clear_after_ms.max(DROPOUT_FLOOR_MS)) {
                if screen.is_some() {
                    hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
                }
                for (id, st) in states.iter_mut() {
                    if st.current_seq != 0 {
                        let at = st.last_seen.unwrap_or(since);
                        let _ = present.send(PMsg::Ended { area: id.clone(), seq: st.current_seq, at, gone: false });
                    }
                    *st = AreaState::default();
                }
            }
        } else {
            no_frame_since = None;
        }
        if let Some((fw, fh)) = size {
            // another resolution: the text sizes are measured again
            sizes.at_resolution(fw, fh);
            if let (Some(frame), Some(ocr)) = (frame, ocr_now) {
                // ---- game pages (the game's pages script finds and reads them; pagescript.rs) ----
                // Appear: each page's `present` (cheap) every frame, then its `read`.
                // Stay: `same` every frame — the translation stays exactly as long as the page does — with
                //       the page's hold rules, or followed like a menu (`hold.follow`).
                let now_for = (c.game(), pagescript::GENERATION.load(std::sync::atomic::Ordering::Relaxed));
                let changed = now_for != pages_for;
                let retry = pages.is_none()
                    && pages_tries.0 < 3
                    && pages_tries.1.elapsed() >= Duration::from_secs(30)
                    && pagescript::files(&ctx.paths.data, &now_for.0).0.exists();
                if changed || retry {
                    pages_tries = (if changed { 0 } else { pages_tries.0 + 1 }, Instant::now());
                    // (the states a menu's tabs were seen in belong to the script that read them)
                    menu_states.clear();
                    pages = pagescript::Pages::for_game(&now_for.0, &ctx.paths.data);
                    if let (Some(p), true) = (&pages, std::env::var_os("VI_TRANSLATOR_DEBUG").is_some()) {
                        crate::vlog!("[pages] {} script ({}): {:?}", now_for.0, p.origin, p.list.iter().map(|i| &i.id).collect::<Vec<_>>());
                    }
                    pages_for = now_for;
                }
                // the script's pages whose switch is on in the profile
                // (each game page read with the reader the player chose on its switch)
                crate::ocr::set_page_readers(c.page_readers());
                let script_pages: Vec<String> = pages
                    .as_ref()
                    .map(|p| p.list.iter().filter(|i| !i.alongside && p.page_on(&c.profile_opts, i)).map(|i| i.id.clone()).collect())
                    .unwrap_or_default();
                let screens_on = !script_pages.is_empty();
                // (the parts of a page the player switches one by one: what its script reads, `vi.on`)
                if let Some(p) = &pages {
                    p.set_switches(&c.profile_opts);
                }
                let mut found: Option<screens::ScreenLayout> = None;
                // A page on screen whose switch was just turned off (Game pages) goes now, not when the game
                // closes it.
                if let Some(old) = &screen {
                    let on = pages.as_ref().and_then(|p| p.info(&old.id).map(|i| p.page_on(&c.profile_opts, i)));
                    // (a page its script no longer has goes too)
                    if on != Some(true) {
                        hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
                    }
                }
                // (a painted-out word's patch over ground that has moved since — the camera turning behind the
                // corner's buttons — is taken out: see screens::drop_stale_patches)
                if let Some(layout) = screen.as_mut() {
                    if screens::drop_stale_patches(layout, &frame, Instant::now()) {
                        *ctx.live.screen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::to_value(&*layout).ok();
                        ctx.sink.emit("screen", serde_json::to_value(Some(&*layout)).unwrap_or_default());
                    }
                }
                if screens_on {
                    match &screen {
                        None => {
                            if let Some(p) = &pages {
                                for id in &script_pages {
                                    if let Some(k) = p.present(id, &frame, &ocr) {
                                        found = p.read(id, &frame, &ocr, &k);
                                        if found.is_some() {
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        // A script's page is up. Without hold rules (captions): still the same? Else read it
                        // again, or it's gone. With them (Mission Failed): kept while its title blinks out
                        // (up to hold_ms), ended once the screen is dark, read again every reread_ms.
                        Some(old) if screens::menu_rects(old).is_none() && pages.as_ref().is_some_and(|p| p.has(&old.id)) => {
                            let p = pages.as_ref().expect("checked");
                            let id = old.id.clone();
                            let info = p.info(&id).cloned().unwrap_or_default();
                            let still = p.same(&id, &frame, &ocr, old) == Some(true);
                            if info.hold_ms == 0 && info.reread_ms == 0 {
                                if !still {
                                    match p.present(&id, &frame, &ocr).and_then(|k| p.read(&id, &frame, &ocr, &k)) {
                                        Some(l) => found = Some(l),
                                        None => hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen),
                                    }
                                }
                            } else {
                                if still {
                                    title_missing_since = None;
                                }
                                let missing = title_missing_since.get_or_insert_with(Instant::now).elapsed();
                                if !still && ((info.end_when_dark && screens::is_dark(&frame)) || missing > Duration::from_millis(info.hold_ms)) {
                                    hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
                                    title_missing_since = None;
                                } else if !still {
                                    // still fading: keep showing, no re-read
                                } else if info.reread_ms > 0 && screen_checked.elapsed() >= Duration::from_millis(info.reread_ms) {
                                    screen_checked = Instant::now();
                                    if let Some(mut l) = p.present(&id, &frame, &ocr).and_then(|k| p.read(&id, &frame, &ocr, &k)) {
                                        screens::keep_measured(&mut l, old);
                                        found = Some(l);
                                    }
                                }
                            }
                        }
                        // A page followed like a menu (`hold.follow`): gone the moment the script's `same`
                        // says so; its boxes watched every frame, read again when they change.
                        Some(old) if screens::menu_rects(old).is_some() && pages.as_ref().is_some_and(|p| p.has(&old.id)) => {
                            let id = old.id.clone();
                            let (content_rect, buttons_rect) = screens::menu_rects(old).expect("checked");
                            let p = pages.as_ref().expect("checked");
                            let pause_present = |f: &FrameData| p.same(&id, f, &ocr, old) == Some(true);
                            let reread = |f: &FrameData| match p.can(&id, "reread") {
                                true => p.reread(&id, f, &ocr, old),
                                false => p.present(&id, f, &ocr).and_then(|k| p.read(&id, f, &ocr, &k)),
                            };
                            let full_read = |f: &FrameData| p.present(&id, f, &ocr).and_then(|k| p.read(&id, f, &ocr, &k));
                            // Every frame: a menu line whose English changed or went away loses its Arabic
                            // at once, and the menu is read again straight away.
                            let gone = old.menu.iter().any(|m| !screens::region_same(&frame, &m.rect, &m.sig))
                                || old.labels.iter().any(|l| !screens::region_same(&frame, &l.rect, &l.sig))
                                || !screens::region_same(&frame, &buttons_rect, &old.buttons_sig);
                            // Read again only when something changed (or every 3 s, to be safe): re-reading a
                            // still menu only makes OCR's boxes shift a few pixels.
                            let changed = screens::content_changed_in(&frame, &content_rect, &old.content_sig);
                            let due = screen_checked.elapsed() >= Duration::from_secs(3);
                            // Only the content area's picture moved, not a translated box, tab or button row (an
                            // animated picture, a live map, the game behind the menu): read again at most once
                            // a second, not every frame.
                            let settling = changed && !gone && !due && menu_read_at.elapsed() < Duration::from_secs(1);
                            // a state of this tab seen before, matching what's on screen now
                            let tab = format!("{id}/{}", screens::selected_tab_name(old).unwrap_or(""));
                            let known = (gone || changed)
                                .then(|| menu_states.iter().find(|(t, sig, _)| *t == tab && !screens::content_changed_in(&frame, &content_rect, sig)))
                                .flatten()
                                .filter(|(_, sig, _)| *sig != old.content_sig);
                            // (not there on one frame — a blurred frame of the stream, a call of the script cut
                            // short by its time limit — is not gone: the whole menu's Arabic blinked out and was
                            // read again from nothing. Gone once it has been missing for a few frames' time.)
                            // (a call of the page's script that was cut — its time limit, an error — found nothing because
                            // it didn't finish: that says nothing of the page. Not known: kept, and not counted.)
                            let cut_before = crate::pagescript::calls_cut();
                            let there = pause_present(&frame);
                            let unknown = !there && crate::pagescript::calls_cut() != cut_before;
                            if there {
                                title_missing_since = None;
                                MENU_MISSES.store(0, std::sync::atomic::Ordering::Relaxed);
                            }
                            // (not known for two seconds on end — a script that fails whenever its page is away —
                            // is as good as not there: the menu's Arabic must not stay over the game)
                            // (the clock runs for as long as the checks go on being cut: it starts again only when one
                            // finishes — found or not — never because its own two seconds ran out)
                            let cut = unknown;
                            let unknown = cut && {
                                let since = MENU_UNKNOWN_SINCE.load(std::sync::atomic::Ordering::Relaxed);
                                let now_ms = ms_now();
                                if since == 0 {
                                    MENU_UNKNOWN_SINCE.store(now_ms, std::sync::atomic::Ordering::Relaxed);
                                }
                                unknown_stands(since, now_ms)
                            };
                            if there || !cut {
                                MENU_UNKNOWN_SINCE.store(0, std::sync::atomic::Ordering::Relaxed);
                            }
                            if unknown {
                                // (as it was)
                            } else if !there {
                                let misses = MENU_MISSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                                if menu_gone(misses, title_missing_since.get_or_insert_with(Instant::now).elapsed()) {
                                    hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
                                    title_missing_since = None;
                                    MENU_MISSES.store(0, std::sync::atomic::Ordering::Relaxed);
                                }
                            } else if let Some((_, sig, menu)) = known {
                                let mut l = old.clone();
                                (l.menu, l.content_sig) = (menu.clone(), sig.clone());
                                screen_checked = Instant::now();
                                found = Some(l);
                            } else if gone && !due && old.labels.iter().all(|l| screens::region_same(&frame, &l.rect, &l.sig)) {
                                // Same tab, its content changed (the controller diagram swapped labels): read
                                // the menu again right now (~150 ms), so the old lines go and the new ones come
                                // together, with no half-empty moment in between.
                                screen_checked = Instant::now();
                                menu_read_at = Instant::now();
                                match reread(&frame) {
                                    Some(l) => found = Some(l),
                                    None => {
                                        // The page wasn't ready (a list's selection still sliding): keep its list rows
                                        // (the same words, a highlight moving past them: not dropped to English for a
                                        // moment), but not other text that changed (a panel showing the next topic);
                                        // and try again shortly, not in 3 s.
                                        let mut l = old.clone();
                                        l.menu.retain(|m| m.item || screens::region_same(&frame, &m.rect, &m.sig));
                                        found = Some(l);
                                        screen_checked = Instant::now() - Duration::from_millis(2800);
                                    }
                                }
                            } else if gone && !due {
                                // drop what changed now; read the menu again on the next pass (`due`)
                                let mut l = old.clone();
                                l.menu.retain(|m| screens::region_same(&frame, &m.rect, &m.sig));
                                screen_checked = Instant::now() - Duration::from_secs(10);
                                found = Some(l);
                            } else if settling || (!changed && !due && !gone) {
                                // nothing new on screen (or only the picture behind it moving): just add
                                // translations that arrived meanwhile
                                if old.menu.iter().any(|m| m.ar.is_empty()) || screen_missing {
                                    found = Some(old.clone());
                                }
                            } else {
                                screen_checked = Instant::now();
                                menu_read_at = Instant::now();
                                // same tabs as before: a quick re-read of just the menu; else a full read
                                let tabs_same = old.labels.iter().all(|l| screens::region_same(&frame, &l.rect, &l.sig));
                                let read = if tabs_same { reread(&frame) } else { full_read(&frame) };
                                match read {
                                    Some(l) => found = Some(l),
                                    // mid-transition (tabs sliding): try again in half a second
                                    None => screen_checked = Instant::now() - Duration::from_millis(2500),
                                }
                            }
                        }
                        // a page no script has any more (the script changed)
                        Some(_) => hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen),
                    }
                } else if screen.is_some() {
                    hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
                }
                // A script's page went: tell it (`ended`), so it can forget what it kept about it.
                {
                    let now_id = screen.as_ref().map(|s| s.id.clone()).or_else(|| found.as_ref().map(|l| l.id.clone()));
                    if ended_check != now_id {
                        if let (Some(p), Some(gone)) = (&pages, &ended_check) {
                            p.ended(gone, &frame);
                        }
                        ended_check = now_id;
                    }
                }
                if let Some(layout) = found.as_mut().filter(|l| !l.menu.is_empty()) {
                    // The page's text boxes: the layout's words, then this session's translations, then the
                    // translation memory; anything else is sent to the translator and shows on a later read.
                    // Other players' names (a friends list): the script marks them private — never
                    // translated, sent or kept.
                    *ctx.live.screen_private.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = layout.menu.iter().filter(|m| m.private).map(|m| [m.rect.x, m.rect.y, m.rect.w, m.rect.h]).collect();
                    layout.menu.retain(|m| !m.private);
                    // (what a row is said among, for the language models: the screen's name and the rows beside it —
                    // "Back" under "Brakes" and "Engine" is not "Back" under "Resume" and "Quit")
                    let rows: Vec<String> = layout.menu.iter().map(|m| m.en.clone()).collect();
                    let screen_name = format!("{} {}", layout.id, screens::selected_tab_name(layout).unwrap_or(""));
                    for m in layout.menu.iter_mut() {
                        // (a line of dialogue: its speaker's name as the language writes it, as a subtitle's is)
                        let said = !m.name.is_empty();
                        if said {
                            m.name = speaker::name_in(&c.target_lang, &m.name, None);
                        }
                        if m.fixed {
                            if m.ar.is_empty() {
                                m.ar = m.en.clone();
                            }
                            continue;
                        }
                        // (OCR may spell a line slightly differently from one read to the next; looked at only
                        // when the layout's words don't have it)
                        let cached = || {
                            let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            cache.similar(&m.en)
                        };
                        let remembered = || {
                            ctx.memory
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .get(&m.en, &[], &[])
                                .map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>())
                                .filter(|ar| translate::keeps_terms(&m.en, ar))
                        };
                        // a list item is one of the menu's known words, even when OCR garbled it (faint, greyed-out items)
                        // (also headings and short panel lines: the faint "Join Friends" title)
                        // (not what someone says: "Kirk here." is no row of a menu, however alike)
                        if !said && (m.item || m.heading || m.en.split_whitespace().count() <= 3) && !m.en.trim().starts_with('<') {
                            if let Some((en, ar)) = screens::menu_item_word(&m.en) {
                                m.en = en.to_string();
                                m.ar = ar.to_string();
                                continue;
                            }
                        }
                        let built_in = screens::menu_word(&m.en).map(String::from);
                        // (the layout's own word first; then what this item showed before, while it reads the same)
                        let steady = || ctx.live.menu_steady.lock().unwrap_or_else(std::sync::PoisonError::into_inner).similar(&m.en);
                        let found = built_in.or_else(steady).or_else(cached).or_else(remembered);
                        if let Some(ar) = &found {
                            let mut st = ctx.live.menu_steady.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if st.similar(&m.en).is_none() {
                                st.insert(m.en.clone(), ar.clone());
                            }
                        }
                        match found {
                            // a switcher "< Michael >" keeps its arrows
                            Some(ar) if m.en.trim().starts_with('<') && m.en.trim().ends_with('>') => m.ar = format!("< {ar} >"),
                            Some(ar) => m.ar = ar,
                            None => {
                                if !menu_asked.contains(&m.en) && !menu_asked.iter().any(|a| ocr::similar(a, &m.en)) && menu_asked.insert(m.en.clone()) {
                                    seq_counter += 1;
                                    let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: m.en.clone(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: Instant::now(), text_box: None, game_box: None, parts: Vec::new(), context: row_context(&screen_name, &rows, &m.en) });
                                }
                            }
                        }
                    }
                    // Stability from one read to the next, on the same tab: a line read a bit differently
                    // keeps its Arabic.
                    if let Some(old) = screen.as_ref().filter(|o| o.id == layout.id && screens::menu_rects(o).is_some() && screens::selected_tab_name(o) == screens::selected_tab_name(layout)) {
                        // (only OCR's jitter of a few pixels: a line that moved — a list scrolled, read once
                        // mid-scroll — takes its new place, or its Arabic would stay off by part of a row)
                        let near = |a: &screens::Rect, b: &screens::Rect| (a.y - b.y).abs() < a.h.min(b.h).max(0.001) * 0.25 && (a.x - b.x).abs() < 0.01;
                        // The same line found again (same place, similar words): keep its box, colours and
                        // Arabic exactly, so nothing shifts or changes wording between reads.
                        for m in layout.menu.iter_mut() {
                            // (the selected row's box is the game's white bar, measured exactly: it takes this read's
                            // place, or a bar that moved a few pixels — the selection arriving, a list settling after a
                            // scroll — would show the old box's edge beside it)
                            let selected = m.item && m.bg.eq_ignore_ascii_case("#ffffff");
                            // the picture there hasn't changed: it's the same text, whatever OCR made of it this time
                            // (unless this read found more of the game's icons for it: a first read while the page was
                            // still appearing can miss them, and would keep the line without them)
                            // (and the words largely the same: two paragraphs in the same place on the same background
                            // can look alike to that small picture, and the last topic's would stay)
                            if let Some(o) = old.menu.iter().find(|o| near(&o.rect, &m.rect) && !o.ar.is_empty() && o.icons.len() >= m.icons.len() && screens::same_words(&o.en, &m.en) && screens::region_same(&frame, &o.rect, &o.sig)) {
                                let rect = m.rect.clone();
                                *m = o.clone();
                                if selected {
                                    m.rect = rect;
                                }
                                continue;
                            }
                            if let Some(o) = old.menu.iter().find(|o| near(&o.rect, &m.rect) && ocr::similar(&o.en, &m.en)) {
                                // same place and words as before; colours and picture from this read (the
                                // selection's white highlight may have moved onto it or off it)
                                // (its Arabic and the icons it places go together; a read with more icons wins)
                                let (ar, icons) = if o.ar.is_empty() || m.icons.len() > o.icons.len() { (m.ar.clone(), m.icons.clone()) } else { (o.ar.clone(), o.icons.clone()) };
                                let rect = if selected || o.bg != m.bg { m.rect.clone() } else { o.rect.clone() };
                                *m = screens::MenuText { ar, icons, rect, right: o.right, ..m.clone() };
                            }
                        }
                    }
                    // Remember this state of the tab (and add lines an earlier read of it found but
                    // this one missed, if they're still on screen). Only a layout that matches the
                    // picture on screen — not one just trimmed while the page changes under it.
                    if let Some((content_rect, _)) = screens::menu_rects(layout).filter(|(r, _)| !screens::content_changed_in(&frame, r, &layout.content_sig)) {
                        let tab = format!("{}/{}", layout.id, screens::selected_tab_name(layout).unwrap_or(""));
                        // (the same row: on its line, and at its place or overlapping it — a script that lines a list's rows
                        // up moves their boxes, and the earlier, unaligned ones came back as rows this read "missed")
                        let near = |a: &screens::Rect, b: &screens::Rect| {
                            let overlap = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                            (a.y - b.y).abs() < a.h.min(b.h).max(0.001) * 0.6 && ((a.x - b.x).abs() < 0.03 || overlap > a.w.min(b.w) * 0.5)
                        };
                        if let Some(e) = menu_states.iter_mut().find(|(t, sig, _)| *t == tab && !screens::content_changed_in(&frame, &content_rect, sig)) {
                            for o in e.2.iter() {
                                if !o.ar.is_empty() && !layout.menu.iter().any(|m| near(&o.rect, &m.rect)) && screens::region_same(&frame, &o.rect, &o.sig) {
                                    layout.menu.push(o.clone());
                                }
                            }
                            (e.1, e.2) = (layout.content_sig.clone(), layout.menu.clone());
                        } else {
                            menu_states.push((tab, layout.content_sig.clone(), layout.menu.clone()));
                            if menu_states.len() > 16 {
                                menu_states.remove(0);
                            }
                        }
                    }
                }
                // The page's fixed words (title, tabs, buttons, the name block): the ones the script or the
                // layout's words didn't translate come from the translator, like the text boxes, and show
                // once translated.
                if let Some(layout) = found.as_mut() {
                    // (the lock, not a copy of the cache: the translator only waits a moment to add to it)
                    let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    // (a card's text read a letter off from one reading to the next is the text asked before: its
                    // translation, not a second one in other words that the card then went back and forth between.
                    // The same numbers and the same sense only: see `same_text_read`)
                    let mut ask = |en: &str| {
                        if menu_asked.contains(en) || menu_asked.iter().any(|a| same_text_read(a, en)) {
                            return;
                        }
                        menu_asked.insert(en.to_string());
                        seq_counter += 1;
                        let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: en.to_string(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: Instant::now(), text_box: None, game_box: None, parts: Vec::new(), context: None });
                    };
                    // (this session's translations, else the memory's: a page seen before shows translated
                    // at once after the app starts again, not word by word as the translator answers)
                    let remembered = |k: &str| -> Option<String> {
                        let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        if m.lang() != c.target_lang {
                            return None;
                        }
                        m.get(k, &[], &[]).map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>().trim().to_string()).filter(|a| !a.is_empty() && translate::keeps_terms(k, a))
                    };
                    let look = |k: &str| cache.map.get(k).cloned().or_else(|| remembered(k)).or_else(|| cache.near_by(k, 4, same_text_read));
                    screen_missing = localize_screen(layout, &look, &mut ask);
                    // (the mission cards where the settings put them: in their place, or a copy beside)
                    for card in &mut layout.cards {
                        card.in_place = c.cards_in_place;
                    }
                    drop(cache);
                } else if found.is_some() {
                    screen_missing = false;
                }
                if let Some(mut layout) = found {
                    // (the reason a mission failed, read a letter off from the reading before: the same reason — its
                    // translation stays; read anew it was cleared and translated again in other words every second
                    // or two while the screen stayed up)
                    if let Some(prev) = screen.as_ref().filter(|s| same_reason(&s.reason_en, &layout.reason_en)) {
                        layout.reason_en = prev.reason_en.clone();
                    }
                    // the reason is always drawn in the same size
                    // (measured only on a new page / new reason: refreshes reuse the frozen geometry)
                    let new_reason = screen.as_ref().is_none_or(|s| s.reason_en != layout.reason_en);
                    if new_reason && screens::menu_rects(&layout).is_none() {
                        layout.reason_line_h = sizes.size(&format!("__reason_{}@{}", layout.id, pages.as_ref().map_or(0, |p| p.version)), layout.reason_line_h);
                    }
                    // ...and so is the title (kept centred where the game's title is)
                    let th = if screen.is_none() && screens::menu_rects(&layout).is_none() && layout.title.h > 0.0 {
                        sizes.size(&format!("__title_{}@{}", layout.id, pages.as_ref().map_or(0, |p| p.version)), layout.title.h)
                    } else {
                        0.0
                    };
                    if th > 0.0 {
                        layout.title.y += (layout.title.h - th) / 2.0;
                        layout.title.h = th;
                    }
                    // (a card beside the game — the corner's actions, the car card — replaces nothing: the
                    // subtitles and instructions up stay up, and the ones on their way still come)
                    let page_beside = pages.as_ref().and_then(|p| p.info(&layout.id)).is_some_and(|i| i.beside);
                    layout.beside = page_beside;
                    let was_beside = screen.is_some() && ctx.live.screen_beside.load(std::sync::atomic::Ordering::Relaxed);
                    if screen.is_none() {
                        screen_checked = Instant::now();
                        title_missing_since = None;
                    }
                    if !page_beside && (screen.is_none() || was_beside) {
                        // The page replaces normal subtitles: clear what the areas were showing, right away
                        // (each line on screen ends now: logged, and its translation dropped if it's still
                        // on its way — see PMsg::ClearAll).
                        let now = Instant::now();
                        for (id, st) in states.iter_mut() {
                            if st.current_seq != 0 {
                                let _ = present.send(PMsg::Ended { area: id.clone(), seq: st.current_seq, at: now, gone: false });
                            }
                            st.current_start = None;
                            st.current.clear();
                            st.current_lines.clear();
                            st.candidate.clear();
                            st.candidate_lines.clear();
                            st.current_seq = 0;
                            seq_counter += 1;
                            latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(id.clone(), seq_counter);
                        }
                        let _ = present.send(PMsg::ClearAll { upto: seq_counter });
                    }
                    if screen.as_ref() != Some(&layout) {
                        let reason_changed = screen.as_ref().map(|s| s.reason_en != layout.reason_en).unwrap_or(true);
                        if reason_changed {
                            *ctx.live.screen_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::json!([]);
                            if !layout.reason_en.is_empty() {
                                seq_counter += 1;
                                latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(SCREEN_REASON.into(), seq_counter);
                                let _ = jobs.send(Job { area: SCREEN_REASON.into(), seq: seq_counter, en: layout.reason_en.clone(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: Instant::now(), text_box: None, game_box: None, parts: Vec::new(), context: None });
                            }
                        }
                        // (dev builds: which page, read off what — a page taken for one wrongly is found by this)
                        #[cfg(debug_assertions)]
                        {
                            let v = serde_json::to_value(&layout).unwrap_or_default();
                            let was = screen.as_ref().and_then(|s| serde_json::to_value(s).ok()).and_then(|s| s.get("id").cloned());
                            if was.as_ref() != v.get("id") {
                                let ens = |k: &str| v.get(k).and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|x| x.get("en").and_then(|e| e.as_str())).take(6).collect::<Vec<_>>().join(" | ")).unwrap_or_default();
                                crate::vlog!(
                                    "[page] detected {} | title {:?} | labels {} | menu {} | buttons {}",
                                    v.get("id").and_then(|x| x.as_str()).unwrap_or("?"),
                                    v.get("title_en").and_then(|x| x.as_str()).unwrap_or(""),
                                    ens("labels"),
                                    ens("menu"),
                                    ens("buttons")
                                );
                            }
                        }
                        // (looks and boxes as first measured while the page stays: screens::steady_layout)
                        let mut layout = layout;
                        crate::screens::steady_layout(&mut layout);
                        // (and no patch over ground known to be moving: not one for a frame at each reading)
                        crate::screens::drop_stale_patches(&mut layout, &frame, Instant::now());
                        *ctx.live.screen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::to_value(&layout).ok();
                        ctx.sink.emit("screen", serde_json::to_value(Some(&layout)).unwrap_or_default());
                        ctx.live.screen_active.store(true, std::sync::atomic::Ordering::Relaxed);
                        let beside = pages.as_ref().and_then(|p| p.info(&layout.id)).is_some_and(|i| i.beside);
                        ctx.live.screen_beside.store(beside, std::sync::atomic::Ordering::Relaxed);
                        screen = Some(layout);
                    }
                }
                // The pages up alongside the others (the game's buttons bottom right): looked for on every frame,
                // whatever else is up. (A page with buttons of its own — the map's column, a failed mission's —
                // keeps them: none drawn twice.)
                {
                    let own = screen.as_ref().is_some_and(|s| !s.buttons.is_empty());
                    let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner).map.clone();
                    let mut ask = |en: &str| {
                        if menu_asked.insert(en.to_string()) {
                            seq_counter += 1;
                            let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: en.to_string(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: Instant::now(), text_box: None, game_box: None, parts: Vec::new(), context: None });
                        }
                    };
                    alongside_pages(ctx, &c, pages.as_ref(), frame, ocr, own, &cache, &mut ask);
                }
                // (a card beside the game: the areas are read as ever, below)
                let beside = ctx.live.screen_beside.load(std::sync::atomic::Ordering::Relaxed);
                if screen.is_some() && !beside {
                    // (a page up and the phone in the hand too — a chat with a map pin picked shows the game's button
                    // bar, "SET DESTINATION", a page of its own: the phone is read all the same; its chat went untranslated)
                    // (not the pause menu: the phone behind it is a blur, and the menu's own BACK button made it a
                    // phone in the hand — its chat stayed up over the menu. The pause menu puts the phone's away)
                    let pause_menu = screen.as_ref().is_some_and(|s| s.id == "gta6_pause");
                    if screen.is_some() {
                        put_help_away(ctx);
                    }
                    if pause_menu {
                        put_phone_away(ctx);
                    } else if c.phone_text() && std::env::var_os("VI_TRANSLATOR_PHONE_PIECES").is_none() {
                        if let Some(ocr) = ocr_now {
                            let _ = phone_whole(ctx, &c, frame, ocr);
                        }
                    }
                    // The pause menu is checked on every new frame (its checks are tiny), so its Arabic
                    // goes the moment the English does: pace by the capture rate, not the read interval.
                    let pause = screen.is_some();
                    let pace = if pause { (1000 / c.capture_fps.clamp(1, 60) as u64).min(interval_ms) } else { interval_ms };
                    let spent = t0.elapsed();
                    // (normal areas pause while the page is up — but those the page keeps: read on below)
                    if screen.as_ref().is_none_or(|s| s.keep_areas.is_empty()) {
                        done!(Duration::from_millis(pace.max(30)).saturating_sub(spent));
                    }
                }
            } else if screen.is_some() {
                // (no whole frame to look for pages in)
                hide_screen(&*ctx.sink, &ctx.live, &latest, &mut screen);
            }

            // GTA VI's phone in the hand (WhatUp, Snapmatic): its text beside it (see phone.rs). Each piece
            // from the memory, or the translator (like a page's menu text: asked once, in the background,
            // shown when it comes); the contacts' names written as the speakers' are.
            if let (Some(f), Some(ocr)) = (frame, ocr_now) {
                // (the phone's screen is read whole, once it's still, not piece by piece here: see `phone_whole`.
                // VI_TRANSLATOR_PHONE_PIECES=1 reads it the old way, to compare the two on the same phone)
                let whole = c.phone_text() && std::env::var_os("VI_TRANSLATOR_PHONE_PIECES").is_none();
                let phone_read = whole && phone_whole(ctx, &c, f, ocr);
                let found = if c.phone_text() && !whole {
                    crate::phone::find_screen(&f.rgba, f.w, f.h)
                        // (a short light part, a Snapmatic post's caption: a phone only with its buttons up)
                        .or_else(|| crate::phone::find_screen_unsure(&f.rgba, f.w, f.h).filter(|_| crate::phone::phone_buttons(&crate::phone::read_buttons(ocr, &f.rgba, f.w, f.h))))
                        // (where the screen is, steady: a frame finding less of it is the last place — the reading
                        // turned upright round the same middle, the rows in the same places)
                        .map(|scr| {
                            let mut last = PHONE_SCREEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let prev = last.map(|(r, _)| r);
                            let scr = crate::phone::steady_screen(&mut last, scr, Instant::now());
                            // (the phone somewhere else now — turned to, walked with: its rows as read there, not
                            // the ones remembered from the last place, which came back as doubles)
                            if prev.is_some_and(|p| p.0.abs_diff(scr.0) > scr.2 / 5 || p.1.abs_diff(scr.1) > scr.3 / 5) {
                                ctx.live.phone_pieces.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
                                *PHONE_PNG.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                            }
                            scr
                        })
                        .map(|scr| {
                            let pose = PHONE_TRACKER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).shown();
                            (scr, crate::phone::read_screen_with(ocr, &f.rgba, f.w, f.h, scr, pose))
                        })
                        .inspect(|(scr, r)| {
                            if std::env::var_os("VIT_DEBUG_PHONE").is_some() {
                                crate::vlog!("[phone] screen {scr:?}: {} pieces: {:?}", r.pieces.len(), r.pieces.iter().map(|p| (p.title, p.avatar.is_some(), p.en.as_str())).collect::<Vec<_>>());
                            }
                        })
                        .filter(|(_, r)| !r.pieces.is_empty())
                        // (what the phone shows — a chat, the chat list, the home screen, a card — all of it: the phone is
                        // sure by now, found by its shape over two readings or by its own buttons; a light doorway never
                        // gets here. Before, only a chat with its header read was let through, and the chat list and
                        // home screen were never translated. The chat's header and messages are kept to tell one chat
                        // from another: see same_chat)
                        .inspect(|(_, r)| {
                            let now = Instant::now();
                            let words = chat_words(&r.pieces);
                            let mut at = PHONE_CHAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let mut shown = PHONE_CHAT_TEXT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if r.pieces.iter().any(|p| p.title) || at.is_none() || !same_chat(&shown, &words) {
                                *shown = words;
                            } else {
                                shown.extend(words);
                                shown.sort();
                                shown.dedup();
                            }
                            *at = Some(now);
                        })
                } else {
                    None
                };
                let now = Instant::now();
                match found {
                    Some((scr, read)) => {
                        *ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(now);
                        // (a phone held tilted: read upright — its pieces' places and pictures are in that frame,
                        // `fr`; its turn, and the pictures' column's slant in it, go to the overlay, drawn as turned)
                        let fr: &[u8] = read.upright.as_deref().unwrap_or(&f.rgba[..]);
                        let (turn, slant) = (read.angle, crate::phone::tilt_of(&read.pieces).unwrap_or(0.0));
                        let screen_own = read.screen;
                        // (the screen's corners as it is in the frame, and where each piece is on it: the overlay's
                        // second phone drawn through the same corners, each piece where it is on the screen)
                        // (the screen's corners not found this frame — the picture moving, a scroll's blur: the last ones
                        // found, a moment old at most; without them the overlay fell back to another layout and jumped)
                        let (quad, quad_in) = {
                            let mut last = PHONE_QUAD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            match (read.quad, read.quad_in_pieces) {
                                (Some(q), Some(qi)) => {
                                    *last = Some((q, qi, now));
                                    (Some(q), Some(qi))
                                }
                                _ => match *last {
                                    Some((q, qi, at)) if now.saturating_duration_since(at) < Duration::from_millis(1500) => (Some(q), Some(qi)),
                                    _ => (read.quad, read.quad_in_pieces),
                                },
                            }
                        };
                        // (the screen followed on every frame from here, so its Arabic stays stuck to it: set up on this
                        // frame with the corners just found; kept while readings find them near it — see phone_anchor)
                        if let Some(q) = read.quad {
                            crate::phone_anchor::with(|a| a.place(&f.rgba, f.w, f.h, q));
                        }
                        let anchor_gen = crate::phone_anchor::with(|a| a.is_set().then_some(a.generation));
                        let photos: Vec<[f64; 4]> = read.photos.iter().filter_map(|r| quad_in.and_then(|q| crate::phone::on_screen(q, *r))).collect();
                        // (an emoji sent on its own: where it is on the screen, and its picture as it is)
                        let stickers: Vec<serde_json::Value> = read
                            .stickers
                            .iter()
                            .filter_map(|r| {
                                let uv = quad_in.and_then(|q| crate::phone::on_screen(q, *r))?;
                                let png = crate::phone::part_png(read.upright.as_deref().unwrap_or(&f.rgba[..]), f.w, f.h, *r, (0, 0, r.2, r.3), 48)?;
                                use base64::Engine as _;
                                Some(serde_json::json!({ "uv": uv, "png": format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)) }))
                            })
                            .collect();
                        let uv = |r: (u32, u32, u32, u32)| quad_in.and_then(|q| crate::phone::on_screen(q, r)).map(|v| v.map(r3));
                        // (steady from one read to the next: a misreading keeps the first reading, a missed piece stays a moment)
                        let pieces = crate::phone::steady_for(&mut ctx.live.phone_pieces.lock().unwrap_or_else(std::sync::PoisonError::into_inner), read.pieces, scr, now, phone_hold(interval_ms).max(crate::phone::KEEP));
                        let (w, h) = (f.w as f64, f.h as f64);
                        let frac = |r: (u32, u32, u32, u32)| [r3(r.0 as f64 / w), r3(r.1 as f64 / h), r3(r.2 as f64 / w), r3(r.3 as f64 / h)];
                        let lang = c.target_lang.clone();
                        let mut out = Vec::new();
                        let read_btns = crate::phone::read_buttons(ocr, &f.rgba, f.w, f.h);
                        let btns = phone_button_words(ctx, f, &read_btns, &mut menu_asked, &mut seq_counter, jobs, now);
                        {
                            let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            for p in &pieces {
                                if p.title {
                                    let fg = p.look.fg;
                                    let bg = p.look.bg;
                                    // (the chat's header: its contact's picture at its end)
                                    let pic = p.avatar.and_then(|a| phone_png(format!("tav|{}", p.en), || crate::phone::part_png(fr, f.w, f.h, p.rect, (a.0, a.1, a.2, a.2), 56)));
                                    out.push(serde_json::json!({ "rect": frac(p.rect), "uv": uv(p.rect), "box_uv": p.bubble.and_then(uv), "title": true, "ar": speaker::name_in(&lang, &p.en, None), "fg": format!("#{:02x}{:02x}{:02x}", fg[0], fg[1], fg[2]), "bg": format!("#{:02x}{:02x}{:02x}", bg[0], bg[1], bg[2]), "avatar": pic }));
                                    continue;
                                }
                                // (its emojis as slots after its words, as the game's lines have them: "… babe ⟦1⟧")
                                let with_emoji = if p.emoji.is_empty() { p.en.clone() } else { format!("{} {}", p.en, (1..=p.emoji.len()).map(ocr::icon_token).collect::<Vec<_>>().join(" ")) };
                                let exact = m.get(&with_emoji, &crate::memory::slots(p.emoji.len()), &[]).map(|(segs, src)| (crate::memory::slot_text(&segs), src));
                                // (a chat list's row shows only its message's start, cut to fit: "Hey Jason. You
                                // good? I saw": the whole line it starts, the row cutting it to one line again; a
                                // reviewed whole line before a machine translation of the cut start)
                                let whole = if p.avatar.is_some() && exact.as_ref().is_none_or(|(_, src)| !crate::memory::trusted(src)) { m.starting_with(&p.en) } else { None };
                                let reviewed_now = matches!(&whole, Some((_, _, src)) if crate::memory::trusted(src)) || matches!(&exact, Some((_, src)) if crate::memory::trusted(src));
                                let ar = match (exact, whole) {
                                    (_, Some((_, ar, src))) if crate::memory::trusted(&src) => Some(ar),
                                    (Some((ar, _)), _) => Some(ar),
                                    (None, Some((_, ar, _))) => Some(ar),
                                    (None, None) => None,
                                };
                                // (a contact's row keeps the reviewed translation it was given while its message reads much
                                // the same: a reading a letter off missed the reviewed line, and the row flipped to the
                                // translator's own words and back several times a second)
                                let row_key = p.name.clone().filter(|_| p.avatar.is_some());
                                let ar = {
                                    let mut guard = PHONE_ROW_AR.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                                    let rows = guard.get_or_insert_with(HashMap::new);
                                    match (&row_key, &ar) {
                                        (Some(k), Some(a)) if reviewed_now => {
                                            rows.insert(k.clone(), (p.en.clone(), a.clone()));
                                            Some(a.clone())
                                        }
                                        // (the first translation it got, whatever its source, held too: a machine translation of
                                        // a reading a word different came out differently, and the row flipped between the two)
                                        (Some(k), Some(a)) if !rows.contains_key(k) => {
                                            rows.insert(k.clone(), (p.en.clone(), a.clone()));
                                            Some(a.clone())
                                        }
                                        // (a clearly cleaner reading of it — more of its words real words: "Hey this is Joey from
                                        // Coa..." for "Hev this is Jov from Co" — its translation in place of a misreading's)
                                        (Some(k), Some(a)) if rows.get(k).is_some_and(|(en, _)| {
                                            let real = |t: &str| t.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 3).count();
                                            real(&p.en) > real(en) + 1
                                        }) => {
                                            rows.insert(k.clone(), (p.en.clone(), a.clone()));
                                            Some(a.clone())
                                        }
                                        (Some(k), _) => match rows.get(k) {
                                            Some((en, a)) if ocr::similar(en, &p.en) || {
                                                // (most of its words the same: "hon my rum is be..." for "thnx hon my rum is be...")
                                                let ws = |t: &str| t.to_lowercase().split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).filter(|w| w.len() > 1).collect::<std::collections::HashSet<_>>();
                                                let (a1, b1) = (ws(en), ws(&p.en));
                                                !b1.is_empty() && a1.intersection(&b1).count() * 3 >= b1.len().max(a1.len()) * 2
                                            } => Some(a.clone()),
                                            _ => ar,
                                        },
                                        _ => ar,
                                    }
                                };
                                // (a translation with no words in it for words: the translator gave up on a cut
                                // line, "thnx hon 😘 my rum is be..." came back as a row of dots: none, not that;
                                // asked again without the cut word at its end, "thnx hon my rum is", shown with "…")
                                let has_words = |a: &str| !p.en.chars().any(char::is_alphabetic) || a.replace(|c: char| c == '{' || c == '}' || c.is_ascii_digit(), "").chars().any(char::is_alphabetic);
                                let cut_en = {
                                    let t = p.en.trim_end_matches(['.', '…', ' ']);
                                    if t.len() < p.en.len() { t.rsplit_once(' ').map(|(a, _)| a.to_string()).unwrap_or_else(|| t.to_string()) } else { t.to_string() }
                                };
                                let gave_up = cache.map.get(&p.en).is_some_and(|a| !has_words(a));
                                let ar = ar
                                    .or_else(|| cache.similar(&p.en))
                                    .filter(|a| has_words(a))
                                    .or_else(|| cache.map.get(&cut_en).filter(|a| has_words(a)).map(|a| format!("{}…", a.trim_end_matches(['.', '…', ' ']))));
                                let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                                // (a translation without its slots: the emojis after it)
                                let ar = ar.map(|a| if p.emoji.is_empty() || a.contains('{') { a } else { format!("{a} {}", (1..=p.emoji.len()).map(|i| format!("{{{i}}}")).collect::<String>()) });
                                // (a chat list's row shows while its message's translation comes: its contact, its picture)
                                let ar = if p.avatar.is_some() && p.en.is_empty() { Some(String::new()) } else { ar };
                                // (each picture as first sent for this piece: see PHONE_PNG)
                                let png = |kind: &str, o: (i32, i32, u32, u32), h: u32| {
                                    phone_png(format!("{kind}|{}|{}|{h}", p.name.as_deref().unwrap_or(""), p.en), || crate::phone::part_png(fr, f.w, f.h, p.rect, o, h))
                                };
                                if ar.is_none() && p.avatar.is_some() {
                                    out.push(serde_json::json!({
                                        "rect": frac(p.rect), "uv": uv(p.rect), "box_uv": p.bubble.and_then(uv), "ar": "", "name": p.name.as_ref().map(|n| speaker::name_in(&lang, n, None)),
                                        "bg": hex(p.look.bg), "fg": hex(p.look.fg), "edge": p.look.edge.map(hex),
                                        "avatar": p.avatar.and_then(|a| png("av", (a.0, a.1, a.2, a.2), 56)),
                                        "badge": p.badge.and_then(|b| png("bd", b, 28)),
                                    }));
                                }
                                // (a chat's message not translated yet: its English meanwhile, marked pending — it's in its place
                                // and size from the first reading, and only its words change when its translation comes; before,
                                // it appeared only then, and the chat's layout moved round it)
                                let ask_needed = ar.is_none();
                                let (ar, pending) = match ar {
                                    Some(a) => (Some(a), false),
                                    None if p.avatar.is_none() && !p.title && !p.en.trim().is_empty() => (Some(p.en.clone()), true),
                                    None => (None, false),
                                };
                                if ask_needed {
                                    let ask = if gave_up { cut_en.clone() } else { p.en.clone() };
                                    if !ask.is_empty() && !menu_asked.contains(&ask) && !menu_asked.iter().any(|a| ocr::similar(a, &ask)) && menu_asked.insert(ask.clone()) {
                                        seq_counter += 1;
                                        let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: ask, phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: now, text_box: None, game_box: None, parts: Vec::new(), context: None });
                                    }
                                }
                                match ar {
                                    Some(ar) => out.push(serde_json::json!({
                                        "rect": frac(p.rect), "uv": uv(p.rect), "box_uv": p.bubble.and_then(uv),
                                        "pending": pending,
                                        "ar": ar,
                                        // (the English it covers: the tests check none of it is left in the drawn bubble)
                                        "en": p.en,
                                        "name": p.name.as_ref().map(|n| speaker::name_in(&lang, n, None)),
                                        "bg": hex(p.look.bg),
                                        "fg": hex(p.look.fg),
                                        "label": p.look.label,
                                        "end": p.look.end,
                                        "edge": p.look.edge.map(hex),
                                        "boxed": p.look.boxed,
                                        // (a chat list's row: its contact's picture, as on the phone)
                                        "avatar": p.avatar.and_then(|a| png("av", (a.0, a.1, a.2, a.2), 56)),
                                        "preview": p.preview.and_then(|b| png("pv", b, 28)),
                                        "badge": p.badge.and_then(|b| png("bd", b, 28)),
                                        "emoji": p.emoji.iter().enumerate().filter_map(|(i, e)| phone_png(format!("em|{}|{i}", p.en), || crate::phone::part_png(fr, f.w, f.h, *e, (0, 0, e.2, e.3), 40))).collect::<Vec<_>>(),
                                    })),
                                    None => {}
                                }
                            }
                        }
                        let sbg = crate::phone::screen_bg(fr, f.w, f.h, scr, scr.1, scr.1 + scr.3);
                        // (what each piece is, by CouchSubs' rules on the phone's pose: incoming or
                        // outgoing, a note, a contact or a preview, the home screen's: phone_chat)
                        if let Some(pose) = PHONE_TRACKER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).shown() {
                            tag_roles(&mut out, &pose, f.w as f64 / f.h.max(1) as f64);
                        }
                        let v = serde_json::json!({ "screen": frac(scr), "screen_bg": format!("#{:02x}{:02x}{:02x}", sbg[0], sbg[1], sbg[2]), "pieces": out, "list": pieces.iter().any(|p| p.avatar.is_some() && !p.title), "buttons": btns, "turn": turn, "slant": slant, "screen_own": screen_own.map(frac), "quad": quad.map(|q| q.map(|(x, y)| [x / w, y / h])), "photos": photos, "stickers": stickers, "anchor": anchor_gen, "display": c.phone_display, "look": c.phone_look });
                        let mut up = ctx.live.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        if up.as_ref() != Some(&v) {
                            *up = Some(v.clone());
                            ctx.live.phone_active.store(true, std::sync::atomic::Ordering::Relaxed);
                            ctx.sink.emit("phone", v);
                        }
                    }
                    None => {
                        // GTA VI's message bubble at the bottom right (see chat.rs): its translation in a
                        // bubble like it, above it. Read again only when its box changes.
                        let chat = if c.phone_bubble() && !phone_read { crate::chat::find_bubble(&f.rgba, f.w, f.h) } else { None };
                        let bubble = chat.and_then(|r| {
                            let frac_r = screens::Rect { x: r.0 as f64 / f.w as f64, y: r.1 as f64 / f.h as f64, w: r.2 as f64 / f.w as f64, h: r.3 as f64 / f.h as f64 };
                            let sig = screens::region_sig(f, &frac_r);
                            let mut memo = ctx.live.chat_read.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let same = memo.as_ref().is_some_and(|(s, mr, _)| {
                                let near = mr.0.abs_diff(r.0) <= 12 && mr.1.abs_diff(r.1) <= 12 && mr.2.abs_diff(r.2) <= 12 && mr.3.abs_diff(r.3) <= 12;
                                near && s.iter().zip(&sig).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() / (sig.len().max(1) as u32) < 6
                            });
                            if !same {
                                // (with the reader the player chose for it — PaddleOCR by default, where there is one: read once a
                                // bubble comes, not every frame)
                                *memo = Some((sig, r, crate::chat::read_bubble(ocr.reader(c.reader_paddle("bubble")), &f.rgba, f.w, f.h, r)));
                            }
                            memo.as_ref().and_then(|m| m.2.clone()).map(|b| crate::chat::Bubble { rect: r, ..b })
                        });
                        let chat_v = bubble.and_then(|b| {
                            let lang = c.target_lang.clone();
                            let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                            let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            // (its emojis as slots "{1}" … in the Arabic, their pictures drawn there)
                            let exact = m.get(&b.en, &crate::memory::slots(b.emoji.len()), &[]).map(|(segs, src)| (crate::memory::slot_text(&segs), src));
                            // (the words alone, for the translator)
                            let plain = b.en.split_whitespace().filter(|w| !w.starts_with('⟦')).collect::<Vec<_>>().join(" ");
                            // (a message the game cut off: the whole line it's the start of, cut as the game cut
                            // it; a reviewed whole line before a machine translation of the cut start)
                            let whole = if b.cut() && exact.as_ref().is_none_or(|(_, src)| !crate::memory::trusted(src)) {
                                m.starting_with(&b.en).map(|(en, ar, src)| (crate::chat::cut_like(&ar, &b.en, &en), src))
                            } else {
                                None
                            };
                            let ar = match (exact, whole) {
                                (_, Some((ar, src))) if crate::memory::trusted(&src) => Some(ar),
                                (Some((ar, _)), _) => Some(ar),
                                (None, Some((ar, _))) => Some(ar),
                                (None, None) => None,
                            }
                            .or_else(|| cache.map.get(&plain).cloned());
                            if ar.is_none() && menu_asked.insert(plain.clone()) {
                                seq_counter += 1;
                                let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: plain.clone(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: now, text_box: None, game_box: None, parts: Vec::new(), context: crate::chat::message_context(&b) });
                            }
                            // (a translation without its slots: the emojis after it, as they come)
                            let ar = ar.map(|a| {
                                if b.emoji.is_empty() || a.contains('{') {
                                    a
                                } else {
                                    format!("{a} {}", (1..=b.emoji.len()).map(|i| format!("{{{i}}}")).collect::<Vec<_>>().join(""))
                                }
                            });
                            let emoji: Vec<String> = b
                                .emoji
                                .iter()
                                .filter_map(|e| crate::phone::part_png(&f.rgba, f.w, f.h, *e, (0, 0, e.2, e.3), 40))
                                .map(|png| {
                                    use base64::Engine as _;
                                    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
                                })
                                .collect();
                            let avatar = b.avatar.and_then(|a| crate::phone::part_png(&f.rgba, f.w, f.h, a, (0, 0, a.2, a.3), 56)).map(|png| {
                                use base64::Engine as _;
                                format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
                            });
                            let badge = b.badge.and_then(|a| crate::phone::part_png(&f.rgba, f.w, f.h, a, (0, 0, a.2, a.3), 28)).map(|png| {
                                use base64::Engine as _;
                                format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
                            });
                            let (w, h) = (f.w as f64, f.h as f64);
                            ar.map(|ar| {
                                serde_json::json!({
                                    "rect": [b.rect.0 as f64 / w, b.rect.1 as f64 / h, b.rect.2 as f64 / w, b.rect.3 as f64 / h],
                                    "name": b.name.as_ref().map(|n| speaker::name_in(&lang, n, None)),
                                    "ar": ar,
                                    "bg": hex(b.bg), "fg": hex(b.fg), "name_fg": hex(b.name_fg),
                                    "avatar": avatar,
                                    "badge": badge,
                                    "emoji": emoji,
                                })
                            })
                        });
                        let mut up = ctx.live.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        match chat_v {
                            Some(cv) => {
                                *ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(now);
                                let v = serde_json::json!({ "chat": cv });
                                if up.as_ref() != Some(&v) {
                                    *up = Some(v.clone());
                                    ctx.live.phone_active.store(true, std::sync::atomic::Ordering::Relaxed);
                                    ctx.sink.emit("phone", v);
                                }
                            }
                            None => {
                                // (put away: gone a moment after it was last seen, not on a frame it was missed)
                                // (not while the phone is read whole — `phone_whole` puts its chat up and takes it down: cleared
                                // here too, its chat went off and on again every time it was sent anew, a blink every couple of
                                // seconds)
                                let gone = !phone_read && ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none_or(|t| now.saturating_duration_since(t) > Duration::from_millis(300));
                                if gone && up.is_some() {
                                    *up = None;
                                    if crate::phone_anchor::with(|a| a.lose("the phone was put away")) {
                                        let g = crate::phone_anchor::with(|a| a.generation);
                                        ctx.sink.emit("phone-anchor", serde_json::json!({ "gen": g, "lost": true }));
                                        *ctx.live.phone_anchor.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                                    }
                                    *PHONE_CHAT_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                                    PHONE_CHAT_TEXT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
                                    *PHONE_PNG.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                                    *ctx.live.chat_read.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                                    ctx.live.phone_active.store(false, std::sync::atomic::Ordering::Relaxed);
                                    ctx.sink.emit("phone", serde_json::Value::Null);
                                }
                            }
                        }
                    }
                }
            }

            // an area turned off (or gone): its line ends now (else the presenter waits for it forever)
            states.retain(|id, st| {
                let keep = c.areas.iter().any(|a| a.enabled && &a.id == id);
                if !keep && st.current_seq != 0 {
                    let _ = present.send(PMsg::Ended { area: id.clone(), seq: st.current_seq, at: Instant::now(), gone: false });
                }
                keep
            });
            // (a page up: only the areas it keeps — see ScreenLayout::keep_areas)
            let kept: Option<Vec<String>> = screen.as_ref().map(|s| s.keep_areas.clone());
            // GTA VI's help box, top left (helpbox.rs): found where the game puts it, read with the accurate reader, its
            // icons cut out of the picture, and its translation drawn in a box like it right under it — as the message
            // bubble is, not as a read area (the "help" area is its switch). Read again only when it changes.
            let help_on = c.game() == "gta6" && c.areas.iter().any(|a| a.id == "help" && a.enabled) && kept.is_none();
            if let (true, Some(f), Some(ocr)) = (help_on, frame, ocr_now) {
                let zone = crate::helpbox::find(&f.rgba, f.w, f.h);
                let read = zone.and_then(|z| {
                    let fr = screens::Rect { x: z.0 as f64 / f.w as f64, y: z.1 as f64 / f.h as f64, w: z.2 as f64 / f.w as f64, h: z.3 as f64 / f.h as f64 };
                    let sig = screens::region_sig(f, &fr);
                    let mut memo = ctx.live.help_read.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    let same = memo.as_ref().is_some_and(|(s, _)| s.len() == sig.len() && s.iter().zip(&sig).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() / (sig.len().max(1) as u32) < 6);
                    if !same {
                        *memo = Some((sig, crate::helpbox::read(ocr.reader(c.reader_paddle("area:help")), &f.rgba, f.w, f.h, z)));
                    }
                    memo.as_ref().and_then(|m| m.1.clone())
                });
                let v = read.and_then(|hb| {
                    let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    // (its icons as slots "{1}" … in the Arabic, their pictures drawn there; words not remembered are
                    // asked of the translator, as a page's are)
                    let ar = crate::helpbox::translate(&hb, |en, n| {
                        let got = m.get(en, &crate::memory::slots(n), &[]).map(|(segs, _)| crate::memory::slot_text(&segs));
                        if n > 0 {
                            return got;
                        }
                        let got = got.or_else(|| cache.map.get(en).cloned());
                        if got.is_none() && menu_asked.insert(en.to_string()) {
                            seq_counter += 1;
                            let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: seq_counter, en: en.to_string(), phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: Instant::now(), text_box: None, game_box: None, parts: Vec::new(), context: None });
                        }
                        got
                    })?;
                    let icons: Vec<String> = hb
                        .icons
                        .iter()
                        .filter_map(|e| crate::phone::part_png(&f.rgba, f.w, f.h, *e, (0, 0, e.2, e.3), 40))
                        .map(|png| {
                            use base64::Engine as _;
                            format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
                        })
                        .collect();
                    let (w, h) = (f.w as f64, f.h as f64);
                    Some(serde_json::json!({
                        "rect": [hb.rect.0 as f64 / w, hb.rect.1 as f64 / h, hb.rect.2 as f64 / w, hb.rect.3 as f64 / h],
                        "ar": ar,
                        "fg": format!("#{:02x}{:02x}{:02x}", hb.fg[0], hb.fg[1], hb.fg[2]),
                        "pitch": hb.pitch as f64 / h,
                        "icons": icons,
                    }))
                });
                let now = Instant::now();
                let mut seen = HELP_SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let mut up = ctx.live.help.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                match v {
                    Some(v) => {
                        *seen = Some(now);
                        if up.as_ref() != Some(&v) {
                            *up = Some(v.clone());
                            ctx.sink.emit("help", v);
                        }
                    }
                    // (gone a moment after it was last seen, not on a frame it was missed)
                    None if up.is_some() && seen.is_none_or(|t| now.saturating_duration_since(t) > Duration::from_millis(400)) => {
                        *up = None;
                        ctx.sink.emit("help", serde_json::Value::Null);
                    }
                    None => {}
                }
            } else {
                put_help_away(ctx);
            }
            for area_cfg in c.areas.iter().filter(|a| a.enabled && kept.as_ref().is_none_or(|k| k.contains(&a.id))) {
                // (GTA VI's help box: read and drawn above, as the bubble is)
                if area_cfg.id == "help" && c.game() == "gta6" {
                    continue;
                }
                // (an area whose lines stack up is read up to STACK_H above it too: see bottom_stack)
                // (not an area of the game's own box: its text sits at the top of the area, and read from the
                // bottom line up it was never read at all — "Locked vehicles will need to be hotwired…")
                let stacks = c.fx(&area_cfg.id).stacks(&area_cfg.id) && !area_cfg.needs_box;
                // (when the English counts as gone: lines that stack up come and go quickly; an
                // instruction stays up and is read over every kind of ground, sunlit gravel missing it
                // for a moment now and then: gone after 350 ms at the least, not blinking)
                let clear_ms = clear_ms_for(stacks, clear_after_ms);
                // (read here, from the frame: grown; the host reads the area as it is)
                let own_read = matches!((&frame, &ocr_now), (Some(_), Some(_)));
                let grown;
                let area = if stacks && own_read {
                    // (not while a phone's chat is translated beside it: read up from the subtitles, its own text came
                    // in as a subtitle, garbled — only the area's own height then)
                    let phone_up = ctx.live.phone_active.load(std::sync::atomic::Ordering::Relaxed);
                    grown = crate::config::stack_grown(area_cfg, c.tall_stacks() && !phone_up);
                    &grown
                } else {
                    area_cfg
                };
                let st = states.entry(area.id.clone()).or_default();
                let now = Instant::now();
                // (the host read the area itself, or its OCR reads it here)
                // (whether the OCR really ran on this frame: a read reused for an unchanged picture is no new
                // evidence that a line holds — see learn_ok)
                let mut fresh = true;
                let (crop, words, sure) = match (frame, ocr_now) {
                    // (the subtitles with the reader the player chose for the area: the system's by default — PaddleOCR
                    // reads small letters better, but on every frame it's slow, and on a phone hot and short of memory)
                    (Some(frame), Some(ocr)) if stacks => {
                        let ocr = ocr.reader(c.reader_paddle(&format!("area:{}", area.id)));
                        // (the same picture as at the last reading: its words again, not read anew — a subtitle stays up for
                        // seconds, and the accurate reader takes a tenth of a second or more each time)
                        match same_read(&area.id, &frame.rgba, fw, fh, area) {
                            Some((words, sure)) => {
                                (Crop::from_frame(&frame.rgba, fw, fh, area.x, area.y, area.w, area.h), words, sure)
                            }
                            None => {
                                // (GTA VI's subtitles: their lines found by their light letters on the dark box, and read by the
                                // accurate reader's recognizer alone, without its slower search for text, where it has one)
                                let crop = Crop::from_frame(&frame.rgba, fw, fh, area.x, area.y, area.w, area.h);
                                let rows = crop.as_ref().filter(|_| c.game() == "gta6").map(|cr| ocr::subtitle_rows(cr, fh / 90, fh / 20));
                                // (no line found there: read the usual way, a subtitle over a bright scene missed by the finder
                                // isn't lost)
                                let quick = match (&crop, &rows) {
                                    (Some(cr), Some(r)) if !r.is_empty() => ocr.recognize_rows(cr, r),
                                    _ => None,
                                };
                                let (crop, words, sure) = match quick {
                                    Some(words) => {
                                        (crop, words, true)
                                    }
                                    None => {
                                        read_stacked(ocr, &frame.rgba, fw, fh, area_cfg, area)
                                    }
                                };
                                keep_read(&area.id, &frame.rgba, fw, fh, area, &words, sure);
                                (crop, words, sure)
                            }
                        }
                    }
                    (Some(frame), Some(ocr)) => {
                        // (each area with the reader the player chose for it: the system's by default, PaddleOCR for GTA
                        // VI's instructions)
                        let ocr = ocr.reader(c.reader_paddle(&format!("area:{}", area.id)));
                        let accurate = ocr.is_accurate();
                        let crop = Crop::from_frame(&frame.rgba, fw, fh, area.x, area.y, area.w, area.h);
                        // (the same picture as at the last reading: its words again, with any reader — an area with nothing
                        // in it was read anew on every pass, sixty times a second)
                        let (words, sure) = match (same_read(&area.id, &frame.rgba, fw, fh, area), &crop) {
                            (Some(again), _) => {
                                // (its words again, not a new reading: see `fresh`)
                                fresh = false;
                                again
                            }
                            (None, Some(cr)) => {
                                let mut got = ocr.recognize_checked(cr).unwrap_or((Vec::new(), true));
                                // (the accurate reader's boxes reach past the letters, above and below: as tall as that, the
                                // instruction's translation came out a size bigger than the game's — their letters' own height)
                                if accurate && area.id == "instructions" {
                                    for w in got.0.iter_mut() {
                                        let inner = (w.rect.3 as f64 * 0.7).round() as u32;
                                        w.rect = (w.rect.0, w.rect.1 + (w.rect.3 - inner) / 2, w.rect.2, inner.max(1));
                                    }
                                }
                                keep_read(&area.id, &frame.rgba, fw, fh, area, &got.0, got.1);
                                got
                            }
                            (None, None) => (Vec::new(), true),
                        };
                        (crop, words, sure)
                    }
                    _ => match reads.remove(&area.id) {
                        Some(r) => (Some(r.crop), r.words, r.sure),
                        None => (None, Vec::new(), true),
                    },
                };
                // (a phone's chat translated beside it: the phone's own text — its last bubble, its white bottom edge — read
                // in the subtitles' area came out as a subtitle, garbled. A subtitle is light letters on the game's dark
                // box, the phone's dark letters on its light screen: only words lighter than what's round them are kept)
                let words = if stacks && ctx.live.phone_active.load(std::sync::atomic::Ordering::Relaxed) {
                    // (and none on the phone's screen itself: its blue bubbles are light letters on dark too)
                    let scr = PHONE_SCREEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner).map(|(r, _)| r);
                    let (ox, oy) = ((area.x * fw as f64) as u32, (area.y * fh as f64) as u32);
                    let on_screen = |w: &ocr::Word| {
                        let (cx, cy) = (ox + w.rect.0 + w.rect.2 / 2, oy + w.rect.1 + w.rect.3 / 2);
                        scr.is_some_and(|(x, y, sw, sh)| cx >= x && cx <= x + sw && cy >= y && cy <= y + sh)
                    };
                    match &crop {
                        // (told line by line, each line's box with a margin of what's round it: a short bold word's own
                        // box is mostly its letters, and "I", "do", "it" went, the line left in pieces)
                        Some(cr) => {
                            // (rows by where the words are, not by the reader's own lines: ML Kit numbers a whole block
                            // as one, the phone's text and the subtitle under it together)
                            let mid = |w: &ocr::Word| w.rect.1 as f64 + w.rect.3 as f64 / 2.0;
                            let mut order: Vec<usize> = (0..words.len()).collect();
                            order.sort_by(|&a, &b| mid(&words[a]).total_cmp(&mid(&words[b])));
                            let mut rows: Vec<Vec<usize>> = Vec::new();
                            for i in order {
                                let w = &words[i];
                                match rows.last_mut() {
                                    Some(r) if (mid(&words[r[0]]) - mid(w)).abs() < 0.5 * w.rect.3.max(words[r[0]].rect.3) as f64 => r.push(i),
                                    _ => rows.push(vec![i]),
                                }
                            }
                            let mut keep = vec![false; words.len()];
                            for r in rows {
                                let ws: Vec<&ocr::Word> = r.iter().map(|&i| &words[i]).collect();
                                let x0 = ws.iter().map(|w| w.rect.0).min().unwrap_or(0);
                                let y0 = ws.iter().map(|w| w.rect.1).min().unwrap_or(0);
                                let x1 = ws.iter().map(|w| w.rect.0 + w.rect.2).max().unwrap_or(0);
                                let y1 = ws.iter().map(|w| w.rect.1 + w.rect.3).max().unwrap_or(0);
                                let m = (y1 - y0) / 3;
                                if light_on_dark(cr, (x0.saturating_sub(m), y0.saturating_sub(m), x1 - x0 + 2 * m, y1 - y0 + 2 * m)) {
                                    for i in r {
                                        keep[i] = true;
                                    }
                                }
                            }
                            words.into_iter().enumerate().filter(|(i, w)| keep[*i] && !on_screen(w)).map(|(_, w)| w).collect()
                        }
                        None => words,
                    }
                } else {
                    words
                };
                // (GTA VI's instruction in its coloured frame: the frame's edge read as a letter at the line's start or end,
                // "m Cut the power" — no longer the memory's line, sent to the translator: a lone letter there goes)
                let words = if area.id == "instructions" && c.game() == "gta6" { drop_frame_letters(words) } else { words };
                let (mut text, mut words) = (ocr::clean(&words), words);
                // Subtitles are centred in the picture: text off-centre (a menu's "Browse" at the bottom
                // right) is not a subtitle, and a panel at the side of the area (a garage's car stats) is
                // left out of the line instead of pushing it off-centre.
                // (a sign read along with the line, in the band above it: the line's own stack first, see `centered_stack`)
                if let Some(cr) = crop.as_ref().filter(|_| area.centered_only && stacks && !words.is_empty()) {
                    if let Some(kept) = ocr::centered_stack(&words, area.x.clamp(0.0, 1.0) * fw as f64, fw as f64, cr.h as f64) {
                        words = kept;
                        text = ocr::clean(&words);
                    }
                }
                if area.centered_only && !words.is_empty() {
                    let kept = ocr::centered_words(&words, area.x.clamp(0.0, 1.0) * fw as f64, fw as f64);
                    if kept.len() != words.len() {
                        words = kept;
                        text = ocr::clean(&words);
                    }
                }
                // Lines stacked up from the area's own line 1: only with a line there, and what's joined to it.
                // (always its words in reading order, top line first: the band read above line 1's came after
                // them, and the block's English came out of order — "…Oh! God… Tourist: Eyes on the road")
                let mut lines_now: Vec<String> = Vec::new();
                if let Some(cr) = crop.as_ref().filter(|_| stacks && !words.is_empty()) {
                    // (lines sliding up, line 1's place empty for a moment: what's up stays, for 400 ms at most)
                    let moving = ocr::stack_moving(&words, cr.h as f64);
                    let all = std::mem::take(&mut words);
                    words = ocr::bottom_stack(&all, cr.h as f64);
                    let lifted = if words.is_empty() { ocr::lifted_stack(&all, cr.h as f64) } else { Vec::new() };
                    if words.is_empty() && (moving || !lifted.is_empty()) {
                        // the block a place up: lines sliding up (what's up is what was on screen: it stays,
                        // 400 ms at most), or GTA VI's box keeping an empty line under a new line, which stays
                        // up: new text is read at once, and what's still up after the 400 ms too
                        let shown = |t: &str| {
                            let squash = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
                            let t = squash(t);
                            !t.is_empty() && squash(&st.current).contains(&t)
                        };
                        let recent = st.last_seen.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(400));
                        if !st.current.is_empty() && recent && (lifted.is_empty() || shown(&ocr::clean(&lifted))) {
                            continue;
                        }
                        words = lifted;
                    }
                    text = ocr::clean(&words);
                    let n = words.iter().map(|w| w.line + 1).max().unwrap_or(0);
                    lines_now = (0..n).map(|l| ocr::clean(&words.iter().filter(|w| w.line == l).cloned().collect::<Vec<_>>())).collect();
                }
                // An area of the game's own box (GTA VI's help): no box around the text, no text here.
                // (only its words: not a shop's name above the box or a sign under it, read along with them)
                // (the game's box this frame, found or remembered: the translation goes right under it)
                let mut help_box = None;
                let anchor = crate::config::box_anchor(area).map(|[ax, ay, aw]| {
                    let (cx0, cy0) = ((area.x.clamp(0.0, 1.0) * fw as f64) as u32, (area.y.clamp(0.0, 1.0) * fh as f64) as u32);
                    (((ax * fw as f64).round() as u32).saturating_sub(cx0), ((ay * fh as f64).round() as u32).saturating_sub(cy0), (aw * fw as f64) as u32)
                });
                // (where the box's edges were really seen, at this picture size: the game's Safe Zone and text
                // size settings move it from where it is by default)
                // (learned for this area as it is now: moved or resized, it's learned again)
                if st.learned_area != Some([area.x, area.y, area.w, area.h]) {
                    st.learned_anchor = None;
                    st.learned_area = Some([area.x, area.y, area.w, area.h]);
                }
                let anchor = anchor.map(|a| match st.learned_anchor.filter(|l| l.2 == (fw, fh)) {
                    Some((x, y, _)) => (x, y, a.2),
                    None => a,
                });
                // the box's edges seen this time (its text then needn't be a sentence: a short instruction
                // in the game's own box is one)
                let mut box_seen = false;
                if let (true, Some(anchor)) = (area.needs_box && !text.is_empty(), anchor) {
                    // where the box always is: its text by its place and its lines, still from one read
                    // to the next (or with the box's edges seen around it)
                    match ocr::in_anchored_box(&words, anchor) {
                        Some((b, kept)) => {
                            let first = kept.first().map(|w| (w.rect.0, w.rect.1)).unwrap_or_default();
                            let still = st.anchored_at.is_some_and(|(x, y)| x.abs_diff(first.0) <= 3 && y.abs_diff(first.1) <= 3);
                            // the box's own edges, when they show: the translation takes exactly them
                            let edges = crop.as_ref().and_then(|cr| ocr::in_game_box(cr, &kept, None)).map(|(e, _, _)| e).filter(|e| e.0.abs_diff(b.0) <= 12 && e.1.abs_diff(b.1) <= 12);
                            st.anchored_at = Some(first);
                            if still || edges.is_some() {
                                words = kept;
                                text = ocr::clean(&words);
                                // (edges not seen this time: the ones seen for this instruction, if they were:
                                // the same text has the same box; else from its lines)
                                if let Some(e) = edges {
                                    st.game_box = Some((e, now));
                                    st.game_box_text = text.clone();
                                    st.learned_anchor = Some((e.0, e.1, (fw, fh)));
                                    box_seen = true;
                                }
                                let same = st.game_box.filter(|_| ocr::similar(&text, &st.game_box_text)).map(|(e, _)| e);
                                help_box = Some(edges.or(same).unwrap_or(b));
                            } else {
                                drop_why(&mut st.last_drop, &mut text, "unstable", now);
                            }
                        }
                        None => {
                            st.anchored_at = None;
                            drop_why(&mut st.last_drop, &mut text, "not_in_anchor", now);
                        }
                    }
                    // (a sign in capitals, or a shop menu's item where the box would be: not sentences; a short
                    // instruction with the game's box seen around it is one, when its words are real words)
                    if ocr::mostly_capitals(&text) {
                        drop_why(&mut st.last_drop, &mut text, "capitals", now);
                    } else if !ocr::reads_as_sentences(&text) && !(box_seen && crate::english::word_share(&text) >= LEARN_WORDS && text.split_whitespace().count() >= 2) {
                        drop_why(&mut st.last_drop, &mut text, "not_sentence", now);
                    }
                } else if area.needs_box && !text.is_empty() {
                    let known = st.game_box.filter(|(_, at)| at.elapsed() < GAME_BOX_KEEP).map(|(b, _)| b);
                    match crop.as_ref().and_then(|cr| ocr::in_game_box(cr, &words, known)) {
                        // (its edges not found: only the same instruction going on, or one of two lines or
                        // more; not a word of the scene, or of a menu, where the box was a moment ago)
                        Some((_, kept, false))
                            if !ocr::similar(&ocr::clean(&kept), &st.game_box_text)
                                && kept.iter().map(|w| w.line).collect::<std::collections::HashSet<_>>().len() < 2 =>
                        {
                            text.clear()
                        }
                        Some((b, kept, seen)) => {
                            if seen {
                                st.game_box = Some((b, now));
                                st.game_box_text = ocr::clean(&kept);
                            }
                            help_box = Some(b);
                            if kept.len() != words.len() {
                                words = kept;
                                text = ocr::clean(&words);
                            }
                        }
                        None => drop_why(&mut st.last_drop, &mut text, "no_box", now),
                    }
                    // (a sign or billboard with a frame around it: in capitals, not the game's sentences)
                    if ocr::mostly_capitals(&text) {
                        drop_why(&mut st.last_drop, &mut text, "capitals", now);
                    }
                }
                // An area of the game's prompts: only a line with a button icon in it (a sign has none). Not
                // while the phone is up (its screen sits on the right too).
                if area.needs_icon && !text.is_empty() {
                    // (the phone held up, not a message's bubble in the corner: a text arriving took the
                    // button prompts' translations down for as long as its bubble showed)
                    let phone_up = ctx.live.phone_active.load(std::sync::atomic::Ordering::Relaxed)
                        && ctx.live.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().is_some_and(|v| v.get("chat").is_none());
                    let has_icon = crop.as_ref().is_some_and(|cr| !ocr::text_with_icons(cr, &words).1.is_empty());
                    if phone_up || !has_icon {
                        drop_why(&mut st.last_drop, &mut text, if phone_up { "phone_up" } else { "no_icon" }, now);
                    }
                }
                // Not English at all (another script, icons, a map read as letters): no text here.
                if !ocr::looks_like_words(&text) {
                    drop_why(&mut st.last_drop, &mut text, "not_words", now);
                }
                // (the satnav's direction, read where the notifications are: without its distance)
                if area.id == "notes" {
                    if let Some(d) = satnav_direction(&text) {
                        text = d;
                    }
                }
                // (the check mode: what this area read, what it kept, and why the rest was left out)
                if c.check_mode {
                    let read = ocr::clean(&words);
                    let drop = st.last_drop.filter(|(_, at)| now.saturating_duration_since(*at) < Duration::from_millis(1500)).map(|(w, _)| w);
                    ctx.live.area_debug.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(
                        area.id.clone(),
                        serde_json::json!({ "x": area_cfg.x, "y": area_cfg.y, "w": area_cfg.w, "h": area_cfg.h, "read": read, "kept": text, "drop": drop, "current": st.current }),
                    );
                }
                if !text.is_empty() {
                    let seen_before = st.last_seen;
                    st.last_seen = Some(now);
                    line_seen(&area.id);
                    // The line on screen read again; or other text read in its place for as long as it takes
                    // the English to count as gone: it's gone (an instruction replaced by the next, which
                    // isn't translated yet: the old translation went on showing over it).
                    // (stacked lines too: a block none of whose lines is read any more, other text in its place
                    // that never holds long enough to be translated — the old Arabic stayed up for as long as that
                    // went on. A block that only gained or lost a line still has the others: still up.)
                    if line_still_up(&text, &lines_now, &st.current, &st.current_lines) {
                        st.current_seen = Some(now);
                        st.fold = None;
                        read_in_area(&area.id, true);
                    } else {
                        // (also with no line up: the last one gone, the next being read and not yet taken as a line —
                        // the gone one's Arabic, asked again and coming just then, went up over the next one's English)
                        read_in_area(&area.id, false);
                    }
                    if !line_still_up(&text, &lines_now, &st.current, &st.current_lines) && st.current_seq != 0 && !st.current_ended && st.current_seen.is_some_and(|t| now.saturating_duration_since(t) > Duration::from_millis(clear_ms)) {
                        let _ = present.send(PMsg::Ended { area: area.id.clone(), seq: st.current_seq, at: st.current_seen.unwrap_or(now), gone: false });
                        st.current_ended = true;
                    }
                    // (the same line, its pale coloured name faded out first or not read this time: the line
                    // on screen goes on, not a new one translated and shown again without its name)
                    if speaker::without_name(&st.candidate).is_some_and(|rest| ocr::similar(rest, &text)) {
                        text = st.candidate.clone();
                        lines_now = st.candidate_lines.clone();
                    }
                    // (the same line with a word or two not read this time — "Boobie: yo!" of "Boobie: 'Ey, yo!", the
                    // OCR missing the faint "'Ey," every other frame — read with no gap since the line: the line on
                    // screen goes on, not translated and shown again each time, flickering)
                    if !same_text(&text, &lines_now, &st.candidate, &st.candidate_lines)
                        && seen_before.is_some_and(|t| now.saturating_duration_since(t) <= Duration::from_millis(500))
                        && words_dropped(&text, &st.candidate)
                    {
                        text = st.candidate.clone();
                        lines_now = st.candidate_lines.clone();
                    }
                    let mut is_new = false;
                    if !same_text(&text, &lines_now, &st.candidate, &st.candidate_lines) {
                        // A new line: with the "over the game's text" look its black box goes up now,
                        // before the line has settled or been translated (Read Areas).
                        // (and the lines that stack up, for the translations that ride above them, at once)
                        let fx = c.fx(&area.id);
                        // (an area placed under the game's box keeps that place with this look: no black box)
                        let tell = if c.cover_look() { fx.cover_early && area.placement != "under_text" } else { stacks && c.rides(&area.id) };
                        // (with the black box over the English: only when its translation is at hand, the
                        // memory knowing it, each of its lines: a line the translator takes half a second for
                        // left an empty black box up meanwhile; its English shows until its translation comes)
                        // (in an area with reviewed translations only — the instructions — only a line with a
                        // reviewed one, as read or with its button icons: a line the memory knew from the translator
                        // left an empty black box up, nothing ever coming to fill it)
                        let reviewed_only = c.reviewed_only(&area.id);
                        let iconed = if reviewed_only { crop.as_ref().map(|cr| ocr::text_with_icons(cr, &words).0).unwrap_or_default() } else { String::new() };
                        let at_hand = || {
                            let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if reviewed_only {
                                let reviewed = |l: &str| m.get(l, &[], &[]).is_some_and(|(_, src)| crate::memory::trusted(&src));
                                return reviewed(&text) || (!iconed.is_empty() && reviewed(&iconed)) || speaker::without_name(&text).is_some_and(|r| reviewed(r));
                            }
                            let knows = |l: &str| m.knows(l) || speaker::without_name(l).is_some_and(|rest| m.knows(rest)) || m.knows(&speaker::sentence_of(l));
                            knows(&text) || crop.as_ref().is_some_and(|cr| {
                                let parts = stack_parts(cr, &words);
                                parts.len() > 1 && parts.iter().all(|(p, _)| knows(p))
                            })
                        };
                        if tell && !same_text(&text, &lines_now, &st.current, &st.current_lines) && (!c.cover_look() || at_hand()) {
                            if let Some((cr, b)) = crop.as_ref().zip(ocr::text_with_icons_block(crop.as_ref(), &words)) {
                                let (cx0, cy0) = ((area.x.clamp(0.0, 1.0) * fw as f64) as u32, (area.y.clamp(0.0, 1.0) * fh as f64) as u32);
                                let to_frame = |(x, y, w, h): (u32, u32, u32, u32)| {
                                    let (fw, fh) = (fw as f64, fh as f64);
                                    [(cx0 + x) as f64 / fw, (cy0 + y) as f64 / fh, w as f64 / fw, h as f64 / fh]
                                };
                                let mut hs: Vec<u32> = words.iter().map(|w| w.rect.3).collect();
                                hs.sort_unstable();
                                let mh = hs.get(hs.len() / 2).copied().unwrap_or(20);
                                let game_box = if fx.cover_min { ocr::box_around(cr, b, mh).map(to_frame) } else { None };
                                let v = serde_json::json!({ "seq": 0, "text_box": to_frame(b), "game_box": game_box, "line_h": mh as f64 / fh as f64 });
                                set_cover(&*ctx.sink, &ctx.live, &area.id, Some(v));
                            }
                        }
                        st.candidate = text;
                        st.candidate_lines = lines_now.clone();
                        st.candidate_since = Some(now);
                        st.candidate_reads = 1;
                        is_new = true;
                    } else if fresh {
                        st.candidate_reads = st.candidate_reads.saturating_add(1);
                    }
                    // (this pass's reading among the last three: a reading of an unchanged picture counts, the
                    // reader would say the same again)
                    st.recent_reads.push_back(st.candidate.clone());
                    while st.recent_reads.len() > 3 {
                        st.recent_reads.pop_front();
                    }
                    // A line the translation memory already knows needn't wait to settle: show it on
                    // first sight. Other lines wait `stable_ms` so a half-faded frame isn't translated.
                    // (on any reading of it, not only a clean first one: over bright ground the junk readings
                    // in between kept restarting the wait, and "Drive to the prison" came a second late)
                    let known = (is_new || st.current_ended || !same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines))
                        && crop.as_ref().is_some_and(|cr| {
                            let (t, icons, _) = ocr::text_with_icons(cr, &words);
                            let line = if icons.is_empty() || stacks { &st.candidate } else { &t };
                            let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            // (a speaker name in front is not part of what's remembered)
                            let knows = |l: &str| m.knows(l) || speaker::without_name(l).is_some_and(|rest| m.knows(rest)) || m.knows(&speaker::sentence_of(l));
                            // (stacked lines: each line known, the block new — a line came or went)
                            // (and as read without the icons: a small word the reader took for a button icon —
                            // "Get in 🎮 vehicle" for "Get in a vehicle" — missed the line the memory has)
                            knows(line) || knows(&st.candidate) || (stacks && {
                                let parts = stack_parts(cr, &words);
                                parts.len() > 1 && parts.iter().all(|(p, _)| knows(p))
                            })
                        });
                    // A reading the app isn't sure of (text still animating in: GTA VI's instructions
                    // fade in with a glow) waits three times as long: by then the real text has
                    // replaced it, or it really is what's on screen.
                    let wait = if sure { stable_ms } else { stable_ms * 3 };
                    // (an instruction on screen is replaced by a reading that holds for a quarter of a second
                    // at least, unless the memory knows it: a junk reading over bright ground — "Drive tofthe
                    // pr.iSoi7" — replaced "Drive to the prison" for a moment)
                    let wait = if !stacks && !st.current.is_empty() { wait.max(250) } else { wait };
                    let settled = !is_new && st.candidate_since.is_some_and(|s| now - s >= Duration::from_millis(wait));
                    // The same line, sent without colours, now shows them: sent again with them (the same
                    // line on screen, not a new one: its start and the lines log stay as they are).
                    let recolor = st.colors_until.is_some_and(|t| now < t)
                        && !st.current.is_empty()
                        && same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines)
                        && crop.as_ref().is_some_and(|cr| !ocr::colored_phrases(cr, &words).is_empty());
                    if st.colors_until.is_some_and(|t| now >= t) {
                        st.colors_until = None;
                    }
                    // (a reading of the line on screen the OCR got wrong — "en, Get in a vehicle", "Get ima
                    // vehicle:" — that the memory takes for the same line, the same translation: the same line,
                    // not sent again, its box moving each time)
                    if !stacks && !recolor && !st.current.is_empty() && (known || settled) && !same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines) {
                        let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        let ar = |l: &str| m.get(l, &[], &[]).map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>().trim().to_string());
                        // (or a misreading the memory takes for another line, near the line up too: "Get ih vehicle"
                        // with "Get in a vehicle" up is a letter from "Get in vehicle", two from the line up — "اركب
                        // المركبة" for a moment over "اركب مركبة". Another line needs a clean reading of it to replace
                        // the line up; a misreading within two letters more of the line up stays on it. And once the
                        // line up hasn't been read for a while, the next goes up whatever its reading.)
                        let norm = |l: &str| l.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
                        let closer_to_up = !st.current_ended
                            && m.line_of(&st.candidate).is_some_and(|other| {
                                let (c, o) = (norm(&st.candidate), norm(&other));
                                c != o && edit_distance(&c, &norm(&st.current)) <= edit_distance(&c, &o) + 2
                            });
                        // (a misreading comes and goes between right readings; the same other reading with nothing else
                        // between for as long as `NEAR_HOLD` is the next line, a word of it changed — "Meet the crew
                        // near the garage" 250 ms after "…near the hotel": it stayed taken for the line up for all its
                        // stay, the hotel's Arabic over it, never translated)
                        let same_arabic = ar(&st.candidate).is_some_and(|a| Some(a) == ar(&st.current));
                        if closer_to_up && !same_arabic {
                            if st.fold.as_ref().is_none_or(|(t, _)| *t != st.candidate) {
                                st.fold = Some((st.candidate.clone(), now));
                            }
                        }
                        let holds = st.fold.as_ref().is_some_and(|(t, since)| *t == st.candidate && now.saturating_duration_since(*since) >= NEAR_HOLD);
                        if same_arabic || (closer_to_up && !holds) {
                            drop(m);
                            st.candidate = st.current.clone();
                            st.candidate_lines = st.current_lines.clone();
                            st.current_seen = Some(now);
                        }
                    }
                    // (only reviewed translations here: a reading matching no reviewed line — "Getin a vehigle",
                    // "Drive to the" — went to the translator, "أدخل في فيهيغل", "قُدْ إلى"; it isn't translated,
                    // what's up stays until its English counts as gone)
                    // (and as read with its button icons: "Hold L2 to interact with Andrew" read plain is not the
                    // reviewed "Hold ⟦1⟧ to interact with Andrew"; no instruction with a button was translated)
                    let reviewed_only = c.reviewed_only(&area.id);
                    let allowed = !reviewed_only || {
                        let iconed = crop.as_ref().map(|cr| ocr::text_with_icons(cr, &words).0).unwrap_or_default();
                        let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        let reviewed = |l: &str| m.get(l, &[], &[]).is_some_and(|(_, src)| crate::memory::trusted(&src));
                        let ok = reviewed(&st.candidate) || (!iconed.is_empty() && reviewed(&iconed)) || speaker::without_name(&st.candidate).is_some_and(|r| reviewed(r));
                        // (the satnav's direction is the game's own, in no reviewed list and too short to be learnt
                        // as a new line — two words: with its distance it was four, and was taken)
                        let ok = ok || (area.id == "notes" && satnav_direction(&st.candidate).is_some());
                        drop(m);
                        // (a new mission line, not in the reviewed list: taken once it holds and reads as English)
                        let held = st.candidate_since.map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
                        let learn = c.fx(&area.id).learns(&area.id);
                        let new_ok = learn && (learned(&st.candidate) || learn_ok(&st.candidate, reads_counted(st.candidate_reads, fresh, held), held));
                        if !ok && new_ok && !learned(&st.candidate) {
                            LEARNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(Default::default).insert(memory::key_of(&st.candidate));
                            crate::vlog!("[read] {}: a new line taken (not in the reviewed list): {:?}", area.id, st.candidate);
                        }
                        if !ok && !new_ok {
                            st.last_drop = Some(("not_reviewed", now));
                        }
                        ok || new_ok
                    };
                    // (a line not let through with its black box up — it went up for a reading that was: no empty box stays)
                    if !allowed && is_new && c.cover_look() {
                        set_cover(&*ctx.sink, &ctx.live, &area.id, None);
                    }
                    // (the line up was taken down while other text was read in its place — a glare cutting
                    // "Drive to the prison." to "Drive to the" for half a second — and is read again: it goes
                    // up again, from the memory at once, not left without its translation for as long as it stays)
                    let back = st.current_ended && !st.current.is_empty() && same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines);
                    // GTA VI's settings' sample line, up while the player picks another subtitle size: the same
                    // text, another size — sent again, its new size and box (the same text was never sent again,
                    // and the translation stayed at the size the line first had)
                    let resized = !recolor
                        && settings_sample(&st.current)
                        && same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines)
                        && st.line_boxes.and_then(|b| b.0).is_some_and(|tb| {
                            let mut hs: Vec<u32> = words.iter().map(|w| w.rect.3).collect();
                            hs.sort_unstable();
                            let now_h = hs.get(hs.len() / 2).map_or(0.0, |&h| h as f64 / fh as f64);
                            now_h > 0.0 && (now_h / tb[3] - 1.0).abs() > SIZE_DRIFT
                        });
                    // (a reading near the line up — a word of it read wrong — replaces it only when the memory knows
                    // it, or it has held 300 ms and most of the last three readings say it; a line the memory
                    // knows is left for an unknown near reading only when all three do. One wrong reading between
                    // right ones changed the Arabic, and its translation was kept)
                    let near_blocked = !st.current.is_empty() && !st.current_ended && !back && near_reading(&st.candidate, &st.current) && {
                        let votes = st.recent_reads.iter().filter(|r| ocr::similar(r, &st.candidate) || **r == st.candidate).count();
                        let held = st.candidate_since.map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
                        let up_known = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).knows(&st.current);
                        !near_swap_ok(known, up_known, held, votes)
                    };
                    if allowed && (((known || settled) && !near_blocked && (back || !same_text(&st.candidate, &st.candidate_lines, &st.current, &st.current_lines))) || recolor || resized) {
                        // Stable new text: translate it once. Colours are measured now (and again for a
                        // moment if there were none: see `colors_until`).
                        let prev_lines = std::mem::take(&mut st.current_lines);
                        st.current = st.candidate.clone();
                        st.current_seen = Some(now);
                        st.current_ended = false;
                        st.current_lines = st.candidate_lines.clone();
                        let mut phrases = crop.as_ref().map(|cr| ocr::colored_phrases(cr, &words)).unwrap_or_default();
                        // (a line's colours as seen the last time it was up: GTA VI fades its instructions in
                        // white, their pink word coming a moment later, and the line went up white, then pink)
                        {
                            // (by the line the memory takes it for: a misreading of it finds its colours too)
                            let key: String = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).line_of(&st.current).unwrap_or_else(|| st.current.clone()).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
                            let mut seen = LINE_COLORS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if !phrases.is_empty() {
                                if seen.len() > 2000 {
                                    seen.clear();
                                }
                                seen.insert(key, phrases.clone());
                                AREA_COLORS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(area.id.clone(), phrases.iter().map(|p| p.1.clone()).collect());
                            } else if let Some(p) = seen.get(&key) {
                                phrases = p.clone();
                            }
                        }
                        st.colors_until = if phrases.is_empty() && !recolor { Some(now + Duration::from_millis(2000)) } else { None };
                        // (a line never seen in colour yet, its reviewed translation marking the highlighted words —
                        // from the game's own highlight tags: those words in the colours this area's were last
                        // seen in, else GTA VI's pink, from its first frame; its own colours, when they show, follow.
                        // Only where the translation is the reviewed one: the colours carry no English words)
                        if phrases.is_empty() && c.fx(&area.id).reviewed_only(&area.id) {
                            let colors = AREA_COLORS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&area.id).cloned().unwrap_or_else(|| vec![GTA6_HIGHLIGHT.to_string()]);
                            phrases = (0..4).map(|i| (String::new(), colors.get(i).or(colors.last()).cloned().unwrap_or_default())).collect();
                        }
                        // Controller button icons inside the text ("Press ✕ to ...") come along as placeholders.
                        let (en_icons, icons_found, block) =
                            crop.as_ref().map(|cr| ocr::text_with_icons(cr, &words)).unwrap_or((String::new(), Vec::new(), None));
                        // (stacked subtitle lines have no button icons: one "found" beside them, a dark mark
                        // or the start of a pale name, made the lines one instruction, translated whole)
                        // (and none when the line as read without them is one the memory has: the "icon" was a word)
                        // (where only reviewed lines go, only a reviewed one as read plain: the translator's
                        // "Hold L2 to …" took the place of the reviewed "Hold ⟦1⟧ to …")
                        let plain_known = !icons_found.is_empty() && {
                            let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            let has = |l: &str| if reviewed_only { m.get(l, &[], &[]).is_some_and(|(_, src)| crate::memory::trusted(&src)) } else { m.knows(l) };
                            has(&st.current) || speaker::without_name(&st.current).is_some_and(|r| has(r))
                        };
                        let (en, icons) = if icons_found.is_empty() || stacks || plain_known { (st.current.clone(), Vec::new()) } else { (en_icons, icons_found) };
                        // stacked subtitle lines (not with button icons: those are instructions)
                        let parts = match &crop {
                            // (subtitles only: an instructions box's sentences read as one text)
                            Some(cr) if icons.is_empty() && area.centered_only => stack_parts(cr, &words),
                            _ => Vec::new(),
                        };
                        // the block in frame fractions (the crop starts at the area's top-left)
                        let (cx0, cy0) = ((area.x.clamp(0.0, 1.0) * fw as f64) as u32, (area.y.clamp(0.0, 1.0) * fh as f64) as u32);
                        let to_frame = |(x, y, w, h): (u32, u32, u32, u32)| {
                            let (fw, fh) = (fw as f64, fh as f64);
                            [(cx0 + x) as f64 / fw, (cy0 + y) as f64 / fh, w as f64 / fw, h as f64 / fh]
                        };
                        let text_box = block.map(to_frame);
                        // the game's own box (only placed below it: "under_text")
                        let game_box = match (&crop, block) {
                            (Some(cr), Some(b)) if area.placement == "under_text" || (c.cover_look() && c.fx(&area.id).cover_min) => {
                                let mut hs: Vec<u32> = words.iter().map(|w| w.rect.3).collect();
                                hs.sort_unstable();
                                ocr::box_around(cr, b, hs.get(hs.len() / 2).copied().unwrap_or(20)).map(to_frame)
                            }
                            _ => None,
                        };
                        // (an area of the game's own box: the box it was read in, also when its edges
                        // weren't found this time but where it was found last)
                        let game_box = if area.needs_box { help_box.map(to_frame).or(game_box) } else { game_box };
                        seq_counter += 1;
                        latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(area.id.clone(), seq_counter);
                        line_seen(&area.id);
                        read_in_area(&area.id, true);
                        // the previous English line ended when this one appeared
                        let en_start = if recolor { st.current_start.unwrap_or(now) } else { st.candidate_since.unwrap_or(now) };
                        // (stacked lines: the block up isn't over, a line joined or left it; the new block's
                        // translation replaces it as soon as it's ready, not a blank meanwhile)
                        // (lines all new, none of the ones up still there: those end now, not stay until
                        // the new ones' translation comes)
                        let goes_on = stacks && st.candidate_lines.iter().any(|l| prev_lines.iter().any(|p| ocr::similar(l, p)));
                        if st.current_seq != 0 && !goes_on {
                            let _ = present.send(PMsg::Ended { area: area.id.clone(), seq: st.current_seq, at: if recolor { now } else { en_start }, gone: false });
                        }
                        st.current_seq = seq_counter;
                        // typical English word height (median) -> the Arabic is sized to match
                        let mut hs: Vec<u32> = words.iter().map(|w| w.rect.3).collect();
                        hs.sort_unstable();
                        let measured = hs.get(hs.len() / 2).map(|&h| h as f64 / fh as f64).unwrap_or(0.0);
                        // same size for every line of this area (the game's settings' sample line: its new size at once)
                        let line_h = if settings_sample(&en) { sizes.set(&area.id, measured) } else { sizes.size(&area.id, measured) };
                        st.current_start = Some(en_start);
                        // (the text seen there now has its seq: its translation takes its black box down)
                        {
                            let mut covers = ctx.live.covers.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if let Some(v) = covers.get_mut(&area.id).filter(|v| v["seq"].as_u64() == Some(0)) {
                                v["seq"] = seq_counter.into();
                            }
                        }
                        // (the same line sent again, its colours seen: its boxes as first sent)
                        let (text_box, game_box) = match (recolor, st.line_boxes) {
                            (true, Some(b)) => b,
                            _ => (text_box, game_box),
                        };
                        st.line_boxes = Some((text_box, game_box));
                        crate::watchdog::asked(&area.id, seq_counter);
                        crate::trace::note(&area.id, seq_counter, &en, crate::trace::Step::Asked, "", 0);
                        let _ = jobs.send(Job { area: area.id.clone(), seq: seq_counter, en, phrases, icons, line_h, en_start, text_box, game_box, parts, context: None });
                    }
                } else if !st.current.is_empty()
                    && st.last_seen.is_some_and(|s| now - s > Duration::from_millis(clear_ms))
                {
                    // The English is gone (not just an OCR blink). It really ended when last seen; the
                    // presenter keeps the Arabic up for as long as the English was on screen.
                    if let Some(last) = st.last_seen {
                        let _ = present.send(PMsg::Ended { area: area.id.clone(), seq: st.current_seq, at: last, gone: true });
                    }
                    st.current_start = None;
                    st.current.clear();
                    st.current_lines.clear();
                    st.candidate.clear();
                    st.candidate_lines.clear();
                    st.candidate_since = None;
                    st.current_seq = 0;
                    set_cover(&*ctx.sink, &ctx.live, &area.id, None);
                } else if st.current.is_empty()
                    && !st.candidate.is_empty()
                    && st.last_seen.is_some_and(|s| now - s > Duration::from_millis(clear_ms))
                {
                    // Text that came and went before it was ever translated: forget it, or its old start
                    // time would be reused when similar text shows up minutes later.
                    st.candidate.clear();
                    st.candidate_lines.clear();
                    st.candidate_since = None;
                    set_cover(&*ctx.sink, &ctx.live, &area.id, None);
                }
            }
        }
        let spent = t0.elapsed();
        perf_note(PerfKind::Read, spent.as_secs_f64() * 1000.0);
        done!(Duration::from_millis(interval_ms.max(MIN_INTERVAL_MS)).saturating_sub(spent));
    }
}

/// The reviewed translations the phone's contact rows were given, by contact: their message as read, its
/// translation (a row keeps it while its message reads much the same).
static PHONE_ROW_AR: Mutex<Option<HashMap<String, (String, String)>>> = Mutex::new(None);

/// The phone screen's corners as last found (in the frame, and in the frame its pieces are in), and when.
static PHONE_QUAD: Mutex<Option<([(f64, f64); 4], [(f64, f64); 4], Instant)>> = Mutex::new(None);

/// The phone screen's place as last read, and when (phone::steady_screen).
/// When a chat's header was last read on the phone (a chat's overlay only: see the phone block).
static PHONE_CHAT_AT: Mutex<Option<Instant>> = Mutex::new(None);
/// Each phone piece's role (phone_chat::groups on the pieces' English and boxes), as "role":
/// a piece in a group gets the group's.
fn tag_roles(out: &mut [serde_json::Value], pose: &crate::phone_pose::Pose, aspect: f64) {
    use crate::phone_chat::{Box4, Handset, Line, groups};
    let h = Handset { top_x: pose.top_x, top_y: pose.top_y, bottom_x: pose.bottom_x, bottom_y: pose.bottom_y, aspect };
    let mut idx = Vec::new();
    let mut lines = Vec::new();
    for (i, p) in out.iter().enumerate() {
        let r: Vec<f64> = p["rect"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64()).collect()).unwrap_or_default();
        // (the English it covers; a title's is its Arabic name's source, kept as the name)
        let en = p["en"].as_str().or_else(|| p["title"].as_bool().and_then(|t| t.then(|| p["ar"].as_str()).flatten())).unwrap_or("");
        if r.len() == 4 && !en.trim().is_empty() {
            idx.push(i);
            lines.push(Line { text: en.to_string(), frame_box: Box4::new(r[0], r[1], r[0] + r[2], r[1] + r[3]) });
        }
    }
    for g in groups(&lines, &h) {
        for l in g.lines {
            if let Some(&i) = idx.get(l) {
                out[i]["role"] = serde_json::json!(g.role.wire());
            }
        }
    }
}

/// The phone held in the hand over time (phone_pose::Tracker).
static PHONE_TRACKER: Mutex<crate::phone_pose::Tracker> = Mutex::new(crate::phone_pose::Tracker::new());
/// The chat's messages as last shown (their words, lower case): a reading that misses the header but shows
/// the same messages is the same chat, still up (`same_chat`).
static PHONE_CHAT_TEXT: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// The pictures cut from the phone (contacts' pictures, emojis, buttons' icons) as first sent, by what they
/// belong to: cut again each reading, their PNG came out a few bytes different every time — the overlay redrew
/// them (they blinked) and every reading was sent as a change.
static PHONE_PNG: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// How long the phone stays up after the last reading that found it: three readings' time (the read rate
/// is lowered under load: a fixed 300 ms took it down on a single missed reading), at least 0.9 s, at most 2.5 s.
fn phone_hold(interval_ms: u64) -> Duration {
    Duration::from_millis(interval_ms.saturating_mul(3).clamp(900, 2500))
}

/// A picture cut from the phone, as first sent for `key` (see PHONE_PNG).
fn phone_png(key: String, make: impl FnOnce() -> Option<Vec<u8>>) -> Option<String> {
    let mut guard = PHONE_PNG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(v) = map.get(&key) {
        return Some(v.clone());
    }
    use base64::Engine as _;
    let v = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(make()?));
    if map.len() > 400 {
        map.clear();
    }
    map.insert(key, v.clone());
    Some(v)
}

/// The words of a chat's messages, for telling the same chat (PHONE_CHAT_TEXT).
fn chat_words(pieces: &[crate::phone::Piece]) -> Vec<String> {
    pieces
        .iter()
        .filter(|p| !p.title)
        .map(|p| p.en.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .filter(|t| t.len() >= 4)
        .collect()
}

/// A reading with no header: the same chat as the one shown, if one of its messages is one shown there.
fn same_chat(shown: &[String], now: &[String]) -> bool {
    now.iter().any(|t| shown.iter().any(|s| s == t || (t.len() >= 8 && (s.contains(t.as_str()) || t.contains(s.as_str())))))
}

/// Rounded to a thousandth (of the picture, of the screen): a pixel's wobble in a reading is no change to send.
fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}
static PHONE_SCREEN: Mutex<Option<((u32, u32, u32, u32), Instant)>> = Mutex::new(None);

/// The phone's buttons at the bottom right ("SELECT", "BACK"), each with its word: the layout's words for
/// them, else the memory's, else the translator's (asked once).
fn phone_button_words(ctx: &Context, f: &FrameData, read_btns: &[((u32, u32, u32, u32), String)], menu_asked: &mut std::collections::HashSet<String>, seq_counter: &mut u64, jobs: &JobsTx, now: Instant) -> Vec<serde_json::Value> {
    let (w, h) = (f.w as f64, f.h as f64);
    let frac = |r: (u32, u32, u32, u32)| [r.0 as f64 / w, r.1 as f64 / h, r.2 as f64 / w, r.3 as f64 / h];
    let m = ctx.memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let cache = ctx.live.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut btns = Vec::new();
    for (r, en) in read_btns {
        let title: String = en.split(' ').map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_string() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ");
        let ar = screens::button_word(&title)
            .map(str::to_string)
            .or_else(|| m.get(&title, &[], &[]).map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>().trim().to_string()))
            .or_else(|| cache.map.get(&title).cloned());
        match ar {
            // (a button's word plain: "تراجع!" is "تراجع")
            Some(ar) => {
                // (its icon after it, as the game's: "SEND ✕")
                let icon = crate::phone::button_icon(&f.rgba, f.w, f.h, *r).and_then(|ic| crate::phone::part_png(&f.rgba, f.w, f.h, ic, (0, 0, ic.2, ic.3), 40).map(|png| (ic, png)));
                btns.push(serde_json::json!({
                    "rect": frac(*r), "en": en, "ar": ar.trim_end_matches(['!', '.', '!']).trim(),
                    "icon": icon.as_ref().map(|(_, png)| {
                        use base64::Engine as _;
                        format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
                    }),
                    "icon_rect": icon.map(|(ic, _)| frac(ic)),
                }))
            }
            None => {
                if menu_asked.insert(title.clone()) {
                    *seq_counter += 1;
                    let _ = jobs.send(Job { area: MENU_TEXT.into(), seq: *seq_counter, en: title, phrases: Vec::new(), icons: Vec::new(), line_h: 0.0, en_start: now, text_box: None, game_box: None, parts: Vec::new(), context: None });
                }
            }
        }
    }
    btns
}

/// The offline translator for the phone's messages, kept from one reading to the next (it holds a model).
static PHONE_TR: Mutex<Option<Translator>> = Mutex::new(None);

/// The phone's screen as read (phone_read.rs's `page`: its title and its pieces), for the overlay
/// ({"title", "items": [{"k", "from", "color", "en", "text"}]}): each message translated as a line of the
/// game's is — the memory first, then the translator in use. A message cut off at the screen's top or bottom
/// after a scroll — a piece of one the memory has whole — is shown as the whole message's translation (the
/// piece alone isn't in it, and each scroll showed another piece: another translation asked each time).
fn phone_page(c: &Config, memory: &Arc<Mutex<memory::Memory>>, model_dir: PathBuf, title: String, items: Vec<crate::phone_read::Item>) -> anyhow::Result<serde_json::Value> {
    // (the message bubbles only — the contact's and the player's: no chat title, no cards or labels; what's
    // drawn is the bubbles alone)
    let items: Vec<_> = items.into_iter().filter(|it| matches!(it.k, "msg" | "me" | "choice" | "note" | "link" | "card" | "photo" | "photo_in" | "photo_me" | "card_alone" | "contact" | "contact_alone")).collect();
    // (for a language model: the chat a message is part of — who wrote each, in order — so "On my way" after "Where
    // are you?" is an answer, and each message is asked with the others round it, not alone)
    let chat = translate::is_llm(&c.engine).then(|| chat_context(&title, &items.iter().map(|it| (it.k, it.from.as_str(), it.en.as_str())).collect::<Vec<_>>())).flatten();
    let _ = &title;
    let title = String::new();
    let translate = |tr: &mut Translator, en: &str| {
        if let Some(chat) = &chat {
            tr.set_context(translate::LineContext::Given(chat.clone()));
        }
        let whole = {
            let m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            (m.lang() == c.target_lang && !m.knows(en)).then(|| m.containing(en)).flatten()
        };
        match whole {
            Some((_, ar, _)) => Ok(ar),
            None => translate_spoken(tr, c, memory, en, &[], &[], &|_| {}).0.map(|segs| segs.iter().map(|s| s.0.as_str()).collect::<String>()),
        }
    };
    // (a card is a place's or a contact's name, as the game writes it — but a map pin's own words are words: "Map Pin
    // Unavailable", "Map Pin Expired", its "Locating…" while it loads)
    let pin_words = |en: &str| en.starts_with("Map Pin") || en.trim_end_matches(['.', '…']).eq_ignore_ascii_case("locating");
    // (a sentence with an emoji in its middle — "thnx hon 😘 my rum is behind…": each part translated on its own, the
    // emoji back between them where it was. Translated whole, the translator dropped it, and it went to the end)
    let is_emoji = |c: char| matches!(c as u32, 0x1F300..=0x1FAFF | 0x2600..=0x27BF | 0xFE0F);
    let translate = |tr: &mut Translator, en: &str| -> anyhow::Result<String> {
        let parts: Vec<String> = {
            let mut out = vec![String::new()];
            for c in en.chars() {
                let e = is_emoji(c);
                let last_e = out.last().unwrap().chars().last().is_some_and(is_emoji);
                if !out.last().unwrap().is_empty() && e != last_e {
                    out.push(String::new());
                }
                out.last_mut().unwrap().push(c);
            }
            out
        };
        let words = |p: &str| p.chars().any(char::is_alphabetic);
        if parts.iter().filter(|p| words(p)).count() < 2 {
            return translate(tr, en);
        }
        let mut done = Vec::new();
        for p in parts {
            done.push(if words(&p) { translate(tr, p.trim())? } else { p.trim().to_string() });
        }
        Ok(done.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" "))
    };
    let needs = |it: &crate::phone_read::Item| (!it.k.starts_with("card") || pin_words(&it.en)) && !it.k.starts_with("contact") && !it.en.starts_with('@') && it.en.chars().any(char::is_alphabetic);
    // (a map pin's words asked as a sentence: "Map Pin Unavailable" came back from the offline translator as just
    // "unavailable", and "The map pin is unavailable." whole)
    let asked = |en: &str| -> String {
        match en.strip_prefix("Map Pin ").map(str::trim) {
            Some(w) if w.eq_ignore_ascii_case("expired") => "The map pin has expired.".into(),
            Some(w) if !w.is_empty() => format!("The map pin is {}.", w.to_lowercase()),
            _ => en.to_string(),
        }
    };
    let mut got: Vec<Option<anyhow::Result<String>>> = if c.engine == "local" {
        // (the offline translator: one, kept — it holds a model — a message after another)
        let mut guard = PHONE_TR.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let tr = guard.get_or_insert_with(|| Translator::new(model_dir));
        items.iter().map(|it| needs(it).then(|| translate(tr, &asked(&it.en)))).collect()
    } else {
        // (a translator on the internet — DeepL, Claude: all the messages asked at once, the screen's translation
        // there in the time of its slowest one, not of them all)
        std::thread::scope(|s| {
            let asked: Vec<_> = items
                .iter()
                .map(|it| {
                    needs(it).then(|| {
                        let dir = model_dir.clone();
                        s.spawn(move || translate(&mut Translator::new(dir), &asked(&it.en)))
                    })
                })
                .collect();
            asked.into_iter().map(|h| h.map(|h| h.join().unwrap_or_else(|_| Err(anyhow::anyhow!("the translator stopped"))))).collect()
        })
    };
    let mut failed = None;
    let mut out = Vec::new();
    for (it, got) in items.iter().zip(got.drain(..)) {
        let mut not_done = None;
        let text = match got {
            Some(Ok(t)) => t,
            // (not translated — refused, came back in English: its English, in its place, and said so: the next
            // reading of the same screen replaces it — the offline translator still loading its model failed a
            // message once, and it stayed in English as long as the screen didn't change)
            Some(Err(e)) => {
                not_done = Some(format!("{e:#}"));
                failed.get_or_insert(e);
                it.en.clone()
            }
            // (a place's or a contact's name: as the game writes it — the map says the same — unless reviewed)
            None if it.k == "card" => memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&it.en, &[], &[]).filter(|(_, src)| src == "reviewed").map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>()).unwrap_or_else(|| it.en.clone()),
            None => it.en.clone(),
        };
        let from = if it.from.is_empty() { String::new() } else { speaker::name_in(&c.target_lang, &it.from, None) };
        // (a known notice: its words as the app has them, the person in it written as the speakers are; a map pin's
        // own words, the same)
        let text = match (it.k, crate::phone_read::notice(&it.en)) {
            ("note", Some(person)) => known_notice(&c.target_lang, &it.en, person.as_deref()).unwrap_or(text),
            ("card" | "card_alone", _) => known_card(&c.target_lang, &it.en).unwrap_or(text),
            // (a contact's card: its name written as the speakers' are)
            ("contact" | "contact_alone", _) => known_contact(&c.target_lang, &it.en).unwrap_or_else(|| speaker::name_in(&c.target_lang, &it.en, None)),
            _ => text,
        };
        // (the emojis the sentence had: kept, after it if the translation lost them)
        let text = with_emojis_of(&it.en, text);
        let from = known_contact(&c.target_lang, &it.from).unwrap_or(from);
        // (a map pin's sentence back as a label: no full stop)
        let text = if it.k.starts_with("card") { text.trim().trim_end_matches(['.', '\u{6d4}', '\u{3002}']).to_string() } else { text };
        out.push(serde_json::json!({ "k": it.k, "from": from, "color": it.color, "en": it.en, "text": text.trim(), "failed": not_done.is_some(), "error": not_done, "emojis": it.emojis.iter().map(|(img, ch)| serde_json::json!({ "img": img, "ch": ch })).collect::<Vec<_>>(), "y": (it.top * 10000.0).round() / 10000.0, "x": (it.left * 10000.0).round() / 10000.0 }));
    }
    // (nothing translated at all: why, said — the language not downloaded, no key)
    if let Some(e) = failed.filter(|_| out.iter().all(|o| o["k"] == "card" || o["text"] == o["en"])) {
        return Err(e);
    }
    // (a group's chat is its people's names: each written as the speakers' are — "Moses Watkins, Jason, L…")
    let title = title
        .split(',')
        .map(|n| n.trim())
        .filter(|n| !n.is_empty())
        .map(|n| match n.strip_suffix('…') {
            Some(cut) => format!("{}…", speaker::name_in(&c.target_lang, cut, None)),
            None => speaker::name_in(&c.target_lang, n, None),
        })
        .collect::<Vec<_>>()
        .join(if langs::get(&c.target_lang).rtl { "، " } else { ", " });
    Ok(serde_json::json!({ "title": title, "items": out }))
}

/// A chat notice's words in a language the app has them in (Arabic): "Messages encrypted", "New message",
/// "<name> started a group chat" with the name written as the speakers' are. Else None: the translator's.
fn known_notice(lang: &str, en: &str, person: Option<&str>) -> Option<String> {
    if lang != "ar" {
        return None;
    }
    if let Some(name) = person {
        let n = known_contact(lang, name).unwrap_or_else(|| speaker::name_in(lang, name, None));
        let low = en.to_lowercase();
        return Some(if low.contains("was added") {
            format!("تمت إضافة {n} إلى المجموعة")
        } else if low.contains(" left the group") {
            format!("غادر {n} المجموعة")
        } else {
            format!("بدأ {n} محادثة جماعية")
        });
    }
    if en.to_lowercase().contains("added to the group") {
        return Some("تمت إضافتك إلى المحادثة الجماعية".into());
    }
    let low = en.trim().trim_end_matches('.').to_lowercase();
    Some(match low.trim_start_matches(|c: char| !c.is_alphabetic()) {
        "messages encrypted" | "message encrypted" => "الرسائل مشفّرة",
        "new message" => "رسالة جديدة",
        "new messages" => "رسائل جديدة",
        _ => return None,
    }.to_string())
}

/// A map pin's own words in a language the app has them in (Arabic): "Map Pin Expired", "Map Pin Unavailable",
/// "Locating…". Else None: the translator's.
fn known_card(lang: &str, en: &str) -> Option<String> {
    if lang != "ar" {
        return None;
    }
    let low = en.trim().trim_end_matches(['.', '…']).to_lowercase();
    Some(match low.as_str() {
        "map pin expired" => "دبوس الخريطة منتهي",
        "map pin unavailable" => "دبوس الخريطة غير متوفر",
        "locating" => "جارٍ تحديد الموقع…",
        _ => return None,
    }.to_string())
}

/// A contact whose name is words, not a person's ("Automated Machine"): translated, not written out letter by letter.
fn known_contact(lang: &str, name: &str) -> Option<String> {
    if lang != "ar" {
        return None;
    }
    Some(match name.trim().to_lowercase().as_str() {
        "automated machine" => "الآلة المؤتمتة",
        _ => return None,
    }.to_string())
}

/// The emojis in an English sentence (the phone's: put in its place by the reader), kept in its translation — any the
/// translator dropped go after it.
fn with_emojis_of(en: &str, text: String) -> String {
    let is_emoji = |c: char| matches!(c as u32, 0x1F300..=0x1FAFF | 0x2600..=0x27BF);
    let mut out = text;
    for c in en.chars().filter(|c| is_emoji(*c)) {
        if !out.contains(c) {
            out = format!("{} {}", out.trim_end(), c);
        }
    }
    out
}

/// The phone being read whole (phone_read.rs).
struct PhoneRead {
    watch: crate::phone_read::Watch,
    /// where the second phone was put (the phone's box then, fractions of the picture), and the screen's colour
    at: [f64; 4],
    bg: String,
    /// when the phone's own buttons were last seen, and the phone
    buttons_at: Instant,
    seen: Instant,
    /// when the buttons were last read (a few times a second), and whether they're a phone's (what tells a
    /// phone: their words aren't put beside them here — "تراجع" by "BACK" was in the way, and no help)
    buttons: (Instant, bool),
    /// the last reading, translated, and the one awaited
    shown: Option<serde_json::Value>,
    rx: Option<mpsc::Receiver<anyhow::Result<serde_json::Value>>>,
    /// when what's shown went up, and a different reading that came sooner than SHOWN_FOR after it (shown then)
    shown_at: Option<Instant>,
    pending: Option<serde_json::Value>,
    /// the chat list is up, not a chat (its buttons: "SELECT" with "BACK"; a chat's are "SCROLL", "SEND",
    /// "BACK"): no bubbles for it
    list: bool,
}

/// What's shown of the phone stays at least this long before a different reading replaces it: the bubbles
/// changed with each reading of a phone held up, a moment apart, and were hard to read.
const SHOWN_FOR: Duration = Duration::from_secs(2);
static PHONE_READ: Mutex<Option<PhoneRead>> = Mutex::new(None);

/// GTA VI's phone read whole (phone_read.rs): once its screen is still, its picture is read in one go and
/// its messages translated; they're drawn in a second phone put beside the game's once and left there (the
/// hand sways the phone: its translation doesn't move). True when a phone is up — one with text on it, and
/// its buttons at the bottom right read now or a moment ago (a light doorway has none; the phone behind the
/// pause menu is a blur).
/// When GTA VI's help box was last seen (its translation stays up a moment over a frame it was missed in).
static HELP_SEEN: Mutex<Option<Instant>> = Mutex::new(None);

/// The help box's translation off the screen now (a page up, or it's switched off).
fn put_help_away(ctx: &Context) {
    let mut up = ctx.live.help.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if up.is_some() {
        *up = None;
        *ctx.live.help_read.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        ctx.sink.emit("help", serde_json::Value::Null);
    }
}

/// The phone's translation off the screen now (and its reading forgotten): the pause menu is up.
fn put_phone_away(ctx: &Context) {
    *PHONE_READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    *ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    let mut up = ctx.live.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if up.is_some() {
        *up = None;
        *ctx.live.chat_read.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        ctx.live.phone_active.store(false, std::sync::atomic::Ordering::Relaxed);
        ctx.sink.emit("phone", serde_json::Value::Null);
    }
}

fn phone_whole(ctx: &Context, c: &Config, f: &FrameData, ocr: &Ocr) -> bool {
    use crate::phone_read as pr;
    let now = Instant::now();
    let since = |t: Instant| now.saturating_duration_since(t);
    let mut guard = PHONE_READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // (a phone with text on it: behind the pause menu it's a blur)
    let found = crate::phone::find_phone(&f.rgba, f.w, f.h)
        .map(|s| crate::phone::steady_screen(&mut PHONE_SCREEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner), s, now))
        .map(|scr| (scr, pr::sig(&f.rgba, f.w, f.h, pr::corners(scr))))
        .filter(|(_, (_, detail))| *detail >= pr::DETAIL_MIN);
    let Some((scr, (sig, _))) = found else {
        // (missed in a frame or two: what's shown stays up for a moment)
        let held = guard.as_ref().is_some_and(|s| phone_kept_through_a_miss(since(s.seen)));
        if held {
            *ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(now);
        }
        return held;
    };
    // (the buttons at the bottom right, read a few times a second: they stay where they are)
    let read_now = !guard.as_ref().is_some_and(|s| since(s.buttons.0) < Duration::from_millis(300));
    let mut list_now = None;
    let is_phone = if read_now {
        let read = crate::phone::read_buttons(ocr, &f.rgba, f.w, f.h);
        list_now = Some(read.iter().any(|(_, t)| t == "SELECT"));
        // (a phone's buttons, or "BACK" alone: a short chat has no "SCROLL")
        crate::phone::phone_buttons(&read) || read.iter().any(|(_, t)| t == "BACK")
    } else {
        guard.as_ref().is_some_and(|s| s.buttons.1)
    };
    // (put where the phone is, a phone's shape whatever was found of it — its screen, its lower half, the white
    // phone whole — and as tall as the picture has room for: more of its text fits)
    let (w, h) = (f.w as f64, f.h as f64);
    let place = || {
        let pw = (scr.2 as f64 / w).clamp(0.16, 0.24);
        let ph = (pw * w * 1.9 / h).min(0.76);
        let b = crate::phone::screen_bg(&f.rgba, f.w, f.h, scr, scr.1, scr.1 + scr.3);
        ([scr.0 as f64 / w, (1.0 - ph) / 2.0, scr.2 as f64 / w, ph], format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]))
    };
    // (put away for three seconds and raised again, or no phone's buttons for as long: read and placed anew)
    if !guard.as_ref().is_some_and(|s| since(s.seen) < Duration::from_secs(3) && since(s.buttons_at) < Duration::from_secs(3)) {
        *guard = is_phone.then(|| {
            let (at, bg) = place();
            PhoneRead { watch: Default::default(), at, bg, buttons_at: now, seen: now, buttons: (now, true), shown: None, rx: None, shown_at: None, pending: None, list: false }
        });
    }
    let Some(s) = guard.as_mut() else { return false };
    s.seen = now;
    if read_now {
        s.buttons = (now, is_phone);
    }
    if is_phone {
        s.buttons_at = now;
    }
    // (left where it was put — the hand sways the phone, what's found of it changes from frame to frame — until
    // the phone is more than half its width to one side of there)
    if (scr.0 as f64 / w + scr.2 as f64 / w / 2.0 - s.at[0] - s.at[2] / 2.0).abs() > s.at[2] / 2.0 {
        (s.at, s.bg) = place();
    }
    if let Some(got) = s.rx.as_ref().and_then(|rx| match rx.try_recv() {
        Err(mpsc::TryRecvError::Empty) => None,
        got => Some(got),
    }) {
        s.rx = None;
        match got {
            Ok(Ok(v)) => {
                // (the same screen read again — its pieces read alike: what's shown stays, word for word. Its first
                // and last pieces aside: a message cut off at the screen's top or bottom is read a line more or less
                // from one reading to the next)
                let starts = |v: &serde_json::Value| v["items"].as_array().map(|a| a.iter().map(|i| i["en"].as_str().unwrap_or("").to_lowercase()).collect::<Vec<_>>()).unwrap_or_default();
                // (a message left in English last time — its translation failed: not the same, whatever it reads)
                let failed = |v: &serde_json::Value| v["items"].as_array().is_some_and(|a| a.iter().any(|i| i["failed"] == true));
                let same = !failed(&v) && s.shown.as_ref().is_some_and(|old| !failed(old)) && s.shown.as_ref().is_some_and(|old| {
                    let (a, b) = (starts(old), starts(&v));
                    let inner = |x: &[String]| if x.len() >= 3 { x[1..x.len() - 1].to_vec() } else { x.to_vec() };
                    let (a, b) = (inner(&a), inner(&b));
                    a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| a == b || ocr::similar(a, b))
                });
                s.watch.answered(same);
                if same {
                    s.pending = None;
                } else if s.shown_at.is_some_and(|t| since(t) < SHOWN_FOR) {
                    s.pending = Some(v);
                } else {
                    (s.shown, s.shown_at, s.pending) = (Some(v), Some(now), None);
                }
            }
            // (a failure: said, and asked again after a longer wait each time)
            Ok(Err(e)) => {
                ctx.sink.emit("status-msg", serde_json::Value::String(format!("Phone: {e:#}")));
                s.watch.answered(true);
            }
            Err(_) => {}
        }
    }
    // (the chat list: nothing read or shown — and what a chat showed before is let go, the next chat starts afresh)
    if let Some(l) = list_now {
        s.list = l;
    }
    if s.list {
        (s.shown, s.shown_at, s.pending, s.rx) = (None, None, None, None);
    }
    // (a different reading that came too soon after the last one went up: shown now)
    if s.pending.is_some() && s.shown_at.is_some_and(|t| since(t) >= SHOWN_FOR) {
        (s.shown, s.shown_at) = (s.pending.take(), Some(now));
    }
    let due = s.watch.due(sig, now);
    if due && s.rx.is_none() && is_phone && !s.list {
        if let Some(shot) = pr::shot(f, scr) {
            s.watch.asked(now);
            // (the screen's colour as it is now, still: when the phone was first seen it was on its way up)
            let b = crate::phone::screen_bg(&f.rgba, f.w, f.h, scr, scr.1, scr.1 + scr.3);
            // (kept once the chat is up: the light on the screen shifts a little from one reading to the next, and each
            // new colour sent the chat anew)
            if s.shown.is_none() {
                s.bg = format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]);
            }
            // (read here, in one go — a tenth of a second, once a still screen — and its messages translated on
            // their own thread, with their own translator: the subtitles' never waits for the phone's)
            // (with the reader the player chose for it — PaddleOCR by default, where there is one: the phone is read
            // once it is still, not every frame)
            match ocr.reader(c.reader_paddle("chat")).lines_with(&shot.crop, ocr::Prep::Brightest) {
                Ok(lines) => {
                    // (how the phone is tilted: its lines' slant, the middle one of the long ones — the bubbles are
                    // drawn turned as much)
                    let mut slants: Vec<f64> = lines.iter().filter(|l| l.r[0] - l.l[0] > 3.0 * l.h).map(|l| (l.r[1] - l.l[1]).atan2(l.r[0] - l.l[0]).to_degrees()).collect();
                    slants.sort_by(f64::total_cmp);
                    let tilt = slants.get(slants.len() / 2).copied().unwrap_or(0.0).clamp(-30.0, 30.0);
                    let (title, mut items) = pr::page(lines, shot.col, shot.bottom, &|l| shot.tint(l), &|l| shot.ink(l), &|l| shot.white_on_blue(l), &|h, b| shot.art(h, b));
                    // (each piece's top as a share of the frame's height: drawn level with it)
                    for it in &mut items {
                        it.top = (shot.frame_y(it.top) / f.h as f64).clamp(0.0, 1.0);
                        it.left = (shot.frame_x(it.left) / f.w as f64).clamp(0.0, 1.0);
                    }
                    // (the phone's box as read now: the bubbles go along its right edge)
                    let bx = [scr.0 as f64 / f.w as f64, scr.1 as f64 / f.h as f64, scr.2 as f64 / f.w as f64, scr.3 as f64 / f.h as f64];
                    let (tx, rx) = mpsc::channel();
                    s.rx = Some(rx);
                    let (c, dir, memory) = (c.clone(), ctx.paths.model_dir(), ctx.memory.clone());
                    std::thread::spawn(move || {
                        let _ = tx.send(phone_page(&c, &memory, dir, title, items).map(|mut v| {
                            v["tilt"] = serde_json::json!((tilt * 10.0).round() / 10.0);
                            v["box"] = serde_json::json!(bx);
                            v
                        }));
                    });
                }
                Err(e) => {
                    ctx.sink.emit("status-msg", serde_json::Value::String(format!("Phone: {e:#}")));
                    s.watch.answered(true);
                }
            }
        }
    }
    let v = serde_json::json!({
        "screen": s.at,
        "screen_bg": s.bg,
        "read": s.shown,
        "look": c.phone_look,
        // (nothing to show yet: its first reading on its way. Once something's shown it stays, as it is, until a
        // reading differs: faded with "…" whenever the screen seemed to move, it blinked on and off on a phone held
        // still — a night or a sunset's light, a dim screen found a little bigger or smaller each frame — though
        // what it said didn't change)
        "wait": s.shown.is_none(),
    });
    *ctx.live.phone_seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(now);
    let mut up = ctx.live.phone.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if up.as_ref() != Some(&v) {
        *up = Some(v.clone());
        ctx.live.phone_active.store(true, std::sync::atomic::Ordering::Relaxed);
        ctx.sink.emit("phone", v);
    }
    true
}

fn translate_loop(ctx: Context, latest: Arc<Mutex<HashMap<String, u64>>>, jobs: &mpsc::Receiver<Job>, present: mpsc::Sender<PMsg>, side: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let Context { cfg, live: shared, memory, sink, paths } = ctx;
    // (started again after an error: no line is being translated any more)
    if side {
        SIDE_BUSY.store(false, Relaxed);
    } else {
        LINES_BUSY_SINCE.store(0, Relaxed);
        crate::perf::translating(false);
    }
    crate::perf::lower_this_thread();
    let mut tr = Translator::new(paths.model_dir());
    // (the offline model loaded before the first line that needs it — it takes a second or two — but after the
    // lines already waiting, which the memory may answer at once: see `warmed` below)
    let mut warmed = side;
    // Subtitle lines (and a page's reason) first; a page's menu text only when nothing else waits,
    // newest first (the tab on screen now before an old backlog): a menu full of text never holds a
    // subtitle up for more than the one menu line being translated.
    let (mut lines_q, mut menu_q) = (std::collections::VecDeque::new(), std::collections::VecDeque::<Job>::new());
    // Lines that changed on screen before their translation was ready: translated when nothing else
    // waits, into the memory only (not shown: they're gone), so the next time they show at once.
    // The newest first, at most LATER of them.
    const LATER: usize = 30;
    let mut later_q = std::collections::VecDeque::<Job>::new();
    let mut seen_lines = SeenLines::default();
    let mut last_line = Instant::now();
    loop {
        if lines_q.is_empty() && menu_q.is_empty() {
            // (with lines to do later, only a look at what has come; else a wait for it)
            let waiting = match jobs.try_recv() {
                Ok(j) => Some(Ok(j)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(true)),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if waiting.is_none() && !warmed {
                // (nothing waits: now the model)
                warmed = true;
                let c = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
                tr.warm_up(&c);
            }
            let got = if let Some(got) = waiting {
                got
            } else if later_q.is_empty() && (side || !anew_waiting()) {
                jobs.recv().map_err(|_| true)
            } else {
                jobs.try_recv().map_err(|e| e == mpsc::TryRecvError::Disconnected)
            };
            if got.is_ok() && !side {
                LINES_TAKEN.fetch_add(1, Relaxed);
            }
            match got {
                Ok(j) if j.area == MENU_TEXT => menu_q.push_back(j),
                Ok(j) => {
                    seen_lines.note(&j.en);
                    forget_grown(&memory, &j.en, Instant::now());
                    last_line = Instant::now();
                    lines_q.push_back(j)
                }
                Err(true) => return,
                Err(false) => {}
            }
        }
        for j in jobs.try_iter() {
            if !side {
                LINES_TAKEN.fetch_add(1, Relaxed);
            }
            if j.area == MENU_TEXT {
                menu_q.push_back(j);
            } else {
                seen_lines.note(&j.en);
                forget_grown(&memory, &j.en, Instant::now());
                last_line = Instant::now();
                lines_q.push_back(j);
            }
        }
        // (a line done later that a longer line has since begun with — "I'm going to the" read while the subtitle
        // was still being drawn, then "I'm going to the store." — was half a sentence: not translated into the
        // memory, where it answered for ever after)
        while later_q.back().is_some_and(|j| lines_q.is_empty() && menu_q.is_empty() && seen_lines.grew_from(&j.en)) {
            later_q.pop_back();
        }
        let (job, later) = match lines_q.pop_front().or_else(|| menu_q.pop_back()) {
            Some(j) => (j, false),
            None => match later_q.pop_back() {
                Some(j) => (j, true),
                None => {
                    // (nothing waits: a remembered line the chosen translator would do better, done again — not in
                    // the middle of a conversation, where the next subtitle would wait behind it)
                    if side {
                        continue;
                    } else if anew_waiting() && last_line.elapsed() < Duration::from_secs(4) {
                        std::thread::sleep(Duration::from_millis(60));
                    } else if anew_waiting() {
                        let c = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
                        let status_sink = sink.clone();
                        translate_anew(&mut tr, &c, &memory, &move |s: String| status_sink.emit("status-msg", serde_json::Value::String(s)));
                    }
                    continue;
                }
            },
        };
        // Text that was already replaced on screen while we were busy: later. (Pause-menu lines
        // aren't an area: each is translated once and kept, so never skip those.)
        if !later && job.area != MENU_TEXT && latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&job.area).copied() != Some(job.seq) {
            crate::watchdog::dropped(&job.area, job.seq);
            crate::trace::note(&job.area, job.seq, &job.en, crate::trace::Step::Dropped, crate::trace::REPLACED, 0);
            if job.area != SCREEN_REASON {
                later_q.push_back(job);
                if later_q.len() > LATER {
                    later_q.pop_front();
                }
            }
            continue;
        }
        let c = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        // what the line is said in: a spoken line among the ones before it; a menu's or the phone's text
        // on its own, or with its screen round it (and never the next spoken line's context)
        // (a line done later is out of its order: on its own, and not the next spoken line's context)
        tr.set_context(if later {
            translate::LineContext::Alone
        } else if job.area == MENU_TEXT || job.area == SCREEN_REASON {
            job.context.clone().map(translate::LineContext::Given).unwrap_or(translate::LineContext::Alone)
        } else {
            translate::LineContext::Spoken
        });
        let status_sink = sink.clone();
        let status = move |s: String| {
            status_sink.emit("status-msg", serde_json::Value::String(s));
        };
        // Translation memory first: a known line needs no translator at all.
        // (the Mission Failed reason too: same game text, same reuse)
        // (from the memory of the job's language only: just after a language switch the memory may
        // not have followed yet, and its lines would be in the other language)
        // Two speakers' lines (white and grey) are translated one by one: as one sentence the
        // translator merges or drops one ("… so... What?" lost the "What?"). Each comes back in its own
        // line, the other speaker's in grey like the game's.
        let t_translate = Instant::now();
        if side {
            SIDE_BUSY.store(true, Relaxed);
        } else {
            crate::perf::translating(true);
            LINES_BUSY_SINCE.store(ms_now(), Relaxed);
        }
        let (result, hit) = if job.parts.len() > 1 {
            let mut all: translate::Segments = Vec::new();
            let mut hits = true;
            let mut err = None;
            for (i, (en, rel)) in job.parts.iter().enumerate() {
                let (r, h) = translate_spoken(&mut tr, &c, &memory, en, &[], &job.phrases, &status);
                hits &= h;
                match r {
                    Ok(segs) => {
                        if i > 0 {
                            all.push(("\n".into(), None));
                        }
                        // the game's grey, on the plain parts (a highlighted word keeps its colour); the
                        // pages draw "dim" grey whatever the colour setting
                        let grey = (*rel < 0.95).then(|| "dim".to_string());
                        all.extend(segs.into_iter().map(|(t, col)| (t, col.or_else(|| grey.clone()))));
                    }
                    Err(e) => err = Some(e),
                }
            }
            (match err { Some(e) => Err(e), None => Ok(all) }, hits)
        } else {
            // (a translation that failed — the network for a moment, the service busy — is asked again
            // while its line is still the one up: it was asked once, and the line stayed without its
            // translation for as long as it was on screen)
            let mut r = nothing_is_a_failure(translate_spoken(&mut tr, &c, &memory, &job.en, &job.icons, &job.phrases, &status), &job.en);
            // (and then every 0.6 s for as long as the line is still being read on screen — a minute
            // at the most: a line up for four seconds whose three first tries all failed was left without its
            // Arabic for the rest of its stay. Only for an error that passes — `worth_asking_on` — and only while no
            // other line waits behind this one: a newer line of the area ends it, a line of another area too)
            let mut told = false;
            // (the first again at once, then 150 ms: an answer of "the service failed" comes back at once, and with a
            // translator that takes 300 ms a line up two seconds had time for three tries only — three in a hundred
            // lines of a translator failing three times in ten went without their Arabic; five tries fit now)
            for (n, wait) in [0u64, 150, 300, 300].into_iter().chain(std::iter::repeat(600).take(100)).enumerate() {
                // (after the two quick tries: 0.3 s twice, then every 0.6 s — a line up for two or three seconds gets three or four
                // more tries, not one; a minute at the most)
                let long = n >= 2;
                let up = || {
                    !later
                        && latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&job.area).copied() == Some(job.seq)
                        && (!long || (line_seen_lately(&job.area) && (side || LINES_SENT.load(Relaxed) == LINES_TAKEN.load(Relaxed))))
                };
                // (only what another try can cure: an answer that says no for good — no key, the quota
                // spent, the pack not installed — is not asked three times for every line)
                let passing = r.0.as_ref().err().is_some_and(|e| {
                    let m = format!("{e:#}").to_lowercase();
                    !["401", "403", "429", "quota", "api key", "not downloaded", "isn't downloaded", "not installed", "english", "longer than", "a note", "cut short", "in time"].iter().any(|w| m.contains(w))
                        && (!long || (job.area != SCREEN_REASON && lines_q.is_empty() && crate::translate::over_network(&c.engine) && worth_asking_on(&m)))
                });
                if r.0.is_ok() || !up() || !passing {
                    break;
                }
                // (the player is told why after the two quick tries, as before — not only once the line has gone)
                if long && !told {
                    told = true;
                    let e = r.0.as_ref().err().map(|e| format!("{e:#}")).unwrap_or_default();
                    sink.emit("translation", serde_json::json!({ "area": job.area, "en": job.en, "en_segments": [], "segments": [], "stats": tr.stats(&c), "error": e, "cached": false, "at": unix_ms(Instant::now()), "slots": [], "slot_run": 0 }));
                }
                // (in short sleeps: a line that goes during the wait isn't held on to)
                let until = Instant::now() + Duration::from_millis(wait);
                while Instant::now() < until && up() {
                    std::thread::sleep(Duration::from_millis(50));
                }
                if !up() {
                    break;
                }
                crate::vlog!("[translate] asked again after an error: {}", r.0.as_ref().err().map(|e| format!("{e:#}")).unwrap_or_default());
                r = nothing_is_a_failure(translate_spoken(&mut tr, &c, &memory, &job.en, &job.icons, &job.phrases, &status), &job.en);
            }
            r
        };
        if side {
            SIDE_BUSY.store(false, Relaxed);
        } else {
            crate::perf::translating(false);
            LINES_BUSY_SINCE.store(0, Relaxed);
        }
        perf_note(PerfKind::Translate, t_translate.elapsed().as_secs_f64() * 1000.0);
        // (done later: it's in the memory now; it isn't on screen any more)
        if later {
            continue;
        }
        // (other text is being read where this line was — the next line, not yet taken as one: its Arabic went up over
        // the next line's English for a moment. It waits to see: the line read again, it is shown; a new line taken,
        // it is not — it is in the memory for the next time)
        if job.area != MENU_TEXT && job.area != SCREEN_REASON && result.is_ok() && other_in_place(&job.area) {
            let from = Instant::now();
            let newer = || latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&job.area).copied() != Some(job.seq);
            while other_in_place(&job.area) && !newer() && from.elapsed() < Duration::from_millis(400) {
                std::thread::sleep(Duration::from_millis(5));
            }
            if newer() {
                crate::trace::note(&job.area, job.seq, &job.en, crate::trace::Step::Dropped, "the next line came before its translation", 0);
                continue;
            }
        }
        let hit_from = if hit { "memory" } else { "" };
        // time from the English line appearing to its Arabic being ready
        let ready_ms = job.en_start.elapsed().as_secs_f64() * 1000.0;
        if job.area != MENU_TEXT {
            perf_note(PerfKind::Ready, ready_ms);
        }
        let mem_note = {
            let mut m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if m.lang() == c.target_lang {
                m.record(hit, ready_ms);
            }
            Some(if hit { format!("{hit_from} hit · ready {ready_ms:.0} ms after the English") } else { format!("ready {ready_ms:.0} ms after the English · saved to memory") })
        };
        // pause-menu text: keep it for the menu page (it appears on the next read)
        if job.area == MENU_TEXT {
            let ar: String = result.as_ref().map(|segs| segs.iter().map(|s| s.0.as_str()).collect()).unwrap_or_default();
            let mut mc = shared.menu_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            // (asked in another language than the one in use now: the menu asks again in this one)
            if mc.lang != c.target_lang {
                continue;
            }
            if ar.trim().is_empty() {
                // (an error, or nothing: asked again later, when it's read again — see ocr_loop)
                let why = result.as_ref().err().map(|e| format!("{e:#}")).unwrap_or_else(|| "an empty answer".into());
                crate::trace::note(MENU_TEXT, job.seq, &job.en, crate::trace::Step::Dropped, &format!("{}: {}", crate::trace::FAILED, why.chars().take(120).collect::<String>()), 0);
                shared.menu_failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(job.en.clone());
            } else {
                mc.insert(job.en.clone(), ar.trim().to_string());
            }
            continue;
        }
        // the English with its icons, for the live translations; and as text with a small marker
        let en_segments = if job.parts.len() > 1 {
            // (two speakers: the English in two lines too)
            let mut s: Segments = Vec::new();
            for (i, p) in job.parts.iter().enumerate() {
                if i > 0 {
                    s.push(("\n".into(), None));
                }
                s.push((p.0.clone(), None));
            }
            with_phrase_colors(s, &job.phrases)
        } else {
            with_phrase_colors(english_segments(&job.en, &job.icons), &job.phrases)
        };
        let job = Job { en: strip_icon_tokens(&job.en), ..job };
        // The Mission Failed reason is only useful while it is current. (Area lines go to the
        // presenter even if a newer line exists: it shows them for their time, then the next.)
        if job.area == SCREEN_REASON && latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&job.area).copied() != Some(job.seq) {
            continue;
        }
        let (seq, en_start) = (job.seq, job.en_start);
        let place = (job.area == "notes" && satnav_direction(&job.en).is_some()).then(|| "above_text".to_string());
        let ev = match result {
            Ok(segments) => TranslationEvent {
                area: job.area,
                en: job.en,
                en_segments,
                segments,
                stats: match &mem_note {
                    Some(n) if hit => n.clone(),
                    Some(n) => format!("{} · {n}", tr.stats(&c)),
                    None => tr.stats(&c),
                },
                error: None,
                line_h: job.line_h,
                text_box: job.text_box,
                game_box: job.game_box,
                cached: hit,
                at: unix_ms(en_start),
                slots: Vec::new(),
                slot_run: 0,
                place,
            },
            Err(e) => TranslationEvent {
                area: job.area,
                en: job.en,
                en_segments,
                segments: Vec::new(),
                stats: tr.stats(&c),
                error: Some(format!("{e:#}")),
                line_h: job.line_h,
                text_box: job.text_box,
                game_box: job.game_box,
                cached: false,
                at: unix_ms(en_start),
                slots: Vec::new(),
                slot_run: 0,
                place: None,
            },
        };
        if ev.area == SCREEN_REASON && ev.error.is_none() {
            *shared.screen_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::to_value(&ev.segments).unwrap_or_default();
            crate::live::push(&shared, SCREEN_REASON, &ev.en, &ev.en_segments, &ev.segments, ev.at);
        }
        if let Some(e) = &ev.error {
            crate::watchdog::dropped(&ev.area, seq);
            if !later {
                crate::trace::note(&ev.area, seq, &ev.en, crate::trace::Step::Dropped, &format!("{}: {}", crate::trace::FAILED, e.chars().take(120).collect::<String>()), 0);
            }
        } else if !later {
            crate::trace::note(&ev.area, seq, &ev.en, crate::trace::Step::Answered, if ev.cached { "memory" } else { c.engine.as_str() }, t_translate.elapsed().as_millis() as u64);
        }
        if ev.area == SCREEN_REASON || ev.error.is_some() {
            sink.emit("translation", serde_json::to_value(&ev).unwrap_or_default()); // errors go straight to the log
        } else {
            // (stacked lines: the new block replaces the one up at once)
            let now = c.fx(&ev.area).stacks(&ev.area);
            crate::watchdog::ready(&ev.area);
            // (riding above the stacked lines, following them: each line keeps its place)
            let keep = now && c.rides(&ev.area);
            let _ = present.send(PMsg::Ready { seq, en_start, ev, now, keep });
        }
    }
}

/// One English line to the target language: from the translation memory when it knows it, else
/// the translator (and then into the memory). True when it came from the memory.
/// `translate_line`, with a speaker name in front ("Dobbs: …") kept out of the translation: only the
/// sentence is translated and remembered, and the name comes back in front in the game's colour, in
/// the target language's letters (see `speaker`).
fn translate_spoken(
    tr: &mut Translator,
    c: &Config,
    memory: &Arc<Mutex<memory::Memory>>,
    en: &str,
    icons: &[String],
    phrases: &[(String, String)],
    status: &dyn Fn(String),
) -> (anyhow::Result<translate::Segments>, bool) {
    // (nobody yet: the last line's speaker isn't this line's cues')
    tr.set_speaker(None);
    // "[laughs]": the sound cues off first (each translated on its own), back where they were at the end
    if let Some((cues, clean)) = speaker::take_cues(en) {
        let shown: Vec<String> = cues
            .before
            .iter()
            .chain(&cues.after_name)
            .chain(&cues.after)
            .map(|cue| {
                speaker::cue_in(&c.target_lang, cue).unwrap_or_else(|| {
                    let (r, _) = translate_line(tr, c, memory, cue, &[], &[], status);
                    r.ok().map(|segs| segs.iter().map(|s| s.0.as_str()).collect::<String>()).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| cue.clone())
                })
            })
            .collect();
        // a cue-only line ("Donnie: [laughs]", "[rattling]"): the name (if any) and the cues
        let words = clean.chars().filter(|ch| ch.is_alphabetic()).count();
        let probe = format!("{clean} xx");
        let only_name = speaker::plain_name(&probe).is_some_and(|(_, rest)| rest == "xx");
        if words < 2 || only_name {
            let named = if only_name { speaker::plain_name(&probe).map(|(n, _)| n) } else { None };
            let segs = match &named {
                Some(name) => {
                    let color = phrases.iter().find(|(p, _)| crate::ocr::plain_marks(p).starts_with(name.as_str())).map(|(_, col)| col.clone()).unwrap_or_else(|| speaker::PLAIN_NAME_COLOR.to_string());
                    let shown_name = speaker::name_in(&c.target_lang, name, reviewed_name(memory, c, name));
                    let mut s = speaker::with_name(&shown_name, &color, Vec::new());
                    s.truncate(2);
                    s
                }
                None => Vec::new(),
            };
            return (Ok(speaker::with_cues(&cues, &shown, named.is_some(), segs)), true);
        }
        let (result, hit) = translate_spoken(tr, c, memory, &clean, icons, phrases, status);
        let named = speaker::split(&clean, phrases).is_some() || speaker::plain_name(&clean).is_some();
        return (result.map(|segs| speaker::with_cues(&cues, &shown, named, segs)), hit);
    }
    let named = speaker::split(en, phrases).or_else(|| plain_speaker(memory, c, en));
    // (who says it, for the translator: a woman's line in a woman's words)
    tr.set_speaker(named.as_ref().map(|(name, _, _)| name.as_str()));
    // (the sentence and what's shown for it, the memory's too, are the next lines' context — said here, once, for
    // the sentence alone: not its cues, its "In Spanish:" tag or its speaker's name, each translated on its own)
    let heard = |tr: &mut Translator, said: &str, r: &anyhow::Result<translate::Segments>| {
        if let Ok(segs) = r {
            tr.heard(said, &segs.iter().filter(|s| !s.1.as_deref().is_some_and(|c| c.starts_with("icon:"))).map(|s| s.0.as_str()).collect::<String>());
        }
    };
    let (line, phrases) = match &named {
        Some((name, _, rest)) => (*rest, speaker::phrases_without(phrases, name)),
        None => (en, phrases.to_vec()),
    };
    // "In Spanish: …": the sentence alone, the tag in front (as the app knows it, or translated too)
    let (result, hit) = match speaker::language_tag(line) {
        Some((language, sentence)) => {
            let (result, hit) = translate_line(tr, c, memory, sentence, icons, &phrases, status);
            heard(tr, sentence, &result);
            tr.set_speaker(None);
            let tag = speaker::language_in(&c.target_lang, &language).or_else(|| {
                let (r, _) = translate_line(tr, c, memory, &format!("In {language}:"), &[], &[], status);
                r.ok().map(|segs| segs.iter().map(|s| s.0.as_str()).collect::<String>())
            });
            match tag {
                Some(tag) => (result.map(|segs| speaker::with_language(&tag, segs)), hit),
                None => (result, hit),
            }
        }
        None => {
            let r = translate_line(tr, c, memory, line, icons, &phrases, status);
            heard(tr, line, &r.0);
            r
        }
    };
    // (its name, a role's, is translated as nobody's line)
    tr.set_speaker(None);
    let Some((name, color, _)) = named else { return (result, hit) };
    let mut reviewed = reviewed_name(memory, c, &name);
    // a role ("Cop:") is translated; outside Arabic, by the translator when no reviewed line has it
    if reviewed.is_none() && c.target_lang != "ar" && speaker::is_role(&name) {
        let (r, _) = translate_line(tr, c, memory, &name, &[], &[], status);
        reviewed = r.ok().map(|segs| segs.iter().map(|s| s.0.as_str()).collect());
    }
    let shown = if speaker::is_role(&name) && c.target_lang != "ar" {
        reviewed.map(|r| r.trim().trim_end_matches(|ch: char| matches!(ch, ':' | '.' | '!' | '?' | '،' | '؟' | '…')).trim().to_string()).filter(|r| !r.is_empty()).unwrap_or(name)
    } else {
        speaker::name_in(&c.target_lang, &name, reviewed)
    };
    (result.map(|segs| speaker::with_name(&shown, &color, segs)), hit)
}

/// A "Name:" the colour check missed, taken when the app knows it: one of the game's people, a name
/// with a reviewed translation, or a sentence it knows without the name. (name, colour, rest)
fn plain_speaker<'a>(memory: &Arc<Mutex<memory::Memory>>, c: &Config, en: &'a str) -> Option<(String, String, &'a str)> {
    let (name, rest) = speaker::plain_name(en)?;
    let known = speaker::is_known(&name) || speaker::is_role(&name) || reviewed_name(memory, c, &name).is_some() || memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).knows(rest);
    known.then(|| (name, speaker::PLAIN_NAME_COLOR.to_string(), rest))
}

/// A reviewed translation of a name alone ("Dobbs" -> "دوبس") from the downloaded translations.
fn reviewed_name(memory: &Arc<Mutex<memory::Memory>>, c: &Config, name: &str) -> Option<String> {
    let m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if m.lang() != c.target_lang {
        return None;
    }
    m.get(name, &[], &[]).filter(|(_, src)| crate::memory::trusted(src)).map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect())
}

fn translate_line(
    tr: &mut Translator,
    c: &Config,
    memory: &Arc<Mutex<memory::Memory>>,
    en: &str,
    icons: &[String],
    phrases: &[(String, String)],
    status: &dyn Fn(String),
) -> (anyhow::Result<translate::Segments>, bool) {
    // (from the memory of the job's language only: just after a language switch the memory may
    // not have followed yet, and its lines would be in the other language)
    // (a line a woman says, with a translator that can tell — the language models, into Arabic: her own
    // remembered line, else one a person checked, else asked anew as hers and kept beside the other)
    let fem = c.target_lang == "ar" && translate::is_llm(&c.engine) && tr.speaker_is_woman();
    let mut remembered = {
        let m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if m.lang() != c.target_lang {
            None
        } else if fem {
            // (a line a person checked or corrected first, whoever says it: a machine's line as a woman's never
            // stands over the player's own correction)
            m.get(en, icons, phrases).filter(|(_, src)| crate::memory::trusted(src) || src == "phrasebook").or_else(|| m.get_fem(en, icons, phrases))
        } else {
            m.get(en, icons, phrases)
        }
    };
    // (not one that mangled a term that must stay, like GTA+ — made before terms were protected)
    if remembered.as_ref().is_some_and(|(segs, _)| !translate::keeps_terms(en, &segs.iter().map(|s| s.0.as_str()).collect::<String>())) {
        remembered = None;
    }
    // A hand-written phrasebook line beats a machine translation remembered earlier (only an
    // reviewed line ranks above it).
    if remembered.as_ref().is_some_and(|(_, src)| !crate::memory::trusted(src) && src != "phrasebook") {
        if phrasebook::find(&c.game(), &c.target_lang, en, icons).is_some() {
            remembered = None; // the translator below answers from the phrasebook, and memory is updated
        }
    }
    let hit = remembered.is_some();
    // A machine's line made by a weaker translator than the one chosen now, or in another dialect: shown now
    // (no wait), and asked anew when the translator has nothing else to do — the next time it shows, it's the
    // chosen translator's, in the chosen dialect. Before, a remembered line was never translated again,
    // whatever was changed in Settings.
    // (a spoken line, remembered under its very words: a near reading of another line isn't asked for, each of
    // its misreadings a paid line of its own; a menu's or the phone's text was asked with its screen round it)
    if let Some((_, src)) = &remembered {
        if tr.spoken() && !crate::memory::trusted(src) && src != "phrasebook" {
            let made = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).made(en, fem);
            if made.is_some_and(|(src, dialect)| stale_line(c, &src, &dialect)) {
                ask_anew(en, icons, phrases, fem.then(|| tr.speaker().unwrap_or("Lucia").to_string()), &c.target_lang);
            }
        }
    }
    let result = match remembered {
        // (coloured here when the remembered line has no colours but the game highlights a word)
        Some((segs, src)) => {
            // (a line the offline model translated before this tidy-up existed: tidied now too)
            let segs = if src == "local" && c.engine == "local" && c.target_lang == "ar" {
                segs.into_iter().map(|(t, col)| if col.as_deref().is_some_and(|c| c.starts_with("icon:")) { (t, col) } else { (crate::glossary::tidy(en, &t), col) }).filter(|(t, col)| col.is_some() || !t.is_empty()).collect()
            } else {
                segs
            };
            let segs = tr.recolor(c, segs, phrases, status);
            // (Apple failing on a highlighted word's lookup says nothing of the next line's translation)
            let _ = tr.take_fell_back();
            Ok(translate::polite(&c.target_lang, segs))
        }
        None => tr.translate(c, en, phrases, icons, status),
    };
    if let (false, Ok(segs)) = (hit, &result) {
        let mut m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // (translated for the language in use when the job started: if the player switched since,
        // it belongs to neither memory)
        // (not one that lost a term that must stay, like GTA+: it would be turned down when reused)
        // (not the offline model's answer when Apple's translator failed on the line: kept as Apple's, it was
        // never asked of Apple again)
        // (as the offline model's, which it is: shown at once the next time, and made again by Apple once Apple
        // answers — see `stale_line`)
        let fell_back = tr.take_fell_back();
        let book = phrasebook::find(&c.game(), &c.target_lang, en, icons).is_some();
        // (not a spoken line read cut or two lines in one: see `half_read`)
        let whole = book || !tr.spoken() || !half_read(en);
        if whole && m.lang() == c.target_lang && translate::keeps_terms(en, &segs.iter().map(|s| s.0.as_str()).collect::<String>()) {
            let source = if book { "phrasebook" } else if fell_back { "local" } else { c.engine.as_str() };
            m.put_as(en, segs, source, made_dialect(c), fem && !book);
            // (noted once the memory is let go: `forget_grown` takes the two locks the other way round)
            let note = !book && tr.spoken();
            drop(m);
            if note {
                just_kept(en, fem);
            }
        }
    }
    (result, hit)
}

/// The spoken lines that came to the translator lately (their words, lower case), to tell a half-read line from
/// a whole one: see `grew_from`.
#[derive(Default)]
struct SeenLines(std::collections::VecDeque<String>);

impl SeenLines {
    fn words(en: &str) -> String {
        en.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
    }

    fn note(&mut self, en: &str) {
        let w = Self::words(en);
        if !w.is_empty() && self.0.back() != Some(&w) {
            self.0.push_back(w);
            while self.0.len() > 40 {
                self.0.pop_front();
            }
        }
    }

    /// A later line begins with all of this one's words and goes on for a word or more: this one was the start
    /// of it, read before the rest was there. (Its last word may be cut too: "sto" of "store".)
    fn grew_from(&self, en: &str) -> bool {
        let w = Self::words(en);
        if w.is_empty() {
            return false;
        }
        self.0.iter().any(|l| l.len() >= w.len() + 2 && l.starts_with(&w) && w.split(' ').count() >= 2)
    }
}

/// The dialect a line is asked in: the chosen one with a translator that writes dialects (the language
/// models, into Arabic), none otherwise.
fn made_dialect(c: &Config) -> &str {
    if c.target_lang == "ar" && translate::is_llm(&c.engine) { c.dialect.as_str() } else { "" }
}

/// A remembered machine translation the translator chosen now would do better: made by a weaker one, or (the
/// language models) in another dialect than the chosen one, when the dialect it was made in is known.
fn stale_line(c: &Config, source: &str, dialect: &str) -> bool {
    if c.engine == "memory" {
        return false;
    }
    let (was, now) = (crate::memory::rank(source), crate::memory::rank(&c.engine));
    // (a line from before dialects were kept may well be in the chosen one already — a player long on Saudi has a
    // memory full of them: not bought again on a guess)
    was < now || (was == now && translate::is_llm(source) && !made_dialect(c).is_empty() && !dialect.is_empty() && dialect != made_dialect(c))
}

/// A line to translate again when the translator is free (see `stale_line`): its text, icons, colours, and
/// whether a woman says it.
struct Anew {
    en: String,
    icons: Vec<String>,
    phrases: Vec<(String, String)>,
    /// the woman who says it, when one does
    woman: Option<String>,
    /// the language it was remembered in
    lang: String,
}
static ANEW: Mutex<(std::collections::VecDeque<Anew>, Option<std::collections::HashSet<String>>)> = Mutex::new((std::collections::VecDeque::new(), None));
const ANEW_MOST: usize = 200;

/// Once a session for a line: asked again and still not better (the same words, a translator that fails),
/// it isn't asked for ever.
fn ask_anew(en: &str, icons: &[String], phrases: &[(String, String)], woman: Option<String>, lang: &str) {
    let mut q = ANEW.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let key = format!("{lang} {}{}", memory::key_of(en), if woman.is_some() { memory::FEM } else { "" });
    let (queue, asked) = &mut *q;
    let asked = asked.get_or_insert_with(Default::default);
    if asked.len() > 20_000 || !asked.insert(key) {
        return;
    }
    queue.push_back(Anew { en: en.to_string(), icons: icons.to_vec(), phrases: phrases.to_vec(), woman, lang: lang.to_string() });
    while queue.len() > ANEW_MOST {
        queue.pop_front();
    }
}

fn anew_waiting() -> bool {
    !ANEW.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0.is_empty()
}

/// One waiting line translated again, into the memory only (what's on screen stays as it is).
fn translate_anew(tr: &mut Translator, c: &Config, memory: &Arc<Mutex<memory::Memory>>, status: &dyn Fn(String)) {
    let Some(a) = ANEW.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0.pop_back() else { return };
    // (remembered in another language than the one in use now: not this memory's line)
    if a.lang != c.target_lang {
        return;
    }
    // (on its own, out of its conversation; as its speaker's when a woman said it)
    let got = tr.translate_alone(c, &a.en, &a.phrases, &a.icons, a.woman.as_deref(), status);
    let fell_back = tr.take_fell_back();
    // (Apple not answering — its language not downloaded, its helper down: the rest would only run the offline
    // model again for lines it already made. Asked again another session)
    if fell_back || got.is_err() {
        ANEW.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0.clear();
        return;
    }
    if let Ok(segs) = got {
        let mut m = memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if m.lang() == c.target_lang && translate::keeps_terms(&a.en, &segs.iter().map(|s| s.0.as_str()).collect::<String>()) {
            m.put_as(&a.en, &segs, c.engine.as_str(), made_dialect(c), a.woman.is_some());
        }
    }
}

/// "Press ⟦1⟧ to jump" with its icons -> ["Press ", icon 1, " to jump"]: the English line as segments,
/// each "⟦n⟧" the game's own button icon (as in the translation). A mark with no icon becomes 🎮.
pub fn english_segments(en: &str, icons: &[String]) -> Segments {
    let mut segs: Segments = Vec::new();
    let mut text = String::new();
    let mut rest = en;
    while let Some(open) = rest.find('⟦') {
        let after = &rest[open + '⟦'.len_utf8()..];
        let Some(close) = after.find('⟧') else { break };
        text.push_str(&rest[..open]);
        let icon = after[..close].parse::<usize>().ok().and_then(|n| icons.get(n.wrapping_sub(1)));
        match icon {
            Some(png) => {
                if !text.is_empty() {
                    segs.push((std::mem::take(&mut text), None));
                }
                segs.push((String::new(), Some(format!("icon:{png}"))));
            }
            None => text.push('🎮'),
        }
        rest = &after[close + '⟧'.len_utf8()..];
    }
    text.push_str(rest);
    if !text.is_empty() {
        segs.push((text, None));
    }
    segs
}

/// The game's coloured words (`phrases`: text and colour, in reading order) as coloured segments of the
/// English, as the translation has them: "Restore the engine" with "engine" in pink. Icon segments and
/// text already coloured stay as they are; a phrase not found in the text is skipped.
pub fn with_phrase_colors(segs: Segments, phrases: &[(String, String)]) -> Segments {
    let mut out = segs;
    for (phrase, color) in phrases {
        let phrase = phrase.trim();
        if phrase.is_empty() {
            continue;
        }
        let mut next: Segments = Vec::with_capacity(out.len() + 2);
        let mut done = false;
        for (text, c) in out {
            let at = if done || c.is_some() { None } else { text.find(phrase).or_else(|| text.to_lowercase().find(&phrase.to_lowercase()).filter(|&i| text.is_char_boundary(i) && text.is_char_boundary(i + phrase.len()))) };
            match at {
                Some(i) => {
                    let (before, rest) = text.split_at(i);
                    let (word, after) = rest.split_at(phrase.len());
                    if !before.is_empty() {
                        next.push((before.to_string(), None));
                    }
                    next.push((word.to_string(), Some(color.clone())));
                    if !after.is_empty() {
                        next.push((after.to_string(), None));
                    }
                    done = true;
                }
                None => next.push((text, c)),
            }
        }
        out = next;
    }
    out
}

/// "Press ⟦1⟧ to jump" -> "Press 🎮 to jump" (for showing English lines in the log).
pub fn strip_icon_tokens(s: &str) -> String {
    s.split_whitespace()
        .map(|t| if t.starts_with('⟦') && t.ends_with('⟧') { "🎮" } else { t })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod size_lock_tests {
    use super::*;

    fn measured(l: &mut SizeLock, kind: &str, v: f64) -> f64 {
        (0..SIZE_SAMPLES).map(|_| l.size(kind, v)).last().unwrap()
    }

    #[test]
    fn another_resolution_measures_again() {
        let mut l = SizeLock::default();
        assert!(!l.at_resolution(1920, 1080), "the first picture: nothing to forget");
        assert_eq!(measured(&mut l, "subtitles", 0.03), 0.03);
        assert_eq!(l.size("subtitles", 0.05), 0.03, "locked");
        // same resolution: kept
        assert!(!l.at_resolution(1920, 1080));
        assert_eq!(l.size("subtitles", 0.05), 0.03);
        // another one: measured again on the next lines
        assert!(l.at_resolution(1280, 720));
        assert!(l.locked.is_empty());
        assert_eq!(measured(&mut l, "subtitles", 0.04), 0.04);
        // no picture size (no frame yet): nothing changes
        assert!(!l.at_resolution(0, 0));
        assert_eq!(l.size("subtitles", 0.05), 0.04);
    }

    #[test]
    fn another_subtitle_size_in_the_game_measures_again() {
        let mut l = SizeLock::default();
        assert_eq!(measured(&mut l, "subtitles", 0.030), 0.030);
        // a line or two with short letters, or a big one: the locked size stays
        for v in [0.022, 0.023, 0.030, 0.040, 0.022, 0.031, 0.022, 0.023, 0.024] {
            assert_eq!(l.size("subtitles", v), 0.030, "{v}");
        }
        // off on both sides in turn: not a new size
        for v in [0.022, 0.040, 0.022, 0.040, 0.022, 0.040] {
            assert_eq!(l.size("subtitles", v), 0.030, "{v}");
        }
        assert_eq!(l.size("subtitles", 0.030), 0.030);
        // Large in the game's settings: five bigger lines in a row lock the new size
        for v in [0.037, 0.036, 0.038, 0.036] {
            assert_eq!(l.size("subtitles", v), 0.030);
        }
        assert_eq!(l.size("subtitles", 0.037), 0.037);
        assert_eq!(l.size("subtitles", 0.030), 0.037, "locked again");
        // and back to Small
        let small: Vec<f64> = [0.025, 0.026, 0.024, 0.025, 0.025].iter().map(|&v| l.size("subtitles", v)).collect();
        assert_eq!(small.last(), Some(&0.025));
        // other kinds of text keep their own size
        assert_eq!(measured(&mut l, "help", 0.02), 0.02);
        assert_eq!(l.size("subtitles", 0.024), 0.025);
    }

    #[test]
    fn the_settings_sample_line_locks_its_size_at_once() {
        let mut l = SizeLock::default();
        assert_eq!(measured(&mut l, "subtitles", 0.035), 0.035);
        // (Large picked: half a line's drift on the way, then the sample line)
        assert_eq!(l.size("subtitles", 0.053), 0.035);
        assert_eq!(l.set("subtitles", 0.053), 0.053);
        // back to Small: the next line has it
        assert_eq!(l.set("subtitles", 0.034), 0.034);
        assert_eq!(l.size("subtitles", 0.033), 0.034);
        // (a failed reading changes nothing)
        assert_eq!(l.set("subtitles", 0.0), 0.034);
        assert!(settings_sample("This is a subtitle.") && settings_sample("This is subtitle."));
        assert!(!settings_sample("Lucia: This is a subtitle, huh?") && !settings_sample("This is it."));
    }

    #[test]
    fn sizes_saved_before_the_resolution_was_kept_stay() {
        let mut l: SizeLock = serde_json::from_str(r#"{"locked":{"subtitles":0.03}}"#).unwrap();
        assert!(!l.at_resolution(1920, 1080));
        assert_eq!(l.size("subtitles", 0.05), 0.03);
        assert_eq!(l.res, Some((1920, 1080)));
    }
}

#[cfg(test)]
mod stale_line_tests {
    use super::*;

    #[test]
    fn an_answer_with_nothing_in_it_is_a_failure_and_other_text_in_a_lines_place_is_known() {
        let blank: (anyhow::Result<translate::Segments>, bool) = (Ok(vec![(" ".into(), None)]), false);
        assert!(nothing_is_a_failure(blank, "Drive toward the beach.").0.is_err());
        let full: (anyhow::Result<translate::Segments>, bool) = (Ok(vec![("قد".into(), None)]), false);
        assert!(nothing_is_a_failure(full, "Drive toward the beach.").0.is_ok());
        assert!(worth_asking_on("the translator answered with nothing"));
        // (the line up read, then other text in its place, then the line again)
        read_in_area("t-area", true);
        assert!(!other_in_place("t-area"));
        std::thread::sleep(Duration::from_millis(3));
        read_in_area("t-area", false);
        assert!(other_in_place("t-area"));
        std::thread::sleep(Duration::from_millis(3));
        read_in_area("t-area", true);
        assert!(!other_in_place("t-area"));
    }

    #[test]
    fn a_line_with_another_word_is_not_the_line_up_read_again() {
        let (a, b) = ("Meet the crew near the hotel and wait there.", "Meet the crew near the garage and wait there.");
        assert!(ocr::similar(a, b), "alike as a whole: what took the second for the first");
        assert!(other_word(a, b) && !same_text(a, &[], b, &[]) && !line_still_up(b, &[], a, &[]));
        assert!(near_reading(b, a), "left for it once it holds");
        // (a letter or two of a word read wrong is still the line)
        let (up, wrong) = ("Get in a vehicle and drive to the marina.", "Get in a vehigle and drive to the marina.");
        assert!(!other_word(up, wrong) && same_text(up, &[], wrong, &[]));
        assert!(!other_word("Jason: We're done here, okay?", "Jason: We're dane here, okay?"));
    }

    #[test]
    fn the_satnav_direction_is_taken_without_its_distance() {
        for (read, want) in [("Turn Left 83 m", "Turn Left"), ("Turn Left 00 m", "Turn Left"), ("Turn Right 1.2 km", "Turn Right"), ("Turn Left 126", "Turn Left"), ("Turn Left", "Turn Left"), ("Keep Right 300 ft", "Keep Right"),
            ("Turn  Left\n97m", "Turn Left"), ("Continue 2 km", "Continue"), ("Turn Left 1,2km", "Turn Left"), ("⟦1⟧ Turn Left 83 m", "Turn Left"), ("Make a U-Turn 40 m", "Make a U-Turn")] {
            assert_eq!(satnav_direction(read).as_deref(), Some(want), "{read}");
        }
        // (notifications that start like one, a line that ends in a letter of more than one byte, a bare distance)
        for not in ["Wanted level gained", "Turn", "You received $200 from the job you did for Cal last night at the marina", "Lucia: Turn left here!!", "83 m", "Exit the vehicle", "Arrive at the docks by 9",
            "Head to Area 51", "Take the money 500", "Continue Jason and Lucia's story to learn more.", "Turn left here…", "Head to the café", "Keep the 5é", ""] {
            assert_eq!(satnav_direction(not), None, "{not}");
        }
        // (every distance of one direction is one line: not a line translated again each second)
        assert_eq!(satnav_direction("Turn Left 177 m"), satnav_direction("Turn Left 179 m"));
    }

    #[test]
    fn only_a_passing_error_is_asked_for_as_long_as_the_line_is_up() {
        assert!(worth_asking_on("HTTP 500 Internal Server Error: {}") && worth_asking_on("error sending request: connection refused") && worth_asking_on("operation timed out"));
        assert!(!worth_asking_on("Not in the translation memory") && !worth_asking_on("no offline translator in this build") && !worth_asking_on("HTTP 400 Bad Request"));
    }

    #[test]
    fn half_a_line_read_before_the_rest_isnt_kept() {
        let mut seen = SeenLines::default();
        for l in ["I'm going to the", "I'm going to the store.", "Jason: Wait, what", "Jason: Wait, what are you doing?", "No.", "No. Not again."] {
            seen.note(l);
        }
        // a block of stacked lines: up while one of its lines is read, gone when text that shares none replaces it
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let up = l(&["Jason: Get in the car.", "Lucia: I'm driving."]);
        assert!(line_still_up("x", &l(&["Lucia: I'm driving.", "Jason: Fine, whatever."]), "y", &up), "a line came, a line went");
        assert!(!line_still_up("x", &l(&["03:12 remaining", "Wave 4"]), "y", &up), "other text altogether: no longer up");
        assert!(!line_still_up("03:11 remaining", &[], "Get in the car.", &[]) && line_still_up("Get in the car", &[], "Get in the car.", &[]));
        // an area whose picture hasn't changed is not read again (any reader): its last words stand; a letter's
        // worth of new light in it is a new picture
        {
            let (fw, fh) = (640u32, 360u32);
            let area = crate::config::Area { id: "gate-test".into(), x: 0.1, y: 0.7, w: 0.8, h: 0.2, ..Default::default() };
            let mut rgba = vec![18u8; (fw * fh * 4) as usize];
            assert!(same_read("gate-test", &rgba, fw, fh, &area).is_none(), "never read: read now");
            keep_read("gate-test", &rgba, fw, fh, &area, &[], true);
            let reads = (0..60).filter(|_| same_read("gate-test", &rgba, fw, fh, &area).is_none()).count();
            assert_eq!(reads, 0, "an empty area, sixty passes: no reading asked again (it was sixty)");
            for y in 270..290 {
                for x in 300..312 {
                    let k = ((y * fw + x) * 4) as usize;
                    rgba[k..k + 3].copy_from_slice(&[240, 240, 240]);
                }
            }
            assert!(same_read("gate-test", &rgba, fw, fh, &area).is_none(), "a letter came up: read");
        }
        // a menu up, then frames where it isn't found: one bad frame (or a second of them at 4 a second, each
        // counted once) never hides it; three in a row over 300 ms do
        let ms0 = Duration::from_millis;
        assert!(!menu_gone(1, ms0(0)) && !menu_gone(1, ms0(900)), "one bad frame: no hide");
        assert!(!menu_gone(3, ms0(50)), "three frames in 50 ms of a 60-a-second stream: not yet");
        assert!(menu_gone(3, ms0(300)) && menu_gone(20, ms0(320)));
        // checks cut short keep the menu for two seconds, no longer
        assert!(unknown_stands(0, 5000) && unknown_stands(4000, 5500) && !unknown_stands(3000, 5000));
        // which translator a job goes to
        let ms = Duration::from_millis;
        assert!(to_side(true, true, None, true), "a menu's text: the second translator's, whatever it is doing");
        assert!(!to_side(true, false, None, false), "an offline translator: one worker, as before");
        assert!(!to_side(false, true, None, false) && !to_side(false, true, Some(ms(500)), false), "a spoken line: the first's");
        assert!(to_side(false, true, Some(ms(1500)), false), "the first held by a request that doesn't answer: the second takes the line");
        assert!(!to_side(false, true, Some(ms(1500)), true), "unless it is on a request itself");
        // a displayed line and a reading near it: one wrong reading among right ones never replaces it
        let (up, wrong) = ("Jason: We need to get out of here right now.", "Jason: We need to get cut of here night now.");
        assert!(near_reading(wrong, up) && !near_reading(up, up) && !near_reading("Jason: Where are you going?", up) && !near_reading("Go now!", "Go, go!"));
        let ms = Duration::from_millis;
        assert!(!near_swap_ok(false, false, ms(80), 1), "read once, 80 ms: what swapped the line before");
        assert!(!near_swap_ok(false, false, ms(400), 1) && !near_swap_ok(false, false, ms(200), 2));
        assert!(near_swap_ok(false, false, ms(300), 2), "held, and two of the last three readings");
        assert!(!near_swap_ok(false, true, ms(300), 2) && near_swap_ok(false, true, ms(300), 3), "the reading the memory knows is preferred");
        assert!(near_swap_ok(true, true, ms(0), 1), "a reading the memory knows goes up at once");
        // one reading that misses the phone (16 ms, 300 ms later) keeps its translation up; gone for a second, it goes
        assert!(phone_kept_through_a_miss(Duration::from_millis(16)) && phone_kept_through_a_miss(Duration::from_millis(300)) && !phone_kept_through_a_miss(Duration::from_millis(1000)));
        // a chat's messages go to the language models as a conversation
        let chat = [("note", "", "Messages encrypted"), ("msg", "Cal", "Where are you?"), ("me", "", "On my way"), ("msg", "Cal", "Ok")];
        let cx = chat_context("Cal", &chat).expect("a chat");
        assert!(cx.contains("with Cal") && cx.contains("Cal: Where are you?\nme: On my way\nCal: Ok") && !cx.contains("encrypted"), "{cx}");
        assert_eq!(chat_context("Cal", &chat[..2]), None, "one message: nothing round it");
        // a menu's row goes to the language models with the rows beside it
        let rows: Vec<String> = ["Brakes", "Engine", "Back", "", "Exit"].map(String::from).to_vec();
        let got = row_context("mods/Upgrades", &rows, "Back").expect("context");
        assert!(got.contains("Brakes | Engine | Exit") && got.contains("mods/Upgrades") && !got.contains("Back"), "{got}");
        assert_eq!(row_context("x", &["Back".to_string()], "Back"), None);
        // the three kinds of reading the report found kept for ever: none is kept
        assert!(half_read("I'm going to the"), "cut before its end");
        assert!(half_read("Jason: You need to get in the car. Lucia: Wait"), "two speakers' lines in one");
        assert!(!half_read("Jason: I'm going to the store.") && !half_read("Lucia: What are you waiting for?") && !half_read("Where to?"));
        assert!(!half_read("Note: this is it.") && !half_read("He said: no way, man."));
        {
            let dir = std::env::temp_dir().join(format!("vit-grown-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let memory = Arc::new(Mutex::new(memory::Memory::load(dir.clone(), "ar")));
            let ar = |t: &str| vec![(t.to_string(), None)];
            let t0 = Instant::now();
            memory.lock().unwrap().put("You know what I think", &ar("تعرف وش أفكر"), "claude");
            memory.lock().unwrap().put("Stay right here", &ar("خلك هنا"), "player");
            just_kept("You know what I think", false);
            just_kept("Stay right here", false);
            assert_eq!(forget_grown(&memory, "Something else entirely.", t0), 0);
            assert_eq!(forget_grown(&memory, "You know what I think about that, right?", t0 + Duration::from_millis(600)), 1, "replaced within a second by the longer line it began");
            assert!(!memory.lock().unwrap().knows("You know what I think"));
            assert_eq!(forget_grown(&memory, "Stay right here until I call you.", t0), 0, "the player's own line is never taken back");
            assert!(memory.lock().unwrap().knows("Stay right here"));
            // and it stays gone when the file is read again
            let again = memory::Memory::load(dir.clone(), "ar");
            assert!(!again.knows("You know what I think") && again.knows("Stay right here"));
            // a line kept long ago is a line of its own
            memory.lock().unwrap().put("I told you so", &ar("قلت لك"), "claude");
            just_kept("I told you so", false);
            assert_eq!(forget_grown(&memory, "I told you so many times.", Instant::now() + Duration::from_secs(3)), 0);
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(seen.grew_from("I'm going to the"));
        assert!(seen.grew_from("I'm going to the sto"));
        assert!(seen.grew_from("Jason: Wait, what"));
        // the whole line, another line, a one-word line ("No." before "No. Not again." is a line of its own)
        assert!(!seen.grew_from("I'm going to the store."));
        assert!(!seen.grew_from("I'm going home."));
        assert!(!seen.grew_from("No."));
        assert!(!seen.grew_from(""));
    }

    #[test]
    fn a_failed_missions_reason_read_a_letter_off_is_the_same_reason() {
        assert!(same_reason("The vehicle was destroyed.", "The vehicIe was destroyed."));
        assert!(same_reason("You were spotted by the guards.", "You were spotted by the guards"));
        assert!(!same_reason("The vehicle was destroyed.", "The vehicle was abandoned."));
        assert!(!same_reason("You lost 3 crates.", "You lost 5 crates."));
        assert!(!same_reason("", "You died.") && !same_reason("You died.", "You died."));
    }

    #[test]
    fn a_pages_text_that_keeps_failing_is_asked_three_times() {
        let mut fails = HashMap::new();
        assert!(!menu_gave_up(&mut fails, "Insurance"));
        assert!(!menu_gave_up(&mut fails, "Insurance"));
        assert!(!menu_gave_up(&mut fails, "Another"));
        assert!(menu_gave_up(&mut fails, "Insurance"));
        assert!(menu_gave_up(&mut fails, "Insurance"));
        // …and after the rest it starts over
        if let Some(e) = fails.get_mut("Insurance") {
            e.1 = Instant::now() - MENU_REST - Duration::from_secs(1);
        }
        assert!(!menu_gave_up(&mut fails, "Insurance"));
    }

    #[test]
    fn a_cards_text_read_a_letter_off_is_the_same_text() {
        let a = "There's a stash of pills somewhere in the Lost Vista trailer park.";
        assert!(same_text_read(a, "There's a stash of pills somewhere in the Lost Vista trailer parк."));
        assert!(same_text_read(a, "Theres a stash of pills somewhere in the Lost Vista trailer park"));
        assert!(same_text_read(a, "There's a stash of pills somewhere in the Lost Vista trailer parx."));
        // a letter that makes another word is another text
        assert!(!same_text_read(a, "There's a stash of pills somewhere in the Lost Vista trailer pork."));
        assert!(!same_text_read("Ride the bike to the safehouse.", "Hide the bike to the safehouse."));
        assert!(!same_text_read("Walk to the marker on the map.", "Talk to the marker on the map."));
        assert!(!same_text_read("Select a male character model", "Select a female character model"));
        assert!(!same_text_read("Set the max speed of the camera", "Set the min speed of the camera"));
        // another number, a turned sense, a short label, another sentence: not the same
        assert!(!same_text_read("Deliver the car within 3 minutes for a bonus.", "Deliver the car within 5 minutes for a bonus."));
        assert!(!same_text_read("You can't enter the garage with this car.", "You can enter the garage with this car."));
        assert!(!same_text_read("Bet $50", "Bet $500"));
        assert!(!same_text_read(a, "There's a crate of guns somewhere in the Lost Vista trailer park."));
        assert!(!same_text_read(a, a));
    }

    #[test]
    fn a_remembered_line_the_chosen_translator_would_do_better() {
        let with = |engine: &str, dialect: &str| Config { engine: engine.into(), dialect: dialect.into(), target_lang: "ar".into(), ..Config::default() };
        // made by a weaker translator: again (the offline model's under Apple's, Apple's under Claude's)
        assert!(stale_line(&with("apple", "msa"), "local", ""));
        assert!(stale_line(&with("claude", "msa"), "apple", ""));
        assert!(stale_line(&with("claude", "msa"), "deepl", ""));
        // by the same or a better one: kept (a paid line isn't thrown away for a free one)
        assert!(!stale_line(&with("apple", "msa"), "claude", "saudi"));
        assert!(!stale_line(&with("deepl", "msa"), "deepl", ""));
        assert!(!stale_line(&with("local", "saudi"), "local", ""));
        // a language model's in another dialect than the chosen one: again; one from before dialects were kept
        // may be in the chosen one: left
        assert!(stale_line(&with("claude", "saudi"), "claude", "msa"));
        assert!(!stale_line(&with("claude", "saudi"), "claude", ""));
        assert!(stale_line(&with("openai", "gulf"), "claude", "saudi"));
        assert!(!stale_line(&with("claude", "saudi"), "claude", "saudi"));
        assert!(!stale_line(&with("claude", "msa"), "openai", ""));
        // the phones' memory-only choice asks nothing
        assert!(!stale_line(&with("memory", "saudi"), "local", ""));
        // asked once a session for a line, a woman's line apart
        let n = || ANEW.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0.iter().filter(|a| a.en == "Stale line test, one of a kind.").count();
        ask_anew("Stale line test, one of a kind.", &[], &[], None, "ar");
        ask_anew("Stale line test, one of a kind.", &[], &[], None, "ar");
        assert_eq!(n(), 1);
        ask_anew("Stale line test, one of a kind.", &[], &[], Some("Lucia".into()), "ar");
        assert_eq!(n(), 2);
    }
}

#[cfg(test)]
mod english_icon_tests {
    use super::*;

    fn icon(n: &str) -> (String, Option<String>) {
        (String::new(), Some(format!("icon:{n}")))
    }

    #[test]
    fn the_english_keeps_its_icons() {
        let icons = vec!["1.1|data:image/png;base64,AAA".to_string(), "data:image/png;base64,BBB".to_string()];
        assert_eq!(
            english_segments("Press ⟦1⟧ to jump", &icons),
            vec![("Press ".to_string(), None), icon("1.1|data:image/png;base64,AAA"), (" to jump".to_string(), None)]
        );
        // at the start, at the end, side by side
        assert_eq!(english_segments("⟦2⟧ ⟦1⟧", &icons), vec![icon("data:image/png;base64,BBB"), (" ".to_string(), None), icon("1.1|data:image/png;base64,AAA")]);
        // a mark with no icon cut for it: the game pad, as in the text
        assert_eq!(english_segments("Hold ⟦3⟧", &icons), vec![("Hold 🎮".to_string(), None)]);
        // no marks: the line as it is
        assert_eq!(english_segments("Meet me at the docks.", &icons), vec![("Meet me at the docks.".to_string(), None)]);
        assert!(english_segments("", &icons).is_empty());
    }
}

/// Two readings of one reason on the mission-failed screen: alike but for a letter or two, with the same numbers
/// and nothing that turns the sense ("You died." is not "Jason died.": another word, not a misread letter).
fn same_reason(was: &str, now: &str) -> bool {
    !was.is_empty() && !now.is_empty() && was != now && was.len().abs_diff(now.len()) <= 3 && ocr::similar(was, now) && crate::memory::same_sense(was, now) && {
        let words = |t: &str| t.split_whitespace().count();
        words(was) == words(now)
    }
}

/// A page's text that failed again: true once it has failed `MENU_TRIES` times — asked no more for `MENU_REST`
/// (not for good: a key put right, the network back, and it is asked again).
const MENU_TRIES: u8 = 3;
const MENU_REST: Duration = Duration::from_secs(300);
fn menu_gave_up(fails: &mut HashMap<String, (u8, Instant)>, en: &str) -> bool {
    let now = Instant::now();
    let e = fails.entry(en.to_string()).or_insert((0, now));
    if e.0 >= MENU_TRIES && now.saturating_duration_since(e.1) >= MENU_REST {
        *e = (0, now);
    }
    *e = (e.0.saturating_add(1), now);
    e.0 >= MENU_TRIES
}

/// Two readings of the same text on a page: a sentence (not a short label: "Bet $50" isn't "Bet $500", "ON" isn't
/// "OFF") read alike but for a letter or its punctuation, with the same numbers and no word that turns its sense.
fn same_text_read(a: &str, b: &str) -> bool {
    // (cheap first: this is asked of every text on the page against every text asked before)
    let (na, nb) = (a.len(), b.len());
    if a == b || na < 16 || na.abs_diff(nb) > 4 {
        return false;
    }
    // (letters and digits only: "There's" and "Theres", a full stop read or not)
    let key = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>();
    let (ka, kb) = (key(a), key(b));
    let (x, y): (Vec<char>, Vec<char>) = (ka.chars().collect(), kb.chars().collect());
    if x.len() < 16 || x.len().abs_diff(y.len()) > 1 || !crate::memory::same_sense(a, b) {
        return false;
    }
    // (one letter apart at the most — a letter misread or lost — whatever `ocr::similar` allows a spoken line:
    // two cards a word apart, "a stash of pills" and "a crate of guns", are two texts)
    let mut row: Vec<usize> = (0..=y.len()).collect();
    for (i, cx) in x.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cy) in y.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(cx != cy)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    if row[y.len()] > 1 {
        return false;
    }
    // (and not when the letter makes another word of the language: "male" and "female" are caught by their
    // length, "Ride the bike" and "Hide the bike", "Walk to" and "Talk to", "max" and "min" by this — a misreading
    // makes a word that isn't one, "trailer parx")
    let (wa, wb): (Vec<&str>, Vec<&str>) = (ka.split(' ').filter(|w| !w.is_empty()).collect(), kb.split(' ').filter(|w| !w.is_empty()).collect());
    if wa.len() == wb.len() {
        if let Some((p, q)) = wa.iter().zip(&wb).find(|(p, q)| p != q) {
            if crate::english::is_word(p) && crate::english::is_word(q) {
                return false;
            }
        }
    }
    true
}

/// The fixed words of a game page that the script or the layout's words didn't translate: each from
/// the session's translations (`cache`, filled by MENU_TEXT jobs), else the translation memory and the ready
/// translations (`known`), else the translator (`ask` queues one). Until translated, tabs,
/// buttons and the name block keep the English, and no title is drawn. Returns true while any is
/// missing.
fn localize_screen(l: &mut screens::ScreenLayout, cache: &dyn Fn(&str) -> Option<String>, ask: &mut dyn FnMut(&str)) -> bool {
    // "MAP", "MONDAY 05:00": translated as ordinary words ("Map"), not shouted letters
    let words = |en: &str| -> String {
        if en.chars().any(|c| c.is_lowercase()) {
            return en.to_string();
        }
        en.split(' ')
            .map(|w| {
                let mut cs = w.chars();
                cs.next().map(|f| f.to_uppercase().chain(cs.flat_map(char::to_lowercase)).collect()).unwrap_or_default()
            })
            .collect::<Vec<String>>()
            .join(" ")
    };
    let mut missing = false;
    let mut get = |en: &str, missing: &mut bool| -> Option<String> {
        let key = words(en);
        // (the memory keeps the game's lines as read: the words first, then the English as it is)
        let hit = cache(&key).or_else(|| if key != en { cache(en) } else { None });
        if hit.is_none() {
            ask(&key);
            *missing = true;
        }
        hit
    };
    // (what the script, or the layout's words, already translated stays; the English until then)
    let untranslated = |ar: &str, en: &str| ar.is_empty() || ar == en;
    if !l.title_en.is_empty() && untranslated(&l.title_ar, &l.title_en) {
        l.title_ar = get(&l.title_en, &mut missing).unwrap_or_default();
    }
    for c in l.cards.iter_mut() {
        if c.title_fixed && c.title_ar.is_empty() {
            c.title_ar = c.title_en.clone();
        }
        if !c.title_fixed && !c.title_en.is_empty() && untranslated(&c.title_ar, &c.title_en) {
            c.title_ar = get(&c.title_en, &mut missing).unwrap_or_default();
        }
        if !c.text_en.is_empty() && untranslated(&c.text_ar, &c.text_en) {
            c.text_ar = get(&c.text_en, &mut missing).unwrap_or_default();
        }
        if !c.head_en.is_empty() && untranslated(&c.head_ar, &c.head_en) {
            c.head_ar = get(&c.head_en, &mut missing).unwrap_or_default();
        }
        for x in c.sub.iter_mut() {
            if !x.en.is_empty() && untranslated(&x.ar, &x.en) {
                x.ar = get(&x.en, &mut missing).unwrap_or_default();
            }
        }
        // (a value of numbers or money stays as it is: the script gives it back unchanged)
        for r in c.rows.iter_mut() {
            if !r.en.is_empty() && untranslated(&r.ar, &r.en) {
                r.ar = get(&r.en, &mut missing).unwrap_or_default();
            }
            if r.value_en.chars().filter(|ch| ch.is_alphabetic()).count() >= 2 && untranslated(&r.value_ar, &r.value_en) {
                r.value_ar = get(&r.value_en, &mut missing).unwrap_or_default();
            }
        }
    }
    for lb in l.labels.iter_mut() {
        if untranslated(&lb.ar, &lb.en) {
            lb.ar = get(&lb.en, &mut missing).unwrap_or_else(|| lb.en.clone());
        }
    }
    for b in l.buttons.iter_mut() {
        if untranslated(&b.ar, &b.en) {
            b.ar = get(&b.en, &mut missing).unwrap_or_else(|| b.en.clone());
        }
    }
    if let Some(p) = l.player.as_mut() {
        // line by line: what the script translated stays (a time or a number reads the same anyway)
        p.ar.resize(p.en.len(), String::new());
        for (a, e) in p.ar.iter_mut().zip(&p.en) {
            if untranslated(a, e) && e.chars().any(char::is_alphabetic) {
                *a = get(e, &mut missing).unwrap_or_else(|| e.clone());
            } else if a.is_empty() {
                *a = e.clone();
            }
        }
    }
    missing
}

/// A followed menu is taken down once it has gone unseen on three checks in a row and for this long: one bad
/// frame of the stream, or two, is not the menu closing.
const MENU_GRACE_MS: u64 = 300;
const MENU_GRACE_MISSES: u32 = 3;
static MENU_MISSES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Since when (ms, `ms_now`; 0: not) the followed menu's checks have been cut short, and for how long that
/// keeps the menu up.
static MENU_UNKNOWN_SINCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const MENU_UNKNOWN_MS: u64 = 2000;
pub fn unknown_stands(since_ms: u64, now_ms: u64) -> bool {
    since_ms == 0 || now_ms.saturating_sub(since_ms) < MENU_UNKNOWN_MS
}

pub fn menu_gone(misses: u32, missing_for: Duration) -> bool {
    misses >= MENU_GRACE_MISSES && missing_for >= Duration::from_millis(MENU_GRACE_MS)
}

/// The alongside page up now: its id, its `present` key when read, its layout, and when it was last read and
/// last missed (see `alongside_pages`).
struct Alongside {
    id: String,
    key: serde_json::Value,
    layout: screens::ScreenLayout,
    read_at: Instant,
    missed: Option<Instant>,
    /// read again once what it shows had been still a moment (see `alongside_pages`)
    settled: bool,
}
static ALONGSIDE: Mutex<Option<Alongside>> = Mutex::new(None);
/// When an alongside page was last read and found nothing (its icons there, its words not: read again later).
static ALONGSIDE_TRIED: Mutex<Option<(serde_json::Value, Instant)>> = Mutex::new(None);

/// The pages up alongside the others (`alongside: true`, the game's buttons bottom right): each frame their
/// `present` (pixels only), read when what it sees changes, at most a few times a second; gone a moment after
/// it stops seeing them. `hidden`: the page up now has its own (drawn with it). Sent as "buttons".
fn alongside_pages(ctx: &Context, c: &Config, pages: Option<&pagescript::Pages>, frame: &FrameData, ocr: &Ocr, hidden: bool, cache: &HashMap<String, String>, ask: &mut dyn FnMut(&str)) {
    let ids: Vec<String> = pages.map(|p| p.list.iter().filter(|i| i.alongside && p.page_on(&c.profile_opts, i)).map(|i| i.id.clone()).collect()).unwrap_or_default();
    let mut up = ALONGSIDE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let send = |l: Option<&screens::ScreenLayout>| {
        let v = l.and_then(|l| serde_json::to_value(l).ok());
        *ctx.live.buttons.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = v.clone();
        ctx.live.buttons_active.store(v.is_some(), std::sync::atomic::Ordering::Relaxed);
        ctx.sink.emit("buttons", v.unwrap_or(serde_json::Value::Null));
    };
    let (Some(p), false) = (pages, ids.is_empty()) else {
        if up.take().is_some() {
            send(None);
        }
        return;
    };
    let memory = ctx.memory.clone();
    let known = move |en: &str| -> Option<String> {
        memory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(en, &[], &[])
            .map(|(segs, _)| segs.iter().map(|s| s.0.as_str()).collect::<String>())
            .filter(|ar| !ar.trim().is_empty() && translate::keeps_terms(en, ar))
    };
    // what's there now (the page up first: its key is what it's read again by)
    let order: Vec<&String> = up.as_ref().and_then(|u| ids.iter().find(|i| **i == u.id)).into_iter().chain(ids.iter().filter(|i| up.as_ref().is_none_or(|u| u.id != **i))).collect();
    let seen = order.iter().find_map(|id| p.present(id, frame, ocr).map(|k| ((*id).clone(), k)));
    let now = Instant::now();
    match seen {
        None => {
            // (gone for a moment — a frame the icons blur in — stays up; gone for a third of a second, goes)
            if let Some(u) = up.as_mut() {
                let since = *u.missed.get_or_insert(now);
                if now.duration_since(since) >= Duration::from_millis(350) {
                    *up = None;
                    send(None);
                }
            }
        }
        Some((id, key)) => {
            let same = up.as_ref().is_some_and(|u| u.id == id && u.key == key);
            if same {
                let u = up.as_mut().expect("checked");
                u.missed = None;
                // Read once more when it has been the same a moment: a change is read at once, often mid-animation
                // (switching a menu's tab: the buttons fading from white to grey, a word read beside the wrong icon),
                // and a reading taken then stayed until the next change.
                if !u.settled && now.duration_since(u.read_at) >= Duration::from_millis(700) {
                    u.settled = true;
                    if let Some(mut l) = p.read(&id, frame, ocr, &key) {
                        localize_screen(&mut l, &|en: &str| cache.get(en).cloned().or_else(|| known(en)), ask);
                        if l != u.layout {
                            u.layout = l;
                            if !hidden {
                                send(Some(&u.layout));
                            }
                        }
                    }
                }
                // (words translated since: shown now)
                let waiting = u.layout.buttons.iter().any(|b| b.ar.is_empty() || b.ar == b.en);
                if waiting {
                    let mut l = u.layout.clone();
                    localize_screen(&mut l, &|en: &str| cache.get(en).cloned().or_else(|| known(en)), ask);
                    if l != u.layout {
                        u.layout = l;
                        if !hidden {
                            send(Some(&u.layout));
                        }
                    }
                }
            } else {
                // something else there: read again (not more than every 300 ms; a reading that found nothing, again
                // in a second and a half)
                let recent = up.as_ref().is_some_and(|u| now.duration_since(u.read_at) < Duration::from_millis(300));
                let tried = ALONGSIDE_TRIED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().is_some_and(|(k, at)| *k == key && now.duration_since(*at) < Duration::from_millis(1500));
                if !recent && !tried {
                    match p.read(&id, frame, ocr, &key) {
                        Some(mut l) => {
                            localize_screen(&mut l, &|en: &str| cache.get(en).cloned().or_else(|| known(en)), ask);
                            if std::env::var_os("VI_TRANSLATOR_DEBUG").is_some() {
                                eprintln!("[page] alongside {id}: {:?}", l.buttons.iter().map(|b| (&b.en, &b.ar)).collect::<Vec<_>>());
                            }
                            *up = Some(Alongside { id, key, layout: l, read_at: now, missed: None, settled: false });
                        }
                        None => {
                            *ALONGSIDE_TRIED.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((key, now));
                            if up.take().is_some() {
                                send(None);
                            }
                            return;
                        }
                    }
                }
            }
        }
    }
    // shown, unless the page up has its own
    let shown = ctx.live.buttons_active.load(std::sync::atomic::Ordering::Relaxed);
    match up.as_ref() {
        Some(u) if !hidden => {
            if !shown || ctx.live.buttons.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() != serde_json::to_value(&u.layout).ok().as_ref() {
                send(Some(&u.layout));
            }
        }
        _ if shown => send(None),
        _ => {}
    }
}

/// Take the profile page down right away (the game's own page is gone).
fn hide_screen(sink: &dyn Sink, shared: &Live, latest: &Mutex<HashMap<String, u64>>, screen: &mut Option<screens::ScreenLayout>) {
    *screen = None;
    // (what was noted of the page's patches and of its cut checks goes with it: the next page starts afresh)
    screens::forget_patches();
    MENU_UNKNOWN_SINCE.store(0, std::sync::atomic::Ordering::Relaxed);
    // its reason may still be with the translator: translate_loop drops it when it comes
    latest.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(SCREEN_REASON);
    shared.screen_active.store(false, std::sync::atomic::Ordering::Relaxed);
    shared.screen_beside.store(false, std::sync::atomic::Ordering::Relaxed);
    *shared.screen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    shared.screen_private.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
    *shared.screen_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = serde_json::json!([]);
    sink.emit("screen", serde_json::Value::Null);
    crate::screens::steady_reset();
}

/// Shortest time a line may be missed before it counts as gone (ms). A subtitle drops out of a reading
/// now and then (bright ground behind it, the text fading, a frame the stream dropped); ended after
/// 100 ms, it came back as a new line that had to settle again, and a short subtitle could be gone
/// before its translation, which the memory had, was shown.
pub(crate) const DROPOUT_FLOOR_MS: u64 = 250;

/// When an area's English counts as gone: lines that stack up after the dropout floor at least; an
/// instruction stays up and is read over every kind of ground: 350 ms at least.
pub(crate) fn clear_ms_for(stacks: bool, clear_after_ms: u64) -> u64 {
    if stacks { clear_after_ms.max(DROPOUT_FLOOR_MS) } else { clear_after_ms.max(350) }
}

#[cfg(test)]
mod english_color_tests {
    #[test]
    fn a_short_dropout_never_ends_a_line() {
        // the old default, 100 ms: a subtitle missed for a moment stays up
        assert_eq!(super::clear_ms_for(true, 100), super::DROPOUT_FLOOR_MS);
        assert_eq!(super::clear_ms_for(true, 300), 300);
        assert_eq!(super::clear_ms_for(false, 100), 350);
        assert_eq!(super::clear_ms_for(false, 900), 900);
    }

    use super::*;

    #[test]
    fn the_games_coloured_words_are_coloured_in_the_english() {
        let segs = with_phrase_colors(english_segments("Restore the engine", &[]), &[("engine".into(), "#ff86bf".into())]);
        assert_eq!(segs, vec![("Restore the ".to_string(), None), ("engine".to_string(), Some("#ff86bf".to_string()))]);
    }

    #[test]
    fn icons_stay_and_a_phrase_not_found_is_skipped() {
        let icons = vec!["data:x".to_string()];
        let segs = with_phrase_colors(english_segments("Press ⟦1⟧ to follow Nate", &icons), &[("Nate".into(), "#ff86bf".into()), ("Lucia".into(), "#ff86bf".into())]);
        assert_eq!(segs, vec![("Press ".to_string(), None), (String::new(), Some("icon:data:x".to_string())), (" to follow ".to_string(), None), ("Nate".to_string(), Some("#ff86bf".to_string()))]);
    }
}

#[cfg(test)]
mod phone_hold_tests {
    use super::*;

    #[test]
    fn the_phone_stays_up_three_readings() {
        // a fast read rate: at least 0.9 s; lowered under load: three readings; never more than 2.5 s
        assert_eq!(phone_hold(100), Duration::from_millis(900));
        assert_eq!(phone_hold(500), Duration::from_millis(1500));
        assert_eq!(phone_hold(2000), Duration::from_millis(2500));
    }

    #[test]
    fn a_chat_without_its_header_is_the_same_chat_by_its_messages() {
        let p = |en: &str, title: bool| crate::phone::Piece { rect: (0, 0, 10, 10), en: en.into(), title, name: None, look: Default::default(), split: None, avatar: None, preview: None, badge: None, emoji: Vec::new(), bubble: None };
        let shown = chat_words(&[p("Cal", true), p("Where are you?", false), p("On my way", false)]);
        // (the header is no message)
        assert_eq!(shown, vec!["whereareyou".to_string(), "onmyway".to_string()]);
        // the same messages, the header missed: the same chat
        assert!(same_chat(&shown, &chat_words(&[p("Where are you?", false)])));
        // a message read a little shorter (cut by the screen's edge): still it
        assert!(same_chat(&shown, &chat_words(&[p("Where are yo", false)])));
        // another app's text: not the chat
        assert!(!same_chat(&shown, &chat_words(&[p("Camera", false), p("Selfie mode", false)])));
    }

    #[test]
    fn a_missed_message_stays_as_long_as_it_is_told() {
        let t = Instant::now();
        let p = crate::phone::Piece { rect: (824, 738, 205, 48), en: "On my way".into(), title: false, name: None, look: Default::default(), split: None, avatar: None, preview: None, badge: None, emoji: Vec::new(), bubble: None };
        let screen = (690, 480, 402, 420);
        let mut seen = Vec::new();
        crate::phone::steady_for(&mut seen, vec![p], screen, t, Duration::from_millis(1500));
        // missed by readings 1.2 s long: still there
        assert_eq!(crate::phone::steady_for(&mut seen, vec![], screen, t + Duration::from_millis(1200), Duration::from_millis(1500)).len(), 1);
        // gone after its time
        assert!(crate::phone::steady_for(&mut seen, vec![], screen, t + Duration::from_millis(1600), Duration::from_millis(1500)).is_empty());
    }

    #[test]
    fn a_picture_is_sent_as_first_cut() {
        *PHONE_PNG.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        let a = phone_png("av|Cal|x".into(), || Some(vec![1, 2, 3]));
        // cut again, a byte different: the first one
        let b = phone_png("av|Cal|x".into(), || Some(vec![1, 2, 4]));
        assert_eq!(a, b);
        assert_eq!(r3(0.123456), 0.123);
    }
}

#[cfg(test)]
mod learn_tests {
    use super::*;

    #[test]
    fn an_unchanged_area_is_the_same_picture_and_a_new_word_isnt() {
        let (w, h) = (480u32, 60u32);
        let mut rgba = vec![30u8; (w * h * 4) as usize];
        let crop = |rgba: &Vec<u8>| Crop { w, h, rgba: rgba.clone() };
        let a = crop_sig(&crop(&rgba));
        // a word's worth of bright letters drawn in
        for y in 20..40 {
            for x in 200..260 {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 3].copy_from_slice(&[240, 240, 240]);
            }
        }
        let b = crop_sig(&crop(&rgba));
        assert!(same_picture(&a, &a));
        assert!(!same_picture(&a, &b));
        // video noise of a level or so everywhere: still the same
        let noisy: Vec<u8> = b.iter().enumerate().map(|(i, v)| v.saturating_add((i % 3 == 0) as u8)).collect();
        assert!(same_picture(&b, &noisy));
    }

    #[test]
    fn a_new_mission_line_is_taken_once_it_holds_and_reads_as_english() {
        let held = Duration::from_millis(450);
        assert!(learn_ok("Follow the truck to the docks.", 3, held));
        assert!(learn_ok("Press ⟦1⟧ to sprint.", 4, held));
        // over a still picture the reader runs once: the line is taken once it has held, within half a second
        let still = Duration::from_millis(410);
        assert!(!learn_ok("Follow the truck to the docks.", 1, still), "one reading alone is not enough");
        assert!(learn_ok("Follow the truck to the docks.", reads_counted(1, false, still), still));
        assert_eq!(reads_counted(1, false, Duration::from_millis(200)), 1, "not before it has held");
        assert_eq!(reads_counted(1, true, still), 1, "a changing picture is counted by its readings");
        assert!(!learn_ok("Drive tofthe pr.iSoi7", reads_counted(1, false, still), still), "junk stays out however still");
        // not yet: too few reads, or not long enough
        assert!(!learn_ok("Follow the truck to the docks.", 2, held));
        assert!(!learn_ok("Follow the truck to the docks.", 5, Duration::from_millis(200)));
        // misreadings over bright ground, signs in capitals, a lone word
        assert!(!learn_ok("Drive tofthe pr.iSoi7", 5, held));
        assert!(!learn_ok("Getin a vehigle", 5, held));
        assert!(!learn_ok("BOAT STORAGE CALL TODAY", 5, held));
        assert!(!learn_ok("Aim", 5, held));
        // a line cut short by glare: never taken
        assert!(!learn_ok("Drive to the", 5, held));
        assert!(!learn_ok("Follow the truck to", 5, held));
        assert!(!learn_ok("Go home", 5, held));
        assert!(learn_ok("Go home.", 5, held));
    }
}

#[cfg(test)]
mod localize_screen_tests {
    use super::*;

    #[test]
    fn the_maps_box_takes_known_translations_before_the_translator() {
        let mut l = screens::ScreenLayout {
            cards: vec![screens::Card {
                twin: true,
                head_en: "DUNK'S ROBBERY TIPS".into(),
                title_en: "LOST VISTA".into(),
                text_en: "There's a stash of pills somewhere.".into(),
                sub: vec![screens::CardLine { en: "Come back at night".into(), ..Default::default() }],
                rows: vec![
                    screens::CardRow { en: "SECURITY".into(), ar: "الحراسة".into(), value_en: "LOW".into(), ..Default::default() },
                    screens::CardRow { en: "TAKE VALUE".into(), value_en: "$1,000 - $10,000".into(), value_ar: "$1,000 - $10,000".into(), ..Default::default() },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        // this session's translations first, then the memory (the ready translations), the rest asked for
        let cache: HashMap<String, String> = [("Lost Vista".to_string(), "لوست فيستا".to_string())].into();
        let known = |en: &str| -> Option<String> {
            match en {
                "There's a stash of pills somewhere." => Some("هناك مخبأ حبوب في مكان ما.".into()),
                "Low" => Some("منخفض".into()),
                _ => None,
            }
        };
        let mut asked = Vec::new();
        let missing = localize_screen(&mut l, &|k: &str| cache.get(k).cloned().or_else(|| known(k)), &mut |en: &str| asked.push(en.to_string()));
        let c = &l.cards[0];
        assert_eq!(c.title_ar, "لوست فيستا");
        assert_eq!(c.text_ar, "هناك مخبأ حبوب في مكان ما.");
        assert_eq!(c.rows[0].ar, "الحراسة", "the script's own word stays");
        assert_eq!(c.rows[0].value_ar, "منخفض");
        assert_eq!(c.rows[1].value_ar, "$1,000 - $10,000", "money isn't sent");
        assert!(missing);
        assert_eq!(asked, ["Dunk's Robbery Tips", "Come back at night", "Take Value"]);
        // a place's name, fixed by the script: kept as it is, never asked for
        let mut l = screens::ScreenLayout { cards: vec![screens::Card { twin: true, title_en: "GAME HORDE".into(), title_ar: "GAME HORDE".into(), title_fixed: true, ..Default::default() }], ..Default::default() };
        let mut asked = Vec::new();
        localize_screen(&mut l, &|k: &str| cache.get(k).cloned().or_else(|| known(k)), &mut |en: &str| asked.push(en.to_string()));
        assert_eq!(l.cards[0].title_ar, "GAME HORDE");
        assert!(asked.is_empty());
    }
}

#[cfg(test)]
mod line_slot_tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    const A: &str = "Lucia: Get in the car, now.";
    const B: &str = "Jason: Okay, okay, I'm coming.";
    const C: &str = "Lucia: Drive to the motel.";

    #[test]
    fn a_line_alone_is_at_the_bottom() {
        let mut k = LineSlots::default();
        let (slots, run) = k.assign(&lines(&[A]), Instant::now());
        assert_eq!((slots, run), (vec![0], 1));
    }

    #[test]
    fn a_line_added_below_goes_on_top_and_the_first_stays() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A]), t);
        // B comes under A in the game (A slides up): A keeps slot 0, B's translation above it
        let (slots, run) = k.assign(&lines(&[A, B]), t + ms(2000));
        assert_eq!((slots, run), (vec![0, 1], 1));
        // and the next one above those
        assert_eq!(k.assign(&lines(&[A, B, C]), t + ms(4000)).0, vec![0, 1, 2]);
    }

    #[test]
    fn the_first_gone_leaves_the_next_where_it_is() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A]), t);
        k.assign(&lines(&[A, B]), t + ms(2000));
        // A leaves the top: B stays in slot 1, slot 0 empty under it
        assert_eq!(k.assign(&lines(&[B]), t + ms(4000)), (vec![1], 1));
        // long after, still there; a new line goes on top of it
        assert_eq!(k.assign(&lines(&[B]), t + ms(9000)), (vec![1], 1));
        assert_eq!(k.assign(&lines(&[B, C]), t + ms(9500)), (vec![1, 2], 1));
        // B gone too: C where it was
        assert_eq!(k.assign(&lines(&[C]), t + ms(11000)), (vec![2], 1));
    }

    #[test]
    fn a_line_missed_for_a_moment_comes_back_to_its_place() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A, B]), t);
        // A read badly, then not at all for a frame, then again: always slot 0, B always slot 1
        assert_eq!(k.assign(&lines(&["Lucia: Get in the car. now", B]), t + ms(100)).0, vec![0, 1]);
        assert_eq!(k.assign(&lines(&[B]), t + ms(200)).0, vec![1]);
        assert_eq!(k.assign(&lines(&[A, "Jason: 0kay, okay, I'm comimg."]), t + ms(400)), (vec![0, 1], 1));
        // the top line missed for a moment: a new line doesn't take its place, and it comes back to it
        assert_eq!(k.assign(&lines(&[A]), t + ms(500)).0, vec![0]);
        assert_eq!(k.assign(&lines(&[A, C]), t + ms(600)).0, vec![0, 2]);
        assert_eq!(k.assign(&lines(&[A, B, C]), t + ms(700)).0, vec![0, 1, 2]);
    }

    #[test]
    fn a_line_gone_for_good_frees_its_place_on_top() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A, B]), t);
        k.assign(&lines(&[A]), t + ms(100));
        // B gone longer than a misreading: the next line takes the place above A again
        k.assign(&lines(&[A]), t + ms(2000));
        assert_eq!(k.assign(&lines(&[A, C]), t + ms(2100)).0, vec![0, 1]);
    }

    #[test]
    fn a_block_of_new_lines_starts_again_at_the_bottom() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A]), t);
        k.assign(&lines(&[A, B]), t + ms(1000));
        // the next line replaced them all (or the area was cleared): from slot 0, a new run
        assert_eq!(k.assign(&lines(&[C]), t + ms(2000)), (vec![0], 2));
        k.clear();
        assert_eq!(k.assign(&lines(&[A]), t + ms(5000)).0, vec![0]);
    }

    #[test]
    fn a_line_joined_by_the_next_keeps_its_place() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        k.assign(&lines(&[A]), t);
        // (the same speaker going on: one part, read as A and more)
        assert_eq!(k.assign(&lines(&["Lucia: Get in the car, now. Hurry up!"]), t + ms(1500)), (vec![0], 1));
    }

    #[test]
    fn a_translation_in_parts_has_a_slot_for_each() {
        let t = Instant::now();
        let mut k = LineSlots::default();
        let ev = |en: Segments, ar: Segments| TranslationEvent {
            area: "subtitles".into(), en: String::new(), en_segments: en, segments: ar, stats: String::new(), error: None,
            line_h: 0.0, text_box: None, game_box: None, cached: false, at: 0, slots: Vec::new(), slot_run: 0, place: None,
        };
        let s = |t: &str| (t.to_string(), None);
        let one = ev(vec![s(A)], vec![s("اركبي السيارة")]);
        assert_eq!(slots_for(&mut k, &TranslationEvent { en: A.into(), ..one }, t).0, vec![0]);
        let two = ev(vec![s(A), s("\n"), s(B)], vec![s("اركبي السيارة"), s("\n"), ("حسنًا".into(), Some("dim".into()))]);
        assert_eq!(slots_for(&mut k, &two, t + ms(1000)).0, vec![0, 1]);
        // (parts that don't pair up: one slot for all of it)
        let odd = ev(vec![s(A), s("\n"), s(B)], vec![s("اركبي السيارة حسنًا")]);
        assert_eq!(slots_for(&mut k, &TranslationEvent { en: format!("{A} {B}"), ..odd }, t + ms(2000)).0.len(), 1);
    }
}

#[cfg(test)]
mod dropped_word_tests {
    use super::*;

    #[test]
    fn a_reading_with_a_word_missing_is_the_same_line() {
        assert!(words_dropped("Boobie: yo!", "Boobie: 'Ey, yo!"));
        assert!(words_dropped("Boobie: yo!", "Boobie: Ey yo!"));
        assert!(words_dropped("Jason: I ain't finished.", "Jason: Boobie, I ain't finished."));
        // another speaker, a word that isn't in the line, or too little of it: not the same
        assert!(!words_dropped("Mike: yo!", "Boobie: Ey yo!"));
        assert!(!words_dropped("Boobie: no!", "Boobie: Ey yo!"));
        assert!(!words_dropped("Jason: No.", "Jason: I said no to that, man."));
        assert!(!words_dropped("Boobie: Ey yo!", "Boobie: Ey yo!"));
    }
}

#[cfg(test)]
mod phone_page_tests {
    use super::*;
    use crate::phone_read::Item;

    /// A phone's reading for the overlay: a message the memory knows comes from it, with no translator asked;
    /// one that can't be translated (a translator with no server set) stays in English, in its place; an
    /// attachment's name stays as the game writes it; a label and the chat's title aren't shown.
    #[test]
    fn a_phone_s_messages_are_translated_the_memory_first() {
        let tmp = std::env::temp_dir().join(format!("vi-phone-page-{}", std::process::id()));
        let memory = Arc::new(Mutex::new(memory::Memory::load(tmp.clone(), "ar")));
        memory.lock().unwrap_or_else(std::sync::PoisonError::into_inner).put("Thanks man.", &vec![("شكرًا يا رجل.".to_string(), None)], "reviewed");
        let mut c = Config::default();
        c.engine = "libre".into();
        let item = |k: &'static str, from: &str, en: &str| Item { k, from: from.into(), color: if from.is_empty() { String::new() } else { "#5c8259".into() }, en: en.into(), emojis: Vec::new(), top: 0.0, left: 0.0 };
        let items = vec![item("label", "", "???"), item("msg", "Jason", "Thanks man."), item("me", "", "All good here."), item("card", "", "Buckskin Swamp")];
        let v = phone_page(&c, &memory, tmp.clone(), "Moses Watkins, Jason, L…".into(), items).unwrap();
        let got: Vec<(&str, &str)> = v["items"].as_array().unwrap().iter().map(|i| (i["k"].as_str().unwrap(), i["text"].as_str().unwrap())).collect();
        assert_eq!(got, [("msg", "شكرًا يا رجل."), ("me", "All good here."), ("card", "Buckskin Swamp")]);
        assert_eq!(v["items"][0]["color"], "#5c8259");
        assert_ne!(v["items"][0]["from"], "Jason", "the sender's name in the language's letters");
        assert_eq!(v["title"], "", "no chat title: the bubbles only");
        // (nothing translated at all: why, not a screen of English)
        assert!(phone_page(&c, &memory, tmp.clone(), String::new(), vec![item("msg", "", "All good here.")]).is_err());
        let _ = std::fs::remove_dir_all(tmp);
    }
}

/// A word drawn light on dark (a subtitle on the game's box), not dark on light (a phone's screen): the light pixels
/// a minority in its box — its mean brighter than its median, the box's ground.
fn light_on_dark(cr: &Crop, r: (u32, u32, u32, u32)) -> bool {
    let (x0, y0) = (r.0.min(cr.w), r.1.min(cr.h));
    let (x1, y1) = ((r.0 + r.2).min(cr.w), (r.1 + r.3).min(cr.h));
    let mut lum: Vec<u32> = Vec::new();
    for y in (y0..y1).step_by(2) {
        for x in (x0..x1).step_by(2) {
            let i = ((y * cr.w + x) * 4) as usize;
            let (a, b, c) = (cr.rgba[i] as u32, cr.rgba[i + 1] as u32, cr.rgba[i + 2] as u32);
            lum.push((a * 299 + b * 587 + c * 114) / 1000);
        }
    }
    if lum.len() < 8 {
        return true;
    }
    let mean = lum.iter().sum::<u32>() as f64 / lum.len() as f64;
    lum.sort_unstable();
    let median = lum[lum.len() / 2] as f64;
    mean > median + 4.0
}

/// Each area's last reading by the accurate reader: the picture's fingerprint then, its words, and when.
static LAST_READ: Mutex<Option<HashMap<String, (Vec<u8>, Vec<ocr::Word>, bool, Instant)>>> = Mutex::new(None);

/// The area's picture, coarsely: the mean light of each of 64 × 8 cells (a line of text changed, its cells change).
fn read_print(rgba: &[u8], fw: u32, fh: u32, a: &crate::config::Area) -> Vec<u8> {
    let (cols, rows) = (64u32, 8u32);
    let x0 = (a.x.clamp(0.0, 1.0) * fw as f64) as u32;
    let y0 = (a.y.clamp(0.0, 1.0) * fh as f64) as u32;
    let w = ((a.w * fw as f64) as u32).min(fw.saturating_sub(x0)).max(cols);
    let h = ((a.h * fh as f64) as u32).min(fh.saturating_sub(y0)).max(rows);
    let mut out = Vec::with_capacity((cols * rows) as usize);
    for j in 0..rows {
        for i in 0..cols {
            let (cx0, cx1) = (x0 + i * w / cols, x0 + (i + 1) * w / cols);
            let (cy0, cy1) = (y0 + j * h / rows, y0 + (j + 1) * h / rows);
            let (mut sum, mut n) = (0u32, 0u32);
            for y in (cy0..cy1.min(fh)).step_by(2) {
                for x in (cx0..cx1.min(fw)).step_by(2) {
                    let k = ((y * fw + x) * 4) as usize;
                    sum += (rgba[k] as u32 * 3 + rgba[k + 1] as u32 * 6 + rgba[k + 2] as u32) / 10;
                    n += 1;
                }
            }
            out.push((sum / n.max(1)) as u8);
        }
    }
    out
}

/// The area's words from its last reading, while its picture is still the same (and that reading under two seconds
/// old: read anew now and then all the same).
fn same_read(id: &str, rgba: &[u8], fw: u32, fh: u32, a: &crate::config::Area) -> Option<(Vec<ocr::Word>, bool)> {
    let last = LAST_READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (print, words, sure, at) = last.as_ref()?.get(id)?;
    if at.elapsed() > Duration::from_secs(2) {
        return None;
    }
    let now = read_print(rgba, fw, fh, a);
    if now.len() != print.len() {
        return None;
    }
    let (sum, most) = now.iter().zip(print).fold((0u32, 0u8), |(s, m), (x, y)| (s + x.abs_diff(*y) as u32, m.max(x.abs_diff(*y))));
    (sum as f64 / now.len() as f64 <= 2.0 && most <= 18).then(|| (words.clone(), *sure))
}

fn keep_read(id: &str, rgba: &[u8], fw: u32, fh: u32, a: &crate::config::Area, words: &[ocr::Word], sure: bool) {
    let print = read_print(rgba, fw, fh, a);
    LAST_READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(HashMap::new).insert(id.to_string(), (print, words.to_vec(), sure, Instant::now()));
}

/// A line's lone letter at its start or end, next to a word of two letters or more: a frame's edge read as a letter
/// ("m Cut the power"), not "a" or "I" (a word of their own).
fn drop_frame_letters(mut words: Vec<ocr::Word>) -> Vec<ocr::Word> {
    let lone = |w: &ocr::Word| {
        let t = w.text.trim();
        t.chars().count() == 1 && t.chars().all(|c| c.is_alphabetic()) && t != "a" && t != "A" && t != "I"
    };
    let lines: std::collections::BTreeSet<u32> = words.iter().map(|w| w.line).collect();
    for l in lines {
        let mut idx: Vec<usize> = (0..words.len()).filter(|&i| words[i].line == l).collect();
        if idx.len() < 2 {
            continue;
        }
        idx.sort_by_key(|&i| words[i].rect.0);
        let (first, last) = (idx[0], idx[idx.len() - 1]);
        let mut gone = Vec::new();
        if lone(&words[first]) && words[idx[1]].text.chars().count() >= 2 {
            gone.push(first);
        }
        if lone(&words[last]) && words[idx[idx.len() - 2]].text.chars().count() >= 2 {
            gone.push(last);
        }
        gone.sort_unstable();
        for i in gone.into_iter().rev() {
            words.remove(i);
        }
    }
    words
}

