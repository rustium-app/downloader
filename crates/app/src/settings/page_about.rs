//! Settings > Updates (check now, check by itself) and Settings > About
//! (version, build, licence, notices, links and what's coming).

use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::page_general::v_flex_page;
use super::prefs::{self, update};
use super::ui::{card, heading, link_button, row, switch};
use super::updates::{self, Found};
use super::{Check, Section, SettingsWindow};
use crate::{dash_parts, icons, palette};

/// Upcoming work, in the order shown. The words are in locales/en/main.ftl
/// (about-coming-01 and on): add a message there and its id here.
const COMING: &[&str] = &[
    "about-coming-01",
    "about-coming-02",
    "about-coming-03",
    "about-coming-04",
    "about-coming-05",
    "about-coming-06",
    "about-coming-07",
    "about-coming-08",
    "about-coming-09",
    "about-coming-10",
];
/// Open-source parts inside the app with their licences, made from
/// Cargo.lock by scripts/third-party.py.
const NOTICES: &str = include_str!("../../assets/about/third-party.txt");
pub const SITE: &str = "https://rustium.app";
pub const GITHUB: &str = "https://github.com/rustium-app/downloader";
/// A page for gifts to the project. Hidden while it is None.
// TODO(launch): set the donation link here when it exists; the About page
// then shows a Support card.
pub const SUPPORT_URL: Option<&str> = None;

pub fn updates(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let u = prefs::get(cx).updates.clone();
    let muted = cx.theme().muted_foreground;
    let (status, found) = match &this.check {
        Check::Idle if u.last_check == 0 => (t!("updates-not-checked"), None),
        Check::Idle => (last_checked(u.last_check), None),
        Check::Running => (t!("updates-checking"), None),
        Check::Done(Ok(Found::UpToDate)) => (t!("updates-latest"), None),
        Check::Done(Ok(Found::Newer { version, page })) => (t!("updates-newer", version = version.as_str()), Some(page.clone())),
        Check::Done(Err(err)) => (err.clone(), None),
    };
    let running = matches!(this.check, Check::Running);
    v_flex_page()
        .child(heading(Section::Updates.title(), t!("updates-line"), cx))
        .child(
            card(None, cx)
                .child(row(
                    true,
                    h_flex()
                        .gap(px(8.))
                        .items_baseline()
                        .child(t!("updates-this-version"))
                        .child(dash_parts::figure(updates::current(), 16., None, cx)),
                    Some(status.into()),
                    h_flex()
                        .gap(px(6.))
                        .when_some(found, |this, page| {
                            this.child(
                                Button::new("get-update")
                                    .xsmall()
                                    .primary()
                                    .label(t!("updates-get"))
                                    .tooltip(t!("updates-get-tip"))
                                    .on_click(move |_, _, cx| updates::install(&page, cx)),
                            )
                        })
                        .child(
                            Button::new("check-now")
                                .xsmall()
                                .outline()
                                .label(t!("updates-check-now"))
                                .loading(running)
                                .tooltip(t!("updates-check-now-tip"))
                                .on_click(cx.listener(|this, _, _, cx| check_now(this, cx))),
                        ),
                    cx,
                ))
                .child(row(
                    false,
                    t!("updates-automatic"),
                    Some(t!("updates-automatic-note").into()),
                    switch("auto-update", u.automatic, |on, _, cx| update(cx, |p| p.updates.automatic = on)),
                    cx,
                )),
        )
        .child(div().px(px(4.)).text_size(px(11.)).text_color(muted).child(updates::RELEASES_PAGE))
        .into_any_element()
}

pub fn check_now(this: &mut SettingsWindow, cx: &mut Context<SettingsWindow>) {
    this.check = Check::Running;
    cx.notify();
    let task = cx.background_executor().spawn(async { updates::check() });
    cx.spawn(async move |this, cx| {
        let result = task.await;
        this.update(cx, |this, cx| {
            this.check = Check::Done(result);
            update(cx, |p| p.updates.last_check = crate::dashboard::unix_now());
            cx.notify();
        })
        .ok();
    })
    .detach();
}

/// "Last checked today at 14:05" or "Last checked on 18 Dec".
fn last_checked(unix: u64) -> String {
    use chrono::{Datelike as _, Local, TimeZone};
    let Some(t) = Local.timestamp_opt(unix as i64, 0).single() else { return t!("updates-checked-earlier") };
    if t.date_naive() == Local::now().date_naive() {
        t!("updates-checked-today", time = t.format("%H:%M").to_string())
    } else {
        let month = crate::i18n::text(&format!("month-{}", t.month()), None);
        let date = t!("date-day-month", day = t.day(), month = month);
        t!("updates-checked-on", date = date)
    }
}

pub fn render(this: &mut SettingsWindow, _: &mut Window, cx: &mut Context<SettingsWindow>) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let commit = env!("RUSTIUM_COMMIT");
    let build_date = env!("RUSTIUM_BUILD_DATE");
    let ramp = palette::download_ramp();
    let mut coming = card(Some(t!("about-whats-coming")), cx);
    for (ix, item) in COMING.iter().map(|id| crate::i18n::text(id, None)).enumerate() {
        coming = coming.child(
            h_flex()
                .px(px(14.))
                .py(px(7.))
                .gap(px(10.))
                .when(ix == 0, |this| this.pt(px(4.)))
                .child(div().size(px(5.)).rounded_full().flex_shrink_0().bg(ramp[ix % ramp.len()]))
                .child(div().text_size(px(12.5)).child(item)),
        );
    }
    let notices_open = this.notices_open;
    let notices = NOTICES.lines().filter(|l| !l.trim().is_empty()).count();
    v_flex_page()
        .child(hero(cx))
        .child(
            card(Some(t!("about-this-build")), cx)
                .child(row(true, t!("about-version"), None, div().text_size(px(12.5)).child(updates::current()), cx))
                .child(row(false, t!("about-built"), None, div().text_size(px(12.5)).child(build_date), cx))
                .child(row(
                    false,
                    t!("about-commit"),
                    None,
                    div().text_size(px(12.5)).text_color(if commit.is_empty() { muted } else { cx.theme().foreground }).child(if commit.is_empty() { t!("about-not-recorded") } else { commit.to_string() }),
                    cx,
                ))
                .child(row(
                    false,
                    t!("about-licence"),
                    Some(t!("about-licence-note").into()),
                    link_button("licence", "Apache-2.0", "https://www.apache.org/licenses/LICENSE-2.0", cx),
                    cx,
                ))
                .child(row(
                    false,
                    t!("about-open-source"),
                    Some(t!("about-open-source-note", count = notices).into()),
                    Button::new("notices")
                        .xsmall()
                        .outline()
                        .label(if notices_open { t!("about-hide") } else { t!("about-show") })
                        .tooltip(t!("about-notices-tip"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.notices_open = !this.notices_open;
                            cx.notify();
                        })),
                    cx,
                ))
                .when(notices_open, |this| this.child(notices_list(cx))),
        )
        .child(
            card(Some(t!("about-find-us")), cx)
                .child(row(true, t!("about-website"), None, link_button("site", "rustium.app", SITE, cx), cx))
                .child(row(false, t!("about-source"), None, link_button("github", "GitHub", GITHUB, cx), cx)),
        )
        .child(browser_card(cx))
        .child(coming)
        .when_some(SUPPORT_URL, |page, url| {
            page.child(card(None, cx).child(row(
                true,
                t!("about-support-title"),
                Some(t!("about-support-note").into()),
                link_button("support", t!("about-support"), url, cx),
                cx,
            )))
        })
        .into_any_element()
}

/// The next app in the family, as on the phone: drawn as light, not as a made-up screenshot.
fn browser_card(cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let (muted, dark) = (t.muted_foreground, t.is_dark());
    let ramp = palette::download_ramp();
    dash_parts::card(cx)
        .p_0()
        .overflow_hidden()
        .child(div().h(px(112.)).w_full().child(canvas(|_, _, _| (), move |b, _, window, _| strands(b, dark, window)).size_full()))
        .child(
            v_flex()
                .px(px(18.))
                .pt(px(12.))
                .pb(px(16.))
                .gap(px(4.))
                .child(
                    h_flex()
                        .gap(px(10.))
                        .child(div().text_size(px(17.)).font_bold().child("Rustium Browser"))
                        .child(
                            div()
                                .px(px(9.))
                                .py(px(2.))
                                .rounded_full()
                                .border_1()
                                .border_color(ramp[1].opacity(0.5))
                                .text_size(px(11.))
                                .font_medium()
                                .text_color(if dark { ramp[1] } else { ramp[3] })
                                .child(t!("about-coming-soon")),
                        ),
                )
                .child(div().text_size(px(12.5)).text_color(muted).child(t!("about-browser-note"))),
        )
}

/// Slow strands of light running through an empty frame, still (nothing moves).
fn strands(b: Bounds<Pixels>, dark: bool, window: &mut Window) {
    use crate::plot::{at, curve_through, draw, pen};
    let (x0, w) = (f32::from(b.left()), f32::from(b.size.width));
    let (y0, h) = (f32::from(b.top()), f32::from(b.size.height));
    let ramp = palette::download_ramp();
    let glow = linear_gradient(180., linear_color_stop(ramp[3].opacity(if dark { 0.16 } else { 0.08 }), 0.), linear_color_stop(ramp[3].opacity(0.0), 1.));
    window.paint_quad(fill(b, glow));
    for (i, color) in [ramp[0], ramp[1], ramp[2], ramp[4]].into_iter().enumerate() {
        let k = i as f32;
        let line: Vec<(f32, f32)> = (0..=24)
            .map(|j| {
                let t = j as f32 / 24.0;
                let wave = (t * 5.2 + k * 1.7).sin() * (0.16 - k * 0.02) + (t * 2.1 - k).cos() * 0.06;
                (x0 + w * t, y0 + h * (0.5 + wave + (k - 1.5) * 0.07 * (1.0 - t)))
            })
            .collect();
        let traced = |mut path: PathBuilder| {
            path.move_to(at(line[0].0, line[0].1));
            curve_through(&mut path, &line);
            path
        };
        let fade = |a: f32| linear_gradient(90., linear_color_stop(color.opacity(0.0), 0.), linear_color_stop(color.opacity(a), 0.6));
        draw(traced(pen(8.0)), fade(0.10), window);
        draw(traced(pen(3.2)), fade(0.25), window);
        draw(traced(pen(1.2)), fade(0.95), window);
    }
}

/// The app's own mark, name and promise at the top of About.
fn hero(cx: &App) -> impl IntoElement {
    static MARK: std::sync::OnceLock<Arc<Image>> = std::sync::OnceLock::new();
    let mark = MARK.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/brand/downloader/icon-72.png").to_vec())));
    let muted = cx.theme().muted_foreground;
    dash_parts::card(cx).p(px(18.)).child(
        h_flex()
            .gap(px(16.))
            .child(img(mark.clone()).size(px(56.)).flex_shrink_0())
            .child(
                v_flex()
                    .gap(px(4.))
                    .child(
                        h_flex()
                            .gap(px(7.))
                            .child(icons::wordmark(17., cx))
                            .child(div().text_size(px(19.)).line_height(px(22.)).font_semibold().child("Downloader")),
                    )
                    .child(div().text_size(px(12.5)).text_color(muted).child(t!("about-tagline"))),
            ),
    )
}

fn notices_list(cx: &App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    v_flex()
        .id("notices")
        .mx(px(14.))
        .mb(px(12.))
        .max_h(px(220.))
        .overflow_y_scroll()
        .rounded(px(8.))
        .p(px(10.))
        .bg(if cx.theme().is_dark() { white().opacity(0.03) } else { black().opacity(0.03) })
        .children(NOTICES.lines().filter(|l| !l.trim().is_empty()).map(|line| {
            let (name, licence) = line.split_once('\t').unwrap_or((line, ""));
            h_flex()
                .justify_between()
                .gap(px(12.))
                .py(px(2.))
                .text_size(px(11.5))
                .child(div().truncate().child(name.to_string()))
                .child(div().flex_shrink_0().text_color(muted).child(licence.to_string()))
        }))
}

#[cfg(test)]
mod tests {
    use super::{COMING, NOTICES};

    #[test]
    fn bundled_lists_are_filled() {
        assert!(COMING.len() >= 3);
        assert!(NOTICES.lines().count() > 50, "the notices list every crate");
        for id in COMING {
            assert!(crate::i18n::english_has(id), "missing from locales/en/main.ftl: {id}");
            let text = crate::i18n::text(id, None);
            assert!(!text.contains('\u{2014}') && !text.contains('\u{2013}'));
        }
    }
}
