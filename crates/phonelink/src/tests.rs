//! The link end to end on this computer, called the way the phone app calls it.

use super::*;
use std::io::{Read, Write};

#[derive(Default)]
struct Fake {
    added: Mutex<Vec<String>>,
    paused: Mutex<Vec<u64>>,
}

impl Downloads for Fake {
    fn activity(&self) -> Activity {
        let items = lock(&self.added)
            .iter()
            .enumerate()
            .rev()
            .map(|(ix, url)| Item {
                id: ix as u64 + 1,
                name: url.rsplit('/').next().unwrap_or_default().to_string(),
                state: "downloading",
                total: Some(1000),
                done: 250,
                speed: 4096,
                eta: Some(3),
            })
            .collect();
        Activity { down: 4096, up: 0, items }
    }

    fn add(&self, url: &str) -> Result<u64, String> {
        if url.contains("refuse") {
            return Err("That link can't be downloaded".into());
        }
        let mut added = lock(&self.added);
        added.push(url.to_string());
        Ok(added.len() as u64)
    }

    fn pause(&self, id: u64) {
        lock(&self.paused).push(id);
    }

    fn resume(&self, _: u64) {}
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustium-phonelink-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Phone<'a> {
    host: String,
    key: String,
    name: Option<&'a str>,
    id: Option<&'a str>,
}

impl Phone<'_> {
    /// The request exactly as the phone's computer.rs writes it, plus the optional headers.
    fn call(&self, method: &str, path: &str, body: &str) -> (u16, serde_json::Value) {
        let mut stream = TcpStream::connect(&self.host).unwrap();
        let mut extra = String::new();
        if let Some(name) = self.name {
            extra.push_str(&format!("X-Rustium-Phone: {name}\r\n"));
        }
        if let Some(id) = self.id {
            extra.push_str(&format!("X-Rustium-Phone-Id: {id}\r\n"));
        }
        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nX-Rustium-Key: {key}\r\n{extra}User-Agent: RustiumDownloader-Phone/0.1\r\nAccept: application/json\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n",
            host = self.host,
            key = self.key,
            len = body.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).unwrap();
        let text = String::from_utf8(reply).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
        (status, serde_json::from_str(body).unwrap_or(serde_json::Value::Null))
    }
}

fn query(link: &str, key: &str) -> String {
    let q = link.strip_prefix("rustium://pair?").unwrap();
    q.split('&').find_map(|kv| kv.strip_prefix(&format!("{key}="))).unwrap().to_string()
}

#[test]
fn pairs_adds_and_lists_like_the_phone() {
    let dir = temp_dir();
    let fake = Arc::new(Fake::default());
    let config = LinkConfig { data_dir: dir.clone(), name: "Living room PC".into(), loopback: true };
    let link = PhoneLink::start(config, fake.clone()).unwrap();
    let pairing = link.pairing(None).unwrap();
    // "Remember this phone", ticked on the computer before the phone scans.
    link.remember_code(true);
    assert_eq!(pairing.address, format!("127.0.0.1:{}", link.port()));
    assert_eq!(query(&pairing.link, "name"), "Living%20room%20PC");
    let key = query(&pairing.link, "key");
    assert!(link.code_waiting());

    // A stranger with a made-up key.
    let stranger = Phone { host: pairing.address.clone(), key: "guess".into(), name: None, id: None };
    assert_eq!(stranger.call("GET", "/remote/v1/status", "").0, 401);

    // The phone scans the code: its first call pairs it.
    let phone = Phone { host: pairing.address.clone(), key: key.clone(), name: Some("Pixel 9"), id: Some("install-0123456789ab") };
    let (status, body) = phone.call("GET", "/remote/v1/status", "");
    assert_eq!(status, 200);
    assert_eq!(body["name"], "Living room PC");
    assert_eq!(link.take_events(), vec![Event::Paired { phone: "Pixel 9".into() }]);
    assert!(!link.code_waiting());
    assert_eq!(link.phones()[0].name, "Pixel 9");

    // Send a link, see it in the list.
    let (status, body) = phone.call("POST", "/remote/v1/add", r#"{"url":"https://example.com/big.zip"}"#);
    assert_eq!((status, body["id"].as_u64()), (200, Some(1)));
    let (_, body) = phone.call("GET", "/remote/v1/status", "");
    assert_eq!(body["items"][0]["name"], "big.zip");
    assert_eq!(body["items"][0]["state"], "downloading");
    assert_eq!(body["down"], 4096);
    assert!(matches!(&link.take_events()[..], [Event::Added { id: 1, .. }]));

    // Bad links, refused links, pause, unknown paths.
    assert_eq!(phone.call("POST", "/remote/v1/add", r#"{"url":"file:///etc/passwd"}"#).0, 400);
    let (status, body) = phone.call("POST", "/remote/v1/add", r#"{"url":"https://example.com/refuse"}"#);
    assert_eq!((status, body["error"].as_str()), (400, Some("That link can't be downloaded")));
    assert_eq!(phone.call("POST", "/remote/v1/pause", r#"{"id":1}"#).0, 200);
    assert_eq!(*lock(&fake.paused), vec![1]);
    assert_eq!(phone.call("POST", "/remote/v1/resume", r#"{"id":99}"#).0, 200);
    assert_eq!(phone.call("GET", "/remote/v2/status", "").0, 404);

    // A copy of the code on another phone does nothing.
    let copy = Phone { host: pairing.address.clone(), key: key.clone(), name: Some("Other"), id: Some("install-zzzzzzzzzzzz") };
    assert_eq!(copy.call("GET", "/remote/v1/status", "").0, 401);

    // After a restart the phone is still paired, on the same port.
    let port = link.port();
    link.stop();
    let config = LinkConfig { data_dir: dir.clone(), name: "Living room PC".into(), loopback: true };
    let link = PhoneLink::start(config, fake.clone()).unwrap();
    assert_eq!(link.port(), port);
    assert_eq!(phone.call("GET", "/remote/v1/status", "").0, 200);

    // Removed: the phone has to pair again.
    let id = link.phones()[0].id.clone();
    assert!(link.remove(&id));
    assert_eq!(phone.call("GET", "/remote/v1/status", "").0, 401);
    assert!(!should_run(&dir));
    link.stop();
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn links_it_takes() {
    assert!(is_link("https://example.com/a.zip"));
    assert!(is_link("HTTP://example.com/a.zip"));
    assert!(is_link("magnet:?xt=urn:btih:abc"));
    assert!(!is_link("ftp://example.com/a"));
    assert!(!is_link("https://example.com/a b"));
    assert!(!is_link("javascript:alert(1)"));
    assert!(!is_link(&format!("https://e.com/{}", "a".repeat(9000))));
}

#[test]
fn names_and_ids_from_headers() {
    assert_eq!(clean_name(Some("  Galaxy\u{7}  ")), Some("Galaxy".into()));
    assert_eq!(clean_name(Some("   ")), None);
    assert_eq!(clean_name(Some(&"x".repeat(100))).unwrap().len(), 60);
    assert_eq!(clean_id(Some("install-0123456789ab")), Some("install-0123456789ab"));
    assert_eq!(clean_id(Some("short")), None);
    assert_eq!(clean_id(Some("has space 0123456789")), None);
}

#[test]
fn the_link_text_reads_back() {
    let link = pairing_link("192.168.1.24:8201", "abc123", "Mum's PC & co");
    assert_eq!(link, "rustium://pair?v=1&host=192.168.1.24:8201&key=abc123&name=Mum%27s%20PC%20%26%20co");
}

#[test]
fn a_phone_paired_without_the_tick_is_gone_after_a_restart() {
    let dir = temp_dir();
    let fake = Arc::new(Fake::default());
    let config = || LinkConfig { data_dir: dir.clone(), name: "Living room PC".into(), loopback: true };
    let link = PhoneLink::start(config(), fake.clone()).unwrap();
    let pairing = link.pairing(None).unwrap();
    assert_eq!(query(&pairing.link, "v"), "1");
    let phone = Phone { host: pairing.address.clone(), key: query(&pairing.link, "key"), name: Some("Pixel 9"), id: Some("install-0123456789ab") };
    let (status, body) = phone.call("GET", "/remote/v1/status", "");
    assert_eq!((status, body["link"].as_u64()), (200, Some(1)), "the status names the link's version");
    assert!(!link.phones()[0].remember);
    assert!(!should_run(&dir), "nothing on disk, so the link won't even start next time");
    // Rustium Downloader closes and opens again.
    link.stop();
    let link = PhoneLink::start(config(), fake).unwrap();
    let phone = Phone { host: format!("127.0.0.1:{}", link.port()), ..phone };
    assert_eq!(phone.call("GET", "/remote/v1/status", "").0, 401);
    assert!(link.phones().is_empty());
    link.stop();
    std::fs::remove_dir_all(dir).ok();
}
