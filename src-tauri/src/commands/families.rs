use crate::db::Database;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Family {
    pub id: String,
    pub season_id: String,
    pub serial: i64,
    pub full_name: String,
    pub nid: String,
    pub phone: String,
    pub neighborhood: String,
    pub members_count: i64,
    pub monthly_income: i64,
    pub distribution_status: String,
    pub delivered_at: String,
    pub delivered_to: String,
    pub delivered_basket_type_id: String,
    pub delivered_baskets_count: i64,
    pub notes: String,
    pub avatar_filename: String,
    pub created_at: String,
    pub updated_at: String,
    pub case_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertFamilyPayload {
    pub id: Option<String>,
    pub season_id: String,
    pub serial: i64,
    pub full_name: String,
    pub nid: Option<String>,
    pub phone: Option<String>,
    pub neighborhood: Option<String>,
    pub members_count: i64,
    pub monthly_income: Option<i64>,
    pub distribution_status: Option<String>,
    pub delivered_at: Option<String>,
    pub delivered_to: Option<String>,
    pub delivered_basket_type_id: Option<String>,
    pub delivered_baskets_count: Option<i64>,
    pub notes: Option<String>,
    pub avatar_filename: Option<String>,
    pub case_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GapReport {
    pub missing: Vec<i64>,
    pub duplicates: Vec<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportFamilyRow {
    pub serial: i64,
    pub full_name: String,
    pub nid: Option<String>,
    pub phone: Option<String>,
    pub neighborhood: Option<String>,
    pub members_count: Option<i64>,
    pub monthly_income: Option<i64>,
    pub distribution_status: Option<String>,
    pub delivered_at: Option<String>,
    pub delivered_to: Option<String>,
    pub notes: Option<String>,
    pub case_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    pub inserted: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

const VALID_STATUSES: [&str; 4] = ["pending", "delivered", "postponed", "rejected"];

#[tauri::command]
pub fn list_families(db: State<'_, Database>, season_id: String) -> Result<Vec<Family>, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let mut cases_map: HashMap<String, Vec<String>> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT fc.family_id, fc.case_id
                 FROM family_cases fc
                 INNER JOIN families f ON f.id = fc.family_id
                 WHERE f.season_id = ?1",
            )
            .map_err(|e| format!("تعذر قراءة الحالات الاجتماعية للأسر: {e}"))?;

        let rows = stmt
            .query_map(params![&season_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| format!("تعذر تحميل روابط الحالات: {e}"))?;

        for row in rows {
            let (fam_id, case_id) = row.map_err(|e| format!("خطأ في قراءة رابط حالة: {e}"))?;
            cases_map.entry(fam_id).or_default().push(case_id);
        }
    }

    let mut stmt = conn
        .prepare(
            "SELECT id, season_id, serial, full_name, COALESCE(nid, ''), COALESCE(phone, ''),
                    neighborhood, members_count, monthly_income, distribution_status,
                    COALESCE(delivered_at, ''), COALESCE(delivered_to, ''),
                    COALESCE(delivered_basket_type_id, ''), COALESCE(delivered_baskets_count, 0),
                    COALESCE(notes, ''), COALESCE(avatar_filename, ''),
                    COALESCE(created_at, ''), COALESCE(updated_at, '')
             FROM families
             WHERE season_id = ?1
             ORDER BY serial ASC, id ASC",
        )
        .map_err(|e| format!("تعذر تجهيز استعلام الأسر: {e}"))?;

    let rows = stmt
        .query_map(params![&season_id], |row| {
            let id: String = row.get(0)?;
            Ok(Family {
                id,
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
                delivered_basket_type_id: row.get(12)?,
                delivered_baskets_count: row.get(13)?,
                notes: row.get(14)?,
                avatar_filename: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
                case_ids: Vec::new(),
            })
        })
        .map_err(|e| format!("تعذر جلب قائمة الأسر: {e}"))?;

    let mut families = Vec::new();
    for row in rows {
        let mut fam = row.map_err(|e| format!("خطأ في قراءة بيانات الأسرة: {e}"))?;
        if let Some(cids) = cases_map.remove(&fam.id) {
            fam.case_ids = cids;
        }
        families.push(fam);
    }

    Ok(families)
}

#[tauri::command]
pub fn upsert_family(
    db: State<'_, Database>,
    payload: UpsertFamilyPayload,
) -> Result<Family, String> {
    let season_id = payload.season_id.trim().to_string();
    if season_id.is_empty() {
        return Err("الموسم النشط غير محدد.".to_string());
    }

    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err("اسم رب الأسرة مطلوب.".to_string());
    }

    if payload.serial < 1 {
        return Err("رقم الملف يجب أن يكون عدداً موجباً (1 فأكثر).".to_string());
    }

    if payload.members_count < 1 {
        return Err("عدد أفراد الأسرة يجب أن يكون 1 على الأقل.".to_string());
    }

    let monthly_income = payload.monthly_income.unwrap_or(0);
    if monthly_income < 0 {
        return Err("الدخل الشهري لا يمكن أن يكون سالباً.".to_string());
    }

    let status = payload
        .distribution_status
        .unwrap_or_else(|| "pending".to_string());
    if !VALID_STATUSES.contains(&status.as_str()) {
        return Err("حالة التسليم غير صالحة.".to_string());
    }

    let nid = payload.nid.unwrap_or_default().trim().to_string();
    let phone = payload.phone.unwrap_or_default().trim().to_string();
    let neighborhood_raw = payload.neighborhood.unwrap_or_default().trim().to_string();
    let neighborhood = if neighborhood_raw.is_empty() {
        "غير محدد".to_string()
    } else {
        neighborhood_raw
    };
    let (delivered_at, delivered_to, delivered_basket_type_id, delivered_baskets_count) =
        if status == "delivered" {
            let count = payload.delivered_baskets_count.unwrap_or(0);
            if count < 0 {
                return Err("عدد القفف المسلَّمة لا يمكن أن يكون سالباً.".to_string());
            }
            (
                payload.delivered_at.unwrap_or_default().trim().to_string(),
                payload.delivered_to.unwrap_or_default().trim().to_string(),
                payload
                    .delivered_basket_type_id
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                count,
            )
        } else {
            (String::new(), String::new(), String::new(), 0i64)
        };
    let notes = payload.notes.unwrap_or_default().trim().to_string();
    let avatar_filename = payload.avatar_filename.unwrap_or_default().trim().to_string();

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

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    // Check duplicate serial in same season
    let dup_serial: Option<String> = conn
        .query_row(
            "SELECT full_name FROM families WHERE season_id = ?1 AND serial = ?2 AND id != ?3 LIMIT 1",
            params![&season_id, payload.serial, &id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("تعذر التحقق من تكرار رقم الملف: {e}"))?;

    if let Some(existing_name) = dup_serial {
        return Err(format!(
            "رقم الملف ({}) مستخدم مسبقاً في هذا الموسم للأسرة: {}",
            payload.serial, existing_name
        ));
    }

    // Check duplicate non-empty NID in same season
    if !nid.is_empty() {
        let dup_nid: Option<(i64, String)> = conn
            .query_row(
                "SELECT serial, full_name FROM families WHERE season_id = ?1 AND nid = ?2 AND id != ?3 LIMIT 1",
                params![&season_id, &nid, &id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|e| format!("تعذر التحقق من تكرار رقم بطاقة التعريف: {e}"))?;

        if let Some((existing_serial, existing_name)) = dup_nid {
            return Err(format!(
                "رقم بطاقة التعريف ({}) مسجل مسبقاً في هذا الموسم للملف رقم {} ({})",
                nid, existing_serial, existing_name
            ));
        }
    }

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة حفظ الأسرة: {e}"))?;

    if is_update {
        let updated = tx
            .execute(
                "UPDATE families
                 SET serial = ?1, full_name = ?2, nid = ?3, phone = ?4,
                     neighborhood = ?5, members_count = ?6, monthly_income = ?7,
                     distribution_status = ?8, delivered_at = ?9, delivered_to = ?10,
                     delivered_basket_type_id = ?11, delivered_baskets_count = ?12,
                     notes = ?13, avatar_filename = ?14,
                     updated_at = datetime('now')
                 WHERE id = ?15 AND season_id = ?16",
                params![
                    payload.serial,
                    &full_name,
                    &nid,
                    &phone,
                    &neighborhood,
                    payload.members_count,
                    monthly_income,
                    &status,
                    &delivered_at,
                    &delivered_to,
                    &delivered_basket_type_id,
                    delivered_baskets_count,
                    &notes,
                    &avatar_filename,
                    &id,
                    &season_id,
                ],
            )
            .map_err(|e| format!("تعذر تحديث بيانات الأسرة: {e}"))?;

        if updated == 0 {
            return Err("الأسرة المطلوب تعديلها غير موجودة في هذا الموسم.".to_string());
        }
    } else {
        tx.execute(
            "INSERT INTO families (
                id, season_id, serial, full_name, nid, phone, neighborhood,
                members_count, monthly_income, distribution_status,
                delivered_at, delivered_to, delivered_basket_type_id, delivered_baskets_count,
                notes, avatar_filename
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                &id,
                &season_id,
                payload.serial,
                &full_name,
                &nid,
                &phone,
                &neighborhood,
                payload.members_count,
                monthly_income,
                &status,
                &delivered_at,
                &delivered_to,
                &delivered_basket_type_id,
                delivered_baskets_count,
                &notes,
                &avatar_filename,
            ],
        )
        .map_err(|e| format!("تعذر إضافة الأسرة الجديدة: {e}"))?;
    }

    if let Some(case_ids) = payload.case_ids {
        tx.execute("DELETE FROM family_cases WHERE family_id = ?1", params![&id])
            .map_err(|e| format!("تعذر تحديث الحالات الاجتماعية للأسرة: {e}"))?;
        for cid in case_ids {
            let trimmed = cid.trim();
            if !trimmed.is_empty() {
                tx.execute(
                    "INSERT OR IGNORE INTO family_cases (family_id, case_id) VALUES (?1, ?2)",
                    params![&id, trimmed],
                )
                .map_err(|e| format!("تعذر ربط الحالة الاجتماعية بالأسرة: {e}"))?;
            }
        }
    }

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد حفظ بيانات الأسرة: {e}"))?;

    // Return the freshly saved record
    let mut fam = conn
        .query_row(
            "SELECT id, season_id, serial, full_name, COALESCE(nid, ''), COALESCE(phone, ''),
                    neighborhood, members_count, monthly_income, distribution_status,
                    COALESCE(delivered_at, ''), COALESCE(delivered_to, ''),
                    COALESCE(delivered_basket_type_id, ''), COALESCE(delivered_baskets_count, 0),
                    COALESCE(notes, ''), COALESCE(avatar_filename, ''),
                    COALESCE(created_at, ''), COALESCE(updated_at, '')
             FROM families WHERE id = ?1",
            params![&id],
            |row| {
                Ok(Family {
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
                    delivered_basket_type_id: row.get(12)?,
                    delivered_baskets_count: row.get(13)?,
                    notes: row.get(14)?,
                    avatar_filename: row.get(15)?,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                    case_ids: Vec::new(),
                })
            },
        )
        .map_err(|e| format!("تعذر استرجاع بيانات الأسرة المحفوظة: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT case_id FROM family_cases WHERE family_id = ?1")
        .map_err(|e| format!("تعذر قراءة حالات الأسرة: {e}"))?;
    let cids = stmt
        .query_map(params![&id], |row| row.get::<_, String>(0))
        .map_err(|e| format!("خطأ في قراءة حالات الأسرة: {e}"))?;
    for cid in cids {
        fam.case_ids
            .push(cid.map_err(|e| format!("خطأ في قراءة معرف الحالة: {e}"))?);
    }

    Ok(fam)
}

#[tauri::command]
pub fn deliver_family(
    db: State<'_, Database>,
    id: String,
    basket_type_id: String,
    baskets_count: i64,
    delivered_at: String,
    delivered_to: String,
) -> Result<Family, String> {
    let fam_id = id.trim().to_string();
    if fam_id.is_empty() {
        return Err("معرف الأسرة غير محدد.".to_string());
    }
    if baskets_count < 1 {
        return Err("عدد القفف المسلَّمة يجب أن يكون 1 على الأقل.".to_string());
    }

    let bt_id = basket_type_id.trim().to_string();
    let d_at = delivered_at.trim().to_string();
    let d_to = delivered_to.trim().to_string();

    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let updated = conn
        .execute(
            "UPDATE families
             SET distribution_status = 'delivered',
                 delivered_basket_type_id = ?1,
                 delivered_baskets_count = ?2,
                 delivered_at = CASE WHEN ?3 != '' THEN ?3 ELSE date('now') END,
                 delivered_to = ?4,
                 updated_at = datetime('now')
             WHERE id = ?5",
            params![&bt_id, baskets_count, &d_at, &d_to, &fam_id],
        )
        .map_err(|e| format!("تعذر تسجيل تسليم القفة: {e}"))?;

    if updated == 0 {
        return Err("الأسرة المحددة غير موجودة.".to_string());
    }

    let mut fam = conn
        .query_row(
            "SELECT id, season_id, serial, full_name, COALESCE(nid, ''), COALESCE(phone, ''),
                    neighborhood, members_count, monthly_income, distribution_status,
                    COALESCE(delivered_at, ''), COALESCE(delivered_to, ''),
                    COALESCE(delivered_basket_type_id, ''), COALESCE(delivered_baskets_count, 0),
                    COALESCE(notes, ''), COALESCE(avatar_filename, ''),
                    COALESCE(created_at, ''), COALESCE(updated_at, '')
             FROM families WHERE id = ?1",
            params![&fam_id],
            |row| {
                Ok(Family {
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
                    delivered_basket_type_id: row.get(12)?,
                    delivered_baskets_count: row.get(13)?,
                    notes: row.get(14)?,
                    avatar_filename: row.get(15)?,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                    case_ids: Vec::new(),
                })
            },
        )
        .map_err(|e| format!("تعذر استرجاع بيانات الأسرة بعد التسليم: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT case_id FROM family_cases WHERE family_id = ?1")
        .map_err(|e| format!("تعذر قراءة حالات الأسرة: {e}"))?;
    let cids = stmt
        .query_map(params![&fam_id], |row| row.get::<_, String>(0))
        .map_err(|e| format!("خطأ في قراءة حالات الأسرة: {e}"))?;
    for cid in cids {
        fam.case_ids
            .push(cid.map_err(|e| format!("خطأ في قراءة معرف الحالة: {e}"))?);
    }

    Ok(fam)
}

#[tauri::command]
pub fn delete_family(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let deleted = conn
        .execute("DELETE FROM families WHERE id = ?1", params![id.trim()])
        .map_err(|e| format!("تعذر حذف الأسرة: {e}"))?;

    if deleted == 0 {
        return Err("الأسرة غير موجودة أو تم حذفها مسبقاً.".to_string());
    }

    Ok(())
}

#[tauri::command]
pub fn bulk_update_status(
    db: State<'_, Database>,
    ids: Vec<String>,
    status: String,
    delivered_at: Option<String>,
) -> Result<usize, String> {
    if ids.is_empty() {
        return Ok(0);
    }
    if !VALID_STATUSES.contains(&status.as_str()) {
        return Err("حالة التسليم المحددة غير صالحة.".to_string());
    }

    let delivered_val = if status == "delivered" {
        delivered_at.unwrap_or_default().trim().to_string()
    } else {
        String::new()
    };

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة التحديث الجماعي: {e}"))?;

    let mut affected = 0usize;
    for raw_id in ids {
        let id = raw_id.trim();
        if id.is_empty() {
            continue;
        }
        let count = tx
            .execute(
                "UPDATE families
                 SET distribution_status = ?1,
                     delivered_at = CASE
                        WHEN ?1 = 'delivered' THEN (CASE WHEN ?2 != '' THEN ?2 ELSE datetime('now') END)
                        ELSE ''
                     END,
                     delivered_to = CASE WHEN ?1 = 'delivered' THEN delivered_to ELSE '' END,
                     delivered_basket_type_id = CASE WHEN ?1 = 'delivered' THEN delivered_basket_type_id ELSE '' END,
                     delivered_baskets_count = CASE WHEN ?1 = 'delivered' THEN delivered_baskets_count ELSE 0 END,
                     updated_at = datetime('now')
                 WHERE id = ?3",
                params![&status, &delivered_val, id],
            )
            .map_err(|e| format!("تعذر تحديث حالة الأسرة: {e}"))?;
        affected += count;
    }

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد التحديث الجماعي: {e}"))?;

    Ok(affected)
}

#[tauri::command]
pub fn check_serial_gaps(db: State<'_, Database>, season_id: String) -> Result<GapReport, String> {
    let conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let mut stmt = conn
        .prepare("SELECT serial FROM families WHERE season_id = ?1 ORDER BY serial ASC")
        .map_err(|e| format!("تعذر فحص أرقام الملفات: {e}"))?;

    let serial_rows = stmt
        .query_map(params![season_id.trim()], |row| row.get::<_, i64>(0))
        .map_err(|e| format!("تعذر قراءة أرقام الملفات: {e}"))?;

    let mut seen = HashSet::new();
    let mut duplicates_set = HashSet::new();
    let mut max_serial: i64 = 0;

    for row in serial_rows {
        let s = row.map_err(|e| format!("خطأ في قراءة رقم ملف: {e}"))?;
        if s > max_serial {
            max_serial = s;
        }
        if !seen.insert(s) {
            duplicates_set.insert(s);
        }
    }

    let mut missing = Vec::new();
    if max_serial > 0 {
        for n in 1..=max_serial {
            if !seen.contains(&n) {
                missing.push(n);
            }
        }
    }

    let mut duplicates: Vec<i64> = duplicates_set.into_iter().collect();
    duplicates.sort();

    Ok(GapReport {
        missing,
        duplicates,
    })
}

#[tauri::command]
pub fn renumber_serials(db: State<'_, Database>, season_id: String) -> Result<usize, String> {
    let sid = season_id.trim().to_string();
    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة إعادة الترقيم: {e}"))?;

    let ids: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT id FROM families WHERE season_id = ?1 ORDER BY serial ASC, id ASC")
            .map_err(|e| format!("تعذر جلب ترتيب الأسر: {e}"))?;
        let rows = stmt
            .query_map(params![&sid], |row| row.get::<_, String>(0))
            .map_err(|e| format!("تعذر قراءة معرفات الأسر: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("خطأ في قراءة معرف الأسرة: {e}"))?);
        }
        out
    };

    // Pass 1: negative temp serials to avoid UNIQUE(season_id, serial) collisions
    for (idx, fam_id) in ids.iter().enumerate() {
        let temp_serial = -((idx as i64) + 1);
        tx.execute(
            "UPDATE families SET serial = ?1 WHERE id = ?2 AND season_id = ?3",
            params![temp_serial, fam_id, &sid],
        )
        .map_err(|e| format!("تعذر تعيين الرقم المؤقت أثناء إعادة الترقيم: {e}"))?;
    }

    // Pass 2: final sequential 1..N
    for (idx, fam_id) in ids.iter().enumerate() {
        let new_serial = (idx as i64) + 1;
        tx.execute(
            "UPDATE families SET serial = ?1, updated_at = datetime('now') WHERE id = ?2 AND season_id = ?3",
            params![new_serial, fam_id, &sid],
        )
        .map_err(|e| format!("تعذر تعيين الرقم النهائي أثناء إعادة الترقيم: {e}"))?;
    }

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد إعادة الترقيم: {e}"))?;

    Ok(ids.len())
}

#[tauri::command]
pub fn bulk_import_families(
    db: State<'_, Database>,
    season_id: String,
    rows: Vec<ImportFamilyRow>,
) -> Result<ImportReport, String> {
    let sid = season_id.trim().to_string();
    if sid.is_empty() {
        return Err("الموسم النشط غير محدد.".to_string());
    }
    if rows.is_empty() {
        return Ok(ImportReport {
            inserted: 0,
            skipped: 0,
            errors: Vec::new(),
        });
    }

    let mut conn = db
        .0
        .lock()
        .map_err(|_| "تعذر الوصول إلى قاعدة البيانات".to_string())?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("تعذر بدء معاملة الاستيراد الجماعي: {e}"))?;

    let season_exists: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM seasons WHERE id = ?1",
            params![&sid],
            |row| row.get(0),
        )
        .map_err(|e| format!("تعذر التحقق من الموسم: {e}"))?;
    if season_exists == 0 {
        return Err("الموسم المحدد غير موجود.".to_string());
    }

    let mut existing_serials: HashSet<i64> = HashSet::new();
    let mut existing_nids: HashSet<String> = HashSet::new();
    {
        let mut stmt = tx
            .prepare("SELECT serial, COALESCE(nid, '') FROM families WHERE season_id = ?1")
            .map_err(|e| format!("تعذر قراءة الأسر الحالية للتحقق من التكرار: {e}"))?;
        let existing_rows = stmt
            .query_map(params![&sid], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| format!("تعذر استرجاع السجلات الحالية: {e}"))?;
        for r in existing_rows {
            let (serial, nid) = r.map_err(|e| format!("خطأ في قراءة سجل موجود: {e}"))?;
            existing_serials.insert(serial);
            let t_nid = nid.trim().to_string();
            if !t_nid.is_empty() {
                existing_nids.insert(t_nid);
            }
        }
    }

    let mut valid_case_ids: HashSet<String> = HashSet::new();
    {
        let mut stmt = tx
            .prepare("SELECT id FROM social_cases")
            .map_err(|e| format!("تعذر قراءة الحالات الاجتماعية: {e}"))?;
        let case_rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| format!("تعذر استرجاع الحالات الاجتماعية: {e}"))?;
        for r in case_rows {
            valid_case_ids.insert(r.map_err(|e| format!("خطأ في قراءة معرف حالة: {e}"))?);
        }
    }

    let mut inserted = 0usize;
    let mut skipped = 0usize;
    let mut errors = Vec::new();

    for (idx, row) in rows.into_iter().enumerate() {
        let row_num = idx + 1;
        let full_name = row.full_name.trim().to_string();
        if full_name.is_empty() {
            skipped += 1;
            errors.push(format!("الصف {row_num}: اسم رب الأسرة فارغ."));
            continue;
        }
        if row.serial < 1 {
            skipped += 1;
            errors.push(format!("الصف {row_num} ({full_name}): رقم الملف غير صالح."));
            continue;
        }
        if existing_serials.contains(&row.serial) {
            skipped += 1;
            errors.push(format!(
                "الصف {row_num} ({full_name}): رقم الملف ({}) مكرر.",
                row.serial
            ));
            continue;
        }

        let nid = row.nid.unwrap_or_default().trim().to_string();
        if !nid.is_empty() && existing_nids.contains(&nid) {
            skipped += 1;
            errors.push(format!(
                "الصف {row_num} ({full_name}): رقم بطاقة التعريف ({nid}) مكرر."
            ));
            continue;
        }

        let members_count = row.members_count.unwrap_or(1).max(1);
        let monthly_income = row.monthly_income.unwrap_or(0).max(0);
        let phone = row.phone.unwrap_or_default().trim().to_string();
        let hood_raw = row.neighborhood.unwrap_or_default().trim().to_string();
        let neighborhood = if hood_raw.is_empty() {
            "غير محدد".to_string()
        } else {
            hood_raw
        };
        let status_raw = row
            .distribution_status
            .unwrap_or_else(|| "pending".to_string())
            .trim()
            .to_string();
        let status = if VALID_STATUSES.contains(&status_raw.as_str()) {
            status_raw
        } else {
            "pending".to_string()
        };
        let delivered_at = if status == "delivered" {
            row.delivered_at.unwrap_or_default().trim().to_string()
        } else {
            String::new()
        };
        let delivered_to = if status == "delivered" {
            row.delivered_to.unwrap_or_default().trim().to_string()
        } else {
            String::new()
        };
        let notes = row.notes.unwrap_or_default().trim().to_string();
        let id = Uuid::new_v4().to_string();

        tx.execute(
            "INSERT INTO families (
                id, season_id, serial, full_name, nid, phone, neighborhood,
                members_count, monthly_income, distribution_status,
                delivered_at, delivered_to, notes, avatar_filename
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, '')",
            params![
                &id,
                &sid,
                row.serial,
                &full_name,
                &nid,
                &phone,
                &neighborhood,
                members_count,
                monthly_income,
                &status,
                &delivered_at,
                &delivered_to,
                &notes,
            ],
        )
        .map_err(|e| format!("تعذر إدراج الأسرة ({full_name}): {e}"))?;

        if let Some(case_ids) = row.case_ids {
            for cid in case_ids {
                let trimmed = cid.trim();
                if !trimmed.is_empty() && valid_case_ids.contains(trimmed) {
                    tx.execute(
                        "INSERT OR IGNORE INTO family_cases (family_id, case_id) VALUES (?1, ?2)",
                        params![&id, trimmed],
                    )
                    .map_err(|e| format!("تعذر ربط الحالة الاجتماعية أثناء الاستيراد: {e}"))?;
                }
            }
        }

        existing_serials.insert(row.serial);
        if !nid.is_empty() {
            existing_nids.insert(nid);
        }
        inserted += 1;
    }

    tx.commit()
        .map_err(|e| format!("تعذر تأكيد الاستيراد الجماعي: {e}"))?;

    Ok(ImportReport {
        inserted,
        skipped,
        errors,
    })
}
