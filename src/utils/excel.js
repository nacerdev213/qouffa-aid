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

const MAHFEDHA_CASE_REVERSE_MAP = {
  unemployed: 'بدون دخل',
  disability: 'إعاقة',
  chronic: 'مرض مزمن',
}

function extractMahfedhaStages(notes) {
  const text = String(notes || '')
  const primaryMatch = text.match(/(\d+)\s*[إا]بتدائي/)
  const middleMatch = text.match(/(\d+)\s*متوسط/)
  const secondaryMatch = text.match(/(\d+)\s*ثانوي/)
  return {
    primary: primaryMatch ? Number(primaryMatch[1]) : 0,
    middle: middleMatch ? Number(middleMatch[1]) : 0,
    secondary: secondaryMatch ? Number(secondaryMatch[1]) : 0,
  }
}

/**
 * Exports families in a format fully compatible with mahfedha-aid.
 */
export async function exportFamiliesForMahfedha(families = [], socialCases = [], seasonName = '') {
  const workbook = new ExcelJS.Workbook()
  workbook.creator = 'qouffa-aid'
  workbook.created = new Date()

  const ws = workbook.addWorksheet('جدول البيانات', {
    views: [{ rightToLeft: true, state: 'frozen', ySplit: 1 }],
  })

  const casesById = new Map()
  for (const c of socialCases) {
    casesById.set(c.id, c)
  }

  ws.columns = [
    { header: 'الرقم', key: 'serial', width: 12 },
    { header: 'الإسم و اللقب', key: 'full_name', width: 28 },
    { header: 'الحالة الاجتماعية', key: 'social_case', width: 22 },
    { header: 'الهاتف', key: 'phone', width: 16 },
    { header: 'إبتدائي', key: 'primary', width: 12 },
    { header: 'متوسط', key: 'middle', width: 12 },
    { header: 'ثانوي', key: 'secondary', width: 12 },
    { header: 'حالة الاستلام', key: 'status', width: 16 },
    { header: 'تاريخ وتوقيت الاستلام', key: 'delivered_at', width: 22 },
  ]

  styleHeaderRow(ws.getRow(1))

  families.forEach((fam, index) => {
    const firstCaseId = Array.isArray(fam.case_ids) && fam.case_ids.length > 0 ? fam.case_ids[0] : ''
    const socialCaseLabel = firstCaseId
      ? MAHFEDHA_CASE_REVERSE_MAP[firstCaseId] || casesById.get(firstCaseId)?.name || ''
      : ''
    const stages = extractMahfedhaStages(fam.notes)
    const phoneStr = fam.phone != null ? String(fam.phone).trim() : ''

    const row = ws.addRow({
      serial: fam.serial,
      full_name: fam.full_name || '',
      social_case: socialCaseLabel,
      phone: phoneStr,
      primary: stages.primary,
      middle: stages.middle,
      secondary: stages.secondary,
      status: 'في الانتظار',
      delivered_at: '',
    })

    // Ensure phone is saved as plain text to preserve leading zeros
    row.getCell(4).numFmt = '@'

    row.height = 22
    const isEven = index % 2 === 1
    row.eachCell((cell, colNumber) => {
      cell.font = BODY_FONT
      cell.border = THIN_BORDER
      cell.alignment = {
        vertical: 'middle',
        horizontal: [1, 4, 5, 6, 7, 8, 9].includes(colNumber) ? 'center' : 'right',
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
    to: 'I1',
  }

  const buffer = await workbook.xlsx.writeBuffer()
  const fileSeason = safeFileName(seasonName || 'الموسم')
  triggerDownload(buffer, `قائمة_المستفيدين_لمحفظة_${fileSeason}.xlsx`)
}

function normalizeArabic(text) {
  return String(text || '')
    .replace(/[\u064B-\u065F\u0670\u0640]/g, '')
    .replace(/[إأآٱ]/g, 'ا')
    .replace(/ى/g, 'ي')
    .replace(/ة/g, 'ه')
    .replace(/\s+/g, ' ')
    .replace(/(^|\s)و\s+/g, '$1و')
    .replace(/\s+و(?=\s|$)/g, 'و')
    .trim()
    .toLowerCase()
}

export function normalizePhone(val) {
  if (val == null) return ''
  let str = ''
  if (typeof val === 'number' && Number.isFinite(val)) {
    str = String(Math.trunc(val))
    if (/^[234567]\d{8}$/.test(str)) {
      str = '0' + str
    }
  } else {
    str = cellToString(val)
    if (/^\d+\.0+$/.test(str)) {
      str = str.replace(/\.0+$/, '')
    }
    if (/^[234567]\d{8}$/.test(str)) {
      str = '0' + str
    }
  }
  return str.trim()
}

export function normalizeNamePhoneKey(fullName, phone) {
  const n = normalizeArabic(fullName)
  const p = String(phone || '').replace(/\D+/g, '')
  if (!n || !p) return ''
  return `${n}|${p}`
}

const SMART_CASE_KEYWORDS = [
  { id: 'unemployed', patterns: ['بدون دخل', 'لا دخل', 'عاطل', 'بطال', 'بطاله', 'منعدم الدخل'] },
  { id: 'chronic', patterns: ['مرض مزمن', 'امراض مزمنه', 'مريض مزمن', 'مزمن'] },
  { id: 'disability', patterns: ['اعاقه', 'معاق', 'ذوو احتياجات', 'ذوي احتياجات', 'احتياجات خاصه'] },
  { id: 'widow', patterns: ['ارمله', 'ارمل'] },
  { id: 'orphan', patterns: ['يتيم', 'ايتام'] },
  { id: 'divorced', patterns: ['مطلقه', 'مطلق'] },
  { id: 'elderly', patterns: ['كبير سن', 'كبير السن', 'مسن', 'شيخوخه'] },
]

function parseStageCount(val) {
  const str = cellToString(val)
  if (!str) return 0
  const n = Number(str)
  if (!Number.isFinite(n) || n <= 0) return 0
  return Math.floor(n)
}

export function buildMahfedhaNotes(primary, middle, secondary) {
  const parts = []
  if (primary > 0) parts.push(`${primary} ابتدائي`)
  if (middle > 0) parts.push(`${middle} متوسط`)
  if (secondary > 0) parts.push(`${secondary} ثانوي`)
  if (parts.length === 0) return 'مستورد من محفظة'
  return `مستورد من محفظة — الأبناء: ${parts.join('، ')}`
}

/**
 * Parses an uploaded .xlsx workbook client-side and validates each row against existing families.
 * Supports both official qouffa-aid template and mahfedha-aid exports automatically.
 * Returns { format, rows, unmatchedCases, summary: { total, valid, duplicate, invalid } }.
 */
export async function parseImportWorkbook(file, existingFamilies = [], socialCases = []) {
  const arrayBuffer = await file.arrayBuffer()
  const workbook = new ExcelJS.Workbook()
  await workbook.xlsx.load(arrayBuffer)

  const ws =
    workbook.worksheets.find((sheet) => normalizeArabic(sheet.name).includes('جدول البيانات')) ||
    workbook.worksheets[0]
  if (!ws) {
    throw new Error('ملف Excel فارغ ولا يحتوي على أي ورقة عمل.')
  }

  // Build existing serial, NID, and name+phone sets
  const existingSerials = new Set()
  const existingNids = new Set()
  const existingNamePhones = new Set()
  for (const f of existingFamilies) {
    if (f.serial != null) existingSerials.add(Number(f.serial))
    const nid = String(f.nid || '').trim()
    if (nid) existingNids.add(nid)
    const npKey = normalizeNamePhoneKey(f.full_name, f.phone)
    if (npKey) existingNamePhones.add(npKey)
  }

  // Build lookup map for social cases by ID, raw name, and normalized Arabic name
  const caseLookup = new Map()
  const validCaseIds = new Set()
  const casesById = new Map()
  for (const c of socialCases) {
    if (c.id) {
      const idKey = String(c.id).trim().toLowerCase()
      caseLookup.set(idKey, c.id)
      validCaseIds.add(c.id)
      casesById.set(c.id, c)
    }
    if (c.name) {
      caseLookup.set(String(c.name).trim().toLowerCase(), c.id)
      caseLookup.set(normalizeArabic(c.name), c.id)
    }
  }

  function matchSocialCaseToken(token) {
    const rawLower = token.toLowerCase()
    const norm = normalizeArabic(token)
    if (caseLookup.has(rawLower)) return caseLookup.get(rawLower)
    if (caseLookup.has(norm)) return caseLookup.get(norm)
    for (const rule of SMART_CASE_KEYWORDS) {
      if (!validCaseIds.has(rule.id)) continue
      if (rule.patterns.some((p) => norm.includes(normalizeArabic(p)))) {
        return rule.id
      }
    }
    return null
  }

  // Inspect header row with Arabic normalization
  const normalizedHeaders = []
  const headerRow = ws.getRow(1)
  headerRow.eachCell((cell, colNumber) => {
    const raw = cellToString(cell.value)
    const norm = normalizeArabic(raw)
    if (norm) normalizedHeaders.push({ colNumber, raw, norm })
  })

  const hasNameAndSurname = normalizedHeaders.some(
    (h) => h.norm === 'الاسم واللقب' || h.norm.includes('الاسم واللقب')
  )
  const hasPrimaryCol = normalizedHeaders.some((h) => h.norm === 'ابتدائي')
  const hasMiddleCol = normalizedHeaders.some((h) => h.norm === 'متوسط')
  const hasSecondaryCol = normalizedHeaders.some((h) => h.norm === 'ثانوي')
  const isMahfedha = hasNameAndSurname && (hasPrimaryCol || hasMiddleCol || hasSecondaryCol)

  const seenBatchSerials = new Set()
  const seenBatchNids = new Set()
  const seenBatchNamePhones = new Set()
  const unmatchedSet = new Set()
  const rows = []
  let valid = 0
  let duplicate = 0
  let invalid = 0

  if (isMahfedha) {
    const mHeader = {}
    for (const h of normalizedHeaders) {
      if (h.norm === 'الرقم') mHeader.serial = h.colNumber
      else if (h.norm.includes('الاسم واللقب')) mHeader.full_name = h.colNumber
      else if (h.norm.includes('الحاله الاجتماعيه')) mHeader.social_cases = h.colNumber
      else if (h.norm.includes('الهاتف')) mHeader.phone = h.colNumber
      else if (h.norm === 'ابتدائي') mHeader.primary = h.colNumber
      else if (h.norm === 'متوسط') mHeader.middle = h.colNumber
      else if (h.norm === 'ثانوي') mHeader.secondary = h.colNumber
    }

    for (let r = 2; r <= ws.rowCount; r++) {
      const row = ws.getRow(r)
      const rawSerial = mHeader.serial ? cellToString(row.getCell(mHeader.serial).value) : ''
      const fullName = mHeader.full_name ? cellToString(row.getCell(mHeader.full_name).value) : ''
      const rawCases = mHeader.social_cases
        ? cellToString(row.getCell(mHeader.social_cases).value)
        : ''
      const phone = mHeader.phone ? normalizePhone(row.getCell(mHeader.phone).value) : ''
      const primary = mHeader.primary ? parseStageCount(row.getCell(mHeader.primary).value) : 0
      const middle = mHeader.middle ? parseStageCount(row.getCell(mHeader.middle).value) : 0
      const secondary = mHeader.secondary
        ? parseStageCount(row.getCell(mHeader.secondary).value)
        : 0

      if (!rawSerial && !fullName && !phone && !rawCases) continue

      const serialNum = rawSerial ? Number(rawSerial) : 0
      const originalSerial = Number.isInteger(serialNum) && serialNum >= 1 ? serialNum : 0
      const totalChildren = primary + middle + secondary
      const membersCount = 1 + totalChildren
      const baseNote = buildMahfedhaNotes(primary, middle, secondary)

      const caseIds = []
      const caseLabels = []
      const unmatchedCaseNames = []
      if (rawCases) {
        const tokens = rawCases
          .split(/[،,;]+/)
          .map((t) => t.trim())
          .filter(Boolean)
        for (const tok of tokens) {
          const matchedId = matchSocialCaseToken(tok)
          if (matchedId) {
            if (!caseIds.includes(matchedId)) {
              caseIds.push(matchedId)
              const cObj = casesById.get(matchedId)
              caseLabels.push(cObj ? cObj.name : tok)
            }
          } else if (!unmatchedCaseNames.includes(tok)) {
            unmatchedCaseNames.push(tok)
            unmatchedSet.add(tok)
          }
        }
      }

      const npKey = normalizeNamePhoneKey(fullName, phone)
      let state = 'valid'
      const issues = []

      if (!fullName) {
        state = 'invalid'
        issues.push('الاسم الكامل مفقود')
      }
      if (!originalSerial) {
        state = 'invalid'
        issues.push('الرقم الأصلي غير صالح')
      }

      if (state === 'valid') {
        if (existingSerials.has(originalSerial) || seenBatchSerials.has(originalSerial)) {
          state = 'duplicate'
          issues.push(
            existingSerials.has(originalSerial)
              ? `رقم الملف (${originalSerial}) موجود مسبقاً`
              : `رقم الملف (${originalSerial}) مكرر داخل الملف`
          )
        }
        if (npKey && (existingNamePhones.has(npKey) || seenBatchNamePhones.has(npKey))) {
          state = 'duplicate'
          issues.push(
            existingNamePhones.has(npKey)
              ? 'الاسم والهاتف موجودان مسبقاً'
              : 'الاسم والهاتف مكرران داخل الملف'
          )
        }
      }

      if (state === 'valid') {
        seenBatchSerials.add(originalSerial)
        if (npKey) seenBatchNamePhones.add(npKey)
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
          serial: originalSerial,
          full_name: fullName,
          nid: '',
          phone,
          neighborhood: 'غير محدد',
          members_count: membersCount,
          monthly_income: 0,
          distribution_status: 'pending',
          delivered_at: '',
          delivered_to: '',
          notes: baseNote,
          case_ids: caseIds,
        },
        caseLabels,
        unmatchedCaseNames,
        mahfedha: {
          primary,
          middle,
          secondary,
          totalChildren,
          originalSerial,
          baseNote,
        },
      })
    }

    return {
      format: 'mahfedha',
      rows,
      unmatchedCases: Array.from(unmatchedSet),
      summary: {
        total: rows.length,
        valid,
        duplicate,
        invalid,
      },
    }
  }

  // Official qouffa-aid format detection
  const headerMap = {}
  for (const h of normalizedHeaders) {
    const label = h.norm
    if (label.includes('رقم الملف') || label === 'serial') headerMap.serial = h.colNumber
    else if (label.includes('الاسم') || label.includes('name')) headerMap.full_name = h.colNumber
    else if (label.includes('التعريف') || label === 'nid') headerMap.nid = h.colNumber
    else if (label.includes('الهاتف') || label.includes('phone')) headerMap.phone = h.colNumber
    else if (label.includes('الحي') || label.includes('neighborhood')) headerMap.neighborhood = h.colNumber
    else if (label.includes('الافراد') || label.includes('members')) headerMap.members_count = h.colNumber
    else if (label.includes('الدخل') || label.includes('income')) headerMap.monthly_income = h.colNumber
    else if (label.includes('الحالات الاجتماعيه') || label.includes('cases')) headerMap.social_cases = h.colNumber
    else if (label.includes('حاله التسليم') || label === 'status') headerMap.distribution_status = h.colNumber
    else if (label.includes('تاريخ التسليم') || label.includes('delivered')) headerMap.delivered_at = h.colNumber
    else if (label.includes('ملاحظات') || label.includes('notes')) headerMap.notes = h.colNumber
  }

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

  for (let r = 2; r <= ws.rowCount; r++) {
    const row = ws.getRow(r)
    const rawSerial = cellToString(row.getCell(col.serial).value)
    const fullName = cellToString(row.getCell(col.full_name).value)
    const nid = cellToString(row.getCell(col.nid).value)
    const phone = normalizePhone(row.getCell(col.phone).value)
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
    const unmatchedCaseNames = []
    if (rawCases) {
      const tokens = rawCases.split(/[،,;]/).map((t) => t.trim()).filter(Boolean)
      for (const tok of tokens) {
        const matchedId = matchSocialCaseToken(tok)
        if (matchedId) {
          if (!caseIds.includes(matchedId)) {
            caseIds.push(matchedId)
            const cObj = casesById.get(matchedId)
            caseLabels.push(cObj ? cObj.name : tok)
          }
        } else if (!unmatchedCaseNames.includes(tok)) {
          unmatchedCaseNames.push(tok)
          unmatchedSet.add(tok)
        }
      }
    }

    const npKey = normalizeNamePhoneKey(fullName, phone)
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
      if (npKey && (existingNamePhones.has(npKey) || seenBatchNamePhones.has(npKey))) {
        state = 'duplicate'
        issues.push(
          existingNamePhones.has(npKey)
            ? 'الاسم والهاتف موجودان مسبقاً'
            : 'الاسم والهاتف مكرران داخل الملف'
        )
      }
    }

    if (state === 'valid') {
      seenBatchSerials.add(serialNum)
      if (nid) seenBatchNids.add(nid)
      if (npKey) seenBatchNamePhones.add(npKey)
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
      unmatchedCaseNames,
    })
  }

  return {
    format: 'qouffa',
    rows,
    unmatchedCases: Array.from(unmatchedSet),
    summary: {
      total: rows.length,
      valid,
      duplicate,
      invalid,
    },
  }
}
