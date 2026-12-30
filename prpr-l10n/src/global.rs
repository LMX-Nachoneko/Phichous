use std::{collections::HashMap, sync::Mutex};

use tracing::warn;
use unic_langid::LanguageIdentifier;

use crate::{fallback_langid, FALLBACK_LANG, LANG_IDENTS};

pub struct L10nGlobal {
    pub lang_map: HashMap<LanguageIdentifier, usize>,
    pub order: Mutex<Vec<usize>>,
}

impl Default for L10nGlobal {
    fn default() -> Self {
        Self::new()
    }
}

pub fn normalize_langid(locale: &LanguageIdentifier) -> Option<LanguageIdentifier> {
    if let Some(found) = LANG_IDENTS.iter().find(|it| *it == locale) {
        return Some(found.clone());
    }

    let tag = locale.to_string();
    let lang = tag.split('-').next().unwrap_or("");
    if lang == "zh" {
        let hant = tag.contains("Hant") || tag.contains("TW") || tag.contains("HK") || tag.contains("MO");
        let want = if hant { "zh-TW" } else { "zh-CN" };
        return LANG_IDENTS.iter().find(|it| it.to_string() == want).cloned();
    }
    LANG_IDENTS.iter().find(|it| it.to_string().split('-').next() == Some(lang)).cloned()
}

impl L10nGlobal {
    pub fn new() -> Self {
        let mut lang_map = HashMap::new();
        let mut order = Vec::new();
        let locale_lang = sys_locale::get_locale()
            .and_then(|it| it.parse::<LanguageIdentifier>().ok())
            .and_then(|it| normalize_langid(&it));
        if locale_lang.is_none() {
            warn!("unmatched system locale, falling back to `{}`", FALLBACK_LANG);
        }
        for (id, lang) in LANG_IDENTS.iter().enumerate() {
            lang_map.insert(lang.clone(), id);
            if Some(lang) == locale_lang.as_ref() {
                order.push(id);
            }
        }
        order.push(*lang_map.get(&fallback_langid!()).unwrap());
        Self {
            lang_map,
            order: order.into(),
        }
    }
}
