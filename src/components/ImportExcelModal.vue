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
import { downloadExcelTemplate, parseImportWorkbook } from '../utils/excel'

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
const parsedRows = ref([])
const summary = ref({ total: 0, valid: 0, duplicate: 0, invalid: 0 })

const validRows = computed(() => parsedRows.value.filter((r) => r.state === 'valid'))

function resetState() {
  fileName.value = ''
  parsedRows.value = []
  summary.value = { total: 0, valid: 0, duplicate: 0, invalid: 0 }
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
    parsedRows.value = result.rows
    summary.value = result.summary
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
  const payloads = validRows.value.map((r) => r.payload)
  const res = await familiesStore.bulkImportFamilies(seasonsStore.activeSeasonId, payloads)
  importing.value = false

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

          <span v-if="fileName" class="text-xs font-semibold text-slate-600 truncate max-w-xs">
            الملف: <strong class="text-slate-900">{{ fileName }}</strong>
          </span>
        </div>

        <!-- Summary Badges -->
        <div v-if="parsedRows.length > 0" class="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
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
        <div v-if="parsedRows.length > 0" class="rounded-xl border border-slate-200 overflow-hidden">
          <div class="overflow-x-auto max-h-80">
            <table class="w-full text-right text-xs">
              <thead class="bg-slate-100 border-b border-slate-200 text-slate-700 font-bold sticky top-0">
                <tr>
                  <th class="px-3 py-2.5 w-14 text-center">الصف</th>
                  <th class="px-3 py-2.5 w-24 text-center">التحقق</th>
                  <th class="px-3 py-2.5 w-16 text-center">الملف</th>
                  <th class="px-3 py-2.5">الاسم الكامل</th>
                  <th class="px-3 py-2.5">رقم التعريف</th>
                  <th class="px-3 py-2.5">الحي</th>
                  <th class="px-3 py-2.5 w-14 text-center">الأفراد</th>
                  <th class="px-3 py-2.5">ملاحظات الفحص</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-200/70">
                <tr
                  v-for="row in parsedRows"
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
                    {{ row.payload.nid || '—' }}
                  </td>
                  <td class="px-3 py-2 text-slate-700">{{ row.payload.neighborhood }}</td>
                  <td class="px-3 py-2 text-center font-bold text-slate-800">
                    {{ row.payload.members_count }}
                  </td>
                  <td class="px-3 py-2 text-[11px] font-semibold text-slate-700">
                    <span v-if="row.issues.length > 0">{{ row.issues.join(' • ') }}</span>
                    <span v-else-if="row.caseLabels.length > 0" class="text-emerald-700">
                      {{ row.caseLabels.join('، ') }}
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
