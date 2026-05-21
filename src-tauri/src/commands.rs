use crate::deepseek::DeepSeekClient;
use crate::history::HistoryStore;
use crate::ocr;
use crate::settings::{get_api_key, load_settings, save_settings, AppSettings};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{Manager, Url, WebviewUrl, WebviewWindowBuilder};

pub struct AppState {
    pub history: Arc<Mutex<HistoryStore>>,
    pub captured_screen: Arc<Mutex<Option<String>>>,
    pub frontend_base_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslationData {
    pub source_text: String,
    pub target_text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub mode: String,
    pub image_b64: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ScreenshotRequest {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub image_b64: Option<String>,
}

fn url_encode(s: &str) -> String {
    let mut encoded = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b' ' => {
                if byte == b' ' {
                    encoded.push('+');
                } else {
                    encoded.push(byte as char);
                }
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

#[tauri::command]
pub async fn translate_screenshot(
    state: tauri::State<'_, AppState>,
    request: ScreenshotRequest,
) -> Result<TranslationData, String> {
    let settings = load_settings();
    let api_key = get_api_key().map_err(|_| "No API key configured.")?;
    let b64_engine = base64::engine::general_purpose::STANDARD;

    let (ocr_text, image_b64) = if let Some(ref img_b64) = request.image_b64 {
        // Use the screenshot captured by frontend, crop from it
        let img_bytes = b64_engine.decode(img_b64).map_err(|e| format!("Base64 decode: {}", e))?;
        let full_img = image::load_from_memory(&img_bytes).map_err(|e| format!("Load image: {}", e))?;
        let cropped = full_img.crop_imm(request.x as u32, request.y as u32, request.width, request.height);

        let mut png_bytes: Vec<u8> = Vec::new();
        cropped.write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .map_err(|e| format!("PNG encode: {}", e))?;
        let img_b64 = b64_engine.encode(&png_bytes);

        let text = ocr::extract_text(&cropped)?;
        (text, img_b64)
    } else {
        // Fallback: capture from screen (legacy path)
        let img = crate::capture::capture_screen()?;
        let cropped = img.crop_imm(request.x as u32, request.y as u32, request.width, request.height);

        let mut png_bytes: Vec<u8> = Vec::new();
        cropped.write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .map_err(|e| format!("PNG encode: {}", e))?;
        let img_b64 = b64_engine.encode(&png_bytes);

        let text = ocr::extract_text(&cropped)?;
        (text, img_b64)
    };

    let client = DeepSeekClient::new(api_key);
    let result = client.translate(&ocr_text, &settings.target_lang).await?;

    {
        let history = state.history.lock().map_err(|e| e.to_string())?;
        history.save(&ocr_text, &result.translated_text, &result.source_lang, &result.target_lang, "screenshot", Some(&image_b64))
            .map_err(|e| format!("Save: {}", e))?;
        history.prune(settings.history_limit).map_err(|e| format!("Prune: {}", e))?;
    }

    Ok(TranslationData {
        source_text: ocr_text,
        target_text: result.translated_text,
        source_lang: result.source_lang,
        target_lang: result.target_lang,
        mode: "screenshot".to_string(),
        image_b64: Some(image_b64),
    })
}

#[tauri::command]
pub async fn translate_selection(
    state: tauri::State<'_, AppState>,
    text: String,
) -> Result<TranslationData, String> {
    let settings = load_settings();
    let api_key = get_api_key().map_err(|_| "No API key configured.")?;
    let client = DeepSeekClient::new(api_key);
    let result = client.translate(&text, &settings.target_lang).await?;

    {
        let history = state.history.lock().map_err(|e| e.to_string())?;
        history.save(&text, &result.translated_text, &result.source_lang, &result.target_lang, "selection", None)
            .map_err(|e| format!("Save: {}", e))?;
        history.prune(settings.history_limit).map_err(|e| format!("Prune: {}", e))?;
    }

    Ok(TranslationData {
        source_text: text,
        target_text: result.translated_text,
        source_lang: result.source_lang,
        target_lang: result.target_lang,
        mode: "selection".to_string(),
        image_b64: None,
    })
}

#[tauri::command]
pub async fn capture_full_screen() -> Result<String, String> {
    let b64_engine = base64::engine::general_purpose::STANDARD;
    let img = crate::capture::capture_screen()?;
    let mut png_data: Vec<u8> = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png_data), image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode: {}", e))?;
    Ok(b64_engine.encode(&png_data))
}

#[tauri::command]
pub fn get_history(state: tauri::State<'_, AppState>, limit: u32, offset: u32) -> Result<Vec<crate::history::HistoryEntry>, String> {
    let history = state.history.lock().map_err(|e| e.to_string())?;
    history.list(limit, offset).map_err(|e| format!("List: {}", e))
}

#[tauri::command]
pub fn get_history_count(state: tauri::State<'_, AppState>) -> Result<u32, String> {
    let history = state.history.lock().map_err(|e| e.to_string())?;
    history.count().map_err(|e| format!("Count: {}", e))
}

#[tauri::command]
pub fn load_settings_cmd() -> Result<AppSettings, String> {
    Ok(load_settings())
}

#[tauri::command]
pub fn save_settings_cmd(settings: AppSettings) -> Result<(), String> {
    save_settings(&settings)
}

#[tauri::command]
pub fn get_api_key_cmd() -> Result<String, String> {
    get_api_key()
}

#[tauri::command]
pub fn set_api_key_cmd(api_key: String) -> Result<(), String> {
    crate::settings::set_api_key(&api_key)
}

#[tauri::command]
pub fn get_captured_screen(state: tauri::State<'_, AppState>) -> Result<Option<String>, String> {
    let screen = state.captured_screen.lock().map_err(|e| e.to_string())?;
    Ok(screen.clone())
}

#[tauri::command]
pub async fn close_popup_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("popup") {
        let _ = w.minimize();
    }
    if let Some(w) = app.get_webview_window("region-selector") {
        let _ = w.minimize();
    }
    Ok(())
}

#[tauri::command]
pub async fn open_popup_window(app: tauri::AppHandle, data: TranslationData) -> Result<(), String> {
    let base_url = app.state::<AppState>().frontend_base_url.clone();
    let query = format!(
        "sourceText={}&targetText={}&sourceLang={}&targetLang={}&mode={}&imageB64={}",
        url_encode(&data.source_text),
        url_encode(&data.target_text),
        url_encode(&data.source_lang),
        url_encode(&data.target_lang),
        url_encode(&data.mode),
        url_encode(&data.image_b64.as_deref().unwrap_or("")),
    );
    let url_str = format!("{}/index.html?view=popup&{}", base_url, query);
    if let Some(w) = app.get_webview_window("region-selector") { let _ = w.minimize(); }
    if let Some(w) = app.get_webview_window("popup") { w.hide().ok(); let _ = w.close(); }
    WebviewWindowBuilder::new(&app, "popup", WebviewUrl::External(Url::parse(&url_str).unwrap()))
        .title("Translation Result")
        .inner_size(480.0, 400.0)
        .decorations(false)
        .always_on_top(true)
        .resizable(true)
        .build()
        .map_err(|e| format!("Window: {}", e))?;
    Ok(())
}
