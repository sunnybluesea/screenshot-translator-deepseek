use arboard::Clipboard;
use image::{DynamicImage, RgbaImage};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub fn capture_screen() -> Result<DynamicImage, String> {
    let mut clipboard = Clipboard::new().map_err(|e| format!("Clipboard: {}", e))?;
    let _ = clipboard.clear();

    // Win+PrintScreen: captures full desktop to clipboard + Pictures folder
    // Does NOT open Snipping Tool UI (unlike plain PrintScreen on Win11)
    unsafe {
        keybd_event(0x5Bu8, 0, KEYBD_EVENT_FLAGS(0), 0); // VK_LWIN down
        keybd_event(0x2Cu8, 0, KEYEVENTF_EXTENDEDKEY, 0); // VK_SNAPSHOT down
        keybd_event(0x2Cu8, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0); // VK_SNAPSHOT up
        keybd_event(0x5Bu8, 0, KEYEVENTF_KEYUP, 0); // VK_LWIN up
    }

    // Retry up to 4 times with increasing delays (clipboard may not be ready immediately)
    let delays = [600, 400, 400, 400];
    let mut last_err = String::new();
    for (i, &delay_ms) in delays.iter().enumerate() {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        match clipboard.get_image() {
            Ok(img_data) => {
                if img_data.bytes.is_empty() || img_data.width == 0 || img_data.height == 0 {
                    last_err = "empty image".to_string();
                    continue;
                }
                let mut rgba = img_data.bytes.to_vec();
                for chunk in rgba.chunks_exact_mut(4) {
                    chunk.swap(0, 2);
                }
                return RgbaImage::from_raw(img_data.width as u32, img_data.height as u32, rgba)
                    .map(DynamicImage::ImageRgba8)
                    .ok_or_else(|| "Failed to create image from raw pixels".to_string());
            }
            Err(e) => {
                last_err = format!("attempt {}: {}", i + 1, e);
            }
        }
    }
    Err(last_err)
}
