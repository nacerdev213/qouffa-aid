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
        let is_new_db = !db_path.exists();
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("تعذر فتح قاعدة البيانات: {e}"))?;

        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .map_err(|e| format!("تعذر تفعيل إعدادات SQLite: {e}"))?;

        conn.execute_batch(SCHEMA_SQL)
            .map_err(|e| format!("تعذر تهيئة مخطط قاعدة البيانات: {e}"))?;

        run_migrations(&conn)?;
        seed_clean_settings(&conn, is_new_db)?;
        seed_default_social_cases(&conn)?;
        seed_default_season(&conn)?;

        Ok(Self(Mutex::new(conn)))
    }
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool, String> {
    let sql = format!("PRAGMA table_info({table})");
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("تعذر فحص بنية الجدول {table}: {e}"))?;
    let mut rows = stmt
        .query([])
        .map_err(|e| format!("تعذر قراءة أعمدة الجدول {table}: {e}"))?;
    while let Some(row) = rows
        .next()
        .map_err(|e| format!("خطأ أثناء قراءة أعمدة الجدول {table}: {e}"))?
    {
        let name: String = row
            .get(1)
            .map_err(|e| format!("تعذر قراءة اسم العمود في {table}: {e}"))?;
        if name == column {
            return Ok(true);
        }
    }
    Ok(false)
}

fn run_migrations(conn: &Connection) -> Result<(), String> {
    if !column_exists(conn, "settings", "header_lines")? {
        conn.execute_batch(
            "ALTER TABLE settings ADD COLUMN header_lines TEXT NOT NULL DEFAULT '';",
        )
        .map_err(|e| format!("تعذر إضافة عمود header_lines إلى جدول settings: {e}"))?;
    }

    if !column_exists(conn, "seasons", "basket_period")? {
        conn.execute_batch(
            "ALTER TABLE seasons ADD COLUMN basket_period TEXT NOT NULL DEFAULT 'monthly' CHECK (basket_period IN ('weekly', 'biweekly', 'monthly'));",
        )
        .map_err(|e| format!("تعذر إضافة عمود basket_period إلى جدول seasons: {e}"))?;
    }

    if !column_exists(conn, "seasons", "cycles_count")? {
        conn.execute_batch(
            "ALTER TABLE seasons ADD COLUMN cycles_count INTEGER NOT NULL DEFAULT 1 CHECK (cycles_count >= 1);",
        )
        .map_err(|e| format!("تعذر إضافة عمود cycles_count إلى جدول seasons: {e}"))?;
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS basket_types (
            id TEXT PRIMARY KEY,
            season_id TEXT NOT NULL,
            name TEXT NOT NULL,
            min_members INTEGER NOT NULL CHECK (min_members >= 1),
            max_members INTEGER NOT NULL CHECK (max_members >= min_members),
            available_qty INTEGER NOT NULL DEFAULT 0 CHECK (available_qty >= 0),
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (season_id) REFERENCES seasons(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_basket_types_season ON basket_types(season_id);",
    )
    .map_err(|e| format!("تعذر إنشاء جدول basket_types: {e}"))?;

    if !column_exists(conn, "families", "delivered_basket_type_id")? {
        conn.execute_batch(
            "ALTER TABLE families ADD COLUMN delivered_basket_type_id TEXT DEFAULT '';",
        )
        .map_err(|e| {
            format!("تعذر إضافة عمود delivered_basket_type_id إلى جدول families: {e}")
        })?;
    }

    if !column_exists(conn, "families", "delivered_baskets_count")? {
        conn.execute_batch(
            "ALTER TABLE families ADD COLUMN delivered_baskets_count INTEGER NOT NULL DEFAULT 0 CHECK (delivered_baskets_count >= 0);",
        )
        .map_err(|e| {
            format!("تعذر إضافة عمود delivered_baskets_count إلى جدول families: {e}")
        })?;
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS priority_tiers (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            min_score INTEGER NOT NULL CHECK (min_score >= 0),
            color TEXT NOT NULL DEFAULT 'slate',
            sort_order INTEGER NOT NULL DEFAULT 0
        );",
    )
    .map_err(|e| format!("تعذر إنشاء جدول priority_tiers: {e}"))?;

    seed_default_priority_tiers(conn)?;

    Ok(())
}

pub const DEFAULT_ORG_NAME: &str = "الجمعية / اللجنة الخيرية";
pub const DEFAULT_SEASON_NAME: &str = "موسم 2026";
pub const DEFAULT_SEASON_YEAR: i64 = 2026;

pub fn seed_clean_settings(conn: &Connection, reset_existing: bool) -> Result<(), String> {
    if reset_existing {
        conn.execute(
            "INSERT OR REPLACE INTO settings (
                id, org_name, license_number, wilaya, phone, email, address,
                logo_filename, header_lines, active_season_id, updated_at
             ) VALUES (1, ?1, '', '', '', '', '', '', '', NULL, datetime('now'))",
            rusqlite::params![DEFAULT_ORG_NAME],
        )
        .map_err(|e| format!("تعذر تهيئة إعدادات الجمعية الافتراضية: {e}"))?;
    } else {
        conn.execute(
            "INSERT OR IGNORE INTO settings (
                id, org_name, license_number, wilaya, phone, email, address,
                logo_filename, header_lines, active_season_id, updated_at
             ) VALUES (1, ?1, '', '', '', '', '', '', '', NULL, datetime('now'))",
            rusqlite::params![DEFAULT_ORG_NAME],
        )
        .map_err(|e| format!("تعذر التأكد من وجود سجل الإعدادات الافتراضي: {e}"))?;
    }
    Ok(())
}

pub fn seed_default_social_cases(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM social_cases", [], |row| row.get(0))
        .map_err(|e| format!("تعذر التحقق من الحالات الاجتماعية: {e}"))?;

    if count == 0 {
        conn.execute_batch(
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
        .map_err(|e| format!("تعذر إدراج الحالات الاجتماعية الافتراضية: {e}"))?;
    }

    Ok(())
}

pub fn seed_default_priority_tiers(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM priority_tiers", [], |row| row.get(0))
        .map_err(|e| format!("تعذر التحقق من فئات الأولوية: {e}"))?;

    if count == 0 {
        conn.execute_batch(
            "INSERT INTO priority_tiers (id, name, min_score, color, sort_order) VALUES
              ('critical', 'أولوية حرجة (فئة أ)', 70, 'rose', 1),
              ('high', 'أولوية عالية (فئة ب)', 45, 'amber', 2),
              ('medium', 'أولوية متوسطة (فئة ج)', 25, 'sky', 3),
              ('normal', 'أولوية عادية (فئة د)', 0, 'slate', 4);",
        )
        .map_err(|e| format!("تعذر إدراج فئات الأولوية الافتراضية: {e}"))?;
    }

    Ok(())
}

pub fn seed_default_basket_types(conn: &Connection, season_id: &str) -> Result<(), String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM basket_types WHERE season_id = ?1",
            rusqlite::params![season_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("تعذر التحقق من فئات القفف: {e}"))?;

    if count == 0 {
        let defaults = [
            ("قفة فرد واحد", 1i64, 1i64, 1i64),
            ("قفة صغيرة", 2i64, 3i64, 2i64),
            ("قفة متوسطة", 4i64, 5i64, 3i64),
            ("قفة عائلية كبيرة", 6i64, 20i64, 4i64),
        ];
        for (name, min_members, max_members, sort_order) in defaults {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO basket_types (id, season_id, name, min_members, max_members, available_qty, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                rusqlite::params![id, season_id, name, min_members, max_members, sort_order],
            )
            .map_err(|e| format!("تعذر إدراج فئة القفة الافتراضية ({name}): {e}"))?;
        }
    }

    Ok(())
}

fn seed_default_season(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM seasons", [], |row| row.get(0))
        .map_err(|e| format!("تعذر التحقق من المواسم: {e}"))?;

    let default_season_id = if count == 0 {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO seasons (id, name, year, basket_period, cycles_count) VALUES (?1, ?2, ?3, 'monthly', 1)",
            rusqlite::params![&id, DEFAULT_SEASON_NAME, DEFAULT_SEASON_YEAR],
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
        seed_default_basket_types(conn, &season_id)?;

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
