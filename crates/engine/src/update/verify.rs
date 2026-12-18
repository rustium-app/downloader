//! Checks that a downloaded update is the file the release published: its SHA-256 must match
//! SHA256SUMS.txt, and when the app carries an update key, SHA256SUMS.txt must carry a valid
//! Ed25519 signature from that key (ring does both; no extra crates).

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

/// Base64 of the raw 32-byte Ed25519 public key that signs SHA256SUMS.txt. While None, updates
/// are checked against the sums alone (fetched over HTTPS from the same release).
///
/// To turn signatures on (OpenSSL 3), keeping update-key.pem offline and private:
///   openssl genpkey -algorithm ed25519 -out update-key.pem
///   openssl pkey -in update-key.pem -pubout -outform DER | tail -c 32 | base64   (goes here)
///   gh secret set RUSTIUM_UPDATE_SIGNING_KEY < update-key.pem
/// From the next release on, the release workflow signs SHA256SUMS.txt, and copies of the app
/// with the key refuse unsigned updates. Ship the key in one release before relying on it.
pub const UPDATE_PUBLIC_KEY: Option<&str> = None;

/// Reads `sha256sum` output: "<64 hex>  <name>" (or " *<name>" for binary mode) per line.
pub(crate) fn parse_sums(text: &str) -> HashMap<String, [u8; 32]> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim_end();
        let Some((hash, name)) = line.split_once(' ') else { continue };
        let name = name.trim_start_matches(' ').trim_start_matches('*');
        if let (Some(hash), false) = (hex32(hash), name.is_empty()) {
            out.insert(name.to_string(), hash);
        }
    }
    out
}

pub(crate) fn hex32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

pub(crate) fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 of a file on disk.
pub(crate) fn sha256_file(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut file = std::fs::File::open(path)?;
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(ctx.finish().as_ref());
    Ok(out)
}

/// Checks a base64 Ed25519 signature of `message` against a base64 raw public key.
pub(crate) fn check_signature(message: &[u8], signature_b64: &str, key_b64: &str) -> anyhow::Result<()> {
    let key = base64(key_b64).filter(|k| k.len() == 32).ok_or_else(|| anyhow::anyhow!("bad update key"))?;
    let sig = base64(signature_b64)
        .filter(|s| s.len() == 64)
        .ok_or_else(|| anyhow::anyhow!("the update signature is not readable"))?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(message, &sig)
        .map_err(|_| anyhow::anyhow!("the update signature does not match"))
}

/// Standard base64 (with or without padding; spaces and line breaks ignored).
fn base64(text: &str) -> Option<Vec<u8>> {
    fn value(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    }
    let chars: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let chars = chars.strip_suffix(b"==").or_else(|| chars.strip_suffix(b"=")).unwrap_or(&chars);
    if chars.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(chars.len() * 3 / 4);
    for chunk in chars.chunks(4) {
        let mut acc = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            acc |= value(c)? << (18 - 6 * i);
        }
        let bytes = acc.to_be_bytes();
        out.extend_from_slice(&bytes[1..chunk.len()]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    #[test]
    fn reads_sha256sum_output() {
        let a = "a".repeat(64);
        let b = "0123456789abcdef".repeat(4);
        let text = format!("{a}  Rustium-Downloader-0.2.0-windows-x64-setup.exe\n{b} *SHA256SUMS.txt.sig\nnot a line\n");
        let sums = parse_sums(&text);
        assert_eq!(sums.len(), 2);
        assert_eq!(sums["Rustium-Downloader-0.2.0-windows-x64-setup.exe"], [0xaa; 32]);
        assert_eq!(to_hex(&sums["SHA256SUMS.txt.sig"]), b);
    }

    #[test]
    fn hashes_files() {
        let dir = std::env::temp_dir().join(format!("rustium-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("abc.txt");
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            to_hex(&sha256_file(&path).unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn base64_round_trips() {
        assert_eq!(base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(base64("aGVs\nbG8h").unwrap(), b"hello!");
        assert!(base64("a").is_none());
        assert!(base64("aGV$").is_none());
    }

    fn encode(bytes: &[u8]) -> String {
        const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let mut b = [0u8; 3];
            b[..chunk.len()].copy_from_slice(chunk);
            let n = u32::from_be_bytes([0, b[0], b[1], b[2]]);
            for i in 0..=chunk.len() {
                out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            }
        }
        while !out.len().is_multiple_of(4) {
            out.push('=');
        }
        out
    }

    #[test]
    fn checks_ed25519_signatures() {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let sums = b"aa  file.exe\n";
        let sig = encode(pair.sign(sums).as_ref());
        let key = encode(pair.public_key().as_ref());
        assert!(check_signature(sums, &sig, &key).is_ok());
        assert!(check_signature(b"bb  file.exe\n", &sig, &key).is_err());
        assert!(check_signature(sums, "c2hvcnQ=", &key).is_err());
    }
}
