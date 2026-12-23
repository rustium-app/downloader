//! One copy of the app at a time. The first copy listens on a local endpoint
//! (a named pipe on Windows, a Unix socket in the data folder on Mac); later
//! launches and the browser helper send it one JSON line and read one back.
//! Each data folder has its own endpoint, so a test copy with its own
//! `RUSTIUM_DATA_DIR` never reaches the user's real app.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::protocol::{Reply, Request};

/// The biggest request line accepted (a page's worth of links).
const MAX_LINE: u64 = 4 * 1024 * 1024;

/// Where the running app listens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// Windows: `\\.\pipe\...`; Mac: the socket file.
    pub path: PathBuf,
    #[cfg(unix)]
    lock: PathBuf,
}

/// FNV-1a: a stable short name for a data folder.
fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

impl Endpoint {
    pub fn for_data_dir(data_dir: &Path) -> Self {
        let key = data_dir.to_string_lossy().to_lowercase();
        #[cfg(windows)]
        {
            let user = std::env::var("USERNAME").unwrap_or_default().to_lowercase();
            let name = format!(r"\\.\pipe\rustium-downloader-{:016x}", fnv(&format!("{user}|{key}")));
            Self { path: PathBuf::from(name) }
        }
        #[cfg(unix)]
        {
            let mut path = data_dir.join("handoff.sock");
            // Socket paths have a short limit (104 bytes on Mac).
            if path.as_os_str().len() > 100 {
                path = std::env::temp_dir().join(format!("rustium-downloader-{:016x}.sock", fnv(&key)));
            }
            Self { lock: data_dir.join("handoff.lock"), path }
        }
    }
}

/// The outcome of trying to become the one running copy.
pub enum Bind {
    /// This is the first copy: it should serve requests.
    Primary(Listener),
    /// Another copy is already running: hand it the request instead.
    Running,
}

/// Listens for requests while the app runs.
pub struct Listener {
    endpoint: Endpoint,
    #[cfg(windows)]
    first: win::Pipe,
    #[cfg(unix)]
    socket: std::os::unix::net::UnixListener,
    #[cfg(unix)]
    _lock: std::fs::File,
}

/// Tries to become the one running copy for this data folder.
pub fn bind(endpoint: &Endpoint) -> io::Result<Bind> {
    #[cfg(windows)]
    {
        match win::Pipe::create(&endpoint.path, true) {
            Ok(first) => Ok(Bind::Primary(Listener { endpoint: endpoint.clone(), first })),
            // ACCESS_DENIED: another copy made the first instance; PIPE_BUSY: same.
            Err(err) if matches!(err.raw_os_error(), Some(5) | Some(231)) => Ok(Bind::Running),
            Err(err) => Err(err),
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Some(dir) = endpoint.lock.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&endpoint.lock)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => return Ok(Bind::Running),
            Err(std::fs::TryLockError::Error(err)) => return Err(err),
        }
        // Holding the lock means any socket file left behind is stale.
        let _ = std::fs::remove_file(&endpoint.path);
        let socket = std::os::unix::net::UnixListener::bind(&endpoint.path)?;
        std::fs::set_permissions(&endpoint.path, std::fs::Permissions::from_mode(0o600))?;
        Ok(Bind::Primary(Listener { endpoint: endpoint.clone(), socket, _lock: lock }))
    }
}

impl Listener {
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Serves requests on a thread of its own until the process ends. Each
    /// connection gets its own short thread, so a stuck client can't hold up
    /// the next one.
    pub fn serve(self, handler: impl Fn(Request) -> Reply + Send + Sync + 'static) {
        let handler = Arc::new(handler);
        std::thread::Builder::new()
            .name("rustium-handoff".into())
            .spawn(move || self.accept_loop(handler))
            .expect("start the handoff thread");
    }

    #[cfg(windows)]
    fn accept_loop(self, handler: Arc<dyn Fn(Request) -> Reply + Send + Sync>) {
        let mut listening = self.first;
        loop {
            let connected = listening.accept();
            // Open the next instance before serving this one, so the pipe
            // never disappears and a launch in between never thinks the app
            // is gone.
            let next = loop {
                match win::Pipe::create(&self.endpoint.path, false) {
                    Ok(pipe) => break pipe,
                    Err(_) => std::thread::sleep(Duration::from_millis(250)),
                }
            };
            let current = std::mem::replace(&mut listening, next);
            if connected {
                let handler = handler.clone();
                std::thread::spawn(move || {
                    let mut file = current.into_file();
                    let _ = answer(&mut file, &*handler);
                    let _ = file.flush();
                    win::flush(&file);
                });
            }
        }
    }

    #[cfg(unix)]
    fn accept_loop(self, handler: Arc<dyn Fn(Request) -> Reply + Send + Sync>) {
        for stream in self.socket.incoming() {
            let Ok(mut stream) = stream else { continue };
            let handler = handler.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = answer(&mut stream, &*handler);
            });
        }
    }
}

/// Reads one request line, answers it with one reply line.
fn answer<S: Read + Write>(stream: &mut S, handler: &(dyn Fn(Request) -> Reply + Send + Sync)) -> io::Result<()> {
    let mut line = Vec::new();
    BufReader::new((&mut *stream).take(MAX_LINE)).read_until(b'\n', &mut line)?;
    let reply = match serde_json::from_slice::<Request>(&line) {
        Ok(request) => handler(request),
        Err(err) => Reply::error("", format!("not a request: {err}")),
    };
    let mut text = serde_json::to_vec(&reply).unwrap_or_default();
    text.push(b'\n');
    stream.write_all(&text)
}

/// Sends one request to the running app and waits up to `timeout` for its
/// reply. `ErrorKind::NotFound` (Windows) or `ConnectionRefused` (Mac) means
/// no copy is running.
pub fn send(endpoint: &Endpoint, request: &Request, timeout: Duration) -> io::Result<Reply> {
    let mut stream = connect(endpoint)?;
    let mut text = serde_json::to_vec(request).map_err(io::Error::other)?;
    text.push(b'\n');
    let (tx, rx) = std::sync::mpsc::channel();
    // A thread keeps a hung app from hanging the caller: the result simply
    // stops being waited for.
    std::thread::spawn(move || {
        let result = (|| {
            stream.write_all(&text)?;
            stream.flush()?;
            let mut line = Vec::new();
            BufReader::new(stream.take(MAX_LINE)).read_until(b'\n', &mut line)?;
            serde_json::from_slice::<Reply>(&line).map_err(io::Error::other)
        })();
        let _ = tx.send(result);
    });
    rx.recv_timeout(timeout)
        .unwrap_or_else(|_| Err(io::Error::new(io::ErrorKind::TimedOut, "Rustium Downloader did not answer in time")))
}

/// Whether a copy of the app is listening, without connecting to it.
pub fn is_listening(endpoint: &Endpoint) -> bool {
    #[cfg(windows)]
    {
        win::wait(&endpoint.path, 1)
    }
    #[cfg(unix)]
    {
        let Ok(lock) = std::fs::OpenOptions::new().write(true).open(&endpoint.lock) else { return false };
        matches!(lock.try_lock(), Err(std::fs::TryLockError::WouldBlock))
    }
}

/// Whether nothing is listening (as opposed to a slow or broken app).
pub fn is_not_running(err: &io::Error) -> bool {
    matches!(err.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused)
}

#[cfg(windows)]
fn connect(endpoint: &Endpoint) -> io::Result<std::fs::File> {
    let mut busy = 0;
    loop {
        match std::fs::OpenOptions::new().read(true).write(true).open(&endpoint.path) {
            Ok(file) => {
                // Let the running app come to the front: this process may
                // hold the foreground (Explorer just started it), the app
                // does not.
                win::allow_foreground(&file);
                return Ok(file);
            }
            // PIPE_BUSY: every instance is serving someone; wait for one.
            Err(err) if err.raw_os_error() == Some(231) && busy < 10 => {
                busy += 1;
                let _ = win::wait(&endpoint.path, 500);
            }
            Err(err) => return Err(err),
        }
    }
}

#[cfg(unix)]
fn connect(endpoint: &Endpoint) -> io::Result<std::os::unix::net::UnixStream> {
    let stream = std::os::unix::net::UnixStream::connect(&endpoint.path).map_err(|err| {
        // A missing socket file means the same as a refused one.
        if err.kind() == io::ErrorKind::NotFound {
            io::Error::new(io::ErrorKind::ConnectionRefused, err)
        } else {
            err
        }
    })?;
    Ok(stream)
}

#[cfg(windows)]
mod win {
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStrExt as _;
    use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _};
    use std::path::Path;

    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, FlushFileBuffers, PIPE_ACCESS_DUPLEX};
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeServerProcessId, PIPE_READMODE_BYTE,
        PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

    const ERROR_PIPE_CONNECTED: u32 = 535;

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// One instance of the named pipe, owned until it becomes a `File`.
    pub struct Pipe(HANDLE);

    // The handle is only used from one thread at a time.
    unsafe impl Send for Pipe {}

    impl Pipe {
        /// `first` claims the pipe name: it fails when another copy holds it.
        pub fn create(path: &Path, first: bool) -> io::Result<Pipe> {
            let name = wide(path);
            let mut open = PIPE_ACCESS_DUPLEX;
            if first {
                open |= FILE_FLAG_FIRST_PIPE_INSTANCE;
            }
            // The default security lets only this user (and the system) write.
            let handle = unsafe {
                CreateNamedPipeW(
                    name.as_ptr(),
                    open,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                    PIPE_UNLIMITED_INSTANCES,
                    64 * 1024,
                    64 * 1024,
                    0,
                    std::ptr::null(),
                )
            };
            if handle == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            Ok(Pipe(handle))
        }

        /// Waits for a client. False when the wait failed.
        pub fn accept(&self) -> bool {
            unsafe { ConnectNamedPipe(self.0, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED }
        }

        pub fn into_file(self) -> File {
            let handle = self.0;
            std::mem::forget(self);
            unsafe { File::from_raw_handle(handle as _) }
        }
    }

    impl Drop for Pipe {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    /// Waits until the client has read everything, so the reply isn't lost
    /// when the pipe closes.
    pub fn flush(file: &File) {
        unsafe { FlushFileBuffers(file.as_raw_handle() as HANDLE) };
    }

    /// Waits for a free instance; false when there is no such pipe.
    pub fn wait(path: &Path, ms: u32) -> bool {
        let name = wide(path);
        unsafe { WaitNamedPipeW(name.as_ptr(), ms) != 0 }
    }

    pub fn allow_foreground(file: &File) {
        let mut pid = 0u32;
        unsafe {
            if GetNamedPipeServerProcessId(file.as_raw_handle() as HANDLE, &mut pid) != 0 && pid != 0 {
                AllowSetForegroundWindow(pid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Link;

    #[test]
    fn one_copy_serves_and_the_next_hands_over() {
        let dir = std::env::temp_dir().join(format!("rustium-handoff-test-{}", std::process::id()));
        let endpoint = Endpoint::for_data_dir(&dir);
        let Bind::Primary(listener) = bind(&endpoint).unwrap() else { panic!("expected to be first") };
        let (tx, rx) = std::sync::mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        listener.serve(move |req| {
            tx.lock().unwrap().send(req).unwrap();
            Reply::ok("test")
        });
        assert!(matches!(bind(&endpoint).unwrap(), Bind::Running));
        assert!(is_listening(&endpoint));
        for n in 0..3 {
            let req = Request::Add { links: vec![Link::new(format!("https://example.com/{n}"))], source: Default::default() };
            let reply = send(&endpoint, &req, Duration::from_secs(5)).unwrap();
            assert!(reply.ok);
            assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), req);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nobody_listening_reads_as_not_running() {
        let endpoint = Endpoint::for_data_dir(Path::new("/no/such/rustium/dir"));
        assert!(!is_listening(&endpoint));
        let err = send(&endpoint, &Request::Show, Duration::from_secs(2)).unwrap_err();
        assert!(is_not_running(&err), "{err:?}");
    }

    #[test]
    fn each_data_folder_has_its_own_endpoint() {
        let a = Endpoint::for_data_dir(Path::new("C:/Users/x/AppData/Roaming/Rustium/Downloader"));
        let b = Endpoint::for_data_dir(Path::new("D:/Portable/Rustium Downloader/data"));
        assert_ne!(a, b);
        // Windows folders ignore case, so the pipe does too; Mac and Linux keep it.
        #[cfg(windows)]
        assert_eq!(a, Endpoint::for_data_dir(Path::new("c:/users/X/appdata/roaming/rustium/downloader")));
        assert_eq!(a, Endpoint::for_data_dir(Path::new("C:/Users/x/AppData/Roaming/Rustium/Downloader")));
    }
}
