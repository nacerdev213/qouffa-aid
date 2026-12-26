use crate::db::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

const ALLOWED_COLORS: &[&str] = &["rose", "amber", "sky", "emerald", "purple", "slate"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityTier {
    pub id: String,
    pub name: String,
    pub min_score: i64,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertPriorityTierPayload {
    pub id: Option<String>,
    pub name: String,
    pub min_score: i64,
    pub color: Option<String>,
    pub sort_order: Option<i64>,
}

fn fetch_all_tiers(conn: &rusqlite::Connection) -> Result<Vec<PriorityTier>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, min_score, color, sort_order
             FROM priority_tiers
             ORDER BY min_score DESC, sort_order ASC, name ASC",
        )
        .map_err(|e| format!("تعذر تجهيز استعلام فئات الأولوية: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(PriorityTier {
                id: row.get(0)?,
                name: row.get(1)?,
                min_score: row.get(2)?,
                color: row.get(3)?,
                sort_order: row.get(4)?,
            })
        })
        .map_err(|e| format!("تعذر جلب فئات الأولوية: {e}"))?;

    let mut tiers = Vec::new();
    for row in rows {
        tiers.push(row.map_err(|e| format!("خطأ في قراءة بيانات فئة الأولوية: {e}"))?);
    }

    Ok(tiers)
}

#[tauri::command]
pub fn list_priority_tiers(db: State<'_, Database>) -> Result<Vec<PriorityTier>, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;
    fetch_all_tiers(&conn)
}

#[tauri::command]
pub fn upsert_priority_tier(
    db: State<'_, Database>,
    payload: UpsertPriorityTierPayload,
) -> Result<PriorityTier, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("اسم فئة الأولوية مطلوب.".to_string());
    }
    if payload.min_score < 0 {
        return Err("الحد الأدنى للنقاط لا يمكن أن يكون سالباً.".to_string());
    }

    let raw_color = payload
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("slate");

    let color = if ALLOWED_COLORS.contains(&raw_color) {
        raw_color.to_string()
    } else {
        "slate".to_string()
    };

    let is_update = payload
        .id
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    let id = payload
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    // Check duplicate name
    let dup_name: Option<String> = conn
        .query_row(
            "SELECT name FROM priority_tiers WHERE lower(trim(name)) = lower(trim(?1)) AND id != ?2 LIMIT 1",
            params![&name, &id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("تعذر التحقق من تكرار اسم الفئة: {e}"))?;

    if dup_name.is_some() {
        return Err(format!("فئة الأولوية ({}) موجودة مسبقاً.", name));
    }

    // Check duplicate min_score
    let dup_score: Option<String> = conn
        .query_row(
            "SELECT name FROM priority_tiers WHERE min_score = ?1 AND id != ?2 LIMIT 1",
            params![payload.min_score, &id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("تعذر التحقق من تكرار الحد الأدنى للنقاط: {e}"))?;

    if let Some(existing_name) = dup_score {
        return Err(format!(
            "الحد الأدنى ({}) نقطة مستخدم مسبقاً للفئة ({}).",
            payload.min_score, existing_name
        ));
    }

    let sort_order = match payload.sort_order {
        Some(order) => order,
        None => {
            if is_update {
                conn.query_row(
                    "SELECT sort_order FROM priority_tiers WHERE id = ?1",
                    params![&id],
                    |row| row.get(0),
                )
                .unwrap_or(0)
            } else {
                let max_order: i64 = conn
                    .query_row(
                        "SELECT COALESCE(MAX(sort_order), 0) FROM priority_tiers",
                        [],
                        |row| row.get(0),
                    )
                    .unwrap_or(0);
                max_order + 1
            }
        }
    };

    if is_update {
        let updated = conn
            .execute(
                "UPDATE priority_tiers
                 SET name = ?1, min_score = ?2, color = ?3, sort_order = ?4
                 WHERE id = ?5",
                params![&name, payload.min_score, &color, sort_order, &id],
            )
            .map_err(|e| format!("تعذر تحديث فئة الأولوية: {e}"))?;

        if updated == 0 {
            return Err("فئة الأولوية المطلوب تعديلها غير موجودة.".to_string());
        }
    } else {
        conn.execute(
            "INSERT INTO priority_tiers (id, name, min_score, color, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![&id, &name, payload.min_score, &color, sort_order],
        )
        .map_err(|e| format!("تعذر إضافة فئة الأولوية: {e}"))?;
    }

    Ok(PriorityTier {
        id,
        name,
        min_score: payload.min_score,
        color,
        sort_order,
    })
}

#[tauri::command]
pub fn delete_priority_tier(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM priority_tiers", [], |row| row.get(0))
        .map_err(|e| format!("تعذر التحقق من عدد الفئات: {e}"))?;

    if count <= 1 {
        return Err("لا يمكن حذف آخر فئة أولوية متبقية. يجب الإبقاء على فئة واحدة على الأقل.".to_string());
    }

    let deleted = conn
        .execute(
            "DELETE FROM priority_tiers WHERE id = ?1",
            params![id.trim()],
        )
        .map_err(|e| format!("تعذر حذف فئة الأولوية: {e}"))?;

    if deleted == 0 {
        return Err("فئة الأولوية غير موجودة أو تم حذفها مسبقاً.".to_string());
    }

    Ok(())
}

#[tauri::command]
pub fn reset_default_priority_tiers(db: State<'_, Database>) -> Result<Vec<PriorityTier>, String> {
    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة استعادة الفئات الافتراضية: {e}"))?;

    tx.execute_batch(
        "DELETE FROM priority_tiers;
         INSERT INTO priority_tiers (id, name, min_score, color, sort_order) VALUES
           ('critical', 'أولوية حرجة (فئة أ)', 70, 'rose', 1),
           ('high', 'أولوية عالية (فئة ب)', 45, 'amber', 2),
           ('medium', 'أولوية متوسطة (فئة ج)', 25, 'sky', 3),
           ('normal', 'أولوية عادية (فئة د)', 0, 'slate', 4);",
    )
    .map_err(|e| format!("تعذر استعادة فئات الأولوية الافتراضية: {e}"))?;

    tx.commit()
        .map_err(|e| format!("تعذر تثبيت استعادة الفئات الافتراضية: {e}"))?;

    fetch_all_tiers(&conn)
}
