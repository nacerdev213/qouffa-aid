use crate::db::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Season {
    pub id: String,
    pub name: String,
    pub year: i64,
    pub basket_period: String,
    pub cycles_count: i64,
    pub created_at: String,
    pub families_count: i64,
    pub delivered_count: i64,
}

fn normalize_period_and_cycles(
    basket_period: Option<String>,
    cycles_count: Option<i64>,
) -> Result<(String, i64), String> {
    let period = basket_period
        .unwrap_or_else(|| "monthly".to_string())
        .trim()
        .to_lowercase();

    let default_cycles = match period.as_str() {
        "weekly" => 4,
        "biweekly" => 2,
        "monthly" => 1,
        _ => {
            return Err(
                "زمن القفة غير صالح. القيم المسموحة: أسبوعية (weekly) أو نصف شهرية (biweekly) أو شهرية (monthly)."
                    .to_string(),
            )
        }
    };

    let cycles = cycles_count.unwrap_or(default_cycles);
    if cycles < 1 {
        return Err("عدد الدورات يجب أن يكون 1 على الأقل.".to_string());
    }

    Ok((period, cycles))
}

#[tauri::command]
pub fn list_seasons(
    db: State<'_, Database>,
    active_season_id: Option<String>,
) -> Result<Vec<Season>, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    if let Some(ref sid) = active_season_id {
        let trimmed = sid.trim();
        if !trimmed.is_empty() {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM seasons WHERE id = ?1",
                    params![trimmed],
                    |row| row.get(0),
                )
                .map_err(|e| format!("تعذر التحقق من الموسم: {e}"))?;
            if exists > 0 {
                conn.execute(
                    "UPDATE settings SET active_season_id = ?1, updated_at = datetime('now') WHERE id = 1",
                    params![trimmed],
                )
                .map_err(|e| format!("تعذر تحديث الموسم النشط: {e}"))?;
            } else {
                return Err("الموسم المحدد غير موجود.".to_string());
            }
        }
    }

    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.name, s.year,
                    COALESCE(s.basket_period, 'monthly'),
                    COALESCE(s.cycles_count, 1),
                    COALESCE(s.created_at, ''),
                    COUNT(f.id) AS families_count,
                    COALESCE(SUM(CASE WHEN f.distribution_status = 'delivered' THEN 1 ELSE 0 END), 0) AS delivered_count
             FROM seasons s
             LEFT JOIN families f ON f.season_id = s.id
             GROUP BY s.id
             ORDER BY s.year DESC, s.created_at DESC",
        )
        .map_err(|e| format!("تعذر تجهيز استعلام المواسم: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Season {
                id: row.get(0)?,
                name: row.get(1)?,
                year: row.get(2)?,
                basket_period: row.get(3)?,
                cycles_count: row.get(4)?,
                created_at: row.get(5)?,
                families_count: row.get(6)?,
                delivered_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("تعذر جلب المواسم: {e}"))?;

    let mut seasons = Vec::new();
    for row in rows {
        seasons.push(row.map_err(|e| format!("خطأ في قراءة بيانات الموسم: {e}"))?);
    }

    Ok(seasons)
}

#[tauri::command]
pub fn create_season(
    db: State<'_, Database>,
    name: String,
    year: i64,
    migrate_from_id: Option<String>,
    basket_period: Option<String>,
    cycles_count: Option<i64>,
) -> Result<Season, String> {
    let trimmed_name = name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("اسم الموسم مطلوب.".to_string());
    }
    if year < 1900 || year > 3000 {
        return Err("يرجى إدخال سنة صالحة للموسم.".to_string());
    }
    let (period, cycles) = normalize_period_and_cycles(basket_period, cycles_count)?;

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة إنشاء الموسم: {e}"))?;

    let new_season_id = Uuid::new_v4().to_string();
    tx.execute(
        "INSERT INTO seasons (id, name, year, basket_period, cycles_count) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![&new_season_id, &trimmed_name, year, &period, cycles],
    )
    .map_err(|e| format!("تعذر إنشاء الموسم الجديد: {e}"))?;

    let mut migrated_count: i64 = 0;

    if let Some(ref src_raw) = migrate_from_id {
        let src_id = src_raw.trim();
        if !src_id.is_empty() {
            let exists: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM seasons WHERE id = ?1",
                    params![src_id],
                    |row| row.get(0),
                )
                .map_err(|e| format!("تعذر التحقق من الموسم المصدر للترحيل: {e}"))?;

            if exists == 0 {
                return Err("الموسم المصدر المحدد للترحيل غير موجود.".to_string());
            }

            let source_families: Vec<(
                String,
                i64,
                String,
                String,
                String,
                String,
                i64,
                i64,
                String,
                String,
            )> = {
                let mut stmt = tx
                    .prepare(
                        "SELECT id, serial, full_name, COALESCE(nid, ''), COALESCE(phone, ''),
                                neighborhood, members_count, monthly_income,
                                COALESCE(notes, ''), COALESCE(avatar_filename, '')
                         FROM families
                         WHERE season_id = ?1
                         ORDER BY serial ASC, id ASC",
                    )
                    .map_err(|e| format!("تعذر قراءة أسر الموسم المصدر: {e}"))?;

                let rows = stmt
                    .query_map(params![src_id], |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                            row.get(6)?,
                            row.get(7)?,
                            row.get(8)?,
                            row.get(9)?,
                        ))
                    })
                    .map_err(|e| format!("تعذر استرجاع أسر الموسم المصدر: {e}"))?;

                let mut out = Vec::new();
                for row in rows {
                    out.push(row.map_err(|e| format!("خطأ في قراءة أسرة للترحيل: {e}"))?);
                }
                out
            };

            let mut case_stmt = tx
                .prepare("SELECT case_id FROM family_cases WHERE family_id = ?1")
                .map_err(|e| format!("تعذر تجهيز استعلام الحالات الاجتماعية: {e}"))?;

            for (
                old_id,
                serial,
                full_name,
                nid,
                phone,
                neighborhood,
                members_count,
                monthly_income,
                notes,
                avatar_filename,
            ) in source_families
            {
                let new_family_id = Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO families (
                        id, season_id, serial, full_name, nid, phone, neighborhood,
                        members_count, monthly_income, distribution_status,
                        delivered_at, delivered_to, notes, avatar_filename
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'pending', '', '', ?10, ?11)",
                    params![
                        &new_family_id,
                        &new_season_id,
                        serial,
                        &full_name,
                        &nid,
                        &phone,
                        &neighborhood,
                        members_count,
                        monthly_income,
                        &notes,
                        &avatar_filename,
                    ],
                )
                .map_err(|e| format!("تعذر ترحيل الأسرة ({full_name}): {e}"))?;

                let case_ids: Vec<String> = {
                    let rows = case_stmt
                        .query_map(params![&old_id], |row| row.get::<_, String>(0))
                        .map_err(|e| format!("تعذر قراءة حالات الأسرة للترحيل: {e}"))?;
                    let mut cids = Vec::new();
                    for r in rows {
                        cids.push(r.map_err(|e| format!("خطأ في قراءة معرف الحالة: {e}"))?);
                    }
                    cids
                };

                for cid in case_ids {
                    tx.execute(
                        "INSERT OR IGNORE INTO family_cases (family_id, case_id) VALUES (?1, ?2)",
                        params![&new_family_id, &cid],
                    )
                    .map_err(|e| format!("تعذر نسخ الحالة الاجتماعية للأسرة المرحلة: {e}"))?;
                }

                migrated_count += 1;
            }
        }
    }

    let created_at: String = tx
        .query_row(
            "SELECT COALESCE(created_at, '') FROM seasons WHERE id = ?1",
            params![&new_season_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("تعذر قراءة تاريخ إنشاء الموسم: {e}"))?;

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد إنشاء الموسم الجديد: {e}"))?;

    Ok(Season {
        id: new_season_id,
        name: trimmed_name,
        year,
        basket_period: period,
        cycles_count: cycles,
        created_at,
        families_count: migrated_count,
        delivered_count: 0,
    })
}

#[tauri::command]
pub fn update_season_period(
    db: State<'_, Database>,
    id: String,
    basket_period: String,
    cycles_count: i64,
) -> Result<Season, String> {
    let target_id = id.trim().to_string();
    if target_id.is_empty() {
        return Err("معرف الموسم غير صالح.".to_string());
    }
    let (period, cycles) = normalize_period_and_cycles(Some(basket_period), Some(cycles_count))?;

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let updated = conn
        .execute(
            "UPDATE seasons SET basket_period = ?1, cycles_count = ?2 WHERE id = ?3",
            params![&period, cycles, &target_id],
        )
        .map_err(|e| format!("تعذر تحديث زمن القفة للموسم: {e}"))?;

    if updated == 0 {
        return Err("الموسم غير موجود.".to_string());
    }

    let season = conn
        .query_row(
            "SELECT s.id, s.name, s.year,
                    COALESCE(s.basket_period, 'monthly'),
                    COALESCE(s.cycles_count, 1),
                    COALESCE(s.created_at, ''),
                    COUNT(f.id) AS families_count,
                    COALESCE(SUM(CASE WHEN f.distribution_status = 'delivered' THEN 1 ELSE 0 END), 0) AS delivered_count
             FROM seasons s
             LEFT JOIN families f ON f.season_id = s.id
             WHERE s.id = ?1
             GROUP BY s.id",
            params![&target_id],
            |row| {
                Ok(Season {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    year: row.get(2)?,
                    basket_period: row.get(3)?,
                    cycles_count: row.get(4)?,
                    created_at: row.get(5)?,
                    families_count: row.get(6)?,
                    delivered_count: row.get(7)?,
                })
            },
        )
        .map_err(|e| format!("تعذر قراءة بيانات الموسم بعد التحديث: {e}"))?;

    Ok(season)
}

#[tauri::command]
pub fn delete_season(db: State<'_, Database>, id: String) -> Result<String, String> {
    let target_id = id.trim().to_string();
    if target_id.is_empty() {
        return Err("معرف الموسم غير صالح.".to_string());
    }

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let total_seasons: i64 = conn
        .query_row("SELECT COUNT(*) FROM seasons", [], |row| row.get(0))
        .map_err(|e| format!("تعذر حساب عدد المواسم: {e}"))?;

    if total_seasons <= 1 {
        return Err(
            "لا يمكن حذف آخر موسم متبقي في المنظومة. يجب الاحتفاظ بموسم واحد على الأقل."
                .to_string(),
        );
    }

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة حذف الموسم: {e}"))?;

    let deleted = tx
        .execute("DELETE FROM seasons WHERE id = ?1", params![&target_id])
        .map_err(|e| format!("تعذر حذف الموسم: {e}"))?;

    if deleted == 0 {
        return Err("الموسم غير موجود أو تم حذفه مسبقاً.".to_string());
    }

    let current_active: Option<String> = tx
        .query_row(
            "SELECT active_season_id FROM settings WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("تعذر قراءة الموسم النشط الحالي: {e}"))?
        .flatten();

    let next_active = if current_active.as_deref() == Some(target_id.as_str()) {
        let fallback_id: String = tx
            .query_row(
                "SELECT id FROM seasons ORDER BY year DESC, created_at DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .map_err(|e| format!("تعذر تحديد الموسم البديل: {e}"))?;

        tx.execute(
            "UPDATE settings SET active_season_id = ?1, updated_at = datetime('now') WHERE id = 1",
            params![&fallback_id],
        )
        .map_err(|e| format!("تعذر تحديث الموسم النشط: {e}"))?;
        fallback_id
    } else {
        current_active.unwrap_or_default()
    };

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد حذف الموسم: {e}"))?;

    Ok(next_active)
}
