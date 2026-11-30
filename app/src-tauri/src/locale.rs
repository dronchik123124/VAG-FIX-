use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};

use crate::{error::CommandResult, settings};

pub const SETTING_KEY: &str = "locale";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Uk,
}

impl Locale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Uk => "uk",
        }
    }

    /// Ukrainian for any `uk` tag (`uk`, `uk-UA`, `uk_UA.UTF-8`), English otherwise.
    pub fn from_os_tag(tag: &str) -> Self {
        let language = tag.split(['-', '_', '.']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("uk") {
            Self::Uk
        } else {
            Self::En
        }
    }
}

/// The user's choice, or the OS language until they make one.
pub fn current<R: Runtime>(app: &AppHandle<R>) -> Locale {
    settings::get::<_, Option<Locale>>(app, SETTING_KEY).unwrap_or_else(|| {
        sys_locale::get_locale()
            .map(|tag| Locale::from_os_tag(&tag))
            .unwrap_or_default()
    })
}

#[tauri::command]
#[specta::specta]
pub fn get_locale<R: Runtime>(app: AppHandle<R>) -> Locale {
    current(&app)
}

#[tauri::command]
#[specta::specta]
pub fn set_locale<R: Runtime>(app: AppHandle<R>, locale: Locale) -> CommandResult<()> {
    settings::set(&app, SETTING_KEY, Some(locale))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_tags_map_to_supported_locales() {
        for tag in ["uk", "uk-UA", "uk_UA.UTF-8", "UK"] {
            assert_eq!(Locale::from_os_tag(tag), Locale::Uk, "{tag}");
        }
        for tag in ["en-US", "de-DE", "ru-UA", "", "C"] {
            assert_eq!(Locale::from_os_tag(tag), Locale::En, "{tag}");
        }
    }
}
