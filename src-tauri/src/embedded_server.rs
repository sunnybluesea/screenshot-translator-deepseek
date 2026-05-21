use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use base64::Engine;
use serde::Deserialize;

use crate::capture;
use crate::commands::{ScreenshotRequest, TranslationData};
use crate::deepseek::DeepSeekClient;
use crate::history::HistoryStore;
use crate::ocr;
use crate::settings;

// Frontend assets embedded at compile time (stable filenames from Vite config)
const INDEX_HTML: &[u8] = include_bytes!("../../dist/index.html");
const FAVICON_SVG: &[u8] = include_bytes!("../../dist/favicon.svg");
const ICONS_SVG: &[u8] = include_bytes!("../../dist/icons.svg");
const INDEX_JS: &[u8] = include_bytes!("../../dist/assets/index.js");
const INDEX_CSS: &[u8] = include_bytes!("../../dist/assets/index.css");

pub enum WindowAction {
    OpenPopup(String),          // JSON of TranslationData
    OpenTranslateWindow,        // close existing translate window + create new one
    MinimizeWindow(String),     // window label
    CloseWindow(String),        // window label — fully destroy the window
    ShowWindow(String),         // window label — make visible + focus
}

pub struct SharedState {
    pub history: Arc<Mutex<HistoryStore>>,
    pub window_tx: mpsc::UnboundedSender<WindowAction>,
}

fn get_asset(path: &str) -> Option<(&'static [u8], &'static str)> {
    match path {
        "" | "index.html" => Some((INDEX_HTML, "text/html; charset=utf-8")),
        "favicon.svg" => Some((FAVICON_SVG, "image/svg+xml")),
        "icons.svg" => Some((ICONS_SVG, "image/svg+xml")),
        "assets/index.js" => Some((INDEX_JS, "application/javascript; charset=utf-8")),
        "assets/index.css" => Some((INDEX_CSS, "text/css; charset=utf-8")),
        _ => None,
    }
}

fn ok_response(data: &[u8], mime: &str) -> Vec<u8> {
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        mime, data.len()
    );
    let mut v = hdr.into_bytes();
    v.extend_from_slice(data);
    v
}

fn binary_response(data: &[u8], mime: &str) -> Vec<u8> {
    ok_response(data, mime)
}

fn json_ok(json: &str) -> Vec<u8> {
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
        json.len(), json
    );
    hdr.into_bytes()
}

fn error_response(status: u16, message: &str) -> Vec<u8> {
    let body = format!("{{\"error\":\"{}\"}}", message.replace('"', "\\\""));
    let hdr = format!(
        "HTTP/1.1 {} \r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
        status, body.len(), body
    );
    hdr.into_bytes()
}

fn cors_preflight() -> Vec<u8> {
    "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n".to_string().into_bytes()
}

pub fn start_server(state: Arc<SharedState>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind embedded HTTP server");
    let port = listener.local_addr().unwrap().port();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        for stream in listener.incoming() {
            if let Ok(mut stream) = stream {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
                let mut buf = vec![0u8; 32 * 1024 * 1024]; // 32MB for screenshot uploads
                if let Ok(n) = stream.read(&mut buf) {
                    if n == 0 {
                        continue;
                    }
                    let request = String::from_utf8_lossy(&buf[..n]);
                    let method_path = request
                        .lines()
                        .next()
                        .unwrap_or("unknown");
                    eprintln!(
                        "[http-server] {} ({} bytes body)",
                        method_path,
                        request.find("\r\n\r\n").map_or(0, |p| n.saturating_sub(p + 4))
                    );
                    let response = handle_request(&request, &state, &rt);
                    let _ = stream.write_all(&response);
                }
            }
        }
    });

    port
}

fn handle_request(request: &str, state: &Arc<SharedState>, rt: &tokio::runtime::Runtime) -> Vec<u8> {
    let mut lines = request.lines();
    let first_line = match lines.next() {
        Some(l) => l,
        None => return error_response(400, "Bad request"),
    };

    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return error_response(400, "Bad request");
    }

    let method = parts[0];
    let path = parts[1];

    let body = if let Some(pos) = request.find("\r\n\r\n") {
        &request[pos + 4..]
    } else {
        ""
    };

    let clean_path = path.split('?').next().unwrap_or("/");

    // Direct PNG serving endpoint — bypasses base64/Blob entirely
    if clean_path == "/captured_image.png" && method == "GET" {
        if let Some(ref png) = *crate::PRE_CAPTURE_PNG.lock().unwrap() {
            return binary_response(png, "image/png");
        }
        return error_response(404, "No captured image");
    }

    if clean_path.starts_with("/api/") {
        if method == "OPTIONS" {
            return cors_preflight();
        }
        if method != "POST" {
            return error_response(405, "Method not allowed");
        }
        let cmd = clean_path.trim_start_matches("/api/");
        return handle_api(cmd, body, state, rt);
    }

    if method != "GET" && method != "HEAD" {
        return error_response(405, "Method not allowed");
    }

    let file_path = clean_path.trim_start_matches('/');
    if let Some((data, mime)) = get_asset(file_path) {
        return if method == "HEAD" {
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
                mime, data.len()
            );
            hdr.into_bytes()
        } else {
            ok_response(data, mime)
        };
    }

    // SPA fallback: serve index.html for unknown paths
    ok_response(INDEX_HTML, "text/html; charset=utf-8")
}

fn handle_api(
    cmd: &str,
    body: &str,
    state: &Arc<SharedState>,
    rt: &tokio::runtime::Runtime,
) -> Vec<u8> {
    match cmd {
        "load_settings" => {
            let s = settings::load_settings();
            json_ok(&serde_json::to_string(&s).unwrap_or_default())
        }
        "save_settings" => match serde_json::from_str::<settings::AppSettings>(body) {
            Ok(s) => match settings::save_settings(&s) {
                Ok(()) => json_ok("{\"ok\":true}"),
                Err(e) => error_response(500, &e),
            },
            Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
        },
        "get_api_key" => match settings::get_api_key() {
            Ok(key) => json_ok(&serde_json::to_string(&key).unwrap_or_default()),
            Err(_) => json_ok("\"\""),
        },
        "set_api_key" => {
            #[derive(Deserialize)]
            struct ApiKeyReq {
                api_key: String,
            }
            match serde_json::from_str::<ApiKeyReq>(body) {
                Ok(req) => match settings::set_api_key(&req.api_key) {
                    Ok(()) => json_ok("{\"ok\":true}"),
                    Err(e) => error_response(500, &e),
                },
                Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
            }
        }
        "get_history" => {
            #[derive(Deserialize)]
            struct HistoryReq {
                limit: u32,
                offset: u32,
            }
            match serde_json::from_str::<HistoryReq>(body) {
                Ok(req) => {
                    let h = state.history.lock().unwrap();
                    match h.list(req.limit, req.offset) {
                        Ok(entries) => {
                            json_ok(&serde_json::to_string(&entries).unwrap_or_default())
                        }
                        Err(e) => error_response(500, &format!("List: {}", e)),
                    }
                }
                Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
            }
        }
        "get_history_count" => {
            let h = state.history.lock().unwrap();
            match h.count() {
                Ok(c) => json_ok(&serde_json::to_string(&c).unwrap_or_default()),
                Err(e) => error_response(500, &format!("Count: {}", e)),
            }
        }
        "capture_full_screen" => match capture::capture_screen() {
            Ok(img) => {
                let mut png_bytes: Vec<u8> = Vec::new();
                match img.write_to(
                    &mut std::io::Cursor::new(&mut png_bytes),
                    image::ImageFormat::Png,
                ) {
                    Ok(()) => {
                        // Store raw PNG for direct HTTP serving
                        if let Ok(mut p) = crate::PRE_CAPTURE_PNG.lock() {
                            *p = Some(png_bytes.clone());
                        }
                        let b64 =
                            base64::engine::general_purpose::STANDARD.encode(&png_bytes);
                        // Also update base64 cache
                        if let Ok(mut c) = crate::PRE_CAPTURE.lock() {
                            *c = Some(b64.clone());
                        }
                        json_ok(&serde_json::to_string(&b64).unwrap_or_default())
                    }
                    Err(e) => error_response(500, &format!("PNG encode: {}", e)),
                }
            }
            Err(e) => error_response(500, &e),
        },
        "get_captured_screen" => {
            let b64 = crate::PRE_CAPTURE.lock().unwrap().clone();
            json_ok(&serde_json::to_string(&b64).unwrap_or_default())
        }
        "translate_screenshot" => {
            let body_owned = body.to_string();
            let state_clone = state.clone();
            match rt.block_on(async {
                handle_translate_screenshot(&body_owned, &state_clone).await
            }) {
                Ok(data) => json_ok(&serde_json::to_string(&data).unwrap_or_default()),
                Err(e) => error_response(500, &e),
            }
        }
        "translate_selection" => {
            #[derive(Deserialize)]
            struct SelectionReq {
                text: String,
            }
            let text = match serde_json::from_str::<SelectionReq>(body) {
                Ok(req) => req.text,
                Err(e) => return error_response(400, &format!("Invalid JSON: {}", e)),
            };
            let state_clone = state.clone();
            match rt.block_on(async {
                handle_translate_selection(&text, &state_clone).await
            }) {
                Ok(data) => json_ok(&serde_json::to_string(&data).unwrap_or_default()),
                Err(e) => error_response(500, &e),
            }
        }
        "minimize_window" => {
            #[derive(Deserialize)]
            struct MinReq {
                label: String,
            }
            match serde_json::from_str::<MinReq>(body) {
                Ok(req) => {
                    let _ = state
                        .window_tx
                        .send(WindowAction::MinimizeWindow(req.label));
                    json_ok("{\"ok\":true}")
                }
                Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
            }
        }
        "close_window" => {
            #[derive(Deserialize)]
            struct CloseReq {
                label: String,
            }
            match serde_json::from_str::<CloseReq>(body) {
                Ok(req) => {
                    let _ = state
                        .window_tx
                        .send(WindowAction::CloseWindow(req.label));
                    json_ok("{\"ok\":true}")
                }
                Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
            }
        }
        "show_window" => {
            #[derive(Deserialize)]
            struct ShowReq {
                label: String,
            }
            match serde_json::from_str::<ShowReq>(body) {
                Ok(req) => {
                    let _ = state
                        .window_tx
                        .send(WindowAction::ShowWindow(req.label));
                    json_ok("{\"ok\":true}")
                }
                Err(e) => error_response(400, &format!("Invalid JSON: {}", e)),
            }
        }
        "open_popup_window" => {
            let _ = state
                .window_tx
                .send(WindowAction::OpenPopup(body.to_string()));
            json_ok("{\"ok\":true}")
        }
        "open_translate_window" => {
            let _ = state
                .window_tx
                .send(WindowAction::OpenTranslateWindow);
            json_ok("{\"ok\":true}")
        }
        _ => error_response(404, &format!("Unknown API: {}", cmd)),
    }
}

async fn handle_translate_screenshot(
    body: &str,
    state: &Arc<SharedState>,
) -> Result<TranslationData, String> {
    let request: ScreenshotRequest =
        serde_json::from_str(body).map_err(|e| format!("Invalid JSON: {}", e))?;
    let settings = settings::load_settings();
    let api_key = settings::get_api_key().map_err(|_| "No API key configured.".to_string())?;
    let b64_engine = base64::engine::general_purpose::STANDARD;

    // Use pre-captured screen (no network transfer needed).
    // Fall back to request.image_b64, then to a fresh capture.
    let full_b64 = crate::PRE_CAPTURE.lock().unwrap().clone();
    let img_bytes = if let Some(ref b64) = full_b64 {
        b64_engine.decode(b64).ok()
    } else if let Some(ref b64) = request.image_b64 {
        b64_engine.decode(b64).ok()
    } else {
        None
    };

    eprintln!(
        "[translate_screenshot] crop req: x={} y={} w={} h={}",
        request.x, request.y, request.width, request.height
    );

    let (ocr_text, image_b64) = if let Some(bytes) = img_bytes {
        let full_img =
            image::load_from_memory(&bytes).map_err(|e| format!("Load image: {}", e))?;
        eprintln!(
            "[translate_screenshot] image size: {}x{}, crop at ({},{}) {}x{}",
            full_img.width(), full_img.height(),
            request.x, request.y, request.width, request.height
        );
        let cropped = full_img.crop_imm(
            request.x as u32,
            request.y as u32,
            request.width,
            request.height,
        );
        let mut png_bytes: Vec<u8> = Vec::new();
        cropped
            .write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .map_err(|e| format!("PNG encode: {}", e))?;
        let crop_b64 = b64_engine.encode(&png_bytes);

        let text = match ocr::extract_text(&cropped) {
            Ok(t) => t,
            Err(e) => {
                if let Some(dir) = directories::ProjectDirs::from(
                    "com", "screenshot-translator", "ScreenshotTranslator",
                )
                .map(|d| d.data_dir().to_path_buf())
                {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&dir.join("ocr_failed.png"), &png_bytes);
                    eprintln!("[http-server] OCR failed, saved crop");
                }
                return Err(e);
            }
        };
        (text, crop_b64)
    } else {
        // Last resort: live desktop capture (may include overlay if window is visible)
        let img = capture::capture_screen()?;
        let cropped = img.crop_imm(
            request.x as u32, request.y as u32,
            request.width, request.height,
        );
        let mut png_bytes: Vec<u8> = Vec::new();
        cropped
            .write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .map_err(|e| format!("PNG encode: {}", e))?;
        let crop_b64 = b64_engine.encode(&png_bytes);

        let text = match ocr::extract_text(&cropped) {
            Ok(t) => t,
            Err(e) => {
                if let Some(dir) = directories::ProjectDirs::from(
                    "com", "screenshot-translator", "ScreenshotTranslator",
                )
                .map(|d| d.data_dir().to_path_buf())
                {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&dir.join("ocr_failed.png"), &png_bytes);
                    eprintln!("[http-server] OCR failed (live capture), saved crop");
                }
                return Err(e);
            }
        };
        (text, crop_b64)
    };

    let client = DeepSeekClient::new(api_key);
    let result = client.translate(&ocr_text, &settings.target_lang).await?;

    {
        let history = state.history.lock().map_err(|e| e.to_string())?;
        history
            .save(&ocr_text, &result.translated_text, &result.source_lang, &result.target_lang, "screenshot", Some(&image_b64))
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

async fn handle_translate_selection(
    text: &str,
    state: &Arc<SharedState>,
) -> Result<TranslationData, String> {
    let settings = settings::load_settings();
    let api_key = settings::get_api_key().map_err(|_| "No API key configured.".to_string())?;
    let client = DeepSeekClient::new(api_key);
    let result = client.translate(text, &settings.target_lang).await?;

    {
        let history = state.history.lock().map_err(|e| e.to_string())?;
        history
            .save(
                text,
                &result.translated_text,
                &result.source_lang,
                &result.target_lang,
                "selection",
                None,
            )
            .map_err(|e| format!("Save: {}", e))?;
        history
            .prune(settings.history_limit)
            .map_err(|e| format!("Prune: {}", e))?;
    }

    Ok(TranslationData {
        source_text: text.to_string(),
        target_text: result.translated_text,
        source_lang: result.source_lang,
        target_lang: result.target_lang,
        mode: "selection".to_string(),
        image_b64: None,
    })
}
