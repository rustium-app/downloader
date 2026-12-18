# Patched copy of gpui-pre-d3d11 0.3.16

This is GPUI's Windows renderer (Zed's `gpui_d3d11`, Apache-2.0, see LICENSE-APACHE), copied from crates.io and used through `[patch.crates-io]` in the workspace `Cargo.toml`.

One change, in `src/directx_devices.rs` (`get_adapter`): when the environment variable `GPUI_FORCE_WARP` is set, the renderer skips the graphics card and draws with WARP, Direct3D's software renderer. Rustium Downloader sets it in its safe drawing mode (`crates/app/src/drawing.rs`), for graphics drivers that crash.

Without the variable the code behaves as the original: it tries each graphics card and, when none can create a device, ends on the "Microsoft Basic Render Driver", which is WARP.

To update GPUI: copy the new version of `gpui-pre-d3d11` here (keep `Cargo.toml` as crates.io publishes it, drop `Cargo.toml.orig` and `Cargo.lock`), apply the same change, and bump the version in the workspace `[patch]` entry if needed. Once GPUI offers a switch of its own, delete this folder and the `[patch]` entry.
