use serde::Deserialize;
use std::path::PathBuf;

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
    /// 優先順序: 1. 當前目錄 2. app_data_dir
    pub fn load(app_data_dir: &PathBuf) -> Self {
        // 優先從當前工作目錄載入（開發時方便）
        let local_config = PathBuf::from("config.toml");
        let config_path = if local_config.exists() {
            local_config
        } else {
            app_data_dir.join("config.toml")
        };

        if config_path.exists() {
            match std::fs::read_to_string(&config_path) {
                Ok(content) => {
                    match toml::from_str(&content) {
                        Ok(config) => {
                            println!("Config: Loaded from {:?}", config_path);
                            return config;
                        }
                        Err(e) => {
                            eprintln!("Config: Failed to parse config.toml: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Config: Failed to read config.toml: {}", e);
                }
            }
        } else {
            println!("Config: No config.toml found at {:?}, using defaults", config_path);
            // 創建範例配置文件
            Self::create_example_config(&config_path);
        }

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
