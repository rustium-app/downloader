//! Materials and effects that give Rustium its depth, kept in one place:
//! the Windows 11 glass behind the window, the raised content layer, the
//! title bar's glass pills and caption buttons and the downloading tile.
//! Motion is slow and linear, never bouncy.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Whether the window shows Windows 11's Mica glass. Needs build 22621 or
/// later; `RUSTIUM_NO_GLASS=1` turns it off for testing. Always off on
/// other platforms (macOS included), where the window stays opaque.
pub fn glass() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RUSTIUM_NO_GLASS").is_none() && windows_build() >= 22621)
}

#[cfg(windows)]
fn windows_build() -> u32 {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (key, value) = (wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), wide("CurrentBuildNumber"));
    let mut buf = [0u16; 32];
    let mut size = std::mem::size_of_val(&buf) as u32;
    // SAFETY: the key and value names are NUL-terminated UTF-16, and `size`
    // gives the buffer's length in bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 {
        return 0;
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().parse().unwrap_or(0)
}

#[cfg(not(windows))]
fn windows_build() -> u32 {
    0
}

/// Puts the glass behind the window and tints it to the app's own light or
/// dark theme (Windows would otherwise follow the system setting).
pub fn apply_material(window: &mut Window, dark: bool) {
    if !glass() {
        return;
    }
    window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
    set_dark_frame(window, dark);
}

#[cfg(windows)]
fn set_dark_frame(window: &Window, dark: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else { return };
    let value: i32 = dark.into();
    // SAFETY: the handle is this live window's, and the attribute takes a
    // BOOL, passed by pointer with its size.
    unsafe {
        DwmSetWindowAttribute(
            win32.hwnd.get() as _,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&value as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn set_dark_frame(_: &Window, _: bool) {}

/// Background for surfaces that sit directly on the glass (title bar,
/// sidebar): the theme's colour without glass. With glass, the light theme
/// shows it clear; the dark theme lays a deep black veil over it, so the
/// whole window reads as black with only a breath of the desktop showing.
pub fn on_glass(solid: Hsla, dark: bool) -> Hsla {
    match (glass(), dark) {
        (false, _) => solid,
        (true, true) => black().opacity(0.72),
        (true, false) => transparent_black(),
    }
}

/// The raised layer the download list sits on: a slightly translucent
/// sheet over the glass, with a rounded top-left corner, a hairline edge
/// that catches the light and a soft shadow.
pub fn layer(el: Div, cx: &App) -> Div {
    let t = cx.theme();
    let dark = t.is_dark();
    if !glass() {
        return el.bg(t.background);
    }
    let fill = t.background.opacity(0.9);
    let edge = if dark { white().opacity(0.07) } else { black().opacity(0.08) };
    el.bg(fill)
        .rounded_tl(px(12.))
        .border_t_1()
        .border_l_1()
        .border_color(edge)
        .shadow(vec![
            BoxShadow { color: black().opacity(if dark { 0.35 } else { 0.08 }), offset: point(px(0.), px(0.)), blur_radius: px(18.), spread_radius: px(0.), inset: false },
            // A one-pixel highlight along the top edge, as if lit from above.
            BoxShadow { color: white().opacity(if dark { 0.045 } else { 0.6 }), offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
        ])
}

/// Digits that all take the same width, so speeds and sizes don't jitter
/// as they change.
pub fn tabular() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// The liquid-glass material of the title bar's pills: a see-through fill
/// that lets the window's glass show through, a hairline edge, a one-pixel
/// highlight along the top as if lit from above, and a soft shadow below.
/// In the dark theme the glass is smoked near-black, so the edge light reads.
pub fn glass_pill(el: Div, cx: &App) -> Div {
    let dark = cx.theme().is_dark();
    let (top, bottom, edge, highlight, shade) = if dark {
        let smoke = crate::palette::card();
        (smoke.blend(white().opacity(0.05)).opacity(0.82), smoke.opacity(0.74), white().opacity(0.09), white().opacity(0.16), black().opacity(0.5))
    } else {
        (white().opacity(0.82), white().opacity(0.58), black().opacity(0.075), white().opacity(0.95), black().opacity(0.10))
    };
    el.bg(linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.)))
        .border_1()
        .border_color(edge)
        .shadow(vec![
            BoxShadow { color: highlight, offset: point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true },
            BoxShadow { color: shade, offset: point(px(0.), px(4.)), blur_radius: px(14.), spread_radius: px(-6.), inset: false },
        ])
}

/// The window's caption buttons. Windows gets minimise, maximise (or
/// restore) and close drawn as Windows 11 draws them. Elsewhere nothing is
/// drawn here: macOS shows its native traffic lights (placed by
/// `toolbar::titlebar_options`) and Linux the title bar's built-in buttons.
pub fn window_controls(window: &Window, cx: &App) -> AnyElement {
    caption::controls(window, cx)
}

#[cfg(not(windows))]
mod caption {
    use gpui_kit::*;

    pub fn controls(_: &Window, _: &App) -> AnyElement {
        Empty.into_any_element()
    }
}

#[cfg(windows)]
mod caption {
    use std::sync::OnceLock;

    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::*;

    /// Width of one caption button, as Windows 11 draws them.
    const WIDTH: f32 = 46.;
    /// Size of the system's caption glyphs.
    const GLYPH: f32 = 10.;
    /// The red behind a hovered close button on Windows 11.
    const CLOSE_RED: u32 = 0xC42B1C;

    #[derive(Clone, Copy)]
    enum Kind {
        Min,
        Max,
        Restore,
        Close,
    }

    impl Kind {
        fn id(self) -> &'static str {
            match self {
                Kind::Min => "caption-min",
                Kind::Max => "caption-max",
                Kind::Restore => "caption-restore",
                Kind::Close => "caption-close",
            }
        }

        /// The glyph in the system's icon font: the same marks Windows draws.
        fn glyph(self) -> &'static str {
            match self {
                Kind::Min => "\u{E921}",
                Kind::Max => "\u{E922}",
                Kind::Restore => "\u{E923}",
                Kind::Close => "\u{E8BB}",
            }
        }

        fn label(self) -> String {
            match self {
                Kind::Min => t!("window-minimise"),
                Kind::Max => t!("window-maximise"),
                Kind::Restore => t!("window-restore"),
                Kind::Close => t!("window-close"),
            }
        }

        fn key(self) -> crate::shortcuts::Id {
            use crate::shortcuts::Id;
            match self {
                Kind::Min | Kind::Restore => Id::WinMinimise,
                Kind::Max => Id::WinMaximise,
                Kind::Close => Id::WinClose,
            }
        }

        /// Windows handles the click itself, and shows Snap Layouts over
        /// the maximise button.
        fn area(self) -> WindowControlArea {
            match self {
                Kind::Min => WindowControlArea::Min,
                Kind::Max | Kind::Restore => WindowControlArea::Max,
                Kind::Close => WindowControlArea::Close,
            }
        }
    }

    /// Windows 11 ships Segoe Fluent Icons; Windows 10 has the same glyphs
    /// in Segoe MDL2 Assets.
    fn icon_font() -> &'static str {
        static FONT: OnceLock<&'static str> = OnceLock::new();
        FONT.get_or_init(|| if super::windows_build() >= 22000 { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" })
    }

    pub fn controls(window: &Window, cx: &App) -> AnyElement {
        let dark = cx.theme().is_dark();
        let active = window.is_window_active();
        let max = if window.is_maximized() { Kind::Restore } else { Kind::Max };
        div()
            .id("caption-buttons")
            .flex()
            .h_full()
            .flex_shrink_0()
            // Keeps the title bar's drag region out of the hit test, so
            // Windows sees the minimise, maximise and close areas.
            .occlude()
            .child(button(Kind::Min, dark, active))
            .child(button(max, dark, active))
            .child(button(Kind::Close, dark, active))
            .into_any_element()
    }

    /// One caption button with the Fluent colours Windows 11 uses: a faint
    /// fill on hover, a fainter one while pressed, red behind close, and a
    /// dimmed glyph while the window is in the background.
    fn button(kind: Kind, dark: bool, active: bool) -> Stateful<Div> {
        let ink = if dark { white() } else { black() };
        let glyph = if active { ink.opacity(if dark { 1.0 } else { 0.894 }) } else { ink.opacity(0.36) };
        let (hover_bg, hover_fg, press_bg, press_fg) = match kind {
            Kind::Close => {
                let red: Hsla = rgb(CLOSE_RED).into();
                (red, white(), red.opacity(0.9), white().opacity(0.7))
            }
            _ if dark => (white().opacity(0.06), white(), white().opacity(0.04), white().opacity(0.77)),
            _ => (black().opacity(0.037), black().opacity(0.894), black().opacity(0.024), black().opacity(0.62)),
        };
        div()
            .id(kind.id())
            .w(px(WIDTH))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(icon_font())
            .text_size(px(GLYPH))
            .line_height(px(GLYPH))
            .text_color(glyph)
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .active(move |s| s.bg(press_bg).text_color(press_fg))
            .window_control_area(kind.area())
            // Settings branch: the button's name and Windows' own key for it.
            .tooltip(crate::shortcuts::labelled(kind.label(), kind.key()))
            .child(kind.glyph())
    }
}

/// The file tile of a download that is receiving data: the download ramp
/// rises in it as the file arrives (`filled`, when the size is known), and
/// the download icon glides down through it, over and over, while data comes.
pub fn downloading_tile(filled: Option<f32>, key: u64, cx: &App) -> impl IntoElement {
    let level = filled.map(|f| f.clamp(0.06, 1.0));
    let ramp = crate::palette::download_ramp();
    div()
        .relative()
        .size_full()
        .when_some(level, |this, level| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(relative(level))
                    // Violet at the top of the fill, mint at the bottom, faint.
                    .bg(linear_gradient(180., linear_color_stop(ramp[4].opacity(0.34), 0.), linear_color_stop(ramp[0].opacity(0.16), 1.)))
                    // The surface of the fill catches the light.
                    .border_t_1()
                    .border_color(white().opacity(0.4)),
            )
        })
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(crate::icons::sized(crate::icons::Glyph::Download, 18., cx))
                .with_animation(
                    ("downloading", key),
                    Animation::new(Duration::from_millis(1400)).repeat(),
                    // Enters at the top, fades in, glides down and fades out
                    // at the bottom.
                    |el, t| el.top(relative(-0.45 + 1.25 * t)).opacity((t * std::f32::consts::PI).sin().max(0.)),
                ),
        )
}

/// The download ramp (mint, aqua, sky, blue, violet) at a point from 0 to 1,
/// for things coloured by their place along a line.
pub fn ramp_at(t: f32) -> Hsla {
    let ramp = crate::palette::download_ramp();
    let x = t.clamp(0.0, 1.0) * (ramp.len() - 1) as f32;
    let i = (x.floor() as usize).min(ramp.len() - 2);
    ramp[i].blend(ramp[i + 1].opacity(x - i as f32))
}

#[cfg(test)]
mod ramp_tests {
    use super::ramp_at;

    #[test]
    fn the_ramp_runs_from_mint_to_violet() {
        let ramp = crate::palette::download_ramp();
        assert_eq!(ramp_at(0.0), ramp[0]);
        assert_eq!(ramp_at(1.0), ramp[4]);
        assert_eq!(ramp_at(-1.0), ramp[0], "out of range is clamped");
        assert_eq!(ramp_at(0.5), ramp[2]);
    }
}
