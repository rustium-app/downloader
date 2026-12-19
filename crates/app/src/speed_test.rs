//! The speed test page, as on the phone: every network alone (each speed shows as it finishes),
//! then all of them together, the way Rustium downloads; or one network alone. The result can
//! be shared as a picture (`share_card`), saved and copied in one go.

use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rustium_engine::speedtest::PHONE_PLAN_MB;
use rustium_engine::{NetworkId, NetworkInfo, NetworkKind, SpeedPlan, SpeedResult, SpeedStage, SpeedTarget, SpeedTest, SpeedTestState};

use crate::app::RustiumApp;
use crate::dash_parts::{card, figure, ink, note, title};
use crate::icons::{self, Glyph};
use crate::trace_chart::{self, Trace};
use crate::{palette, premium, share_card, theme};

/// The page's state, kept while the app runs.
pub struct Page {
    /// The page is the chosen view.
    pub open: bool,
    /// Every network alone, then all together; otherwise `alone` only.
    pub every: bool,
    pub alone: Option<NetworkId>,
    test: Option<SpeedTest>,
    /// What the test found, kept after it finishes.
    pub(crate) state: SpeedTestState,
    /// Where the last share picture went.
    pub(crate) picture: Option<PathBuf>,
}

impl Page {
    pub fn new() -> Self {
        Self { open: false, every: true, alone: None, test: None, state: SpeedTestState::default(), picture: None }
    }

    pub fn running(&self) -> bool {
        self.test.as_ref().is_some_and(SpeedTest::running)
    }

    /// Stops a running test.
    pub fn stop(&mut self) {
        if let Some(test) = &self.test {
            test.stop();
        }
    }
}

/// Test switches (never set by people): another speed test server, shorter stages and a cap
/// on the bytes each stage moves, for test runs that must stay small.
fn test_plan(mut plan: SpeedPlan) -> SpeedPlan {
    if let Some(server) = std::env::var_os("RUSTIUM_TEST_SPEED_SERVER") {
        plan.server = server.to_string_lossy().trim_end_matches('/').to_string();
    }
    if let Some(secs) = std::env::var("RUSTIUM_TEST_SPEED_SECONDS").ok().and_then(|s| s.parse::<f32>().ok()) {
        plan.seconds = (secs, secs);
    }
    if let Some(mb) = std::env::var("RUSTIUM_TEST_SPEED_MOST_MB").ok().and_then(|s| s.parse::<u64>().ok()) {
        plan.most_bytes = Some(mb * 1_000_000);
    }
    plan
}

/// Test switch: RUSTIUM_TEST_NETWORKS="Wi-Fi=wifi@127.0.0.1,Mobile data=phone@127.0.0.1" starts
/// the engine on exactly these networks (each bound to its address), so the screens for several
/// networks can be seen on a computer that has one.
pub fn test_engine(config: &rustium_engine::EngineConfig) -> Option<anyhow::Result<rustium_engine::Engine>> {
    let spec = std::env::var("RUSTIUM_TEST_NETWORKS").ok()?;
    let networks = spec
        .split(',')
        .filter_map(|item| {
            let (name, rest) = item.split_once('=')?;
            let (kind, ip) = rest.split_once('@')?;
            let kind = match kind {
                "wifi" => NetworkKind::WiFi,
                "ethernet" => NetworkKind::Ethernet,
                "phone" => NetworkKind::Phone,
                _ => NetworkKind::Other,
            };
            Some(NetworkInfo { id: NetworkId(name.into()), name: name.into(), kind, local_ip: ip.parse().ok()?, enabled: true, speed_bps: 0 })
        })
        .collect();
    Some(rustium_engine::Engine::with_networks(config.clone(), networks))
}

impl RustiumApp {
    pub fn open_speed_test(&mut self, cx: &mut Context<Self>) {
        self.speed.open = true;
        cx.notify();
    }

    /// Whether the speed test page is on screen (like the dashboard, it gives
    /// way to stream mode and the tour).
    pub fn on_speed_test(&self) -> bool {
        self.speed.open && !self.stream_select && self.tour.is_none()
    }

    /// Whether the download list is on screen.
    pub fn on_list(&self) -> bool {
        !self.on_dashboard() && !self.on_speed_test()
    }
}

/// Starts a test the way the page is set.
pub fn start(app: &mut RustiumApp, cx: &mut Context<RustiumApp>) {
    let networks = app.engine.speed_test_networks();
    let plan = if app.speed.every || networks.len() < 2 {
        SpeedPlan::every_network()
    } else {
        match chosen(&app.speed, &networks) {
            Some(id) => SpeedPlan::one(id),
            None => return,
        }
    };
    app.speed.state = SpeedTestState::default();
    app.speed.picture = None;
    app.speed.test = Some(app.engine.start_speed_test(test_plan(plan)));
    cx.notify();
}

/// The network picked for "One network": the user's pick, else the first that is not a phone.
fn chosen(page: &Page, networks: &[NetworkInfo]) -> Option<NetworkId> {
    page.alone
        .clone()
        .filter(|id| networks.iter().any(|n| &n.id == id))
        .or_else(|| networks.iter().find(|n| n.kind != NetworkKind::Phone).or(networks.first()).map(|n| n.id.clone()))
}

fn mbps(bps: u64) -> String {
    share_card::mbps(bps)
}

/// What the page says the test is doing.
fn doing(state: &SpeedTestState, networks: usize) -> String {
    match state.now {
        Some((ix, stage)) => {
            let name = state.results.get(ix).map_or("", |r| r.name.as_str());
            let what = match stage {
                SpeedStage::Ping => "Ping",
                SpeedStage::Download => "Download",
                SpeedStage::Upload => "Upload",
            };
            format!("{what}  \u{b7}  {name}")
        }
        None => match best(state) {
            Some(r) if state.finished => format!("Fastest: {}", r.name),
            _ if networks > 1 => "Choose how to test, then start".into(),
            _ => "Press Start to measure".into(),
        },
    }
}

fn best(state: &SpeedTestState) -> Option<&SpeedResult> {
    state.results.iter().filter(|r| r.down_bps.is_some()).max_by_key(|r| r.down_bps)
}

pub fn render(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) -> AnyElement {
    if let Some(test) = &app.speed.test {
        app.speed.state = test.state();
    }
    let networks = app.engine.speed_test_networks();
    let running = app.speed.running();
    let ink = ink(cx);
    let state = app.speed.state.clone();
    let width = f32::from(window.viewport_size().width) - 236.0;
    let per_row = if width < 760.0 { 1 } else if width < 1250.0 { 2 } else { 3 };

    let mut cards: Vec<AnyElement> = state.results.iter().enumerate().map(|(ix, r)| result_card(ix, r, &state, cx).into_any_element()).collect();
    let mut rows = Vec::new();
    while !cards.is_empty() {
        let rest = cards.split_off(per_row.min(cards.len()));
        let mut line = h_flex().items_stretch().gap(px(10.));
        let filled = cards.len();
        for c in std::mem::replace(&mut cards, rest) {
            line = line.child(div().flex_1().min_w_0().flex().child(c));
        }
        // Keeps a short last line's cards the width of the others.
        for _ in filled..per_row {
            line = line.child(div().flex_1());
        }
        rows.push(line);
    }
    let shareable = state.finished && share_card::shareable(&state.results);
    let busy = app.downloads.iter().any(|d| crate::app::is_active(&d.state));

    v_flex()
        .flex_1()
        .min_h_0()
        .when(ink.dark, |this| this.bg(palette::page()).when(premium::glass(), |this| this.rounded_tl(px(11.))))
        .font_features(premium::tabular())
        .child(
            v_flex()
                .px_6()
                .pt_4()
                .pb_2p5()
                .child(div().text_lg().font_semibold().child("Speed test"))
                .child(div().text_xs().text_color(cx.theme().muted_foreground).child("How fast your networks really are")),
        )
        .child(
            div().id("speed-test").flex_1().min_h_0().overflow_y_scroll().child(
                v_flex()
                    .px(px(20.))
                    .pt_0p5()
                    .pb_5()
                    .gap(px(10.))
                    .child(hero(app, &networks, &state, running, cx))
                    .children(rows)
                    .when(shareable, |this| this.child(share_row(app, cx)))
                    .child(
                        div()
                            .px(px(4.))
                            .text_size(px(11.))
                            .text_color(cx.theme().muted_foreground)
                            .child(if busy {
                                "Measured against Cloudflare's speed test servers. Downloads running now share the networks with the test."
                            } else {
                                "Measured against Cloudflare's speed test servers. Results depend on the computer, its networks and the time of day."
                            }),
                    ),
            ),
        )
        .into_any_element()
}

/// The live figure, how to test, and Start or Stop.
fn hero(app: &RustiumApp, networks: &[NetworkInfo], state: &SpeedTestState, running: bool, cx: &mut Context<RustiumApp>) -> Div {
    let ramp = palette::download_ramp();
    let shown = if running { state.live_bps } else { best(state).and_then(|r| r.down_bps).unwrap_or(0) };
    let uploading = running && matches!(state.now, Some((_, SpeedStage::Upload)));
    let caption = if shown > 0 {
        format!("{} for {}", crate::format::speed(shown), if uploading { "uploads" } else { "downloads" })
    } else {
        "Ping, download and upload, network by network".into()
    };
    let every = app.speed.every || networks.len() < 2;
    let phone_used = if every {
        networks.iter().any(|n| n.kind == NetworkKind::Phone)
    } else {
        chosen(&app.speed, networks).is_some_and(|id| networks.iter().any(|n| n.id == id && n.kind == NetworkKind::Phone))
    };
    let muted = cx.theme().muted_foreground;
    let left = v_flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .child(note(doing(state, networks.len()), cx))
        .child(figure(&format!("{} Mbps", mbps(shown)), 58., Some((ramp[0], ramp[4])), cx))
        .child(div().text_size(px(12.)).text_color(muted).child(caption))
        .child(progress(running.then_some(state.stage_done), cx));
    let start = if running {
        Button::new("speed-stop")
            .outline()
            .label("Stop")
            .tooltip("Stop the test")
            .on_click(cx.listener(|this, _, _, cx| {
                this.speed.stop();
                cx.notify();
            }))
    } else {
        Button::new("speed-start")
            .primary()
            .label(if state.results.is_empty() { "Start" } else { "Test again" })
            .tooltip("Start the speed test")
            .disabled(networks.is_empty())
            .on_click(cx.listener(|this, _, _, cx| start(this, cx)))
    };
    let right = v_flex()
        .w(px(360.))
        .flex_shrink_0()
        .items_end()
        .gap_2()
        .when(networks.len() > 1, |this| this.child(modes(app.speed.every, running, cx)))
        .when(!every, |this| this.child(chips(&app.speed, networks, running, cx)))
        .when(phone_used, |this| {
            this.child(
                h_flex()
                    .gap_1p5()
                    .child(icons::sized(Glyph::Warning, 14., cx))
                    .child(div().text_size(px(11.5)).text_color(palette::spark_amber()).child(format!(
                        "Testing mobile data uses up to {PHONE_PLAN_MB} MB of your plan."
                    ))),
            )
        })
        .child(start.w(px(180.)));
    card(cx).p(px(18.)).child(h_flex().items_center().gap_6().child(left).child(right))
}

/// A fine bar for how far the current stage is.
fn progress(done: Option<f32>, cx: &App) -> Div {
    let track = cx.theme().muted_foreground.opacity(0.16);
    let ramp = palette::download_ramp();
    let bar = linear_gradient(90., linear_color_stop(ramp[0], 0.), linear_color_stop(ramp[4], 1.));
    div().mt_2().w(px(260.)).h(px(3.)).rounded_full().bg(if done.is_some() { track } else { transparent_black() }).when_some(done, |this, done| {
        this.child(div().h_full().w(relative(done.clamp(0.02, 1.0))).rounded_full().bg(bar))
    })
}

/// "Every network" or "One network", as two halves.
fn modes(every: bool, running: bool, cx: &mut Context<RustiumApp>) -> Div {
    let t = cx.theme();
    let (line, accent) = (t.border, palette::download_ramp()[1]);
    let half = |on: bool, glyph: Glyph, label: &'static str, sub: &'static str, pick: bool, cx: &mut Context<RustiumApp>| {
        h_flex()
            .id(label)
            .flex_1()
            .min_w_0()
            .gap_2()
            .px_2p5()
            .py_2()
            .rounded(px(10.))
            .border_1()
            .border_color(if on { accent.opacity(0.55) } else { line })
            .when(on, |this| this.bg(accent.opacity(0.07)))
            .when(!running, |this| this.cursor_pointer())
            .child(icons::sized(glyph, 16., cx))
            .child(
                v_flex()
                    .min_w_0()
                    .child(div().text_size(px(12.5)).font_medium().truncate().child(label))
                    .child(div().text_size(px(10.5)).text_color(cx.theme().muted_foreground).truncate().child(sub)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.speed.running() {
                    this.speed.every = pick;
                    cx.notify();
                }
            }))
    };
    h_flex()
        .gap_2()
        .child(half(every, Glyph::Connections, "Every network", "Each alone, then together", true, cx))
        .child(half(!every, Glyph::Wifi, "One network", "Pick which one", false, cx))
}

/// The networks to pick one from.
fn chips(page: &Page, networks: &[NetworkInfo], running: bool, cx: &mut Context<RustiumApp>) -> Div {
    let picked = chosen(page, networks);
    let line = cx.theme().border;
    h_flex().flex_wrap().gap_1p5().children(networks.iter().map(|n| {
        let on = picked.as_ref() == Some(&n.id);
        let color = trace_chart::kind_color(Some(n.kind));
        let id = n.id.clone();
        h_flex()
            .id(SharedString::from(format!("speed-net-{}", n.id.0)))
            .gap_1p5()
            .px_2p5()
            .py_1()
            .rounded(px(8.))
            .border_1()
            .border_color(if on { color.opacity(0.6) } else { line })
            .when(on, |this| this.bg(color.opacity(0.1)))
            .when(!running, |this| this.cursor_pointer())
            .child(icons::sized(theme::network_icon(n.kind), 14., cx))
            .child(div().text_size(px(12.)).child(n.name.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.speed.running() {
                    this.speed.alone = Some(id.clone());
                    cx.notify();
                }
            }))
    }))
}

/// One network's result, or all of them together.
fn result_card(ix: usize, r: &SpeedResult, state: &SpeedTestState, cx: &App) -> Stateful<Div> {
    let together = r.target == SpeedTarget::Together;
    let fastest_alone = state
        .results
        .iter()
        .filter(|x| x.target != SpeedTarget::Together)
        .filter_map(|x| x.down_bps)
        .max()
        .unwrap_or(0);
    let gain = match (together, r.down_bps) {
        (true, Some(down)) if fastest_alone > 0 && down > fastest_alone => Some((down - fastest_alone) * 100 / fastest_alone),
        _ => None,
    };
    let now = state.now.filter(|(i, _)| *i == ix).map(|(_, stage)| stage);
    let ramp = palette::download_ramp();
    let value = |label: &'static str, stage: SpeedStage, text: Option<String>| {
        let measuring = now == Some(stage);
        v_flex()
            .min_w(px(80.))
            .child(note(label, cx))
            .child(match text {
                Some(t) => figure(&t, 22., None, cx),
                None => div().text_size(px(13.)).text_color(cx.theme().muted_foreground).child(if measuring {
                    "Measuring"
                } else if state.finished {
                    "Not measured"
                } else {
                    "Waiting"
                }),
            })
    };
    let glyph = if together { Glyph::Connections } else { r.kind.map_or(Glyph::Globe, theme::network_icon) };
    let seconds = (r.samples.len() as u64).div_ceil(4);
    let samples: Vec<f32> = r.samples.iter().map(|v| *v as f32).collect();
    let mut body = card(cx).flex_1().gap_2();
    if together {
        let glow = ramp[1];
        body = body.border_color(glow.opacity(0.35)).shadow(vec![BoxShadow {
            color: glow.opacity(0.12),
            offset: point(px(0.), px(0.)),
            blur_radius: px(22.),
            spread_radius: px(0.),
            inset: false,
        }]);
    }
    body = body.child(
        h_flex()
            .gap_2()
            .child(icons::sized(glyph, 16., cx))
            .child(title(if together { "All together".to_string() } else { r.name.clone() }).flex_1())
            .when_some(gain, |this, gain| {
                this.child(
                    h_flex()
                        .items_baseline()
                        .gap_1p5()
                        .child(div().font_family(palette::FIGURES_FONT).text_size(px(16.)).font_bold().text_color(ramp[0]).child(format!("+{gain}%")))
                        .child(note("over the fastest alone", cx)),
                )
            }),
    );
    if r.failed {
        return body
            .child(note("Did not reach the speed test server on this network", cx))
            .id(("speed-result", ix));
    }
    body.child(
        h_flex()
            .gap_6()
            .child(value("Download", SpeedStage::Download, r.down_bps.map(|b| format!("{} Mbps", mbps(b)))))
            .when(!together, |this| {
                this.child(value("Upload", SpeedStage::Upload, r.up_bps.map(|b| format!("{} Mbps", mbps(b)))))
                    .child(value("Ping", SpeedStage::Ping, r.ping_ms.map(|ms| format!("{ms} ms"))))
            })
            .when(together, |this| this.child(value("For downloads", SpeedStage::Download, r.down_bps.map(crate::format::speed)))),
    )
    .when(samples.len() > 3, |this| {
        this.child(div().id(("speed-chart", ix)).h(px(54.)).w_full().child(trace_chart::chart(
            "speed-trace",
            Trace { total: samples, lines: Vec::new(), seconds, labels: false },
            ink(cx),
        )))
    })
    .id(("speed-result", ix))
}

/// The button that makes the picture, and where the last one went.
fn share_row(app: &RustiumApp, cx: &mut Context<RustiumApp>) -> Div {
    h_flex()
        .gap_3()
        .child(
            Button::new("speed-share")
                .primary()
                .label("Share the result")
                .tooltip("Make a picture for social media: saved, and copied to paste")
                .on_click(cx.listener(|this, _, window, cx| crate::share_picture::share(this, window, cx))),
        )
        .when_some(app.speed.picture.as_ref(), |this, path| {
            let folder = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            let file = path.clone();
            this.child(note(format!("Saved in {} and copied", folder.display()), cx)).child(
                Button::new("speed-show")
                    .ghost()
                    .small()
                    .label("Show in folder")
                    .on_click(move |_, _, cx| cx.reveal_path(&file)),
            )
        })
}

#[cfg(test)]
#[path = "speed_test_tests.rs"]
mod tests;
