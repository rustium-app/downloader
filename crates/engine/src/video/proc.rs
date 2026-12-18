//! Runs a helper program (yt-dlp, and through it ffmpeg) with no console window, so that
//! stopping it stops everything it started.
//!
//! The yt-dlp builds are self-unpacking: the program started is a small launcher with the
//! real one as its child, and ffmpeg is a grandchild. On Windows every one of them sits in a
//! job object that is closed on stop; on macOS and Linux they share a process group.

use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use tokio::process::{Child, Command};

pub(crate) struct Proc {
    pub child: Child,
    #[cfg(windows)]
    job: Option<job::Job>,
}

/// Starts `program` with `args`, its output piped back. yt-dlp is told to print UTF-8.
pub(crate) fn spawn(program: &Path, args: &[OsString]) -> std::io::Result<Proc> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .kill_on_drop(true);
    if let Some(dir) = program.parent() {
        // yt-dlp looks for deno and ffmpeg next to itself and in the working folder.
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    {
        /// CREATE_NO_WINDOW: the app has no console, so without this one would flash up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    cmd.process_group(0);
    let child = cmd.spawn()?;
    #[cfg(windows)]
    {
        let job = child.raw_handle().and_then(job::Job::holding);
        Ok(Proc { child, job })
    }
    #[cfg(not(windows))]
    Ok(Proc { child })
}

impl Proc {
    /// Stops the program and everything it started, and waits for it to end.
    pub(crate) async fn stop(&mut self) {
        #[cfg(windows)]
        if let Some(job) = &self.job {
            job.terminate();
            // Ending a job's processes takes a moment; until it is empty they still hold
            // their files open.
            for _ in 0..60 {
                if job.active() == 0 {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
        #[cfg(unix)]
        if let Some(pid) = self.child.id() {
            // SAFETY: signals the process group this child leads (made by process_group(0)).
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }
        }
        let _ = self.child.start_kill();
        let _ = self.child.wait().await;
    }
}

#[cfg(windows)]
mod job {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// A job object that ends its processes when it is closed.
    pub(super) struct Job(HANDLE);

    // SAFETY: a job handle may be used and closed from any thread.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        /// Puts `process` (and so everything it starts later) into a new job.
        pub(super) fn holding(process: *mut c_void) -> Option<Job> {
            // SAFETY: plain Win32 calls on handles owned here; `process` is the live child's.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }
                let job = Job(job);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let set = SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if set == 0 || AssignProcessToJobObject(job.0, process as HANDLE) == 0 {
                    return None;
                }
                Some(job)
            }
        }

        /// Processes still running in the job (0 when it can't be asked).
        pub(super) fn active(&self) -> u32 {
            // SAFETY: the handle is open until drop; the buffer is the size Windows expects.
            unsafe {
                let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
                let ok = QueryInformationJobObject(
                    self.0,
                    JobObjectBasicAccountingInformation,
                    &mut info as *mut _ as *mut c_void,
                    std::mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    std::ptr::null_mut(),
                );
                if ok == 0 { 0 } else { info.ActiveProcesses }
            }
        }

        pub(super) fn terminate(&self) {
            // SAFETY: the handle is open until drop.
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: closing the last handle ends whatever is still in the job.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
