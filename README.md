# Screenshot Translator

Cross-platform screenshot translation tool built with Tauri 2.x + React. Select any region on screen, OCR extracts the text, and AI translates it instantly.

## Features

- **Ctrl+X** — Screenshot & translate. Select a region on screen, text is extracted and translated automatically
- **Ctrl+H** — Text translate. Paste or type text for instant translation
- Runs silently in system tray
- History of all translations saved locally
- Custom API key support (DeepSeek-compatible)

## Tech Stack

- **Frontend:** React 19 + TypeScript + Vite
- **Backend:** Rust + Tauri 2.x
- **OCR:** Windows.Media.Ocr (native WinRT)
- **Translation:** DeepSeek API (configurable)
- **Storage:** SQLite (local history)

## Download

Download the latest setup from [Releases](https://github.com/sunnybluesea/optimistic-blue/releases).

- **Screenshot Translator_0.1.0_x64-setup.exe** — Windows installer (recommended)
- **screenshot-translator.exe** — Portable standalone executable

## Quick Start

1. Install and launch the app (starts in system tray)
2. Click tray icon → Settings → enter your DeepSeek API key
3. **Ctrl+X** — draw a box over text on screen → translated!
4. **Ctrl+H** — paste/type any text → translated!

## Author

**sunnybluesea** — Made with Rust and love.

## License

MIT
