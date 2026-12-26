use esr_core::{Lang, Progress};
use web_sys::window;

const PROGRESS_KEY: &str = "esr.progress";
const LANG_KEY: &str = "esr.lang";
const AI_KEY: &str = "esr.ai";

fn storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok().flatten()
}

pub fn load_progress() -> Progress {
    storage()
        .and_then(|s| s.get_item(PROGRESS_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_progress(progress: &Progress) {
    if let (Some(s), Ok(raw)) = (storage(), serde_json::to_string(progress)) {
        let _ = s.set_item(PROGRESS_KEY, &raw);
    }
}

pub fn load_lang() -> Lang {
    match storage().and_then(|s| s.get_item(LANG_KEY).ok().flatten()) {
        Some(v) if v == "en" => Lang::En,
        _ => Lang::Fr,
    }
}

pub fn save_lang(lang: Lang) {
    if let Some(s) = storage() {
        let _ = s.set_item(LANG_KEY, lang.code());
    }
}

#[derive(Clone, Debug, Default)]
pub struct AiSettings {
    pub enabled: bool,
    pub url: String,
}

pub fn load_ai() -> AiSettings {
    storage()
        .and_then(|s| s.get_item(AI_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .map(|v| AiSettings {
            enabled: v.get("enabled").and_then(|x| x.as_bool()).unwrap_or(false),
            url: v
                .get("url")
                .and_then(|x| x.as_str())
                .unwrap_or("http://127.0.0.1:11434")
                .to_string(),
        })
        .unwrap_or(AiSettings {
            enabled: false,
            url: "http://127.0.0.1:11434".into(),
        })
}

pub fn save_ai(ai: &AiSettings) {
    if let Some(s) = storage() {
        let raw = serde_json::json!({"enabled": ai.enabled, "url": ai.url}).to_string();
        let _ = s.set_item(AI_KEY, &raw);
    }
}

pub fn hash_route() -> String {
    window()
        .and_then(|w| w.location().hash().ok())
        .map(|h| h.trim_start_matches('#').to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "/".into())
}

pub fn set_hash(route: &str) {
    if let Some(w) = window() {
        let _ = w.location().set_hash(route);
    }
}
