//! Starting the app from the browser helper, so it keeps running after the
//! browser closes the helper.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts the app with no arguments, apart from the helper: its own process
/// group, outside the browser's job object, without the helper's pipes.
pub fn start_app(exe: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        // The browser's pipes are this process's stdin and stdout. Children
        // would keep them open, so mark them not to be passed on.
        unsafe {
            use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
            use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE};
            for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                let handle = GetStdHandle(which);
                if !handle.is_null() {
                    SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
                }
            }
        }
        let spawn = |flags: u32| {
            Command::new(exe)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(flags)
                .spawn()
        };
        // Browsers put helpers in a job that ends with them; leave it when
        // the job allows that (Firefox does), else start inside it.
        match spawn(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB) {
            Ok(_) => Ok(()),
            Err(err) if err.raw_os_error() == Some(5) => spawn(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP).map(|_| ()),
            Err(err) => Err(err),
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        // Inside "Rustium Downloader.app", start the bundle the Mac way, so it
        // gets its Dock icon and menu. Test copies (own data folder) start
        // the program directly so they keep their environment.
        let bundle = exe.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app"));
        let mut command = match bundle {
            Some(bundle) if std::env::var_os("RUSTIUM_DATA_DIR").is_none() => {
                let mut open = Command::new("/usr/bin/open");
                open.arg(bundle);
                open
            }
            _ => Command::new(exe),
        };
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn().map(|_| ())
    }
}
