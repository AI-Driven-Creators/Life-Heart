# Tauri Android 檔案讀取權限設定指南

如果你在 Rust 端使用 `std::fs` 讀取檔案卻無聲，通常是因為 Android 攔截了未經授權的文件存取。

---

## 1. 修改 Android 原始設定
請開啟 `src-tauri/gen/android/app/src/main/AndroidManifest.xml`，在 `<manifest>` 標籤內加入權限聲明：

```xml
<uses-permission android:name="android.permission.INTERNET" />
<uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" />
<uses-permission android:name="android.permission.READ_MEDIA_AUDIO" />
```

如果你的音訊檔案是在 App 啟動時自動載入，請在 `<application>` 標籤中加入：
```xml
<application
    android:requestLegacyExternalStorage="true"
    ... >
```

---

## 2. 配置 Tauri 權限範圍 (tauri.conf.json)
即使系統給了權限，Tauri 的 Rust 端也必須在設定中允許存取特定目錄。

修改 `src-tauri/tauri.conf.json`：
```json
{
  "tauri": {
    "allowlist": {
      "fs": {
        "all": true,
        "scope": ["$DOCUMENT/*", "$DOWNLOAD/*", "$APP/*", "$DATA/*"]
      }
    }
  }
}
```
*註：這確保了 Rust 的 `std::fs` 有權限在這些預定義目錄下讀取。*

---

## 3. 在前端主動請求權限 (Vue)
現代 Android (API 30+) 需要在運行時彈出視窗詢問用戶。你可以使用 `tauri-plugin-permissions` 或透過 `invoke` 調用原生地圖。

**暫時解決方案：** 如果你不想配置複雜插件，可以嘗試在 Rust 端先檢測權限狀態。

### 修改 `src-tauri/src/commands/audio.rs` 的讀取邏輯：
建議加入路徑檢查，確認 Rust 到底有沒有抓到檔案：
```rust
pub async fn get_music_file_data(filename: String) -> Result<String, String> {
    let path = "/storage/emulated/0/Music/".to_string() + &filename; // 範例路徑
    
    // 檢查檔案是否存在
    if !std::path::Path::new(&path).exists() {
        return Err(format!("檔案路徑不存在: {}", path));
    }

    match std::fs::read(&path) {
        Ok(data) => Ok(STANDARD.encode(&data)),
        Err(e) => Err(format!("讀取失敗，可能是權限不足: {}", e)),
    }
}
```

---

## 4. 關鍵排錯：檔案放哪裡？
Android 的檔案存取權限非常細碎：
1. **內部私有目錄** (`/data/user/0/...`): **不需要權限**，最推薦。請將 mp3 放在 `App 資料夾` 內。
2. **外部公共目錄** (`/storage/emulated/0/...`): **需要 READ_MEDIA_AUDIO 權限**，且 Android 13 之後非常難申請。

> **建議做法**：將音訊檔案放在 Tauri 的 `assets` 資料夾中，或在 App 啟動時將檔案下載到 `app_data_dir`，這樣就能避開繁瑣的 Android 外部存儲權限問題。
---