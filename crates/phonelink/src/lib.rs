//! The phone link: a phone on the same Wi-Fi sends links to Rustium
//! Downloader on this computer and watches its downloads.
//!
//! Protocol version 1 (the phone side is `rust/src/api/computer.rs` in the
//! phone apps), plain HTTP on the home network, JSON bodies:
//! - Pairing: the computer shows a QR code holding
//!   `rustium://pair?host=192.168.1.24:8201&key=<key>&name=<computer name>`.
//!   The key works once: see [`store`].
//! - Every request carries `X-Rustium-Key`; a wrong key gets 401. Phones may
//!   also send `X-Rustium-Phone` (their name) and `X-Rustium-Phone-Id`.
//! - `GET /remote/v1/status`, `POST /remote/v1/add` `{"url"}` -> `{"id"}`,
//!   `POST /remote/v1/pause` and `/remote/v1/resume` `{"id"}` -> `{}`.
//!   Any other path gets 404, so the phone knows to ask for an update.
//!
//! Only this computer and private home network addresses are answered, and
//! the link only runs while a phone is paired or a pairing code is showing.

mod http;
mod net;
mod store;

use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use net::{computer_name, lan_address, peer_allowed};
pub use store::{has_phones, unix_now, Phone, CODE_LIFE};
use store::{Check, Store};

/// The port phones are told first; the next ones follow if it is taken.
pub const PORT: u16 = 8201;
/// This link's protocol version: in the pairing link (`v=`) and the status
/// reply (`"link"`). Version 1 is plain HTTP on the home network; a phone
/// app that meets a higher version asks to be updated.
pub const LINK_VERSION: u32 = 1;
/// Most requests handled at once.
const MOST_AT_ONCE: usize = 16;
/// Most downloads one status reply lists, newest first.
const MOST_ITEMS: usize = 200;
const TIMEOUT: Duration = Duration::from_secs(5);

/// One download, as the phone shows it.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: u64,
    pub name: String,
    /// queued, connecting, downloading, checking, paused, done or failed.
    pub state: &'static str,
    pub total: Option<u64>,
    pub done: u64,
    /// Bytes per second.
    pub speed: u64,
    /// Seconds.
    pub eta: Option<u64>,
}

/// What the computer is downloading.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    /// Bytes per second, all downloads together.
    pub down: u64,
    pub up: u64,
    /// Newest first.
    pub items: Vec<Item>,
}

/// The app's side: the link asks it for the list and hands it links.
pub trait Downloads: Send + Sync + 'static {
    fn activity(&self) -> Activity;
    /// Starts a download; the error is a short sentence for the phone.
    fn add(&self, url: &str) -> Result<u64, String>;
    fn pause(&self, id: u64);
    fn resume(&self, id: u64);
}

/// What happened, for the app to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Paired { phone: String },
    Added { phone: String, id: u64, url: String },
}

pub struct LinkConfig {
    /// Where `phones.json` is kept.
    pub data_dir: PathBuf,
    /// The computer's name in the phone's list.
    pub name: String,
    /// Answer on this computer only (tests, previews): no firewall prompt.
    pub loopback: bool,
}

/// A running link. Clones share it; [`PhoneLink::stop`] closes the port.
#[derive(Clone)]
pub struct PhoneLink {
    inner: Arc<Inner>,
}

struct Inner {
    store: Mutex<Store>,
    events: Mutex<Vec<Event>>,
    downloads: Arc<dyn Downloads>,
    name: String,
    port: u16,
    loopback: bool,
    stop: AtomicBool,
    busy: AtomicUsize,
    accepting: Mutex<Option<std::thread::JoinHandle<()>>>,
}

/// A pairing code to show.
#[derive(Debug, Clone)]
pub struct Pairing {
    /// What the QR code holds.
    pub link: String,
    /// host:port, for the words under the code.
    pub address: String,
    /// The computer's name, as the phone will show it.
    pub name: String,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl PhoneLink {
    /// Opens the port: the one used last time, else 8201 to 8210, else any.
    pub fn start(config: LinkConfig, downloads: Arc<dyn Downloads>) -> io::Result<PhoneLink> {
        let mut store = Store::load(&config.data_dir);
        let ip = if config.loopback { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
        let mut ports: Vec<u16> = Vec::new();
        if store.port() != 0 {
            ports.push(store.port());
        }
        ports.extend((PORT..PORT + 10).filter(|p| *p != store.port()));
        ports.push(0);
        let mut last = None;
        let listener = ports.iter().find_map(|p| match TcpListener::bind(SocketAddr::from((ip, *p))) {
            Ok(l) => Some(l),
            Err(e) => {
                last = Some(e);
                None
            }
        });
        let listener = listener.ok_or_else(|| last.unwrap_or_else(|| io::Error::other("no free port")))?;
        let port = listener.local_addr()?.port();
        store.set_port(port);
        let inner = Arc::new(Inner {
            store: Mutex::new(store),
            events: Mutex::new(Vec::new()),
            downloads,
            name: config.name,
            port,
            loopback: config.loopback,
            stop: AtomicBool::new(false),
            busy: AtomicUsize::new(0),
            accepting: Mutex::new(None),
        });
        let serving = inner.clone();
        let thread =
            std::thread::Builder::new().name("rustium-phone-link".into()).spawn(move || accept(listener, serving))?;
        *lock(&inner.accepting) = Some(thread);
        Ok(PhoneLink { inner })
    }

    pub fn port(&self) -> u16 {
        self.inner.port
    }

    /// Makes a new pairing code (the last one stops working) for the
    /// computer's home network address, or `host` when given.
    pub fn pairing(&self, host: Option<&str>) -> Result<Pairing, String> {
        let ip = match host {
            Some(h) => h.to_string(),
            None if self.inner.loopback => Ipv4Addr::LOCALHOST.to_string(),
            None => lan_address()
                .ok_or("This computer is not on a home network. Connect it to the same Wi-Fi as your phone.")?
                .to_string(),
        };
        let address = format!("{ip}:{}", self.inner.port);
        let key = lock(&self.inner.store).new_code();
        let name = self.inner.name.clone();
        Ok(Pairing { link: pairing_link(&address, &key, &name), address, name })
    }

    /// A pairing code is showing and still works.
    pub fn code_waiting(&self) -> bool {
        lock(&self.inner.store).code_waiting()
    }

    /// "Remember this phone", ticked or not on the computer's pairing screen:
    /// whether the phone that pairs with the code showing is kept after
    /// Rustium Downloader closes.
    pub fn remember_code(&self, on: bool) {
        lock(&self.inner.store).remember_code(on);
    }

    /// The code on screen stops working (its screen was closed).
    pub fn drop_code(&self) {
        lock(&self.inner.store).drop_code();
    }

    pub fn phones(&self) -> Vec<Phone> {
        lock(&self.inner.store).phones()
    }

    /// Forgets a phone: its next request gets 401.
    pub fn remove(&self, id: &str) -> bool {
        lock(&self.inner.store).remove(id)
    }

    /// What happened since the last call.
    pub fn take_events(&self) -> Vec<Event> {
        std::mem::take(&mut *lock(&self.inner.events))
    }

    /// Closes the port, so it is free again when this returns. Requests
    /// already in flight finish.
    pub fn stop(&self) {
        if self.inner.stop.swap(true, Ordering::SeqCst) {
            return;
        }
        // Wake the accept loop so it sees the flag.
        let woke = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, self.inner.port)), TIMEOUT);
        let thread = lock(&self.inner.accepting).take();
        if let (Ok(_), Some(thread)) = (woke, thread) {
            let _ = thread.join();
        }
    }
}

/// `rustium://pair?v=1&host=...&key=...&name=...`, the name percent-encoded.
pub fn pairing_link(address: &str, key: &str, name: &str) -> String {
    format!("rustium://pair?v={LINK_VERSION}&host={}&key={}&name={}", encode(address), encode(key), encode(name))
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn accept(listener: TcpListener, inner: Arc<Inner>) {
    for stream in listener.incoming() {
        if inner.stop.load(Ordering::SeqCst) {
            break;
        }
        let Ok(stream) = stream else { continue };
        let allowed = stream.peer_addr().is_ok_and(|a| peer_allowed(a.ip()));
        if !allowed || inner.busy.load(Ordering::SeqCst) >= MOST_AT_ONCE {
            continue;
        }
        inner.busy.fetch_add(1, Ordering::SeqCst);
        let worker = inner.clone();
        let spawned = std::thread::Builder::new().name("rustium-phone-request".into()).spawn(move || {
            serve(stream, &worker);
            worker.busy.fetch_sub(1, Ordering::SeqCst);
        });
        if spawned.is_err() {
            inner.busy.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

#[derive(Deserialize)]
struct AddBody {
    url: String,
}

#[derive(Deserialize)]
struct IdBody {
    id: i64,
}

fn error(text: &str) -> String {
    serde_json::json!({ "error": text }).to_string()
}

fn serve(mut stream: TcpStream, inner: &Inner) {
    let _ = stream.set_read_timeout(Some(TIMEOUT));
    let _ = stream.set_write_timeout(Some(TIMEOUT));
    let (status, body) = match http::read_request(&mut stream) {
        Ok(request) => answer(&request, inner),
        Err(_) => (400, error("The computer could not read that request")),
    };
    let _ = http::reply(&mut stream, status, &body);
}

/// A phone's name from its header: printable, at most 60 characters.
fn clean_name(value: Option<&str>) -> Option<String> {
    let name: String = value?.chars().filter(|c| !c.is_control()).take(60).collect();
    let name = name.trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// A phone's id from its header: 16 to 64 letters, digits or dashes.
fn clean_id(value: Option<&str>) -> Option<&str> {
    value.filter(|v| (16..=64).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

fn answer(request: &http::Request, inner: &Inner) -> (u16, String) {
    let route = match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/remote/v1/status") => Route::Status,
        ("POST", "/remote/v1/add") => Route::Add,
        ("POST", "/remote/v1/pause") => Route::Pause,
        ("POST", "/remote/v1/resume") => Route::Resume,
        (_, path) if path.starts_with("/remote/") => {
            return (404, error("Update Rustium Downloader on the computer to use this"));
        }
        _ => return (404, error("Not found")),
    };
    let key = request.header("x-rustium-key").unwrap_or_default();
    let name = clean_name(request.header("x-rustium-phone"));
    let phone_id = clean_id(request.header("x-rustium-phone-id"));
    // A device may say itself whether to be remembered; the phone app doesn't,
    // so the tick on the computer's pairing screen counts.
    let remember = request.header("x-rustium-remember").map(|v| v.trim() == "1");
    let phone = match lock(&inner.store).check(key, name.as_deref(), phone_id, remember) {
        Check::Known(phone) => phone,
        Check::Paired(phone) => {
            lock(&inner.events).push(Event::Paired { phone: phone.clone() });
            phone
        }
        Check::Refused => return (401, error("This phone is not paired with this computer")),
    };
    match route {
        Route::Status => {
            let mut activity = inner.downloads.activity();
            activity.items.truncate(MOST_ITEMS);
            let body = serde_json::json!({
                "name": inner.name,
                "down": activity.down,
                "up": activity.up,
                "items": activity.items,
                "link": LINK_VERSION,
            });
            (200, body.to_string())
        }
        Route::Add => {
            let Ok(AddBody { url }) = serde_json::from_slice(&request.body) else {
                return (400, error("The request had no link"));
            };
            let url = url.trim();
            if !is_link(url) {
                return (400, error("That is not a web or magnet link"));
            }
            match inner.downloads.add(url) {
                Ok(id) => {
                    lock(&inner.events).push(Event::Added { phone, id, url: url.to_string() });
                    (200, serde_json::json!({ "id": id }).to_string())
                }
                Err(e) => (400, error(&e)),
            }
        }
        Route::Pause | Route::Resume => {
            let Ok(IdBody { id }) = serde_json::from_slice(&request.body) else {
                return (400, error("The request had no download"));
            };
            let Ok(id) = u64::try_from(id) else {
                return (400, error("The request had no download"));
            };
            if matches!(route, Route::Pause) {
                inner.downloads.pause(id);
            } else {
                inner.downloads.resume(id);
            }
            (200, "{}".to_string())
        }
    }
}

enum Route {
    Status,
    Add,
    Pause,
    Resume,
}

/// A link the computer can download: web links and magnet links, one line, no spaces.
pub fn is_link(text: &str) -> bool {
    let lower = text.get(..8).unwrap_or(text).to_ascii_lowercase();
    let scheme = lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("magnet:?");
    scheme && text.len() <= 8192 && !text.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Whether the link would start at app start: a phone is paired.
pub fn should_run(data_dir: &Path) -> bool {
    has_phones(data_dir)
}

#[cfg(test)]
mod tests;
