import ExcelJS from 'exceljs'
import { calculatePriorityScore, getPriorityTier } from './scoring'

const STATUS_TO_AR = {
  pending: 'قيد الانتظار',
  delivered: 'تم التسليم',
  postponed: 'مؤجل',
  rejected: 'مرفوض',
}

const AR_TO_STATUS = {
  'قيد الانتظار': 'pending',
  'تم التسليم': 'delivered',
  'مؤجل': 'postponed',
  'مرفوض': 'rejected',
  pending: 'pending',
  delivered: 'delivered',
  postponed: 'postponed',
  rejected: 'rejected',
}

const EMERALD_FILL = {
  type: 'pattern',
  pattern: 'solid',
  fgColor: { argb: 'FF047857' },
}

const HEADER_FONT = {
  name: 'Cairo',
  size: 11,
  bold: true,
  color: { argb: 'FFFFFFFF' },
}

const BODY_FONT = {
  name: 'Cairo',
  size: 10,
  color: { argb: 'FF1E293B' },
}

const THIN_BORDER = {
  top: { style: 'thin', color: { argb: 'FFE2E8F0' } },
  left: { style: 'thin', color: { argb: 'FFE2E8F0' } },
  bottom: { style: 'thin', color: { argb: 'FFE2E8F0' } },
  right: { style: 'thin', color: { argb: 'FFE2E8F0' } },
}

function triggerDownload(buffer, filename) {
  const blob = new Blob([buffer], {
    type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

function safeFileName(name) {
  return String(name || 'ramadan')
    .trim()
    .replace(/[\\/:*?"<>|]+/g, '-')
    .replace(/\s+/g, '_')
}

function styleHeaderRow(row) {
  row.height = 28
  row.eachCell((cell) => {
    cell.fill = EMERALD_FILL
    cell.font = HEADER_FONT
    cell.alignment = { vertical: 'middle', horizontal: 'center', wrapText: true }
    cell.border = THIN_BORDER
  })
}

function cellToString(val) {
  if (val == null) return ''
  if (typeof val === 'object') {
    if (val.text != null) return String(val.text).trim()
    if (val.result != null) return String(val.result).trim()
    if (Array.isArray(val.richText)) {
      return val.richText.map((part) => part.text || '').join('').trim()
    }
    if (val instanceof Date) {
      return val.toISOString().slice(0, 10)
    }
  }
  return String(val).trim()
}

/**
 * Generates an Arabic RTL .xlsx import template with Excel Data Validation dropdowns
 * and a helper sheet listing social cases and neighborhoods.
 */
export async function downloadExcelTemplate(socialCases = [], neighborhoods = []) {
  const workbook = new ExcelJS.Workbook()
  workbook.creator = 'qouffa-aid'
  workbook.created = new Date()

  const ws = workbook.addWorksheet('نموذج الأسر', {
    views: [{ rightToLeft: true, state: 'frozen', ySplit: 1 }],
  })

  ws.columns = [
    { header: 'رقم الملف', key: 'serial', width: 12 },
    { header: 'الاسم الكامل', key: 'full_name', width: 28 },
    { header: 'رقم التعريف', key: 'nid', width: 22 },
    { header: 'الهاتف', key: 'phone', width: 16 },
    { header: 'الحي', key: 'neighborhood', width: 20 },
    { header: 'عدد الأفراد', key: 'members_count', width: 13 },
    { header: 'الدخل الشهري', key: 'monthly_income', width: 15 },
    { header: 'الحالات الاجتماعية', key: 'social_cases', width: 30 },
    { header: 'حالة التسليم', key: 'distribution_status', width: 16 },
    { header: 'تاريخ التسليم', key: 'delivered_at', width: 18 },
    { header: 'ملاحظات', key: 'notes', width: 28 },
  ]

  styleHeaderRow(ws.getRow(1))

  // Sample example row so users immediately see the expected format
  const sampleCaseNames = socialCases.slice(0, 2).map((c) => c.name).join('، ')
  const sampleHood = neighborhoods.length > 0 ? neighborhoods[0] : 'الحي المركزي'
  const sampleRow = ws.addRow({
    serial: 1,
    full_name: 'مثال: بن علي محمد (يمكنك حذف هذا الصف)',
    nid: '100000000000000001',
    phone: '0550000000',
    neighborhood: sampleHood,
    members_count: 5,
    monthly_income: 12000,
    social_cases: sampleCaseNames,
    distribution_status: 'قيد الانتظار',
    delivered_at: '',
    notes: 'افصل بين الحالات الاجتماعية بفاصلة عربية (،) أو إنجليزية (,)',
  })
  sampleRow.height = 22
  sampleRow.eachCell((cell) => {
    cell.font = { ...BODY_FONT, italic: true, color: { argb: 'FF64748B' } }
    cell.alignment = { vertical: 'middle', horizontal: 'right', wrapText: true }
    cell.border = THIN_BORDER
    cell.fill = {
      type: 'pattern',
      pattern: 'solid',
      fgColor: { argb: 'FFF8FAFC' },
    }
  })

  // Helper sheet for social cases & dropdown sources
  const helperWs = workbook.addWorksheet('مرجع الحالات والأحياء', {
    views: [{ rightToLeft: true, state: 'frozen', ySplit: 1 }],
  })
  helperWs.columns = [
    { header: 'المعرف (ID)', key: 'id', width: 28 },
    { header: 'اسم الحالة الاجتماعية', key: 'name', width: 28 },
    { header: 'النقاط', key: 'points', width: 12 },
    { header: 'قائمة الأحياء المتاحة', key: 'hood', width: 24 },
  ]
  styleHeaderRow(helperWs.getRow(1))

  const cleanHoods = Array.from(
    new Set((neighborhoods || []).map((h) => String(h || '').trim()).filter(Boolean))
  )
  const maxRows = Math.max(socialCases.length, cleanHoods.length, 1)
  for (let i = 0; i < maxRows; i++) {
    const c = socialCases[i]
    const h = cleanHoods[i]
    const row = helperWs.addRow({
      id: c ? c.id : '',
      name: c ? c.name : '',
      points: c ? Number(c.points) || 0 : '',
      hood: h || '',
    })
    row.eachCell((cell) => {
      cell.font = BODY_FONT
      cell.alignment = { vertical: 'middle', horizontal: 'right' }
      cell.border = THIN_BORDER
    })
  }

  // Native Excel Data Validation dropdowns for rows 2..500
  const statusFormula = '"قيد الانتظار,تم التسليم,مؤجل,مرفوض"'
  for (let r = 2; r <= 500; r++) {
    // Status dropdown (Column I)
    ws.getCell(`I${r}`).dataValidation = {
      type: 'list',
      allowBlank: true,
      formulae: [statusFormula],
      showErrorMessage: true,
      errorTitle: 'قيمة غير صالحة',
      error: 'يرجى اختيار حالة تسليم من القائمة المنسدلة.',
    }

    // Neighborhood dropdown (Column E) when neighborhoods exist
    if (cleanHoods.length > 0) {
      ws.getCell(`E${r}`).dataValidation = {
        type: 'list',
        allowBlank: true,
        formulae: [`'مرجع الحالات والأحياء'!$D$2:$D$${cleanHoods.length + 1}`],
        showErrorMessage: false,
      }
    }
  }

  const buffer = await workbook.xlsx.writeBuffer()
  triggerDownload(buffer, 'قالب_استيراد_الأسر_قفة_رمضان.xlsx')
}

/**
 * Exports the provided families list (current or filtered) to a styled Arabic RTL .xlsx file.
 */
export async function exportFamiliesToExcel(families = [], socialCases = [], seasonName = '') {
  const workbook = new ExcelJS.Workbook()
  workbook.creator = 'qouffa-aid'
  workbook.created = new Date()

  const ws = workbook.addWorksheet('سجل الأسر', {
    views: [{ rightToLeft: true, state: 'frozen', ySplit: 1 }],
  })

  const casesById = new Map()
  for (const c of socialCases) {
    casesById.set(c.id, c)
  }

  ws.columns = [
    { header: 'رقم الملف', key: 'serial', width: 12 },
    { header: 'الاسم', key: 'full_name', width: 26 },
    { header: 'رقم التعريف', key: 'nid', width: 22 },
    { header: 'الهاتف', key: 'phone', width: 16 },
    { header: 'الحي', key: 'neighborhood', width: 20 },
    { header: 'عدد الأفراد', key: 'members_count', width: 12 },
    { header: 'الدخل', key: 'monthly_income', width: 14 },
    { header: 'الحالات الاجتماعية', key: 'social_cases', width: 28 },
    { header: 'نقاط الأولوية', key: 'score', width: 14 },
    { header: 'الفئة', key: 'tier', width: 22 },
    { header: 'حالة التسليم', key: 'status', width: 15 },
    { header: 'تاريخ التسليم', key: 'delivered_at', width: 18 },
    { header: 'ملاحظات', key: 'notes', width: 28 },
  ]

  styleHeaderRow(ws.getRow(1))

  families.forEach((fam, index) => {
    const score = calculatePriorityScore(fam, socialCases)
    const tier = getPriorityTier(score)
    const caseNames = Array.isArray(fam.case_ids)
      ? fam.case_ids
          .map((cid) => casesById.get(cid)?.name)
          .filter(Boolean)
          .join('، ')
      : ''

    const row = ws.addRow({
      serial: fam.serial,
      full_name: fam.full_name || '',
      nid: fam.nid || '',
      phone: fam.phone || '',
      neighborhood: fam.neighborhood || 'غير محدد',
      members_count: Number(fam.members_count) || 1,
      monthly_income: Number(fam.monthly_income) || 0,
      social_cases: caseNames,
      score,
      tier: tier.label,
      status: STATUS_TO_AR[fam.distribution_status] || 'قيد الانتظار',
      delivered_at: fam.delivered_at || '',
      notes: fam.notes || '',
    })

    row.height = 22
    const isEven = index % 2 === 1
    row.eachCell((cell, colNumber) => {
      cell.font = BODY_FONT
      cell.border = THIN_BORDER
      cell.alignment = {
        vertical: 'middle',
        horizontal: [1, 6, 7, 9, 11].includes(colNumber) ? 'center' : 'right',
        wrapText: colNumber === 8 || colNumber === 13,
      }
      if (isEven) {
        cell.fill = {
          type: 'pattern',
          pattern: 'solid',
          fgColor: { argb: 'FFF8FAFC' },
        }
      }
    })
  })

  ws.autoFilter = {
    from: 'A1',
    to: 'M1',
  }

  const buffer = await workbook.xlsx.writeBuffer()
  const stamp = new Date().toISOString().slice(0, 10)
  const fileSeason = safeFileName(seasonName || 'الموسم')
  triggerDownload(buffer, `قفة_رمضان_${fileSeason}_${stamp}.xlsx`)
}

/**
 * Parses an uploaded .xlsx workbook client-side and validates each row against existing families.
 * Returns { rows, summary: { total, valid, duplicate, invalid } }.
 */
export async function parseImportWorkbook(file, existingFamilies = [], socialCases = []) {
  const arrayBuffer = await file.arrayBuffer()
  const workbook = new ExcelJS.Workbook()
  await workbook.xlsx.load(arrayBuffer)

  const ws = workbook.worksheets[0]
  if (!ws) {
    throw new Error('ملف Excel فارغ ولا يحتوي على أي ورقة عمل.')
  }

  // Build existing serial and NID sets
  const existingSerials = new Set()
  const existingNids = new Set()
  for (const f of existingFamilies) {
    if (f.serial != null) existingSerials.add(Number(f.serial))
    const nid = String(f.nid || '').trim()
    if (nid) existingNids.add(nid)
  }

  // Build lookup map for social cases by ID and by normalized name
  const caseLookup = new Map()
  for (const c of socialCases) {
    if (c.id) caseLookup.set(String(c.id).trim().toLowerCase(), c.id)
    if (c.name) caseLookup.set(String(c.name).trim().toLowerCase(), c.id)
  }

  // Detect columns from header row
  const headerMap = {}
  const headerRow = ws.getRow(1)
  headerRow.eachCell((cell, colNumber) => {
    const label = cellToString(cell.value).toLowerCase()
    if (!label) return
    if (label.includes('رقم الملف') || label === 'serial') headerMap.serial = colNumber
    else if (label.includes('الاسم') || label.includes('name')) headerMap.full_name = colNumber
    else if (label.includes('التعريف') || label === 'nid') headerMap.nid = colNumber
    else if (label.includes('الهاتف') || label.includes('phone')) headerMap.phone = colNumber
    else if (label.includes('الحي') || label.includes('neighborhood')) headerMap.neighborhood = colNumber
    else if (label.includes('الأفراد') || label.includes('members')) headerMap.members_count = colNumber
    else if (label.includes('الدخل') || label.includes('income')) headerMap.monthly_income = colNumber
    else if (label.includes('الحالات الاجتماعية') || label.includes('cases')) headerMap.social_cases = colNumber
    else if (label.includes('حالة التسليم') || label === 'status') headerMap.distribution_status = colNumber
    else if (label.includes('تاريخ التسليم') || label.includes('delivered')) headerMap.delivered_at = colNumber
    else if (label.includes('ملاحظات') || label.includes('notes')) headerMap.notes = colNumber
  })

  // Positional fallback if headers weren't matched
  const col = {
    serial: headerMap.serial || 1,
    full_name: headerMap.full_name || 2,
    nid: headerMap.nid || 3,
    phone: headerMap.phone || 4,
    neighborhood: headerMap.neighborhood || 5,
    members_count: headerMap.members_count || 6,
    monthly_income: headerMap.monthly_income || 7,
    social_cases: headerMap.social_cases || 8,
    distribution_status: headerMap.distribution_status || 9,
    delivered_at: headerMap.delivered_at || 10,
    notes: headerMap.notes || 11,
  }

  const seenBatchSerials = new Set()
  const seenBatchNids = new Set()
  const rows = []
  let valid = 0
  let duplicate = 0
  let invalid = 0

  for (let r = 2; r <= ws.rowCount; r++) {
    const row = ws.getRow(r)
    const rawSerial = cellToString(row.getCell(col.serial).value)
    const fullName = cellToString(row.getCell(col.full_name).value)
    const nid = cellToString(row.getCell(col.nid).value)
    const phone = cellToString(row.getCell(col.phone).value)
    const neighborhood = cellToString(row.getCell(col.neighborhood).value) || 'غير محدد'
    const rawMembers = cellToString(row.getCell(col.members_count).value)
    const rawIncome = cellToString(row.getCell(col.monthly_income).value)
    const rawCases = cellToString(row.getCell(col.social_cases).value)
    const rawStatus = cellToString(row.getCell(col.distribution_status).value)
    const deliveredAt = cellToString(row.getCell(col.delivered_at).value)
    const notes = cellToString(row.getCell(col.notes).value)

    // Skip completely empty trailing rows
    if (!rawSerial && !fullName && !nid && !phone) continue

    const serialNum = Number(rawSerial)
    const membersNum = rawMembers ? Number(rawMembers) : 1
    const incomeNum = rawIncome ? Number(rawIncome) : 0
    const status = AR_TO_STATUS[rawStatus] || 'pending'

    const caseIds = []
    const caseLabels = []
    if (rawCases) {
      const tokens = rawCases.split(/[،,;]/).map((t) => t.trim()).filter(Boolean)
      for (const tok of tokens) {
        const matchedId = caseLookup.get(tok.toLowerCase())
        if (matchedId && !caseIds.includes(matchedId)) {
          caseIds.push(matchedId)
          const cObj = socialCases.find((sc) => sc.id === matchedId)
          caseLabels.push(cObj ? cObj.name : tok)
        }
      }
    }

    let state = 'valid'
    const issues = []

    if (!fullName) {
      state = 'invalid'
      issues.push('الاسم الكامل مفقود')
    }
    if (!rawSerial || !Number.isInteger(serialNum) || serialNum < 1) {
      state = 'invalid'
      issues.push('رقم الملف غير صالح')
    }
    if (Number.isNaN(membersNum) || membersNum < 1) {
      state = 'invalid'
      issues.push('عدد الأفراد غير صالح')
    }

    if (state === 'valid') {
      if (existingSerials.has(serialNum) || seenBatchSerials.has(serialNum)) {
        state = 'duplicate'
        issues.push(
          existingSerials.has(serialNum)
            ? `رقم الملف (${serialNum}) موجود مسبقاً`
            : `رقم الملف (${serialNum}) مكرر داخل الملف`
        )
      }
      if (nid && (existingNids.has(nid) || seenBatchNids.has(nid))) {
        state = 'duplicate'
        issues.push(
          existingNids.has(nid)
            ? 'رقم بطاقة التعريف موجود مسبقاً'
            : 'رقم بطاقة التعريف مكرر داخل الملف'
        )
      }
    }

    if (state === 'valid') {
      seenBatchSerials.add(serialNum)
      if (nid) seenBatchNids.add(nid)
      valid++
    } else if (state === 'duplicate') {
      duplicate++
    } else {
      invalid++
    }

    rows.push({
      rowNumber: r,
      state,
      issues,
      payload: {
        serial: Number.isInteger(serialNum) && serialNum >= 1 ? serialNum : 0,
        full_name: fullName,
        nid,
        phone,
        neighborhood,
        members_count: Number.isFinite(membersNum) && membersNum >= 1 ? Math.floor(membersNum) : 1,
        monthly_income: Number.isFinite(incomeNum) && incomeNum >= 0 ? Math.floor(incomeNum) : 0,
        distribution_status: status,
        delivered_at: status === 'delivered' ? deliveredAt : '',
        delivered_to: '',
        notes,
        case_ids: caseIds,
      },
      caseLabels,
    })
  }

  return {
    rows,
    summary: {
      total: rows.length,
      valid,
      duplicate,
      invalid,
    },
  }
}
