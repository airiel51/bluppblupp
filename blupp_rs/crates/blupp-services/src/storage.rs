use blupp_core::ThemeMode;
use std::collections::HashMap;

pub struct LocalStore;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::cell::RefCell;
    use std::collections::HashMap;

    thread_local! {
        static MEM: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    }

    pub fn get(key: &str) -> Option<String> {
        MEM.with(|m| m.borrow().get(key).cloned())
    }

    pub fn set(key: &str, value: &str) {
        MEM.with(|m| {
            m.borrow_mut().insert(key.to_string(), value.to_string());
        });
    }

    pub fn remove(key: &str) {
        MEM.with(|m| {
            m.borrow_mut().remove(key);
        });
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    pub fn get(key: &str) -> Option<String> {
        let storage = web_sys::window()?.local_storage().ok()??;
        storage.get_item(key).ok().flatten()
    }

    pub fn set(key: &str, value: &str) {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.set_item(key, value);
        }
    }

    pub fn remove(key: &str) {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.remove_item(key);
        }
    }
}

impl LocalStore {
    pub fn get(key: &str) -> Option<String> {
        imp::get(key)
    }

    pub fn set(key: &str, value: &str) {
        imp::set(key, value);
    }

    pub fn remove(key: &str) {
        imp::remove(key);
    }

    pub fn get_bool(key: &str) -> Option<bool> {
        Self::get(key).and_then(|v| match v.as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        })
    }

    pub fn set_bool(key: &str, value: bool) {
        Self::set(key, if value { "true" } else { "false" });
    }

    // --- Blupp Domain Preference Helpers (exact SharedPreferences keys) ---

    pub fn load_theme_mode() -> ThemeMode {
        match Self::get("blupp_theme_mode").as_deref() {
            Some("light") => ThemeMode::Light,
            _ => ThemeMode::Dark,
        }
    }

    pub fn save_theme_mode(mode: ThemeMode) {
        Self::set(
            "blupp_theme_mode",
            match mode {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
            },
        );
    }

    pub fn load_base_currency() -> String {
        Self::get("blupp_base_currency").unwrap_or_else(|| "MYR".to_string())
    }

    pub fn save_base_currency(code: &str) {
        Self::set("blupp_base_currency", code);
    }

    pub fn load_category_budgets() -> HashMap<String, f64> {
        Self::get("blupp_category_budgets")
            .and_then(|raw| serde_json::from_str::<HashMap<String, f64>>(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save_category_budgets(map: &HashMap<String, f64>) {
        if let Ok(json) = serde_json::to_string(map) {
            Self::set("blupp_category_budgets", &json);
        }
    }

    pub fn save_profile_image(email: &str, base64_img: &str) {
        Self::set("blupp_active_profile_image", base64_img);
        Self::set("blupp_last_profile_image", base64_img);
        if !email.trim().is_empty() {
            Self::set(
                &format!("blupp_profile_image_{}", email.trim().to_lowercase()),
                base64_img,
            );
        }
    }

    pub fn load_profile_image(email: &str) -> Option<String> {
        if !email.trim().is_empty() {
            if let Some(img) = Self::get(&format!(
                "blupp_profile_image_{}",
                email.trim().to_lowercase()
            )) {
                if !img.is_empty() {
                    return Some(img);
                }
            }
        }
        Self::get("blupp_active_profile_image")
            .filter(|s| !s.is_empty())
            .or_else(|| Self::get("blupp_last_profile_image").filter(|s| !s.is_empty()))
    }

    pub fn clear_profile_image(email: &str) {
        Self::remove("blupp_active_profile_image");
        Self::remove("blupp_last_profile_image");
        if !email.trim().is_empty() {
            Self::remove(&format!(
                "blupp_profile_image_{}",
                email.trim().to_lowercase()
            ));
        }
    }

    pub fn save_bank_color(bank_id: &str, argb: u32) {
        Self::set(&format!("blupp_bank_color_{}", bank_id), &argb.to_string());
    }

    pub fn load_bank_color(bank_id: &str) -> Option<u32> {
        Self::get(&format!("blupp_bank_color_{}", bank_id)).and_then(|s| s.parse::<u32>().ok())
    }

    pub fn save_face_id_credentials(email: &str, password: &str) {
        Self::set("blupp_saved_email", email);
        Self::set("blupp_saved_password", password);
    }

    pub fn load_face_id_credentials() -> Option<(String, String)> {
        let email = Self::get("blupp_saved_email").filter(|s| !s.is_empty())?;
        let pass = Self::get("blupp_saved_password").filter(|s| !s.is_empty())?;
        Some((email, pass))
    }

    pub fn is_cookie_consent_accepted() -> bool {
        Self::get_bool("blupp_cookie_consent_accepted").unwrap_or(false)
    }

    pub fn save_cookie_consent(analytics_enabled: bool) {
        Self::set_bool("blupp_cookie_consent_accepted", true);
        Self::set_bool("blupp_cookie_analytics_enabled", analytics_enabled);
    }
}
