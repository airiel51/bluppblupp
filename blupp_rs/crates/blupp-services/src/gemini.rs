use crate::storage::LocalStore;
use blupp_core::*;
#[cfg(target_arch = "wasm32")]
use serde_json::json;
use serde_json::Value;

const KEY_STORAGE: &str = "blupp_gemini_api_key";
const MODEL_STORAGE: &str = "blupp_gemini_model";

#[derive(Debug, Clone)]
pub struct GeminiClient;

impl GeminiClient {
    pub fn api_key() -> String {
        if let Some(stored) = LocalStore::get(KEY_STORAGE) {
            if !stored.trim().is_empty() {
                return stored.trim().to_string();
            }
        }
        AiConfig::default_gemini_api_key()
    }

    pub fn has_api_key() -> bool {
        !Self::api_key().trim().is_empty()
    }

    pub fn set_api_key(key: &str) {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            LocalStore::remove(KEY_STORAGE);
        } else {
            LocalStore::set(KEY_STORAGE, trimmed);
        }
    }

    pub fn selected_model() -> String {
        if let Some(stored) = LocalStore::get(MODEL_STORAGE) {
            if AiConfig::FALLBACK_MODELS.contains(&stored.as_str()) {
                return stored;
            }
        }
        AiConfig::DEFAULT_MODEL.to_string()
    }

    pub fn set_model(model: &str) {
        if AiConfig::FALLBACK_MODELS.contains(&model) {
            LocalStore::set(MODEL_STORAGE, model);
        }
    }

    pub fn endpoint_for(model: &str, api_key: &str) -> String {
        format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model,
            urlencoding::encode(api_key)
        )
    }

    pub fn extract_candidate_text(val: &Value) -> Option<String> {
        val.get("candidates")?
            .as_array()?
            .first()?
            .get("content")?
            .get("parts")?
            .as_array()?
            .first()?
            .get("text")?
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
}

#[cfg(target_arch = "wasm32")]
impl GeminiClient {
    pub async fn test_api_key(key: &str, model: &str) -> (bool, String) {
        let clean = key.trim();
        if clean.is_empty() {
            return (false, "Please enter a Gemini API key first.".to_string());
        }
        let url = Self::endpoint_for(model, clean);
        let body = json!({
            "contents": [{ "parts": [{ "text": "Ping test. Reply with: OK" }] }],
            "generationConfig": { "maxOutputTokens": 10, "temperature": 0.1 }
        });
        let Ok(req) = gloo_net::http::Request::post(&url).json(&body) else {
            return (false, "Failed to construct request.".to_string());
        };
        match req.send().await {
            Ok(resp) => {
                if resp.ok() {
                    (true, "Successfully connected to Google Gemini!".to_string())
                } else {
                    let status = resp.status();
                    let err_msg = resp
                        .json::<Value>()
                        .await
                        .ok()
                        .and_then(|v| {
                            v.get("error")
                                .and_then(|e| e.get("message"))
                                .and_then(|m| m.as_str())
                                .map(|s| s.to_string())
                        })
                        .unwrap_or_else(|| format!("HTTP {}", status));
                    (false, format!("Connection failed: {}", err_msg))
                }
            }
            Err(e) => (false, format!("Network error: {}", e)),
        }
    }

    async fn call_with_fallback(
        prompt: &str,
        system_instruction: Option<&str>,
        temperature: f64,
    ) -> Option<String> {
        let key = Self::api_key();
        if key.is_empty() {
            return None;
        }
        let primary = Self::selected_model();
        let mut models = vec![primary.clone()];
        for &m in AiConfig::FALLBACK_MODELS {
            if m != primary {
                models.push(m.to_string());
            }
        }

        let mut payload = json!({
            "contents": [{ "role": "user", "parts": [{ "text": prompt }] }],
            "generationConfig": {
                "temperature": temperature,
                "maxOutputTokens": 1500
            }
        });
        if let Some(sys) = system_instruction {
            if !sys.trim().is_empty() {
                payload["systemInstruction"] = json!({
                    "parts": [{ "text": sys }]
                });
            }
        }

        for model in models {
            let url = Self::endpoint_for(&model, &key);
            let Ok(req) = gloo_net::http::Request::post(&url).json(&payload) else {
                continue;
            };
            if let Ok(resp) = req.send().await {
                if resp.ok() {
                    if let Ok(val) = resp.json::<Value>().await {
                        if let Some(text) = Self::extract_candidate_text(&val) {
                            return Some(text);
                        }
                    }
                }
            }
        }
        None
    }

    pub async fn generate_devils_advocate_chat(
        user_message: &str,
        state: &FinanceState,
        current_item: Option<&str>,
        current_price: Option<f64>,
        history: &[ChatHistoryTurn],
        kamalia_persona: bool,
    ) -> DevilsAdvocateResponse {
        let card =
            AiDevilsAdvocateEngine::analyze_metrics(user_message, state, current_item, current_price);
        let effective_msg = if kamalia_persona {
            format!(
                "[IMPORTANT PERSONA: You are Kamalia, a warm, empathetic, grounded cat professor & financial therapist helping the user pause on impulse spending or stress. Respond kindly with crisp math.]\n{}",
                user_message
            )
        } else {
            user_message.to_string()
        };
        let (system_inst, prompt) =
            AiDevilsAdvocateEngine::build_chat_prompts(&effective_msg, state, &card, history);

        if let Some(raw_reply) = Self::call_with_fallback(&prompt, Some(&system_inst), 0.7).await {
            return AiDevilsAdvocateEngine::parse_gemini_chat_reply(&raw_reply, card);
        }

        AiDevilsAdvocateEngine::generate_response(user_message, state, current_item, current_price)
    }

    pub async fn evaluate_fomo_purchase(
        item_name: &str,
        entered_cost: f64,
        urgency_option: &str,
        state: &FinanceState,
    ) -> GeminiFomoEvaluationResult {
        let (sys, prompt) = AiDevilsAdvocateEngine::build_fomo_eval_prompts(
            item_name,
            entered_cost,
            urgency_option,
            state,
        );
        if let Some(raw) = Self::call_with_fallback(&prompt, Some(&sys), 0.6).await {
            if let Some(parsed) = AiDevilsAdvocateEngine::parse_fomo_eval_json(&raw) {
                return parsed;
            }
        }
        AiDevilsAdvocateEngine::evaluate_fomo_offline(
            item_name,
            entered_cost,
            urgency_option,
            state,
        )
    }
}
