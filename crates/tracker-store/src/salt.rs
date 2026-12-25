//! The salt of the alias hashes (SPEC §6.4): 32 random bytes in `salt.bin`,
//! beside the database and not in it, so that a copy of the database alone
//! can't be searched for an address.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use sha2::{Digest, Sha256};

/// The file in the data folder.
pub const SALT_FILE: &str = "salt.bin";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Salt([u8; 32]);

impl std::fmt::Debug for Salt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Salt(..)")
    }
}

impl Salt {
    /// The salt of the data folder `dir`, made on first use. A lost or
    /// damaged one is replaced: old hashes still group among themselves.
    pub fn load_or_create(dir: &Path) -> io::Result<Self> {
        let path = dir.join(SALT_FILE);
        match fs::read(&path) {
            Ok(bytes) => match <[u8; 32]>::try_from(bytes.as_slice()) {
                Ok(salt) => return Ok(Self(salt)),
                Err(_) => tracing::warn!(len = bytes.len(), "damaged salt replaced"),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let mut salt = [0; 32];
        getrandom::fill(&mut salt).map_err(io::Error::other)?;
        // Written whole or not at all.
        let new = dir.join("salt.new");
        fs::write(&new, salt)?;
        fs::rename(&new, &path)?;
        tracing::info!("salt created");
        Ok(Self(salt))
    }

    /// `sha256(salt ‖ address)`.
    pub fn digest(&self, address: &str) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(self.0);
        hash.update(address.as_bytes());
        hash.finalize().into()
    }
}

/// The stored form of a hash.
pub fn hex(digest: &[u8; 32]) -> String {
    digest.iter().fold(String::with_capacity(64), |mut out, b| {
        // Writing into a string cannot fail.
        let _ = write!(out, "{b:02x}");
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let name = format!("tracker-salt-{tag}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    #[test]
    fn a_hash_is_stable_for_a_salt_and_differs_between_salts() {
        let (a, b) = (Salt([1; 32]), Salt([2; 32]));
        assert_eq!(a.digest("reddit.com"), a.digest("reddit.com"));
        assert_ne!(a.digest("reddit.com"), a.digest("old.reddit.com"));
        assert_ne!(a.digest("reddit.com"), b.digest("reddit.com"));
        // Known value: SHA-256 of nothing but the salt's 32 bytes.
        assert_eq!(
            hex(&Salt([0; 32]).digest("")),
            "66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925"
        );
    }

    #[test]
    fn the_salt_is_made_once_and_a_lost_or_damaged_one_replaced() {
        let dir = temp_dir("once");
        let first = Salt::load_or_create(&dir).expect("made");
        assert_eq!(Salt::load_or_create(&dir).expect("read"), first);
        assert_eq!(fs::read(dir.join(SALT_FILE)).expect("file").len(), 32);

        fs::remove_file(dir.join(SALT_FILE)).expect("lost");
        let second = Salt::load_or_create(&dir).expect("made again");
        assert_ne!(second, first);

        fs::write(dir.join(SALT_FILE), b"short").expect("damaged");
        assert_ne!(Salt::load_or_create(&dir).expect("replaced"), second);
        assert_eq!(fs::read(dir.join(SALT_FILE)).expect("file").len(), 32);
        fs::remove_dir_all(&dir).expect("cleanup");
    }
}
