use crate::crypto;
use crate::db::Database;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SettingsRow {
    id: i64,
    org_name: String,
    license_number: String,
    wilaya: String,
    phone: String,
    email: String,
    address: String,
    logo_filename: String,
    active_season_id: Option<String>,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SeasonRow {
    id: String,
    name: String,
    year: i64,
    created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SocialCaseRow {
    id: String,
    name: String,
    points: i64,
    color: String,
    sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FamilyRow {
    id: String,
    season_id: String,
    serial: i64,
    full_name: String,
    nid: String,
    phone: String,
    neighborhood: String,
    members_count: i64,
    monthly_income: i64,
    distribution_status: String,
    delivered_at: String,
    delivered_to: String,
    notes: String,
    avatar_filename: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FamilyCaseRow {
    family_id: String,
    case_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupSnapshot {
    settings: Vec<SettingsRow>,
    seasons: Vec<SeasonRow>,
    social_cases: Vec<SocialCaseRow>,
    families: Vec<FamilyRow>,
    family_cases: Vec<FamilyCaseRow>,
}

fn db_paths(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("تعذر تحديد مجلد بيانات التطبيق: {e}"))?;
    let db_path = dir.join("qouffa_aid.db");
    let safety_path = dir.join("qouffa_aid.db.safety_backup");
    Ok((db_path, safety_path))
}

fn save_safety_backup(app: &AppHandle, conn: &Connection) -> Result<(), String> {
    let (db_path, safety_path) = db_paths(app)?;
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    if db_path.exists() {
        fs::copy(&db_path, &safety_path)
            .map_err(|e| format!("تعذر إنشاء النسخة الوقائية التلقائية: {e}"))?;
    }
    Ok(())
}

fn read_snapshot(conn: &Connection) -> Result<BackupSnapshot, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, org_name, COALESCE(license_number,''), COALESCE(wilaya,''), COALESCE(phone,''),
                    COALESCE(email,''), COALESCE(address,''), COALESCE(logo_filename,''),
                    active_season_id, COALESCE(updated_at, datetime('now'))
             FROM settings",
        )
        .map_err(|e| format!("تعذر قراءة جدول الإعدادات: {e}"))?;
    let settings = stmt
        .query_map([], |row| {
            Ok(SettingsRow {
                id: row.get(0)?,
                org_name: row.get(1)?,
                license_number: row.get(2)?,
                wilaya: row.get(3)?,
                phone: row.get(4)?,
                email: row.get(5)?,
                address: row.get(6)?,
                logo_filename: row.get(7)?,
                active_season_id: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })
        .map_err(|e| format!("تعذر استخراج الإعدادات: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("خطأ أثناء قراءة الإعدادات: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT id, name, year, COALESCE(created_at, date('now')) FROM seasons")
        .map_err(|e| format!("تعذر قراءة جدول المواسم: {e}"))?;
    let seasons = stmt
        .query_map([], |row| {
            Ok(SeasonRow {
                id: row.get(0)?,
                name: row.get(1)?,
                year: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| format!("تعذر استخراج المواسم: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("خطأ أثناء قراءة المواسم: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT id, name, points, color, sort_order FROM social_cases")
        .map_err(|e| format!("تعذر قراءة جدول الحالات الاجتماعية: {e}"))?;
    let social_cases = stmt
        .query_map([], |row| {
            Ok(SocialCaseRow {
                id: row.get(0)?,
                name: row.get(1)?,
                points: row.get(2)?,
                color: row.get(3)?,
                sort_order: row.get(4)?,
            })
        })
        .map_err(|e| format!("تعذر استخراج الحالات الاجتماعية: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("خطأ أثناء قراءة الحالات الاجتماعية: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT id, season_id, serial, full_name, COALESCE(nid,''), COALESCE(phone,''),
                    neighborhood, members_count, monthly_income, distribution_status,
                    COALESCE(delivered_at,''), COALESCE(delivered_to,''), COALESCE(notes,''),
                    COALESCE(avatar_filename,''), COALESCE(created_at, datetime('now')),
                    COALESCE(updated_at, datetime('now'))
             FROM families",
        )
        .map_err(|e| format!("تعذر قراءة جدول الأسر: {e}"))?;
    let families = stmt
        .query_map([], |row| {
            Ok(FamilyRow {
                id: row.get(0)?,
                season_id: row.get(1)?,
                serial: row.get(2)?,
                full_name: row.get(3)?,
                nid: row.get(4)?,
                phone: row.get(5)?,
                neighborhood: row.get(6)?,
                members_count: row.get(7)?,
                monthly_income: row.get(8)?,
                distribution_status: row.get(9)?,
                delivered_at: row.get(10)?,
                delivered_to: row.get(11)?,
                notes: row.get(12)?,
                avatar_filename: row.get(13)?,
                created_at: row.get(14)?,
                updated_at: row.get(15)?,
            })
        })
        .map_err(|e| format!("تعذر استخراج الأسر: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("خطأ أثناء قراءة الأسر: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT family_id, case_id FROM family_cases")
        .map_err(|e| format!("تعذر قراءة روابط الحالات الاجتماعية: {e}"))?;
    let family_cases = stmt
        .query_map([], |row| {
            Ok(FamilyCaseRow {
                family_id: row.get(0)?,
                case_id: row.get(1)?,
            })
        })
        .map_err(|e| format!("تعذر استخراج روابط الحالات: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("خطأ أثناء قراءة روابط الحالات: {e}"))?;

    Ok(BackupSnapshot {
        settings,
        seasons,
        social_cases,
        families,
        family_cases,
    })
}

fn apply_snapshot(conn: &mut Connection, snapshot: &BackupSnapshot) -> Result<(), String> {
    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة الاسترجاع: {e}"))?;

    tx.execute_batch(
        "DELETE FROM family_cases;
         DELETE FROM families;
         DELETE FROM social_cases;
         DELETE FROM seasons;
         DELETE FROM settings;",
    )
    .map_err(|e| format!("تعذر تفريغ البيانات الحالية قبل الاسترجاع: {e}"))?;

    for s in &snapshot.seasons {
        tx.execute(
            "INSERT INTO seasons (id, name, year, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![s.id, s.name, s.year, s.created_at],
        )
        .map_err(|e| format!("تعذر استرجاع الموسم ({}): {e}", s.name))?;
    }

    for c in &snapshot.social_cases {
        tx.execute(
            "INSERT INTO social_cases (id, name, points, color, sort_order) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![c.id, c.name, c.points, c.color, c.sort_order],
        )
        .map_err(|e| format!("تعذر استرجاع الحالة الاجتماعية ({}): {e}", c.name))?;
    }

    for st in &snapshot.settings {
        tx.execute(
            "INSERT INTO settings (id, org_name, license_number, wilaya, phone, email, address, logo_filename, active_season_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                st.id,
                st.org_name,
                st.license_number,
                st.wilaya,
                st.phone,
                st.email,
                st.address,
                st.logo_filename,
                st.active_season_id,
                st.updated_at,
            ],
        )
        .map_err(|e| format!("تعذر استرجاع إعدادات الجمعية: {e}"))?;
    }

    for f in &snapshot.families {
        tx.execute(
            "INSERT INTO families (
                id, season_id, serial, full_name, nid, phone, neighborhood,
                members_count, monthly_income, distribution_status,
                delivered_at, delivered_to, notes, avatar_filename,
                created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                f.id,
                f.season_id,
                f.serial,
                f.full_name,
                f.nid,
                f.phone,
                f.neighborhood,
                f.members_count,
                f.monthly_income,
                f.distribution_status,
                f.delivered_at,
                f.delivered_to,
                f.notes,
                f.avatar_filename,
                f.created_at,
                f.updated_at,
            ],
        )
        .map_err(|e| format!("تعذر استرجاع الأسرة ({}): {e}", f.full_name))?;
    }

    for fc in &snapshot.family_cases {
        tx.execute(
            "INSERT OR IGNORE INTO family_cases (family_id, case_id) VALUES (?1, ?2)",
            params![fc.family_id, fc.case_id],
        )
        .map_err(|e| format!("تعذر استرجاع ربط الحالة الاجتماعية: {e}"))?;
    }

    tx.commit()
        .map_err(|e| format!("تعذر تثبيت معاملة الاسترجاع: {e}"))?;

    Ok(())
}

#[tauri::command]
pub fn export_backup_bytes(
    db: State<Database>,
    password: Option<String>,
) -> Result<String, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات.".to_string())?;
    let snapshot = read_snapshot(&conn)?;
    let plaintext = serde_json::to_string(&snapshot)
        .map_err(|e| format!("تعذر تحويل البيانات إلى JSON: {e}"))?;
    crypto::pack_backup(&plaintext, password.as_deref())
}

#[tauri::command]
pub fn import_backup_bytes(
    app: AppHandle,
    db: State<Database>,
    content: String,
    password: Option<String>,
) -> Result<String, String> {
    let plaintext = crypto::unpack_backup(&content, password.as_deref())?;
    let snapshot: BackupSnapshot = serde_json::from_str(&plaintext)
        .map_err(|e| format!("محتوى النسخة الاحتياطية غير مطابق لبنية قاعدة البيانات: {e}"))?;

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات.".to_string())?;

    save_safety_backup(&app, &conn)?;
    apply_snapshot(&mut conn, &snapshot)?;

    Ok(format!(
        "تم استرجاع {} موسم و {} أسرة بنجاح.",
        snapshot.seasons.len(),
        snapshot.families.len()
    ))
}

#[tauri::command]
pub fn restore_safety_backup(
    app: AppHandle,
    db: State<Database>,
) -> Result<String, String> {
    let (_, safety_path) = db_paths(&app)?;
    if !safety_path.exists() {
        return Err("لا توجد نسخة وقائية محفوظة للاسترجاع.".to_string());
    }

    let safety_conn = Connection::open(&safety_path)
        .map_err(|e| format!("تعذر فتح ملف النسخة الوقائية: {e}"))?;
    let snapshot = read_snapshot(&safety_conn)?;
    drop(safety_conn);

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات.".to_string())?;
    apply_snapshot(&mut conn, &snapshot)?;

    Ok(format!(
        "تم استرجاع النسخة الوقائية بنجاح ({} أسرة).",
        snapshot.families.len()
    ))
}

#[tauri::command]
pub fn factory_reset(
    app: AppHandle,
    db: State<Database>,
) -> Result<String, String> {
    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات.".to_string())?;

    save_safety_backup(&app, &conn)?;

    let default_season_id = Uuid::new_v4().to_string();
    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة إعادة الضبط: {e}"))?;

    tx.execute_batch(
        "DELETE FROM family_cases;
         DELETE FROM families;
         DELETE FROM social_cases;
         DELETE FROM seasons;
         DELETE FROM settings;",
    )
    .map_err(|e| format!("تعذر مسح البيانات السابقة: {e}"))?;

    tx.execute(
        "INSERT INTO seasons (id, name, year) VALUES (?1, ?2, ?3)",
        params![&default_season_id, "رمضان 1447 هـ / 2026 م", 2026i64],
    )
    .map_err(|e| format!("تعذر إنشاء الموسم الافتراضي: {e}"))?;

    tx.execute(
        "INSERT INTO settings (id, org_name, active_season_id) VALUES (1, 'جمعية البركة للتضامن والعمل الخيري', ?1)",
        params![&default_season_id],
    )
    .map_err(|e| format!("تعذر إعادة ضبط إعدادات الجمعية: {e}"))?;

    tx.execute_batch(
        "INSERT OR IGNORE INTO social_cases (id, name, points, color, sort_order) VALUES
          ('widow', 'أرملة', 30, 'purple', 1),
          ('orphan', 'كفالة أيتام', 25, 'indigo', 2),
          ('disability', 'إعاقة / ذوو احتياجات خاصة', 25, 'rose', 3),
          ('chronic', 'مرض مزمن', 20, 'amber', 4),
          ('unemployed', 'عاطل عن العمل / بدون دخل', 20, 'orange', 5),
          ('elderly', 'كبير سن (وحيد)', 15, 'teal', 6),
          ('divorced', 'مطلقة معولة', 20, 'pink', 7),
          ('large_family', 'أسرة كثيرة العدد (6+)', 15, 'emerald', 8);",
    )
    .map_err(|e| format!("تعذر إعادة زرع الحالات الاجتماعية الافتراضية: {e}"))?;

    tx.commit()
        .map_err(|e| format!("تعذر تثبيت إعادة ضبط المصنع: {e}"))?;

    Ok("تمت إعادة ضبط المصنع وحفظ نسخة وقائية من بياناتك السابقة.".to_string())
}
