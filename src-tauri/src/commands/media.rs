use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;
use uuid::Uuid;

fn avatars_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("تعذر تحديد مجلد بيانات التطبيق: {e}"))?
        .join("avatars");
    fs::create_dir_all(&dir).map_err(|e| format!("تعذر إنشاء مجلد الصور: {e}"))?;
    Ok(dir)
}

fn validate_filename(filename: &str) -> Result<String, String> {
    let trimmed = filename.trim();
    if trimmed.is_empty() {
        return Err("اسم الملف غير صالح.".to_string());
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
    {
        return Err("اسم الملف غير آمن أو يحتوي على مسار غير مسموح به.".to_string());
    }
    Ok(trimmed.to_string())
}

fn sanitize_entity_id(entity_id: &str) -> String {
    let cleaned: String = entity_id
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(40)
        .collect();
    if cleaned.is_empty() {
        "item".to_string()
    } else {
        cleaned
    }
}

#[tauri::command]
pub fn save_avatar(
    app: tauri::AppHandle,
    entity_id: String,
    webp_bytes: Vec<u8>,
) -> Result<String, String> {
    if webp_bytes.is_empty() {
        return Err("بيانات الصورة فارغة.".to_string());
    }
    // Safety cap: 5 MB for a cropped 300x300 WebP is already far more than needed
    if webp_bytes.len() > 5 * 1024 * 1024 {
        return Err("حجم الصورة يتجاوز الحد المسموح به (5 ميغابايت).".to_string());
    }

    let dir = avatars_dir(&app)?;
    let safe_id = sanitize_entity_id(&entity_id);
    let short_uid = Uuid::new_v4().simple().to_string();
    let filename = format!("{}_{}.webp", safe_id, &short_uid[..8]);
    let target_path = dir.join(&filename);

    fs::write(&target_path, &webp_bytes)
        .map_err(|e| format!("تعذر حفظ ملف الصورة: {e}"))?;

    Ok(filename)
}

#[tauri::command]
pub fn get_avatar_base64(app: tauri::AppHandle, filename: String) -> Result<String, String> {
    let safe_name = validate_filename(&filename)?;
    let path = avatars_dir(&app)?.join(&safe_name);
    if !path.is_file() {
        return Err("ملف الصورة غير موجود.".to_string());
    }

    let bytes = fs::read(&path).map_err(|e| format!("تعذر قراءة ملف الصورة: {e}"))?;
    let encoded = BASE64_STANDARD.encode(&bytes);
    Ok(format!("data:image/webp;base64,{encoded}"))
}

#[tauri::command]
pub fn delete_avatar(app: tauri::AppHandle, filename: String) -> Result<(), String> {
    let safe_name = validate_filename(&filename)?;
    let path = avatars_dir(&app)?.join(&safe_name);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("تعذر حذف ملف الصورة: {e}"))?;
    }
    Ok(())
}
