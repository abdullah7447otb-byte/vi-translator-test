//! Barqawi's acceptance checks on the text functions (the 2.0 plan's accuracy items) and a fuzz of them: thousands
//! of hostile inputs — empty, one letter, mixed scripts, emoji, cut marks, very long — through every function that
//! takes text the game or a translator made, none of which may panic. Before 1.7.2 a slice on a letter's middle
//! in two of them stopped the reading for seconds at a time.

use vi_translator_core::{config::Config, glossary, memory, ocr, speaker};

/// A small generator with a fixed seed: the same inputs every run.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[(self.next() % of.len() as u64) as usize]
    }
}

const BITS: &[&str] = &[
    "", " ", "a", "I", "No.", "Go!", "Jason:", "Lucia", "Dre’Quan:", "Bae–Luxe", "Guard 2:", "Cal,", "wait", "can't", "can", "$5,000", "$9,000", "3", "5", "minutes", "left", "right", "lock", "unlock",
    "⟦1⟧", "⟦", "⟧", "[1]", "{0}", "🎮", "👍🏽", "é", "ß", "ي", "مرحبا", "日本", "\u{200f}", "\u{0301}", "…", "'", "’", "\"", "-", "—", ":", ".", ",", "?", "!", "\n", "\t", "%", "\\", "/",
    "ORCA", "GTA$500", "Vice City", "Safe", "Safe.", "the", "THE", "you", "wouldn't", "I'm", "it's", "S1.000", "l", "0", "O", "Tip:", "In Spanish:", "[door slams]", "(laughs)", "♪",
];

fn hostile(r: &mut Rng) -> String {
    let n = (r.next() % 14) as usize;
    let glue = ["", " ", " ", " "][(r.next() % 4) as usize];
    let mut s: String = (0..n).map(|_| r.pick(BITS)).collect::<Vec<_>>().join(glue);
    if r.next() % 40 == 0 {
        s = s.repeat(60);
    }
    s
}

#[test]
fn no_text_function_panics_on_hostile_text() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let dir = std::env::temp_dir().join(format!("barqawi-fuzz-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut mem = memory::Memory::load(dir.clone(), "ar");
    for i in 0..6000 {
        let (a, b) = (hostile(&mut r), hostile(&mut r));
        let phrases = vec![(hostile(&mut r), "#ffcc00".to_string())];
        // speakers, cues, language tags
        let _ = speaker::split(&a, &phrases);
        let _ = speaker::plain_name(&a);
        let _ = speaker::without_name(&a);
        let _ = speaker::sentence_of(&a);
        let _ = speaker::take_cues(&a);
        let _ = speaker::language_tag(&a);
        let _ = speaker::transliterate(&a);
        let _ = speaker::name_in("ar", &a, None);
        let _ = speaker::gender(&a);
        let _ = speaker::is_known(&a);
        // the glossary
        let _ = glossary::whole_line("", &a);
        let (protected, names) = glossary::protect(&b, &a, i % 3);
        let _ = (protected, names);
        let _ = glossary::names_in(&b, &a);
        let _ = glossary::tidy(&a, &b);
        let _ = glossary::parse_player(&a);
        // the reading's text
        let _ = ocr::similar(&a, &b);
        let _ = ocr::short_utterance(&a);
        let _ = ocr::drop_icon_misreads(&a);
        // the memory: same sense, keys, put and get with icons and colours
        let _ = memory::same_sense(&a, &b);
        let _ = memory::key_of(&a);
        let segs = vec![(b.clone(), None), (hostile(&mut r), Some("#ff0000".to_string()))];
        mem.put_as(&a, &segs, ["local", "claude", "player", "apple"][i % 4], ["", "saudi"][i % 2], i % 5 == 0);
        let _ = mem.get(&a, &[b.clone()], &phrases);
        let _ = mem.get_fem(&a, &[], &phrases);
        let _ = mem.made(&a, i % 2 == 0);
        let _ = mem.knows(&b);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn settings_files_broken_or_old_are_read_without_a_panic() {
    let mut r = Rng(0xD1B5_4A32_D192_ED03);
    let good = serde_json::to_value(Config::default()).expect("the default settings as JSON");
    let keys: Vec<String> = good.as_object().expect("an object").keys().cloned().collect();
    for i in 0..1500 {
        let mut v = good.clone();
        let o = v.as_object_mut().expect("an object");
        // a few fields gone, of the wrong kind, or out of range; versions from long ago
        for _ in 0..(r.next() % 6) {
            let k = &keys[(r.next() % keys.len() as u64) as usize];
            match r.next() % 6 {
                0 => {
                    o.remove(k);
                }
                1 => {
                    o.insert(k.clone(), serde_json::json!(null));
                }
                2 => {
                    o.insert(k.clone(), serde_json::json!(-1e12));
                }
                3 => {
                    o.insert(k.clone(), serde_json::json!(hostile(&mut r)));
                }
                4 => {
                    o.insert(k.clone(), serde_json::json!([]));
                }
                _ => {
                    o.insert(k.clone(), serde_json::json!({}));
                }
            }
        }
        o.insert("defaults_version".into(), serde_json::json!(r.next() % 12));
        o.insert("barqawi_version".into(), serde_json::json!(r.next() % 4));
        // read as the app reads a file: refused whole, or taken and brought to today's shape — never a panic
        if let Ok(mut c) = serde_json::from_value::<Config>(v) {
            c.move_to_new_defaults();
            c.normalize();
            assert!(c.barqawi_version >= 2 || c.phone, "file {i} left at an old Barqawi step");
            let _ = serde_json::to_string(&c).expect("the settings written back");
        }
    }
}

/// The settings a player gets without touching any: the plan's table of best defaults. A change to one of them is
/// a decision, made here too.
#[test]
fn the_defaults_are_the_plans_best_settings() {
    let c = Config::default();
    assert_eq!((c.stable_ms, c.clear_after_ms), (80, 300), "a line shows after 80 ms steady and goes 300 ms after its English");
    assert!(c.cards_in_place, "mission cards and buttons in the game's own place");
    assert_eq!(c.phone_look, "glass");
    assert!(!c.lan_page && !c.lan_control, "nothing shared on the home network, nothing changed from it, until asked");
    assert_eq!(c.perf_mode, "auto");
    assert!(!c.stream_mode);
    assert_eq!(c.target_lang, "ar");
    assert_eq!(c.barqawi_version, vi_translator_core::config::BARQAWI_VERSION);
    // every read area of the game on: subtitles, help, instructions, notifications, prompts
    let on: Vec<&str> = c.areas.iter().filter(|a| a.enabled).map(|a| a.id.as_str()).collect();
    for id in ["subtitles", "help", "instructions"] {
        assert!(on.contains(&id), "{id} is off by default: {on:?}");
    }
}

/// The dialogue's size, set by the player over a built-in profile: applied, kept through any number of saves, never
/// adding up, and back to the profile's own at 1.
#[test]
fn the_players_dialogue_size_over_a_built_in_profile() {
    let size = |c: &Config| c.areas.iter().find(|a| a.id == "subtitles").map(|a| a.font_scale).expect("a subtitles area");
    let mut c = Config::default();
    c.normalize();
    let own = size(&c);
    c.subtitle_scale = 1.25;
    c.normalize();
    assert!((size(&c) - own * 1.25).abs() < 1e-6);
    // saved and read back, normalised again and again: the same size
    for _ in 0..3 {
        c = serde_json::from_str(&serde_json::to_string(&c).expect("write")).expect("read");
        c.normalize();
    }
    assert!((size(&c) - own * 1.25).abs() < 1e-6, "the size added up: {}", size(&c));
    c.subtitle_scale = 1.0;
    c.normalize();
    assert!((size(&c) - own).abs() < 1e-6);
    // out of range, or not a number: held to the range, never a panic
    for bad in [0.0, -3.0, 99.0, f64::NAN] {
        c.subtitle_scale = bad;
        c.normalize();
        assert!((0.7..=1.6).contains(&c.subtitle_scale));
    }
}

#[test]
fn the_accuracy_items_hold() {
    // a near reading never answers for a line of another sense
    for (a, b) in [("You can't go in there.", "You can go in there."), ("Wait 3 minutes for the boat.", "Wait 5 minutes for the boat."), ("Pay $5,000 to the man.", "Pay $9,000 to the man."), ("Turn left at the light.", "Turn right at the light."), ("Lock the door behind you.", "Unlock the door behind you.")] {
        assert!(!memory::same_sense(a, b), "{a} / {b}");
    }
    // …and a misread letter still does
    assert!(memory::same_sense("Get in a vehicle.", "Get ina vehicle."));
    // a legend's word said as a sentence is not the legend's word
    assert!(glossary::whole_line("", "Safe.").is_none());
    // names as the game writes them and as the reader returns them
    let col = |n: &str| vec![(n.to_string(), "#7fc8ff".to_string())];
    assert_eq!(speaker::split("Dre’Quan: We got a problem.", &col("Dre’Quan:")).map(|s| s.0).as_deref(), Some("Dre'Quan"));
    assert_eq!(speaker::split("Lucia: I'm good to go.", &col("Lucia:")).map(|s| (s.0, s.2.to_string())), Some(("Lucia".to_string(), "I'm good to go.".to_string())));
    // a name called out is no speaker: "Cal, wait" has nobody in front
    assert!(speaker::split("Cal, wait for me here.", &[]).is_none());
    assert_eq!((speaker::gender("Lucia"), speaker::gender("Jason")), (Some('f'), Some('m')));
    // short things said are lines; a button's label isn't
    assert!(ocr::short_utterance("No.") && ocr::short_utterance("Hey!") && !ocr::short_utterance("OK"));
}

/// The translator is the app's to choose until the player picks one: the smart one once its key is there, else
/// Apple's where it can be used, else the offline one — and a service the player set up by hand stays theirs.
#[test]
fn the_translator_chosen_by_the_app() {
    let mut c = Config::default();
    assert!(c.engine_auto);
    assert_eq!((c.auto_engine(false), c.auto_engine(true)), ("local", "apple"));
    c.claude_key = "k".into();
    assert_eq!(c.auto_engine(true), "claude");
    c.normalize();
    assert_eq!(c.engine, "claude", "a key typed in: the smart translator from the next save");
    c.claude_key.clear();
    c.openai_url = "http://localhost:1234/v1".into();
    assert_eq!(c.auto_engine(true), "openai", "a server of the player's own needs no key");
    c.openai_url.clear();
    c.normalize();
    assert!(matches!(c.engine.as_str(), "local" | "apple"), "the key gone: back off the smart one, got {}", c.engine);

    // files from before the setting: the app's choice where the file's was the one it would make, never over a
    // service set up by hand, and never again once the player chose
    let old = |json: &str| {
        let mut c: Config = serde_json::from_str(json).expect("read");
        c.move_to_new_defaults();
        c.normalize();
        c
    };
    assert!(old(r#"{"engine":"local","barqawi_version":2}"#).engine_auto);
    // (a key left in the file by a player who went back to a free translator: the free one stays, by their choice)
    let back = old(r#"{"engine":"local","claude_key":"k","barqawi_version":2}"#);
    assert_eq!((back.engine.as_str(), back.engine_auto), ("local", false), "never onto a paid translator unasked");
    assert_eq!(old(r#"{"engine":"claude","claude_key":"k","barqawi_version":2}"#).engine, "claude");
    let deepl = old(r#"{"engine":"deepl","deepl_key":"k","barqawi_version":2}"#);
    assert_eq!((deepl.engine.as_str(), deepl.engine_auto), ("deepl", false));
    let chosen = old(r#"{"engine":"local","claude_key":"k","engine_auto":false,"barqawi_version":3}"#);
    assert_eq!((chosen.engine.as_str(), chosen.engine_auto), ("local", false), "the player's own choice stays");
}
