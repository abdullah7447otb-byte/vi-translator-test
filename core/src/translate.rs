//! English → target-language translation engines (Arabic and the other languages in `langs`).
//!
//! - local:  OPUS-MT en→ar (Helsinki-NLP, ONNX export by Xenova) run on the CPU with ONNX Runtime. Free, offline.
//! - deepl / azure / google / libre: their REST translation APIs (free tiers available).
//! - claude: the Claude Messages API (raw HTTP; there is no official Rust SDK).
//! - openai: ChatGPT, the OpenAI Responses API (raw HTTP). Same prompt and tags as claude.
//!
//! Output is a list of segments `(text, colour)` so highlighted English words can keep their colour.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, anyhow, bail};
#[cfg(feature = "offline")]
use ort::session::Session;
#[cfg(feature = "offline")]
use ort::value::Tensor;
use serde_json::{Value, json};
#[cfg(feature = "offline")]
use tokenizers::Tokenizer;

use crate::config::Config;

/// Apple's translation failing again and again: the offline translator for a while (apple_translate::Breaker).
static APPLE_BREAKER: std::sync::Mutex<crate::apple_translate::Breaker> = std::sync::Mutex::new(crate::apple_translate::Breaker::new());

pub type Segments = Vec<(String, Option<String>)>;

/// A language model's Arabic with the line's names in the glossary's spelling where it left one in English
/// ("Port Gellhorn" kept as is → «بورت غيلهورن»). A name it spelled its own way is logged: the prompt names
/// the spelling, so that is rare, and a second call for it would delay the line.
fn names_kept(cfg: &Config, line: &str, mut segs: Segments) -> Segments {
    if cfg.target_lang != "ar" || segs.is_empty() {
        return segs;
    }
    for (en, ar) in crate::glossary::names_in(&cfg.glossary, line) {
        let mut found = false;
        for (text, _) in segs.iter_mut() {
            if text.contains(&ar) {
                found = true;
                continue;
            }
            let lower = text.to_lowercase();
            if let Some(i) = lower.find(&en.to_lowercase())
                && text.is_char_boundary(i)
                && text.is_char_boundary(i + en.len())
            {
                text.replace_range(i..i + en.len(), &ar);
                found = true;
            }
        }
        if !found {
            crate::vlog!("[names] \"{en}\" not written «{ar}» in: {}", segs.iter().map(|s| s.0.as_str()).collect::<String>());
        }
    }
    segs
}

// ------------------------------------------------------------------------------------- local model

#[cfg(feature = "offline")]
const MODEL_FILES: [&str; 4] =
    ["onnx/encoder_model_quantized.onnx", "onnx/decoder_model_quantized.onnx", "tokenizer.json", "config.json"];

/// Each offline model at a fixed version (its commit), and the SHA-256 of its two model files: a
/// download is what was tested, or it isn't used. (The tokenizer and config are small text files,
/// fixed by the commit.) From the Hugging Face API; every language with a `local` model has one.
#[cfg(feature = "offline")]
const PINNED: [(&str, &str, [&str; 2]); 8] = [
    ("Xenova/opus-mt-en-ar", "034a684356c19021a187cda4d7f823298b913921", ["53c354d87ced44b39085fe8a46a25f09ea4578d442dbce9663f3977228f8a04e", "94e6bdf90866151787d014b7b77be0adb0f036418ee04d235ec01238aa8426b9"]),
    ("Xenova/opus-mt-en-hi", "7aad72006a1588a9c3485ed6203aed99eebbc872", ["3045cd6eaf06db96cff853204d6f0ffeb0c5af238a4f5a87a19fcaa94f7493c4", "f563f658721046b17aa3f3ec33d12efdb1497c962876ff7d7a5ca513f6b49f4e"]),
    ("Xenova/opus-mt-en-id", "b3b41f654c2fb3286d007dee1da7b0f47fd27d82", ["9bfc9cf0f400f86ec11da24b2f56380fcfabab17fb2dbcf7bb4c1754b7076e24", "d46dea5d13bec5ed7552baa5c0917e0d3dfa32e14fb7f09eae534c50d0cfb42f"]),
    ("Xenova/opus-mt-en-vi", "30bcd461c0d7338ad106b36314d3eedc2d4e998c", ["dfcd7a32be3fdd21cbcf5d354520d626f1768fd6e205ca62a6a11a4641d31f36", "cde3e02aaca72cfaf2267f6c31c4dcc1b323d769bf90c273f2a1c1d56198ddba"]),
    ("Xenova/opus-mt-en-uk", "e6ca587292984b343fd829b6430ed55858496525", ["234c3738c258b3b7c913452a4ab6203b1a24f459355af8ef563dd4d94792d087", "60881867e00ee1c5ef5fb79cde3a52e5d76437199731cd6896b1cd948bb3ea29"]),
    ("Xenova/opus-mt-en-nl", "c3a0541231a7329b4492809fc2bd7ab7d2ceb0bc", ["0febb990f8ca8ed9fd3e0017dfcb55ec5293999f20ead81d2bb4370e9e3120ff", "e9d1474106c1bdf8aaf236eb7ace8a29edf6fee655c583132f521e5b63ccbf97"]),
    ("Xenova/opus-mt-en-ro", "3d816891778276930df2a45cbfb70689b3fe8981", ["843d42689aeba847c71e88863d9d6fbba43cac21d115f375e90afc9922ceadc6", "750ae52709f955bc95aec9cf7a4ea3d9e5525fc164e58b36a3a6424bfafd921f"]),
    ("Xenova/opus-mt-en-cs", "ed163ca109a93297e2f055eb3397bd33230141ad", ["5ca546c92abb310fc14e5dcfc421252a83b1595ca91d117cac9afda7ab7d7c38", "d6b2a757e26d10cc8f1a290174ab6655c623eeb11bdf71bdf44429f30a1cc164"]),
];

#[cfg(feature = "offline")]
/// The SHA-256 of a file, in hex.
fn file_sha256(path: &Path) -> Result<String> {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

#[cfg(feature = "offline")]
/// Download one model file at the pinned commit into `path` (through `path.part`, which a cut-off
/// download goes on from next time), checking its SHA-256 when it has one.
fn download_model_file(http: &reqwest::blocking::Client, repo: &str, rev: &str, f: &str, path: &Path, sha: Option<&str>) -> Result<()> {
    use std::io::Write as _;
    let part = path.with_extension("part");
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    let mut req = http.get(format!("https://huggingface.co/{repo}/resolve/{rev}/{f}")).timeout(Duration::from_secs(600));
    if have > 0 && sha.is_some() {
        req = req.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let mut resp = req.send().with_context(|| format!("download {f}"))?;
    let status = resp.status();
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        // (the part is whole already: checked below)
    } else {
        let mut resp_ok = resp.error_for_status_ref().map(|_| ()).with_context(|| format!("download {f}"));
        if resp_ok.is_ok() {
            // 206: the rest, after what's there; 200: the whole file again
            let append = status == reqwest::StatusCode::PARTIAL_CONTENT;
            let mut file = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(&part)?;
            resp_ok = resp.copy_to(&mut file).map(|_| ()).with_context(|| format!("download {f}"));
            file.flush()?;
            file.sync_all()?;
        }
        resp_ok?;
    }
    if let Some(want) = sha {
        if file_sha256(&part)? != want {
            let _ = std::fs::remove_file(&part);
            bail!("download {f}: the file isn't the one expected (it will be downloaded again)");
        }
    }
    std::fs::rename(&part, path)?;
    Ok(())
}

#[cfg(any(feature = "offline", feature = "paddle"))]
/// ONNX Runtime allows one environment per process; create it once and keep it for the app's lifetime.
/// (public: the host's other ONNX models — the desktop's PaddleOCR — run in this same one)
pub fn ort_env() -> Result<&'static ort::environment::Environment> {
    static ENV: std::sync::OnceLock<ort::environment::Environment> = std::sync::OnceLock::new();
    if let Some(e) = ENV.get() {
        return Ok(e);
    }
    let builder = ort::init().with_name("vi-translator");
    // (an Android build with NNAPI: every session — PaddleOCR's — on the phone's AI chip or GPU where it can, in half
    // precision; what NNAPI can't run stays on the CPU)
    #[cfg(feature = "nnapi")]
    let builder = builder.with_execution_providers([ort::ep::NNAPI::default().with_fp16(true).build()]);
    let env = builder.build()?;
    Ok(ENV.get_or_init(|| env))
}

#[cfg(feature = "offline")]
pub struct LocalMt {
    tok: Tokenizer,
    /// target-language token some models need first (">>ara<<", ">>vie<<")
    prefix_id: Option<u32>,
    /// padding = the decoder's start token; end of sentence
    pad_id: i64,
    eos_id: i64,
    enc: Session,
    dec: Session,
}

#[cfg(feature = "offline")]
impl LocalMt {
    /// Loads the model for `lang`, downloading it first (~110 MB, once) if it is missing.
    pub fn load(dir: &Path, lang: &crate::langs::Lang, http: &reqwest::blocking::Client, status: &dyn Fn(String), threads: usize) -> Result<Self> {
        let repo = lang.local.ok_or_else(|| {
            anyhow!("There is no free offline model for {}: choose another translation service in the Translator tab.", lang.name)
        })?;
        let (rev, sums) = PINNED.iter().find(|p| p.0 == repo).map(|p| (p.1, p.2)).ok_or_else(|| anyhow!("no fixed version of {repo}"))?;
        for (i, f) in MODEL_FILES.iter().enumerate() {
            let path = dir.join(f);
            // (files already here were downloaded before: used as they are)
            if path.exists() {
                continue;
            }
            status(format!("Downloading the free translation model: {f} ..."));
            std::fs::create_dir_all(path.parent().unwrap())?;
            download_model_file(http, repo, rev, f, &path, sums.get(i).copied())?;
        }
        status("Loading the translation model ...".into());
        // This export has an empty "Precompiled" normalizer, which the Rust tokenizer rejects; drop it.
        let mut json: Value = serde_json::from_slice(&std::fs::read(dir.join("tokenizer.json"))?)?;
        if json["normalizer"]["type"] == "Precompiled" && json["normalizer"]["precompiled_charsmap"].is_null() {
            json["normalizer"] = Value::Null;
        }
        let tok = Tokenizer::from_bytes(serde_json::to_vec(&json)?).map_err(|e| anyhow!("tokenizer: {e}"))?;
        // multi-language models need their target token first (en→ar: ">>ara<<")
        let prefix_id = [">>ara<<", ">>vie<<"].iter().find_map(|t| tok.token_to_id(t));
        let conf: Value = serde_json::from_slice(&std::fs::read(dir.join("config.json"))?)?;
        let pad_id = conf["decoder_start_token_id"].as_i64().or(conf["pad_token_id"].as_i64()).context("model config: no start token")?;
        let eos_id = conf["eos_token_id"].as_i64().unwrap_or(0);
        let env = ort_env()?;
        // (a few threads, not all of the computer's: the picture, its decoding and the reading run
        // beside it, and a line is short)
        let session = |f: &str| -> Result<Session> {
            Ok(Session::builder(env)?
                .with_intra_threads(threads)
                .map_err(|e| anyhow!("translation model: {e}"))?
                .with_inter_threads(1)
                .map_err(|e| anyhow!("translation model: {e}"))?
                .commit_from_file(dir.join(f))?)
        };
        let enc = session(MODEL_FILES[0])?;
        let dec = session(MODEL_FILES[1])?;
        Ok(Self { tok, prefix_id, pad_id, eos_id, enc, dec })
    }

    pub fn translate(&mut self, text: &str) -> Result<String> {
        // (the target-language token, when the model needs one, is added by id so it isn't split)
        let encoding = self.tok.encode(text, true).map_err(|e| anyhow!("{e}"))?;
        let ids: Vec<i64> =
            self.prefix_id.map(|p| p as i64).into_iter().chain(encoding.get_ids().iter().map(|&i| i as i64)).collect();
        let n = ids.len();
        let mask = vec![1i64; n];

        let (d, hidden) = {
            let out = self.enc.run(ort::inputs![
                "input_ids" => Tensor::from_array(([1usize, n], ids))?,
                "attention_mask" => Tensor::from_array(([1usize, n], mask.clone()))?,
            ])?;
            let (shape, data) = out["last_hidden_state"].try_extract_tensor::<f32>()?;
            (shape[2] as usize, data.to_vec())
        };

        // Greedy decoding (no KV cache; subtitle lines are short).
        let (pad, eos) = (self.pad_id, self.eos_id);
        let mut out_ids = vec![pad];
        for _ in 0..(n * 3).max(32).min(200) {
            let m = out_ids.len();
            let next = {
                let out = self.dec.run(ort::inputs![
                    "input_ids" => Tensor::from_array(([1usize, m], out_ids.clone()))?,
                    "encoder_hidden_states" => Tensor::from_array(([1usize, n, d], hidden.clone()))?,
                    "encoder_attention_mask" => Tensor::from_array(([1usize, n], mask.clone()))?,
                ])?;
                let (shape, logits) = out["logits"].try_extract_tensor::<f32>()?;
                let v = shape[2] as usize;
                let last = &logits[(m - 1) * v..m * v];
                let mut best = (0usize, f32::MIN);
                for (i, &l) in last.iter().enumerate() {
                    if i as i64 != pad && l > best.1 {
                        best = (i, l);
                    }
                }
                best.0 as i64
            };
            if next == eos {
                break;
            }
            out_ids.push(next);
        }
        let ids: Vec<u32> = out_ids[1..].iter().map(|&i| i as u32).collect();
        Ok(self.tok.decode(&ids, true).map_err(|e| anyhow!("{e}"))?.trim().to_string())
    }
}

/// A translator the app brings with it: the phones' on-device translation (Google's ML Kit, Apple's
/// Translation), English to `lang` (one of the core's language codes). What "local" uses in a build
/// without an offline model of its own. Called from the engine's translating thread; blocking.
pub trait DeviceMt: Send + Sync {
    fn translate(&self, text: &str, lang: &str) -> Result<String>;
}

static DEVICE_MT: std::sync::RwLock<Option<std::sync::Arc<dyn DeviceMt>>> = std::sync::RwLock::new(None);

/// The app's on-device translator (set once, at start).
pub fn set_device_mt(t: std::sync::Arc<dyn DeviceMt>) {
    *DEVICE_MT.write().unwrap_or_else(|e| e.into_inner()) = Some(t);
}

fn device_mt() -> Option<std::sync::Arc<dyn DeviceMt>> {
    DEVICE_MT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Whether this build has the free offline translator (the phone apps and the Intel Mac app don't:
/// ONNX Runtime is big, and has no Intel Mac build). Without it "local" means the reviewed
/// translations only.
pub const HAS_OFFLINE: bool = cfg!(feature = "offline");

/// This build has no offline translator (the phone apps leave it out: the ONNX Runtime it needs is
/// big). Choosing "local" says so.
#[cfg(not(feature = "offline"))]
pub struct LocalMt;

#[cfg(not(feature = "offline"))]
impl LocalMt {
    pub fn load(_dir: &Path, _lang: &crate::langs::Lang, _http: &reqwest::blocking::Client, _status: &dyn Fn(String), _threads: usize) -> Result<Self> {
        bail!("The free offline translator is not part of this app: choose another translation service.")
    }

    pub fn translate(&mut self, _text: &str) -> Result<String> {
        bail!("no offline translator in this build")
    }
}

/// True when a translation into a language not written in Latin letters (`native`: its own name)
/// has two or more English words the English line didn't have: an answer in English, not a translation.
/// Names and terms kept from the line (GTA+, Vice City) are in it, so they don't count.
fn english_leak(line: &str, out: &str, native: &str) -> bool {
    if native.chars().any(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let words = |t: &str| -> Vec<String> {
        t.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() >= 2).map(|w| w.to_ascii_lowercase()).collect()
    };
    let have: std::collections::HashSet<String> = words(line).into_iter().collect();
    words(out).iter().filter(|w| !have.contains(*w)).count() >= 2
}

/// True when a translation has far more letters than the line (3× and 12 more): made up, not translated.
/// A translation runs about as long as its English, give or take; names kept as they are count alike.
/// An answer that is the model speaking for itself, not the line's translation.
fn said_no(line: &str, out: &str) -> bool {
    // (each with the English words that do call for it: "Please provide a valid ID." is "يرجى تقديم هوية صالحة",
    // a line of the game and no note)
    const NOTES: &[(&str, &[&str])] = &[
        ("لا أستطيع ترجمة", &["translat"]), ("لا يمكنني ترجمة", &["translat"]), ("لا استطيع ترجمة", &["translat"]), ("لا يمكن ترجمة", &["translat"]),
        ("لا أستطيع المساعدة", &["help", "assist"]), ("لا يمكنني المساعدة", &["help", "assist"]),
        ("كنموذج لغوي", &["model"]), ("كمساعد ذكاء", &["assistant"]), ("بصفتي مساعد", &["assistant"]),
        ("هذا النص غير", &["text"]), ("النص غير واضح", &["text"]), ("لا يوجد نص", &["text"]),
        ("يرجى تقديم", &["provide", "present", "submit", "show", "give", "please"]), ("الرجاء تقديم", &["provide", "present", "submit", "show", "give", "please"]),
        ("إليك الترجمة", &["translat"]), ("اليك الترجمة", &["translat"]), ("الترجمة هي", &["translat"]),
        // (not "الترجمة:" alone: a settings row may well be just that)
    ];
    let en = line.to_lowercase();
    NOTES.iter().any(|(n, calls)| out.contains(n) && !calls.iter().any(|w| en.contains(w)))
}

/// A mark of the line as it went to the translator ("[1]", "[2]": a term kept as it is) isn't in the answer, in
/// any of the ways it may come back (Arabic digits, brackets turned by the right-to-left text). An answer with
/// nothing in it is another matter (a refusal): not this.
fn dropped_mark(asked: &str, out: &str) -> bool {
    const AR_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
    if out.trim().is_empty() {
        return false;
    }
    (1..=9).any(|n| {
        let an = AR_DIGITS[n];
        asked.contains(&format!("[{n}]")) && ![format!("[{n}]"), format!("]{n}["), format!("[{an}]"), format!("]{an}[")].iter().any(|f| out.contains(f.as_str()))
    })
}

/// `roomy`: a language model's answer, which may rightly spell out a few letters ("HDR": "النطاق الديناميكي
/// العالي") — its notes and refusals are far longer still.
fn made_up(line: &str, out: &str, roomy: bool) -> bool {
    let letters = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).count();
    letters(out) > 3 * letters(line) + if roomy { 30 } else { 12 }
}

/// Crude or offensive Arabic words a machine translator can make of an innocent or misread line, each with the
/// English words that do call for it (the game has its share of those: a line that says "lesbian" may say so).
/// A word matches as a stem: whole words, with a prefix (و ف ب ل ال) and the endings it takes.
const UNWANTED_AR: &[(&str, &[&str])] = &[
    ("سحاق", &["lesbian", "lesbians", "dyke", "dykes"]),
    ("لوطي", &["gay", "faggot", "fag", "fags", "faggots", "homo"]),
    ("شاذ", &["gay", "queer", "pervert", "perverts", "deviant", "freak", "faggot", "fag"]),
    // (not for "rod", "shaft" or "member": a fishing rod, a lift shaft, a gang member — قضيب طفل came of one)
    ("قضيب", &["penis", "dick", "dicks", "cock", "cocks"]),
    ("زب", &["dick", "dicks", "cock", "cocks", "penis"]),
    ("زبر", &["dick", "dicks", "cock", "cocks", "penis"]),
    ("كس", &["pussy", "cunt", "cunts", "vagina"]),
    ("مهبل", &["pussy", "cunt", "vagina"]),
    ("فرج", &["pussy", "cunt", "vagina", "crotch"]),
    ("طيز", &["ass", "butt", "arse", "asshole", "booty"]),
    ("عاهر", &["whore", "whores", "hooker", "hookers", "prostitute", "prostitutes", "slut", "sluts", "ho", "hoe", "hoes", "escort", "escorts"]),
    ("شرموط", &["whore", "whores", "slut", "sluts", "bitch", "bitches", "ho", "hoe", "hoes"]),
    ("منيوك", &["fucker", "motherfucker", "fucking", "fuck", "fucked"]),
    ("نيك", &["fuck", "fucking", "fucked", "fucker", "screw", "screwing"]),
];

/// Crude Arabic roots matched anywhere in a word, a verb's own prefixes and endings and all (ينكح, تنكحك, لأنكحك,
/// نكحها), each with the English words that do call for it: a stem's prefixes (UNWANTED_AR) are a noun's.
const UNWANTED_AR_ROOTS: &[(&str, &[&str])] = &[(
    "نكح",
    &[
        "fuck", "fucks", "fucking", "fuckin", "fucked", "fucker", "fuckers", "screw", "screws", "screwing", "screwed",
        "bang", "bangs", "banging", "banged", "peg", "pegging", "pegged", "dick",
        // (نكاح: formal Arabic's marriage)
        "marry", "marries", "married", "marriage", "wedding", "wed",
    ],
)];

/// Arabic words for a child, a baby, a boy or a girl (as stems: طفلة, أطفال, رضيعة): with any of UNWANTED_AR's words
/// or roots, the translation is never shown.
const CHILD_AR: &[&str] = &["طفل", "أطفال", "اطفال", "رضيع", "صبي", "صبية", "قاصر", "قاصرين"];

/// An offensive Arabic word in `out` that the English `line` has no word for (see UNWANTED_AR); Arabic only.
fn unwanted(lang: &str, line: &str, out: &str) -> Option<&'static str> {
    if lang != "ar" {
        return None;
    }
    let en: Vec<String> = line.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect();
    // (an Arabic word without its prefixes; its endings are left on and matched as a stem's)
    let words: Vec<&str> = out
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut w = w.trim_start_matches(['و', 'ف']);
            for p in ["بال", "لل", "ال", "ب", "ل"] {
                if let Some(r) = w.strip_prefix(p) {
                    if r.chars().count() >= 2 {
                        w = r;
                        break;
                    }
                }
            }
            w
        })
        .collect();
    // (endings a stem takes: plural, feminine, possessive)
    const ENDINGS: &[&str] = &["", "ي", "ة", "ه", "ات", "ين", "ون", "ية", "يات", "يين", "يون", "ها", "هم", "ك", "ي"];
    // (a crude word next to a child, a baby or a boy or girl: never shown, whatever the English says)
    let child = words.iter().any(|w| CHILD_AR.iter().any(|c| w.strip_prefix(c).is_some_and(|rest| ENDINGS.contains(&rest))));
    let allowed = |ok: &[&str]| !child && en.iter().any(|w| ok.contains(&w.as_str()));
    let stems = UNWANTED_AR.iter().find_map(|(stem, ok)| {
        // (a short stem as a whole word only: زب in زبون "customer", نيك in نيكل)
        let short = stem.chars().count() <= 3;
        let found = words.iter().any(|w| w.strip_prefix(stem).is_some_and(|rest| if short { rest.is_empty() } else { ENDINGS.contains(&rest) }));
        (found && !allowed(ok)).then_some(*stem)
    });
    // (the tashkeel left out: يُنكح is ينكح)
    let bare: String = out.chars().filter(|c| !('\u{064B}'..='\u{0652}').contains(c)).collect();
    stems.or_else(|| UNWANTED_AR_ROOTS.iter().find_map(|(root, ok)| (bare.contains(root) && !allowed(ok)).then_some(*root)))
}

// ------------------------------------------------------------------------------------- translator

/// GTA VI's two leads, for the language models' grammar (who is a man, who is a woman): only their
/// names and that, as the game's makers have shown them.
const GTA6_CAST: &str = "\n\
             - The game is Grand Theft Auto VI. Its two lead characters: Jason (Jason Duval), a man, and\n\
               Lucia (Lucia Caminos), a woman.";

const DIALECTS: [(&str, &str); 5] = [
    ("msa", "Modern Standard Arabic (الفصحى), natural and readable, not stiff"),
    ("egyptian", "Egyptian Arabic dialect (اللهجة المصرية)"),
    ("gulf", "Gulf Arabic dialect (اللهجة الخليجية)"),
    ("levantine", "Levantine Arabic dialect (اللهجة الشامية)"),
    ("saudi", "Saudi Arabic dialect (اللهجة السعودية): everyday speech as young Saudis talk, understood across the Kingdom"),
];

/// The most of the player's notes that goes into a prompt (they are sent with every line).
const NOTES_MAX_CHARS: usize = 1500;

/// The player's own notes for the language models, as a block for the end of the system text
/// (empty when there are none). Capped, so a long paste can't make every line expensive.
fn player_notes(cfg: &Config) -> String {
    let notes = cfg.llm_notes.trim();
    if notes.is_empty() {
        return String::new();
    }
    let notes: String = notes.chars().take(NOTES_MAX_CHARS).collect();
    format!("\nPlayer's notes (follow them, unless they conflict with the rules above):\n{notes}")
}

/// USD per million tokens (input, output) for the cost counter.
fn claude_price(model: &str) -> (f64, f64) {
    match model {
        m if m.starts_with("claude-haiku-5-5") => (0.10, 0.50),
        m if m.starts_with("claude-sonnet-5-5") => (2.0, 10.0),
        m if m.starts_with("claude-opus-5-5") => (4.0, 20.0),
        _ => (0.0, 0.0),
    }
}

/// USD per million tokens (input, output) for OpenAI's models (standard tier, November 2026).
fn openai_price(model: &str) -> (f64, f64) {
    match model {
        "gpt-6-luna" => (0.10, 0.50),
        "gpt-6.1-terra" => (1.0, 5.0),
        "gpt-6.2-sol" => (2.0, 10.0),
        _ => (0.0, 0.0),
    }
}

/// The text of an OpenAI Responses API answer: its messages' `output_text` parts. None for a refusal.
fn openai_text(v: &Value) -> Option<String> {
    let parts: Vec<&Value> = v["output"]
        .as_array()
        .map(|items| items.iter().filter(|i| i["type"] == "message").filter_map(|i| i["content"].as_array()).flatten().collect())
        .unwrap_or_default();
    if parts.iter().any(|p| p["type"] == "refusal") {
        return None;
    }
    Some(parts.iter().filter(|p| p["type"] == "output_text").filter_map(|p| p["text"].as_str()).collect())
}

/// One answer from an OpenAI-compatible server's Chat Completions API (`<base>/chat/completions`): Ollama,
/// LM Studio, llama.cpp's server and the rest all speak it. `key` may be empty (a local server needs none).
pub fn chat_completions(http: &reqwest::blocking::Client, base: &str, key: &str, model: &str, system: &str, prompt: &str, max_tokens: u32) -> Result<String> {
    chat_completions_within(http, base, key, model, system, prompt, max_tokens, std::time::Duration::from_secs(60))
}

/// `chat_completions` with the time the answer may take.
#[allow(clippy::too_many_arguments)]
pub fn chat_completions_within(http: &reqwest::blocking::Client, base: &str, key: &str, model: &str, system: &str, prompt: &str, max_tokens: u32, within: std::time::Duration) -> Result<String> {
    let url = format!("{}/chat/completions", base.trim_end_matches('/'));
    let body = json!({
        "model": model,
        "messages": [{ "role": "system", "content": system }, { "role": "user", "content": prompt }],
        "temperature": 0.2,
        "max_tokens": max_tokens,
        "stream": false,
    });
    let mut req = http.post(&url).json(&body).timeout(within);
    if !key.is_empty() {
        req = req.bearer_auth(key);
    }
    let resp = req.send().with_context(|| format!("no answer from {base}: is the server running?"))?;
    let code = resp.status();
    let text = resp.text().unwrap_or_default();
    if !code.is_success() {
        let snippet: String = text.chars().take(200).collect();
        bail!("{base} answered HTTP {code}: {snippet}");
    }
    let v: Value = serde_json::from_str(&text).with_context(|| format!("{base} didn't answer in the OpenAI format"))?;
    // (an answer cut short by the limit is half a line: not shown, not remembered)
    if v["choices"][0]["finish_reason"] == "length" {
        bail!("the answer was cut short, not shown");
    }
    let content = v["choices"][0]["message"]["content"].as_str().ok_or_else(|| anyhow!("{base}: no message in the answer"))?;
    // (a reasoning model's thinking, <think>…</think>, before its answer: not the translation)
    let content = match content.rfind("</think>") {
        Some(i) => &content[i + "</think>".len()..],
        None => content,
    };
    Ok(content.trim().to_string())
}

/// The offline translator's threads: the setting's (1–8), or for 0 as suits this computer: 2 on
/// 8 cores or fewer, 4 on more.
pub fn ort_threads(setting: u32) -> usize {
    match setting {
        1..=8 => setting as usize,
        _ => {
            let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
            if cores <= 8 { 2 } else { 4 }
        }
    }
}

/// A translator asked over the network (every one but the offline model and Apple's on this Mac): its requests
/// can hang, and a second worker beside it costs no memory.
pub fn over_network(engine: &str) -> bool {
    !matches!(engine, "local" | "apple" | "memory" | "")
}

/// The translators that are language models (one prompt with tags, a cost per line).
pub fn is_llm(engine: &str) -> bool {
    engine == "claude" || engine == "openai"
}

/// What a line is said in, for the language models (the other translators take each line alone).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum LineContext {
    /// A spoken line or an instruction: the lines just before it are its context, and it becomes
    /// theirs for the next one.
    #[default]
    Spoken,
    /// Text on its own (a menu's word, a screen's title): no earlier lines, and it isn't one for the
    /// next spoken line either.
    Alone,
    /// Text with what is round it on the same screen (the phone's chat: who sent each message), as
    /// `Alone` otherwise.
    Given(String),
}

pub struct Translator {
    http: reqwest::blocking::Client,
    model_dir: PathBuf,
    local: Option<LocalMt>,
    cache: HashMap<String, Segments>,
    /// Arabic words for a highlighted English phrase (see `recolor`)
    phrase_words: HashMap<String, Vec<String>>,
    /// target language the local model, phrase words and context are for
    lang: String,
    history: VecDeque<(String, String)>,
    /// what the next lines are said in (`set_context`)
    context: LineContext,
    pub cost_usd: f64,
    pub lines: u64,
    /// the offline model failed to download or load, when and why: not tried again on every line
    local_failed: Option<(Instant, String)>,
    /// who says the next spoken line, when the game's subtitle names them (`set_speaker`)
    speaker: Option<String>,
    /// when the last spoken line was heard: after a silence the lines before it are another conversation's
    last_heard: Option<Instant>,
    /// Apple's translator failed on the last line and the small offline model answered: not Apple's work
    fell_back: bool,
    /// a spoken line is being translated: its request may take `SPOKEN_WITHIN` and no longer (see there)
    quick: bool,
}

/// How long a translator on the network may take over a spoken line. A subtitle is on screen two to four seconds
/// and there is one translator, taking the lines in turn: a request left to hang for the client's 20 or 60 seconds
/// held every line after it in English for that long. Past this the line is given up (and asked again if it is
/// still on screen), and the next one goes. A model on this computer (a custom address) gets longer.
const SPOKEN_WITHIN: Duration = Duration::from_secs(4);
const SPOKEN_WITHIN_LOCAL: Duration = Duration::from_secs(15);

/// How many spoken lines before a new one go to the translator with it, and how long a silence ends a conversation.
const HISTORY: usize = 8;
const SILENCE: Duration = Duration::from_secs(20);

impl Translator {
    pub fn new(model_dir: PathBuf) -> Self {
        let http = crate::net::http_client()
            .user_agent("vi-translator/0.1")
            .timeout(Duration::from_secs(20))
            .build()
            .expect("http client");
        Self { http, model_dir, local: None, cache: HashMap::new(), phrase_words: HashMap::new(), lang: String::new(), history: VecDeque::new(), context: LineContext::Spoken, cost_usd: 0.0, lines: 0, local_failed: None, speaker: None, last_heard: None, fell_back: false, quick: false }
    }

    /// What the next lines are said in, until it's set again.
    pub fn set_context(&mut self, c: LineContext) {
        self.context = c;
    }

    /// Who says the next spoken line (the name in the game's subtitle), or nobody known.
    pub fn set_speaker(&mut self, name: Option<&str>) {
        self.speaker = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    }

    /// The speaker of the next line is a woman, as far as the game's list says.
    pub fn speaker_is_woman(&self) -> bool {
        self.context == LineContext::Spoken && self.speaker.as_deref().and_then(crate::speaker::gender) == Some('f')
    }

    /// The next lines are spoken ones (not a menu's or the phone's text, nor a line done out of its order).
    pub fn spoken(&self) -> bool {
        self.context == LineContext::Spoken
    }

    /// Who says the next line, as set.
    pub fn speaker(&self) -> Option<&str> {
        self.speaker.as_deref()
    }

    /// True once after a line Apple's translator failed on and the offline model answered.
    pub fn take_fell_back(&mut self) -> bool {
        std::mem::take(&mut self.fell_back)
    }

    /// A spoken line and its translation, whoever made it (the memory's too): the next lines' context. With
    /// its speaker's name in front when known. After a silence the conversation before is forgotten.
    pub fn heard(&mut self, line: &str, shown: &str) {
        if self.context != LineContext::Spoken || line.trim().is_empty() || shown.trim().is_empty() {
            return;
        }
        if self.last_heard.is_some_and(|t| t.elapsed() > SILENCE) {
            self.history.clear();
        }
        self.last_heard = Some(Instant::now());
        let en = match &self.speaker {
            Some(n) => format!("{n}: {line}"),
            None => line.to_string(),
        };
        if self.history.back().is_some_and(|(e, _)| *e == en) {
            return;
        }
        self.history.push_back((en, shown.to_string()));
        while self.history.len() > HISTORY {
            self.history.pop_front();
        }
    }

    /// `line` may contain button-icon placeholders "⟦n⟧" (see `ocr::text_with_icons`); `icons[n-1]` is
    /// the icon image. The icons come back as segments `("", Some("icon:<png data url>"))`.
    /// Translate a game line. Names and terms that must stay as they are (GTA+, GTA$500,000,
    /// web addresses …) go through as "[1]", "[2]" — the one form the local model never changes —
    /// and are put back afterwards.
    pub fn translate(
        &mut self,
        cfg: &Config,
        line: &str,
        phrases: &[(String, String)],
        icons: &[String],
        status: &dyn Fn(String),
    ) -> Result<Segments> {
        // (a coloured "phrase" with nothing in it — a mark the reader took for coloured text — isn't a phrase: it
        // went to the translator as an empty term to keep)
        let kept: Vec<(String, String)>;
        let phrases = if phrases.iter().any(|(p, _)| p.trim().is_empty()) {
            kept = phrases.iter().filter(|(p, _)| !p.trim().is_empty()).cloned().collect();
            kept.as_slice()
        } else {
            phrases
        };
        // another target language: its own model, word lists and context
        if self.lang != cfg.target_lang {
            self.lang = cfg.target_lang.clone();
            self.local = None;
            self.local_failed = None;
            self.phrase_words.clear();
            self.history.clear();
        }
        let (protected, terms) = protect_terms(line);
        // nothing but kept terms ("GTA+"): nothing to translate
        let rest: String = protected.chars().filter(|c| c.is_alphabetic()).collect();
        if !terms.is_empty() && rest.is_empty() {
            return Ok(vec![(format!("\u{2066}{line}\u{2069}"), None)]);
        }
        // The free offline model into Arabic: the glossary's whole lines as they are, its names as
        // "[n]" (put back in Arabic below), and its Arabic tidied (crate::glossary)
        // (the glossary's whole lines, the names kept, the clean-up: for the offline translator and Apple's alike)
        crate::glossary::set_player(&cfg.glossary);
        let offline_ar = (cfg.engine == "local" || cfg.engine == "apple") && cfg.target_lang == "ar";
        // (a whole line the glossary has — a map legend's, a phone app's button, the player's own — is the same
        // Arabic whatever the translator: "Request" on BuckMe is «طلب», never a new word each time)
        if cfg.target_lang == "ar"
            && icons.is_empty()
            && phrases.is_empty()
            && let Some(ar) = crate::glossary::whole_line(&cfg.glossary, line)
        {
            return Ok(vec![(ar, None)]);
        }
        let (protected, glossed) = if offline_ar { crate::glossary::protect(&cfg.glossary, &protected, terms.len()) } else { (protected, Vec::new()) };
        let mut segs = self.translate_inner(cfg, &protected, phrases, icons, status)?;
        if !glossed.is_empty() {
            const AR_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
            for seg in segs.iter_mut().filter(|s| !is_icon(s)) {
                for (i, ar) in glossed.iter().enumerate() {
                    let n = (terms.len() + i + 1).to_string();
                    let an: String = n.chars().map(|c| AR_DIGITS[c.to_digit(10).unwrap_or(0) as usize]).collect();
                    for form in [format!("[{n}]"), format!("]{n}["), format!("[{an}]"), format!("]{an}[")] {
                        seg.0 = seg.0.replace(&form, ar);
                    }
                }
            }
        }
        if offline_ar {
            for seg in segs.iter_mut().filter(|s| !is_icon(s)) {
                seg.0 = crate::glossary::tidy(line, &seg.0);
            }
            segs.retain(|s| is_icon(s) || !s.0.is_empty());
        }
        // (the phrasebook's hand-written lines carry no colours, and the translator may have missed one)
        segs = self.recolor(cfg, segs, phrases, status);
        if !terms.is_empty() {
            const AR_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
            for seg in segs.iter_mut() {
                for (i, t) in terms.iter().enumerate() {
                    let n = (i + 1).to_string();
                    let an: String = n.chars().map(|c| AR_DIGITS[c.to_digit(10).unwrap_or(0) as usize]).collect();
                    // the model may answer in Arabic digits, and right-to-left text can flip the brackets
                    // (inside an invisible left-to-right isolate, so right-to-left text can't turn
                    // "GTA+" into "+GTA")
                    let kept = format!("\u{2066}{t}\u{2069}");
                    for form in [format!("[{n}]"), format!("]{n}["), format!("[{an}]"), format!("]{an}[")] {
                        seg.0 = seg.0.replace(&form, &kept);
                    }
                }
            }
        }
        let segs = polite(&cfg.target_lang, segs);
        // An answer in English instead (a model's note on a licence plate or a jumble of letters: "the
        // line can't be translated") is never drawn over the game.
        let lang = crate::langs::get(&cfg.target_lang);
        let out: String = segs.iter().map(|s| s.0.as_str()).collect();
        if english_leak(line, &out, lang.native) {
            bail!("the translation came back in English, not shown: {out}");
        }
        // The offline model makes up a whole sentence for a few stray letters (a licence plate's edge
        // read as "I.JGO" -> a heading about an anti-corruption expert group): far longer than the line.
        // (every translator: a language model's note on why it won't translate a line is far longer than it too)
        if made_up(line, &out, is_llm(&cfg.engine)) {
            bail!("the translation is far longer than the line, not shown: {out}");
        }
        // A model's refusal or note in the target language itself ("لا أستطيع ترجمة هذا السطر") passes the English
        // test: never drawn over the game, nor kept in the memory as the line's translation.
        if said_no(line, &out) {
            bail!("the answer is a note, not a translation, not shown: {out}");
        }
        // A crude or offensive word the English doesn't call for (a misread "Respray" -> "سحاقيات"): never
        // drawn over the game.
        if let Some(w) = unwanted(&cfg.target_lang, line, &out) {
            bail!("the translation has an offensive word the line doesn't ({w}), not shown: {out}");
        }
        Ok(segs)
    }

    fn translate_inner(
        &mut self,
        cfg: &Config,
        line: &str,
        phrases: &[(String, String)],
        icons: &[String],
        status: &dyn Fn(String),
    ) -> Result<Segments> {
        // (said anew by this line's own translating: see `take_fell_back`)
        self.fell_back = false;
        self.quick = self.context == LineContext::Spoken;
        // Slang machine translators mistake for a name ("C'mon" -> "سيد (كومون)"): give them plain words.
        let expanded = expand_slang(line);
        let line = expanded.as_str();
        let icon_sig: usize = icons.iter().map(|i| i.len()).sum();
        // (a line with a screen round it is its own: "Where are you?" in one chat isn't in another)
        let around = match &self.context {
            LineContext::Given(t) if is_llm(&cfg.engine) => t.as_str(),
            _ => "",
        };
        // (the player's glossary changes the offline model's answer: a new one is a new key)
        // (and the language models' names: the glossary's spelling is in their prompt, for Arabic)
        let glossary = if cfg.engine == "local" || cfg.engine == "apple" || cfg.target_lang == "ar" { cfg.glossary.as_str() } else { "" };
        // (the player's notes for the language models change their answer too)
        let notes = if is_llm(&cfg.engine) { cfg.llm_notes.trim() } else { "" };
        // (a line a woman says is hers: "I'm ready" isn't the same word from Lucia as from Jason)
        let voice = if is_llm(&cfg.engine) && self.speaker_is_woman() { "f" } else { "" };
        let key = format!("{}\u{1}{}\u{1}{}\u{1}{notes}\u{1}{}\u{1}{:?}\u{1}{icon_sig}\u{1}{around}\u{1}{glossary}\u{1}{voice}", cfg.engine, cfg.target_lang, cfg.dialect, line, phrases);
        if let Some(s) = self.cache.get(&key) {
            return Ok(s.clone());
        }
        // The game's common instructions: exact, hand-written translations from its layout update.
        if let Some(segs) = crate::phrasebook::find(&cfg.game(), &cfg.target_lang, line, icons) {
            self.lines += 1;
            self.cache.insert(key, segs.clone());
            return Ok(segs);
        }
        let segs = if cfg.engine == "claude" {
            names_kept(cfg, line, self.claude(cfg, line, phrases, icons)?)
        } else if cfg.engine == "openai" {
            names_kept(cfg, line, self.openai(cfg, line, phrases, icons)?)
        } else {
            // Machine translators can't be trusted to keep markers, so translate the line without
            // the icons and put each icon back after the Arabic for the English word before it.
            // (a menu's row in capitals — "RESUME GAME" — is not what the machine translators were taught on: they
            // copy it, or translate letter by letter. Given as a sentence, its names with their capitals)
            let shout = shouted(line);
            let cased = if shout { crate::glossary::sentence_case(&cfg.glossary, line) } else { String::new() };
            let (plain, anchors) = icon_anchors(if shout { &cased } else { line }, icons.len());
            let arabic = cfg.target_lang == "ar";
            // One batch: the line, plus each highlighted phrase in a few forms ("bank" alone is
            // ambiguous, "the bank" isn't) so we can find which Arabic words to colour.
            let mut batch = vec![plain.clone()];
            let mut groups = Vec::new();
            for (phrase, color) in phrases {
                let phrase = &if shout { crate::glossary::sentence_case(&cfg.glossary, phrase) } else { phrase.clone() };
                let bare = phrase.trim_matches(|c: char| " .,!?;:\"'".contains(c)).to_string();
                let variants: Vec<String> = {
                    let mut v = vec![phrase.clone(), bare.clone(), format!("the {bare}")];
                    v.dedup();
                    v
                };
                groups.push((batch.len(), variants.len(), color.clone()));
                batch.extend(variants);
            }
            // The offline model translates one sentence well and a paragraph badly (a menu's help text: it
            // drifts and invents, even Bible verses): several sentences go one by one, in the same batch.
            // (with button icons too: they are put back after the Arabic by the English word before each, which
            // doesn't need the paragraph in one piece. With coloured phrases the batch's order is theirs.)
            let parts = if (cfg.engine == "local" || cfg.engine == "apple") && phrases.is_empty() { sentences(&plain) } else { Vec::new() };
            let (out, sentence) = if parts.len() > 1 {
                let out = self.mt_batch(cfg, &parts, status)?;
                let joined = out.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
                (out, joined)
            } else {
                let out = self.mt_batch(cfg, &batch, status)?;
                let first = out.first().cloned().unwrap_or_default();
                (out, first)
            };
            let mut targets: Vec<(Vec<String>, String)> = Vec::new();
            for (start, len, color) in groups {
                let words = out[start..start + len]
                    .iter()
                    .flat_map(|t| t.split_whitespace().map(ar_norm).collect::<Vec<_>>())
                    .filter(|w| !w.is_empty())
                    .collect();
                targets.push((words, color));
            }
            let segs = color_tokens(&sentence, &targets);
            if icons.is_empty() {
                segs
            } else {
                // Anchor words that aren't known button verbs: translate them alone to find them.
                let unknown: Vec<String> =
                    anchors.iter().filter_map(|a| a.prev.clone()).filter(|w| !arabic || verb_stems(w).is_none()).collect();
                let found = if unknown.is_empty() { Vec::new() } else { self.mt_batch(cfg, &unknown, status)? };
                let lookup: HashMap<String, Vec<String>> = unknown
                    .into_iter()
                    .zip(found)
                    .map(|(en, ar)| (en, ar.split_whitespace().map(ar_norm).filter(|w| !w.is_empty()).collect()))
                    .collect();
                place_icons(segs, &anchors, icons, &lookup, arabic)
            }
        };
        self.lines += 1;
        // (a term given to a language model under a mark — "[1]" for "GTA$" — that its answer left out: the line
        // without its price or its name isn't the line. Not shown and not kept, here before the answer is kept for
        // the session, so the line is truly asked again while it's up. The small machine translators lose a mark
        // now and then and asking again changes nothing: their answer stands)
        if is_llm(&cfg.engine) && dropped_mark(line, &segs.iter().filter(|s| !is_icon(s)).map(|s| s.0.as_str()).collect::<String>()) {
            bail!("the translator left out a term it was given, asked again");
        }
        // (an answer with nothing in it for a line that has words — a service's hiccup, a model's refusal — is a
        // failure, not a translation: kept here for the session, every asking again got the same nothing at once)
        if segs.iter().all(|s| s.0.trim().is_empty()) && line.chars().filter(|c| c.is_alphabetic()).count() >= 2 {
            bail!("the translator answered with nothing");
        }
        // (not the offline model's answer in Apple's place: Apple is asked again the next time)
        if !self.fell_back {
            self.cache.insert(key, segs.clone());
        }
        Ok(segs)
    }

    /// Colour the game's highlighted words ("Go to <green>Lamar</green>") in an Arabic line that has
    /// no colours: a line from memory saved before (or without) its highlight was
    /// seen, or a hand-written phrasebook line. Each phrase is translated on its own (a few forms,
    /// cached) and the matching Arabic words take its colour. Anything that fails leaves the line
    /// as it was.
    pub fn recolor(&mut self, cfg: &Config, segs: Segments, phrases: &[(String, String)], status: &dyn Fn(String)) -> Segments {
        let has_color = segs.iter().any(|s| s.1.as_deref().is_some_and(|c| !c.starts_with("icon:")));
        if phrases.is_empty() || has_color || is_llm(&cfg.engine) {
            return segs;
        }
        // (this line's own limit, not the one the last translated line left)
        self.quick = self.context == LineContext::Spoken;
        let mut targets: Vec<(Vec<String>, String)> = Vec::new();
        for (phrase, color) in phrases {
            let bare = phrase.trim_matches(|c: char| " .,!?;:\"'".contains(c)).to_string();
            if bare.is_empty() {
                continue;
            }
            let words = match self.phrase_words.get(&bare.to_lowercase()) {
                Some(w) => w.clone(),
                None => {
                    let mut variants = vec![bare.clone(), format!("the {bare}")];
                    if *phrase != bare {
                        variants.push(phrase.clone());
                    }
                    let Ok(out) = self.mt_batch(cfg, &variants, status) else { return segs };
                    let w: Vec<String> =
                        out.iter().flat_map(|t| t.split_whitespace().map(ar_norm).collect::<Vec<_>>()).filter(|w| !w.is_empty()).collect();
                    self.phrase_words.insert(bare.to_lowercase(), w.clone());
                    w
                }
            };
            if !words.is_empty() {
                targets.push((words, color.clone()));
            }
        }
        if targets.is_empty() {
            return segs;
        }
        let mut out: Segments = Vec::new();
        for (text, c) in segs {
            if c.is_some() || text.trim().is_empty() {
                out.push((text, c));
                continue;
            }
            // keep the spaces around this piece (an icon may sit on either side)
            if text.starts_with(char::is_whitespace) {
                out.push((" ".into(), None));
            }
            out.extend(color_tokens(&text, &targets));
            if text.ends_with(char::is_whitespace) {
                out.push((" ".into(), None));
            }
        }
        out
    }

    pub fn stats(&self, cfg: &Config) -> String {
        if is_llm(&cfg.engine) {
            format!("{} lines, ${:.4}", self.lines, self.cost_usd)
        } else {
            format!("{} lines", self.lines)
        }
    }

    /// The offline model loaded now when it's the engine, so the first line read isn't kept waiting for it
    /// (not for Apple's: its stand-in would start a download the player didn't ask for). Errors are only
    /// logged: the first line tries again.
    pub fn warm_up(&mut self, cfg: &Config) {
        if cfg.engine == "local" && cfg.target_lang == "ar" {
            let mut local = cfg.clone();
            local.engine = "local".into();
            let t0 = Instant::now();
            match self.mt_batch(&local, &["Go.".to_string()], &|_| {}) {
                Ok(_) => crate::vlog!("[local] offline translator ready in {} ms", t0.elapsed().as_millis()),
                Err(e) => crate::vlog!("[local] warm-up: {e:#}"),
            }
        }
    }

    /// A spoken line translated out of its conversation (one from the memory, done again): no lines before it,
    /// and none after it take it for their context. `speaker`: who says it, when that matters.
    pub fn translate_alone(&mut self, cfg: &Config, line: &str, phrases: &[(String, String)], icons: &[String], speaker: Option<&str>, status: &dyn Fn(String)) -> Result<Segments> {
        let kept = (std::mem::take(&mut self.history), self.last_heard, self.speaker.take(), std::mem::replace(&mut self.context, LineContext::Spoken));
        self.set_speaker(speaker);
        let got = self.translate(cfg, line, phrases, icons, status);
        (self.history, self.last_heard, self.speaker, self.context) = kept;
        got
    }

    /// " (said by Lucia, a woman)": who says the new line, for the prompt; nothing when the game doesn't name them.
    fn said_by(&self) -> String {
        match &self.speaker {
            Some(n) => match crate::speaker::gender(n) {
                Some('f') => format!(" (said by {n}, a woman)"),
                Some(_) => format!(" (said by {n}, a man)"),
                None => format!(" (said by {n})"),
            },
            None => String::new(),
        }
    }

    fn mt_batch(&mut self, cfg: &Config, texts: &[String], status: &dyn Fn(String)) -> Result<Vec<String>> {
        match cfg.engine.as_str() {
            // Apple's on-device translation (macOS 26): on any failure the offline translator takes the line,
            // and the reason is in the log
            "apple" => {
                let now = Instant::now();
                let tried = APPLE_BREAKER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).allows(now);
                let got = if tried { crate::apple_translate::translate(crate::langs::get(&cfg.target_lang).code, texts) } else { Err(anyhow!("paused after repeated failures")) };
                match got {
                    Ok(out) => {
                        APPLE_BREAKER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).succeeded();
                        Ok(out)
                    }
                    Err(e) => {
                        if tried {
                            APPLE_BREAKER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).failed(now);
                        }
                        crate::vlog!("[apple] {e:#}: the offline translator takes this line");
                        self.fell_back = true;
                        let mut local = cfg.clone();
                        local.engine = "local".into();
                        self.mt_batch(&local, texts, status)
                    }
                }
            }
            // (the phones: their own on-device translator, when the app gave one and this build has no model)
            "local" if !HAS_OFFLINE && device_mt().is_some() => {
                let d = device_mt().unwrap();
                texts.iter().map(|t| d.translate(t, &cfg.target_lang)).collect()
            }
            // (the phones' "Translation memory only": nothing else is asked)
            "memory" => bail!("Not in the translation memory: no translation service is chosen."),
            "local" => {
                if self.local.is_none() {
                    // (a download that failed is tried again after a while, not on every line)
                    const RETRY: Duration = Duration::from_secs(180);
                    if let Some((at, err)) = &self.local_failed {
                        let waited = at.elapsed();
                        if waited < RETRY {
                            bail!("{err} (trying again in {} s)", (RETRY - waited).as_secs() + 1);
                        }
                    }
                    let lang = crate::langs::get(&cfg.target_lang);
                    // (Arabic's model stays where it always was; the others get their own folder)
                    let dir = if lang.code == "ar" { self.model_dir.clone() } else { self.model_dir.join(lang.code) };
                    match LocalMt::load(&dir, lang, &self.http, status, ort_threads(cfg.ort_threads)) {
                        Ok(mt) => {
                            self.local = Some(mt);
                            self.local_failed = None;
                        }
                        Err(e) => {
                            if lang.local.is_some() {
                                self.local_failed = Some((Instant::now(), format!("{e:#}")));
                            }
                            return Err(e);
                        }
                    }
                    status("Free local translator ready.".into());
                }
                let mt = self.local.as_mut().unwrap();
                texts.iter().map(|t| mt.translate(t)).collect()
            }
            "deepl" => {
                need(&cfg.deepl_key, "DeepL API key")?;
                let host = if cfg.deepl_key.ends_with(":fx") { "api-free.deepl.com" } else { "api.deepl.com" };
                let v = self.post_line(
                    self.http
                        .post(format!("https://{host}/v2/translate"))
                        .header("Authorization", format!("DeepL-Auth-Key {}", cfg.deepl_key))
                        .json(&json!({ "text": texts, "source_lang": "EN", "target_lang": crate::langs::get(&cfg.target_lang).deepl })),
                )?;
                strings(&v["translations"], |t| t["text"].as_str())
            }
            "azure" => {
                need(&cfg.azure_key, "Azure Translator key")?;
                let mut req = self
                    .http
                    .post(format!(
                        "https://api.cognitive.microsofttranslator.com/translate?api-version=3.0&from=en&to={}",
                        crate::langs::get(&cfg.target_lang).azure
                    ))
                    .header("Ocp-Apim-Subscription-Key", &cfg.azure_key);
                if !cfg.azure_region.trim().is_empty() {
                    req = req.header("Ocp-Apim-Subscription-Region", cfg.azure_region.trim());
                }
                let body: Vec<Value> = texts.iter().map(|t| json!({ "Text": t })).collect();
                let v = self.post_line(req.json(&body))?;
                strings(&v, |t| t["translations"][0]["text"].as_str())
            }
            "google" => {
                need(&cfg.google_key, "Google Cloud API key")?;
                let v = self.post_line(
                    self.http
                        .post("https://translation.googleapis.com/language/translate/v2")
                        .header("X-goog-api-key", &cfg.google_key)
                        .json(&json!({ "q": texts, "source": "en", "target": crate::langs::get(&cfg.target_lang).google, "format": "text" })),
                )?;
                strings(&v["data"]["translations"], |t| t["translatedText"].as_str())
            }
            "libre" => {
                need(&cfg.libre_url, "LibreTranslate URL")?;
                let mut body = json!({ "q": texts, "source": "en", "target": crate::langs::get(&cfg.target_lang).libre, "format": "text" });
                if !cfg.libre_key.is_empty() {
                    body["api_key"] = json!(cfg.libre_key);
                }
                let url = format!("{}/translate", cfg.libre_url.trim_end_matches('/'));
                let v = self.post_line(self.http.post(url).json(&body))?;
                match &v["translatedText"] {
                    Value::Array(_) => strings(&v["translatedText"], |t| t.as_str()),
                    Value::String(s) => Ok(vec![s.clone()]),
                    _ => bail!("Unexpected LibreTranslate reply"),
                }
            }
            other => bail!("Unknown translator \"{other}\""),
        }
    }

    /// `post_json` for a line of text: within `SPOKEN_WITHIN` when the line is a spoken one.
    fn post_line(&self, req: reqwest::blocking::RequestBuilder) -> Result<Value> {
        if !self.quick {
            return self.post_json(req);
        }
        // (out of time is said as that, and the engine doesn't ask again for it: three hung requests in a row
        // would hold the lines after it three times as long)
        self.post_json(req.timeout(SPOKEN_WITHIN)).map_err(|e| {
            let timed_out = e.chain().any(|c| c.downcast_ref::<reqwest::Error>().is_some_and(|r| r.is_timeout()));
            if timed_out { anyhow!("no answer in time ({} s), not shown", SPOKEN_WITHIN.as_secs()) } else { e }
        })
    }

    fn post_json(&self, req: reqwest::blocking::RequestBuilder) -> Result<Value> {
        let resp = req.send().context("network error")?;
        let code = resp.status();
        let text = resp.text().unwrap_or_default();
        if !code.is_success() {
            let snippet: String = text.chars().take(200).collect();
            bail!("HTTP {code}: {snippet}");
        }
        Ok(serde_json::from_str(&text)?)
    }

    /// The prompt both language models get: the system text, the user text (earlier lines for
    /// context, then the new line with its highlighted words as <c1>…</c1> and icons as <b1/>), and
    /// each highlight's colour by its number.
    fn llm_prompt(&self, cfg: &Config, line: &str, phrases: &[(String, String)], icons: &[String]) -> (String, String, HashMap<String, String>) {
        let lang = crate::langs::get(&cfg.target_lang);
        let target = if lang.code == "ar" {
            DIALECTS.iter().find(|d| d.0 == cfg.dialect).unwrap_or(&DIALECTS[0]).1.to_string()
        } else {
            format!("{} ({}), natural and readable", lang.name, lang.native)
        };
        let name = lang.name;
        let cast = if cfg.game() == "gta6" { GTA6_CAST } else { "" };
        // The names this line says, in the spelling the player sees everywhere (crate::glossary::names_in): the
        // map, the phone and the subtitles write "Port Gellhorn" one way, not a new way each time.
        let names = if lang.code == "ar" { crate::glossary::names_in(&cfg.glossary, line) } else { Vec::new() };
        let names = if names.is_empty() {
            String::new()
        } else {
            let list: Vec<String> = names.iter().map(|(en, ar)| format!("{en} = {ar}")).collect();
            format!("\n             - Write these names exactly so (no other spelling): {}.", list.join("; "))
        };
        let system = format!(
            "You translate English video-game text (subtitles and on-screen instructions) into {name} for players reading live.\n\
             Target language: {target}.\n\
             Rules:\n\
             - Output ONLY the {name} translation of the NEW line. No quotes, notes or English.\n\
             - Keep it short enough to read in 2-3 seconds; meaning and tone over literal wording.\n\
             - Translate slang, jokes and insults naturally (tone down only the most graphic slurs).\n\
             - The line came from OCR and may have small errors; silently fix obvious ones.\n\
             - Use earlier lines only as context; never re-translate them.\n\
             - Words wrapped in tags like <c1>...</c1> are highlighted in the game. Wrap the {name} words that\n\
               translate them in the same tag (same number). Never add tags that weren't in the input.\n\
             - Tags like <b1/> are controller button icons (e.g. the X or triangle button). Put each one where it\n\
               belongs in the {name} sentence, e.g. in Arabic \"Press <b1/> to jump\" -> \"اضغط <b1/> للقفز\". Keep every\n\
               icon tag exactly once.\n\
             - Use the context to get right who speaks to whom: in {name} that decides the grammatical gender\n\
               and number of \"you\", of verbs and of adjectives.{cast}{names}{notes}",
            notes = player_notes(cfg)
        );
        // Tag the highlighted phrases: "Go to the <c1>bank</c1>."
        let mut tagged = line.to_string();
        for n in (1..=icons.len()).rev() {
            tagged = tagged.replace(&crate::ocr::icon_token(n), &format!("<b{n}/>"));
        }
        let mut colors = HashMap::new();
        let mut pos = 0;
        for (i, (phrase, color)) in phrases.iter().enumerate() {
            if let Some(at) = tagged[pos..].find(phrase.as_str()).map(|a| a + pos) {
                let n = i + 1;
                let wrapped = format!("<c{n}>{phrase}</c{n}>");
                tagged.replace_range(at..at + phrase.len(), &wrapped);
                pos = at + wrapped.len();
                colors.insert(n.to_string(), color.clone());
            }
        }
        let prompt = match &self.context {
            // (the lines before it, each with who said it; not after a silence: another conversation's)
            LineContext::Spoken if !self.history.is_empty() && self.last_heard.is_none_or(|t| t.elapsed() <= SILENCE) => {
                let earlier: Vec<String> = self.history.iter().map(|(en, ar)| format!("EN: {en}\nAR: {ar}")).collect();
                format!("Earlier lines:\n{}\n\nNEW line{}:\n{tagged}", earlier.join("\n"), self.said_by())
            }
            LineContext::Spoken => format!("NEW line{}:\n{tagged}", self.said_by()),
            LineContext::Given(around) => {
                format!("The line is on a screen in the game. What the screen shows, for context only (do not translate it):\n{around}\n\nNEW line:\n{tagged}")
            }
            _ => format!("NEW line:\n{tagged}"),
        };
        (system, prompt, colors)
    }

    fn claude(&mut self, cfg: &Config, line: &str, phrases: &[(String, String)], icons: &[String]) -> Result<Segments> {
        need(&cfg.claude_key, "Anthropic API key")?;
        let (system, prompt, colors) = self.llm_prompt(cfg, line, phrases, icons);
        let model = cfg.claude_model.trim();
        let mut body = json!({
            "model": model,
            "max_tokens": 1024,
            "system": system,
            "messages": [{ "role": "user", "content": prompt }],
            "output_config": { "effort": "low" },
        });
        let mut req = self
            .http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &cfg.claude_key)
            .header("anthropic-version", "2026-10-21");
        if model.starts_with("claude-haiku") {
            // Cheapest path: thinking off, so we only pay for the short Arabic line.
            body["thinking"] = json!({ "type": "disabled" });
            body["max_tokens"] = json!(300);
        } else {
            // On a policy decline, let the API retry on a fallback model in the same call.
            req = req.header("anthropic-beta", "server-side-fallback-2026-07-01");
            body["fallbacks"] = json!("default");
        }
        let v = self.post_line(req.json(&body))?;

        let (pin, pout) = claude_price(model);
        let usage = &v["usage"];
        self.cost_usd += (usage["input_tokens"].as_f64().unwrap_or(0.0) * pin
            + usage["output_tokens"].as_f64().unwrap_or(0.0) * pout)
            / 1e6;
        if v["stop_reason"] == "refusal" {
            return Ok(Vec::new());
        }
        // (an answer cut short by the limit is half a line: asked again rather than shown and remembered)
        if v["stop_reason"] == "max_tokens" {
            bail!("the answer was cut short, not shown");
        }
        let ar: String = v["content"]
            .as_array()
            .map(|blocks| blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect())
            .unwrap_or_default();
        Ok(self.llm_reply(&ar, &colors, icons, line))
    }

    /// ChatGPT: the OpenAI Responses API, with the same prompt as Claude. The lines aren't stored at
    /// OpenAI (`store: false`), and the small models answer without reasoning (fast, cheap).
    fn openai(&mut self, cfg: &Config, line: &str, phrases: &[(String, String)], icons: &[String]) -> Result<Segments> {
        // (a server of the player's own — a local model in Ollama or LM Studio: the Chat Completions API every
        // one of them speaks, no key needed, nothing paid)
        if !cfg.openai_url.trim().is_empty() {
            let (system, prompt, colors) = self.llm_prompt(cfg, line, phrases, icons);
            let within = if self.quick { SPOKEN_WITHIN_LOCAL } else { Duration::from_secs(60) };
            let ar = chat_completions_within(&self.http, cfg.openai_url.trim(), cfg.openai_key.trim(), cfg.openai_model.trim(), &system, &prompt, 400, within)?;
            return Ok(self.llm_reply(&ar, &colors, icons, line));
        }
        need(&cfg.openai_key, "OpenAI API key")?;
        let (system, prompt, colors) = self.llm_prompt(cfg, line, phrases, icons);
        let model = cfg.openai_model.trim();
        // ("none" isn't offered on every model: the bigger ones think a little)
        let effort = if model.contains("luna") || model.contains("terra") { "none" } else { "low" };
        let body = json!({
            "model": model,
            "instructions": system,
            "input": prompt,
            "max_output_tokens": if effort == "none" { 300 } else { 1024 },
            "reasoning": { "effort": effort },
            "store": false,
        });
        let req = self.http.post("https://api.openai.com/v1/responses").bearer_auth(cfg.openai_key.trim());
        let v = self.post_line(req.json(&body))?;

        let (pin, pout) = openai_price(model);
        let usage = &v["usage"];
        self.cost_usd += (usage["input_tokens"].as_f64().unwrap_or(0.0) * pin
            + usage["output_tokens"].as_f64().unwrap_or(0.0) * pout)
            / 1e6;
        // (a refusal: nothing shown for this line)
        let Some(ar) = openai_text(&v) else { return Ok(Vec::new()) };
        Ok(self.llm_reply(&ar, &colors, icons, line))
    }

    /// Snapshots with Claude or ChatGPT: the whole picture (a JPEG, base64) and the text blocks the
    /// app read on it (number, English), in one request. The model sees where each block is and what is
    /// around it, fixes what OCR misread, and answers each block's translation by its number. Blocks it
    /// finds aren't real text come back empty.
    pub fn picture(&mut self, cfg: &Config, jpeg_b64: &str, blocks: &[(usize, String)]) -> Result<HashMap<usize, String>> {
        let lang = crate::langs::get(&cfg.target_lang);
        let target = if lang.code == "ar" {
            DIALECTS.iter().find(|d| d.0 == cfg.dialect).unwrap_or(&DIALECTS[0]).1.to_string()
        } else {
            format!("{} ({}), natural and readable", lang.name, lang.native)
        };
        let name = lang.name;
        let system = format!(
            "You translate the text on a video-game screenshot into {name}, like a translated photo.\n\
             Target language: {target}.\n\
             You get the screenshot and a numbered list of the text blocks an OCR read on it, top to bottom.\n\
             Rules:\n\
             - Answer ONLY a JSON object: {{\"1\": \"translation\", \"2\": \"translation\", ...}}, one entry per block number.\n\
             - The OCR may have misread letters: use the picture to read each block correctly, then translate it.\n\
             - Use the whole screen as context (a menu, a map, a phone, a mission briefing) for the right words.\n\
             - Keep names of people, places, brands, vehicles and numbers as they are.\n\
             - Menu items, tabs and buttons stay short; sentences read naturally.\n\
             - A block that is not real text (OCR noise, a logo) gets an empty string.{notes}",
            notes = player_notes(cfg)
        );
        let list: Vec<String> = blocks.iter().map(|(n, en)| format!("{n}: {en}")).collect();
        let prompt = format!("Text blocks:\n{}", list.join("\n"));
        let text = if cfg.engine == "openai" && !cfg.openai_url.trim().is_empty() {
            // (a local model: the text blocks only — most local models see no pictures)
            chat_completions(&self.http, cfg.openai_url.trim(), cfg.openai_key.trim(), cfg.openai_model.trim(), &system, &prompt, 4000)?
        } else if cfg.engine == "openai" {
            need(&cfg.openai_key, "OpenAI API key")?;
            let model = cfg.openai_model.trim();
            let effort = if model.contains("luna") || model.contains("terra") { "none" } else { "low" };
            let body = json!({
                "model": model,
                "instructions": system,
                "input": [{ "role": "user", "content": [
                    { "type": "input_image", "image_url": format!("data:image/jpeg;base64,{jpeg_b64}") },
                    { "type": "input_text", "text": prompt },
                ]}],
                "max_output_tokens": 8000,
                "reasoning": { "effort": effort },
                "store": false,
            });
            let req = self.http.post("https://api.openai.com/v1/responses").bearer_auth(cfg.openai_key.trim());
            let v = self.post_json(req.json(&body))?;
            let (pin, pout) = openai_price(model);
            self.cost_usd += (v["usage"]["input_tokens"].as_f64().unwrap_or(0.0) * pin + v["usage"]["output_tokens"].as_f64().unwrap_or(0.0) * pout) / 1e6;
            openai_text(&v).unwrap_or_default()
        } else {
            need(&cfg.claude_key, "Anthropic API key")?;
            let model = cfg.claude_model.trim();
            let mut body = json!({
                "model": model,
                "max_tokens": 8000,
                "system": system,
                "messages": [{ "role": "user", "content": [
                    { "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": jpeg_b64 } },
                    { "type": "text", "text": prompt },
                ]}],
                "output_config": { "effort": "low" },
            });
            if model.starts_with("claude-haiku") {
                body["thinking"] = json!({ "type": "disabled" });
            }
            let req = self.http.post("https://api.anthropic.com/v1/messages").header("x-api-key", &cfg.claude_key).header("anthropic-version", "2026-10-21");
            let v = self.post_json(req.json(&body))?;
            let (pin, pout) = claude_price(model);
            self.cost_usd += (v["usage"]["input_tokens"].as_f64().unwrap_or(0.0) * pin + v["usage"]["output_tokens"].as_f64().unwrap_or(0.0) * pout) / 1e6;
            if v["stop_reason"] == "refusal" {
                bail!("the model declined to translate this picture");
            }
            v["content"].as_array().map(|b| b.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect()).unwrap_or_default()
        };
        // the JSON object in the answer (a model may wrap it in a code fence)
        let (a, b) = (text.find('{'), text.rfind('}'));
        let Some(obj) = a.zip(b).filter(|(a, b)| a < b).map(|(a, b)| &text[a..=b]) else {
            bail!("the answer had no translations: {}", text.chars().take(160).collect::<String>());
        };
        let v: Value = serde_json::from_str(obj).context("the answer wasn't valid JSON")?;
        Ok(v.as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.trim().parse().ok()?, v.as_str()?.trim().to_string()))).collect()).unwrap_or_default())
    }

    /// Snapshots with Gemini's image model ("Nano Banana"): the picture goes to Google with an instruction
    /// to put every bit of its text in the target language, keeping everything else as it is, and comes
    /// back redrawn (the Interactions API).
    pub fn gemini_image(&self, key: &str, model: &str, lang: &str, jpeg: &[u8], w: u32, h: u32) -> Result<(Vec<u8>, String)> {
        use base64::Engine as _;
        need(key, "Gemini API key")?;
        let l = crate::langs::get(lang);
        let prompt = format!(
            "This is a screenshot of a video game. Make the same screenshot as if the game were localized into {name} ({native}).\n\
             - Replace every piece of English text with its {name} translation: the phone and its apps, menus, subtitles, \
             instructions, buttons and their labels, prompts, signs and logos on the screen. Translate naturally, as a \
             professional game localization would; write names in {name} script.\n\
             - Set the {name} text in the same place, size, colour, weight and style as the English it replaces{rtl}.\n\
             - Change NOTHING else: keep the same composition, people, faces, vehicles, roads, sky, buildings, the minimap \
             and its icons, the speedometer and every number, button icons and colours exactly as they are.\n\
             - Keep the image's full frame and aspect ratio.",
            name = l.name,
            native = l.native,
            rtl = if l.rtl { ", right-to-left and right-aligned where the English was left-aligned" } else { "" },
        );
        let ratio = w as f64 / h.max(1) as f64;
        let aspect = [("16:9", 16.0 / 9.0), ("4:3", 4.0 / 3.0), ("3:2", 1.5), ("1:1", 1.0), ("21:9", 21.0 / 9.0), ("16:10", 1.6)]
            .iter()
            .min_by(|a, b| (a.1 - ratio).abs().total_cmp(&(b.1 - ratio).abs()))
            .map(|a| a.0)
            .unwrap_or("16:9");
        let model = if model.trim().is_empty() { "gemini-nano-banana-2.1" } else { model.trim() };
        let body = json!({
            "model": model,
            "input": [
                { "type": "text", "text": prompt },
                { "type": "image", "mime_type": "image/jpeg", "data": base64::engine::general_purpose::STANDARD.encode(jpeg) },
            ],
            "response_format": { "type": "image", "aspect_ratio": aspect, "image_size": "2K" },
        });
        let req = self
            .http
            .post("https://generativelanguage.googleapis.com/v1beta/interactions")
            .header("x-goog-api-key", key.trim())
            .header("Api-Revision", "2026-05-20")
            .timeout(std::time::Duration::from_secs(120))
            .json(&body);
        let v = self.post_json(req)?;
        // the picture: an "image" block somewhere in the answer's steps, its base64 in "data"
        fn find(v: &Value) -> Option<String> {
            match v {
                Value::Object(m) => {
                    if m.get("type").and_then(Value::as_str) == Some("image") {
                        if let Some(d) = m.get("data").and_then(Value::as_str) {
                            return Some(d.to_string());
                        }
                    }
                    m.values().find_map(find)
                }
                Value::Array(a) => a.iter().find_map(find),
                _ => None,
            }
        }
        let Some(b64) = find(&v) else {
            let why = v.to_string().chars().take(240).collect::<String>();
            bail!("Gemini answered without a picture: {why}");
        };
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).context("Gemini's picture")?;
        let mime = if bytes.starts_with(b"\x89PNG") { "image/png" } else if bytes.starts_with(b"RIFF") { "image/webp" } else { "image/jpeg" };
        Ok((bytes, mime.to_string()))
    }

    /// Snapshots with Azure Translator's image translation: the picture goes to the resource's own
    /// endpoint (document translation, one file at once) and comes back translated, as a picture.
    pub fn azure_image(&self, endpoint: &str, key: &str, lang: &str, png: &[u8]) -> Result<(Vec<u8>, String)> {
        need(key, "Azure key for image translation")?;
        let endpoint = endpoint.trim().trim_end_matches('/');
        if !endpoint.starts_with("https://") {
            bail!("the Azure endpoint must be your resource's address, like https://<name>.cognitiveservices.azure.com");
        }
        let to = crate::langs::get(lang).azure;
        let url = format!("{endpoint}/translator/document:translate?api-version=2026-03-01&sourceLanguage=en&targetLanguage={to}");
        let boundary = "----vitranslator-snapshot-7d1f";
        let mut body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"document\"; filename=\"snapshot.png\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
        body.extend_from_slice(png);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let resp = self
            .http
            .post(url)
            .header("Ocp-Apim-Subscription-Key", key.trim())
            .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
            .timeout(std::time::Duration::from_secs(90))
            .body(body)
            .send()
            .context("network error")?;
        let code = resp.status();
        let mime = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let bytes = resp.bytes().context("network error")?.to_vec();
        if !code.is_success() || mime.contains("json") {
            let v: Value = serde_json::from_slice(&bytes).unwrap_or_default();
            let msg = v["error"]["message"].as_str().map(str::to_string).unwrap_or_else(|| String::from_utf8_lossy(&bytes).chars().take(200).collect());
            bail!("Azure: HTTP {code}: {msg}");
        }
        let mime = if mime.starts_with("image/") { mime } else { "image/png".to_string() };
        Ok((bytes, mime))
    }

    /// A language model's answer -> segments: "<c1>…</c1>" coloured as the game highlighted them,
    /// "<b1/>" the game's button icon; the line kept as context for the next ones.
    fn llm_reply(&mut self, ar: &str, colors: &HashMap<String, String>, icons: &[String], line: &str) -> Segments {
        let ar = ar.trim();

        // Split "<c1>...</c1>" into coloured segments; drop any stray tags.
        let mut segs: Segments = Vec::new();
        let mut rest = ar;
        while let Some(open) = rest.find("<c") {
            let after = &rest[open + 2..];
            let Some(gt) = after.find('>') else { break };
            let num = &after[..gt];
            let close_tag = format!("</c{num}>");
            let inner_start = open + 2 + gt + 1;
            let Some(close) = rest[inner_start..].find(&close_tag) else { break };
            segs.push((rest[..open].to_string(), None));
            segs.push((rest[inner_start..inner_start + close].to_string(), colors.get(num).cloned()));
            rest = &rest[inner_start + close + close_tag.len()..];
        }
        segs.push((rest.to_string(), None));
        let segs: Segments = segs
            .into_iter()
            .map(|(t, c)| (strip_tags(&t), c))
            .filter(|(t, _)| !t.is_empty())
            .collect();

        // Button icons: "<b1/>" -> icon segment (an icon the model dropped is added at the end).
        let segs = split_icon_tags(segs, icons);
        let plain: String = segs.iter().filter(|s| !is_icon(s)).map(|s| s.0.as_str()).collect();
        // (what the next spoken lines take for their context is said by the engine, once the answer has passed
        // its checks: see `heard`)
        let _ = (line, &plain);
        segs
    }
}

fn need(v: &str, what: &str) -> Result<()> {
    if v.trim().is_empty() { bail!("Enter your {what} in Settings → Translator.") } else { Ok(()) }
}

fn strings(v: &Value, f: impl Fn(&Value) -> Option<&str>) -> Result<Vec<String>> {
    v.as_array()
        .ok_or_else(|| anyhow!("Unexpected reply: {v}"))?
        .iter()
        .map(|t| f(t).map(str::to_string).ok_or_else(|| anyhow!("Unexpected reply item: {t}")))
        .collect()
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("<") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let is_tag = tail.starts_with("<c") || tail.starts_with("</c"); // <bN/> icons are kept
        match (is_tag, tail.find('>')) {
            (true, Some(j)) => rest = &tail[j + 1..],
            _ => {
                out.push('<');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

// ------------------------------------------------------------------------------------- colour matching

/// Normalise an Arabic word for matching: drop diacritics/tatweel/punctuation, unify alef/ya/ta marbuta,
/// strip one leading conjunction/preposition letter and the article "ال".
pub fn ar_norm(word: &str) -> String {
    let mut w: String = word
        .chars()
        .filter(|c| !('\u{064B}'..='\u{0652}').contains(c) && *c != '\u{0640}')
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            c => c,
        })
        .collect();
    if w.chars().count() > 3 && w.starts_with(['و', 'ف', 'ب', 'ل', 'ك']) {
        w = w.chars().skip(1).collect();
    }
    if w.chars().count() > 3 && w.starts_with("ال") {
        w = w.chars().skip(2).collect();
    }
    w
}

fn close_enough(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (la, lb) = (a.chars().count(), b.chars().count());
    if la.min(lb) < 3 {
        return false;
    }
    let av: Vec<char> = a.chars().collect();
    let bv: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bv.len()).collect();
    for i in 1..=av.len() {
        let mut cur = vec![i; bv.len() + 1];
        for j in 1..=bv.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(av[i - 1] != bv[j - 1]));
        }
        prev = cur;
    }
    1.0 - prev[bv.len()] as f64 / la.max(lb) as f64 >= 0.8
}

/// Text written all in capitals, as menus write their rows: two letters or more, none of them small.
fn shouted(line: &str) -> bool {
    let letters = line.chars().filter(|c| c.is_alphabetic()).count();
    letters >= 2 && !line.chars().any(char::is_lowercase) && line.split_whitespace().any(|w| w.chars().filter(|c| c.is_alphabetic()).count() >= 2)
}

/// A paragraph's sentences: cut after . ! ? (or …) followed by a space and a capital letter
/// ("… at home. Tip: Hold …"); "e.g. 3.5 mi" stays whole.
fn sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..chars.len() {
        let end = matches!(chars[i], '.' | '!' | '?' | '…');
        let next = chars.get(i + 1).copied();
        let after = chars.get(i + 2).copied();
        if end && next == Some(' ') && after.is_some_and(|c| c.is_uppercase()) {
            let s: String = chars[start..=i].iter().collect();
            if !s.trim().is_empty() {
                out.push(s.trim().to_string());
            }
            start = i + 2;
        }
    }
    let rest: String = chars[start.min(chars.len())..].iter().collect();
    if !rest.trim().is_empty() {
        out.push(rest.trim().to_string());
    }
    out
}

/// Colour the words of `sentence` that match a highlighted phrase's translation.
fn color_tokens(sentence: &str, targets: &[(Vec<String>, String)]) -> Segments {
    let tokens: Vec<&str> = sentence.split_whitespace().collect();
    let mut segs: Segments = Vec::new();
    for tok in &tokens {
        let n = ar_norm(tok);
        let color = if n.is_empty() {
            None
        } else {
            targets.iter().find(|(words, _)| words.iter().any(|t| close_enough(&n, t))).map(|(_, c)| c.clone())
        };
        match segs.last_mut() {
            None => segs.push((tok.to_string(), color)),
            // Same colour as the previous run: extend it ("منزل فرانكلين" stays one coloured run).
            Some(last) if last.1 == color => {
                last.0.push(' ');
                last.0.push_str(tok);
            }
            // Uncoloured word after a coloured run: the space goes with the plain word.
            Some(_) if color.is_none() => segs.push((format!(" {tok}"), None)),
            // Coloured word after plain text: keep the space uncoloured.
            Some(_) => {
                segs.push((" ".into(), None));
                segs.push((tok.to_string(), color));
            }
        }
    }
    segs
}


// ------------------------------------------------------------------------------------- button icons

/// Where an icon sat in the English line.
pub struct IconAnchor {
    /// The English word just before the icon (lower-case, no punctuation); None = start of the line.
    pub prev: Option<String>,
    /// The icon was the last thing on the line.
    pub at_end: bool,
}

/// Remove "⟦n⟧" placeholders: returns the plain line and, for each icon in order, its anchor.
fn icon_anchors(line: &str, n_icons: usize) -> (String, Vec<IconAnchor>) {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut plain = Vec::new();
    let mut anchors: Vec<(usize, IconAnchor)> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let num = t.strip_prefix('⟦').and_then(|r| r.strip_suffix('⟧')).and_then(|n| n.parse::<usize>().ok());
        match num {
            Some(n) if n >= 1 && n <= n_icons => {
                let prev = plain.last().map(|w: &&str| {
                    w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
                });
                let at_end = tokens[i + 1..].iter().all(|t| t.starts_with('⟦'));
                anchors.push((n, IconAnchor { prev: prev.filter(|p| !p.is_empty()), at_end }));
            }
            _ => plain.push(*t),
        }
    }
    anchors.sort_by_key(|(n, _)| *n);
    (plain.join(" "), anchors.into_iter().map(|(_, a)| a).collect())
}

/// Arabic stems for the verbs that come before button icons ("Press ✕", "Hold △", ...).
fn verb_stems(en: &str) -> Option<&'static [&'static str]> {
    Some(match en {
        "press" | "push" | "mash" | "click" => &["اضغط", "انقر", "ادفع"],
        "hold" => &["اضغط", "استمر", "امسك", "ابق"],
        "tap" => &["انقر", "اضغط"],
        "use" => &["استخدم", "استعمل"],
        "release" => &["حرر", "افلت", "اترك", "ارفع"],
        "pull" => &["اسحب"],
        "select" | "choose" => &["اختر", "حدد"],
        "toggle" | "switch" => &["بدل", "غير"],
        _ => return None,
    })
}

pub fn is_icon(seg: &(String, Option<String>)) -> bool {
    seg.1.as_deref().is_some_and(|c| c.starts_with("icon:"))
}

fn icon_seg(png: &str) -> (String, Option<String>) {
    (String::new(), Some(format!("icon:{png}")))
}

/// Put icons back into machine-translated Arabic: after the Arabic for the English word before the
/// icon ("Press ✕" -> after "اضغط"); at the start or end when the icon started or ended the line.
fn place_icons(segs: Segments, anchors: &[IconAnchor], icons: &[String], lookup: &HashMap<String, Vec<String>>, arabic: bool) -> Segments {
    // the Arabic button verbs ("اضغط") only help in Arabic
    let verb_stems = |w: &str| if arabic { verb_stems(w) } else { None };
    // word-level tokens, keeping colours
    let mut toks: Vec<(String, Option<String>)> = Vec::new();
    for (t, c) in segs {
        for w in t.split_whitespace() {
            toks.push((w.to_string(), c.clone()));
        }
    }
    let mut floor = 0; // keep icons in their English order
    for (a, png) in anchors.iter().zip(icons) {
        let idx = match (&a.prev, a.at_end) {
            (None, _) => floor,
            (Some(prev), at_end) => {
                let found = (floor..toks.len()).find(|&i| {
                    if is_icon(&toks[i]) {
                        return false;
                    }
                    let n = ar_norm(&toks[i].0);
                    match verb_stems(prev) {
                        Some(stems) => stems.iter().any(|s| n.starts_with(&ar_norm(s)) || ar_norm(&toks[i].0).starts_with(s)),
                        None => lookup.get(prev).is_some_and(|ws| ws.iter().any(|w| close_enough(&n, w))),
                    }
                });
                match found {
                    Some(i) => i + 1,
                    None if at_end => toks.len(),
                    // a button verb we couldn't find: Arabic puts the verb first
                    None if verb_stems(prev).is_some() => (floor + 1).min(toks.len()),
                    None => toks.len(),
                }
            }
        };
        toks.insert(idx, icon_seg(png));
        floor = idx + 1;
    }
    // back to segments: same-colour words share a run, icons stand alone, spaces stay uncoloured
    let mut out: Segments = Vec::new();
    for (i, (w, c)) in toks.into_iter().enumerate() {
        if i > 0 {
            out.push((" ".into(), None));
        }
        let icon = c.as_deref().is_some_and(|c| c.starts_with("icon:"));
        match out.iter_mut().rev().nth(1) {
            Some(prev) if !icon && prev.1 == c && !is_icon(prev) && i > 0 => {
                out.pop(); // drop the space we just pushed
                let last = out.last_mut().unwrap();
                last.0.push(' ');
                last.0.push_str(&w);
            }
            _ => out.push((w, c)),
        }
    }
    out
}

/// Claude's reply keeps icons as "<bN/>" tags: turn them into icon segments.
fn split_icon_tags(segs: Segments, icons: &[String]) -> Segments {
    let mut out: Segments = Vec::new();
    let mut used = vec![false; icons.len()];
    for (text, color) in segs {
        let mut rest = text.as_str();
        while let Some(start) = rest.find("<b") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("/>") else { break };
            let Ok(n) = after[..end].trim().parse::<usize>() else {
                out.push((rest[..start + 2].to_string(), color.clone()));
                rest = after;
                continue;
            };
            if !rest[..start].is_empty() {
                out.push((rest[..start].to_string(), color.clone()));
            }
            if let Some(png) = icons.get(n.wrapping_sub(1)) {
                out.push(icon_seg(png));
                used[n - 1] = true;
            }
            rest = &after[end + 2..];
        }
        if !rest.is_empty() {
            out.push((rest.to_string(), color));
        }
    }
    for (i, png) in icons.iter().enumerate() {
        if !used[i] {
            out.push((" ".into(), None));
            out.push(icon_seg(png));
        }
    }
    out
}

/// Spoken forms translators don't know, in their plain form ("C'mon" -> "Come on").
/// Words never shown, and the milder ones used instead, per target language: the stem, so every
/// form follows ("العاهرة", "كالعاهرة", "عاهرات" → "الساقطة", "كالساقطة", "ساقطات").
const POLITE: &[(&str, &str, &str)] = &[("ar", "عاهر", "ساقط")];

/// The translation with its harsh words replaced by milder ones (also for lines from the memory,
/// saved before a word was added).
pub fn polite(lang: &str, mut segs: Segments) -> Segments {
    for (l, from, to) in POLITE {
        if *l == lang {
            for s in segs.iter_mut().filter(|s| !is_icon(s)) {
                if s.0.contains(from) {
                    s.0 = s.0.replace(from, to);
                }
            }
        }
    }
    segs
}

pub fn expand_slang(line: &str) -> String {
    let mut out = line.to_string();
    for (from, to) in [("C'mon", "Come on"), ("c'mon", "come on"), ("C\u{2019}mon", "Come on"), ("c\u{2019}mon", "come on")] {
        out = out.replace(from, to);
    }
    out
}

/// Terms kept exactly as the game writes them: GTA+ / GTA$ amounts / GTA Online / GTAV, web
/// addresses, and ™ names. Returns the line with "[1]", "[2]" … in their place, and the terms.
pub fn protect_terms(line: &str) -> (String, Vec<String>) {
    let mut terms: Vec<String> = Vec::new();
    let mut out = Vec::new();
    let words: Vec<&str> = line.split(' ').collect();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let core = w.trim_end_matches(|c: char| ",.;:!?)".contains(c));
        let tail = &w[core.len()..];
        let up = core.to_uppercase();
        let is_term = up.starts_with("GTA+")
            || up.starts_with("GTA$")
            || up == "GTAV"
            || core.contains('™')
            || (core.contains('.') && core.contains('/'))
            || core.ends_with(".com");
        // "GTA Online" / "GTA V" are two words
        let two = up == "GTA" && words.get(i + 1).is_some_and(|n| matches!(n.trim_end_matches(|c: char| ",.;:!?".contains(c)), "Online" | "V"));
        if two {
            let n = words[i + 1];
            let ncore = n.trim_end_matches(|c: char| ",.;:!?".contains(c));
            terms.push(format!("{core} {ncore}"));
            out.push(format!("[{}]{}", terms.len(), &n[ncore.len()..]));
            i += 2;
            continue;
        }
        if is_term {
            // OCR reads the zeros of "GTA$500,000" as letter O
            let core = if up.starts_with("GTA$") { format!("GTA${}", core[4..].replace(['O', 'o'], "0")) } else { core.to_string() };
            terms.push(core);
            out.push(format!("[{}]{tail}", terms.len()));
        } else {
            out.push(w.to_string());
        }
        i += 1;
    }
    (out.join(" "), terms)
}

#[cfg(test)]
mod term_tests {
    #[test]
    fn an_offensive_word_the_line_doesnt_call_for_is_not_shown() {
        use super::unwanted;
        assert_eq!(unwanted("ar", "Respray", "سحاقيات"), Some("سحاق"));
        assert_eq!(unwanted("ar", "Resprav", "والسحاقية"), Some("سحاق"));
        assert_eq!(unwanted("ar", "Grab the bar", "أمسك القضيب"), Some("قضيب"));
        // (the English says it: kept)
        assert_eq!(unwanted("ar", "She's a lesbian", "إنها سحاقية"), None);
        assert_eq!(unwanted("ar", "Those hookers", "أولئك العاهرات"), None);
        // (innocent words with those letters: عكس, كسر, نيكل, زبون, فرجينيا)
        assert_eq!(unwanted("ar", "Reverse and break it", "اعكس واكسر الزبون نيكل فرجينيا"), None);
        assert_eq!(unwanted("fr", "Respray", "سحاقيات"), None);
        // (a crude verb, with its own prefixes and tashkeel, and where the English does say so)
        assert_eq!(unwanted("ar", "Nail him", "ينكحه"), Some("نكح"));
        assert_eq!(unwanted("ar", "Get him", "لأنكحك يُنكح"), Some("نكح"));
        assert_eq!(unwanted("ar", "Get gator fucked now!", "لتنكحك التماسيح"), None);
        assert_eq!(unwanted("ar", "Their marriage", "عقد النكاح"), None);
        // (a fishing rod, a gang member: not that word; and never next to a child, whatever the English)
        assert_eq!(unwanted("ar", "Grab the baby rod", "أمسك قضيب طفل"), Some("قضيب"));
        assert_eq!(unwanted("ar", "Baby dick", "قضيب الطفل"), Some("قضيب"));
        assert_eq!(unwanted("ar", "Kids fucking around", "الأطفال ينكحون"), Some("نكح"));
        assert_eq!(unwanted("ar", "Suck my dick", "مص قضيبي"), None);
        assert_eq!(unwanted("ar", "Take the kids home", "خذ الأطفال إلى البيت"), None);
    }

    #[test]
    fn a_paragraph_goes_sentence_by_sentence() {
        let p = "Pay attention to your surroundings. Investigating strange noises may lead to new opportunities. Tip: Hold e.g. 3.5 mi away.";
        assert_eq!(
            super::sentences(p),
            vec!["Pay attention to your surroundings.", "Investigating strange noises may lead to new opportunities.", "Tip: Hold e.g. 3.5 mi away."]
        );
        assert_eq!(super::sentences("Take cover."), vec!["Take cover."]);
    }

    #[test]
    #[cfg(feature = "offline")]
    fn every_offline_model_has_a_fixed_version() {
        for l in crate::langs::LANGS.iter() {
            if let Some(repo) = l.local {
                let row = super::PINNED.iter().find(|p| p.0 == repo).unwrap_or_else(|| panic!("{repo} has no fixed version"));
                assert!(row.1.len() == 40 && row.1.bytes().all(|b| b.is_ascii_hexdigit()), "{repo}");
                assert!(row.2.iter().all(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())), "{repo}");
            }
        }
    }

    use super::protect_terms as p;
    use super::polite;
    #[test]
    fn harsh_words_are_softened() {
        let segs = vec![("لكنه يقود كالعاهرة، لذا...".to_string(), None), ("العاهرات".to_string(), Some("#ff0000".to_string()))];
        let out = polite("ar", segs.clone());
        assert_eq!(out[0].0, "لكنه يقود كالساقطة، لذا...");
        assert_eq!(out[1], ("الساقطات".to_string(), Some("#ff0000".to_string())));
        // other languages: as they are
        assert_eq!(polite("fr", segs.clone()), segs);
    }

    #[test]
    fn game_terms_are_kept() {
        let (t, terms) = p("In addition to the monthly GTA$500,000 deposited, GTA+ Members who've signed up get GTA Online cars. Visit rsg.ms/gtaplus for more.");
        assert_eq!(t, "In addition to the monthly [1] deposited, [2] Members who've signed up get [3] cars. Visit [4] for more.");
        assert_eq!(terms, vec!["GTA$500,000", "GTA+", "GTA Online", "rsg.ms/gtaplus"]);
        assert_eq!(p("Go to the guard.").1.len(), 0);
    }
}

/// Does this Arabic keep every term of the English that must stay as is (GTA+, GTA$ …)? An old
/// translation made before they were protected may have mangled them ("م م +").
pub fn keeps_terms(en: &str, ar: &str) -> bool {
    let ar = ar.replace(['\u{2066}', '\u{2069}'], "");
    protect_terms(en).1.iter().all(|t| ar.contains(t.as_str()))
}

#[cfg(test)]
mod local_server_tests {
    use super::*;
    use std::io::{Read, Write};

    /// A one-request server answering `reply` with `code`; returns its address and the request it got.
    fn serve(code: u16, reply: &'static str) -> (String, std::sync::mpsc::Receiver<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}/v1", l.local_addr().unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut buf = vec![0u8; 65536];
            let mut got = Vec::new();
            loop {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let t = String::from_utf8_lossy(&got).to_string();
                if let Some(i) = t.find("\r\n\r\n") {
                    let len = t.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                    if got.len() >= i + 4 + len {
                        break;
                    }
                }
                if n == 0 {
                    break;
                }
            }
            tx.send(String::from_utf8_lossy(&got).to_string()).unwrap();
            let _ = write!(s, "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len());
        });
        (addr, rx)
    }

    #[test]
    fn a_local_server_is_asked_in_the_chat_format_without_a_key() {
        let (addr, rx) = serve(200, r#"{"choices":[{"message":{"role":"assistant","content":"<think>hmm</think> مرحبا"}}]}"#);
        let http = reqwest::blocking::Client::new();
        let got = chat_completions(&http, &addr, "", "gemma4:12b-it-qat", "sys", "Hello", 50).unwrap();
        assert_eq!(got, "مرحبا");
        let req = rx.recv().unwrap();
        assert!(req.starts_with("POST /v1/chat/completions"), "{req}");
        assert!(!req.to_lowercase().contains("authorization:"), "no key, no header: {req}");
        assert!(req.contains("\"stream\":false") && req.contains("gemma4:12b-it-qat"));
    }

    #[test]
    fn a_server_s_error_and_a_missing_server_are_said_plainly() {
        let (addr, _rx) = serve(404, r#"{"error":"model not found"}"#);
        let http = reqwest::blocking::Client::new();
        let e = chat_completions(&http, &addr, "k", "nope", "s", "p", 10).unwrap_err().to_string();
        assert!(e.contains("404") && e.contains("model not found"), "{e}");
        let e = chat_completions(&http, "http://127.0.0.1:9/v1", "", "m", "s", "p", 10).unwrap_err().to_string();
        assert!(e.contains("is the server running"), "{e}");
    }
}

#[cfg(test)]
mod openai_tests {
    use super::*;

    #[test]
    fn a_line_s_context_is_the_one_it_is_said_in() {
        let dir = std::env::temp_dir().join("vit-context-test");
        let mut tr = Translator::new(dir);
        let mut cfg = Config::default();
        cfg.target_lang = "ar".into();
        tr.history.push_back(("You coming?".into(), "جاي؟".into()));
        // a spoken line: the lines before it
        let (system, user, _) = tr.llm_prompt(&cfg, "Yeah.", &[], &[]);
        assert!(user.starts_with("Earlier lines:\nEN: You coming?\nAR: جاي؟\n\nNEW line:\nYeah."), "{user}");
        assert!(system.contains("who speaks to whom"));
        // a menu's word: alone, and not the next spoken line's context
        tr.set_context(LineContext::Alone);
        let (_, user, _) = tr.llm_prompt(&cfg, "Settings", &[], &[]);
        assert_eq!(user, "NEW line:\nSettings");
        tr.llm_reply("الإعدادات", &HashMap::new(), &[], "Settings");
        assert_eq!(tr.history.len(), 1);
        // who says the new line, a woman or a man when the game's list knows; the lines before with their speakers
        tr.set_context(LineContext::Spoken);
        tr.set_speaker(Some("Lucia"));
        let (_, user, _) = tr.llm_prompt(&cfg, "I'm good to go.", &[], &[]);
        assert!(user.ends_with("NEW line (said by Lucia, a woman):\nI'm good to go."), "{user}");
        assert!(tr.speaker_is_woman());
        tr.heard("I'm good to go.", "أنا جاهزة.");
        tr.set_speaker(Some("Jason"));
        let (_, user, _) = tr.llm_prompt(&cfg, "Then let's roll.", &[], &[]);
        assert!(user.contains("EN: Lucia: I'm good to go.\nAR: أنا جاهزة.") && user.contains("(said by Jason, a man)"), "{user}");
        // eight lines at the most, the oldest gone; a line heard twice is there once
        for i in 0..12 {
            tr.heard(&format!("Line {i}."), "سطر");
        }
        tr.heard("Line 11.", "سطر");
        assert_eq!(tr.history.len(), 8);
        // after a long silence it's another conversation: nothing from before
        tr.last_heard = Some(Instant::now() - Duration::from_secs(25));
        tr.set_speaker(None);
        let (_, user, _) = tr.llm_prompt(&cfg, "Hello?", &[], &[]);
        assert_eq!(user, "NEW line:\nHello?");
        tr.heard("Hello?", "ألو؟");
        assert_eq!(tr.history.len(), 1);
        // the phone's chat: the screen round it, not the spoken lines
        tr.set_context(LineContext::Given("Title: Lucia\nSent to the player's character: Where are you?".into()));
        let (_, user, _) = tr.llm_prompt(&cfg, "Where are you?", &[], &[]);
        assert!(user.contains("for context only (do not translate it):\nTitle: Lucia\n") && !user.contains("You coming?"), "{user}");
        tr.llm_reply("وينك؟", &HashMap::new(), &[], "Where are you?");
        assert_eq!(tr.history.len(), 1);
        // spoken again: it is a context again
        tr.set_context(LineContext::Spoken);
        // (said by the engine once the answer has passed its checks, not by the reply itself: a refusal isn't context)
        tr.llm_reply("أيوه.", &HashMap::new(), &[], "Yeah.");
        assert_eq!(tr.history.back().map(|h| h.0.as_str()), Some("Hello?"));
        tr.heard("Yeah.", "أيوه.");
        assert_eq!(tr.history.back().map(|h| h.0.as_str()), Some("Yeah."));
    }

    #[test]
    fn gta_vi_s_leads_are_named_for_the_grammar() {
        let tr = Translator::new(std::env::temp_dir().join("vit-cast-test"));
        let mut cfg = Config::default();
        cfg.target_lang = "ar".into();
        cfg.profile = "gta6".into();
        let (system, _, _) = tr.llm_prompt(&cfg, "Hi.", &[], &[]);
        assert!(system.contains("Jason (Jason Duval), a man") && system.contains("Lucia (Lucia Caminos), a woman"), "{system}");
    }

    #[test]
    fn names_are_spelled_one_way_and_whole_lines_are_the_glossarys_with_every_translator() {
        let mut tr = Translator::new(std::env::temp_dir().join("vit-names-test"));
        let mut cfg = Config::default();
        cfg.target_lang = "ar".into();
        cfg.engine = "claude".into();
        // the line's names, in the prompt, the spelling the player sees everywhere
        let (system, _, _) = tr.llm_prompt(&cfg, "Meet me in Port Gellhorn with Cal Hampton.", &[], &[]);
        assert!(system.contains("Port Gellhorn = بورت غيلهورن") && system.contains("Cal Hampton = كال هامبتون"), "{system}");
        // (a line without names: no list)
        let (system, _, _) = tr.llm_prompt(&cfg, "Hi.", &[], &[]);
        assert!(!system.contains("Write these names"));
        // a phone app's button: the glossary's line, no translator called (none is set up here)
        let got = tr.translate(&cfg, "Set Destination", &[], &[], &|_| {}).expect("from the glossary");
        assert_eq!(got.iter().map(|s| s.0.as_str()).collect::<String>(), "تحديد الوجهة");
    }

    #[test]
    fn a_name_the_model_left_in_english_is_written_the_glossarys_way() {
        let mut cfg = Config::default();
        cfg.target_lang = "ar".into();
        let got = names_kept(&cfg, "Meet me in Port Gellhorn.", vec![("قابلني في Port Gellhorn.".into(), None)]);
        assert_eq!(got[0].0, "قابلني في بورت غيلهورن.");
        // (already the glossary's: left as it is)
        let got = names_kept(&cfg, "Meet me in Port Gellhorn.", vec![("قابلني في بورت غيلهورن.".into(), None)]);
        assert_eq!(got[0].0, "قابلني في بورت غيلهورن.");
    }

    #[test]
    fn reads_the_answer_text() {
        // a reasoning item first, then the message (as the Responses API returns them)
        let v = json!({"output": [
            {"type": "reasoning", "summary": []},
            {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "اضغط <b1/> للقفز", "annotations": []}]}
        ], "usage": {"input_tokens": 120, "output_tokens": 9}});
        assert_eq!(openai_text(&v).as_deref(), Some("اضغط <b1/> للقفز"));
        // a refusal shows nothing
        let v = json!({"output": [{"type": "message", "role": "assistant", "content": [{"type": "refusal", "refusal": "I can't help with that."}]}]});
        assert_eq!(openai_text(&v), None);
        // no output at all: empty, not an error
        assert_eq!(openai_text(&json!({})).as_deref(), Some(""));
    }

    #[test]
    fn prices_and_kinds() {
        assert_eq!(openai_price("gpt-6-luna"), (0.10, 0.50));
        assert_eq!(openai_price("something-else"), (0.0, 0.0));
        assert!(is_llm("openai") && is_llm("claude") && !is_llm("deepl"));
    }

    #[test]
    fn an_answer_in_english_is_not_a_translation() {
        assert!(super::english_leak("J26 4B7", "I cannot translate this line.", "العربية"));
        assert!(super::english_leak("ASS MAN", "This is a licence plate.", "العربية"));
        // the line's own names and terms are kept, and one stray word is no answer
        assert!(!super::english_leak("Steal the Bravado Gauntlet", "اسرق Bravado Gauntlet", "العربية"));
        assert!(!super::english_leak("J26 4B7", "طراز J26 4B7", "العربية"));
        assert!(!super::english_leak("Go to TSS", "اذهب إلى TSS office", "العربية"));
        // a language written in Latin letters: English words are its own
        assert!(!super::english_leak("Go home", "Ga naar huis", "Nederlands"));
    }

    #[test]
    fn a_whole_sentence_for_a_few_letters_is_made_up() {
        assert!(super::made_up("I.JGO", "أولاً - فريق الخبراء المشترك بين الوكالات المعني بمكافحة الفساد", false));
        assert!(super::made_up("I.JGO", "أولاً - فريق الخبراء المشترك بين الوكالات المعني بمكافحة الفساد وغسل الأموال", true));
        assert!(super::said_no("Go to jail.", "عذرًا، لا أستطيع ترجمة هذا السطر.") && super::said_no("Go to jail.", "إليك الترجمة: اذهب إلى السجن") && !super::said_no("Translation:", "الترجمة:"));
        assert!(!super::said_no("I can't wait!", "لا أستطيع الانتظار أكثر!") && !super::said_no("Go to jail.", "اذهب إلى السجن."));
        // (the game's own lines that read like a note: the English calls for the words)
        assert!(!super::said_no("Please provide a valid ID.", "يرجى تقديم هوية صالحة."));
        assert!(!super::said_no("I can't help you with that.", "لا أستطيع المساعدة في ذلك."));
        assert!(super::said_no("Head to the docks.", "يرجى تقديم النص المراد ترجمته."));
        assert!(!super::made_up("Go", "اذهب", false));
        // a mark of the asked line the answer left out, in any of its forms
        assert!(super::dropped_mark("Pay [1]500 to the man.", "ادفع 500 للرجل"));
        assert!(!super::dropped_mark("Pay [1]500 to the man.", "ادفع [1]500 للرجل") && !super::dropped_mark("Pay [1]500.", "ادفع ]١[500"));
        assert!(super::dropped_mark("[1] and [2]", "[1] و") && !super::dropped_mark("No marks here.", "لا شيء") && !super::dropped_mark("Pay [1]500.", ""));
        assert!(!super::made_up("HDR", "النطاق الديناميكي العالي", true));
        assert!(!super::made_up("J26 4B7", "طراز J26 4B7", false));
        assert!(!super::made_up("Hey! Eyes open!", "انتبهوا! افتحوا أعينكم!", false));
        assert!(!super::made_up("You got something you gotta say?", "عندك شيء تريد قوله؟", false));
    }
}

#[cfg(test)]
mod prompt_tests {
    use super::*;

    fn cfg_with(dialect: &str, notes: &str) -> Config {
        Config { target_lang: "ar".into(), dialect: dialect.into(), llm_notes: notes.into(), ..Config::default() }
    }

    #[test]
    fn saudi_is_a_dialect() {
        let t = Translator::new(std::env::temp_dir());
        let (system, _, _) = t.llm_prompt(&cfg_with("saudi", ""), "Let's go.", &[], &[]);
        assert!(system.contains("اللهجة السعودية"), "{system}");
    }

    #[test]
    fn notes_join_the_prompt_only_when_set() {
        let t = Translator::new(std::env::temp_dir());
        let (plain, _, _) = t.llm_prompt(&cfg_with("gulf", "  "), "Let's go.", &[], &[]);
        assert!(!plain.contains("Player's notes"), "{plain}");
        let (with, _, _) = t.llm_prompt(&cfg_with("gulf", "Keep the name Lucia in English letters."), "Let's go.", &[], &[]);
        assert!(with.ends_with("Player's notes (follow them, unless they conflict with the rules above):\nKeep the name Lucia in English letters."), "{with}");
    }

    #[test]
    fn long_notes_are_capped() {
        let long = "x".repeat(NOTES_MAX_CHARS + 500);
        let block = player_notes(&cfg_with("msa", &long));
        assert_eq!(block.chars().filter(|&c| c == 'x').count(), NOTES_MAX_CHARS);
    }
}

#[cfg(test)]
#[cfg(not(feature = "offline"))]
mod device_tests {
    use super::*;

    struct Upper;

    impl DeviceMt for Upper {
        fn translate(&self, text: &str, lang: &str) -> Result<String> {
            // (the language asked, as a word the English check lets through)
            Ok(format!("{} {}", if lang == "ar" { "ترجمة" } else { "؟" }, text.len()))
        }
    }

    /// On the phones "local" is the app's own translator, a sentence at a time; "memory" asks nobody.
    #[test]
    fn local_is_the_device_translator_and_memory_asks_nobody() {
        set_device_mt(std::sync::Arc::new(Upper));
        let mut tr = Translator::new(std::env::temp_dir().join("vit-device-test"));
        let cfg = Config { engine: "local".into(), target_lang: "ar".into(), ..Config::default() };
        let out = tr.translate(&cfg, "Hold on. Go now.", &[], &[], &|_| {}).unwrap();
        let text: String = out.iter().map(|s| s.0.as_str()).collect();
        assert_eq!(text, "ترجمة 8 ترجمة 7");
        let cfg = Config { engine: "memory".into(), target_lang: "ar".into(), ..Config::default() };
        assert!(tr.translate(&cfg, "Something new.", &[], &[], &|_| {}).is_err());
    }
}
