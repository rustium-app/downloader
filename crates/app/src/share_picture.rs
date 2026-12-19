//! The speed test's share picture: "Share the result" opens a dialog with the picture in
//! either shape (Story or Square, as on the phone); "Save and copy" saves it in the Pictures
//! folder and copies it (`clip_image`) in one press.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogAction, DialogClose, DialogFooter};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::RustiumApp;
use crate::share_card::{self, Shape};

/// Where share pictures go: the Pictures folder, else the downloads folder. Test runs (with
/// their own data folder, RUSTIUM_DATA_DIR) keep them in their own downloads folder.
fn picture_folder(app: &RustiumApp) -> PathBuf {
    let test_run = std::env::var_os("RUSTIUM_DATA_DIR").is_some();
    dirs::picture_dir().filter(|_| !test_run).unwrap_or_else(|| app.engine.folders().default)
}

/// "Rustium speed test 19 Dec 2026 20.45.png", numbered if that name is taken.
fn picture_path(folder: &std::path::Path) -> PathBuf {
    let stamp = chrono::Local::now().format("%-d %b %Y %H.%M").to_string();
    let mut path = folder.join(format!("Rustium speed test {stamp}.png"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("Rustium speed test {stamp} ({n}).png"));
        n += 1;
    }
    path
}

/// The computer's model for the picture's foot line, read once.
fn model() -> &'static str {
    static MODEL: OnceLock<String> = OnceLock::new();
    MODEL.get_or_init(share_card::computer_model)
}

/// Draws the picture in `shape` in the background and shows it in the dialog.
fn render(app: &mut RustiumApp, shape: Shape, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.speed.shape = shape;
    if app.speed.preview.as_ref().is_some_and(|(s, _, _)| *s == shape) {
        window.refresh();
        return;
    }
    let results = app.speed.state.results.clone();
    cx.spawn_in(window, async move |this, cx| {
        let made = cx
            .background_executor()
            .spawn(async move { share_card::png(&results, shape, &share_card::details(model())) })
            .await;
        this.update_in(cx, |this, window, cx| {
            match made {
                Ok(png) => {
                    let image = Arc::new(Image::from_bytes(ImageFormat::Png, png.clone()));
                    this.speed.preview = Some((shape, image, png));
                }
                Err(err) => {
                    window.push_notification(Notification::error(err.to_string()).title(t!("picture-failed")), cx);
                }
            }
            cx.notify();
            window.refresh();
        })
        .ok();
    })
    .detach();
}

/// Opens the share dialog, starting with the story shape.
pub fn share(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    app.speed.preview = None;
    let shape = app.speed.shape;
    render(app, shape, window, cx);
    let view = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let this = view.read(cx);
        let shape = this.speed.shape;
        let preview = this.speed.preview.as_ref().filter(|(s, _, _)| *s == shape).map(|(_, image, _)| image.clone());
        let (w, h) = if shape == Shape::Story { (216.0, 384.0) } else { (300.0, 300.0) };
        let muted = cx.theme().muted_foreground;
        let pick = |id: &'static str, label: String, choice: Shape| {
            let view = view.clone();
            let button = Button::new(id).small().label(label);
            let button = if choice == shape { button.primary() } else { button.outline() };
            button.on_click(move |_, window, cx| view.update(cx, |this, cx| render(this, choice, window, cx)))
        };
        let picture = div()
            .w(px(w))
            .h(px(h))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(black())
            .flex()
            .items_center()
            .justify_center()
            .map(|this| match preview {
                Some(image) => this.child(img(image).size_full()),
                None => this.child(div().text_xs().text_color(muted).child(t!("picture-making"))),
            });
        dialog
            .title(t!("picture-title"))
            .w(px(420.))
            .on_ok({
                let view = view.clone();
                move |_, window, cx| {
                    view.update(cx, |this, cx| save(this, window, cx));
                    true
                }
            })
            .child(
                v_flex()
                    .gap_3()
                    .items_center()
                    .child(h_flex().gap_2().child(pick("share-story", t!("picture-story"), Shape::Story)).child(pick("share-square", t!("picture-square"), Shape::Square)))
                    .child(picture)
                    .child(div().text_xs().text_color(muted).child(t!("picture-note"))),
            )
            .footer(
                DialogFooter::new()
                    .gap_2()
                    .child(DialogClose::new().child(Button::new("share-cancel").outline().label(t!("picture-cancel"))))
                    .child(DialogAction::new().child(Button::new("share-save").primary().label(t!("picture-save")))),
            )
    });
}

/// Saves the picture shown and copies it.
fn save(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let shape = app.speed.shape;
    let png = match app.speed.preview.as_ref().filter(|(s, _, _)| *s == shape) {
        Some((_, _, png)) => Ok(png.clone()),
        None => share_card::png(&app.speed.state.results, shape, &share_card::details(model())),
    };
    let folder = picture_folder(app);
    let saved = png.and_then(|png| {
        std::fs::create_dir_all(&folder)?;
        let path = picture_path(&folder);
        std::fs::write(&path, &png)?;
        Ok((png, path))
    });
    match saved {
        Ok((png, path)) => {
            let copied = crate::clip_image::copy_png(&png, cx);
            app.speed.picture = Some(path);
            let text = match copied {
                Ok(()) => t!("picture-copied"),
                Err(err) => t!("picture-not-copied", error = err.to_string()),
            };
            window.push_notification(Notification::success(text).title(t!("picture-ready")), cx);
        }
        Err(err) => window.push_notification(Notification::error(err.to_string()).title(t!("picture-failed")), cx),
    }
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::picture_path;

    #[test]
    fn pictures_never_overwrite_each_other() {
        let dir = std::env::temp_dir().join(format!("rustium-share-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = picture_path(&dir);
        std::fs::write(&first, b"x").unwrap();
        let second = picture_path(&dir);
        assert_ne!(first, second);
        assert!(second.to_string_lossy().ends_with("(2).png"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
