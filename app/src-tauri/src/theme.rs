use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

use crate::{error::CommandResult, settings};

pub const SETTING_KEY: &str = "theme";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

pub fn native_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

#[tauri::command]
#[specta::specta]
pub fn get_theme<R: Runtime>(app: AppHandle<R>) -> Theme {
    settings::get(&app, SETTING_KEY)
}

#[tauri::command]
#[specta::specta]
pub fn set_theme<R: Runtime>(app: AppHandle<R>, theme: Theme) -> CommandResult<()> {
    settings::set(&app, SETTING_KEY, theme)?;
    // Keeps the native title bar and the webview's prefers-color-scheme in step with the choice.
    for window in app.webview_windows().values() {
        let _ = window.set_theme(native_theme(theme));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_uses_lowercase_names() {
        assert_eq!(serde_json::to_value(Theme::Dark).unwrap(), "dark");
        assert_eq!(
            serde_json::from_value::<Theme>("system".into()).unwrap(),
            Theme::System
        );
        assert_eq!(Theme::default(), Theme::System);
    }
}
