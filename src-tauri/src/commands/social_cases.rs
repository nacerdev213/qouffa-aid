use crate::db::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialCase {
    pub id: String,
    pub name: String,
    pub points: i64,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertSocialCasePayload {
    pub id: Option<String>,
    pub name: String,
    pub points: i64,
    pub color: Option<String>,
    pub sort_order: Option<i64>,
}

#[tauri::command]
pub fn list_social_cases(db: State<'_, Database>) -> Result<Vec<SocialCase>, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, name, points, color, sort_order
             FROM social_cases
             ORDER BY sort_order ASC, name ASC",
        )
        .map_err(|e| format!("تعذر تجهيز استعلام الحالات الاجتماعية: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(SocialCase {
                id: row.get(0)?,
                name: row.get(1)?,
                points: row.get(2)?,
                color: row.get(3)?,
                sort_order: row.get(4)?,
            })
        })
        .map_err(|e| format!("تعذر جلب الحالات الاجتماعية: {e}"))?;

    let mut cases = Vec::new();
    for row in rows {
        cases.push(row.map_err(|e| format!("خطأ في قراءة بيانات الحالة الاجتماعية: {e}"))?);
    }

    Ok(cases)
}

#[tauri::command]
pub fn upsert_social_case(
    db: State<'_, Database>,
    payload: UpsertSocialCasePayload,
) -> Result<SocialCase, String> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err("اسم الحالة الاجتماعية مطلوب.".to_string());
    }
    if payload.points < 0 {
        return Err("وزن النقاط لا يمكن أن يكون سالباً.".to_string());
    }

    let color = payload
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("emerald")
        .to_string();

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

    // Check duplicate name (case-insensitive)
    let dup: Option<String> = conn
        .query_row(
            "SELECT name FROM social_cases WHERE lower(trim(name)) = lower(trim(?1)) AND id != ?2 LIMIT 1",
            params![&name, &id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("تعذر التحقق من تكرار اسم الحالة الاجتماعية: {e}"))?;

    if dup.is_some() {
        return Err(format!("الحالة الاجتماعية ({}) موجودة مسبقاً.", name));
    }

    let sort_order = match payload.sort_order {
        Some(order) => order,
        None => {
            if is_update {
                conn.query_row(
                    "SELECT sort_order FROM social_cases WHERE id = ?1",
                    params![&id],
                    |row| row.get(0),
                )
                .unwrap_or(0)
            } else {
                let max_order: i64 = conn
                    .query_row(
                        "SELECT COALESCE(MAX(sort_order), 0) FROM social_cases",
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
                "UPDATE social_cases
                 SET name = ?1, points = ?2, color = ?3, sort_order = ?4
                 WHERE id = ?5",
                params![&name, payload.points, &color, sort_order, &id],
            )
            .map_err(|e| format!("تعذر تحديث الحالة الاجتماعية: {e}"))?;

        if updated == 0 {
            return Err("الحالة الاجتماعية المطلوب تعديلها غير موجودة.".to_string());
        }
    } else {
        conn.execute(
            "INSERT INTO social_cases (id, name, points, color, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![&id, &name, payload.points, &color, sort_order],
        )
        .map_err(|e| format!("تعذر إضافة الحالة الاجتماعية: {e}"))?;
    }

    Ok(SocialCase {
        id,
        name,
        points: payload.points,
        color,
        sort_order,
    })
}

#[tauri::command]
pub fn delete_social_case(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let deleted = conn
        .execute(
            "DELETE FROM social_cases WHERE id = ?1",
            params![id.trim()],
        )
        .map_err(|e| format!("تعذر حذف الحالة الاجتماعية: {e}"))?;

    if deleted == 0 {
        return Err("الحالة الاجتماعية غير موجودة أو تم حذفها مسبقاً.".to_string());
    }

    Ok(())
}
