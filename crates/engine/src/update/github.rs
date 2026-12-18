//! The newest release on GitHub, and which of its files this copy of the app needs.

use super::Package;
use serde::Deserialize;

/// Where releases are published.
pub const REPO: &str = "rustium-app/downloader";

/// The parts of GitHub's "latest release" answer the updater reads.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ApiRelease {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<ApiAsset>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ApiAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

/// One file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

impl From<&ApiAsset> for Asset {
    fn from(a: &ApiAsset) -> Self {
        Asset { name: a.name.clone(), url: a.browser_download_url.clone(), size: a.size }
    }
}

/// A release newer than the running app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The release page, for copies that cannot update themselves.
    pub page: String,
    /// The file this copy installs (setup, portable zip or .dmg); None for builds the updater
    /// does not manage, or a release without that file.
    pub file: Option<Asset>,
    pub sums: Option<Asset>,
    pub signature: Option<Asset>,
}

pub(crate) fn parse(json: &[u8]) -> anyhow::Result<ApiRelease> {
    Ok(serde_json::from_slice(json)?)
}

/// The release, if it is a finished release newer than `current`.
pub(crate) fn newer(release: &ApiRelease, current: &str, package: Option<Package>) -> Option<Release> {
    if release.draft || release.prerelease {
        return None;
    }
    let theirs = semver::Version::parse(release.tag_name.trim().trim_start_matches('v')).ok()?;
    let ours = semver::Version::parse(current).ok()?;
    if !theirs.pre.is_empty() || theirs <= ours {
        return None;
    }
    let named = |name: &str| release.assets.iter().find(|a| a.name == name).map(Asset::from);
    let file = package.and_then(|p| {
        p.suffixes()
            .iter()
            .find_map(|s| release.assets.iter().find(|a| a.name.ends_with(s)))
            .map(Asset::from)
    });
    Some(Release {
        version: theirs.to_string(),
        page: release.html_url.clone(),
        file,
        sums: named("SHA256SUMS.txt"),
        signature: named("SHA256SUMS.txt.sig"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, names: &[&str]) -> ApiRelease {
        ApiRelease {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            html_url: format!("https://github.com/{REPO}/releases/tag/{tag}"),
            assets: names
                .iter()
                .map(|n| ApiAsset { name: n.to_string(), browser_download_url: format!("https://x/{n}"), size: 7 })
                .collect(),
        }
    }

    const FILES: &[&str] = &[
        "Rustium-Downloader-0.2.0-windows-x64-setup.exe",
        "Rustium-Downloader-0.2.0-windows-x64-portable.zip",
        "Rustium-Downloader-0.2.0-macos-universal.dmg",
        "SHA256SUMS.txt",
    ];

    #[test]
    fn picks_this_copys_file() {
        let r = release("v0.2.0", FILES);
        let setup = newer(&r, "0.1.0", Some(Package::WindowsSetup)).unwrap();
        assert_eq!(setup.version, "0.2.0");
        assert_eq!(setup.file.unwrap().name, FILES[0]);
        assert_eq!(setup.sums.unwrap().name, "SHA256SUMS.txt");
        assert!(setup.signature.is_none());
        let zip = newer(&r, "0.1.0", Some(Package::WindowsPortable)).unwrap();
        assert_eq!(zip.file.unwrap().name, FILES[1]);
        let dmg = newer(&r, "0.1.0", Some(Package::MacDmg)).unwrap();
        assert_eq!(dmg.file.unwrap().name, FILES[2]);
        // A copy the updater does not manage only learns that the release exists.
        assert!(newer(&r, "0.1.0", None).unwrap().file.is_none());
    }

    #[test]
    fn only_newer_finished_releases() {
        assert!(newer(&release("v0.1.0", FILES), "0.1.0", Some(Package::WindowsSetup)).is_none());
        assert!(newer(&release("v0.0.9", FILES), "0.1.0", Some(Package::WindowsSetup)).is_none());
        assert!(newer(&release("v0.2.0-beta.1", FILES), "0.1.0", Some(Package::WindowsSetup)).is_none());
        assert!(newer(&release("not-a-version", FILES), "0.1.0", Some(Package::WindowsSetup)).is_none());
        let mut draft = release("v0.3.0", FILES);
        draft.draft = true;
        assert!(newer(&draft, "0.1.0", Some(Package::WindowsSetup)).is_none());
        assert!(newer(&release("0.10.0", FILES), "0.9.3", Some(Package::WindowsSetup)).is_some());
    }

    #[test]
    fn reads_githubs_answer() {
        let json = br#"{"tag_name":"v1.2.3","draft":false,"prerelease":false,
            "html_url":"https://github.com/rustium-app/downloader/releases/tag/v1.2.3",
            "assets":[{"name":"SHA256SUMS.txt","size":300,"browser_download_url":"https://github.com/a/b","id":1}],
            "body":"notes"}"#;
        let r = parse(json).unwrap();
        assert_eq!(r.tag_name, "v1.2.3");
        assert_eq!(r.assets[0].size, 300);
    }
}
