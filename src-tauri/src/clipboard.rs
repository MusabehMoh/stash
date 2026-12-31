//! The Windows clipboard: reports what is copied, and puts clips back.

use crate::privacy::{is_private, Markers};
use crate::store::Content;
use arboard::{Clipboard, ImageData};
use std::borrow::Cow;
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_UNICODETEXT};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CLIPBOARDUPDATE,
};

/// Larger pictures are skipped before the costly step of compressing them.
const MAX_RAW_IMAGE_BYTES: usize = 256 * 1024 * 1024;

/// The clipboard's sequence number after CopyLoot last wrote to it, so that CopyLoot
/// does not record its own pastes.
static OWN_CHANGE: Mutex<u32> = Mutex::new(0);

/// Calls `on_copy` with everything the user copies, except what was marked private.
pub fn watch(on_copy: impl Fn(Content) + Send + 'static) {
    std::thread::spawn(move || {
        // A window that is never shown: Windows posts clipboard changes to its queue.
        let listening = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("CopyLoot clipboard listener"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
            .and_then(|window| AddClipboardFormatListener(window))
        };
        if let Err(error) = listening {
            eprintln!("CopyLoot cannot watch the clipboard: {error}");
            return;
        }
        let mut message = MSG::default();
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
            if message.message == WM_CLIPBOARDUPDATE {
                if let Some(content) = read_new_copy() {
                    on_copy(content);
                }
            }
            unsafe { DispatchMessageW(&message) };
        }
    });
}

/// Puts a clip on the clipboard.
pub fn write(content: &Content) -> Result<(), String> {
    let mut own_change = OWN_CHANGE.lock().unwrap();
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    match content {
        Content::Text(text) => clipboard.set_text(text.as_str()),
        Content::Image { png, .. } => clipboard.set_image(decode(png)?),
    }
    .map_err(|e| e.to_string())?;
    *own_change = unsafe { GetClipboardSequenceNumber() };
    Ok(())
}

fn read_new_copy() -> Option<Content> {
    // The app that copied may still hold the clipboard, so try more than once.
    for attempt in 0..4 {
        std::thread::sleep(Duration::from_millis(attempt * 40));
        let before = sequence_number();
        if before == *OWN_CHANGE.lock().unwrap() {
            return None;
        }
        // Another clipboard tool reading at the same moment can cut this one off. Look again:
        // what stays unreadable is not kept.
        let Some(markers) = markers() else { continue };
        if is_private(&markers) {
            return None;
        }
        let content = read();
        // If something else was copied meanwhile, the privacy check was not about this content.
        if sequence_number() != before {
            continue;
        }
        if content.is_some() {
            return content;
        }
    }
    None
}

fn read() -> Option<Content> {
    let mut clipboard = Clipboard::new().ok()?;
    if has(CF_UNICODETEXT.0.into()) {
        return clipboard.get_text().ok().map(Content::Text);
    }
    if has(CF_DIB.0.into()) || has(CF_DIBV5.0.into()) || has(format(w!("PNG"))) {
        return clipboard.get_image().ok().and_then(encode);
    }
    None
}

fn encode(image: ImageData) -> Option<Content> {
    if image.bytes.len() > MAX_RAW_IMAGE_BYTES {
        return None;
    }
    let (width, height) = (image.width.try_into().ok()?, image.height.try_into().ok()?);
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&image.bytes).ok()?;
    writer.finish().ok()?;
    Some(Content::Image { png, width, height })
}

fn decode(png: &[u8]) -> Result<ImageData<'static>, String> {
    let mut reader =
        png::Decoder::new(std::io::Cursor::new(png)).read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("The image is too large")?;
    let mut bytes = vec![0; size];
    let info = reader.next_frame(&mut bytes).map_err(|e| e.to_string())?;
    Ok(ImageData {
        width: info.width as usize,
        height: info.height as usize,
        bytes: Cow::Owned(bytes),
    })
}

/// `None` if a mark could not be read.
fn markers() -> Option<Markers> {
    let history = format(w!("CanIncludeInClipboardHistory"));
    let history = if has(history) { Some(read_number(history)?) } else { None };
    Some(Markers {
        exclude: has(format(w!("ExcludeClipboardContentFromMonitorProcessing"))),
        viewer_ignore: has(format(w!("Clipboard Viewer Ignore"))),
        history,
    })
}

fn read_number(format: u32) -> Option<u32> {
    unsafe {
        OpenClipboard(None).ok()?;
        let number = GetClipboardData(format).ok().and_then(|handle| {
            let memory = HGLOBAL(handle.0);
            if GlobalSize(memory) < size_of::<u32>() {
                return None;
            }
            let data = GlobalLock(memory) as *const u32;
            let number = (!data.is_null()).then(|| data.read_unaligned());
            let _ = GlobalUnlock(memory);
            number
        });
        let _ = CloseClipboard();
        number
    }
}

fn format(name: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(name) }
}

fn has(format: u32) -> bool {
    unsafe { IsClipboardFormatAvailable(format) }.is_ok()
}

fn sequence_number() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}
