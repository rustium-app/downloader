//! The speed test's share picture: made (`share_card`), saved in the Pictures folder and
//! copied (`clip_image`), all in one press of "Share the result".

use std::path::PathBuf;

use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

use crate::app::RustiumApp;
use crate::share_card;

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

/// Makes the picture, saves it and copies it.
pub fn share(app: &mut RustiumApp, window: &mut Window, cx: &mut Context<RustiumApp>) {
    let results = app.speed.state.results.clone();
    let folder = picture_folder(app);
    cx.spawn_in(window, async move |this, cx| {
        let made = cx
            .background_executor()
            .spawn(async move {
                let png = share_card::png(&results)?;
                std::fs::create_dir_all(&folder)?;
                let path = picture_path(&folder);
                std::fs::write(&path, &png)?;
                anyhow::Ok((png, path))
            })
            .await;
        this.update_in(cx, |this, window, cx| match made {
            Ok((png, path)) => {
                let copied = crate::clip_image::copy_png(&png, cx);
                this.speed.picture = Some(path.clone());
                let text = match copied {
                    Ok(()) => "Copied too: paste it into a post or a chat.".to_string(),
                    Err(err) => format!("It could not be copied ({err}). Open it from the folder to post it."),
                };
                window.push_notification(Notification::success(text).title("Your speed picture is ready"), cx);
                cx.notify();
            }
            Err(err) => {
                window.push_notification(Notification::error(err.to_string()).title("The picture could not be made"), cx);
            }
        })
        .ok();
    })
    .detach();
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
