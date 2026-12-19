//! Settings > Browser: each browser and whether Rustium's extension reaches
//! the app.
//!
//! SLOT FOR THE INTEGRATIONS BRANCH: `status` and `repair` are the two
//! functions to fill in. Today `status` only finds which browsers are
//! installed (from their usual install places) and reports every extension as
//! not connected; `repair` says the extension is not in this build.
//!
//! Merging feat/integrations: it ships `crate::integrations::browsers_section
//! (window, cx)`, the finished list with its own Repair buttons. Simplest:
//! make `page_system::browser` place that element instead of its own card and
//! delete this file. Or keep this page and point `status` at
//! `integrations::browser_status()` and `repair` at `repair_browser` (slow:
//! run it on the background executor).

use std::path::PathBuf;

/// The browsers the extension supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Browser {
    Chrome,
    Edge,
    Brave,
    Opera,
    Vivaldi,
    Firefox,
    Safari,
}

impl Browser {
    pub fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "Google Chrome",
            Browser::Edge => "Microsoft Edge",
            Browser::Brave => "Brave",
            Browser::Opera => "Opera",
            Browser::Vivaldi => "Vivaldi",
            Browser::Firefox => "Firefox",
            Browser::Safari => "Safari",
        }
    }

    /// Browsers listed on this system (Safari only on a Mac).
    pub fn here() -> Vec<Browser> {
        let mut all = vec![Browser::Chrome, Browser::Edge, Browser::Brave, Browser::Opera, Browser::Vivaldi, Browser::Firefox];
        if cfg!(target_os = "macos") {
            all.push(Browser::Safari);
        }
        all
    }
}

/// Where one browser stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// The browser is not on this computer.
    NotInstalled,
    /// Installed, but the extension is missing or cannot reach the app.
    NotConnected,
    /// The extension talks to the app (reported once the integrations
    /// branch fills `status`).
    #[allow(dead_code)]
    Connected,
}

#[derive(Clone, Debug)]
pub struct BrowserStatus {
    pub browser: Browser,
    pub link: Link,
}

/// Every browser here and its extension's state.
pub fn status() -> Vec<BrowserStatus> {
    Browser::here()
        .into_iter()
        .map(|browser| BrowserStatus { browser, link: if installed(browser) { Link::NotConnected } else { Link::NotInstalled } })
        .collect()
}

/// Sets the browser's link to the app up again. Returns what to tell the user.
pub fn repair(browser: Browser) -> Result<String, String> {
    Err(format!("The {} extension is not part of this build yet.", browser.name()))
}

fn installed(browser: Browser) -> bool {
    candidates(browser).iter().any(|p| crate::disk_check::exists(p))
}

#[cfg(windows)]
fn candidates(browser: Browser) -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let roots = [env("ProgramFiles"), env("ProgramFiles(x86)"), env("LOCALAPPDATA")];
    let tails: &[&str] = match browser {
        Browser::Chrome => &[r"Google\Chrome\Application\chrome.exe"],
        Browser::Edge => &[r"Microsoft\Edge\Application\msedge.exe"],
        Browser::Brave => &[r"BraveSoftware\Brave-Browser\Application\brave.exe"],
        Browser::Opera => &[r"Programs\Opera\opera.exe", r"Opera\opera.exe"],
        Browser::Vivaldi => &[r"Vivaldi\Application\vivaldi.exe"],
        Browser::Firefox => &[r"Mozilla Firefox\firefox.exe"],
        Browser::Safari => &[],
    };
    roots.iter().flatten().flat_map(|root| tails.iter().map(move |t| root.join(t))).collect()
}

#[cfg(target_os = "macos")]
fn candidates(browser: Browser) -> Vec<PathBuf> {
    let app = match browser {
        Browser::Chrome => "Google Chrome.app",
        Browser::Edge => "Microsoft Edge.app",
        Browser::Brave => "Brave Browser.app",
        Browser::Opera => "Opera.app",
        Browser::Vivaldi => "Vivaldi.app",
        Browser::Firefox => "Firefox.app",
        Browser::Safari => "Safari.app",
    };
    let mut paths = vec![PathBuf::from("/Applications").join(app)];
    if let Some(home) = std::env::var_os("HOME") {
        paths.push(PathBuf::from(home).join("Applications").join(app));
    }
    paths
}

#[cfg(not(any(windows, target_os = "macos")))]
fn candidates(_: Browser) -> Vec<PathBuf> {
    Vec::new()
}
