//! How Rustium Downloader hears from the world outside its window:
//!
//! - the browser extension, through the browser's native messaging (`host`),
//!   which needs a small manifest registered with each browser (`browsers`);
//! - a second launch, from Explorer's or Finder's "Stream with Rustium
//!   Downloader", a .torrent file or a magnet link (`endpoint`): only one copy
//!   of the app runs, and later launches hand their request to it;
//! - Explorer entries and file types on Windows, a Quick Action on Mac (`shell`).
//!
//! Nothing here opens a network port: requests travel over a named pipe on
//! Windows and a Unix socket in the app's data folder on Mac.

pub mod browsers;
pub mod endpoint;
pub mod host;
pub mod launch;
pub mod protocol;
pub mod shell;
#[cfg(windows)]
mod reg;

pub use browsers::{Browser, BrowserStatus, Setup, State};
pub use endpoint::{Bind, Endpoint, Listener};
pub use protocol::{Link, Reply, Request, Source};

/// The name browsers know the helper by (native messaging host name).
pub const HOST_NAME: &str = "app.rustium.downloader";

/// The Firefox add-on's id (browser_specific_settings.gecko.id).
pub const FIREFOX_ID: &str = "downloader@rustium.app";

/// Chromium extension ids allowed to talk to the helper.
///
/// The first is the id the `key` in extension/manifest.chromium.json gives
/// the unpacked extension (and builds made from it). Chrome Web Store, Edge
/// Add-ons and Opera add-ons each give their listing its own id: add each one
/// here once the listing exists, or the store build cannot connect.
pub const CHROMIUM_IDS: &[&str] = &["fmgodangjooclncmbmchmdieogmkkeaj"];

/// What the extension and Explorer show for the app.
pub const APP_NAME: &str = "Rustium Downloader";
