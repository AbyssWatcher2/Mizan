use crate::{fail, Ledger, Result};
use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use pbkdf2::pbkdf2_hmac;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

const FORMAT: &str = "mizan-encrypted-backup";
const CONTEXT: &[u8] = b"Mizan encrypted backup v1";
const MAX_BYTES: usize = 48 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
struct Envelope {
    format: String,
    version: u8,
    salt: String,
    iv: String,
    ciphertext: String,
}
fn cipher(password: &str, salt: &[u8]) -> Aes256Gcm {
    let mut key = [0_u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, 600_000, &mut key);
    Aes256Gcm::new(&key.into())
}
pub fn encode_backup(ledger: &Ledger, password: &str, entropy: &[u8]) -> Result<String> {
    ledger.validate()?;
    if password.chars().count() < 12 || entropy.len() != 28 {
        return fail("Use a password of at least 12 characters.");
    }
    let salt = &entropy[..16];
    let iv = &entropy[16..];
    let plaintext = serde_json::to_vec(ledger).map_err(|e| e.to_string())?;
    let ciphertext = cipher(password, salt)
        .encrypt(
            Nonce::from_slice(iv),
            Payload {
                msg: &plaintext,
                aad: CONTEXT,
            },
        )
        .map_err(|_| "Couldn’t encrypt the backup.")?;
    let json = serde_json::to_string(&Envelope {
        format: FORMAT.into(),
        version: 1,
        salt: STANDARD.encode(salt),
        iv: STANDARD.encode(iv),
        ciphertext: STANDARD.encode(ciphertext),
    })
    .map_err(|e| e.to_string())?;
    if json.len() > MAX_BYTES {
        return fail("This backup exceeds the supported file size.");
    }
    Ok(json)
}
pub fn backup_requires_password(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .as_ref()
        .and_then(|v| v["format"].as_str())
        == Some(FORMAT)
}
pub fn decode_backup(text: &str, password: &str) -> Result<Ledger> {
    if text.len() > MAX_BYTES {
        return fail("This backup exceeds the supported file size.");
    }
    if !backup_requires_password(text) {
        return Ledger::from_json(text);
    }
    let error = "Couldn’t unlock this backup. Check the password and file.";
    let envelope: Envelope = serde_json::from_str(text).map_err(|_| error)?;
    let salt = STANDARD.decode(envelope.salt).map_err(|_| error)?;
    let iv = STANDARD.decode(envelope.iv).map_err(|_| error)?;
    if envelope.version != 1 || salt.len() != 16 || iv.len() != 12 {
        return fail(error);
    }
    let encrypted = STANDARD.decode(envelope.ciphertext).map_err(|_| error)?;
    let plaintext = cipher(password, &salt)
        .decrypt(
            Nonce::from_slice(&iv),
            Payload {
                msg: &encrypted,
                aad: CONTEXT,
            },
        )
        .map_err(|_| error)?;
    Ledger::from_json(std::str::from_utf8(&plaintext).map_err(|_| error)?)
}
