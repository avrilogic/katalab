//! Seals secrets that have to stand in the database, so that the database and its backups
//! alone do not reveal them.

use aws_lc_rs::aead::{AES_256_GCM, Aad, NONCE_LEN, Nonce, RandomizedNonceKey};
use aws_lc_rs::hkdf::{HKDF_SHA256, Salt};
use katalab_core::kernel::{Result, fault};

/// Seals with AES-256-GCM. The nonce stands in front.
pub struct Sealer(RandomizedNonceKey);

impl Sealer {
    /// Takes the operator's secret, a long random text.
    pub fn new(secret: &str) -> Result<Sealer> {
        let mut key = [0; 32];
        Salt::new(HKDF_SHA256, &[])
            .extract(secret.as_bytes())
            .expand(&[b"katalab box v1"], HKDF_SHA256)?
            .fill(&mut key)?;
        Ok(Sealer(RandomizedNonceKey::new(&AES_256_GCM, &key)?))
    }

    /// Hides a secret. Only the same name opens it again, so a sealed text cannot be moved
    /// to another row.
    pub fn seal(&self, name: &str, plain: &[u8]) -> Vec<u8> {
        let mut text = plain.to_vec();
        let nonce = self.0.seal_in_place_append_tag(Aad::from(name), &mut text);
        // It fails only without the system's randomness, and then nothing is safe.
        let nonce = nonce.expect("sealing");
        [&nonce.as_ref()[..], &text].concat()
    }

    /// Returns the secret.
    pub fn open(&self, name: &str, sealed: &[u8]) -> Result<Vec<u8>> {
        let plain = sealed
            .split_first_chunk::<NONCE_LEN>()
            .and_then(|(nonce, text)| {
                let (nonce, mut text) = (Nonce::assume_unique_for_key(*nonce), text.to_vec());
                let plain = self.0.open_in_place(nonce, Aad::from(name), &mut text);
                let length = plain.ok()?.len();
                text.truncate(length);
                Some(text)
            });
        plain.ok_or_else(|| fault("a sealed key does not open; was KATALAB_SECRET_KEY changed?"))
    }
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    use super::*;

    const SECRET: &str = "a long random text of the operator";

    #[test]
    fn seals_and_opens() {
        let b = Sealer::new(SECRET).unwrap();
        let sealed = b.seal("one", b"secret");
        assert!(!sealed.windows(6).any(|w| w == b"secret"), "readable");
        assert_ne!(sealed, b.seal("one", b"secret"), "the same twice");
        assert_eq!(b.open("one", &sealed).unwrap(), b"secret");
        assert!(b.open("two", &sealed).is_err(), "under another name");
        let other = Sealer::new("another text").unwrap();
        assert!(other.open("one", &sealed).is_err(), "with another secret");
        assert!(b.open("one", &[]).is_err(), "nothing");
    }

    /// What the first version of this service, in Go, has sealed still opens.
    #[test]
    fn opens_what_is_there() {
        let sealed = STANDARD.decode("d4lrwFqzewzTH5bxy/V25TmLjpUqAdOQq1Pm+W98kjAu1Q==");
        let b = Sealer::new(SECRET).unwrap();
        assert_eq!(b.open("one", &sealed.unwrap()).unwrap(), b"secret");
    }
}
