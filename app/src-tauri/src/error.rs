use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Error sent to the UI. The UI renders `error.<code>` from its message
/// files with `params`, so no user-facing text is produced on the Rust side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, thiserror::Error)]
#[error("{code}")]
pub struct CommandError {
    pub code: String,
    pub params: BTreeMap<String, String>,
}

impl CommandError {
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            params: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.params.insert(key.into(), value.to_string());
        self
    }
}

pub type CommandResult<T> = Result<T, CommandError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_code_and_params() {
        let err = CommandError::new("drive_removed").with("drive", "sdb");
        let json = serde_json::to_value(&err).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "code": "drive_removed", "params": { "drive": "sdb" } })
        );
    }
}
