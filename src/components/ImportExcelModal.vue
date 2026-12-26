<script setup>
import { ref, computed } from 'vue'
import Swal from 'sweetalert2'
import {
  FileSpreadsheet,
  Download,
  Upload,
  CheckCircle2,
  AlertTriangle,
  XCircle,
  X,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import {
  downloadExcelTemplate,
  parseImportWorkbook,
  normalizeNamePhoneKey,
} from '../utils/excel'

const props = defineProps({
  open: {
    type: Boolean,
    default: false,
  },
})

const emit = defineEmits(['close', 'imported'])

const familiesStore = useFamiliesStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()

const fileInput = ref(null)
const parsing = ref(false)
const importing = ref(false)
const fileName = ref('')
const detectedFormat = ref('qouffa') // 'qouffa' | 'mahfedha'
const rawParsedRows = ref([])
const unmatchedCases = ref([])

// Import options
const serialMode = ref('auto') // 'keep' | 'auto'
const parentCount = ref(1) // 1 = ولي الأمر, 2 = الأبوين
const defaultNeighborhood = ref('غير محدد')
const autoCreateCases = ref(true)
const skipExisting = ref(true)

const computedRows = computed(() => {
  const existingSerials = new Set()
  const existingNids = new Set()
  const existingNamePhones = new Set()
  let maxSerial = 0

  for (const f of familiesStore.families) {
    if (f.serial != null) {
      const s = Number(f.serial)
      existingSerials.add(s)
      if (s > maxSerial) maxSerial = s
    }
    const nid = String(f.nid || '').trim()
    if (nid) existingNids.add(nid)
    const npKey = normalizeNamePhoneKey(f.full_name, f.phone)
    if (npKey) existingNamePhones.add(npKey)
  }

  let nextSerial = maxSerial + 1
  const seenSerials = new Set()
  const seenNids = new Set()
  const seenNamePhones = new Set()

  const isMahfedha = detectedFormat.value === 'mahfedha'
  const hood = String(defaultNeighborhood.value || '').trim() || 'غير محدد'

  return rawParsedRows.value.map((r) => {
    const basePayload = { ...r.payload }
    const unmatched = r.unmatchedCaseNames || []
    let serial = basePayload.serial
    let membersCount = basePayload.members_count
    let neighborhood = basePayload.neighborhood
    let notes = basePayload.notes || ''

    if (isMahfedha && r.mahfedha) {
      membersCount = parentCount.value + r.mahfedha.totalChildren
      neighborhood = hood
      notes = r.mahfedha.baseNote
    }

    if (unmatched.length > 0 && !autoCreateCases.value) {
      const extraNote = `حالة اجتماعية: ${unmatched.join('، ')}`
      notes = notes ? `${notes} | ${extraNote}` : extraNote
    }

    const issues = []
    let state = 'valid'

    if (!basePayload.full_name) {
      state = 'invalid'
      issues.push('الاسم الكامل مفقود')
    }
    if (serialMode.value === 'keep' || !isMahfedha) {
      if (!serial || !Number.isInteger(serial) || serial < 1) {
        state = 'invalid'
        issues.push('رقم الملف غير صالح')
      }
    }
    if (Number.isNaN(membersCount) || membersCount < 1) {
      state = 'invalid'
      issues.push('عدد الأفراد غير صالح')
    }

    const nid = String(basePayload.nid || '').trim()
    const npKey = normalizeNamePhoneKey(basePayload.full_name, basePayload.phone)

    if (state === 'valid') {
      const serialConflict =
        (serialMode.value === 'keep' || !isMahfedha) &&
        (existingSerials.has(serial) || seenSerials.has(serial))
      const nidConflict = nid && (existingNids.has(nid) || seenNids.has(nid))
      const npConflict =
        npKey && (existingNamePhones.has(npKey) || seenNamePhones.has(npKey))

      if (serialConflict) {
        issues.push(
          existingSerials.has(serial)
            ? `رقم الملف (${serial}) موجود مسبقاً`
            : `رقم الملف (${serial}) مكرر داخل الملف`
        )
      }
      if (nidConflict) {
        issues.push(
          existingNids.has(nid)
            ? 'رقم بطاقة التعريف موجود مسبقاً'
            : 'رقم بطاقة التعريف مكرر داخل الملف'
        )
      }
      if (npConflict) {
        issues.push(
          existingNamePhones.has(npKey)
            ? 'الاسم والهاتف موجودان مسبقاً'
            : 'الاسم والهاتف مكرران داخل الملف'
        )
      }

      if (serialConflict || nidConflict || npConflict) {
        if (skipExisting.value || serialConflict) {
          state = 'duplicate'
        }
      }
    }

    if (state === 'valid') {
      if (isMahfedha && serialMode.value === 'auto') {
        while (existingSerials.has(nextSerial) || seenSerials.has(nextSerial)) {
          nextSerial++
        }
        serial = nextSerial++
      }
      seenSerials.add(serial)
      if (nid) seenNids.add(nid)
      if (npKey) seenNamePhones.add(npKey)
    }

    return {
      ...r,
      state,
      issues,
      payload: {
        ...basePayload,
        serial,
        neighborhood,
        members_count: membersCount,
        notes,
        distribution_status: isMahfedha ? 'pending' : basePayload.distribution_status,
        delivered_at: isMahfedha ? '' : basePayload.delivered_at,
      },
    }
  })
})

const summary = computed(() => {
  let valid = 0
  let duplicate = 0
  let invalid = 0
  for (const r of computedRows.value) {
    if (r.state === 'valid') valid++
    else if (r.state === 'duplicate') duplicate++
    else invalid++
  }
  return {
    total: computedRows.value.length,
    valid,
    duplicate,
    invalid,
  }
})

const validRows = computed(() => computedRows.value.filter((r) => r.state === 'valid'))

function resetState() {
  fileName.value = ''
  detectedFormat.value = 'qouffa'
  rawParsedRows.value = []
  unmatchedCases.value = []
  serialMode.value = 'auto'
  parentCount.value = 1
  defaultNeighborhood.value = 'غير محدد'
  autoCreateCases.value = true
  skipExisting.value = true
  if (fileInput.value) {
    fileInput.value.value = ''
  }
}

function handleClose() {
  if (importing.value) return
  resetState()
  emit('close')
}

async function handleDownloadTemplate() {
  try {
    await downloadExcelTemplate(socialCasesStore.cases, familiesStore.neighborhoods)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم تحميل قالب Excel الجاهز',
      showConfirmButton: false,
      timer: 2200,
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر تحميل القالب',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

async function handleFileChange(event) {
  const file = event.target.files?.[0]
  if (!file) return

  parsing.value = true
  fileName.value = file.name
  try {
    const result = await parseImportWorkbook(
      file,
      familiesStore.families,
      socialCasesStore.cases
    )
    detectedFormat.value = result.format || 'qouffa'
    rawParsedRows.value = result.rows || []
    unmatchedCases.value = result.unmatchedCases || []
    serialMode.value = result.format === 'mahfedha' ? 'auto' : 'keep'
  } catch (err) {
    resetState()
    Swal.fire({
      icon: 'error',
      title: 'تعذر قراءة ملف Excel',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    parsing.value = false
  }
}

async function handleConfirmImport() {
  if (validRows.value.length === 0 || !seasonsStore.activeSeasonId) return

  importing.value = true
  try {
    const newCaseIdMap = new Map()
    if (autoCreateCases.value && unmatchedCases.value.length > 0) {
      for (const caseName of unmatchedCases.value) {
        const created = await socialCasesStore.upsertSocialCase({
          name: caseName,
          points: 10,
          color: 'slate',
        })
        if (!created.ok) {
          throw new Error(created.error || `تعذر إضافة الحالة الاجتماعية: ${caseName}`)
        }
        newCaseIdMap.set(caseName, created.data.id)
      }
    }

    const payloads = validRows.value.map((r) => {
      const caseIds = Array.isArray(r.payload.case_ids) ? [...r.payload.case_ids] : []
      if (autoCreateCases.value && Array.isArray(r.unmatchedCaseNames)) {
        for (const name of r.unmatchedCaseNames) {
          const cid = newCaseIdMap.get(name)
          if (cid && !caseIds.includes(cid)) {
            caseIds.push(cid)
          }
        }
      }
      return {
        ...r.payload,
        case_ids: caseIds,
      }
    })

    const res = await familiesStore.bulkImportFamilies(seasonsStore.activeSeasonId, payloads)
    if (!res.ok) {
      Swal.fire({
        icon: 'error',
        title: 'فشل الاستيراد الجماعي',
        text: res.error || 'حدث خطأ أثناء حفظ الأسر.',
        confirmButtonText: 'حسناً',
        confirmButtonColor: '#e11d48',
      })
      return
    }

    const report = res.data
    await seasonsStore.fetchSeasons()
    emit('imported', report)
    resetState()
    emit('close')

    Swal.fire({
      icon: report.inserted > 0 ? 'success' : 'warning',
      title: 'اكتمل استيراد البيانات',
      text: `تم إدراج ${report.inserted} أسرة بنجاح${report.skipped > 0 ? ` وتخطي ${report.skipped} سجل` : ''}.`,
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'فشل الاستيراد الجماعي',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    importing.value = false
  }
}

function rowBgClass(state) {
  if (state === 'valid') return 'bg-emerald-50/50 hover:bg-emerald-50'
  if (state === 'duplicate') return 'bg-amber-50/70 hover:bg-amber-50'
  return 'bg-rose-50/70 hover:bg-rose-50'
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-[1px]"
    @click.self="handleClose"
  >
    <div class="w-full max-w-5xl max-h-[90vh] flex flex-col rounded-2xl bg-white shadow-2xl border border-slate-200 overflow-hidden">
      <!-- Header -->
      <div class="flex items-center justify-between px-5 py-4 border-b border-slate-100 bg-slate-50 shrink-0">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
            <FileSpreadsheet class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-sm font-bold text-slate-900">استيراد الأسر من ملف Excel</h3>
            <p class="text-[11px] text-slate-500">
              الموسم المستهدف: <strong class="text-brand-700">{{ seasonsStore.activeSeason?.name || '—' }}</strong>
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="handleClose"
          class="rounded-lg p-1.5 text-slate-400 hover:bg-slate-200 hover:text-slate-700"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <div class="p-5 overflow-y-auto space-y-4 flex-1">
        <!-- Actions Toolbar -->
        <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-dashed border-slate-300 bg-slate-50/70 p-4">
          <div class="flex flex-wrap items-center gap-2.5">
            <button
              type="button"
              @click="handleDownloadTemplate"
              class="inline-flex items-center gap-1.5 rounded-lg border border-brand-300 bg-white hover:bg-brand-50 px-3.5 py-2 text-xs font-semibold text-brand-800 transition-colors"
            >
              <Download class="w-4 h-4" />
              <span>تحميل القالب الجاهز (.xlsx)</span>
            </button>

            <label
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3.5 py-2 text-xs font-semibold text-white cursor-pointer shadow-sm transition-colors"
            >
              <Upload class="w-4 h-4" />
              <span>{{ parsing ? 'جارٍ القراءة...' : 'اختيار ملف Excel' }}</span>
              <input
                ref="fileInput"
                type="file"
                accept=".xlsx"
                class="hidden"
                @change="handleFileChange"
              />
            </label>
          </div>

          <div v-if="fileName" class="flex flex-wrap items-center gap-2">
            <span
              v-if="detectedFormat === 'mahfedha' && rawParsedRows.length > 0"
              class="inline-flex items-center rounded-full bg-indigo-100 text-indigo-800 border border-indigo-200 px-2.5 py-0.5 text-[11px] font-bold"
            >
              تنسيق محفظة (تلقائي)
            </span>
            <span class="text-xs font-semibold text-slate-600 truncate max-w-xs">
              الملف: <strong class="text-slate-900">{{ fileName }}</strong>
            </span>
          </div>
        </div>

        <!-- Import Options (Mahfedha + Duplicate + Unmatched Cases) -->
        <div
          v-if="rawParsedRows.length > 0"
          class="rounded-xl border border-slate-200 bg-slate-50/80 p-3.5 space-y-3"
        >
          <div
            v-if="detectedFormat === 'mahfedha'"
            class="grid grid-cols-1 md:grid-cols-3 gap-3 text-xs"
          >
            <div>
              <label class="block text-[11px] font-bold text-slate-600 mb-1">ترقيم الملفات</label>
              <select
                v-model="serialMode"
                class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-800 focus:border-brand-600 focus:outline-none"
              >
                <option value="auto">
                  إعادة ترقيم تلقائي متسلسل بعد آخر رقم في الموسم ({{ familiesStore.suggestedSerial }})
                </option>
                <option value="keep">الاحتفاظ بالأرقام الأصلية من الملف</option>
              </select>
            </div>

            <div>
              <label class="block text-[11px] font-bold text-slate-600 mb-1">
                تقدير عدد الأفراد (الأبناء + البالغين)
              </label>
              <select
                v-model.number="parentCount"
                class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-800 focus:border-brand-600 focus:outline-none"
              >
                <option :value="1">+1 لولي الأمر (الافتراضي)</option>
                <option :value="2">+2 للأبوين</option>
              </select>
            </div>

            <div>
              <label class="block text-[11px] font-bold text-slate-600 mb-1">
                الحي الافتراضي للسجلات المستوردة
              </label>
              <input
                v-model="defaultNeighborhood"
                type="text"
                list="import-neighborhoods-list"
                placeholder="غير محدد"
                class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-800 focus:border-brand-600 focus:outline-none"
              />
              <datalist id="import-neighborhoods-list">
                <option value="غير محدد" />
                <option
                  v-for="hood in familiesStore.neighborhoods"
                  :key="hood"
                  :value="hood"
                />
              </datalist>
            </div>
          </div>

          <div
            v-if="unmatchedCases.length > 0"
            class="rounded-lg border border-amber-200 bg-amber-50/70 px-3 py-2 text-xs space-y-1.5"
          >
            <label class="flex items-start gap-2 cursor-pointer font-semibold text-amber-900">
              <input
                v-model="autoCreateCases"
                type="checkbox"
                class="mt-0.5 h-3.5 w-3.5 rounded border-amber-400 text-brand-700 focus:ring-brand-600"
              />
              <span>
                إضافة الحالات الجديدة غير الموجودة تلقائياً إلى الحالات الاجتماعية (بـ 10 نقاط افتراضية)
                <span class="block text-[11px] font-normal text-amber-800">
                  عند إلغاء التحديد، تُحفظ الحالة داخل حقل الملاحظات حتى لا تضيع أي معلومة.
                </span>
              </span>
            </label>
            <div class="flex flex-wrap gap-1.5 pr-5">
              <span
                v-for="cName in unmatchedCases"
                :key="cName"
                class="inline-flex items-center rounded-full bg-white border border-amber-300 px-2 py-0.5 text-[10px] font-bold text-amber-900"
              >
                {{ cName }}
              </span>
            </div>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-2 text-xs">
            <label class="inline-flex items-center gap-2 cursor-pointer font-semibold text-slate-700">
              <input
                v-model="skipExisting"
                type="checkbox"
                class="h-3.5 w-3.5 rounded border-slate-300 text-brand-700 focus:ring-brand-600"
              />
              <span>تخطي الموجود مسبقاً (رقم التعريف أو الرقم أو الاسم+الهاتف)</span>
            </label>
            <span
              v-if="detectedFormat === 'mahfedha'"
              class="text-[11px] text-slate-500"
            >
              تُضبط حالة التسليم تلقائياً على <strong>قيد الانتظار</strong> مع تجاهل تاريخ الاستلام السابق.
            </span>
          </div>
        </div>

        <!-- Summary Badges -->
        <div v-if="computedRows.length > 0" class="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
          <div class="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-center">
            <p class="text-[11px] font-semibold text-slate-500">إجمالي الصفوف</p>
            <p class="text-base font-extrabold text-slate-900">{{ summary.total }}</p>
          </div>
          <div class="rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-center">
            <p class="text-[11px] font-semibold text-emerald-700">صفوف صحيحة</p>
            <p class="text-base font-extrabold text-emerald-800">{{ summary.valid }}</p>
          </div>
          <div class="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-center">
            <p class="text-[11px] font-semibold text-amber-700">مكررة (ستُتخطى)</p>
            <p class="text-base font-extrabold text-amber-800">{{ summary.duplicate }}</p>
          </div>
          <div class="rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-center">
            <p class="text-[11px] font-semibold text-rose-700">خاطئة (ستُتخطى)</p>
            <p class="text-base font-extrabold text-rose-800">{{ summary.invalid }}</p>
          </div>
        </div>

        <!-- Preview Table -->
        <div v-if="computedRows.length > 0" class="rounded-xl border border-slate-200 overflow-hidden">
          <div class="overflow-x-auto max-h-80">
            <table class="w-full text-right text-xs">
              <thead class="bg-slate-100 border-b border-slate-200 text-slate-700 font-bold sticky top-0">
                <tr>
                  <th class="px-3 py-2.5 w-14 text-center">الصف</th>
                  <th class="px-3 py-2.5 w-24 text-center">التحقق</th>
                  <th class="px-3 py-2.5 w-16 text-center">الملف</th>
                  <th class="px-3 py-2.5">الاسم الكامل</th>
                  <th class="px-3 py-2.5">
                    {{ detectedFormat === 'mahfedha' ? 'الهاتف' : 'رقم التعريف' }}
                  </th>
                  <th class="px-3 py-2.5">الحي</th>
                  <th class="px-3 py-2.5 w-14 text-center">الأفراد</th>
                  <th class="px-3 py-2.5">ملاحظات الفحص</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-200/70">
                <tr
                  v-for="row in computedRows"
                  :key="row.rowNumber"
                  :class="rowBgClass(row.state)"
                >
                  <td class="px-3 py-2 text-center font-mono text-slate-500">{{ row.rowNumber }}</td>
                  <td class="px-3 py-2 text-center">
                    <span
                      v-if="row.state === 'valid'"
                      class="inline-flex items-center gap-1 rounded-full bg-emerald-100 text-emerald-800 px-2 py-0.5 text-[10px] font-bold"
                    >
                      <CheckCircle2 class="w-3 h-3" />
                      صحيح
                    </span>
                    <span
                      v-else-if="row.state === 'duplicate'"
                      class="inline-flex items-center gap-1 rounded-full bg-amber-100 text-amber-800 px-2 py-0.5 text-[10px] font-bold"
                    >
                      <AlertTriangle class="w-3 h-3" />
                      مكرر
                    </span>
                    <span
                      v-else
                      class="inline-flex items-center gap-1 rounded-full bg-rose-100 text-rose-800 px-2 py-0.5 text-[10px] font-bold"
                    >
                      <XCircle class="w-3 h-3" />
                      خطأ
                    </span>
                  </td>
                  <td class="px-3 py-2 text-center font-bold text-slate-800">
                    {{ row.payload.serial || '—' }}
                  </td>
                  <td class="px-3 py-2 font-semibold text-slate-900">
                    {{ row.payload.full_name || '—' }}
                  </td>
                  <td class="px-3 py-2 font-mono text-slate-600" dir="ltr">
                    {{
                      detectedFormat === 'mahfedha'
                        ? row.payload.phone || '—'
                        : row.payload.nid || '—'
                    }}
                  </td>
                  <td class="px-3 py-2 text-slate-700">{{ row.payload.neighborhood }}</td>
                  <td class="px-3 py-2 text-center font-bold text-slate-800">
                    {{ row.payload.members_count }}
                  </td>
                  <td class="px-3 py-2 text-[11px] font-semibold text-slate-700">
                    <span v-if="row.issues.length > 0">{{ row.issues.join(' • ') }}</span>
                    <span v-else-if="row.caseLabels.length > 0" class="text-emerald-700">
                      {{ row.caseLabels.join('، ') }}
                      <template v-if="row.unmatchedCaseNames?.length">
                        • {{ row.unmatchedCaseNames.join('، ') }}
                        <span class="text-amber-700">
                          ({{ autoCreateCases ? 'ستُضاف' : 'في الملاحظات' }})
                        </span>
                      </template>
                    </span>
                    <span v-else-if="row.unmatchedCaseNames?.length" class="text-amber-700">
                      {{ row.unmatchedCaseNames.join('، ') }}
                      ({{ autoCreateCases ? 'ستُضاف' : 'في الملاحظات' }})
                    </span>
                    <span v-else class="text-emerald-700">جاهز للاستيراد</span>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div
          v-else-if="!parsing"
          class="rounded-xl border border-slate-200 bg-white p-10 text-center text-xs text-slate-500"
        >
          حمّل القالب الجاهز واملأه ببيانات الأسر، ثم اختر الملف لمعاينة الصفوف قبل تأكيد الاستيراد.
        </div>
      </div>

      <!-- Footer -->
      <div class="flex flex-wrap items-center justify-between gap-2 px-5 py-3.5 border-t border-slate-100 bg-slate-50 shrink-0">
        <p class="text-[11px] text-slate-500">
          سيتم استيراد الصفوف <strong class="text-emerald-700">الصحيحة فقط</strong> داخل معاملة واحدة آمنة.
        </p>
        <div class="flex items-center gap-2">
          <button
            type="button"
            @click="handleClose"
            :disabled="importing"
            class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700"
          >
            إلغاء
          </button>
          <button
            type="button"
            @click="handleConfirmImport"
            :disabled="validRows.length === 0 || importing"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-50 disabled:cursor-not-allowed px-4 py-2 text-xs font-semibold text-white shadow-sm"
          >
            <CheckCircle2 class="w-4 h-4" />
            <span>
              {{
                importing
                  ? 'جارٍ الاستيراد...'
                  : `تأكيد استيراد الصفوف الصحيحة فقط (${validRows.length})`
              }}
            </span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
