use serde::Deserialize;
use std::path::PathBuf;

// 編譯時嵌入 config.toml
const EMBEDDED_CONFIG: &str = include_str!("../config.toml");

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub openai: OpenAiConfig,
}

#[derive(Debug, Deserialize, Default)]
pub struct OpenAiConfig {
    pub api_key: Option<String>,
    #[serde(default = "default_voice")]
    pub voice: String,
    #[serde(default = "default_model")]
    pub model: String,
}

fn default_voice() -> String {
    "onyx".to_string()
}

fn default_model() -> String {
    "tts-1".to_string()
}

impl Config {
    /// 從 config.toml 載入配置
    /// 優先順序: 1. 嵌入的配置 2. 當前目錄 3. resource_dir 4. app_data_dir
    pub fn load(app_data_dir: &PathBuf, resource_dir: Option<&PathBuf>) -> Self {
        // 優先使用編譯時嵌入的配置
        if let Ok(config) = toml::from_str::<Config>(EMBEDDED_CONFIG) {
            println!("Config: Loaded from embedded config");
            return config;
        }

        // Fallback: 從文件系統讀取
        let local_config = PathBuf::from("config.toml");
        let paths_to_try: Vec<PathBuf> = vec![
            local_config,
            resource_dir.map(|p| p.join("config.toml")).unwrap_or_default(),
            app_data_dir.join("config.toml"),
        ];

        for config_path in paths_to_try.iter().filter(|p| !p.as_os_str().is_empty()) {
            if config_path.exists() {
                match std::fs::read_to_string(config_path) {
                    Ok(content) => {
                        match toml::from_str(&content) {
                            Ok(config) => {
                                println!("Config: Loaded from {:?}", config_path);
                                return config;
                            }
                            Err(e) => {
                                eprintln!("Config: Failed to parse {:?}: {}", config_path, e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Config: Failed to read {:?}: {}", config_path, e);
                    }
                }
            }
        }

        println!("Config: No config.toml found, using defaults");
        Self::create_example_config(&app_data_dir.join("config.toml"));

        Config::default()
    }

    /// 創建範例配置文件
    fn create_example_config(config_path: &PathBuf) {
        let example = r#"# Life Heart 配置文件

[openai]
# OpenAI API 金鑰（必填）
api_key = "your-api-key-here"

# TTS 語音選項: alloy, echo, fable, onyx, nova, shimmer
voice = "onyx"

# TTS 模型: tts-1 (快速), tts-1-hd (高品質)
model = "tts-1"
"#;
        if let Err(e) = std::fs::write(config_path, example) {
            eprintln!("Config: Failed to create example config.toml: {}", e);
        } else {
            println!("Config: Created example config.toml at {:?}", config_path);
        }
    }
}
