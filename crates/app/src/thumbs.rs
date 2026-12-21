//! Thumbnails for the download list: a small square preview for photos,
//! videos and other files that have one. They are made off the UI thread,
//! one at a time, and kept in `<data_dir>/thumbs`, so each file is done once.
//!
//! Photos are decoded directly on every platform. Other files ask the
//! system: on Windows the Shell's own thumbnail (what Explorer shows, which
//! covers videos and PDFs); on macOS Quick Look is the place to add it, and
//! until then those rows keep their file tile.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use gpui_kit::{App, Global};
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder as _, ImageFormat, RgbaImage};
use rustium_engine::{DownloadSnapshot, DownloadState, FileKind};

/// Side of a stored thumbnail in pixels: three times the 40 px tile, so it
/// stays sharp on high-density screens.
pub const SIZE: u32 = 120;

/// One version of a file: its length and modification time. Thumbnails are
/// named after it, so an edited file gets a fresh one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    len: u64,
    modified: u64,
}

impl Stamp {
    /// The stamp of a regular file; none for a folder or a missing file.
    pub fn of(path: &Path) -> Option<Stamp> {
        let meta = std::fs::metadata(path).ok()?;
        if !meta.is_file() {
            return None;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        Some(Stamp { len: meta.len(), modified })
    }
}

/// The cache's file name for one download and one version of its file,
/// without the extension.
fn base_name(id: u64, stamp: Stamp) -> String {
    format!("{id}-{:x}-{:x}", stamp.len, stamp.modified)
}

fn image_path(dir: &Path, id: u64, stamp: Stamp) -> PathBuf {
    dir.join(format!("{}.png", base_name(id, stamp)))
}

/// An empty marker: this version of the file has no preview.
fn marker_path(dir: &Path, id: u64, stamp: Stamp) -> PathBuf {
    dir.join(format!("{}.none", base_name(id, stamp)))
}

/// What the cache on disk holds for one version of a file.
#[derive(Debug, PartialEq)]
enum Cached {
    Image(PathBuf),
    NoPreview,
    Unknown,
}

fn lookup(dir: &Path, id: u64, stamp: Stamp) -> Cached {
    let image = image_path(dir, id, stamp);
    if image.is_file() {
        Cached::Image(image)
    } else if marker_path(dir, id, stamp).is_file() {
        Cached::NoPreview
    } else {
        Cached::Unknown
    }
}

/// Whether a row shows a thumbnail at all: finished files of the kinds that
/// usually have one (music for its cover art).
pub fn wanted(kind: FileKind, state: &DownloadState) -> bool {
    *state == DownloadState::Completed
        && matches!(kind, FileKind::Image | FileKind::Video | FileKind::Document | FileKind::Music)
}

/// Removes what the cache holds for earlier versions of a download's file.
fn remove_older(dir: &Path, id: u64, keep: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let prefix = format!("{id}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        if name.starts_with(&prefix) && stem != keep {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// How making a thumbnail went.
#[derive(Debug, PartialEq)]
enum Made {
    /// Stored at this path.
    Image(PathBuf),
    /// The file has no preview; a marker remembers that.
    NoPreview,
    /// The file could not be read just now (still locked, say); nothing is
    /// remembered, so the next launch tries again.
    TryLater,
}

/// Makes and stores the thumbnail for one version of a file.
fn make(dir: &Path, id: u64, stamp: Stamp, path: &Path, kind: FileKind) -> Made {
    if std::fs::File::open(path).is_err() || std::fs::create_dir_all(dir).is_err() {
        return Made::TryLater;
    }
    let picture = if kind == FileKind::Image { decode_photo(path) } else { None };
    let picture = picture.or_else(|| system::thumbnail(path, (SIZE * 2) as i32));
    let name = base_name(id, stamp);
    remove_older(dir, id, &name);
    let Some(picture) = picture else {
        let _ = std::fs::write(marker_path(dir, id, stamp), b"");
        return Made::NoPreview;
    };
    let out = image_path(dir, id, stamp);
    let partial = dir.join(format!("{name}.part"));
    let stored = fill_square(picture).save_with_format(&partial, ImageFormat::Png).is_ok()
        && std::fs::rename(&partial, &out).is_ok();
    if stored {
        Made::Image(out)
    } else {
        let _ = std::fs::remove_file(&partial);
        Made::TryLater
    }
}

/// Decodes a photo the right way up (phones record the turn separately).
fn decode_photo(path: &Path) -> Option<DynamicImage> {
    let mut decoder = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let orientation = decoder.orientation().ok();
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    if let Some(orientation) = orientation {
        picture.apply_orientation(orientation);
    }
    Some(picture)
}

/// Crops the middle of the picture to a square of `SIZE` pixels.
fn fill_square(picture: DynamicImage) -> RgbaImage {
    let (w, h) = (picture.width().max(1), picture.height().max(1));
    let short = w.min(h);
    // Shrink large pictures quickly first, so the careful filter only works
    // on a small one.
    let picture = if short > SIZE * 2 {
        let scale = (SIZE * 2) as f64 / short as f64;
        let size = |n: u32| ((n as f64 * scale).round() as u32).max(1);
        picture.thumbnail_exact(size(w), size(h))
    } else {
        picture
    };
    picture.resize_to_fill(SIZE, SIZE, FilterType::Lanczos3).to_rgba8()
}

/// What this session knows about one download's thumbnail.
enum Known {
    Ready(PathBuf),
    Waiting,
    Missing,
}

struct Job {
    id: u64,
    path: PathBuf,
    kind: FileKind,
}

/// Off the window's thread: the file's version, the cache's answer for it, and a new
/// thumbnail only when the cache has none.
fn find_or_make(dir: &Path, job: &Job) -> Made {
    let Some(stamp) = Stamp::of(&job.path) else { return Made::TryLater };
    match lookup(dir, job.id, stamp) {
        Cached::Image(path) => Made::Image(path),
        Cached::NoPreview => Made::NoPreview,
        Cached::Unknown => make(dir, job.id, stamp, &job.path, job.kind),
    }
}

/// The thumbnails of this session, kept app-wide.
struct Thumbs {
    dir: PathBuf,
    /// By download: the file the thumbnail is made from, and what is known about it.
    known: HashMap<u64, (PathBuf, Known)>,
    queue: VecDeque<Job>,
    busy: bool,
}

impl Global for Thumbs {}

/// Sets up the cache in `<data_dir>/thumbs`.
pub fn init(data_dir: &Path, cx: &mut App) {
    cx.set_global(Thumbs { dir: data_dir.join("thumbs"), known: HashMap::new(), queue: VecDeque::new(), busy: false });
}

/// The thumbnail to show for a row, once it is ready. The first time a
/// finished file is seen this queues a look in the cache, and a new
/// thumbnail if there is none yet, both off the window's thread.
pub fn for_row(d: &DownloadSnapshot, cx: &mut App) -> Option<PathBuf> {
    // A picture from where the download came from (a video's thumbnail) works for every
    // format on every system, so it is used whenever there is one, except while the
    // downloading tile shows.
    let busy = matches!(d.state, DownloadState::Connecting | DownloadState::Downloading);
    let (source, kind) = match &d.preview {
        Some(picture) if !busy => (picture.clone(), FileKind::Image),
        _ if wanted(d.kind, &d.state) => (d.path.clone(), d.kind),
        _ => return None,
    };
    if !cx.has_global::<Thumbs>() {
        return None;
    }
    let id = d.id.0;
    let thumbs = cx.global_mut::<Thumbs>();
    if let Some((seen, known)) = thumbs.known.get(&id) {
        if *seen == source {
            return match known {
                Known::Ready(path) => Some(path.clone()),
                Known::Waiting | Known::Missing => None,
            };
        }
    }
    // First sight: the file and the cache are looked at off the window's thread (a file
    // on a sleeping or network drive must not hold up drawing the list).
    thumbs.known.insert(id, (source.clone(), Known::Waiting));
    thumbs.queue.push_back(Job { id, path: source, kind });
    pump(cx);
    None
}

/// Starts the next queued thumbnail unless one is already being made.
fn pump(cx: &mut App) {
    let thumbs = cx.global_mut::<Thumbs>();
    if thumbs.busy {
        return;
    }
    let Some(job) = thumbs.queue.pop_front() else { return };
    thumbs.busy = true;
    let dir = thumbs.dir.clone();
    cx.spawn(async move |cx| {
        let (id, source) = (job.id, job.path.clone());
        let made = cx
            .background_executor()
            .spawn(async move { find_or_make(&dir, &job) })
            .await;
        cx.update(|cx| {
            let thumbs = cx.global_mut::<Thumbs>();
            thumbs.busy = false;
            let known = match made {
                Made::Image(path) => Known::Ready(path),
                Made::NoPreview | Made::TryLater => Known::Missing,
            };
            thumbs.known.insert(id, (source, known));
            cx.refresh_windows();
            pump(cx);
        });
    })
    .detach();
}

/// Windows: the Shell's thumbnail for any file that has one (videos, PDFs,
/// photos in formats the decoder above does not read, music cover art).
#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt as _;
    use std::path::Path;
    use std::ptr::null_mut;

    use image::{DynamicImage, RgbaImage};
    use windows_sys::Win32::Foundation::SIZE;
    use windows_sys::Win32::Graphics::Gdi::{
        BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, GetObjectW, HBITMAP,
        ReleaseDC,
    };
    use windows_sys::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows_sys::Win32::UI::Shell::{SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY};
    use windows_sys::core::{GUID, HRESULT};

    /// IShellItemImageFactory, which windows-sys names nowhere.
    const IID_SHELL_ITEM_IMAGE_FACTORY: GUID = GUID::from_u128(0xbcc18b79_ba16_442f_80c4_8a59c30c463b);

    /// The interface's method table: IUnknown's three methods, then GetImage.
    #[repr(C)]
    struct FactoryMethods {
        _query_interface: usize,
        _add_ref: usize,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        get_image: unsafe extern "system" fn(*mut c_void, SIZE, i32, *mut HBITMAP) -> HRESULT,
    }

    /// The thumbnail Explorer would show for the file, at least `side`
    /// pixels on its shorter edge where the file allows. Icons don't count.
    pub fn thumbnail(path: &Path, side: i32) -> Option<DynamicImage> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: COM is set up for this thread for the duration of the call
        // and released after; a thread that already has COM keeps its own.
        unsafe {
            let owns_com = CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) >= 0;
            let picture = from_shell(&wide, side);
            if owns_com {
                CoUninitialize();
            }
            picture
        }
    }

    /// SAFETY: `wide` is a NUL-terminated path; COM is initialised.
    unsafe fn from_shell(wide: &[u16], side: i32) -> Option<DynamicImage> {
        let mut factory: *mut c_void = null_mut();
        let hr = unsafe { SHCreateItemFromParsingName(wide.as_ptr(), null_mut(), &IID_SHELL_ITEM_IMAGE_FACTORY, &mut factory) };
        if hr < 0 || factory.is_null() {
            return None;
        }
        // SAFETY: a COM object starts with a pointer to its method table,
        // laid out as `FactoryMethods` for IShellItemImageFactory.
        let methods = unsafe { &**(factory as *const *const FactoryMethods) };
        let mut bitmap: HBITMAP = null_mut();
        let flags = SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK;
        let hr = unsafe { (methods.get_image)(factory, SIZE { cx: side, cy: side }, flags, &mut bitmap) };
        unsafe { (methods.release)(factory) };
        if hr < 0 || bitmap.is_null() {
            return None;
        }
        let picture = unsafe { read_bitmap(bitmap) };
        unsafe { DeleteObject(bitmap) };
        picture
    }

    /// Copies a bitmap's pixels out as RGBA.
    /// SAFETY: `bitmap` is a live bitmap handle.
    unsafe fn read_bitmap(bitmap: HBITMAP) -> Option<DynamicImage> {
        let mut info: BITMAP = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<BITMAP>() as i32;
        if unsafe { GetObjectW(bitmap, size, (&mut info as *mut BITMAP).cast()) } == 0 {
            return None;
        }
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut header: BITMAPINFO = unsafe { std::mem::zeroed() };
        header.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            // Negative: rows from the top down.
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            // BI_RGB: plain pixels.
            biCompression: 0,
            ..unsafe { std::mem::zeroed() }
        };
        let mut pixels = vec![0u8; w as usize * h as usize * 4];
        let dc = unsafe { GetDC(null_mut()) };
        let lines = unsafe { GetDIBits(dc, bitmap, 0, h as u32, pixels.as_mut_ptr().cast(), &mut header, DIB_RGB_COLORS) };
        unsafe { ReleaseDC(null_mut(), dc) };
        if lines == 0 {
            return None;
        }
        // The pixels are BGRA with premultiplied alpha; a bitmap without
        // alpha leaves it at zero everywhere.
        let no_alpha = pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for p in pixels.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            if no_alpha {
                p[3] = 255;
            } else if p[3] > 0 && p[3] < 255 {
                let a = p[3] as u32;
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        RgbaImage::from_raw(w as u32, h as u32, pixels).map(DynamicImage::ImageRgba8)
    }
}

/// macOS: Quick Look (QLThumbnailGenerator) will give videos and documents
/// their thumbnails here. Until then only photos get one, and other files
/// keep their tile.
#[cfg(target_os = "macos")]
mod system {
    use std::path::Path;

    use image::DynamicImage;

    pub fn thumbnail(_: &Path, _: i32) -> Option<DynamicImage> {
        None
    }
}

/// Elsewhere only photos get a thumbnail.
#[cfg(not(any(windows, target_os = "macos")))]
mod system {
    use std::path::Path;

    use image::DynamicImage;

    pub fn thumbnail(_: &Path, _: i32) -> Option<DynamicImage> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder of its own for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rustium-thumbs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A 300 x 200 photo with a gradient, saved as a JPEG.
    fn photo(path: &Path) {
        let picture = image::RgbImage::from_fn(300, 200, |x, y| image::Rgb([x as u8, y as u8, 160]));
        picture.save_with_format(path, ImageFormat::Jpeg).unwrap();
    }

    #[test]
    fn names_follow_the_file_version() {
        let stamp = Stamp { len: 500, modified: 16 };
        assert_eq!(base_name(42, stamp), "42-1f4-10");
        let dir = Path::new("cache");
        assert_eq!(image_path(dir, 42, stamp), dir.join("42-1f4-10.png"));
        assert_eq!(marker_path(dir, 42, stamp), dir.join("42-1f4-10.none"));
    }

    #[test]
    fn the_stamp_changes_with_the_file() {
        let dir = scratch("stamp");
        let file = dir.join("a.bin");
        std::fs::write(&file, b"one").unwrap();
        let first = Stamp::of(&file).unwrap();
        std::fs::write(&file, b"one more").unwrap();
        assert_ne!(Stamp::of(&file).unwrap(), first);
        assert_eq!(Stamp::of(&dir), None, "folders have no thumbnail");
        assert_eq!(Stamp::of(&dir.join("missing.jpg")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_cache_finds_images_and_markers() {
        let dir = scratch("lookup");
        let stamp = Stamp { len: 1, modified: 2 };
        assert_eq!(lookup(&dir, 7, stamp), Cached::Unknown);
        std::fs::write(marker_path(&dir, 7, stamp), b"").unwrap();
        assert_eq!(lookup(&dir, 7, stamp), Cached::NoPreview);
        std::fs::write(image_path(&dir, 7, stamp), b"png").unwrap();
        assert_eq!(lookup(&dir, 7, stamp), Cached::Image(image_path(&dir, 7, stamp)));
        assert_eq!(lookup(&dir, 8, stamp), Cached::Unknown, "another download has its own entry");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_finished_files_that_can_have_a_preview_are_wanted() {
        let done = DownloadState::Completed;
        for kind in [FileKind::Image, FileKind::Video, FileKind::Document, FileKind::Music] {
            assert!(wanted(kind, &done), "{kind:?}");
        }
        for kind in [FileKind::Archive, FileKind::Program, FileKind::Other] {
            assert!(!wanted(kind, &done), "{kind:?}");
        }
        assert!(!wanted(FileKind::Image, &DownloadState::Downloading), "active downloads keep their animation");
        assert!(!wanted(FileKind::Video, &DownloadState::Paused));
    }

    #[test]
    fn a_photo_becomes_a_square_thumbnail() {
        let dir = scratch("photo");
        let file = dir.join("coast.jpg");
        photo(&file);
        let cache = dir.join("thumbs");
        let stamp = Stamp::of(&file).unwrap();
        let Made::Image(out) = make(&cache, 3, stamp, &file, FileKind::Image) else { panic!("no thumbnail made") };
        let stored = image::open(&out).unwrap();
        assert_eq!((stored.width(), stored.height()), (SIZE, SIZE));
        assert_eq!(lookup(&cache, 3, stamp), Cached::Image(out));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_version_replaces_the_old_thumbnail() {
        let dir = scratch("replace");
        let file = dir.join("road.jpg");
        let cache = dir.join("thumbs");
        photo(&file);
        let old = Stamp::of(&file).unwrap();
        assert!(matches!(make(&cache, 5, old, &file, FileKind::Image), Made::Image(_)));
        std::fs::write(marker_path(&cache, 6, old), b"").unwrap();
        // The file changes: it grows a little.
        let mut bytes = std::fs::read(&file).unwrap();
        bytes.extend_from_slice(&[0; 64]);
        std::fs::write(&file, bytes).unwrap();
        let new = Stamp::of(&file).unwrap();
        assert_ne!(new, old);
        assert!(matches!(make(&cache, 5, new, &file, FileKind::Image), Made::Image(_)));
        assert_eq!(lookup(&cache, 5, old), Cached::Unknown, "the old version is gone");
        assert!(matches!(lookup(&cache, 5, new), Cached::Image(_)));
        assert_eq!(lookup(&cache, 6, old), Cached::NoPreview, "other downloads are left alone");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn files_without_a_preview_are_remembered() {
        let dir = scratch("none");
        let file = dir.join("notes.rustium-test");
        std::fs::write(&file, b"no picture in here").unwrap();
        let cache = dir.join("thumbs");
        let stamp = Stamp::of(&file).unwrap();
        assert_eq!(make(&cache, 9, stamp, &file, FileKind::Document), Made::NoPreview);
        assert_eq!(lookup(&cache, 9, stamp), Cached::NoPreview);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_files_are_tried_again_later() {
        let dir = scratch("later");
        let cache = dir.join("thumbs");
        let stamp = Stamp { len: 10, modified: 20 };
        assert_eq!(make(&cache, 11, stamp, &dir.join("gone.jpg"), FileKind::Image), Made::TryLater);
        assert_eq!(lookup(&cache, 11, stamp), Cached::Unknown, "nothing is remembered");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wide_pictures_are_cropped_from_the_middle() {
        // Left third red, middle third green, right third blue.
        let picture = image::RgbImage::from_fn(900, 300, |x, _| match x / 300 {
            0 => image::Rgb([255, 0, 0]),
            1 => image::Rgb([0, 255, 0]),
            _ => image::Rgb([0, 0, 255]),
        });
        let square = fill_square(DynamicImage::ImageRgb8(picture));
        assert_eq!(square.dimensions(), (SIZE, SIZE));
        let middle = square.get_pixel(SIZE / 2, SIZE / 2);
        assert!(middle[1] > 200 && middle[0] < 60 && middle[2] < 60, "{middle:?}");
    }

    #[cfg(windows)]
    #[test]
    fn windows_gives_the_shell_thumbnail() {
        let dir = scratch("shell");
        let file = dir.join("shell.png");
        image::RgbImage::from_fn(200, 200, |x, y| image::Rgb([x as u8, y as u8, 90]))
            .save_with_format(&file, ImageFormat::Png)
            .unwrap();
        let picture = system::thumbnail(&file, 96).expect("the shell has a thumbnail for a PNG");
        assert!(picture.width() > 0 && picture.height() > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
