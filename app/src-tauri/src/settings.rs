use serde::{Serialize, de::DeserializeOwned};
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

use crate::error::{CommandError, CommandResult};

const STORE_FILE: &str = "settings.json";

/// Reads one setting. A missing or unreadable value falls back to the
/// default so a damaged settings file never keeps the app from starting.
pub fn get<R: Runtime, T: DeserializeOwned + Default>(app: &AppHandle<R>, key: &str) -> T {
    app.store(STORE_FILE)
        .ok()
        .and_then(|store| store.get(key))
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}

pub fn set<R: Runtime, T: Serialize>(app: &AppHandle<R>, key: &str, value: T) -> CommandResult<()> {
    let store = app
        .store(STORE_FILE)
        .map_err(|e| CommandError::new("settings_unavailable").with("reason", e))?;
    let value = serde_json::to_value(value)
        .map_err(|e| CommandError::new("settings_unavailable").with("reason", e))?;
    store.set(key, value);
    store
        .save()
        .map_err(|e| CommandError::new("settings_save_failed").with("reason", e))
}
