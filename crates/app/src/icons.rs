//! Rustium's own icons, the family the website uses: coloured glyphs with a
//! gradient edge and a faint tint inside, so they are drawn as pictures
//! (never tinted). The light theme gets the deeper set made for white.
//! Copies of rustium-brand\svg\ui-icons\png (80 px) live in assets/icons;
//! copy them over again when the brand kit changes.
//!
//! Also the "Rustium" wordmark: the brand's block letters in the text colour
//! with the pink square over the i.

use std::sync::{Arc, OnceLock};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

macro_rules! glyphs {
    ($($name:ident => $file:literal,)*) => {
        /// One icon of the family, named as in the brand kit.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Glyph {
            $($name,)*
        }

        impl Glyph {
            /// The picture, decoded once and shared.
            fn image(self, light: bool) -> Arc<Image> {
                match (self, light) {
                    $(
                        (Glyph::$name, false) => {
                            static IMAGE: OnceLock<Arc<Image>> = OnceLock::new();
                            IMAGE.get_or_init(|| png(include_bytes!(concat!("../assets/icons/", $file, ".png")))).clone()
                        }
                        (Glyph::$name, true) => {
                            static IMAGE: OnceLock<Arc<Image>> = OnceLock::new();
                            IMAGE.get_or_init(|| png(include_bytes!(concat!("../assets/icons/light/", $file, ".png")))).clone()
                        }
                    )*
                }
            }
        }
    };
}

glyphs! {
    Added => "added",
    Archives => "archives",
    Close => "close",
    Code => "code",
    Connections => "connections",
    Control => "control",
    Curves => "curves",
    Dashboard => "dashboard",
    Documents => "documents",
    Done => "done",
    Download => "download",
    Ethernet => "ethernet",
    File => "file",
    Folder => "folder",
    Force => "force",
    Globe => "globe",
    Help => "help",
    Hourglass => "hourglass",
    Images => "images",
    Inbox => "inbox",
    Info => "info",
    Left => "left",
    Link => "link",
    Magnet => "magnet",
    Moon => "moon",
    Music => "music",
    Open => "open",
    Paste => "paste",
    Pause => "pause",
    Peak => "peak",
    Peers => "peers",
    Phone => "phone",
    Play => "play",
    Plus => "plus",
    Programs => "programs",
    Recheck => "recheck",
    Reconnect => "reconnect",
    Retry => "retry",
    Saved => "saved",
    Screens => "screens",
    Search => "search",
    Speed => "speed",
    Tick => "tick",
    Today => "today",
    Trash => "trash",
    Tv => "tv",
    Upload => "upload",
    Videos => "videos",
    Warning => "warning",
    Week => "week",
    Wifi => "wifi",
}

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

/// The icon at 16 px, from the set made for the current theme.
pub fn glyph(glyph: Glyph, cx: &App) -> Img {
    sized(glyph, 16., cx)
}

/// The icon at the given size (16 to 20 px in lists and bars).
pub fn sized(glyph: Glyph, size: f32, cx: &App) -> Img {
    img(glyph.image(!cx.theme().is_dark())).size(px(size)).flex_shrink_0()
}

/// A small square button showing only the icon (ghost style). The icon is
/// a child, not the button's own one-colour icon, so the button lays it out
/// as words and gives it side padding; the button clips what does not fit,
/// so that padding is taken off here, or a 26 px button left a 16 px icon
/// only 10 px and cut its sides.
pub fn icon_button(id: impl Into<ElementId>, glyph: Glyph, cx: &App) -> Button {
    Button::new(id).ghost().small().w(px(26.)).h(px(26.)).p_0().child(sized(glyph, 16., cx))
}

/// What goes inside a button that shows an icon and words.
pub fn with_label(glyph: Glyph, label: impl Into<SharedString>, cx: &App) -> Div {
    h_flex().gap_1p5().items_center().child(sized(glyph, 15., cx)).child(label.into())
}

/// The icon for a place that takes only a one-colour icon (a submenu's
/// icon slot): the same drawing, painted in a single colour.
pub fn mono_connections() -> Icon {
    Icon::empty().data(include_bytes!("../assets/icons/svg/connections.svg"))
}

/// A heading in which "Rustium" is set as the wordmark, the rest in the
/// current text style.
pub fn with_wordmark(text: &str, height: f32, cx: &App) -> AnyElement {
    let Some((before, after)) = text.split_once("Rustium") else {
        return div().child(text.to_string()).into_any_element();
    };
    let (before, after) = (before.trim_end().to_string(), after.trim_start().to_string());
    h_flex()
        .items_center()
        .gap(px(height * 0.3))
        .when(!before.is_empty(), |this| this.child(before))
        .child(wordmark(height, cx))
        .when(!after.is_empty(), |this| this.child(after))
        .into_any_element()
}

/// The "Rustium" wordmark, `height` pixels tall: the brand's block letters
/// in the text colour, and the pink square over the i. Drawn as shapes, so
/// it stays sharp at any scale.
pub fn wordmark(height: f32, cx: &App) -> Div {
    // The brand file's grid: 1130 x 280, the square at (650, 20), 40 wide.
    let unit = height / 280.;
    let pink = linear_gradient(
        135.,
        linear_color_stop(rgb(0xAB4FEC), 0.),
        linear_color_stop(rgb(0xFE4CA2), 1.),
    );
    div()
        .relative()
        .flex_shrink_0()
        .w(px(1130. * unit))
        .h(px(height))
        .child(
            Icon::empty()
                .data(include_bytes!("../assets/brand/wordmark-letters.svg"))
                .w(px(1130. * unit))
                .h(px(height))
                .text_color(cx.theme().foreground),
        )
        .child(div().absolute().left(px(650. * unit)).top(px(20. * unit)).size(px(40. * unit)).bg(pink))
}

/// "Rustium Downloader" in one face, `height` pixels tall: the wordmark, then
/// "Downloader" in Rustium Block Bold, the face the wordmark is drawn from.
/// The wordmark's capitals are 200 of its 280 units and the font's 0.7 em,
/// so this size gives both words the same letters; the wordmark keeps 30
/// units past its last letter, so the gap tops that up to the font's own
/// space (0.28 em). Not a button: in the title bar it moves the window.
pub fn title(height: f32, cx: &App) -> Div {
    let (size, gap) = title_metrics(height);
    // Lines the baselines up: the wordmark's is 240 of its 280 units down;
    // the text's sits half the leading below its ascent (0.8 em, descent 0.24).
    let baseline = (height - 1.04 * size) / 2. + 0.8 * size;
    h_flex()
        .min_w_0()
        .items_start()
        .child(wordmark(height, cx))
        .child(
            div()
                .min_w_0()
                .truncate()
                .ml(px(gap))
                .mt(px(height * 240. / 280. - baseline))
                .h(px(height))
                .line_height(px(height))
                .text_size(px(size))
                .font_family(crate::palette::FIGURES_FONT)
                .font_weight(FontWeight::BOLD)
                .child("Downloader"),
        )
}

/// The size "Downloader" is set at beside a wordmark `height` tall, and the
/// room before it.
pub fn title_metrics(height: f32) -> (f32, f32) {
    let size = height * (200. / 280.) / 0.7;
    (size, (560. - 210.) / 2000. * size)
}

/// The Downloader's own mark: the block R from gold to burgundy with a rose
/// foot, on its dark tile, `size` px across (24 in the title bar). The
/// pictures are copies of the brand kit's
/// icons/rustium-downloader/icon-<size>.png, one drawn for each common
/// Windows scale (100% 24, 125% 30, 150% 36, 200% 48, 250% 60, 300% 72), so
/// the mark takes the one nearest this screen's and is never stretched far.
pub fn app_mark(size: f32, window: &Window) -> impl IntoElement {
    const SIZES: [(u32, &[u8]); 6] = [
        (24, include_bytes!("../assets/brand/downloader/icon-24.png")),
        (30, include_bytes!("../assets/brand/downloader/icon-30.png")),
        (36, include_bytes!("../assets/brand/downloader/icon-36.png")),
        (48, include_bytes!("../assets/brand/downloader/icon-48.png")),
        (60, include_bytes!("../assets/brand/downloader/icon-60.png")),
        (72, include_bytes!("../assets/brand/downloader/icon-72.png")),
    ];
    static MARKS: OnceLock<Vec<Arc<Image>>> = OnceLock::new();
    let marks = MARKS.get_or_init(|| {
        SIZES.iter().map(|(_, bytes)| Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))).collect()
    });
    let pixels = size * window.scale_factor();
    let nearest = SIZES
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1.0 as f32 - pixels).abs().total_cmp(&(b.1.0 as f32 - pixels).abs()))
        .map_or(0, |(i, _)| i);
    img(marks[nearest].clone()).size(px(size)).flex_shrink_0()
}
