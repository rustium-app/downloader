//! "Your phone": pair a phone by QR code so it can send links to this
//! computer and follow its downloads. The link itself (port, keys, protocol)
//! is the rustium-phone-link crate; this is its menu, its pairing screen and
//! the bridge to the download list.
//!
//! The link runs only while a phone is paired or a pairing code shows, so
//! Windows asks about network access only when the user pairs a phone.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{ActiveTheme as _, Selectable, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::*;
use qrcode::QrCode;
use rustium_phone_link::{Activity, Downloads, Event, Item, LinkConfig, Pairing, PhoneLink};
use rustium_engine::{DownloadId, DownloadSnapshot, DownloadState};

use crate::app::RustiumApp;
use crate::icons::{self, Glyph};
use crate::share;

actions!(rustium, [OpenPhone]);

/// The running link, while a phone is paired or a code shows.
static LINK: Mutex<Option<PhoneLink>> = Mutex::new(None);
/// The download list as the phone sees it, copied on the app's own thread.
static ACTIVITY: Mutex<Activity> = Mutex::new(Activity { down: 0, up: 0, items: Vec::new() });
/// What phones asked for, done on the app's own thread.
static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());
static MENU_OPEN: AtomicBool = AtomicBool::new(false);
/// "Remember this phone" on the pairing screen; unticked for each new code.
static REMEMBER: AtomicBool = AtomicBool::new(false);
/// The pairing screen is open; when it closes, its code stops working.
static PAIRING_OPEN: AtomicBool = AtomicBool::new(false);
static SCREEN: Mutex<Option<Screen>> = Mutex::new(None);

enum Job {
    Add(String, mpsc::Sender<Result<u64, String>>),
    Pause(u64),
    Resume(u64),
}

#[derive(Clone)]
enum Screen {
    Code(Pairing, Option<QrCode>),
    Paired(String),
    Failed(String),
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the link asks of the app. It never holds the engine, so the engine
/// still shuts down (saving every download) when the window closes.
struct Bridge;

impl Downloads for Bridge {
    fn activity(&self) -> Activity {
        lock(&ACTIVITY).clone()
    }

    fn add(&self, url: &str) -> Result<u64, String> {
        let (reply, answer) = mpsc::channel();
        lock(&JOBS).push(Job::Add(url.to_string(), reply));
        answer
            .recv_timeout(Duration::from_secs(4))
            .unwrap_or_else(|_| Err("Rustium Downloader on the computer is busy. Try again.".into()))
    }

    fn pause(&self, id: u64) {
        lock(&JOBS).push(Job::Pause(id));
    }

    fn resume(&self, id: u64) {
        lock(&JOBS).push(Job::Resume(id));
    }
}

/// Test copies (their own data folder) can set the computer's name, the
/// address in the code and a screen to open, for screenshots.
fn test_value(name: &str) -> Option<String> {
    std::env::var_os("RUSTIUM_DATA_DIR")?;
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn running() -> Option<PhoneLink> {
    lock(&LINK).clone()
}

fn start() -> Result<PhoneLink, String> {
    let mut slot = lock(&LINK);
    if let Some(link) = slot.as_ref() {
        return Ok(link.clone());
    }
    let data_dir = crate::integrations::data_dir().ok_or_else(|| t!("phone-no-data-folder"))?;
    let name = test_value("RUSTIUM_PHONE_NAME").unwrap_or_else(rustium_phone_link::computer_name);
    // Developer switch, like RUSTIUM_CAST_LOOPBACK: this computer only, no firewall prompt.
    let loopback = std::env::var_os("RUSTIUM_PHONE_LOOPBACK").is_some();
    let link = PhoneLink::start(LinkConfig { data_dir, name, loopback }, Arc::new(Bridge))
        .map_err(|e| t!("phone-link-failed", error = e.to_string()))?;
    *slot = Some(link.clone());
    Ok(link)
}

/// Closes the port when nothing needs it: no phone paired, no code showing.
fn stop_if_idle() {
    let mut slot = lock(&LINK);
    if slot.as_ref().is_some_and(|link| link.phones().is_empty() && !link.code_waiting()) {
        if let Some(link) = slot.take() {
            link.stop();
        }
    }
}

/// Starts the link when a phone is paired, and handles what phones ask for.
pub fn attach(view: &Entity<RustiumApp>, window: &mut Window, cx: &mut App) {
    let paired = crate::integrations::data_dir().is_some_and(|dir| rustium_phone_link::should_run(&dir));
    if paired {
        if let Err(err) = start() {
            eprintln!("rustium-downloader: {err}");
        }
    }
    cx.on_action(|_: &OpenPhone, cx| {
        MENU_OPEN.fetch_xor(true, Ordering::SeqCst);
        cx.refresh_windows();
    });
    let show = test_value("RUSTIUM_PHONE_SHOW");
    if show.as_deref() == Some("menu") {
        MENU_OPEN.store(true, Ordering::SeqCst);
    }
    let mut show_pairing = show.as_deref() == Some("pair");
    view.update(cx, |_, cx| {
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(200)).await;
            let alive = this.update_in(cx, |app, window, cx| {
                if std::mem::take(&mut show_pairing) {
                    open_pairing(window, cx);
                }
                tick(app, window, cx);
            });
            if alive.is_err() {
                break;
            }
        })
        .detach();
    });
}

fn tick(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let Some(link) = running() else { return };
    *lock(&ACTIVITY) = Activity {
        down: app.total_speed(),
        up: app.total_upload(),
        items: app.downloads.iter().map(item).collect(),
    };
    let jobs = std::mem::take(&mut *lock(&JOBS));
    if !jobs.is_empty() {
        for job in jobs {
            match job {
                Job::Add(url, reply) => {
                    let _ = reply.send(app.engine.add(&url).map(|id| id.0).map_err(|e| e.to_string()));
                }
                Job::Pause(id) => app.engine.pause(DownloadId(id)),
                Job::Resume(id) => app.engine.resume(DownloadId(id)),
            }
        }
        app.refresh(cx);
    }
    for event in link.take_events() {
        let note = match event {
            Event::Paired { phone } => {
                *lock(&SCREEN) = Some(Screen::Paired(phone.clone()));
                Notification::success(t!("phone-paired-line")).title(t!("phone-paired", phone = phone.as_str()))
            }
            Event::Added { phone, id, url } => {
                let name = app.downloads.iter().find(|d| d.id == DownloadId(id)).map_or(url, |d| d.file_name.clone());
                Notification::info(name).title(t!("phone-from", phone = phone.as_str()))
            }
        };
        window.push_notification(note, cx);
        window.refresh();
    }
    if PAIRING_OPEN.load(Ordering::SeqCst) && !window.has_active_dialog(cx) {
        PAIRING_OPEN.store(false, Ordering::SeqCst);
        *lock(&SCREEN) = None;
        link.drop_code();
        stop_if_idle();
    }
}

/// One download, in the phone's words.
fn item(d: &DownloadSnapshot) -> Item {
    let state = match &d.state {
        DownloadState::Completed => "done",
        DownloadState::Failed(_) => "failed",
        _ if d.checking => "checking",
        DownloadState::Queued => "queued",
        DownloadState::Connecting => "connecting",
        DownloadState::Downloading => "downloading",
        DownloadState::Paused => "paused",
    };
    Item {
        id: d.id.0,
        name: d.file_name.clone(),
        state,
        total: d.total,
        done: d.downloaded,
        speed: d.speed_bps,
        eta: d.eta_secs,
    }
}

/// The Phone menu is open (its tile stays lit).
pub fn menu_open() -> bool {
    MENU_OPEN.load(Ordering::SeqCst)
}

/// The toolbar's Phone tile, `tile` with its tooltip, opening the Phone menu.
///
/// Every title bar button keeps the press for itself (`occlude`, so the bar
/// behind it is not a caption to drag), which also hides the press from the
/// popover's own wrapper around the tile. So the tile opens and closes the
/// menu itself. A press outside the open menu, Escape, or the shortcut close
/// it, through `on_open_change` and `OpenPhone`.
pub fn button(tile: Stateful<Div>) -> impl IntoElement {
    let open = menu_open();
    let tile = tile.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        // With the menu open, the popover has already closed it during this
        // press (a press outside its content); `open` is what this frame drew,
        // so the press closes the menu rather than opening it again.
        MENU_OPEN.store(!open, Ordering::SeqCst);
        cx.stop_propagation();
        window.refresh();
    });
    Popover::new("phone-menu")
        .anchor(Anchor::TopRight)
        .open(open)
        .on_open_change(|open, window, _| {
            MENU_OPEN.store(*open, Ordering::SeqCst);
            window.refresh();
        })
        .trigger(Trigger(tile))
        .content(|_, window, cx| menu(window, cx))
}

/// Lets a toolbar tile open a popover.
#[derive(IntoElement)]
struct Trigger(Stateful<Div>);

impl Selectable for Trigger {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        false
    }
}

impl RenderOnce for Trigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

fn last_used(seen_at: u64) -> String {
    let ago = rustium_phone_link::unix_now().saturating_sub(seen_at);
    match ago {
        0..60 => t!("phone-used-now"),
        60..3600 => t!("phone-used-minutes", count = ago / 60),
        3600..86_400 => t!("phone-used-hours", count = ago / 3600),
        _ => t!("phone-used-days", count = ago / 86_400),
    }
}

fn menu(_: &mut Window, cx: &mut Context<PopoverState>) -> impl IntoElement {
    let phones = running().map(|link| link.phones()).unwrap_or_default();
    let t = cx.theme();
    let (muted, radius, row_bg) = (t.muted_foreground, t.radius, t.muted);
    let rows = phones.iter().enumerate().map(|(ix, phone)| {
        let id = phone.id.clone();
        h_flex()
            .w_full()
            .gap_2()
            .px_2()
            .py(px(6.))
            .rounded(radius)
            .bg(row_bg)
            .child(icons::sized(Glyph::Phone, 16., cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_sm().truncate().child(phone.name.clone()))
                    .child(div().text_xs().text_color(muted).child(if phone.remember { last_used(phone.seen_at) } else { t!("phone-session") })),
            )
            .child(
                Button::new(SharedString::from(format!("remove-phone-{ix}")))
                    .ghost()
                    .xsmall()
                    .label(t!("phone-remove"))
                    .tooltip(t!("phone-remove-tip"))
                    .on_click(move |_, window, _| {
                        if let Some(link) = running() {
                            link.remove(&id);
                        }
                        stop_if_idle();
                        window.refresh();
                    }),
            )
    });
    v_flex()
        .w(px(300.))
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .child(icons::sized(Glyph::Phone, 16., cx))
                .child(div().text_sm().font_semibold().child(t!("phone-menu-title"))),
        )
        .child(div().text_xs().text_color(muted).child(t!("phone-menu-line")))
        .child(if phones.is_empty() {
            div().w_full().px_2().py(px(6.)).rounded(radius).bg(row_bg).text_xs().text_color(muted).child(t!("phone-none")).into_any_element()
        } else {
            v_flex().gap_1().children(rows).into_any_element()
        })
        .child(
            Button::new("pair-phone")
                .primary()
                .small()
                .w_full()
                .label(if phones.is_empty() { t!("phone-pair") } else { t!("phone-pair-another") })
                .tooltip(t!("phone-pair-tip"))
                .on_click(|_, window, cx| {
                    MENU_OPEN.store(false, Ordering::SeqCst);
                    open_pairing(window, cx);
                }),
        )
        .child(div().text_xs().text_color(muted).child(t!("phone-where")))
}

/// The pairing screen: a fresh code, until a phone uses it.
pub fn open_pairing(window: &mut Window, cx: &mut App) {
    REMEMBER.store(false, Ordering::SeqCst);
    let screen = start()
        .and_then(|link| link.pairing(test_value("RUSTIUM_PHONE_HOST").as_deref()).map_err(|_| t!("phone-no-network")))
        .map(|pairing| {
            let qr = QrCode::new(pairing.link.as_bytes()).ok();
            // Test copies leave the code where a test phone can read it.
            if let Some(dir) = crate::integrations::data_dir().filter(|_| std::env::var_os("RUSTIUM_DATA_DIR").is_some()) {
                let _ = std::fs::write(dir.join("phone-pairing.txt"), &pairing.link);
            }
            Screen::Code(pairing, qr)
        })
        .unwrap_or_else(Screen::Failed);
    *lock(&SCREEN) = Some(screen);
    PAIRING_OPEN.store(true, Ordering::SeqCst);
    window.open_dialog(cx, |dialog, _, cx| {
        let screen = lock(&SCREEN).clone();
        dialog
            .title(t!("phone-pair-title"))
            .w(px(440.))
            .child(pairing_body(screen, cx))
            .footer(DialogFooter::new().child(DialogClose::new().child(Button::new("phone-done").primary().label(t!("tv-done")))))
    });
}

fn pairing_body(screen: Option<Screen>, cx: &App) -> AnyElement {
    let t = cx.theme();
    let muted = t.muted_foreground;
    match screen {
        Some(Screen::Code(pairing, qr)) => {
            v_flex()
                .gap_4()
                .items_center()
                .child(share::qr_tile(qr.as_ref(), cx))
                .child(div().text_sm().text_color(muted).text_center().child(t!("phone-pair-scan")))
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .px_3()
                        .py_2()
                        .rounded(t.radius)
                        .bg(t.muted)
                        .child(icons::sized(Glyph::Wifi, 16., cx))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(div().text_sm().truncate().child(pairing.name.clone()))
                                .child(div().text_xs().text_color(muted).child(pairing.address.clone())),
                        ),
                )
                .child(div().text_xs().text_color(muted).text_center().child(t!("phone-pair-once")))
                .child(
                    v_flex()
                        .w_full()
                        .gap_1()
                        .child(
                            Checkbox::new("phone-remember")
                                .checked(REMEMBER.load(Ordering::SeqCst))
                                .label(t!("phone-remember"))
                                .on_click(|checked, window, _| {
                                    REMEMBER.store(*checked, Ordering::SeqCst);
                                    if let Some(link) = running() {
                                        link.remember_code(*checked);
                                    }
                                    window.refresh();
                                }),
                        )
                        .child(div().pl(px(24.)).text_xs().text_color(muted).child(t!("phone-remember-line"))),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_start()
                        .child(icons::sized(Glyph::Info, 14., cx))
                        .child(div().flex_1().text_xs().text_color(muted).child(t!("phone-trust"))),
                )
                .into_any_element()
        }
        Some(Screen::Paired(phone)) => v_flex()
            .gap_3()
            .items_center()
            .py_6()
            .child(icons::sized(Glyph::Done, 32., cx))
            .child(div().text_base().font_semibold().child(t!("phone-paired", phone = phone.as_str())))
            .child(div().text_sm().text_color(muted).text_center().child(t!("phone-paired-line")))
            .into_any_element(),
        Some(Screen::Failed(err)) => h_flex()
            .gap_2()
            .child(icons::sized(Glyph::Warning, 16., cx))
            .child(div().flex_1().text_sm().child(err))
            .into_any_element(),
        None => div().into_any_element(),
    }
}

#[cfg(test)]
#[path = "phone_tests.rs"]
mod tests;
