//! The verified catalog on disk and the choice between it and the embedded copy.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::bundle::Catalog;
use crate::signature;

pub const CATALOG_FILE: &str = "catalog.json";
pub const SIGNATURE_FILE: &str = "catalog.json.minisig";

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("cannot read the catalog: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Signature(#[from] signature::SignatureError),
    #[error(transparent)]
    Bundle(#[from] crate::bundle::BundleError),
    #[error("the catalog is not signed")]
    Unsigned,
}

/// Checks the signature, then parses. Unsigned bytes are accepted only when
/// `allow_unsigned` is set, which the app does for its dev catalog in debug builds.
pub fn verify_bundle(
    bytes: &[u8],
    signature: Option<&str>,
    public_key: Option<&str>,
    allow_unsigned: bool,
) -> Result<Catalog, LoadError> {
    match (signature, public_key) {
        (Some(sig), Some(key)) => signature::verify(key, bytes, sig)?,
        _ if allow_unsigned => {}
        _ => return Err(LoadError::Unsigned),
    }
    Ok(Catalog::from_json(bytes)?)
}

/// The last update that passed verification, in the app data dir.
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Verifies again on every load: the files may have been edited or half-written.
    pub fn load(&self, public_key: &str) -> Result<Catalog, LoadError> {
        let bytes = std::fs::read(self.dir.join(CATALOG_FILE))?;
        let sig = std::fs::read_to_string(self.dir.join(SIGNATURE_FILE))?;
        verify_bundle(&bytes, Some(&sig), Some(public_key), false)
    }

    pub fn save(&self, bytes: &[u8], signature: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        // A crash between the two renames leaves a pair that fails verification,
        // so the app falls back to the embedded catalog instead of trusting it.
        write_atomic(&self.dir.join(SIGNATURE_FILE), signature.as_bytes())?;
        write_atomic(&self.dir.join(CATALOG_FILE), bytes)
    }
}

/// Writes to a temporary file in the same directory, then renames over the target.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// The newer of the embedded catalog and the cached one.
pub fn newest(embedded: Catalog, cached: Option<Catalog>) -> (Catalog, bool) {
    match cached {
        Some(cached) if cached.version > embedded.version => (cached, true),
        _ => (embedded, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::{CatalogVersion, Content};
    use crate::signature::tests::TestKey;

    pub fn catalog(version: &str) -> Catalog {
        Catalog::new(CatalogVersion::parse(version).unwrap(), Content::default())
    }

    #[test]
    fn saved_catalog_loads_after_verification() {
        let dir = tempfile::tempdir().unwrap();
        let key = TestKey::generate();
        let bytes = catalog("2026-11-30.1").to_json().unwrap();
        let store = Store::new(dir.path().join("catalog"));
        store.save(&bytes, &key.sign(&bytes)).unwrap();
        assert_eq!(store.load(&key.public).unwrap(), catalog("2026-11-30.1"));
        let leftovers: Vec<_> = std::fs::read_dir(store.dir())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(leftovers.len(), 2, "{leftovers:?}");
    }

    #[test]
    fn edited_cache_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let key = TestKey::generate();
        let bytes = catalog("2026-11-30.1").to_json().unwrap();
        let store = Store::new(dir.path());
        store.save(&bytes, &key.sign(&bytes)).unwrap();
        let edited = catalog("2026-12-30.1").to_json().unwrap();
        std::fs::write(dir.path().join(CATALOG_FILE), edited).unwrap();
        assert!(matches!(
            store.load(&key.public),
            Err(LoadError::Signature(_))
        ));
    }

    #[test]
    fn empty_cache_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let key = TestKey::generate();
        assert!(matches!(
            Store::new(dir.path()).load(&key.public),
            Err(LoadError::Io(_))
        ));
    }

    #[test]
    fn unsigned_only_when_allowed() {
        let bytes = catalog("1970-01-01.1").to_json().unwrap();
        assert!(matches!(
            verify_bundle(&bytes, None, None, false),
            Err(LoadError::Unsigned)
        ));
        assert!(verify_bundle(&bytes, None, None, true).is_ok());
    }

    #[test]
    fn newest_wins() {
        let (c, cached) = newest(catalog("2026-11-30.1"), Some(catalog("2026-12-01.1")));
        assert!(cached);
        assert_eq!(c.version.to_string(), "2026-12-01.1");
        let (c, cached) = newest(catalog("2026-11-30.2"), Some(catalog("2026-11-30.1")));
        assert!(!cached);
        assert_eq!(c.version.to_string(), "2026-11-30.2");
        assert!(!newest(catalog("2026-11-30.1"), None).1);
    }
}
