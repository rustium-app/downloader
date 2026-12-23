//! What a press means. One press on the orb, or on the Just ask key while the
//! bar is open, starts listening at once; the next press stops and answers.
//! Listening also stops by itself once the speaker has gone quiet. Escape, or
//! closing the bar, cancels. Holding the key down still talks for as long as
//! it is held (kept for those who used it, never taught).

use std::time::{Duration, Instant};

/// How the bar is listening now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Talk {
    /// Started by a press: until the next press or a pause in speech.
    Tap,
    /// The key is held down: until it is let go.
    Held,
}

/// What to do about a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Open the bar.
    Open,
    /// Start listening (a tap).
    Listen,
    /// Listen for as long as the key is held: start, or carry on as held.
    Hold,
    /// Stop listening and turn what was said into a command.
    Answer,
    /// Stop listening and drop what was heard.
    Cancel,
    /// Close the bar.
    Close,
    Nothing,
}

/// The orb was pressed.
pub fn orb(talk: Option<Talk>) -> Step {
    if talk.is_some() { Step::Answer } else { Step::Listen }
}

/// Escape: cancels listening; with nothing to cancel, closes the bar.
pub fn escape(talk: Option<Talk>) -> Step {
    if talk.is_some() { Step::Cancel } else { Step::Close }
}

/// Repeats of a held key come far closer together than this; two presses of
/// the key, with a release between them, are told apart by the release.
const REPEAT: Duration = Duration::from_millis(700);

/// What the current press of the key has done so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Began {
    #[default]
    Nothing,
    Opened,
    Listened,
    Held,
}

/// The Just ask key (Ctrl+K, ⌘K on a Mac): its presses, repeats and release.
#[derive(Debug, Default)]
pub struct Key {
    down: bool,
    last: Option<Instant>,
    began: Began,
}

impl Key {
    /// The key went down, or repeats because it is held. `open`: the bar is open.
    pub fn down(&mut self, now: Instant, open: bool, talk: Option<Talk>) -> Step {
        let repeat = self.down && self.last.is_some_and(|last| now.saturating_duration_since(last) < REPEAT);
        self.last = Some(now);
        self.down = true;
        if repeat {
            // Held: the press that opened the bar, or that began a listen, talks while held.
            return match (self.began, talk) {
                (Began::Opened, None) | (Began::Listened, Some(Talk::Tap)) => {
                    self.began = Began::Held;
                    Step::Hold
                }
                _ => Step::Nothing,
            };
        }
        if !open {
            self.began = Began::Opened;
            return Step::Open;
        }
        if talk.is_some() {
            self.began = Began::Nothing;
            Step::Answer
        } else {
            self.began = Began::Listened;
            Step::Listen
        }
    }

    /// The key was let go: a held talk ends and answers; a tap keeps listening.
    pub fn up(&mut self, talk: Option<Talk>) -> Step {
        self.down = false;
        let held = std::mem::take(&mut self.began) == Began::Held;
        if held && talk == Some(Talk::Held) { Step::Answer } else { Step::Nothing }
    }
}

/// Hears the voice's loudness ten times a second while a tap listens, and
/// says when to stop: once something was said and then nearly a second of
/// quiet, or after eight seconds in all.
#[derive(Debug, Default)]
pub struct Quiet {
    spoke: bool,
    quiet: u32,
    ticks: u32,
}

/// Ticks of quiet after speech before the answer (a tick is 100 ms).
const QUIET_TICKS: u32 = 9;
/// The longest a tap listens, in ticks.
const MOST_TICKS: u32 = 80;

impl Quiet {
    /// One tick's loudness (0 to 1); true when it is time to stop.
    pub fn hear(&mut self, level: f32) -> bool {
        self.ticks += 1;
        self.spoke |= level > 0.15;
        self.quiet = if level < 0.05 { self.quiet + 1 } else { 0 };
        (self.spoke && self.quiet >= QUIET_TICKS) || self.ticks >= MOST_TICKS
    }
}

#[cfg(test)]
mod tests {
    use super::{Key, Quiet, Step, Talk, escape, orb};
    use std::time::{Duration, Instant};

    #[test]
    fn press_listens_press_again_answers() {
        assert_eq!(orb(None), Step::Listen);
        assert_eq!(orb(Some(Talk::Tap)), Step::Answer);
        // A press is complete in itself: nothing waits for the button to come up.
        assert_eq!(orb(Some(Talk::Held)), Step::Answer);
    }

    #[test]
    fn escape_cancels_listening_then_closes() {
        assert_eq!(escape(Some(Talk::Tap)), Step::Cancel);
        assert_eq!(escape(Some(Talk::Held)), Step::Cancel);
        assert_eq!(escape(None), Step::Close);
    }

    #[test]
    fn the_key_opens_then_listens_then_answers() {
        let mut key = Key::default();
        let t = Instant::now();
        assert_eq!(key.down(t, false, None), Step::Open);
        assert_eq!(key.up(None), Step::Nothing);
        assert_eq!(key.down(t + Duration::from_millis(300), true, None), Step::Listen);
        // A quick press: letting go keeps listening.
        assert_eq!(key.up(Some(Talk::Tap)), Step::Nothing);
        assert_eq!(key.down(t + Duration::from_millis(600), true, Some(Talk::Tap)), Step::Answer);
        assert_eq!(key.up(None), Step::Nothing);
    }

    #[test]
    fn holding_the_key_still_talks_until_let_go() {
        let mut key = Key::default();
        let t = Instant::now();
        assert_eq!(key.down(t, true, None), Step::Listen);
        // The system repeats a held key: the first repeat makes it a held talk, the rest do nothing.
        assert_eq!(key.down(t + Duration::from_millis(500), true, Some(Talk::Tap)), Step::Hold);
        assert_eq!(key.down(t + Duration::from_millis(533), true, Some(Talk::Held)), Step::Nothing);
        assert_eq!(key.up(Some(Talk::Held)), Step::Answer);

        // Held from a closed bar: it opens, then talks while held.
        let mut key = Key::default();
        assert_eq!(key.down(t, false, None), Step::Open);
        assert_eq!(key.down(t + Duration::from_millis(500), true, None), Step::Hold);
        assert_eq!(key.up(Some(Talk::Held)), Step::Answer);
    }

    #[test]
    fn a_missed_release_does_not_swallow_the_next_press() {
        let mut key = Key::default();
        let t = Instant::now();
        assert_eq!(key.down(t, true, None), Step::Listen);
        // No release reached the bar; a press a second later is a new press.
        assert_eq!(key.down(t + Duration::from_secs(1), true, Some(Talk::Tap)), Step::Answer);
    }

    #[test]
    fn a_tap_stops_after_speech_and_a_pause() {
        let mut quiet = Quiet::default();
        // Silence before speaking does not stop it.
        assert!((0..20).all(|_| !quiet.hear(0.0)));
        assert!(!quiet.hear(0.6));
        assert!(!quiet.hear(0.4));
        let stopped_after = (1..=20).find(|_| quiet.hear(0.01));
        assert_eq!(stopped_after, Some(9));

        // Nobody speaks: it gives up after eight seconds.
        let mut quiet = Quiet::default();
        assert_eq!((1..=100).find(|_| quiet.hear(0.0)), Some(80));
    }
}
