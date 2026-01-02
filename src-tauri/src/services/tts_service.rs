use async_openai::{
    Client,
    config::OpenAIConfig,
    types::{CreateSpeechRequestArgs, Voice, SpeechModel, SpeechResponseFormat},
};
use async_trait::async_trait;
use sha2::{Sha256, Digest};
use std::path::PathBuf;
use thiserror::Error;
use tokio::fs;

#[derive(Error, Debug)]
pub enum TtsError {
    #[error("OpenAI API error: {0}")]
    OpenAiError(#[from] async_openai::error::OpenAIError),
    #[error("API key not configured")]
    ApiKeyNotConfigured,
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// TTS 服務 trait
#[async_trait]
pub trait TtsService: Send + Sync {
    /// 合成語音（使用預設設定）
    async fn synthesize(&self, text: &str) -> Result<Vec<u8>, TtsError>;
    /// 合成語音（指定聲音和語速）
    async fn synthesize_with_options(&self, text: &str, voice: &str, speed: f32) -> Result<Vec<u8>, TtsError>;
    /// 檢查服務是否可用
    async fn check_service(&self) -> bool;
}

/// OpenAI TTS 服務（帶快取）
pub struct OpenAiTtsService {
    client: Client<OpenAIConfig>,
    voice: Voice,
    model: SpeechModel,
    cache_dir: PathBuf,
    has_api_key: bool,
}

impl OpenAiTtsService {
    /// 從配置創建 TTS 服務
    pub fn from_config(
        cache_dir: PathBuf,
        api_key: Option<String>,
        voice_name: &str,
        model_name: &str,
    ) -> Self {
        // 確保快取目錄存在
        std::fs::create_dir_all(&cache_dir).ok();

        // 創建自定義 HTTP client（開發環境跳過 SSL 證書驗證）
        // 警告：僅限開發環境使用！生產環境應移除 danger_accept_invalid_certs
        let http_client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .expect("Failed to create HTTP client");

        // 設置 API key
        let (client, has_api_key) = if let Some(ref key) = api_key {
            let key_preview: String = key.chars().take(20).collect();
            println!("TTS: Using API key from config: {}...", key_preview);
            let config = OpenAIConfig::new().with_api_key(key.clone());
            (Client::with_config(config).with_http_client(http_client), true)
        } else if let Ok(env_key) = std::env::var("OPENAI_API_KEY") {
            let key_preview: String = env_key.chars().take(20).collect();
            println!("TTS: Using API key from env: {}...", key_preview);
            let config = OpenAIConfig::new();
            (Client::with_config(config).with_http_client(http_client), true)
        } else {
            println!("TTS: No API key found!");
            (Client::new().with_http_client(http_client), false)
        };

        // 解析語音
        let voice = match voice_name.to_lowercase().as_str() {
            "alloy" => Voice::Alloy,
            "echo" => Voice::Echo,
            "fable" => Voice::Fable,
            "onyx" => Voice::Onyx,
            "nova" => Voice::Nova,
            "shimmer" => Voice::Shimmer,
            _ => Voice::Onyx,
        };

        // 解析模型
        let model = match model_name.to_lowercase().as_str() {
            "tts-1-hd" => SpeechModel::Tts1Hd,
            _ => SpeechModel::Tts1,
        };

        println!("TTS: Initialized with voice={:?}, model={:?}, has_api_key={}", voice, model, has_api_key);

        Self {
            client,
            voice,
            model,
            cache_dir,
            has_api_key,
        }
    }

    /// 使用預設配置創建
    pub fn new(cache_dir: PathBuf) -> Self {
        Self::from_config(cache_dir, None, "onyx", "tts-1")
    }

    fn get_cache_key(&self, text: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{:?}:{}", self.voice, text));
        format!("{:x}", hasher.finalize())
    }

    fn get_cache_path(&self, text: &str) -> PathBuf {
        let key = self.get_cache_key(text);
        self.cache_dir.join(format!("{}.mp3", key))
    }

    fn get_cache_key_with_options(&self, text: &str, voice: &str, speed: f32) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}:{}:{}", voice, speed, text));
        format!("{:x}", hasher.finalize())
    }

    fn get_cache_path_with_options(&self, text: &str, voice: &str, speed: f32) -> PathBuf {
        let key = self.get_cache_key_with_options(text, voice, speed);
        self.cache_dir.join(format!("{}.mp3", key))
    }

    fn parse_voice(voice_name: &str) -> Voice {
        match voice_name.to_lowercase().as_str() {
            "alloy" => Voice::Alloy,
            "echo" => Voice::Echo,
            "fable" => Voice::Fable,
            "onyx" => Voice::Onyx,
            "nova" => Voice::Nova,
            "shimmer" => Voice::Shimmer,
            _ => Voice::Onyx,
        }
    }
}

#[async_trait]
impl TtsService for OpenAiTtsService {
    async fn synthesize(&self, text: &str) -> Result<Vec<u8>, TtsError> {
        let cache_path = self.get_cache_path(text);

        // 1. 先檢查快取
        if cache_path.exists() {
            if let Ok(data) = fs::read(&cache_path).await {
                let preview: String = text.chars().take(20).collect();
                println!("TTS: Using cached audio for text: {}...", preview);
                return Ok(data);
            }
        }

        let preview: String = text.chars().take(30).collect();
        println!("TTS: Synthesizing text: {}...", preview);

        // 2. 呼叫 OpenAI API
        let request = CreateSpeechRequestArgs::default()
            .input(text)
            .voice(self.voice.clone())
            .model(self.model.clone())
            .response_format(SpeechResponseFormat::Mp3)
            .build()
            .map_err(|e| TtsError::OpenAiError(async_openai::error::OpenAIError::InvalidArgument(e.to_string())))?;

        let response = self.client.audio().speech(request).await?;
        let audio_data = response.bytes.to_vec();

        println!("TTS: Received {} bytes from OpenAI", audio_data.len());

        // 3. 寫入快取
        if let Err(e) = fs::write(&cache_path, &audio_data).await {
            eprintln!("TTS: Failed to cache audio: {}", e);
        } else {
            println!("TTS: Cached audio to {:?}", cache_path);
        }

        Ok(audio_data)
    }

    async fn synthesize_with_options(&self, text: &str, voice: &str, speed: f32) -> Result<Vec<u8>, TtsError> {
        let cache_path = self.get_cache_path_with_options(text, voice, speed);

        // 1. 先檢查快取
        if cache_path.exists() {
            if let Ok(data) = fs::read(&cache_path).await {
                let preview: String = text.chars().take(20).collect();
                println!("TTS: Using cached audio (voice={}, speed={}) for: {}...", voice, speed, preview);
                return Ok(data);
            }
        }

        let preview: String = text.chars().take(30).collect();
        println!("TTS: Synthesizing (voice={}, speed={}) text: {}...", voice, speed, preview);

        // 2. 解析聲音
        let voice_enum = Self::parse_voice(voice);

        // 3. 呼叫 OpenAI API
        let request = CreateSpeechRequestArgs::default()
            .input(text)
            .voice(voice_enum)
            .model(self.model.clone())
            .speed(speed)
            .response_format(SpeechResponseFormat::Mp3)
            .build()
            .map_err(|e| TtsError::OpenAiError(async_openai::error::OpenAIError::InvalidArgument(e.to_string())))?;

        let response = self.client.audio().speech(request).await?;
        let audio_data = response.bytes.to_vec();

        println!("TTS: Received {} bytes from OpenAI", audio_data.len());

        // 4. 寫入快取
        if let Err(e) = fs::write(&cache_path, &audio_data).await {
            eprintln!("TTS: Failed to cache audio: {}", e);
        } else {
            println!("TTS: Cached audio to {:?}", cache_path);
        }

        Ok(audio_data)
    }

    async fn check_service(&self) -> bool {
        self.has_api_key
    }
}

/// TTS 服務管理器
pub struct TtsManager {
    service: Box<dyn TtsService>,
}

impl TtsManager {
    pub fn new(service: Box<dyn TtsService>) -> Self {
        Self { service }
    }

    /// 合成語音（使用預設設定）
    pub async fn synthesize(&self, text: &str) -> Result<Vec<u8>, TtsError> {
        self.service.synthesize(text).await
    }

    /// 合成語音（指定聲音和語速）
    pub async fn synthesize_with_options(&self, text: &str, voice: &str, speed: f32) -> Result<Vec<u8>, TtsError> {
        self.service.synthesize_with_options(text, voice, speed).await
    }

    /// 檢查服務狀態
    pub async fn check_service(&self) -> bool {
        self.service.check_service().await
    }
}
