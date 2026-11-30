//! Validation against the JSON Schema files in `catalog/schema/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub use crate::types::Entity;

#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path} is not valid JSON: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("{path} has no $id")]
    MissingId { path: PathBuf },
    #[error("schema {name} is invalid: {message}")]
    Invalid { name: String, message: String },
}

pub struct SchemaSet {
    validators: BTreeMap<Entity, jsonschema::Validator>,
    documents: BTreeMap<Entity, Value>,
}

impl SchemaSet {
    /// Loads every `*.schema.json` in `dir`. References between the files
    /// resolve through their `$id`s, never over the network.
    pub fn load(dir: &Path) -> Result<Self, SchemaError> {
        let entries = std::fs::read_dir(dir).map_err(|source| SchemaError::Read {
            path: dir.to_owned(),
            source,
        })?;
        let mut files = BTreeMap::new();
        for entry in entries {
            let path = entry
                .map_err(|source| SchemaError::Read {
                    path: dir.to_owned(),
                    source,
                })?
                .path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.ends_with(".schema.json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|source| SchemaError::Read {
                path: path.clone(),
                source,
            })?;
            let value: Value = serde_json::from_str(&text).map_err(|source| SchemaError::Json {
                path: path.clone(),
                source,
            })?;
            files.insert(name.to_owned(), (path, value));
        }

        let mut registry = jsonschema::Registry::new();
        for (path, value) in files.values() {
            let Some(id) = value.get("$id").and_then(Value::as_str) else {
                return Err(SchemaError::MissingId { path: path.clone() });
            };
            registry = registry
                .add(id, value.clone())
                .map_err(|e| invalid(path, e))?;
        }
        let registry = registry
            .prepare()
            .map_err(|e| invalid(Path::new("registry"), e))?;

        let mut validators = BTreeMap::new();
        let mut documents = BTreeMap::new();
        for entity in Entity::ALL {
            let Some((path, value)) = files.get(entity.file_name()) else {
                return Err(SchemaError::Read {
                    path: dir.join(entity.file_name()),
                    source: std::io::ErrorKind::NotFound.into(),
                });
            };
            let validator = jsonschema::options()
                .with_registry(&registry)
                .should_validate_formats(true)
                .build(value)
                .map_err(|e| invalid(path, e))?;
            validators.insert(entity, validator);
            documents.insert(entity, value.clone());
        }
        Ok(Self {
            validators,
            documents,
        })
    }

    /// Readable errors, one per problem: `/steps/0/text: "uk" is a required property`.
    pub fn validate(&self, entity: Entity, instance: &Value) -> Vec<String> {
        let Some(validator) = self.validators.get(&entity) else {
            return vec![format!("no schema for {entity:?}")];
        };
        validator
            .iter_errors(instance)
            .map(|error| {
                let path = error.instance_path().to_string();
                let path = if path.is_empty() {
                    "/".to_owned()
                } else {
                    path
                };
                format!("{path}: {error}")
            })
            .collect()
    }

    /// The `examples` of an entity's schema.
    pub fn examples(&self, entity: Entity) -> Vec<Value> {
        self.documents
            .get(&entity)
            .and_then(|d| d.get("examples"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    }
}

fn invalid(path: &Path, error: impl std::fmt::Display) -> SchemaError {
    SchemaError::Invalid {
        name: path.display().to_string(),
        message: error.to_string(),
    }
}
