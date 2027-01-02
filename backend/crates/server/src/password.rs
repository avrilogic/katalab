//! Implements the accounts' `Secrets` with argon2id and the system's randomness.

use std::sync::Arc;

use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};
use argon2::{Algorithm, Argon2, Params, Version};
use aws_lc_rs::{digest, rand};
use katalab_core::account::Secrets;
use katalab_core::kernel::async_trait;
use tokio::sync::Semaphore;

/// Hashes at most four passwords at a time, so a burst of sign-ins cannot use up the
/// memory, and never on a thread that serves requests.
#[derive(Clone)]
pub struct Argon(Arc<Semaphore>);

impl Default for Argon {
    fn default() -> Self {
        Argon(Arc::new(Semaphore::new(4)))
    }
}

/// The minimum OWASP recommends for argon2id: 19 MiB, 2 passes, 1 thread.
fn argon() -> Argon2<'static> {
    let params = Params::new(19 * 1024, 2, 1, Some(32)).expect("constant parameters");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

/// 26 characters of base32, which are 130 random bits.
fn random_text() -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut bytes = [0; 26];
    rand::fill(&mut bytes).expect("the system's randomness");
    let letter = |b| char::from(ALPHABET[usize::from(b % 32)]);
    bytes.into_iter().map(letter).collect()
}

impl Argon {
    /// The slot goes along, for the work goes on when nobody waits any more.
    async fn run<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static) -> T {
        let slot = self.0.clone().acquire_owned().await;
        let done = tokio::task::spawn_blocking(move || {
            let _slot = slot;
            work()
        });
        match done.await {
            Ok(result) => result,
            Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
            // The runtime stops, and nobody waits for this any more.
            Err(_) => std::future::pending().await,
        }
    }
}

#[async_trait]
impl Secrets for Argon {
    /// Returns the argon2id hash in PHC string format.
    async fn hash_password(&self, password: &str) -> String {
        let password = password.to_owned();
        let hash = self.run(move || argon().hash_password(password.as_bytes()));
        // It fails for a password of 4 GiB, and without the system's randomness.
        hash.await.expect("hashing a password").to_string()
    }

    /// Checks a password with the parameters stored in the hash.
    async fn verify_password(&self, hash: &str, password: &str) -> bool {
        let (hash, password) = (hash.to_owned(), password.to_owned());
        self.run(move || {
            PasswordHash::new(&hash)
                .is_ok_and(|h| argon().verify_password(password.as_bytes(), &h).is_ok())
        })
        .await
    }

    /// Returns a random password of 26 characters.
    fn new_password(&self) -> String {
        random_text().to_lowercase()
    }

    fn new_token(&self) -> String {
        random_text()
    }

    /// The token is random, so a fast hash is enough.
    fn hash_token(&self, token: &str) -> Vec<u8> {
        let hash = digest::digest(&digest::SHA256, token.as_bytes());
        hash.as_ref().to_vec()
    }

    /// 50 bits. There is no 0, 1, 8 or 9 among them, so an O is an O.
    fn new_code(&self) -> String {
        let mut code = random_text();
        code.truncate(10);
        code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: &str = "correct horse battery";

    #[tokio::test]
    async fn hash_and_verify() {
        let s = Argon::default();
        let hash = s.hash_password(RIGHT).await;
        assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        assert_eq!(hash.len(), 97);
        assert_ne!(hash, s.hash_password(RIGHT).await, "two hashes of one");
        // Made by the first version of this service, in Go.
        let first = "$argon2id$v=19$m=19456,t=2,p=1$miGmXknk7bfyq2TbdM4IQg$YnRwkVB/hobQuoPze5dl/oD8bNJca0Mu4GQTsFmiltc";
        for (hash, password, passes) in [
            (hash.as_str(), RIGHT, true),
            (&hash, "wrong", false),
            (first, RIGHT, true),
            (first, "wrong", false),
            ("", "", false),
            ("x", "", false),
            (
                "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0c2FsdA$",
                "",
                false,
            ),
            ("$argon2id$v=19$m=a$b$c$d", "", false),
        ] {
            let got = s.verify_password(hash, password).await;
            assert_eq!(got, passes, "{password:?} for {hash:?}");
        }
    }

    #[test]
    fn tokens() {
        let s = Argon::default();
        let base32 = |c: char| c.is_ascii_uppercase() || ('2'..='7').contains(&c);
        for (made, again, length) in [
            (s.new_token(), s.new_token(), 26),
            (s.new_code(), s.new_code(), 10),
        ] {
            assert!(made.len() == length && made.chars().all(base32), "{made}");
            assert_ne!(made, again);
        }
        let password = s.new_password();
        let small = |c: char| base32(c.to_ascii_uppercase()) && !c.is_ascii_uppercase();
        assert!(password.len() == 26 && password.chars().all(small));
    }

    /// As the first version hashed it, or nobody stays signed in.
    #[test]
    fn hashes_of_tokens() {
        let hash = Argon::default().hash_token("token");
        let hash: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hash,
            "3c469e9d6c5875d37a43f353d4f88e61fcf812c66eee3457465a40b0da4153e0"
        );
    }
}
