//! The status board: four lights at the top of the window — the stream, the reading, the translator, the
//! Mac — each green, yellow or red with one reason and, where there is one, a fix a click away. Worked out
//! here from what the app already measures (the health panel's figures), so the player need not read them.

use serde_json::{json, Value};

/// One light: `level` "ok" | "warn" | "bad" | "off" (nothing to judge yet), `why` a key the window has a
/// sentence for, `fix` a key of a button it can offer (or null), `detail` the figure behind it.
fn light(id: &str, level: &str, why: &str, fix: Option<&str>, detail: String) -> Value {
    json!({ "id": id, "level": level, "why": why, "fix": fix, "detail": detail })
}

/// `health`: main.rs's `health_json`; `ps`: ps5.rs's status; `apple`: the Apple translator's state for the
/// target language; `rss_mb`: this app's memory.
pub fn board(health: &Value, ps: &Value, apple: &str, rss_mb: Option<u64>) -> Value {
    let num = |v: &Value| v.as_f64().unwrap_or(0.0);
    let mut out = Vec::new();

    // the stream: the PS5 linked, the network's own advice, the decoder fallen back to the processor
    let advice = health["network"]["advice"].as_array().map(|a| a.len()).unwrap_or(0);
    let decoder = health["decoder"].as_str().unwrap_or("");
    out.push(if ps["port_busy"] == true {
        // (before anything else: with the port taken there is no picture whatever the PS5 does)
        light("stream", "bad", "port_busy", Some("restart"), String::new())
    } else if ps["console"].is_null() {
        light("stream", "off", "no_ps5", Some("link_ps5"), String::new())
    } else if !ps["error"].as_str().unwrap_or("").is_empty() {
        light("stream", "bad", "ps5_error", Some("link_ps5"), ps["error"].as_str().unwrap_or("").chars().take(160).collect())
    } else if decoder.is_empty() {
        // (linked, its picture not playing: nothing to judge, and not "fine")
        light("stream", "off", "not_streaming", None, String::new())
    } else if advice > 0 {
        light("stream", "warn", "network", None, health["network"]["advice"][0].as_str().unwrap_or("").to_string())
    } else if decoder.to_lowercase().contains("openh264") {
        light("stream", "warn", "soft_decoder", None, decoder.to_string())
    } else {
        light("stream", "ok", "stream_ok", None, decoder.to_string())
    });

    // the reading: how long a read takes, and the stalls the watchdog told
    let read = &health["perf"]["read"];
    out.push(if read.is_null() {
        light("read", "off", "not_reading", None, String::new())
    } else if num(&read["avg"]) > 600.0 {
        light("read", "bad", "read_slow", Some("perf_light"), format!("{} ms", num(&read["avg"])))
    } else if num(&read["avg"]) > 250.0 {
        light("read", "warn", "read_slow", Some("perf_light"), format!("{} ms", num(&read["avg"])))
    } else {
        light("read", "ok", "read_ok", None, format!("{} ms", num(&read["avg"])))
    });

    // the translator: the one chosen, Apple's language pack, its delay
    let engine = health["engine"].as_str().unwrap_or("");
    let tr = &health["perf"]["translate"];
    out.push(if engine == "apple" && apple != "installed" {
        light("translator", "bad", "apple_pack", Some("apple_get"), engine.to_string())
    } else if !tr.is_null() && num(&tr["avg"]) > 2500.0 {
        light("translator", "bad", "translate_slow", Some("translator"), format!("{engine} · {} ms", num(&tr["avg"])))
    } else if !tr.is_null() && num(&tr["avg"]) > 1200.0 {
        light("translator", "warn", "translate_slow", Some("translator"), format!("{engine} · {} ms", num(&tr["avg"])))
    } else {
        light("translator", "ok", "translator_ok", None, if tr.is_null() { engine.to_string() } else { format!("{engine} · {} ms", num(&tr["avg"])) })
    });

    // the Mac: this app's memory (the second reader's models are the big part of it)
    out.push(match rss_mb {
        None => light("system", "off", "no_memory_figure", None, String::new()),
        Some(m) if m > 3000 => light("system", "bad", "memory_high", Some("restart"), format!("{m} MB")),
        Some(m) if m > 1800 => light("system", "warn", "memory_high", None, format!("{m} MB")),
        Some(m) => light("system", "ok", "system_ok", None, format!("{m} MB")),
    });
    Value::Array(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level<'a>(b: &'a Value, id: &str) -> (&'a str, &'a str) {
        let l = b.as_array().unwrap().iter().find(|l| l["id"] == id).unwrap();
        (l["level"].as_str().unwrap(), l["why"].as_str().unwrap())
    }

    #[test]
    fn each_light_and_its_reason() {
        let ps = json!({ "console": { "name": "PS5-042" } });
        // all well
        let h = json!({ "engine": "apple", "decoder": "VideoToolbox", "network": { "advice": [] }, "perf": { "read": { "avg": 40.0 }, "translate": { "avg": 300.0 } }, "watchdog": { "stalls": {} } });
        let b = board(&h, &ps, "installed", Some(900));
        assert_eq!((level(&b, "stream"), level(&b, "read"), level(&b, "translator"), level(&b, "system")), (("ok", "stream_ok"), ("ok", "read_ok"), ("ok", "translator_ok"), ("ok", "system_ok")));
        // Apple's language pack missing: red, with the download a click away
        let b = board(&h, &ps, "supported", Some(900));
        assert_eq!(level(&b, "translator"), ("bad", "apple_pack"));
        assert_eq!(b[2]["fix"], "apple_get");
        // the picture's port taken by another program: red, whatever else
        assert_eq!(level(&board(&h, &json!({ "console": { "name": "PS5-042" }, "port_busy": true }), "installed", Some(100)), "stream"), ("bad", "port_busy"));
        // linked but its picture not playing: off; an error of the connection: red
        let idle = json!({ "engine": "claude", "decoder": "", "network": { "advice": ["Use a cable"] } });
        assert_eq!(level(&board(&idle, &ps, "installed", Some(100)), "stream"), ("off", "not_streaming"));
        assert_eq!(level(&board(&h, &json!({ "console": { "name": "PS5-042" }, "error": "The PS5 refused the connection" }), "installed", Some(100)), "stream"), ("bad", "ps5_error"));
        // no PS5 linked, nothing read yet, no memory figure: off, not red
        let b = board(&json!({ "engine": "claude" }), &json!({ "console": null }), "missing", None);
        assert_eq!((level(&b, "stream").0, level(&b, "read").0, level(&b, "translator").0, level(&b, "system").0), ("off", "off", "ok", "off"));
        // the network's advice, a slow reader, a slow translator, memory high
        let h = json!({ "engine": "claude", "decoder": "VideoToolbox", "network": { "advice": ["Use a cable"] }, "perf": { "read": { "avg": 700.0 }, "translate": { "avg": 3000.0 } }, "watchdog": { "stalls": { "translator_slow": 9 } } });
        let b = board(&h, &ps, "installed", Some(3500));
        assert_eq!((level(&b, "stream"), level(&b, "read"), level(&b, "translator"), level(&b, "system")), (("warn", "network"), ("bad", "read_slow"), ("bad", "translate_slow"), ("bad", "memory_high")));
        // the processor's decoder: a warning
        let h = json!({ "engine": "claude", "decoder": "OpenH264 (software)", "network": { "advice": [] } });
        assert_eq!(level(&board(&h, &ps, "installed", Some(100)), "stream"), ("warn", "soft_decoder"));
    }
}
