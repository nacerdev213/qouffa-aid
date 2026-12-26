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

#[cfg(target_os = "windows")]
fn detect_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(b"BM") {
        "image/bmp"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/jpeg"
    }
}

#[tauri::command]
pub async fn scan_image_from_scanner() -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(|| {
            use std::os::windows::process::CommandExt;
            use std::process::Command;

            const CREATE_NO_WINDOW: u32 = 0x08000000;
            const SCANNER_ERR: &str =
                "تعذر الاتصال بالماسح الضوئي. تأكد من توصيل الماسح وتثبيت تعريفه.";

            let temp_path = std::env::temp_dir()
                .join(format!("qouffa_scan_{}.jpg", Uuid::new_v4().simple()));

            let ps_script = r#"
$ErrorActionPreference = 'Stop'
$outPath = $env:QOUFFA_SCAN_OUT
try {
  $dialog = New-Object -ComObject WIA.CommonDialog
  $image = $dialog.ShowAcquireImage()
  if ($null -eq $image) {
    Write-Output 'CANCELLED'
    exit 0
  }
  if (Test-Path -LiteralPath $outPath) {
    Remove-Item -LiteralPath $outPath -Force
  }
  $image.SaveFile($outPath)
  Write-Output 'OK'
} catch {
  $msg = $_.Exception.Message
  if ($_.Exception.HResult -eq -2147023673 -or $msg -match 'cancel|0x800704C7') {
    Write-Output 'CANCELLED'
    exit 0
  }
  Write-Error $msg
  exit 1
}
"#;

            let output = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    ps_script,
                ])
                .env("QOUFFA_SCAN_OUT", &temp_path)
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            let output = match output {
                Ok(out) => out,
                Err(_) => {
                    let _ = fs::remove_file(&temp_path);
                    return Err(SCANNER_ERR.to_string());
                }
            };

            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.trim() == "CANCELLED" {
                let _ = fs::remove_file(&temp_path);
                return Ok(None);
            }

            if !output.status.success() || !temp_path.is_file() {
                let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
                let _ = fs::remove_file(&temp_path);
                if stderr.contains("cancel") || stderr.contains("0x800704c7") {
                    return Ok(None);
                }
                return Err(SCANNER_ERR.to_string());
            }

            let read_res = fs::read(&temp_path);
            let _ = fs::remove_file(&temp_path);

            let bytes = read_res.map_err(|_| SCANNER_ERR.to_string())?;
            if bytes.is_empty() {
                return Err(SCANNER_ERR.to_string());
            }

            let mime = detect_image_mime(&bytes);
            let encoded = BASE64_STANDARD.encode(&bytes);
            Ok(Some(format!("data:{mime};base64,{encoded}")))
        })
        .await
        .map_err(|_| "تعذر الاتصال بالماسح الضوئي. تأكد من توصيل الماسح وتثبيت تعريفه.".to_string())?
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("ميزة الماسح الضوئي المباشر متاحة على نظام Windows فقط.".to_string())
    }
}
