//! Just ask: a command bar (Ctrl+K, ⌘K on a Mac) for plain typed commands,
//! push-to-talk voice that runs on this computer, and the orb as its face.
//! Every command here also has its button or menu item; this is a shortcut
//! to them, never the only way.
//!
//! - `words` and `intent`: what a command means (pure, tested).
//! - `run`: doing it, through the same code as the buttons.
//! - `face`: the orb.
//! - `model` and `voice`: the speech model and push-to-talk.
//! - `bar`: the bar on screen.

mod bar;
mod face;
pub mod intent;
mod model;
mod run;
mod voice;
mod words;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::speech::{SpeechError, SpeechEvent, SpeechState};
use gpui_kit::*;

use crate::app::RustiumApp;
use face::{Answer, Cue, Mood, OrbView};
use intent::{Command, Ctx, Intent, Understood};
use model::{Model, Status};

pub use bar::{render, toolbar_face};

actions!(rustium_ask, [OpenAsk, AskUp, AskDown, AskRun, AskClose]);

/// The bar's own keys: they act only while it is open.
pub const CONTEXT: &str = "RustiumAsk";
/// Suggestions shown at once.
const ROWS: usize = 6;
/// A press of the orb shorter than this is a click: it listens until
/// clicked again or the speaker goes quiet.
const CLICK: Duration = Duration::from_millis(350);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", AskUp, Some(CONTEXT)),
        KeyBinding::new("down", AskDown, Some(CONTEXT)),
        KeyBinding::new("enter", AskRun, Some(CONTEXT)),
        KeyBinding::new("escape", AskClose, Some(CONTEXT)),
    ]);
}

static FOLDERS: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();

/// Where the app keeps its data and puts downloads. Called once at start.
pub fn init(data_dir: &Path, download_dir: &Path) {
    let _ = FOLDERS.set((data_dir.to_path_buf(), download_dir.to_path_buf()));
}

fn data_dir() -> PathBuf {
    FOLDERS.get().map(|f| f.0.clone()).unwrap_or_else(std::env::temp_dir)
}

pub fn download_dir() -> PathBuf {
    FOLDERS.get().map(|f| f.1.clone()).unwrap_or_else(std::env::temp_dir)
}

/// How a talk began: the key held (stop when it is let go), the orb held
/// (stop on release) or the orb clicked (stop on the next click or when
/// the speaker goes quiet).
#[derive(Clone, Copy, PartialEq)]
enum Talk {
    Key,
    Hold,
    Clicked,
}

pub struct Ask {
    pub open: bool,
    input: Entity<InputState>,
    highlight: usize,
    suggestions: Vec<Command>,
    /// The last answer and whether it went as asked.
    reply: Option<(String, bool)>,
    answer: Answer,
    /// The orb, a view of its own, and what the bar tells it each frame.
    orb: Entity<OrbView>,
    cue: Rc<Cell<Cue>>,
    /// The title bar's orb, moving on whenever the window draws, and its cue.
    toolbar_orb: Entity<OrbView>,
    toolbar_cue: Rc<Cell<Cue>>,
    model: Model,
    moonshine: voice::Moonshine,
    speech: Entity<SpeechState>,
    /// The card offering to fetch the voice model is showing.
    offer: bool,
    talk: Option<Talk>,
    pressed: Option<Instant>,
    /// When the bar last got its open key, to tell a held key from a tap.
    last_key: Option<Instant>,
    /// The model's status the last time the bar looked.
    seen: Status,
    _subscriptions: Vec<Subscription>,
}

impl Ask {
    pub fn new(window: &mut Window, cx: &mut Context<RustiumApp>) -> Ask {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder()));
        let model = Model::new(&data_dir());
        let moonshine = voice::Moonshine::new(model.clone());
        let speech = cx.new(|cx| voice::speech_state(moonshine.clone(), cx));
        let typed = cx.subscribe_in(&input, window, |app, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                app.ask.highlight = 0;
                suggest(app, cx);
            }
        });
        let heard = cx.subscribe_in(&speech, window, |app, _, event: &SpeechEvent, window, cx| heard(app, event, window, cx));
        let redraw = cx.observe(&speech, |_, _, cx| cx.notify());
        let seen = model.status();
        let cue = Rc::new(Cell::new(Cue::default()));
        let orb = cx.new(|_| OrbView::new(cue.clone()));
        let toolbar_cue = Rc::new(Cell::new(Cue::default()));
        let toolbar_orb = cx.new(|_| OrbView::riding(toolbar_cue.clone()));
        Ask {
            open: false,
            input,
            highlight: 0,
            suggestions: Vec::new(),
            reply: None,
            answer: Answer::default(),
            orb,
            cue,
            toolbar_orb,
            toolbar_cue,
            model,
            moonshine,
            speech,
            offer: false,
            talk: None,
            pressed: None,
            last_key: None,
            seen,
            _subscriptions: vec![typed, heard, redraw],
        }
    }

    fn say(&mut self, reply: impl Into<String>, ok: bool) {
        self.reply = Some((reply.into(), ok));
        self.answer.set(if ok { Mood::Done } else { Mood::Unsure });
    }
}

/// The field's hint, with a command typed as it must be typed.
fn placeholder() -> String {
    t!("ask-placeholder", example = t!("ask-example-pause-all"))
}

/// The key that opens the bar and, held, talks: "Ctrl+K", or "⌘K" on a Mac.
fn talk_keys() -> String {
    crate::shortcuts::key(crate::shortcuts::Id::Ask)
}

fn ctx(app: &RustiumApp) -> Ctx<'_> {
    Ctx {
        downloads: &app.downloads,
        selected: app.selected,
        networks: &app.networks,
        limit_bps: app.engine.global_limits().down_bps,
    }
}

fn suggest(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let text = app.ask.input.read(cx).value().to_string();
    app.ask.suggestions = intent::suggest(&text, &ctx(app), ROWS);
    app.ask.highlight = app.ask.highlight.min(app.ask.suggestions.len().saturating_sub(1));
    cx.notify();
}

/// Ctrl+K: opens the bar; held down while it is open, talks.
pub fn on_open(app: &mut RustiumApp, _: &OpenAsk, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let now = Instant::now();
    let held = app.ask.last_key.is_some_and(|last| now.duration_since(last) < Duration::from_millis(1100));
    app.ask.last_key = Some(now);
    if !app.ask.open {
        open(app, window, cx);
    } else if held && app.ask.talk.is_none() {
        start_talking(app, Talk::Key, cx);
        watch_key(cx);
    } else if held {
        // The key is still down: the repeats keep the talk going.
    } else {
        app.ask.input.update(cx, |state, cx| state.focus(window, cx));
    }
}

/// While the key is held its repeats keep coming; when they stop, the key
/// was let go (in case the release itself never reaches the bar).
fn watch_key(cx: &mut Context<RustiumApp>) {
    cx.spawn(async move |this, cx| loop {
        cx.background_executor().timer(Duration::from_millis(150)).await;
        let done = this.update(cx, |app, cx| {
            if app.ask.talk != Some(Talk::Key) {
                return true;
            }
            let quiet = app.ask.last_key.is_none_or(|k| k.elapsed() > Duration::from_millis(450));
            if quiet {
                stop_talking(app, cx);
            }
            quiet
        });
        if done.unwrap_or(true) {
            return;
        }
    })
    .detach();
}

pub fn open(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.ask.open = true;
    app.ask.reply = None;
    app.ask.offer = false;
    app.ask.highlight = 0;
    app.ask.answer.set(Mood::Idle);
    app.ask.input.update(cx, |state, cx| {
        state.set_value("", window, cx);
        // In the language shown now, should it have changed since the bar was made.
        state.set_placeholder(placeholder(), window, cx);
        state.focus(window, cx);
    });
    app.ask.moonshine.warm();
    suggest(app, cx);
}

pub fn close(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.ask.open = false;
    app.ask.talk = None;
    app.ask.speech.update(cx, |speech, cx| speech.cancel(cx));
    let focus = app.focus_handle().clone();
    focus.focus(window, cx);
    cx.notify();
}

pub fn on_up(app: &mut RustiumApp, _: &AskUp, _: &mut Window, cx: &mut Context<RustiumApp>) {
    app.ask.highlight = app.ask.highlight.saturating_sub(1);
    cx.notify();
}

pub fn on_down(app: &mut RustiumApp, _: &AskDown, _: &mut Window, cx: &mut Context<RustiumApp>) {
    app.ask.highlight = (app.ask.highlight + 1).min(app.ask.suggestions.len().saturating_sub(1));
    cx.notify();
}

pub fn on_close(app: &mut RustiumApp, _: &AskClose, window: &mut Window, cx: &mut Context<RustiumApp>) {
    close(app, window, cx);
}

/// Enter: runs the highlighted suggestion, or says why the words did not work.
pub fn on_run(app: &mut RustiumApp, _: &AskRun, window: &mut Window, cx: &mut Context<RustiumApp>) {
    if let Some(command) = app.ask.suggestions.get(app.ask.highlight).cloned() {
        perform(app, command.intent, window, cx);
        return;
    }
    let text = app.ask.input.read(cx).value().to_string();
    if let Some(Understood::Unsure(reply)) = intent::understand(&text, &ctx(app)) {
        app.ask.say(reply, false);
        cx.notify();
    }
}

/// Runs a command and shows its answer beside the orb.
pub fn perform(app: &mut RustiumApp, intent: Intent, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let done = run::run(app, intent, window, cx);
    app.ask.say(done.reply, done.ok);
    app.ask.input.update(cx, |state, cx| state.set_value("", window, cx));
    app.ask.highlight = 0;
    if done.close {
        close(app, window, cx);
    } else {
        suggest(app, cx);
    }
}

/// The orb was pressed: talk if voice is set up, else offer to set it up.
fn press_orb(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    if app.ask.talk == Some(Talk::Clicked) {
        stop_talking(app, cx);
        return;
    }
    app.ask.pressed = Some(Instant::now());
    start_talking(app, Talk::Hold, cx);
}

/// The orb was let go: a short press keeps listening, a long one stops.
fn release_orb(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let Some(pressed) = app.ask.pressed.take() else { return };
    if app.ask.talk == Some(Talk::Hold) {
        if pressed.elapsed() < CLICK {
            app.ask.talk = Some(Talk::Clicked);
            listen_until_quiet(app, cx);
        } else {
            stop_talking(app, cx);
        }
    }
}

fn start_talking(app: &mut RustiumApp, how: Talk, cx: &mut Context<RustiumApp>) {
    if app.ask.model.status() != Status::Ready {
        app.ask.offer = true;
        cx.notify();
        return;
    }
    app.ask.talk = Some(how);
    app.ask.reply = None;
    let _busy = crate::watchdog::doing("starting the microphone");
    app.ask.speech.update(cx, |speech, cx| speech.start(cx));
    cx.notify();
}

/// The talk key or the orb was let go: turn what was heard into a command.
pub fn stop_talking(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    if app.ask.talk.take().is_some() {
        app.ask.speech.update(cx, |speech, cx| speech.stop(cx));
        cx.notify();
    }
}

/// After a click on the orb: stop once the speaker has said something and
/// gone quiet, or after eight seconds.
fn listen_until_quiet(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let speech = app.ask.speech.downgrade();
    cx.spawn(async move |this, cx| {
        let began = Instant::now();
        let mut spoke = false;
        let mut quiet = 0u32;
        loop {
            cx.background_executor().timer(Duration::from_millis(100)).await;
            let Ok(Some(level)) = speech.update(cx, |s, _| s.status().is_capturing().then(|| s.levels().last().unwrap_or(0.0)))
            else {
                return;
            };
            spoke |= level > 0.15;
            quiet = if level < 0.05 { quiet + 1 } else { 0 };
            if (spoke && quiet >= 9) || began.elapsed() > Duration::from_secs(8) {
                let _ = this.update(cx, |app, cx| {
                    if app.ask.talk == Some(Talk::Clicked) {
                        stop_talking(app, cx);
                    }
                });
                return;
            }
        }
    })
    .detach();
}

/// What the voice heard, once it is turned into words.
fn heard(app: &mut RustiumApp, event: &SpeechEvent, window: &mut Window, cx: &mut Context<RustiumApp>) {
    match event {
        SpeechEvent::Final(text) => {
            app.ask.talk = None;
            let text = text.trim().to_string();
            if text.is_empty() {
                app.ask.say(t!("ask-heard-nothing", keys = talk_keys()), false);
                cx.notify();
                return;
            }
            app.ask.input.update(cx, |state, cx| state.set_value(text.clone(), window, cx));
            suggest(app, cx);
            match intent::understand(&text, &ctx(app)) {
                // A misheard name must not cancel the wrong download: Enter confirms.
                Some(Understood::Command(command @ Command { intent: Intent::Cancel(id), .. })) => {
                    app.ask.highlight = 0;
                    app.ask.suggestions.insert(0, command);
                    app.ask.suggestions.dedup_by(|a, b| a.intent == b.intent);
                    // As before: the name in lower case, as the command was.
                    let name = intent::name_of(id, &ctx(app)).to_lowercase();
                    app.ask.say(t!("ask-confirm-cancel", key = t!("key-enter"), name = name), true);
                }
                Some(Understood::Command(command)) => perform(app, command.intent, window, cx),
                Some(Understood::Unsure(reply)) => app.ask.say(reply, false),
                None => app.ask.say(t!("ask-heard-no-command"), false),
            }
            cx.notify();
        }
        SpeechEvent::Error(err) => {
            app.ask.talk = None;
            let reply = match err {
                SpeechError::PermissionDenied => t!("ask-mic-off"),
                SpeechError::NoInputDevice => t!("ask-no-mic"),
                other => t!("ask-hear-failed", error = other.to_string()),
            };
            app.ask.say(reply, false);
            cx.notify();
        }
        SpeechEvent::Cancelled => {
            app.ask.talk = None;
            cx.notify();
        }
        SpeechEvent::Started | SpeechEvent::Partial(_) => {}
    }
}

/// Agrees to fetch the voice model.
fn get_voice(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    app.ask.model.get();
    cx.notify();
}

/// Turns voice off and deletes the model.
fn remove_voice(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    app.ask.model.remove();
    app.ask.say(t!("ask-voice-removed"), true);
    cx.notify();
}

/// What the face should show now, and which answer it is showing.
fn mood(app: &mut RustiumApp, cx: &App) -> (Mood, u32) {
    if let Some(held) = held_mood() {
        app.ask.answer.hold(held);
        return (held, app.ask.answer.now().1);
    }
    let status = app.ask.speech.read(cx).status();
    let model = app.ask.model.status();
    if model != app.ask.seen {
        match &model {
            Status::Ready => app.ask.say(t!("ask-voice-ready", keys = talk_keys()), true),
            Status::Failed(err) => app.ask.say(err.clone(), false),
            _ => {}
        }
        if model == Status::Ready {
            app.ask.offer = false;
            app.ask.moonshine.warm();
        }
        app.ask.seen = model.clone();
    }
    let (answer, stamp) = app.ask.answer.now();
    if status.is_capturing() {
        (Mood::Listening, stamp)
    } else if status.is_active() || matches!(model, Status::Getting(_) | Status::Checking) {
        (Mood::Thinking, stamp)
    } else {
        (answer, stamp)
    }
}

/// Test switches, for trying the bar without a keyboard or a voice:
/// RUSTIUM_ASK_OPEN opens it at start, RUSTIUM_ASK_TYPE types into it,
/// RUSTIUM_ASK_RUN presses Enter, RUSTIUM_ASK_MOOD holds the face in a mood
/// (idle, listening, thinking, done) and RUSTIUM_ASK_WAV speaks a WAV file.
pub fn test_switches(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    if std::env::var_os("RUSTIUM_ASK_OPEN").is_none() {
        return;
    }
    open(app, window, cx);
    if let Ok(text) = std::env::var("RUSTIUM_ASK_TYPE") {
        app.ask.input.update(cx, |state, cx| state.set_value(text, window, cx));
        suggest(app, cx);
    }
    if std::env::var_os("RUSTIUM_ASK_RUN").is_some() {
        on_run(app, &AskRun, window, cx);
    }
    if std::env::var_os("RUSTIUM_ASK_WAV").is_some() {
        start_talking(app, Talk::Hold, cx);
        let seconds = std::env::var("RUSTIUM_ASK_WAV_SECONDS").ok().and_then(|s| s.parse::<f32>().ok()).unwrap_or(3.0);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs_f32(seconds + 0.4)).await;
            let _ = this.update(cx, stop_talking);
        })
        .detach();
    }
}

/// A mood held for screenshots (RUSTIUM_ASK_MOOD).
fn held_mood() -> Option<Mood> {
    match std::env::var("RUSTIUM_ASK_MOOD").ok()?.as_str() {
        "idle" => Some(Mood::Idle),
        "listening" => Some(Mood::Listening),
        "thinking" => Some(Mood::Thinking),
        "done" => Some(Mood::Done),
        "unsure" => Some(Mood::Unsure),
        _ => None,
    }
}
