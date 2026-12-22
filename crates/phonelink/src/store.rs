//! Paired phones and the pairing code on screen.
//!
//! Every pairing code carries a fresh key. It works for [`CODE_LIFE`], and the
//! first phone that uses it owns it from then on: the key becomes that phone's
//! own, kept on disk only as a SHA-256 hash. Removing a phone forgets its key,
//! so its next request gets 401 and it has to pair again.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// How long a pairing code works while no phone has used it.
pub const CODE_LIFE: Duration = Duration::from_secs(10 * 60);
/// Most phones one computer keeps.
const MOST_PHONES: usize = 20;
/// The last-used time is written to disk at most this often.
const SEEN_EVERY: u64 = 60;

/// A paired phone, as the computer's list shows it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Phone {
    /// This computer's own id for the phone, used by Remove.
    pub id: String,
    pub name: String,
    /// Unix seconds.
    pub paired_at: u64,
    /// Unix seconds of its last request.
    pub seen_at: u64,
    key_hash: String,
    /// The id the phone sends in `X-Rustium-Phone-Id`; once known, only
    /// requests carrying it are taken with this key.
    #[serde(default)]
    phone_id: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    port: u16,
    #[serde(default)]
    phones: Vec<Phone>,
}

struct Code {
    key: String,
    made: Instant,
}

/// What a request's key turned out to be.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    /// A paired phone, by name.
    Known(String),
    /// The pairing code on screen: this phone is paired now.
    Paired(String),
    Refused,
}

pub struct Store {
    path: PathBuf,
    saved: Saved,
    code: Option<Code>,
}

impl Store {
    pub fn load(data_dir: &Path) -> Store {
        let path = file(data_dir);
        let saved = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Store { path, saved, code: None }
    }

    fn save(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let Ok(text) = serde_json::to_vec_pretty(&self.saved) else { return };
        let tmp = self.path.with_extension("json.new");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }

    pub fn port(&self) -> u16 {
        self.saved.port
    }

    pub fn set_port(&mut self, port: u16) {
        if self.saved.port != port {
            self.saved.port = port;
            self.save();
        }
    }

    pub fn phones(&self) -> Vec<Phone> {
        self.saved.phones.clone()
    }

    /// Makes a new pairing code, replacing the one on screen. Returns its key.
    pub fn new_code(&mut self) -> String {
        let key = new_key();
        self.code = Some(Code { key: key.clone(), made: Instant::now() });
        key
    }

    pub fn drop_code(&mut self) {
        self.code = None;
    }

    /// A pairing code is waiting for a phone and still works.
    pub fn code_waiting(&self) -> bool {
        self.code.as_ref().is_some_and(|c| c.made.elapsed() < CODE_LIFE)
    }

    /// Checks a request's key. `name` and `phone_id` come from the phone's
    /// `X-Rustium-Phone` and `X-Rustium-Phone-Id` headers, already cleaned.
    pub fn check(&mut self, key: &str, name: Option<&str>, phone_id: Option<&str>) -> Check {
        if key.is_empty() || key.len() > 128 {
            return Check::Refused;
        }
        let hash = hash_key(key);
        let now = unix_now();
        if let Some(phone) = self.saved.phones.iter_mut().find(|p| same(p.key_hash.as_bytes(), hash.as_bytes())) {
            let mut changed = false;
            match (&phone.phone_id, phone_id) {
                (Some(mine), theirs) if theirs != Some(mine.as_str()) => return Check::Refused,
                (None, Some(theirs)) => {
                    phone.phone_id = Some(theirs.to_string());
                    changed = true;
                }
                _ => {}
            }
            if let Some(name) = name.filter(|n| *n != phone.name) {
                phone.name = name.to_string();
                changed = true;
            }
            changed |= now >= phone.seen_at + SEEN_EVERY;
            phone.seen_at = now;
            let name = phone.name.clone();
            if changed {
                self.save();
            }
            return Check::Known(name);
        }
        let fresh = self
            .code
            .as_ref()
            .is_some_and(|c| c.made.elapsed() < CODE_LIFE && same(c.key.as_bytes(), key.as_bytes()));
        if !fresh || self.saved.phones.len() >= MOST_PHONES {
            return Check::Refused;
        }
        self.code = None;
        let name = name.unwrap_or("Phone").to_string();
        self.saved.phones.push(Phone {
            id: format!("p{}", &uuid::Uuid::new_v4().simple().to_string()[..10]),
            name: name.clone(),
            paired_at: now,
            seen_at: now,
            key_hash: hash,
            phone_id: phone_id.map(str::to_string),
        });
        self.save();
        Check::Paired(name)
    }

    /// Forgets a phone. Returns whether it was paired.
    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.saved.phones.len();
        self.saved.phones.retain(|p| p.id != id);
        let removed = self.saved.phones.len() != before;
        if removed {
            self.save();
        }
        removed
    }

    #[cfg(test)]
    pub fn age_code(&mut self, by: Duration) {
        if let Some(code) = &mut self.code {
            code.made = code.made.checked_sub(by).unwrap_or(code.made);
        }
    }
}

/// Where paired phones are kept.
pub fn file(data_dir: &Path) -> PathBuf {
    data_dir.join("phones.json")
}

/// Whether any phone is paired, without starting the link.
pub fn has_phones(data_dir: &Path) -> bool {
    Store::load(data_dir).saved.phones.iter().any(|p| !p.key_hash.is_empty())
}

/// A random key of 28 letters and digits (over 160 random bits).
fn new_key() -> String {
    const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut key = String::with_capacity(28);
    for (digits, mut n) in [(20, uuid::Uuid::new_v4().as_u128()), (8, uuid::Uuid::new_v4().as_u128())] {
        for _ in 0..digits {
            key.push(ALPHABET[(n % 62) as usize] as char);
            n /= 62;
        }
    }
    key
}

fn hash_key(key: &str) -> String {
    Sha256::digest(key.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Compares without stopping at the first difference.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rustium-phonelink-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn keys_are_long_and_new() {
        let (a, b) = (new_key(), new_key());
        assert_eq!(a.len(), 28);
        assert!(a.bytes().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }

    #[test]
    fn a_code_pairs_one_phone_once() {
        let dir = temp_dir();
        let mut store = Store::load(&dir);
        assert_eq!(store.check("nothing", None, None), Check::Refused);
        let key = store.new_code();
        assert!(store.code_waiting());
        assert_eq!(store.check(&key, Some("Galaxy"), Some("phone-one-0123456")), Check::Paired("Galaxy".into()));
        assert!(!store.code_waiting());
        // The same phone again: known. Another phone with the same key: refused.
        assert_eq!(store.check(&key, Some("Galaxy"), Some("phone-one-0123456")), Check::Known("Galaxy".into()));
        assert_eq!(store.check(&key, Some("Other"), Some("phone-two-0123456")), Check::Refused);
        assert_eq!(store.check(&key, None, None), Check::Refused);
        // Kept on disk as a hash only.
        let text = std::fs::read_to_string(file(&dir)).unwrap();
        assert!(!text.contains(&key));
        assert!(has_phones(&dir));
        let id = store.phones()[0].id.clone();
        assert!(store.remove(&id));
        assert_eq!(store.check(&key, Some("Galaxy"), Some("phone-one-0123456")), Check::Refused);
        assert!(!has_phones(&dir));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn old_codes_and_old_phones_without_ids() {
        let dir = temp_dir();
        let mut store = Store::load(&dir);
        let key = store.new_code();
        store.age_code(CODE_LIFE + Duration::from_secs(1));
        assert!(!store.code_waiting());
        assert_eq!(store.check(&key, None, None), Check::Refused);
        // A phone that sends no id is paired by its key alone, then learns its id.
        let key = store.new_code();
        assert_eq!(store.check(&key, None, None), Check::Paired("Phone".into()));
        assert_eq!(store.check(&key, Some("iPhone"), None), Check::Known("iPhone".into()));
        assert_eq!(store.check(&key, None, Some("phone-three-01234")), Check::Known("iPhone".into()));
        assert_eq!(store.check(&key, None, None), Check::Refused);
        // The port and the phones come back after a restart.
        store.set_port(8202);
        let again = Store::load(&dir);
        assert_eq!(again.port(), 8202);
        assert_eq!(again.phones().len(), 1);
        std::fs::remove_dir_all(dir).ok();
    }
}
