//! Password hashing. The Argon2 settings live only here.

use argon2::{Config, Variant, Version};
use ring::rand::{SecureRandom, SystemRandom};

const SALT_LENGTH: usize = 16;

/// Changing these only affects new passwords: each stored hash carries the
/// settings it was created with.
fn config() -> Config<'static> {
    Config {
        ad: &[],
        hash_length: 32,
        lanes: 1,
        mem_cost: 65536,
        secret: &[],
        time_cost: 1,
        variant: Variant::Argon2id,
        version: Version::Version13,
    }
}

/// Hashes a new password with a random salt, ready to be stored.
pub fn hash(password: &str) -> Result<String, argon2::Error> {
    let mut salt = [0u8; SALT_LENGTH];
    SystemRandom::new().fill(&mut salt).unwrap();

    argon2::hash_encoded(password.as_bytes(), &salt, &config())
}

/// Checks a password against the stored hash. Pass `None` when the user does
/// not exist: it does the same amount of work before returning `false`, so the
/// response time doesn't reveal which emails are registered.
pub fn verify(stored_hash: Option<&str>, password: &str) -> bool {
    match stored_hash {
        Some(stored_hash) => {
            argon2::verify_encoded(stored_hash, password.as_bytes()).unwrap_or(false)
        }
        None => {
            let _ = argon2::hash_encoded(password.as_bytes(), &[0u8; SALT_LENGTH], &config());
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_the_right_password() {
        let stored = hash("secret").unwrap();

        assert!(verify(Some(&stored), "secret"));
        assert!(!verify(Some(&stored), "Secret"));
        assert!(!verify(Some(&stored), ""));
    }

    #[test]
    fn same_password_gets_a_different_hash() {
        assert_ne!(hash("secret").unwrap(), hash("secret").unwrap());
    }

    #[test]
    fn rejects_unknown_user_and_invalid_hash() {
        assert!(!verify(None, "secret"));
        assert!(!verify(Some("not a hash"), "secret"));
    }
}
