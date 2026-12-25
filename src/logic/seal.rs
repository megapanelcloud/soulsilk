//! The seal of a spawner item: only this server can make an item that places a mob. Creative
//! players can write any data into an item, the seal is what they cannot write.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// The length of the key.
pub const KEY_LEN: usize = 32;

/// The secret of this server.
#[derive(Clone)]
pub struct Key([u8; KEY_LEN]);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(..)")
    }
}

impl Key {
    /// The key of these bytes; `None` when there are not [`KEY_LEN`] of them.
    pub fn new(bytes: &[u8]) -> Option<Key> {
        bytes.try_into().ok().map(Key)
    }

    fn mac(&self, data: &[u8]) -> Option<Hmac<Sha256>> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).ok()?;
        mac.update(data);
        Some(mac)
    }

    /// The seal of the data.
    pub fn seal(&self, data: &[u8]) -> Option<Vec<u8>> {
        Some(self.mac(data)?.finalize().into_bytes().to_vec())
    }

    /// Whether `seal` is the seal of the data.
    pub fn verify(&self, data: &[u8], seal: &[u8]) -> bool {
        self.mac(data)
            .is_some_and(|mac| mac.verify_slice(seal).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_key_and_data_pass() {
        let key = Key::new(&[1; KEY_LEN]).unwrap();
        let seal = key.seal(b"zombie").unwrap();
        assert!(key.verify(b"zombie", &seal));
        assert!(!key.verify(b"wither", &seal));
        assert!(!key.verify(b"zombie", &seal[..16]));
        assert!(!key.verify(b"zombie", b""));
        assert!(!Key::new(&[2; KEY_LEN]).unwrap().verify(b"zombie", &seal));
        assert!(Key::new(&[1; 31]).is_none());
        assert_eq!(format!("{key:?}"), "Key(..)");
    }
}
