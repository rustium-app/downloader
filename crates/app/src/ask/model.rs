//! The voice model: Moonshine Tiny for English (Useful Sensors, MIT licence),
//! as packed for sherpa-onnx. Fetched once, only after the person agrees,
//! from the sherpa-onnx project's own release page; checked against the size
//! and SHA-256 below; unpacked into the app's data folder. Nothing else in
//! Just ask touches the network.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sha2::{Digest, Sha256};

/// Where the model comes from: the sherpa-onnx release that packs it.
pub const URL: &str =
    "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-moonshine-tiny-en-quantized-2026-02-27.tar.bz2";
/// The packed file: its size and fingerprint, measured 18 Dec 2026.
pub const ARCHIVE_BYTES: u64 = 29_858_559;
const ARCHIVE_SHA256: &str = "9ec31b342d8fa3240c3b81b8f82e1cf7e3ac467c93ca5a999b741d5887164f8d";
/// What is kept from it: (name, bytes, SHA-256).
const FILES: [(&str, u64, &str); 4] = [
    ("encoder_model.ort", 13_281_600, "94e90a4654fc45cdfedb77c4c08e1739f48862998e58fada384b25118134f221"),
    ("decoder_model_merged.ort", 30_412_256, "cf524c4862d36e9e5ab032eddc73637efd822d70e868ac575cf1a46e1e4708a0"),
    ("tokens.txt", 549_350, "2870d843e14c1e187bf1913a521562a63b53933814bd7f2145120468f494a049"),
    ("LICENSE", 13_344, "6148d7574a6554b7379b633cfd4c4fe5840c3f548d13bc83e00b52dc6fa00abd"),
];
/// The folder inside the data folder.
const FOLDER: &str = "voice/moonshine-tiny-en-2026-02-27";

/// Where the model is.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Not on this computer; voice is off.
    Missing,
    /// Being fetched: bytes so far.
    Getting(u64),
    /// Fetched; being checked and unpacked.
    Checking,
    Ready,
    Failed(String),
}

/// The model on disk and the job that fetches it.
#[derive(Clone)]
pub struct Model {
    dir: PathBuf,
    status: Arc<Mutex<Status>>,
}

impl Model {
    pub fn new(data_dir: &Path) -> Model {
        let dir = data_dir.join(FOLDER);
        let status = if present(&dir) { Status::Ready } else { Status::Missing };
        Model { dir, status: Arc::new(Mutex::new(status)) }
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or(Status::Missing)
    }

    fn set(&self, status: Status) {
        if let Ok(mut s) = self.status.lock() {
            *s = status;
        }
    }

    pub fn encoder(&self) -> PathBuf {
        self.dir.join(FILES[0].0)
    }

    pub fn decoder(&self) -> PathBuf {
        self.dir.join(FILES[1].0)
    }

    pub fn tokens(&self) -> PathBuf {
        self.dir.join(FILES[2].0)
    }

    /// Fetches the model on a thread of its own. Does nothing while it is
    /// already being fetched or is ready.
    pub fn get(&self) {
        if matches!(self.status(), Status::Getting(_) | Status::Checking | Status::Ready) {
            return;
        }
        self.set(Status::Getting(0));
        let model = self.clone();
        std::thread::spawn(move || {
            let result = model.fetch();
            // A half-made folder never stays behind.
            let _ = fs::remove_file(model.dir.with_extension("part"));
            match result {
                Ok(()) => model.set(Status::Ready),
                Err(err) => {
                    let _ = fs::remove_dir_all(model.dir.with_extension("unpacking"));
                    model.set(Status::Failed(err));
                }
            }
        });
    }

    /// Deletes the model; voice is off again.
    pub fn remove(&self) {
        let _ = fs::remove_dir_all(&self.dir);
        self.set(Status::Missing);
    }

    fn fetch(&self) -> Result<(), String> {
        let parent = self.dir.parent().ok_or("No data folder")?;
        fs::create_dir_all(parent).map_err(|e| format!("Could not make the voice folder: {e}"))?;
        let part = self.dir.with_extension("part");
        download(&part, |done| self.set(Status::Getting(done)))?;
        self.set(Status::Checking);
        unpack(&part, &self.dir)
    }
}

/// Whether every file is there at its size. The full fingerprints were
/// checked when the files were unpacked.
fn present(dir: &Path) -> bool {
    FILES.iter().all(|(name, bytes, _)| fs::metadata(dir.join(name)).is_ok_and(|m| m.len() == *bytes))
}

fn hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Fetches the packed model to `to`, checking its size and fingerprint.
fn download(to: &Path, progress: impl Fn(u64)) -> Result<(), String> {
    // The engine's TLS uses the ring provider; make sure it is the default. ring builds
    // with plain MSVC; rustls 0.23.48 deprecates it only for lacking post-quantum key exchange.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::blocking::Client::builder()
        .user_agent("RustiumDownloader/0.1")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(30 * 60))
        .build()
        .map_err(|e| format!("Could not start the download: {e}"))?;
    let mut response = client
        .get(URL)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Could not reach GitHub: {e}"))?;
    let mut file = File::create(to).map_err(|e| format!("Could not save the voice model: {e}"))?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let n = response.read(&mut buffer).map_err(|e| format!("The download stopped: {e}"))?;
        if n == 0 {
            break;
        }
        done += n as u64;
        if done > ARCHIVE_BYTES {
            return Err("The file was bigger than the voice model should be".into());
        }
        hash.update(&buffer[..n]);
        file.write_all(&buffer[..n]).map_err(|e| format!("Could not save the voice model: {e}"))?;
        progress(done);
    }
    file.flush().map_err(|e| format!("Could not save the voice model: {e}"))?;
    if done != ARCHIVE_BYTES || hex(&hash.finalize()) != ARCHIVE_SHA256 {
        return Err("The file did not match the voice model's fingerprint, so it was thrown away".into());
    }
    Ok(())
}

/// Takes the model's files out of the packed file into `dir`, each one
/// checked again, and only then puts them in place.
fn unpack(archive: &Path, dir: &Path) -> Result<(), String> {
    let staging = dir.with_extension("unpacking");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| format!("Could not unpack the voice model: {e}"))?;
    let file = File::open(archive).map_err(|e| format!("Could not open the voice model: {e}"))?;
    let mut tar = tar::Archive::new(bzip2::read::BzDecoder::new(file));
    let mut found = 0;
    let entries = tar.entries().map_err(|e| format!("Could not read the voice model: {e}"))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("Could not read the voice model: {e}"))?;
        let path = entry.path().map_err(|e| format!("Could not read the voice model: {e}"))?.to_path_buf();
        // Only the plain file names we expect; nothing is written outside the folder.
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        let Some((name, bytes, sha)) = FILES.iter().find(|(n, _, _)| *n == name) else { continue };
        if entry.size() != *bytes {
            return Err(format!("{name} in the voice model has the wrong size"));
        }
        let mut out = File::create(staging.join(name)).map_err(|e| format!("Could not unpack the voice model: {e}"))?;
        let mut hash = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let n = entry.read(&mut buffer).map_err(|e| format!("Could not unpack the voice model: {e}"))?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
            out.write_all(&buffer[..n]).map_err(|e| format!("Could not unpack the voice model: {e}"))?;
        }
        if hex(&hash.finalize()) != *sha {
            return Err(format!("{name} in the voice model did not match its fingerprint"));
        }
        found += 1;
    }
    if found != FILES.len() {
        return Err("The voice model was missing a file".into());
    }
    let _ = fs::remove_dir_all(dir);
    fs::rename(&staging, dir).map_err(|e| format!("Could not put the voice model in place: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Model, Status, present};

    #[test]
    fn a_missing_or_partial_model_is_not_ready() {
        let dir = std::env::temp_dir().join(format!("rustium-voice-test-{}", std::process::id()));
        let model = Model::new(&dir);
        assert_eq!(model.status(), Status::Missing);
        std::fs::create_dir_all(&model.dir).unwrap();
        std::fs::write(model.tokens(), b"short").unwrap();
        assert!(!present(&model.dir));
        model.remove();
        assert_eq!(model.status(), Status::Missing);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real model, when a copy of the packed file sits in RUSTIUM_TEST_VOICE_ARCHIVE:
    /// unpacking checks every file and leaves a ready model.
    #[test]
    fn unpacks_and_checks_the_real_model() {
        let Some(archive) = std::env::var_os("RUSTIUM_TEST_VOICE_ARCHIVE") else { return };
        let dir = std::env::temp_dir().join(format!("rustium-voice-unpack-{}", std::process::id()));
        let model = Model::new(&dir);
        super::unpack(std::path::Path::new(&archive), &model.dir).unwrap();
        assert_eq!(Model::new(&dir).status(), Status::Ready);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
