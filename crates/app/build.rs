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
    about_stamp();
    catalogs();
}

// ---- Languages: every locales/<code>/main.ftl, built into the binary ----

/// Writes OUT_DIR/catalogs.rs: `CATALOGS`, each language's code and its catalog text, English
/// first, then the others in folder order. A new folder with a main.ftl is a new language.
fn catalogs() {
    println!("cargo:rerun-if-changed=locales");
    let root = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("locales");
    let mut codes: Vec<String> = std::fs::read_dir(&root)
        .map(|dir| {
            dir.filter_map(Result::ok)
                .filter(|e| e.path().join("main.ftl").is_file())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    codes.sort_by_key(|c| (c != "en", c.clone()));
    assert!(codes.first().is_some_and(|c| c == "en"), "locales/en/main.ftl is needed");
    let mut out = String::from("/// Each language's code and catalog, English first.\npub const CATALOGS: &[(&str, &str)] = &[\n");
    for code in &codes {
        let file = root.join(code).join("main.ftl");
        println!("cargo:rerun-if-changed={}", file.display());
        out.push_str(&format!("    ({code:?}, include_str!({:?})),\n", file.display().to_string()));
    }
    out.push_str("];\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("catalogs.rs");
    std::fs::write(dest, out).expect("the language list could not be written");
}

// ---- Settings branch: the build date and commit shown in Settings > About ----

/// Sets RUSTIUM_BUILD_DATE (UTC, "2026-12-18") and RUSTIUM_COMMIT (short git
/// hash, empty when git is not available). A release build may pass its own
/// RUSTIUM_COMMIT in the environment.
fn about_stamp() {
    println!("cargo:rerun-if-env-changed=RUSTIUM_COMMIT");
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git").args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let commit = std::env::var("RUSTIUM_COMMIT").ok().or_else(|| git(&["rev-parse", "--short=8", "HEAD"])).unwrap_or_default();
    // A new commit writes the branch's log, which runs this again.
    if let Some(dir) = git(&["rev-parse", "--absolute-git-dir"]) {
        println!("cargo:rerun-if-changed={dir}/logs/HEAD");
        println!("cargo:rerun-if-changed={dir}/HEAD");
    }
    println!("cargo:rustc-env=RUSTIUM_COMMIT={commit}");
    println!("cargo:rustc-env=RUSTIUM_BUILD_DATE={}", today_utc());
}

/// Today's date in UTC as YYYY-MM-DD, without a date library.
fn today_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
