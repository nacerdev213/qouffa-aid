use crate::db::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasketType {
    pub id: String,
    pub season_id: String,
    pub name: String,
    pub min_members: i64,
    pub max_members: i64,
    pub available_qty: i64,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BasketTypePayload {
    pub id: Option<String>,
    pub season_id: String,
    pub name: String,
    pub min_members: i64,
    pub max_members: i64,
    pub available_qty: i64,
    pub sort_order: Option<i64>,
}

#[tauri::command]
pub fn list_basket_types(
    db: State<'_, Database>,
    season_id: String,
) -> Result<Vec<BasketType>, String> {
    let sid = season_id.trim();
    if sid.is_empty() {
        return Ok(Vec::new());
    }

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, season_id, name, min_members, max_members, available_qty, sort_order,
                    COALESCE(created_at, '')
             FROM basket_types
             WHERE season_id = ?1
             ORDER BY sort_order ASC, min_members ASC, created_at ASC",
        )
        .map_err(|e| format!("تعذر تجهيز استعلام أنواع القفف: {e}"))?;

    let rows = stmt
        .query_map(params![sid], |row| {
            Ok(BasketType {
                id: row.get(0)?,
                season_id: row.get(1)?,
                name: row.get(2)?,
                min_members: row.get(3)?,
                max_members: row.get(4)?,
                available_qty: row.get(5)?,
                sort_order: row.get(6)?,
                created_at: row.get(7)?,
            })
        })
        .map_err(|e| format!("تعذر جلب أنواع القفف: {e}"))?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| format!("خطأ في قراءة بيانات نوع القفة: {e}"))?);
    }

    Ok(items)
}

#[tauri::command]
pub fn upsert_basket_type(
    db: State<'_, Database>,
    payload: BasketTypePayload,
) -> Result<BasketType, String> {
    let season_id = payload.season_id.trim().to_string();
    let name = payload.name.trim().to_string();

    if season_id.is_empty() {
        return Err("الموسم النشط غير محدد.".to_string());
    }
    if name.is_empty() {
        return Err("اسم نوع القفة مطلوب.".to_string());
    }
    if payload.min_members < 1 {
        return Err("الحد الأدنى لعدد الأفراد يجب أن يكون 1 على الأقل.".to_string());
    }
    if payload.max_members < payload.min_members {
        return Err("الحد الأقصى لعدد الأفراد يجب أن يكون أكبر من أو يساوي الحد الأدنى.".to_string());
    }
    if payload.available_qty < 0 {
        return Err("الكمية المتوفرة لا يمكن أن تكون سالبة.".to_string());
    }

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let season_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM seasons WHERE id = ?1",
            params![&season_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("تعذر التحقق من الموسم: {e}"))?;
    if season_exists == 0 {
        return Err("الموسم المحدد غير موجود.".to_string());
    }

    let existing_id = payload
        .id
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let overlap: Option<(String, i64, i64)> = if let Some(ref id) = existing_id {
        conn.query_row(
            "SELECT name, min_members, max_members
             FROM basket_types
             WHERE season_id = ?1
               AND id != ?2
               AND min_members <= ?4
               AND max_members >= ?3
             LIMIT 1",
            params![&season_id, id, payload.min_members, payload.max_members],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|e| format!("تعذر فحص تداخل نطاق عدد الأفراد: {e}"))?
    } else {
        conn.query_row(
            "SELECT name, min_members, max_members
             FROM basket_types
             WHERE season_id = ?1
               AND min_members <= ?3
               AND max_members >= ?2
             LIMIT 1",
            params![&season_id, payload.min_members, payload.max_members],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|e| format!("تعذر فحص تداخل نطاق عدد الأفراد: {e}"))?
    };

    if let Some((conflict_name, c_min, c_max)) = overlap {
        return Err(format!(
            "نطاق عدد الأفراد ({}-{}) يتداخل مع نوع القفة \"{}\" ({}-{}) في نفس الموسم. يرجى تعديل النطاق.",
            payload.min_members, payload.max_members, conflict_name, c_min, c_max
        ));
    }

    let target_id = if let Some(id) = existing_id {
        let sort_order = match payload.sort_order {
            Some(v) => v,
            None => conn
                .query_row(
                    "SELECT sort_order FROM basket_types WHERE id = ?1",
                    params![&id],
                    |row| row.get(0),
                )
                .unwrap_or(0),
        };

        let updated = conn
            .execute(
                "UPDATE basket_types
                 SET name = ?1, min_members = ?2, max_members = ?3,
                     available_qty = ?4, sort_order = ?5
                 WHERE id = ?6 AND season_id = ?7",
                params![
                    &name,
                    payload.min_members,
                    payload.max_members,
                    payload.available_qty,
                    sort_order,
                    &id,
                    &season_id,
                ],
            )
            .map_err(|e| format!("تعذر تحديث نوع القفة: {e}"))?;

        if updated == 0 {
            return Err("نوع القفة غير موجود أو تم حذفه مسبقاً.".to_string());
        }
        id
    } else {
        let new_id = Uuid::new_v4().to_string();
        let sort_order = match payload.sort_order {
            Some(v) => v,
            None => {
                let max_order: i64 = conn
                    .query_row(
                        "SELECT COALESCE(MAX(sort_order), 0) FROM basket_types WHERE season_id = ?1",
                        params![&season_id],
                        |row| row.get(0),
                    )
                    .unwrap_or(0);
                max_order + 1
            }
        };

        conn.execute(
            "INSERT INTO basket_types (id, season_id, name, min_members, max_members, available_qty, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                &new_id,
                &season_id,
                &name,
                payload.min_members,
                payload.max_members,
                payload.available_qty,
                sort_order,
            ],
        )
        .map_err(|e| format!("تعذر إضافة نوع القفة: {e}"))?;
        new_id
    };

    let item = conn
        .query_row(
            "SELECT id, season_id, name, min_members, max_members, available_qty, sort_order,
                    COALESCE(created_at, '')
             FROM basket_types
             WHERE id = ?1",
            params![&target_id],
            |row| {
                Ok(BasketType {
                    id: row.get(0)?,
                    season_id: row.get(1)?,
                    name: row.get(2)?,
                    min_members: row.get(3)?,
                    max_members: row.get(4)?,
                    available_qty: row.get(5)?,
                    sort_order: row.get(6)?,
                    created_at: row.get(7)?,
                })
            },
        )
        .map_err(|e| format!("تعذر قراءة بيانات نوع القفة بعد الحفظ: {e}"))?;

    Ok(item)
}

#[tauri::command]
pub fn delete_basket_type(db: State<'_, Database>, id: String) -> Result<(), String> {
    let target_id = id.trim();
    if target_id.is_empty() {
        return Err("معرف نوع القفة غير صالح.".to_string());
    }

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let deleted = conn
        .execute("DELETE FROM basket_types WHERE id = ?1", params![target_id])
        .map_err(|e| format!("تعذر حذف نوع القفة: {e}"))?;

    if deleted == 0 {
        return Err("نوع القفة غير موجود أو تم حذفه مسبقاً.".to_string());
    }

    Ok(())
}

#[tauri::command]
pub fn duplicate_baskets_from_season(
    db: State<'_, Database>,
    source_season_id: String,
    target_season_id: String,
) -> Result<i64, String> {
    let src_id = source_season_id.trim();
    let dst_id = target_season_id.trim();

    if src_id.is_empty() || dst_id.is_empty() {
        return Err("يجب تحديد الموسم المصدر والموسم الهدف.".to_string());
    }
    if src_id == dst_id {
        return Err("لا يمكن نسخ أنواع القفف إلى نفس الموسم.".to_string());
    }

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة نسخ أنواع القفف: {e}"))?;

    let src_items: Vec<(String, i64, i64, i64, i64)> = {
        let mut stmt = tx
            .prepare(
                "SELECT name, min_members, max_members, available_qty, sort_order
                 FROM basket_types
                 WHERE season_id = ?1
                 ORDER BY sort_order ASC, min_members ASC",
            )
            .map_err(|e| format!("تعذر قراءة أنواع القفف من الموسم المصدر: {e}"))?;

        let rows = stmt
            .query_map(params![src_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })
            .map_err(|e| format!("تعذر استرجاع أنواع القفف من الموسم المصدر: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("خطأ في قراءة نوع قفة: {e}"))?);
        }
        out
    };

    if src_items.is_empty() {
        return Err("لا توجد أنواع قفف في الموسم المصدر لنسخها.".to_string());
    }

    let mut inserted: i64 = 0;
    for (name, min_members, max_members, available_qty, sort_order) in src_items {
        let overlap: Option<String> = tx
            .query_row(
                "SELECT name FROM basket_types
                 WHERE season_id = ?1 AND min_members <= ?3 AND max_members >= ?2
                 LIMIT 1",
                params![dst_id, min_members, max_members],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| format!("تعذر فحص التداخل أثناء النسخ: {e}"))?;

        if overlap.is_some() {
            continue;
        }

        let new_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO basket_types (id, season_id, name, min_members, max_members, available_qty, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                &new_id,
                dst_id,
                &name,
                min_members,
                max_members,
                available_qty,
                sort_order,
            ],
        )
        .map_err(|e| format!("تعذر نسخ نوع القفة ({name}): {e}"))?;
        inserted += 1;
    }

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد نسخ أنواع القفف: {e}"))?;

    Ok(inserted)
}
