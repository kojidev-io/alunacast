//! Encryption of stream keys at rest, and random tokens.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use chacha20poly1305::{
    AeadCore, KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, OsRng, rand_core::RngCore},
};
use sha2::{Digest, Sha256};

const NONCE_LEN: usize = 24;

pub struct Cipher(XChaCha20Poly1305);

impl Cipher {
    /// Loads the key, creating it on first run.
    pub fn load_or_create(path: &Path) -> Result<Self> {
        let hex_key = if path.exists() {
            std::fs::read_to_string(path)?
        } else {
            let key = random_token();
            write_private(path, &key)?;
            key
        };
        let bytes = hex::decode(hex_key.trim()).context("secret.key is corrupt")?;
        let cipher = XChaCha20Poly1305::new_from_slice(&bytes)
            .map_err(|_| anyhow!("secret.key must be 32 bytes"))?;
        Ok(Self(cipher))
    }

    pub fn encrypt(&self, plain: &str) -> Result<String> {
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let sealed = self
            .0
            .encrypt(&nonce, plain.as_bytes())
            .map_err(|_| anyhow!("encryption failed"))?;
        Ok(hex::encode([nonce.as_slice(), &sealed].concat()))
    }

    pub fn decrypt(&self, stored: &str) -> Result<String> {
        let raw = hex::decode(stored)?;
        if raw.len() < NONCE_LEN {
            return Err(anyhow!("encrypted data is too short"));
        }
        let (nonce, sealed) = raw.split_at(NONCE_LEN);
        let plain = self
            .0
            .decrypt(XNonce::from_slice(nonce), sealed)
            .map_err(|_| anyhow!("cannot open the stream key; did secret.key change?"))?;
        Ok(String::from_utf8(plain)?)
    }
}

fn write_private(path: &Path, content: &str) -> Result<()> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(path)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

/// 32 random bytes as hex.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn sha256_hex(input: &str) -> String {
    hex::encode(Sha256::digest(input.as_bytes()))
}
