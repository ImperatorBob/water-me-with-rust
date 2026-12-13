//! Optional end-to-end encryption of backups before they leave the device.
//!
//! AES-256-GCM with a random 12-byte nonce per upload. The key is supplied by
//! the platform (Android Keystore) or `WATER_ME_BACKUP_KEY` and is **never**
//! stored in the database, in backups or in the repository.
//!
//! Envelope format: `b"WATERME1"` || nonce(12) || ciphertext+tag.

use crate::cloud::{CloudProvider, RemoteBackup};
use crate::error::{Error, Result};
use aes_gcm::aead::generic_array::GenericArray;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::Aes256Gcm;

pub const ENCRYPTED_MAGIC: &[u8; 8] = b"WATERME1";
pub const NONCE_LEN: usize = 12;

pub struct BackupCipher {
    cipher: Aes256Gcm,
}

impl BackupCipher {
    /// `key_hex` must be exactly 64 hex characters (a 256-bit key).
    pub fn from_hex(key_hex: &str) -> Result<Self> {
        let key_hex = key_hex.trim();
        if key_hex.len() != 64 {
            return Err(Error::Backup(format!(
                "backup key must be 64 hex chars (32 bytes), got {}",
                key_hex.len()
            )));
        }
        let mut key = [0u8; 32];
        for (index, chunk) in key_hex.as_bytes().chunks(2).enumerate() {
            let pair = std::str::from_utf8(chunk)
                .map_err(|e| Error::Backup(format!("invalid hex key: {e}")))?;
            key[index] = u8::from_str_radix(pair, 16)
                .map_err(|e| Error::Backup(format!("invalid hex key: {e}")))?;
        }
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| Error::Backup(format!("cipher init failed: {e}")))?;
        Ok(Self { cipher })
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let uuid = uuid::Uuid::new_v4();
        let mut nonce_bytes = [0u8; NONCE_LEN];
        nonce_bytes.copy_from_slice(&uuid.as_bytes()[..NONCE_LEN]);
        let nonce = GenericArray::from_slice(&nonce_bytes);
        let ciphertext = self
            .cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| Error::Backup(format!("encryption failed: {e}")))?;

        let mut out = Vec::with_capacity(ENCRYPTED_MAGIC.len() + NONCE_LEN + ciphertext.len());
        out.extend_from_slice(ENCRYPTED_MAGIC);
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        Ok(out)
    }

    /// Decrypt an envelope. Plaintext blobs (legacy snapshots created before
    /// a key was configured) pass through unchanged so old backups stay
    /// readable; every **new** upload is encrypted when a key is configured.
    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>> {
        if !Self::is_encrypted(data) {
            return Ok(data.to_vec());
        }
        let header_len = ENCRYPTED_MAGIC.len() + NONCE_LEN;
        if data.len() <= header_len {
            return Err(Error::Backup("encrypted backup is truncated".to_string()));
        }
        let nonce = GenericArray::from_slice(&data[ENCRYPTED_MAGIC.len()..header_len]);
        self.cipher
            .decrypt(nonce, &data[header_len..])
            .map_err(|_| {
                Error::Backup("decryption failed — wrong key or tampered data".to_string())
            })
    }

    pub fn is_encrypted(data: &[u8]) -> bool {
        data.starts_with(ENCRYPTED_MAGIC)
    }
}

/// Decorator that encrypts on upload and decrypts on download. The wrapped
/// provider (and thus `SyncEngine`) needs no changes.
pub struct EncryptedCloudProvider {
    inner: Box<dyn CloudProvider>,
    cipher: BackupCipher,
}

impl EncryptedCloudProvider {
    pub fn new(inner: Box<dyn CloudProvider>, cipher: BackupCipher) -> Self {
        Self { inner, cipher }
    }
}

impl CloudProvider for EncryptedCloudProvider {
    fn id(&self) -> &str {
        self.inner.id()
    }

    fn display_name(&self) -> &str {
        self.inner.display_name()
    }

    fn is_ready(&self) -> bool {
        self.inner.is_ready()
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        self.inner.list_backups()
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let encrypted = self.cipher.encrypt(data)?;
        self.inner.upload(name, &encrypted)
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let bytes = self.inner.download(id)?;
        self.cipher.decrypt(&bytes)
    }

    fn delete(&self, id: &str) -> Result<()> {
        self.inner.delete(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    #[test]
    fn round_trip_and_magic() {
        let cipher = BackupCipher::from_hex(KEY).unwrap();
        let encrypted = cipher.encrypt(b"{\"plants\":[]}").unwrap();
        assert!(BackupCipher::is_encrypted(&encrypted));
        assert_ne!(&encrypted[8..], b"{\"plants\":[]}");
        assert_eq!(cipher.decrypt(&encrypted).unwrap(), b"{\"plants\":[]}");
    }

    #[test]
    fn each_upload_uses_a_fresh_nonce() {
        let cipher = BackupCipher::from_hex(KEY).unwrap();
        let a = cipher.encrypt(b"same").unwrap();
        let b = cipher.encrypt(b"same").unwrap();
        assert_ne!(a, b, "nonce must differ");
    }

    #[test]
    fn wrong_key_is_detected() {
        let a = BackupCipher::from_hex(KEY).unwrap();
        let b = BackupCipher::from_hex(&"ff".repeat(32)).unwrap();
        let encrypted = a.encrypt(b"secret").unwrap();
        assert!(b.decrypt(&encrypted).is_err());
    }

    #[test]
    fn tampering_is_detected() {
        let cipher = BackupCipher::from_hex(KEY).unwrap();
        let mut encrypted = cipher.encrypt(b"secret").unwrap();
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0x01;
        assert!(cipher.decrypt(&encrypted).is_err());
    }

    #[test]
    fn legacy_plaintext_stays_readable() {
        let cipher = BackupCipher::from_hex(KEY).unwrap();
        assert_eq!(cipher.decrypt(b"legacy").unwrap(), b"legacy");
    }

    #[test]
    fn rejects_bad_key_length() {
        assert!(BackupCipher::from_hex("abcd").is_err());
        assert!(BackupCipher::from_hex("zz").is_err());
    }

    #[derive(Default)]
    struct RecordingProvider {
        data: std::sync::Mutex<Vec<u8>>,
    }

    impl CloudProvider for RecordingProvider {
        fn id(&self) -> &str {
            "stub"
        }
        fn display_name(&self) -> &str {
            "Stub"
        }
        fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
            Ok(Vec::new())
        }
        fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
            *self.data.lock().unwrap() = data.to_vec();
            Ok(RemoteBackup {
                id: name.to_string(),
                name: name.to_string(),
                created_at: None,
                size_bytes: data.len() as u64,
            })
        }
        fn download(&self, _id: &str) -> Result<Vec<u8>> {
            Ok(self.data.lock().unwrap().clone())
        }
        fn delete(&self, _id: &str) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn decorator_encrypts_upload_and_decrypts_download() {
        let cipher = BackupCipher::from_hex(KEY).unwrap();
        let provider = EncryptedCloudProvider::new(Box::new(RecordingProvider::default()), cipher);
        provider.upload("x.json", b"secret").unwrap();

        let stored = provider.inner.download("x.json").unwrap();
        assert!(BackupCipher::is_encrypted(&stored));
        assert_eq!(provider.download("x.json").unwrap(), b"secret");
    }
}
