//! Windows: builds the app icon (assets/brand/rustium-downloader.ico, a copy of
//! the brand kit's icons/rustium-downloader.ico, the Downloader's own gold to
//! burgundy R) into the exe. GPUI loads the same icon for the window. Other
//! platforms take their icon from the app bundle (macOS: the brand kit's
//! icons/rustium-downloader.icns, for the bundle and the installer later).

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/rustium.rc");
    println!("cargo:rerun-if-changed=assets/brand/rustium-downloader.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/brand/rustium.rc", embed_resource::ParamsIncludeDirs(["assets/brand"]))
            .manifest_optional()
            .expect("the app icon could not be built into the exe");
    }
}
