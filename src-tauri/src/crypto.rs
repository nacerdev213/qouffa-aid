use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const BACKUP_FORMAT: &str = "qouffa-aid-backup";
const PBKDF2_ITERATIONS: u32 = 100_000;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupEnvelope {
    pub format: String,
    pub encrypted: bool,
    pub sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    pub data: String,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    hex
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    pbkdf2::<Hmac<Sha256>>(password.as_bytes(), salt, PBKDF2_ITERATIONS, &mut key)
        .map_err(|e| format!("تعذر اشتقاق مفتاح التشفير: {e}"))?;
    Ok(key)
}

pub fn pack_backup(plaintext_json: &str, password: Option<&str>) -> Result<String, String> {
    let checksum = sha256_hex(plaintext_json.as_bytes());
    let clean_password = password.map(|p| p.trim()).filter(|p| !p.is_empty());

    let envelope = if let Some(pwd) = clean_password {
        let mut salt = [0u8; SALT_LEN];
        let mut nonce_bytes = [0u8; NONCE_LEN];
        let mut rng = rand::thread_rng();
        rng.fill_bytes(&mut salt);
        rng.fill_bytes(&mut nonce_bytes);

        let key_bytes = derive_key(pwd, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key_bytes)
            .map_err(|e| format!("تعذر تهيئة التشفير: {e}"))?;
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plaintext_json.as_bytes())
            .map_err(|_| "فشل تشفير النسخة الاحتياطية.".to_string())?;

        BackupEnvelope {
            format: BACKUP_FORMAT.to_string(),
            encrypted: true,
            sha256: checksum,
            salt: Some(BASE64.encode(salt)),
            nonce: Some(BASE64.encode(nonce_bytes)),
            data: BASE64.encode(ciphertext),
        }
    } else {
        BackupEnvelope {
            format: BACKUP_FORMAT.to_string(),
            encrypted: false,
            sha256: checksum,
            salt: None,
            nonce: None,
            data: plaintext_json.to_string(),
        }
    };

    serde_json::to_string_pretty(&envelope)
        .map_err(|e| format!("تعذر ترميز ملف النسخة الاحتياطية: {e}"))
}

pub fn unpack_backup(content: &str, password: Option<&str>) -> Result<String, String> {
    let envelope: BackupEnvelope = serde_json::from_str(content)
        .map_err(|_| "صيغة ملف النسخة الاحتياطية غير صالحة أو تالفة.".to_string())?;

    if envelope.format != BACKUP_FORMAT {
        return Err("هذا الملف لا يطابق صيغة النسخ الاحتياطية الخاصة بمنظومة قفة رمضان.".to_string());
    }

    let plaintext = if envelope.encrypted {
        let pwd = password
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .ok_or_else(|| "هذه النسخة مشفرة. يرجى إدخال كلمة المرور لفك التشفير.".to_string())?;

        let salt_b64 = envelope
            .salt
            .as_deref()
            .ok_or_else(|| "بيانات التشفير (salt) مفقودة في الملف.".to_string())?;
        let nonce_b64 = envelope
            .nonce
            .as_deref()
            .ok_or_else(|| "بيانات التشفير (nonce) مفقودة في الملف.".to_string())?;

        let salt = BASE64
            .decode(salt_b64)
            .map_err(|_| "قيمة salt في الملف غير صالحة.".to_string())?;
        let nonce_bytes = BASE64
            .decode(nonce_b64)
            .map_err(|_| "قيمة nonce في الملف غير صالحة.".to_string())?;
        let ciphertext = BASE64
            .decode(&envelope.data)
            .map_err(|_| "البيانات المشفرة في الملف تالفة.".to_string())?;

        if nonce_bytes.len() != NONCE_LEN {
            return Err("طول رمز nonce غير صالح.".to_string());
        }

        let key_bytes = derive_key(pwd, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key_bytes)
            .map_err(|e| format!("تعذر تهيئة فك التشفير: {e}"))?;
        let nonce = Nonce::from_slice(&nonce_bytes);
        let decrypted = cipher
            .decrypt(nonce, ciphertext.as_ref())
            .map_err(|_| "كلمة المرور غير صحيحة أو تم التلاعب بمحتوى الملف.".to_string())?;

        String::from_utf8(decrypted)
            .map_err(|_| "تعذر قراءة النص المفكوك التشفير.".to_string())?
    } else {
        envelope.data
    };

    let actual_checksum = sha256_hex(plaintext.as_bytes());
    if actual_checksum != envelope.sha256 {
        return Err("فشل التحقق من سلامة الملف (عدم تطابق بصمة SHA-256).".to_string());
    }

    Ok(plaintext)
}
