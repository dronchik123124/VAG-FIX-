//! Minisign (Ed25519) signature check for catalog bundles.

use minisign_verify::{PublicKey, Signature};

#[derive(Debug, thiserror::Error)]
pub enum SignatureError {
    #[error("the public key is not a minisign public key: {0}")]
    PublicKey(minisign_verify::Error),
    #[error("the signature file is not a minisign signature: {0}")]
    Format(minisign_verify::Error),
    #[error("the signature does not match the catalog: {0}")]
    Mismatch(minisign_verify::Error),
}

/// Accepts the public key either as the two-line `.pub` file or as its base64 line.
pub fn parse_public_key(text: &str) -> Result<PublicKey, SignatureError> {
    let text = text.trim();
    PublicKey::decode(text)
        .or_else(|_| PublicKey::from_base64(text))
        .map_err(SignatureError::PublicKey)
}

/// Verifies `data` against a `.minisig` file. Legacy (non-prehashed)
/// signatures are rejected; `cargo xtask catalog sign` never makes them.
pub fn verify(public_key: &str, data: &[u8], signature: &str) -> Result<(), SignatureError> {
    let key = parse_public_key(public_key)?;
    let signature = Signature::decode(signature).map_err(SignatureError::Format)?;
    key.verify(data, &signature, false)
        .map_err(SignatureError::Mismatch)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub struct TestKey {
        pub public: String,
        pub secret: minisign::SecretKey,
        pk: minisign::PublicKey,
    }

    impl TestKey {
        pub fn generate() -> Self {
            let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
            let public = pair.pk.to_box().unwrap().to_string();
            Self {
                public,
                secret: pair.sk,
                pk: pair.pk,
            }
        }

        pub fn sign(&self, data: &[u8]) -> String {
            minisign::sign(Some(&self.pk), &self.secret, data, Some("test"), None)
                .unwrap()
                .to_string()
        }
    }

    #[test]
    fn valid_signature_passes() {
        let key = TestKey::generate();
        let data = b"{\"format\":1}\n";
        let sig = key.sign(data);
        verify(&key.public, data, &sig).unwrap();
        let base64_line = key.public.lines().last().unwrap();
        verify(base64_line, data, &sig).unwrap();
    }

    #[test]
    fn tampered_data_fails() {
        let key = TestKey::generate();
        let sig = key.sign(b"original");
        assert!(matches!(
            verify(&key.public, b"originaL", &sig),
            Err(SignatureError::Mismatch(_))
        ));
    }

    #[test]
    fn other_key_fails() {
        let key = TestKey::generate();
        let other = TestKey::generate();
        let sig = key.sign(b"data");
        assert!(verify(&other.public, b"data", &sig).is_err());
    }

    #[test]
    fn garbage_is_rejected() {
        let key = TestKey::generate();
        assert!(matches!(
            verify(&key.public, b"data", "not a signature"),
            Err(SignatureError::Format(_))
        ));
        assert!(matches!(
            verify("nope", b"data", "x"),
            Err(SignatureError::PublicKey(_))
        ));
    }
}
