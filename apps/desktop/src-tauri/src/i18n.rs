use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Language {
    #[serde(rename = "ru")]
    Russian,
    #[default]
    #[serde(rename = "en")]
    English,
}

static CURRENT_LANGUAGE: AtomicU8 = AtomicU8::new(1);

pub fn set_language(language: Language) {
    CURRENT_LANGUAGE.store(
        match language {
            Language::Russian => 0,
            Language::English => 1,
        },
        Ordering::SeqCst,
    );
}

pub fn language() -> Language {
    match CURRENT_LANGUAGE.load(Ordering::SeqCst) {
        0 => Language::Russian,
        _ => Language::English,
    }
}

pub fn tr(ru: &str, en: &str) -> String {
    match language() {
        Language::Russian => ru.to_owned(),
        Language::English => en.to_owned(),
    }
}
