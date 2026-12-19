//! Puts a picture on the clipboard, ready to paste into a post or a chat. On Windows GPUI only
//! writes the "PNG" format, which browsers and newer apps read; Paint and many older programs
//! read only a bitmap (CF_DIB), so both go on. On a Mac the pasteboard takes the PNG as it is.

use gpui_kit::*;

/// Copies `png` (a PNG file's bytes) to the clipboard.
pub fn copy_png(png: &[u8], cx: &mut App) -> anyhow::Result<()> {
    #[cfg(windows)]
    {
        let _ = cx;
        win::copy(png)
    }
    #[cfg(not(windows))]
    {
        cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, png.to_vec())));
        Ok(())
    }
}

/// A bitmap as Windows' CF_DIB holds it: a BITMAPINFOHEADER, then the rows bottom up, each
/// pixel blue, green, red and a spare byte.
#[cfg_attr(not(windows), allow(dead_code))]
fn dib(png: &[u8]) -> anyhow::Result<Vec<u8>> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)?.to_rgba8();
    let (w, h) = image.dimensions();
    let mut out = Vec::with_capacity(40 + (w * h * 4) as usize);
    for (value, bytes) in [
        (40u32, 4),   // header size
        (w, 4),       // width
        (h, 4),       // height: positive, so the rows run bottom up
        (1, 2),       // planes
        (32, 2),      // bits a pixel
        (0, 4),       // BI_RGB, not compressed
        (w * h * 4, 4),
        (2835, 4),    // 72 dots an inch, both ways
        (2835, 4),
        (0, 4),
        (0, 4),
    ] {
        out.extend_from_slice(&value.to_le_bytes()[..bytes]);
    }
    for row in image.rows().rev() {
        for p in row {
            out.extend_from_slice(&[p[2], p[1], p[0], 0]);
        }
    }
    Ok(out)
}

#[cfg(windows)]
mod win {
    use std::time::Duration;

    use anyhow::{anyhow, bail};
    use windows_sys::Win32::Foundation::{GlobalFree, HANDLE};
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows_sys::Win32::System::Ole::CF_DIB;

    pub fn copy(png: &[u8]) -> anyhow::Result<()> {
        let dib = super::dib(png)?;
        let name: Vec<u16> = "PNG".encode_utf16().chain([0]).collect();
        // SAFETY: plain clipboard calls; the clipboard is closed again whatever happens, and
        // each memory block is freed unless the clipboard took it.
        unsafe {
            let png_format = RegisterClipboardFormatW(name.as_ptr());
            // Another program may hold the clipboard for a moment.
            let mut opened = false;
            for _ in 0..10 {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            if !opened {
                bail!("Another program is using the clipboard");
            }
            let result = (|| {
                if EmptyClipboard() == 0 {
                    bail!("The clipboard could not be cleared");
                }
                if png_format != 0 {
                    put(png_format, png)?;
                }
                put(u32::from(CF_DIB), &dib)
            })();
            CloseClipboard();
            result
        }
    }

    /// Hands a copy of `bytes` to the clipboard as `format`. The clipboard must be open.
    fn put(format: u32, bytes: &[u8]) -> anyhow::Result<()> {
        // SAFETY: the block is `bytes.len()` long and locked while it is written.
        unsafe {
            let block = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
            if block.is_null() {
                return Err(anyhow!("Not enough memory for the picture"));
            }
            let to = GlobalLock(block);
            if to.is_null() {
                GlobalFree(block);
                return Err(anyhow!("Not enough memory for the picture"));
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), to.cast::<u8>(), bytes.len());
            GlobalUnlock(block);
            if SetClipboardData(format, block as HANDLE).is_null() {
                GlobalFree(block);
                return Err(anyhow!("The clipboard did not take the picture"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_bitmap_runs_bottom_up_in_blue_green_red() {
        let mut img = image::RgbaImage::new(2, 2);
        img.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        img.put_pixel(0, 1, image::Rgba([0, 0, 255, 255]));
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let dib = super::dib(&png).unwrap();
        assert_eq!(dib.len(), 40 + 16);
        assert_eq!(&dib[0..4], &40u32.to_le_bytes());
        // The bottom row (blue at the left) comes first.
        assert_eq!(&dib[40..44], &[255, 0, 0, 0]);
        // Then the top row (red at the left).
        assert_eq!(&dib[48..52], &[0, 0, 255, 0]);
    }
}
