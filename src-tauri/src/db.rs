use rusqlite::Connection;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use uuid::Uuid;

pub struct Database(pub Mutex<Connection>);

const SCHEMA_SQL: &str = include_str!("../../docs/DATABASE_SCHEMA.sql");

impl Database {
    pub fn init(app_data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(app_data_dir)
            .map_err(|e| format!("تعذر إنشاء مجلد بيانات التطبيق: {e}"))?;

        let db_path = app_data_dir.join("qouffa_aid.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("تعذر فتح قاعدة البيانات: {e}"))?;

        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .map_err(|e| format!("تعذر تفعيل إعدادات SQLite: {e}"))?;

        conn.execute_batch(SCHEMA_SQL)
            .map_err(|e| format!("تعذر تهيئة مخطط قاعدة البيانات: {e}"))?;

        seed_default_season(&conn)?;

        Ok(Self(Mutex::new(conn)))
    }
}

fn seed_default_season(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM seasons", [], |row| row.get(0))
        .map_err(|e| format!("تعذر التحقق من المواسم: {e}"))?;

    let default_season_id = if count == 0 {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO seasons (id, name, year) VALUES (?1, ?2, ?3)",
            rusqlite::params![&id, "رمضان 1447 هـ / 2026 م", 2026i64],
        )
        .map_err(|e| format!("تعذر إنشاء الموسم الافتراضي: {e}"))?;
        Some(id)
    } else {
        let first_id: Option<String> = conn
            .query_row(
                "SELECT id FROM seasons ORDER BY year DESC, created_at DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .ok();
        first_id
    };

    if let Some(season_id) = default_season_id {
        let current_active: Option<String> = conn
            .query_row(
                "SELECT active_season_id FROM settings WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .ok()
            .flatten();

        let needs_update = current_active
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true);

        if needs_update {
            conn.execute(
                "UPDATE settings SET active_season_id = ?1, updated_at = datetime('now') WHERE id = 1",
                rusqlite::params![season_id],
            )
            .map_err(|e| format!("تعذر تعيين الموسم النشط الافتراضي: {e}"))?;
        }
    }

    Ok(())
}
