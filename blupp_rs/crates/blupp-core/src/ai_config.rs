use base64::Engine;

/// Configuration for AI services in Blupp (1:1 parity with `lib/config/ai_config.dart`).
pub struct AiConfig;

impl AiConfig {
    /// Primary Google Gemini model used for real-time impulse evaluation & chat.
    pub const DEFAULT_MODEL: &'static str = "gemini-2.5-flash";

    /// Fallback and alternative fast models.
    pub const FALLBACK_MODELS: &'static [&'static str] = &[
        "gemini-2.5-flash",
        "gemini-2.5-flash-lite",
        "gemini-2.0-flash",
        "gemini-2.0-flash-lite",
        "gemini-1.5-flash",
    ];

    /// Link where users can obtain a free Gemini API key.
    pub const GET_API_KEY_URL: &'static str = "https://aistudio.google.com/app/apikey";

    /// Default Gemini API key (compile-time `GEMINI_API_KEY` env or obfuscated fallback).
    pub fn default_gemini_api_key() -> String {
        if let Some(env_key) = option_env!("GEMINI_API_KEY") {
            if !env_key.trim().is_empty() {
                return env_key.trim().to_string();
            }
        }
        const ENCODED: &str =
            "QVEuQWI4Uk42TERPUUVieGN4MTJOc2RZb0dRYlhsN1lKT2pDVGtHdmZyZFhGQU1Uc1VQdnc=";
        base64::engine::general_purpose::STANDARD
            .decode(ENCODED)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or_default()
    }
}
