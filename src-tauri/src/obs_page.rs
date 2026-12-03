//! The Arabic as a web page for an OBS Browser Source: http://127.0.0.1:<port>/obs
//!
//! The page has a transparent background and draws only the Arabic (subtitles, instructions, the
//! Mission Failed page) where the overlays would, sized to the page — so stacked over the capture
//! card in an OBS scene it lands on the game picture. It polls /state ~10 times a second.
//! Listens on 127.0.0.1 only: nothing outside this PC can reach it.

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::AppHandle;

use crate::capture::Shared;
use crate::config::Config;

// (the HTTP pieces are the core's, shared with its TV page server)
pub(crate) use vi_translator_core::net::{Slot, read_request, respond};
#[cfg(test)]
use vi_translator_core::net::{MAX_CONNECTIONS, Request};
// (what the overlays show: also the core's, for the TV page)
pub(crate) use vi_translator_core::live::overlay_state;

/// The app's own window, as the origin of its requests (Windows; macOS and Linux).
fn app_origin(origin: &str) -> bool {
    matches!(origin, "http://tauri.localhost" | "https://tauri.localhost" | "tauri://localhost")
}

fn state_json(cfg: &Mutex<Config>, shared: &Shared) -> Vec<u8> {
    let mut v = overlay_state(cfg, shared);
    // the OBS output switched off on the Play screen: the page draws nothing until it's on again
    if !cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).obs_overlays {
        v["overlays"] = serde_json::Value::Bool(false);
    }
    let extra = serde_json::json!({
        // for troubleshooting
        "status": shared.status.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone(),
        "frame": shared.latest().map(|f| [f.w, f.h, f.seq as u32]),
        "preview": {
            "clients": shared.preview_clients.load(std::sync::atomic::Ordering::Relaxed),
            "paused": shared.preview_paused.load(std::sync::atomic::Ordering::Relaxed),
            "raw": shared.preview_raw.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().map(|f| [f.w, f.h]),
            "jpeg_seq": shared.preview_seq.load(std::sync::atomic::Ordering::Relaxed),
        },
    });
    if let (Some(o), serde_json::Value::Object(e)) = (v.as_object_mut(), extra) {
        o.extend(e);
    }
    serde_json::to_vec(&v).unwrap_or_default()
}

/// Addressed to this PC by its own name.
fn host_ok(host: &str, port: u16) -> bool {
    [format!("127.0.0.1:{port}"), format!("localhost:{port}"), format!("[::1]:{port}")].iter().any(|h| h == host)
}

fn handle(app: &AppHandle, cfg: &Mutex<Config>, shared: &Shared, s: TcpStream, port: u16) {
    let Some(req) = read_request(&s) else { return };
    handle_request(app, cfg, shared, s, port, req)
}

fn handle_request(app: &AppHandle, cfg: &Mutex<Config>, shared: &Shared, s: TcpStream, port: u16, req: vi_translator_core::net::Request) {
    // Only requests addressed to this PC by its own name (OBS, the app's window): a website that
    // points its own domain name here (DNS rebinding) gets nothing.
    if !host_ok(&req.host, port) {
        return respond(s, "403 Forbidden", "text/plain", b"not allowed");
    }
    if req.path == "/preview" || req.path == "/preview.jpg" {
        // (frame after frame on the same connection while the window keeps asking; anything else
        // asked on it is answered as usual, and closes it)
        let (mut s, mut req) = (s, req);
        loop {
            let origin = app_origin(&req.origin).then_some(req.origin.clone());
            if !preview_frame(shared, &mut s, &req.query, origin.as_deref()) {
                return;
            }
            let Some(next) = read_request(&s) else { return };
            if next.path != "/preview" && next.path != "/preview.jpg" || !host_ok(&next.host, port) {
                return handle_request(app, cfg, shared, s, port, next);
            }
            req = next;
        }
    }
    let path = req.path.as_str();
    match path {
        "/state" => respond(s, "200 OK", "application/json; charset=utf-8", &state_json(cfg, shared)),
        "/preview.mjpg" => stream_preview(shared, s),
        "/" | "/obs" => serve_asset(app, s, "obs.html"),
        p if !p.contains("..") => serve_asset(app, s, p.trim_start_matches('/')),
        _ => respond(s, "404 Not Found", "text/plain", b"not found"),
    }
}

/// The app's live preview, one frame per request: `/preview?after=<seq>` answers with the newest
/// preview frame once there is one other than `seq` (waiting up to a second; 204 if none came), its
/// number in `X-Seq`. The window asks for the next frame only after showing this one, so frames can
/// never queue up on the way and the picture is never behind (an MJPEG stream, by contrast, keeps
/// sending, and if the window draws a little slower the extra frames pile up in the connection).
///
/// The frame is either a JPEG, or a raw frame the window turns into colour on the GPU like OBS does:
/// a capture card's own YUY2 (`application/x-yuy2`) or the PS5's planes (`application/x-i420`, with
/// `X-Stretch: 1` for its levels), size and colour standard in headers. No encoding or decoding on
/// the way.
///
/// The connection stays open for the next frame (keep-alive): a frame is a request, and a new
/// connection for each, 60 a second, cost the window's network process as much as the frame.
fn preview_frame(shared: &Shared, s: &mut TcpStream, query: &str, origin: Option<&str>) -> bool {
    let after: u64 = query.split('&').find_map(|kv| kv.strip_prefix("after=")).and_then(|v| v.parse().ok()).unwrap_or(0);
    // (the picture is for the app's own window: no other website may read it)
    let expose = match origin {
        Some(o) => format!("Access-Control-Allow-Origin: {o}\r\nVary: Origin\r\nAccess-Control-Expose-Headers: X-Seq, X-Time, X-Width, X-Height, X-Matrix, X-Range, X-Stretch\r\n"),
        None => String::new(),
    };
    let start = std::time::Instant::now();
    let mut heard = crate::capture::wait_ring(u64::MAX, Duration::ZERO);
    loop {
        shared.mark_preview_pulled();
        let jpeg = shared.preview_jpeg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let yuv = shared.preview_yuv.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        // the newer of the two (the source may have changed from one kind to the other)
        let yuv_newer = match (&jpeg, &yuv) {
            (Some((j, _)), Some((y, _))) => y > j,
            (None, Some(_)) => true,
            _ => false,
        };
        if yuv_newer {
            if let Some((seq, f)) = yuv.filter(|(seq, _)| *seq != after) {
                let kind = match f.layout {
                    crate::capture::YuvLayout::Yuy2 => "application/x-yuy2",
                    crate::capture::YuvLayout::I420 => "application/x-i420",
                };
                // (when the frame was made: the window moves the phone's Arabic with this picture)
                let at = crate::capture::time_of(&shared.preview_times, seq).unwrap_or(0);
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nX-Seq: {seq}\r\nX-Time: {at}\r\nX-Width: {}\r\nX-Height: {}\r\nX-Matrix: {}\r\nX-Range: {}\r\nX-Stretch: {}\r\nCache-Control: no-store\r\n{expose}Connection: keep-alive\r\n\r\n",
                    f.data.len(),
                    f.w,
                    f.h,
                    if f.color.bt709 { "709" } else { "601" },
                    if f.color.full_range { "full" } else { "limited" },
                    u8::from(f.stretch),
                );
                let _ = s.set_nodelay(true);
                shared.preview_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return s.write_all(head.as_bytes()).and_then(|_| s.write_all(&f.data)).is_ok();
            }
        } else if let Some((seq, jpeg)) = jpeg.filter(|(seq, _)| *seq != after) {
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nX-Seq: {seq}\r\nCache-Control: no-store\r\n{expose}Connection: keep-alive\r\n\r\n",
                jpeg.len()
            );
            let _ = s.set_nodelay(true);
            shared.preview_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return s.write_all(head.as_bytes()).and_then(|_| s.write_all(&jpeg)).is_ok();
        }
        if start.elapsed() >= Duration::from_secs(1) {
            let head = format!("HTTP/1.1 204 No Content\r\nCache-Control: no-store\r\n{expose}Content-Length: 0\r\nConnection: keep-alive\r\n\r\n");
            return s.write_all(head.as_bytes()).is_ok();
        }
        // (until the next picture is there, not a look every 3 ms)
        heard = crate::capture::wait_ring(heard, Duration::from_millis(50));
    }
}

/// The live preview as an MJPEG stream (an <img> plays it natively): each new preview JPEG is
/// sent as one part. Preview frames are only made while at least one stream is open.
fn stream_preview(shared: &Shared, mut s: TcpStream) {
    use std::sync::atomic::Ordering;
    let head = "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary=frame\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    if s.write_all(head.as_bytes()).is_err() {
        return;
    }
    let _ = s.set_nodelay(true);
    shared.preview_clients.fetch_add(1, Ordering::Relaxed);
    let mut sent = 0u64;
    let mut sent_at = std::time::Instant::now();
    loop {
        // a new frame — or, when the picture hasn't changed for a second (a still game screen), the
        // same one again: keeps the picture there and notices a closed viewer
        let next = shared
            .preview_jpeg
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .filter(|(seq, _)| *seq != sent || sent_at.elapsed() >= Duration::from_secs(1));
        match next {
            Some((seq, jpeg)) => {
                sent = seq;
                sent_at = std::time::Instant::now();
                let part = format!("--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n", jpeg.len());
                if s.write_all(part.as_bytes()).and_then(|_| s.write_all(&jpeg)).and_then(|_| s.write_all(b"\r\n")).is_err() {
                    break; // the picture was closed
                }
            }
            None => std::thread::sleep(Duration::from_millis(4)),
        }
    }
    shared.preview_clients.fetch_sub(1, Ordering::Relaxed);
}

/// Files of the app's own UI (the page, common.js, fonts), from inside the executable.
pub(crate) fn serve_asset(app: &AppHandle, s: TcpStream, path: &str) {
    match app.asset_resolver().get(path.to_string()) {
        Some(a) => respond(s, "200 OK", a.mime_type(), a.bytes()),
        None => respond(s, "404 Not Found", "text/plain", b"not found"),
    }
}

/// The port the picture is served from could not be opened at start (another program has it).
pub static PORT_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The port the picture is really served from (0 until it is open): the one in the settings, or the first free
/// one of the few after it when another program has that one.
pub static PORT_USED: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);
const PORTS_TRIED: u16 = 5;

/// The first port from `port` on that can be opened on this computer alone, with its number.
pub fn first_free(port: u16) -> Option<(TcpListener, u16)> {
    // (not the very next ports: the home-network page and the TV's are there by default — ten on, then one by one)
    std::iter::once(0u16).chain(10..10 + PORTS_TRIED - 1).filter_map(|i| port.checked_add(i)).find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok().map(|l| (l, p)))
}

/// The port to ask the picture of: the one in use once the page is up, the settings' until then.
pub fn port_in_use(wanted: u16) -> u16 {
    match PORT_USED.load(std::sync::atomic::Ordering::Relaxed) {
        0 => wanted,
        p => p,
    }
}

pub fn run(app: AppHandle, cfg: Arc<Mutex<Config>>, shared: Arc<Shared>) {
    let wanted = cfg.lock().unwrap_or_else(std::sync::PoisonError::into_inner).obs_page_port;
    // (the PS5's picture and the OBS page are served from this port: taken by another program — or a second
    // Barqawi left open — the window stayed black with nothing said. Now the next free port is taken, and the window
    // told which; with none of them free, the status light says so, see board.rs)
    let Some((listener, port)) = first_free(wanted) else {
        vi_translator_core::vlog!("OBS page: port {wanted} and the {} after it are all taken", PORTS_TRIED - 1);
        PORT_BUSY.store(true, std::sync::atomic::Ordering::Relaxed);
        return;
    };
    if port != wanted {
        vi_translator_core::vlog!("OBS page: port {wanted} is taken; serving on {port}");
    }
    PORT_USED.store(port, std::sync::atomic::Ordering::Relaxed);
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    for s in listener.incoming().flatten() {
        // (too many at once: the newest waits for nothing, it's closed)
        let Some(slot) = Slot::take(&ACTIVE) else { continue };
        let (app, cfg, shared) = (app.clone(), cfg.clone(), shared.clone());
        std::thread::spawn(move || {
            let _slot = slot;
            handle(&app, &cfg, &shared, s, port);
        });
    }
}

#[cfg(test)]
mod tests {
    /// The picture's port taken by another program: the next free one is used, and with every one of them taken
    /// there is none (the status light then says so).
    #[test]
    fn the_next_free_port_when_the_first_is_taken() {
        // (a port the system picks, so the test never meets a port in real use)
        let held = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let taken = held.local_addr().unwrap().port();
        if taken > u16::MAX - 20 {
            return;
        }
        let (other, port) = super::first_free(taken).expect("a free port after the taken one");
        assert!(port >= taken + 10 && port < taken + 10 + super::PORTS_TRIED, "{taken} taken, {port} opened");
        drop(other);
        assert_eq!(super::port_in_use(taken), match super::PORT_USED.load(std::sync::atomic::Ordering::Relaxed) { 0 => taken, p => p });
        let (again, same) = super::first_free(port).expect("free again");
        assert_eq!(same, port);
        drop(again);
    }

    use super::*;

    fn request(raw: &[u8]) -> Option<Request> {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        c.write_all(raw).unwrap();
        let (s, _) = l.accept().unwrap();
        read_request(&s)
    }

    #[test]
    fn reads_the_target_host_and_origin() {
        let r = request(b"GET /preview?after=7 HTTP/1.1
Host: 127.0.0.1:8790
ORIGIN: http://tauri.localhost
X-Other: y

").unwrap();
        assert_eq!((r.path.as_str(), r.query.as_str(), r.host.as_str(), r.origin.as_str()), ("/preview", "after=7", "127.0.0.1:8790", "http://tauri.localhost"));
        assert!(app_origin(&r.origin));
        assert!(!app_origin("http://evil.example") && !app_origin("null") && !app_origin(""));
    }

    #[test]
    fn reads_a_small_body_and_the_vit_header() {
        let r = request(b"POST /vit-tv/offer HTTP/1.1\r\nHost: 192.168.1.5:8791\r\nX-VIT: 1\r\nContent-Length: 7\r\n\r\n{\"a\":1}").unwrap();
        assert_eq!((r.method.as_str(), r.path.as_str(), r.vit, r.body.as_slice()), ("POST", "/vit-tv/offer", true, &b"{\"a\":1}"[..]));
        let r = request(b"POST /x HTTP/1.1\r\nContent-Length: 99999\r\n\r\nabc").unwrap();
        assert!(!r.vit && r.body.is_empty(), "too long: not read");
    }

    #[test]
    fn a_huge_request_is_cut_short() {
        // a header with no end: read up to 8 KB, then given up (no unbounded memory)
        let mut raw = b"GET / HTTP/1.1
Host: 127.0.0.1:1
X: ".to_vec();
        raw.extend(std::iter::repeat_n(b'a', 64 * 1024));
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let mut c = TcpStream::connect(addr).unwrap();
            let _ = c.write_all(&raw);
        });
        let (s, _) = l.accept().unwrap();
        let r = read_request(&s);
        assert!(r.is_some_and(|r| r.path == "/"), "the first line is read, the endless header isn't");
        let _ = t.join();
    }

    #[test]
    fn connections_are_capped() {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let slots: Vec<Slot> = (0..MAX_CONNECTIONS).map(|_| Slot::take(&COUNT).unwrap()).collect();
        assert!(Slot::take(&COUNT).is_none());
        drop(slots);
        assert!(Slot::take(&COUNT).is_some());
    }
}
