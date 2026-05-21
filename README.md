# Screenshot Translator / 截图翻译

[English](#english-section) | [中文](#chinese-section)

---

<a id="english-section"></a>

## English

A Windows desktop screenshot translation tool. Select any region on screen → OCR extracts text → AI translates instantly. Runs quietly in the system tray.

### Features

- **Ctrl+X — Screenshot Translate** — Full desktop capture, drag to select a region, automatic OCR + translation
- **Ctrl+H — Text Translate** — Manual text input or clipboard paste, instant translation with debounce
- **System Tray** — App starts minimized to tray, right-click menu for all functions
- **History** — All translations saved locally in SQLite, browseable via popup
- **Custom API** — Bring your own DeepSeek-compatible API key
- **Privacy First** — All data stays local, API key stored in OS keychain

### Tech Stack

| Layer | Technology |
|-------|-----------|
| Framework | Tauri 2.x (Rust) |
| Frontend | React 19 + TypeScript + Vite |
| OCR Engine | Windows.Media.Ocr (WinRT native) |
| Translation | DeepSeek API (OpenAI-compatible) |
| Storage | SQLite via rusqlite (bundled) |
| Screen Capture | Win+PrintScreen + Clipboard |
| Key Storage | OS-native keyring |

### Download

Download the latest release from [GitHub Releases](https://github.com/sunnybluesea/screenshot-translator/releases).

| File | Size | Description |
|------|------|-------------|
| `Screenshot Translator_x64-setup.exe` | ~9 MB | Windows installer (recommended) |
| `screenshot-translator.exe` | ~38 MB | Portable standalone (no install) |

### Quick Start

1. Download and run the installer, or launch the portable exe
2. **App starts in system tray** — look for the icon near the clock
3. **Left-click tray icon** → Settings → enter your DeepSeek API key → Save
4. **Ctrl+X** — draw a box over any text on screen → translated!
5. **Ctrl+H** — paste or type text → translated!

### Usage

#### Screenshot Mode (Ctrl+X)
1. Press `Ctrl+X` — the screen freezes with a capture of your desktop
2. Drag to draw a rectangle around the text you want to translate
3. Release mouse — OCR extracts the text, translation appears automatically
4. Source text is copied to clipboard, translate window opens with the result

#### Text Mode (Ctrl+H)
1. Press `Ctrl+H` — a floating translate window opens
2. Paste text or type directly in the upper text area
3. Translation appears in the lower area (auto-translates with 500ms debounce)
4. Click **Clear** to reset, **Close** to dismiss

#### History
- After each translation, a popup window shows the result
- Use **Prev** / **Next** to browse past translations
- History is stored locally in `%APPDATA%/ScreenshotTranslator/history.db`

### Configuration

| Setting | Description | Default |
|---------|-------------|---------|
| API Key | DeepSeek API key (starts with `sk-`) | — |
| Target Language | Language to translate into | Chinese |
| History Limit | Max entries to keep | 500 |

Settings are saved to `%APPDATA%/ScreenshotTranslator/`.

### Build from Source

**Prerequisites:**
- [Rust](https://rustup.rs/) 1.77+
- [Node.js](https://nodejs.org/) 20+
- Windows 10/11 (OCR requires WinRT)

```bash
# Clone
git clone https://github.com/sunnybluesea/screenshot-translator.git
cd screenshot-translator

# Install dependencies
npm install

# Build
npm run tauri:build

# Output in: src-tauri/target/release/bundle/
```

### Project Structure

```
screenshot-translator/
├── src/                    # React frontend
│   ├── components/
│   │   ├── RegionSelector.tsx  # Screen region selection
│   │   ├── Translate.tsx       # Text input translate window
│   │   ├── Popup.tsx           # Translation result popup
│   │   └── Settings.tsx        # Settings panel
│   ├── api.ts              # HTTP API client
│   ├── App.tsx             # Root component + routing
│   └── main.tsx            # Entry point
├── src-tauri/              # Rust backend
│   └── src/
│       ├── lib.rs          # App setup, windows, tray, shortcuts
│       ├── capture.rs      # Screen capture (Win+PrintScreen)
│       ├── ocr.rs          # Windows.Media.Ocr integration
│       ├── deepseek.rs     # DeepSeek API client
│       ├── embedded_server.rs  # Embedded HTTP server + API
│       ├── commands.rs     # Tauri command handlers
│       ├── history.rs      # SQLite history store
│       └── settings.rs     # Settings + keyring
├── package.json
└── README.md
```

### Known Limitations

- Windows only (OCR and screen capture use Win32/WinRT APIs)
- Requires DeepSeek API key for translation
- Screen capture may have brief delay on first use (clipboard warm-up)

### License

MIT © 2026 sunnybluesea

---

<a id="chinese-section"></a>

## 中文

一款 Windows 桌面截图翻译工具。框选屏幕任意区域 → OCR 提取文字 → AI 即时翻译。静默运行于系统托盘。

### 功能

- **Ctrl+X — 截图翻译** — 全屏截图，拖拽框选区域，自动 OCR 识别并翻译
- **Ctrl+H — 文本翻译** — 手动输入或粘贴文字，500ms 防抖自动翻译
- **系统托盘** — 启动后最小化到托盘，右键菜单提供全部功能
- **翻译历史** — 所有翻译记录本地 SQLite 存储，弹窗随时翻看
- **自定义 API** — 支持自带 DeepSeek 兼容的 API Key
- **隐私优先** — 所有数据本地存储，API Key 存于系统密钥链

### 技术栈

| 层级 | 技术 |
|------|------|
| 框架 | Tauri 2.x (Rust) |
| 前端 | React 19 + TypeScript + Vite |
| OCR引擎 | Windows.Media.Ocr (WinRT 原生) |
| 翻译 | DeepSeek API (兼容 OpenAI 格式) |
| 存储 | SQLite (rusqlite, bundled 编译) |
| 截图 | Win+PrintScreen 模拟 + 剪贴板 |
| 密钥存储 | OS 原生 keyring |

### 下载

从 [GitHub Releases](https://github.com/sunnybluesea/screenshot-translator/releases) 下载最新版本。

| 文件 | 大小 | 说明 |
|------|------|------|
| `Screenshot Translator_x64-setup.exe` | ~9 MB | 安装版（推荐） |
| `screenshot-translator.exe` | ~38 MB | 绿色便携版（免安装） |

### 快速开始

1. 下载安装包运行，或直接启动便携版 exe
2. **程序启动后在系统托盘** — 查看任务栏右下角图标
3. **左键点击托盘图标** → Settings → 输入 DeepSeek API Key → Save
4. **Ctrl+X** — 框选屏幕上任意文字 → 自动翻译！
5. **Ctrl+H** — 粘贴或输入文字 → 即时翻译！

### 使用说明

#### 截图模式 (Ctrl+X)
1. 按 `Ctrl+X` — 屏幕定格，显示桌面截图
2. 拖拽鼠标框选需要翻译的文字区域
3. 松开鼠标 — OCR 自动提取文字，翻译结果即时呈现
4. 原文自动复制到剪贴板，翻译窗口弹出显示结果

#### 文本模式 (Ctrl+H)
1. 按 `Ctrl+H` — 弹出悬浮翻译窗口
2. 在上方文本框粘贴或输入文字
3. 下方自动显示翻译结果（500ms 防抖延迟）
4. 点击 **Clear** 清空，**Close** 关闭窗口

#### 历史记录
- 每次翻译后弹出结果窗口
- 点击 **Prev** / **Next** 翻看历史记录
- 历史数据存储于 `%APPDATA%/ScreenshotTranslator/history.db`

### 配置项

| 设置 | 说明 | 默认值 |
|------|------|--------|
| API Key | DeepSeek API 密钥（以 `sk-` 开头） | — |
| 目标语言 | 翻译目标语言 | 中文 |
| 历史上限 | 最大保留条数 | 500 |

配置文件保存在 `%APPDATA%/ScreenshotTranslator/`。

### 从源码构建

**环境要求：**
- [Rust](https://rustup.rs/) 1.77+
- [Node.js](https://nodejs.org/) 20+
- Windows 10/11（OCR 依赖 WinRT）

```bash
# 克隆仓库
git clone https://github.com/sunnybluesea/screenshot-translator.git
cd screenshot-translator

# 安装依赖
npm install

# 构建
npm run tauri:build

# 输出目录: src-tauri/target/release/bundle/
```

### 项目结构

```
screenshot-translator/
├── src/                    # React 前端
│   ├── components/
│   │   ├── RegionSelector.tsx  # 区域选择
│   │   ├── Translate.tsx       # 文本翻译窗口
│   │   ├── Popup.tsx           # 翻译结果弹窗
│   │   └── Settings.tsx        # 设置面板
│   ├── api.ts              # HTTP API 封装
│   ├── App.tsx             # 根组件 + 路由
│   └── main.tsx            # 入口
├── src-tauri/              # Rust 后端
│   └── src/
│       ├── lib.rs          # 应用初始化、窗口、托盘、快捷键
│       ├── capture.rs      # 屏幕截图 (Win+PrintScreen)
│       ├── ocr.rs          # Windows.Media.Ocr 集成
│       ├── deepseek.rs     # DeepSeek API 客户端
│       ├── embedded_server.rs  # 内嵌 HTTP 服务 + REST API
│       ├── commands.rs     # Tauri 命令处理
│       ├── history.rs      # SQLite 历史存储
│       └── settings.rs     # 设置管理 + keyring
├── package.json
└── README.md
```

### 已知限制

- 仅支持 Windows（OCR 和截图使用 Win32/WinRT API）
- 翻译需要 DeepSeek API Key
- 首次截图可能有短暂延迟（剪贴板预热）

### 许可证

MIT © 2026 sunnybluesea
