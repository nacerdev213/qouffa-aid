use crate::db::Database;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub id: i64,
    pub org_name: String,
    pub license_number: String,
    pub wilaya: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub logo_filename: String,
    pub header_lines: String,
    pub active_season_id: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingsPayload {
    pub org_name: String,
    pub license_number: Option<String>,
    pub wilaya: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub logo_filename: Option<String>,
    pub header_lines: Option<String>,
    pub active_season_id: Option<String>,
}

#[tauri::command]
pub fn get_settings(db: State<'_, Database>) -> Result<Settings, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    conn.query_row(
        "SELECT id, org_name, COALESCE(license_number, ''), COALESCE(wilaya, ''),
                COALESCE(phone, ''), COALESCE(email, ''), COALESCE(address, ''),
                COALESCE(logo_filename, ''), COALESCE(header_lines, ''), active_season_id, COALESCE(updated_at, '')
         FROM settings WHERE id = 1",
        [],
        |row| {
            Ok(Settings {
                id: row.get(0)?,
                org_name: row.get(1)?,
                license_number: row.get(2)?,
                wilaya: row.get(3)?,
                phone: row.get(4)?,
                email: row.get(5)?,
                address: row.get(6)?,
                logo_filename: row.get(7)?,
                header_lines: row.get(8)?,
                active_season_id: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    )
    .map_err(|e| format!("تعذر قراءة الإعدادات: {e}"))
}

#[tauri::command]
pub fn update_settings(
    db: State<'_, Database>,
    payload: UpdateSettingsPayload,
) -> Result<Settings, String> {
    let org_name = payload.org_name.trim().to_string();
    if org_name.is_empty() {
        return Err("اسم الجمعية مطلوب ولا يمكن أن يكون فارغاً.".to_string());
    }

    {
        let conn = db
            .0
            .lock()
            .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

        conn.execute(
            "UPDATE settings
             SET org_name = ?1,
                 license_number = ?2,
                 wilaya = ?3,
                 phone = ?4,
                 email = ?5,
                 address = ?6,
                 logo_filename = COALESCE(?7, logo_filename),
                 header_lines = COALESCE(?8, header_lines),
                 active_season_id = COALESCE(?9, active_season_id),
                 updated_at = datetime('now')
             WHERE id = 1",
            params![
                org_name,
                payload.license_number.unwrap_or_default().trim(),
                payload.wilaya.unwrap_or_default().trim(),
                payload.phone.unwrap_or_default().trim(),
                payload.email.unwrap_or_default().trim(),
                payload.address.unwrap_or_default().trim(),
                payload.logo_filename.as_deref().map(str::trim),
                payload.header_lines.as_deref().map(str::trim),
                payload.active_season_id.as_deref().map(str::trim),
            ],
        )
        .map_err(|e| format!("تعذر حفظ الإعدادات: {e}"))?;
    }

    get_settings(db)
}
