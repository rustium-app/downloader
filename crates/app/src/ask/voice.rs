//! Push-to-talk for Just ask. The kit's speech state captures the
//! microphone (16 kHz mono) and this file turns the words into text with
//! the Moonshine model on this computer, through sherpa-onnx. The kit's own
//! fallback to the system recogniser stays off: on Windows that one sends
//! audio to Microsoft. Audio lives in memory only for the moment it is
//! heard and is never written to disk or sent anywhere.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::component::speech::{
    AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechError, SpeechRecognizer, SpeechSink, SpeechState,
};
use gpui_kit::*;
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig};

use super::model::{Model, Status};

/// The longest stretch one press listens to.
const MOST_SECONDS: usize = 20;
const RATE: u32 = 16_000;

/// The loaded recogniser, shared by every press; loaded on first use.
type Loaded = Arc<Mutex<Option<Arc<OfflineRecognizer>>>>;

/// Speech to text with the Moonshine model on this computer.
#[derive(Clone)]
pub struct Moonshine {
    model: Model,
    loaded: Loaded,
}

impl Moonshine {
    pub fn new(model: Model) -> Moonshine {
        Moonshine { model, loaded: Arc::new(Mutex::new(None)) }
    }

    /// Loads the model now, off the main thread, so the first command is quick.
    pub fn warm(&self) {
        if self.model.status() != Status::Ready {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let _ = me.recognizer();
        });
    }

    fn recognizer(&self) -> Result<Arc<OfflineRecognizer>, String> {
        let mut loaded = self.loaded.lock().map_err(|_| "The voice model is busy".to_string())?;
        if let Some(r) = loaded.as_ref() {
            return Ok(r.clone());
        }
        let path = |p: PathBuf| Some(p.to_string_lossy().into_owned());
        let mut config = OfflineRecognizerConfig::default();
        config.model_config.moonshine.encoder = path(self.model.encoder());
        config.model_config.moonshine.merged_decoder = path(self.model.decoder());
        config.model_config.tokens = path(self.model.tokens());
        config.model_config.provider = Some("cpu".into());
        config.model_config.num_threads = 2;
        let recognizer = OfflineRecognizer::create(&config).ok_or("The voice model could not be loaded")?;
        let recognizer = Arc::new(recognizer);
        *loaded = Some(recognizer.clone());
        Ok(recognizer)
    }

    /// The words in 16 kHz mono audio.
    pub fn transcribe(&self, samples: &[f32]) -> Result<String, String> {
        let recognizer = self.recognizer()?;
        let stream = recognizer.create_stream();
        stream.accept_waveform(RATE as i32, samples);
        recognizer.decode(&stream);
        Ok(stream.get_result().map(|r| r.text.trim().to_string()).unwrap_or_default())
    }
}

impl SpeechRecognizer for Moonshine {
    fn audio_format(&self) -> AudioFormat {
        AudioFormat::new(RATE, 1)
    }

    fn is_available(&self, _: &App) -> bool {
        self.model.status() == Status::Ready
    }

    fn start(&self, sink: SpeechSink, cx: &mut App) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        if self.model.status() != Status::Ready {
            return Err(SpeechError::Unsupported);
        }
        sink.ready(cx);
        Ok(Box::new(Press { moonshine: self.clone(), sink, heard: Vec::new() }))
    }
}

/// One press of the talk key: the audio heard, turned into text on release.
struct Press {
    moonshine: Moonshine,
    sink: SpeechSink,
    heard: Vec<i16>,
}

impl RecognitionSession for Press {
    fn push_audio(&mut self, samples: &[i16], _: &mut App) {
        let room = (MOST_SECONDS * RATE as usize).saturating_sub(self.heard.len());
        self.heard.extend_from_slice(&samples[..samples.len().min(room)]);
    }

    fn finish(&mut self, cx: &mut App) {
        let audio: Vec<f32> = std::mem::take(&mut self.heard).into_iter().map(|s| s as f32 / 32768.0).collect();
        let (moonshine, sink) = (self.moonshine.clone(), self.sink.clone());
        cx.spawn(async move |cx| {
            let text = cx.background_executor().spawn(async move { moonshine.transcribe(&audio) }).await;
            cx.update(|cx| match text {
                Ok(text) => {
                    sink.phrase(text, cx);
                    sink.finish(cx);
                }
                Err(err) => sink.error(SpeechError::recognizer(anyhow::anyhow!(err)), cx),
            });
        })
        .detach();
    }
}

/// Audio from a WAV file instead of the microphone, played at its own pace:
/// the test switch RUSTIUM_ASK_WAV, so voice can be tried without speaking.
pub struct WavInput(pub PathBuf);

impl WavInput {
    /// The file's audio as 16-bit samples at `format`'s rate, mono.
    fn samples(&self, format: AudioFormat) -> Result<Vec<i16>, SpeechError> {
        let wave = sherpa_onnx::Wave::read(&self.0.to_string_lossy())
            .ok_or_else(|| SpeechError::input(anyhow::anyhow!("could not read {}", self.0.display())))?;
        let (from, to) = (wave.sample_rate() as f32, format.sample_rate() as f32);
        let input = wave.samples();
        let count = (input.len() as f32 * to / from) as usize;
        // Plain linear resampling: enough for a test file.
        Ok((0..count)
            .map(|i| {
                let x = i as f32 * from / to;
                let (j, f) = (x.floor() as usize, x.fract());
                let a = input.get(j).copied().unwrap_or(0.0);
                let b = input.get(j + 1).copied().unwrap_or(a);
                ((a + (b - a) * f).clamp(-1.0, 1.0) * 32767.0) as i16
            })
            .collect())
    }
}

impl AudioInput for WavInput {
    fn start(&self, format: AudioFormat, sink: AudioSink, cx: &mut App) -> Result<Subscription, SpeechError> {
        let samples = self.samples(format)?;
        let chunk = format.sample_rate() as usize / 10;
        let task = cx.spawn(async move |cx| {
            for piece in samples.chunks(chunk.max(1)) {
                cx.background_executor().timer(Duration::from_millis(100)).await;
                let piece = piece.to_vec();
                cx.update(|cx| sink.push(piece, cx));
            }
        });
        Ok(Subscription::new(move || drop(task)))
    }
}

/// The speech state for the bar: Moonshine for the words, the microphone
/// (or a test file) for the sound, and no system fallback.
pub fn speech_state(moonshine: Moonshine, cx: &mut Context<SpeechState>) -> SpeechState {
    let state = SpeechState::new(cx)
        .recognizer(moonshine)
        .system_fallback(false)
        .stop_timeout(Duration::from_secs(15));
    match std::env::var_os("RUSTIUM_ASK_WAV") {
        Some(path) => state.input(WavInput(path.into())),
        None => state,
    }
}

#[cfg(test)]
mod tests {
    use super::Moonshine;
    use crate::ask::intent::{Ctx, Understood, understand};
    use crate::ask::model::{Model, Status};

    /// With the model installed in RUSTIUM_TEST_VOICE_DIR (a data folder) and
    /// spoken commands in RUSTIUM_TEST_VOICE_WAVS (WAV files named by their
    /// words, like "pause all downloads.wav"), each file is heard as the
    /// same command its name gives.
    #[test]
    fn hears_spoken_commands() {
        let (Some(data), Some(wavs)) = (std::env::var_os("RUSTIUM_TEST_VOICE_DIR"), std::env::var_os("RUSTIUM_TEST_VOICE_WAVS"))
        else {
            return;
        };
        let model = Model::new(std::path::Path::new(&data));
        assert_eq!(model.status(), Status::Ready);
        let moonshine = Moonshine::new(model);
        let ctx = Ctx { downloads: &[], selected: None, networks: &[], limit_bps: 0 };
        let mut heard_all = 0;
        for file in std::fs::read_dir(wavs).unwrap().flatten() {
            let path = file.path();
            let wave = sherpa_onnx::Wave::read(&path.to_string_lossy()).unwrap();
            let started = std::time::Instant::now();
            let heard = moonshine.transcribe(wave.samples()).unwrap();
            let want = path.file_stem().unwrap().to_string_lossy().to_string();
            println!("{want:?} -> {heard:?} in {} ms", started.elapsed().as_millis());
            let (a, b) = (understand(&want, &ctx), understand(&heard, &ctx));
            match (&a, &b) {
                // Names of downloads are not on this empty list; only the command must match.
                (Some(Understood::Unsure(_)), Some(Understood::Unsure(_))) => {}
                _ => assert_eq!(a, b, "{want:?} was heard as {heard:?}"),
            }
            heard_all += 1;
        }
        assert!(heard_all > 0);
    }
}
