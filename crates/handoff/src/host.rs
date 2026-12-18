//! The browser helper (native messaging host). The browser starts the app
//! with its extension's address as the argument and talks to it over
//! stdin/stdout: each message is a 4-byte length and then JSON. The helper
//! passes downloads to the running app (starting it when needed) and answers.

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::browsers::{Browser, Setup};
use crate::endpoint::{self, Endpoint};
use crate::protocol::{Link, Request, Source};
use crate::{CHROMIUM_IDS, FIREFOX_ID};

/// The most a message from the browser may hold.
const MAX_MESSAGE: u32 = 8 * 1024 * 1024;

/// How long the helper waits for a freshly started app to listen.
const START_WAIT: Duration = Duration::from_secs(25);

/// Who started the helper, read from the command line browsers use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Caller {
    /// Chrome, Edge, Brave, Opera, Vivaldi: `chrome-extension://ID/ [--parent-window=N]`.
    Chromium { extension_id: String, parent_window: Option<isize> },
    /// Firefox: `MANIFEST_PATH EXTENSION_ID`.
    Firefox { manifest: PathBuf },
}

impl Caller {
    /// The helper command line, or None for an ordinary launch.
    pub fn from_args(args: &[OsString]) -> Option<Caller> {
        let args: Vec<String> = args.iter().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
        let first = args.first()?;
        if let Some(rest) = first.strip_prefix("chrome-extension://") {
            let extension_id = rest.trim_end_matches('/').to_string();
            let parent_window = args
                .iter()
                .find_map(|a| a.strip_prefix("--parent-window="))
                .and_then(|n| n.parse().ok())
                .filter(|n| *n != 0);
            return Some(Caller::Chromium { extension_id, parent_window });
        }
        if args.get(1).map(String::as_str) == Some(FIREFOX_ID) && first.ends_with(".json") {
            return Some(Caller::Firefox { manifest: PathBuf::from(first) });
        }
        None
    }

    fn allowed(&self) -> bool {
        match self {
            Caller::Chromium { extension_id, .. } => CHROMIUM_IDS.contains(&extension_id.as_str()),
            Caller::Firefox { .. } => true,
        }
    }

    /// Which browser this is: the program behind the browser window, then
    /// what the extension says, then the family.
    fn browser(&self, reported: &str) -> Browser {
        let from_window = match self {
            Caller::Chromium { parent_window: Some(hwnd), .. } => sys::window_program(*hwnd),
            _ => None,
        };
        from_window
            .or_else(sys::parent_browser)
            .or_else(|| Browser::from_id(reported))
            .unwrap_or(match self {
                Caller::Chromium { .. } => Browser::Chromium,
                Caller::Firefox { .. } => Browser::Firefox,
            })
    }
}

/// What the extension sends.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Message {
    /// Is the app there? (Changes nothing.)
    Ping,
    /// The extension starting up, or its popup opening.
    Hello {
        #[serde(default)]
        browser: String,
        #[serde(default)]
        version: String,
    },
    Add {
        links: Vec<Link>,
        #[serde(default)]
        source: Source,
        #[serde(default)]
        browser: String,
        #[serde(default)]
        version: String,
    },
    Video {
        url: String,
        #[serde(default)]
        page: Option<String>,
    },
    Show,
    Browsers,
}

/// Reads one message; None at the end of input (the browser hung up).
pub fn read_message(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 4];
    match input.read_exact(&mut len) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(err),
    }
    let len = u32::from_ne_bytes(len);
    if len > MAX_MESSAGE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message too big"));
    }
    let mut body = vec![0u8; len as usize];
    input.read_exact(&mut body)?;
    Ok(Some(body))
}

pub fn write_message(output: &mut impl Write, value: &serde_json::Value) -> io::Result<()> {
    let body = serde_json::to_vec(value).map_err(io::Error::other)?;
    output.write_all(&(body.len() as u32).to_ne_bytes())?;
    output.write_all(&body)?;
    output.flush()
}

/// Runs the helper until the browser hangs up. Returns the exit code.
pub fn run(caller: &Caller, setup: &Setup, version: &str) -> i32 {
    if !caller.allowed() {
        return 2;
    }
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let body = match read_message(&mut input) {
            Ok(Some(body)) => body,
            Ok(None) => return 0,
            Err(_) => return 1,
        };
        let reply = answer(caller, setup, version, &body);
        if write_message(&mut output, &reply).is_err() {
            return 1;
        }
    }
}

fn answer(caller: &Caller, setup: &Setup, version: &str, body: &[u8]) -> serde_json::Value {
    let endpoint = Endpoint::for_data_dir(&setup.data_dir);
    let reply = |result: Result<(), String>| {
        match result {
            Ok(()) => serde_json::json!({ "ok": true, "version": version }),
            Err(error) => serde_json::json!({ "ok": false, "version": version, "error": error }),
        }
    };
    let message: Message = match serde_json::from_slice(body) {
        Ok(m) => m,
        Err(err) => return reply(Err(format!("Rustium Downloader didn't understand that ({err})"))),
    };
    match message {
        Message::Ping => {
            let running = endpoint::is_listening(&endpoint);
            serde_json::json!({ "ok": true, "version": version, "running": running })
        }
        Message::Hello { browser, version: ext } => {
            let _ = setup.record_seen(caller.browser(&browser), &ext);
            let running = endpoint::is_listening(&endpoint);
            serde_json::json!({ "ok": true, "version": version, "running": running })
        }
        Message::Add { links, source, browser, version: ext } => {
            let _ = setup.record_seen(caller.browser(&browser), &ext);
            let links: Vec<Link> =
                links.into_iter().filter(|l| crate::protocol::is_link(&l.url) && !blocked_site(&l.url)).collect();
            if links.is_empty() {
                return reply(Err("Rustium Downloader can only download web and magnet links".into()));
            }
            reply(deliver(setup, &endpoint, &Request::Add { links, source }))
        }
        Message::Video { url, page } => {
            if blocked_site(&url) || page.as_deref().is_some_and(blocked_site) {
                return reply(Err("This video can't be sent to Rustium Downloader".into()));
            }
            reply(deliver(setup, &endpoint, &Request::Video { url, page }))
        }
        Message::Show => reply(deliver(setup, &endpoint, &Request::Show)),
        Message::Browsers => reply(deliver(setup, &endpoint, &Request::Browsers)),
    }
}

/// Store rule for the browser extensions: YouTube pages and links never come
/// through the browser (people paste them into the app instead).
pub fn blocked_site(url: &str) -> bool {
    let Some((_, rest)) = url.split_once("://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host).trim_end_matches('.').to_ascii_lowercase();
    ["youtube.com", "youtu.be", "youtube-nocookie.com", "googlevideo.com"]
        .iter()
        .any(|site| host == *site || host.ends_with(&format!(".{site}")))
}

/// Hands a request to the running app, starting it first when it isn't running.
pub fn deliver(setup: &Setup, endpoint: &Endpoint, request: &Request) -> Result<(), String> {
    let accepted = |reply: crate::Reply| if reply.ok { Ok(()) } else { Err(reply.error.unwrap_or_default()) };
    match endpoint::send(endpoint, request, Duration::from_secs(5)) {
        Ok(reply) => return accepted(reply),
        Err(err) if !endpoint::is_not_running(&err) => return Err(format!("Rustium Downloader didn't answer ({err})")),
        Err(_) => {}
    }
    crate::launch::start_app(&setup.exe).map_err(|err| format!("Rustium Downloader couldn't start ({err})"))?;
    let started = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(200));
        match endpoint::send(endpoint, request, Duration::from_secs(5)) {
            Ok(reply) => return accepted(reply),
            Err(err) if endpoint::is_not_running(&err) && started.elapsed() < START_WAIT => continue,
            Err(err) => return Err(format!("Rustium Downloader started but didn't answer ({err})")),
        }
    }
}

/// Runs this copy of the app as the helper the way `browser` would, and
/// checks it answers a ping. Used by Repair.
pub fn self_test(setup: &Setup, browser: Browser) -> Result<(), String> {
    let mut command = Command::new(&setup.exe);
    if browser.is_firefox() {
        let manifest = setup.manifest_paths(browser).into_iter().next().unwrap_or_default();
        command.arg(manifest).arg(FIREFOX_ID);
    } else {
        command.arg(format!("chrome-extension://{}/", CHROMIUM_IDS[0]));
    }
    command.env("RUSTIUM_DATA_DIR", &setup.data_dir);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("the app couldn't run its browser helper ({err})"))?;
    let mut stdin = child.stdin.take().expect("piped");
    let mut stdout = child.stdout.take().expect("piped");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = write_message(&mut stdin, &serde_json::json!({ "type": "ping" }))
            .and_then(|_| read_message(&mut stdout));
        drop(stdin);
        let _ = tx.send(result);
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    let _ = child.kill();
    let _ = child.wait();
    match result {
        Ok(Ok(Some(body))) => {
            let reply: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
            if reply["ok"] == true {
                Ok(())
            } else {
                Err("the browser helper gave a wrong answer".into())
            }
        }
        Ok(Ok(None)) | Ok(Err(_)) => Err("the browser helper stopped without answering".into()),
        Err(_) => Err("the browser helper didn't answer in time".into()),
    }
}

#[cfg(windows)]
mod sys {
    use std::path::Path;

    use windows_sys::Win32::Foundation::{CloseHandle, HWND};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

    use crate::browsers::Browser;

    fn program_of(pid: u32) -> Option<String> {
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) != 0;
            CloseHandle(process);
            ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
        }
    }

    fn browser_of(pid: u32) -> Option<Browser> {
        let path = program_of(pid)?;
        Browser::from_exe(&Path::new(&path).file_name()?.to_string_lossy())
    }

    /// The browser that owns the window Chrome-family browsers name.
    pub fn window_program(hwnd: isize) -> Option<Browser> {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) };
        (pid != 0).then(|| browser_of(pid)).flatten()
    }

    /// The browser among this process's parents (Chrome starts helpers
    /// through cmd.exe, Firefox directly).
    pub fn parent_browser() -> Option<Browser> {
        let parents = parent_table();
        let mut pid = std::process::id();
        for _ in 0..4 {
            pid = *parents.iter().find(|(child, _)| *child == pid).map(|(_, parent)| parent)?;
            if let Some(browser) = browser_of(pid) {
                return Some(browser);
            }
        }
        None
    }

    fn parent_table() -> Vec<(u32, u32)> {
        let mut table = Vec::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap as isize == -1 {
                return table;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut more = Process32FirstW(snap, &mut entry) != 0;
            while more {
                table.push((entry.th32ProcessID, entry.th32ParentProcessID));
                more = Process32NextW(snap, &mut entry) != 0;
            }
            CloseHandle(snap);
        }
        table
    }
}

#[cfg(not(windows))]
mod sys {
    use crate::browsers::Browser;

    pub fn window_program(_hwnd: isize) -> Option<Browser> {
        None
    }

    /// The program that started the helper, by its name.
    pub fn parent_browser() -> Option<Browser> {
        let ppid = std::os::unix::process::parent_id();
        let out = std::process::Command::new("/bin/ps").args(["-o", "comm=", "-p", &ppid.to_string()]).output().ok()?;
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let name = std::path::Path::new(&name).file_name()?.to_string_lossy().into_owned();
        Browser::from_exe(&name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn knows_browser_command_lines() {
        let chrome = Caller::from_args(&args(&["app.exe", "chrome-extension://abc/", "--parent-window=1234"]));
        assert_eq!(chrome, Some(Caller::Chromium { extension_id: "abc".into(), parent_window: Some(1234) }));
        let firefox = Caller::from_args(&args(&["app", "C:\\x\\firefox.json", FIREFOX_ID]));
        assert!(matches!(firefox, Some(Caller::Firefox { .. })));
        assert_eq!(Caller::from_args(&args(&["app", "D:\\film.mp4"])), None);
        assert_eq!(Caller::from_args(&args(&["app"])), None);
        assert!(!chrome.unwrap().allowed(), "unknown extension ids are refused");
    }

    #[test]
    fn messages_are_length_prefixed() {
        let mut buf = Vec::new();
        write_message(&mut buf, &serde_json::json!({ "type": "ping" })).unwrap();
        assert_eq!(&buf[..4], &(15u32).to_ne_bytes());
        let mut input = &buf[..];
        assert_eq!(read_message(&mut input).unwrap().unwrap(), br#"{"type":"ping"}"#);
        assert!(read_message(&mut input).unwrap().is_none());
        let huge = (MAX_MESSAGE + 1).to_ne_bytes();
        assert!(read_message(&mut &huge[..]).is_err());
    }

    #[test]
    fn youtube_never_comes_through_the_browser() {
        for url in [
            "https://www.youtube.com/watch?v=x",
            "https://m.youtube.com/watch?v=x",
            "https://music.youtube.com/watch?v=x",
            "https://youtu.be/x",
            "https://user@YOUTUBE.COM:443/x",
            "https://rr1---sn.googlevideo.com/videoplayback",
        ] {
            assert!(blocked_site(url), "{url}");
        }
        for url in ["https://notyoutube.com/a.zip", "https://example.com/youtube.com", "magnet:?xt=urn:btih:a"] {
            assert!(!blocked_site(url), "{url}");
        }
        let setup = Setup::new(PathBuf::from("missing.exe"), std::env::temp_dir().join("rustium-host-test-yt"));
        let caller = Caller::Firefox { manifest: PathBuf::from("m.json") };
        let reply = answer(&caller, &setup, "0", br#"{"type":"video","url":"https://www.youtube.com/watch?v=x"}"#);
        assert_eq!(reply["ok"], false);
        let reply = answer(&caller, &setup, "0", br#"{"type":"add","links":[{"url":"https://youtu.be/x"}]}"#);
        assert_eq!(reply["ok"], false);
        let _ = std::fs::remove_dir_all(&setup.data_dir);
    }

    #[test]
    fn non_links_are_refused_before_the_app() {
        let setup = Setup::new(PathBuf::from("missing.exe"), std::env::temp_dir().join("rustium-host-test-none"));
        let caller = Caller::Firefox { manifest: PathBuf::from("m.json") };
        let reply = answer(&caller, &setup, "0", br#"{"type":"add","links":[{"url":"javascript:alert(1)"}]}"#);
        assert_eq!(reply["ok"], false);
        let reply = answer(&caller, &setup, "0", b"nonsense");
        assert_eq!(reply["ok"], false);
        let _ = std::fs::remove_dir_all(&setup.data_dir);
    }
}
