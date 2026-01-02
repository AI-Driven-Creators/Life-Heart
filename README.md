# Life Heart - 沉浸式 AI 心靈課程

一個基於 Tauri + Vue 3 + TypeScript 的冥想應用程式，支援 Windows 和 Android 平台。

## 功能特點

- 多種冥想課程（自我覺察、目標設定、壓力管理、人際關係）
- AI 語音導引（OpenAI TTS）
- 背景音樂播放
- 課後反思卡片

## 技術架構

- **前端**: Vue 3 + TypeScript + Tailwind CSS + Vite
- **後端**: Rust + Tauri 2
- **音訊**: OpenAI TTS API + 前端 Web Audio API

## 開發環境設置

### 前置需求

- Node.js 18+
- Rust 1.70+
- Android SDK（Android 建構需要）
- NDK 29+（Android 建構需要）

### 安裝依賴

```bash
npm install
```

### 開發模式

```bash
npm run tauri dev
```

### 建構

```bash
# Windows
npm run tauri build

# Android
npm run tauri android build
```

## Android 建構注意事項

### 音樂檔案放置位置

**重要**: Android WebView 無法直接讀取 Rust 端的 `src-tauri/assets/` 目錄。

音樂檔案必須放在前端的 `public/music/` 目錄：

```
public/
└── music/
    ├── relaxing-electronic-ambient-music-354471.mp3
    ├── sleep-meditation-background-music-437696.mp3
    └── solitude-dark-ambient-music-354468.mp3
```

這樣音樂檔案會被 Vite 打包到 `dist/music/`，Android 可以通過 URL `/music/xxx.mp3` 直接訪問。

### 使用建構腳本

Windows 上建構 Android APK：

```bash
buildapk.bat
```

APK 輸出位置：
```
src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release.apk
```

## 專案結構

```
life_heart/
├── public/
│   └── music/           # 背景音樂（Android 需要放這裡）
├── src/                  # Vue 前端
│   ├── views/
│   └── components/
├── src-tauri/
│   ├── assets/
│   │   ├── courses/     # 課程 JSON
│   │   └── music/       # 音樂（Windows 使用）
│   └── src/             # Rust 後端
└── buildapk.bat         # Android 建構腳本
```

## 環境變數

在 `src-tauri/config.toml` 中設定 OpenAI API Key：

```toml
[openai]
api_key = "your-api-key-here"
voice = "onyx"
model = "tts-1"
```

## 推薦 IDE 設置

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
