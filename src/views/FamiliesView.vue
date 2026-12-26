<script setup>
import { ref, computed, watch, nextTick, onMounted, onUnmounted } from 'vue'
import Swal from 'sweetalert2'
import {
  Search,
  CheckCircle2,
  Clock,
  Pencil,
  Trash2,
  Users,
  RotateCcw,
  UserPlus,
  FileSpreadsheet,
  FileText,
  BarChart3,
  Download,
  Printer,
  X,
  CheckSquare,
  Hash,
  Award,
  RectangleHorizontal,
  RectangleVertical,
  Filter,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { usePriorityTiersStore } from '../stores/priorityTiersStore'
import { useBasketsStore } from '../stores/basketsStore'
import {
  calculatePriorityScore,
  getPriorityTier,
  getCaseColorMeta,
} from '../utils/scoring'
import { exportFamiliesToExcel, exportFamiliesForMahfedha } from '../utils/excel'
import FamilyFormModal from '../components/FamilyFormModal.vue'
import DeliverBasketModal from '../components/DeliverBasketModal.vue'
import ImportExcelModal from '../components/ImportExcelModal.vue'
import FamilyFormPrint from '../components/print/FamilyFormPrint.vue'
import DistributionRegisterPrint from '../components/print/DistributionRegisterPrint.vue'
import SummaryReportPrint from '../components/print/SummaryReportPrint.vue'

const SELECTED_IDS_KEY = 'qouffa_selected_family_ids'
const ORIENTATION_STYLE_ID = 'qouffa-dynamic-page-orientation'

const familiesStore = useFamiliesStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const basketsStore = useBasketsStore()

const selectedIds = ref([])
const modalOpen = ref(false)
const deliverModalOpen = ref(false)
const deliveringFamily = ref(null)
const importModalOpen = ref(false)
const editingFamily = ref(null)
const exporting = ref(false)
const exportingMahfedha = ref(false)

// Print Options Modal state
const printModalOpen = ref(false)
const printDocType = ref('register') // register | forms | summary
const printScope = ref('all') // all | selected | range | priority
const printRangeFrom = ref(1)
const printRangeTo = ref(1)
const printPriorityLimitMode = ref('all') // all | custom
const printPriorityLimit = ref(50)
const printDeliveryFilter = ref('all') // all | pending | delivered
const printOrientation = ref('landscape') // landscape | portrait
const preparingPrint = ref(false)

// Direct single-family quick print state
const quickSingleFamily = ref(null)
const printLogoDataUri = ref('')

// Sync selectedIds to sessionStorage for ReportsView
watch(
  selectedIds,
  (ids) => {
    try {
      sessionStorage.setItem(SELECTED_IDS_KEY, JSON.stringify(ids))
    } catch {
      // ignore storage errors
    }
  },
  { deep: true }
)

watch(printDocType, (val) => {
  printOrientation.value = val === 'register' ? 'landscape' : 'portrait'
})

const serialBounds = computed(() => {
  if (familiesStore.families.length === 0) return { min: 1, max: 1 }
  let min = Infinity
  let max = -Infinity
  for (const f of familiesStore.families) {
    const s = Number(f.serial)
    if (!Number.isFinite(s)) continue
    if (s < min) min = s
    if (s > max) max = s
  }
  return min === Infinity ? { min: 1, max: 1 } : { min, max }
})

const printBaseByDelivery = computed(() => {
  let list = [...familiesStore.families].sort((a, b) => Number(a.serial) - Number(b.serial))
  if (printDocType.value === 'register') {
    list = list.filter((f) => f.distribution_status !== 'rejected')
  }
  if (printDeliveryFilter.value === 'pending') {
    list = list.filter((f) => f.distribution_status === 'pending')
  } else if (printDeliveryFilter.value === 'delivered') {
    list = list.filter((f) => f.distribution_status === 'delivered')
  }
  return list
})

const printTargetFamilies = computed(() => {
  let list = printBaseByDelivery.value
  if (printScope.value === 'selected') {
    const set = new Set(selectedIds.value)
    list = list.filter((f) => set.has(f.id))
  } else if (printScope.value === 'range') {
    const from = Math.min(Number(printRangeFrom.value) || 0, Number(printRangeTo.value) || 0)
    const to = Math.max(Number(printRangeFrom.value) || 0, Number(printRangeTo.value) || 0)
    list = list.filter((f) => Number(f.serial) >= from && Number(f.serial) <= to)
  } else if (printScope.value === 'priority') {
    const cases = socialCasesStore.cases
    list = [...list].sort((a, b) => {
      const diff = calculatePriorityScore(b, cases) - calculatePriorityScore(a, cases)
      return diff !== 0 ? diff : Number(a.serial) - Number(b.serial)
    })
    if (printPriorityLimitMode.value === 'custom') {
      const limit = Math.max(1, Math.floor(Number(printPriorityLimit.value) || 1))
      list = list.slice(0, limit)
    }
  }
  return list
})

const printTargetMembers = computed(() =>
  printTargetFamilies.value.reduce((s, f) => s + (Number(f.members_count) || 0), 0)
)

const printRegisterSubtitle = computed(() => {
  const parts = []
  if (printScope.value === 'range') {
    parts.push(`نطاق الملفات: من ${printRangeFrom.value} إلى ${printRangeTo.value}`)
  } else if (printScope.value === 'priority') {
    parts.push('مرتبة تنازلياً حسب الأولوية')
  } else if (printScope.value === 'selected') {
    parts.push('قائمة محددة يدوياً')
  }
  if (printDeliveryFilter.value === 'pending') parts.push('قيد الانتظار فقط')
  else if (printDeliveryFilter.value === 'delivered') parts.push('المسلّمون فقط')
  return parts.join(' • ')
})

function applyDynamicPageOrientation(orient) {
  removeDynamicPageOrientation()
  const style = document.createElement('style')
  style.id = ORIENTATION_STYLE_ID
  style.textContent = `@media print { @page { size: A4 ${orient}; margin: 0 !important; } }`
  document.head.appendChild(style)
}

function removeDynamicPageOrientation() {
  const existing = document.getElementById(ORIENTATION_STYLE_ID)
  if (existing) existing.remove()
}

async function ensurePrintLogo() {
  const filename = settingsStore.settings.logo_filename
  if (filename) {
    printLogoDataUri.value = (await familiesStore.loadAvatar(filename)) || ''
  } else {
    printLogoDataUri.value = ''
  }
}

async function preloadAvatars(list) {
  const tasks = []
  for (const fam of list) {
    if (fam?.avatar_filename && !familiesStore.avatarCache[fam.avatar_filename]) {
      tasks.push(familiesStore.loadAvatar(fam.avatar_filename))
    }
  }
  if (tasks.length > 0) {
    await Promise.allSettled(tasks)
  }
}

function openPrintModal(defaultScope = null) {
  if (familiesStore.families.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للطباعة',
      text: 'القائمة الحالية فارغة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  printRangeFrom.value = serialBounds.value.min
  printRangeTo.value = serialBounds.value.max
  if (defaultScope) {
    printScope.value = defaultScope
  } else {
    printScope.value = selectedIds.value.length > 0 ? 'selected' : 'all'
  }
  quickSingleFamily.value = null
  printModalOpen.value = true
}

async function handleConfirmPrint() {
  if (printTargetFamilies.value.length === 0) return
  preparingPrint.value = true
  try {
    quickSingleFamily.value = null
    await ensurePrintLogo()
    if (printDocType.value !== 'summary') {
      await preloadAvatars(printTargetFamilies.value)
    }
    printModalOpen.value = false
    applyDynamicPageOrientation(printOrientation.value, printDocType.value === 'forms' ? '10mm' : null)
    await nextTick()
    window.print()
  } finally {
    preparingPrint.value = false
  }
}

async function handlePrintSingle(fam) {
  quickSingleFamily.value = fam
  if (seasonsStore.activeSeasonId && basketsStore.basketTypes.length === 0) {
    await basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
  }
  await ensurePrintLogo()
  await preloadAvatars([fam])
  applyDynamicPageOrientation('portrait', '10mm')
  await nextTick()
  window.print()
}

function handleAfterPrint() {
  removeDynamicPageOrientation()
  quickSingleFamily.value = null
}

onMounted(() => {
  if (seasonsStore.activeSeasonId && basketsStore.basketTypes.length === 0) {
    basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
  }
  window.addEventListener('afterprint', handleAfterPrint)
})

onUnmounted(() => {
  window.removeEventListener('afterprint', handleAfterPrint)
  removeDynamicPageOrientation()
})

const STATUS_META = {
  pending: { label: 'قيد الانتظار', cls: 'bg-amber-50 text-amber-800 border-amber-200' },
  delivered: { label: 'تم التسليم', cls: 'bg-emerald-50 text-emerald-800 border-emerald-200' },
  postponed: { label: 'مؤجل', cls: 'bg-sky-50 text-sky-800 border-sky-200' },
  rejected: { label: 'مرفوض', cls: 'bg-rose-50 text-rose-800 border-rose-200' },
}

function getStatusMeta(status) {
  return STATUS_META[status] || STATUS_META.pending
}

function getScore(fam) {
  return calculatePriorityScore(fam, socialCasesStore.cases)
}

function getTier(fam) {
  return getPriorityTier(getScore(fam), priorityTiersStore.activeTiers)
}

function getFamilyCases(fam) {
  if (!Array.isArray(fam.case_ids) || fam.case_ids.length === 0) return []
  return fam.case_ids
    .map((id) => socialCasesStore.casesById.get(id))
    .filter(Boolean)
}

function getInitial(name) {
  const n = (name || '').trim()
  return n ? n[0] : 'أ'
}

const filtered = computed(() => familiesStore.filteredFamilies)

// Lazily fetch WebP avatars for visible rows
watch(
  filtered,
  (rows) => {
    for (const fam of rows) {
      if (fam.avatar_filename && !familiesStore.avatarCache[fam.avatar_filename]) {
        familiesStore.loadAvatar(fam.avatar_filename)
      }
    }
  },
  { immediate: true }
)

const allVisibleSelected = computed(() => {
  if (filtered.value.length === 0) return false
  return filtered.value.every((f) => selectedIds.value.includes(f.id))
})

function toggleSelectAll() {
  if (allVisibleSelected.value) {
    const visibleSet = new Set(filtered.value.map((f) => f.id))
    selectedIds.value = selectedIds.value.filter((id) => !visibleSet.has(id))
  } else {
    const set = new Set(selectedIds.value)
    for (const f of filtered.value) set.add(f.id)
    selectedIds.value = Array.from(set)
  }
}

function toggleRow(id) {
  const idx = selectedIds.value.indexOf(id)
  if (idx >= 0) {
    selectedIds.value.splice(idx, 1)
  } else {
    selectedIds.value.push(id)
  }
}

watch(
  () => seasonsStore.activeSeasonId,
  () => {
    selectedIds.value = []
  }
)

function openAdd() {
  editingFamily.value = null
  modalOpen.value = true
}

function openEdit(fam) {
  editingFamily.value = fam
  modalOpen.value = true
}

function handleOpenDeliverModal(fam) {
  deliveringFamily.value = fam
  deliverModalOpen.value = true
}

async function handleBulkStatus(status) {
  if (selectedIds.value.length === 0) return
  const label = status === 'delivered' ? 'تم التسليم' : 'قيد الانتظار'
  const res = await familiesStore.bulkUpdateStatus([...selectedIds.value], status)
  if (res.ok) {
    selectedIds.value = []
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تحديث ${res.count} أسرة إلى "${label}"`,
      showConfirmButton: false,
      timer: 2500,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التحديث الجماعي',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

async function handleDelete(fam) {
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف الأسرة',
    text: `هل أنت متأكد من حذف ملف الأسرة رقم ${fam.serial} (${fam.full_name})؟ لا يمكن التراجع عن هذا الإجراء.`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await familiesStore.deleteFamily(fam.id)
  if (res.ok) {
    selectedIds.value = selectedIds.value.filter((id) => id !== fam.id)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف ملف الأسرة',
      showConfirmButton: false,
      timer: 2200,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر الحذف',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

function handleSaved() {
  Swal.fire({
    toast: true,
    position: 'top-start',
    icon: 'success',
    title: 'تم حفظ بيانات الأسرة بنجاح',
    showConfirmButton: false,
    timer: 2200,
  })
}

async function handleExportExcel() {
  if (filtered.value.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للتصدير',
      text: 'القائمة الحالية فارغة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  exporting.value = true
  try {
    await exportFamiliesToExcel(
      filtered.value,
      socialCasesStore.cases,
      seasonsStore.activeSeason?.name || ''
    )
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تصدير ${filtered.value.length} أسرة إلى Excel`,
      showConfirmButton: false,
      timer: 2200,
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التصدير',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    exporting.value = false
  }
}

async function handleExportMahfedha() {
  if (filtered.value.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للتصدير',
      text: 'القائمة الحالية فارغة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  exportingMahfedha.value = true
  try {
    await exportFamiliesForMahfedha(
      filtered.value,
      socialCasesStore.cases,
      seasonsStore.activeSeason?.name || ''
    )
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تصدير ${filtered.value.length} أسرة لبرنامج المحفظة`,
      showConfirmButton: false,
      timer: 2200,
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التصدير',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    exportingMahfedha.value = false
  }
}
</script>

<template>
  <div>
  <section class="no-print space-y-4">
    <!-- Filter & Search Bar -->
    <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm space-y-3">
      <div class="grid grid-cols-1 md:grid-cols-12 gap-2.5">
        <!-- Live Search -->
        <div class="md:col-span-4 relative">
          <Search class="w-4 h-4 text-slate-400 absolute right-3 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="familiesStore.searchQuery"
            type="text"
            placeholder="بحث بالاسم، رقم الملف، بطاقة التعريف، الهاتف، أو الحي..."
            class="w-full rounded-lg border border-slate-300 pr-9 pl-3 py-2 text-xs sm:text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
          />
        </div>

        <!-- Neighborhood Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.neighborhoodFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الأحياء</option>
            <option v-for="hood in familiesStore.neighborhoods" :key="hood" :value="hood">
              {{ hood }}
            </option>
          </select>
        </div>

        <!-- Social Case Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.socialCaseFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الحالات الاجتماعية</option>
            <option v-for="c in socialCasesStore.cases" :key="c.id" :value="c.id">
              {{ c.name }}
            </option>
          </select>
        </div>

        <!-- Priority Tier Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.priorityTierFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الفئات</option>
            <option v-for="tier in priorityTiersStore.activeTiers" :key="tier.id" :value="tier.id">
              {{ tier.label }}
            </option>
          </select>
        </div>

        <!-- Status Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.statusFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع حالات التسليم</option>
            <option value="pending">قيد الانتظار</option>
            <option value="delivered">تم التسليم</option>
            <option value="postponed">مؤجل</option>
            <option value="rejected">مرفوض</option>
          </select>
        </div>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500 pt-1">
        <div class="flex flex-wrap items-center gap-3">
          <span>
            إجمالي النتائج: <strong class="text-slate-900">{{ filtered.length }}</strong> من أصل
            <strong class="text-slate-900">{{ familiesStore.families.length }}</strong> أسرة
          </span>

          <select
            v-model="familiesStore.sortBy"
            class="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-semibold text-slate-700 focus:border-brand-600 focus:outline-none"
          >
            <option value="serial_asc">الترتيب: رقم الملف (تصاعدي)</option>
            <option value="serial_desc">الترتيب: رقم الملف (تنازلي)</option>
            <option value="priority_desc">الترتيب: نقاط الأولوية (الأعلى أولاً)</option>
            <option value="name_asc">الترتيب: الاسم (أ-ي)</option>
            <option value="members_desc">الترتيب: عدد الأفراد (الأكثر)</option>
          </select>

          <button
            type="button"
            @click="familiesStore.resetFilters"
            title="إعادة ضبط التصفية"
            class="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 px-2.5 py-1 text-xs font-semibold text-slate-700"
          >
            <RotateCcw class="w-3.5 h-3.5" />
            <span>ضبط</span>
          </button>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            @click="importModalOpen = true"
            class="inline-flex items-center gap-1.5 rounded-lg border border-brand-300 bg-white hover:bg-brand-50 px-3 py-1.5 text-xs font-semibold text-brand-800 transition-colors"
          >
            <FileSpreadsheet class="w-3.5 h-3.5" />
            <span>استيراد Excel</span>
          </button>

          <button
            type="button"
            @click="handleExportExcel"
            :disabled="exporting"
            class="inline-flex items-center gap-1.5 rounded-lg border border-emerald-300 bg-emerald-50 hover:bg-emerald-100 disabled:opacity-60 px-3 py-1.5 text-xs font-semibold text-emerald-800 transition-colors"
          >
            <Download class="w-3.5 h-3.5" />
            <span>{{ exporting ? 'جارٍ التصدير...' : 'تصدير Excel' }}</span>
          </button>

          <button
            type="button"
            @click="handleExportMahfedha"
            :disabled="exportingMahfedha"
            class="inline-flex items-center gap-1.5 rounded-lg border border-teal-300 bg-teal-50 hover:bg-teal-100 disabled:opacity-60 px-3 py-1.5 text-xs font-semibold text-teal-800 transition-colors"
          >
            <FileSpreadsheet class="w-3.5 h-3.5" />
            <span>{{ exportingMahfedha ? 'جارٍ التصدير...' : 'تصدير لبرنامج المحفظة' }}</span>
          </button>

          <button
            type="button"
            @click="openPrintModal()"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-800 transition-colors"
          >
            <Printer class="w-3.5 h-3.5" />
            <span>خيارات الطباعة</span>
          </button>

          <button
            type="button"
            @click="openAdd"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3 py-1.5 text-xs font-semibold text-white shadow-sm"
          >
            <UserPlus class="w-3.5 h-3.5" />
            <span>إضافة أسرة</span>
          </button>
        </div>
      </div>
    </div>

    <!-- Bulk Actions Bar -->
    <div
      v-if="selectedIds.length > 0"
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-brand-200 bg-brand-50 px-4 py-3 shadow-sm"
    >
      <span class="text-xs sm:text-sm font-bold text-brand-900">
        تم تحديد {{ selectedIds.length }} أسرة
      </span>
      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          @click="openPrintModal('selected')"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3.5 py-1.5 text-xs font-semibold text-white shadow-sm"
        >
          <Printer class="w-3.5 h-3.5" />
          <span>طباعة المحددين ({{ selectedIds.length }})</span>
        </button>
        <button
          type="button"
          @click="handleBulkStatus('delivered')"
          class="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-700 px-3.5 py-1.5 text-xs font-semibold text-white shadow-sm"
        >
          <CheckCircle2 class="w-3.5 h-3.5" />
          <span>تحديد كـ تم التسليم</span>
        </button>
        <button
          type="button"
          @click="handleBulkStatus('pending')"
          class="inline-flex items-center gap-1.5 rounded-lg border border-amber-300 bg-amber-50 hover:bg-amber-100 px-3.5 py-1.5 text-xs font-semibold text-amber-800"
        >
          <Clock class="w-3.5 h-3.5" />
          <span>إرجاع لقيد الانتظار</span>
        </button>
      </div>
    </div>

    <!-- Table Card -->
    <div class="rounded-xl border border-slate-200 bg-white shadow-sm overflow-hidden">
      <div v-if="familiesStore.loading" class="p-10 text-center text-xs font-semibold text-slate-500">
        جارٍ تحميل سجل الأسر...
      </div>

      <div v-else-if="filtered.length === 0" class="p-10 text-center">
        <div class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-slate-100 text-slate-400">
          <Users class="w-6 h-6" />
        </div>
        <h3 class="text-sm font-bold text-slate-900 mb-1">لا توجد أسر مطابقة</h3>
        <p class="text-xs text-slate-500">
          {{ familiesStore.families.length === 0 ? 'ابدأ بإضافة أول أسرة في هذا الموسم.' : 'جرّب تعديل عبارات البحث أو التصفية.' }}
        </p>
      </div>

      <div v-else class="overflow-x-auto">
        <table class="w-full text-right text-xs sm:text-sm">
          <thead class="bg-slate-50 border-b border-slate-200 text-slate-600 font-bold">
            <tr>
              <th class="px-3 py-3 w-10 text-center">
                <input
                  type="checkbox"
                  :checked="allVisibleSelected"
                  @change="toggleSelectAll"
                  class="rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                  aria-label="تحديد الكل"
                />
              </th>
              <th class="px-3 py-3 w-16">الملف</th>
              <th class="px-3 py-3">رب الأسرة والحالات الاجتماعية</th>
              <th class="px-3 py-3">الهاتف</th>
              <th class="px-3 py-3">الحي</th>
              <th class="px-3 py-3 w-16 text-center">الأفراد</th>
              <th class="px-3 py-3 w-36 text-center">النقاط والفئة</th>
              <th class="px-3 py-3 w-28 text-center">الحالة</th>
              <th class="px-3 py-3 w-32 text-center">الإجراءات</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr
              v-for="fam in filtered"
              :key="fam.id"
              :class="[
                'transition-colors hover:bg-slate-50/80',
                selectedIds.includes(fam.id) ? 'bg-brand-50/40' : '',
              ]"
            >
              <td class="px-3 py-3 text-center">
                <input
                  type="checkbox"
                  :checked="selectedIds.includes(fam.id)"
                  @change="toggleRow(fam.id)"
                  class="rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                />
              </td>
              <td class="px-3 py-3 font-bold text-brand-800">#{{ fam.serial }}</td>
              <td class="px-3 py-3">
                <div class="flex items-center gap-3">
                  <div
                    class="h-9 w-9 rounded-full border border-slate-200 overflow-hidden bg-brand-50 text-brand-800 flex items-center justify-center text-xs font-extrabold shrink-0"
                  >
                    <img
                      v-if="fam.avatar_filename && familiesStore.avatarCache[fam.avatar_filename]"
                      :src="familiesStore.avatarCache[fam.avatar_filename]"
                      :alt="fam.full_name"
                      class="h-full w-full object-cover"
                    />
                    <span v-else>{{ getInitial(fam.full_name) }}</span>
                  </div>
                  <div class="min-w-0 space-y-1">
                    <p class="font-semibold text-slate-900 truncate">{{ fam.full_name }}</p>
                    <div
                      v-if="getFamilyCases(fam).length > 0"
                      class="flex flex-wrap items-center gap-1"
                    >
                      <span
                        v-for="c in getFamilyCases(fam)"
                        :key="c.id"
                        :class="[
                          'inline-flex items-center rounded-full border px-2 py-0.5 text-[10px] font-bold',
                          getCaseColorMeta(c.color).badge,
                        ]"
                      >
                        {{ c.name }}
                      </span>
                    </div>
                  </div>
                </div>
              </td>
              <td class="px-3 py-3 text-slate-600 font-mono text-xs" dir="ltr">
                {{ fam.phone || '—' }}
              </td>
              <td class="px-3 py-3 text-slate-700">{{ fam.neighborhood }}</td>
              <td class="px-3 py-3 text-center font-bold text-slate-800">{{ fam.members_count }}</td>
              <td class="px-3 py-3 text-center">
                <div class="flex flex-col items-center gap-1">
                  <span class="text-sm font-extrabold text-slate-900">{{ getScore(fam) }} نقطة</span>
                  <span
                    :class="[
                      'inline-flex items-center rounded-full border px-2 py-0.5 text-[10px] font-bold whitespace-nowrap',
                      getTier(fam).badgeClass,
                    ]"
                  >
                    {{ getTier(fam).label }}
                  </span>
                </div>
              </td>
              <td class="px-3 py-3 text-center">
                <span
                  :class="[
                    'inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-bold whitespace-nowrap',
                    getStatusMeta(fam.distribution_status).cls,
                  ]"
                >
                  {{ getStatusMeta(fam.distribution_status).label }}
                </span>
              </td>
              <td class="px-3 py-3">
                <div class="flex items-center justify-center gap-1">
                  <button
                    type="button"
                    @click="handleOpenDeliverModal(fam)"
                    :title="fam.distribution_status === 'delivered' ? 'تعديل بيانات التسليم أو إلغاؤه' : 'تسليم قفة رمضان'"
                    :class="[
                      'rounded-lg p-1.5 transition-colors',
                      fam.distribution_status === 'delivered'
                        ? 'text-amber-600 hover:bg-amber-50'
                        : 'text-emerald-600 hover:bg-emerald-50',
                    ]"
                  >
                    <Clock v-if="fam.distribution_status === 'delivered'" class="w-4 h-4" />
                    <CheckCircle2 v-else class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="handlePrintSingle(fam)"
                    title="طباعة استمارة فردية"
                    class="rounded-lg p-1.5 text-slate-600 hover:bg-slate-100 hover:text-slate-900 transition-colors"
                  >
                    <Printer class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="openEdit(fam)"
                    title="تعديل"
                    class="rounded-lg p-1.5 text-slate-600 hover:bg-slate-100 hover:text-brand-700 transition-colors"
                  >
                    <Pencil class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="handleDelete(fam)"
                    title="حذف"
                    class="rounded-lg p-1.5 text-rose-600 hover:bg-rose-50 transition-colors"
                  >
                    <Trash2 class="w-4 h-4" />
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <FamilyFormModal
      :open="modalOpen"
      :family="editingFamily"
      @close="modalOpen = false"
      @saved="handleSaved"
    />

    <DeliverBasketModal
      :open="deliverModalOpen"
      :family="deliveringFamily"
      @close="deliverModalOpen = false"
    />

    <ImportExcelModal
      :open="importModalOpen"
      @close="importModalOpen = false"
    />

    <!-- Print Options Modal -->
    <div
      v-if="printModalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-sm p-4"
      @click.self="printModalOpen = false"
    >
      <div
        class="w-full max-w-3xl max-h-[90vh] overflow-y-auto rounded-2xl bg-white shadow-2xl border border-brand-200"
      >
        <!-- Header -->
        <div
          class="sticky top-0 z-10 flex items-center justify-between gap-3 bg-gradient-to-l from-brand-900 via-brand-800 to-brand-700 px-5 py-3.5 text-white"
        >
          <div class="flex items-center gap-2.5">
            <Printer class="w-5 h-5 text-gold-300" />
            <div>
              <h3 class="text-sm font-extrabold">خيارات وتخصيص الطباعة (A4)</h3>
              <p class="text-[11px] text-brand-100">{{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}</p>
            </div>
          </div>
          <button
            type="button"
            @click="printModalOpen = false"
            class="rounded-lg p-1.5 text-white/80 hover:bg-white/15 hover:text-white"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <div class="p-4 sm:p-5 space-y-4">
          <!-- 1. نوع المطبوع -->
          <div class="rounded-xl border border-slate-200 p-3.5 space-y-2.5">
            <h4 class="text-xs font-extrabold text-slate-900 flex items-center gap-2">
              <span class="inline-flex h-5 w-5 items-center justify-center rounded-full bg-brand-700 text-white text-[10px]">1</span>
              <span>نوع المطبوع</span>
            </h4>
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
              <button
                type="button"
                @click="printDocType = 'register'"
                :class="[
                  'rounded-lg border-2 p-2.5 text-right flex items-center gap-2 text-xs font-bold transition-all',
                  printDocType === 'register'
                    ? 'border-brand-600 bg-brand-50 text-brand-900'
                    : 'border-slate-200 text-slate-700 hover:border-brand-300',
                ]"
              >
                <FileSpreadsheet class="w-4 h-4 shrink-0" />
                <span>محضر التوزيع</span>
              </button>
              <button
                type="button"
                @click="printDocType = 'forms'"
                :class="[
                  'rounded-lg border-2 p-2.5 text-right flex items-center gap-2 text-xs font-bold transition-all',
                  printDocType === 'forms'
                    ? 'border-brand-600 bg-brand-50 text-brand-900'
                    : 'border-slate-200 text-slate-700 hover:border-brand-300',
                ]"
              >
                <FileText class="w-4 h-4 shrink-0" />
                <span>استمارة قفة رمضان</span>
              </button>
              <button
                type="button"
                @click="printDocType = 'summary'"
                :class="[
                  'rounded-lg border-2 p-2.5 text-right flex items-center gap-2 text-xs font-bold transition-all',
                  printDocType === 'summary'
                    ? 'border-brand-600 bg-brand-50 text-brand-900'
                    : 'border-slate-200 text-slate-700 hover:border-brand-300',
                ]"
              >
                <BarChart3 class="w-4 h-4 shrink-0" />
                <span>التقرير الإحصائي</span>
              </button>
            </div>
          </div>

          <!-- 2. المستفيدون المشمولون -->
          <div class="rounded-xl border border-slate-200 p-3.5 space-y-3">
            <h4 class="text-xs font-extrabold text-slate-900 flex items-center gap-2">
              <span class="inline-flex h-5 w-5 items-center justify-center rounded-full bg-brand-700 text-white text-[10px]">2</span>
              <span>المستفيدون المشمولون (النطاق)</span>
            </h4>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
              <label
                :class="[
                  'cursor-pointer rounded-lg border-2 px-3 py-2 flex items-center justify-between gap-2',
                  printScope === 'all' ? 'border-brand-600 bg-brand-50' : 'border-slate-200',
                ]"
              >
                <span class="flex items-center gap-2 font-bold">
                  <input v-model="printScope" type="radio" value="all" class="text-brand-700" />
                  <Users class="w-3.5 h-3.5 text-brand-700" />
                  جميع المسجلين بالموسم
                </span>
                <span class="font-extrabold text-slate-700">{{ printBaseByDelivery.length }}</span>
              </label>

              <label
                :class="[
                  'cursor-pointer rounded-lg border-2 px-3 py-2 flex items-center justify-between gap-2',
                  printScope === 'selected' ? 'border-brand-600 bg-brand-50' : 'border-slate-200',
                ]"
              >
                <span class="flex items-center gap-2 font-bold">
                  <input v-model="printScope" type="radio" value="selected" class="text-brand-700" />
                  <CheckSquare class="w-3.5 h-3.5 text-brand-700" />
                  المحددون (Checkbox)
                </span>
                <span class="font-extrabold text-gold-800">{{ selectedIds.length }}</span>
              </label>

              <label
                :class="[
                  'cursor-pointer rounded-lg border-2 px-3 py-2 flex items-center gap-2 font-bold',
                  printScope === 'range' ? 'border-brand-600 bg-brand-50' : 'border-slate-200',
                ]"
              >
                <input v-model="printScope" type="radio" value="range" class="text-brand-700" />
                <Hash class="w-3.5 h-3.5 text-brand-700" />
                نطاق أرقام الملفات (serial)
              </label>

              <label
                :class="[
                  'cursor-pointer rounded-lg border-2 px-3 py-2 flex items-center gap-2 font-bold',
                  printScope === 'priority' ? 'border-brand-600 bg-brand-50' : 'border-slate-200',
                ]"
              >
                <input v-model="printScope" type="radio" value="priority" class="text-brand-700" />
                <Award class="w-3.5 h-3.5 text-gold-600" />
                الأكثر استحقاقاً (تنازلياً)
              </label>
            </div>

            <div
              v-if="printScope === 'range'"
              class="rounded-lg border border-brand-200 bg-brand-50/40 p-2.5 flex flex-wrap items-center gap-2 text-xs"
            >
              <span class="font-bold">من الرقم:</span>
              <input
                v-model.number="printRangeFrom"
                type="number"
                min="1"
                class="w-20 rounded border border-slate-300 bg-white px-2 py-1 text-center font-bold"
              />
              <span class="font-bold">إلى الرقم:</span>
              <input
                v-model.number="printRangeTo"
                type="number"
                min="1"
                class="w-20 rounded border border-slate-300 bg-white px-2 py-1 text-center font-bold"
              />
            </div>

            <div
              v-if="printScope === 'priority'"
              class="rounded-lg border border-gold-200 bg-gold-50/60 p-2.5 flex flex-wrap items-center gap-3 text-xs"
            >
              <label class="inline-flex items-center gap-1.5 font-bold cursor-pointer">
                <input v-model="printPriorityLimitMode" type="radio" value="all" class="text-brand-700" />
                الكل
              </label>
              <label class="inline-flex items-center gap-1.5 font-bold cursor-pointer">
                <input v-model="printPriorityLimitMode" type="radio" value="custom" class="text-brand-700" />
                أول N أسرة:
              </label>
              <input
                v-if="printPriorityLimitMode === 'custom'"
                v-model.number="printPriorityLimit"
                type="number"
                min="1"
                class="w-20 rounded border border-gold-300 bg-white px-2 py-1 text-center font-bold"
              />
            </div>

            <div class="pt-2 border-t border-slate-100 flex flex-wrap items-center gap-2 text-xs">
              <span class="inline-flex items-center gap-1 font-bold text-slate-700">
                <Filter class="w-3.5 h-3.5 text-brand-700" />
                حالة التسليم:
              </span>
              <button
                type="button"
                @click="printDeliveryFilter = 'all'"
                :class="[
                  'rounded-lg border px-2.5 py-1 font-bold',
                  printDeliveryFilter === 'all' ? 'border-brand-700 bg-brand-700 text-white' : 'border-slate-200 bg-slate-50',
                ]"
              >
                الكل
              </button>
              <button
                type="button"
                @click="printDeliveryFilter = 'pending'"
                :class="[
                  'rounded-lg border px-2.5 py-1 font-bold',
                  printDeliveryFilter === 'pending' ? 'border-gold-600 bg-gold-500 text-white' : 'border-gold-200 bg-gold-50 text-gold-900',
                ]"
              >
                قيد الانتظار فقط
              </button>
              <button
                type="button"
                @click="printDeliveryFilter = 'delivered'"
                :class="[
                  'rounded-lg border px-2.5 py-1 font-bold',
                  printDeliveryFilter === 'delivered' ? 'border-emerald-700 bg-emerald-700 text-white' : 'border-emerald-200 bg-emerald-50 text-emerald-900',
                ]"
              >
                المسلّمون فقط
              </button>
            </div>
          </div>

          <!-- 3. اتجاه الصفحة -->
          <div class="rounded-xl border border-slate-200 p-3.5 space-y-2.5">
            <h4 class="text-xs font-extrabold text-slate-900 flex items-center gap-2">
              <span class="inline-flex h-5 w-5 items-center justify-center rounded-full bg-brand-700 text-white text-[10px]">3</span>
              <span>اتجاه الصفحة (A4)</span>
            </h4>
            <div class="grid grid-cols-2 gap-2 text-xs">
              <button
                type="button"
                @click="printOrientation = 'landscape'"
                :class="[
                  'rounded-lg border-2 p-2.5 flex items-center justify-center gap-2 font-bold',
                  printOrientation === 'landscape'
                    ? 'border-brand-600 bg-brand-50 text-brand-900'
                    : 'border-slate-200 text-slate-700',
                ]"
              >
                <RectangleHorizontal class="w-4 h-4" />
                <span>أفقي (Landscape)</span>
              </button>
              <button
                type="button"
                @click="printOrientation = 'portrait'"
                :class="[
                  'rounded-lg border-2 p-2.5 flex items-center justify-center gap-2 font-bold',
                  printOrientation === 'portrait'
                    ? 'border-brand-600 bg-brand-50 text-brand-900'
                    : 'border-slate-200 text-slate-700',
                ]"
              >
                <RectangleVertical class="w-4 h-4" />
                <span>عمودي (Portrait)</span>
              </button>
            </div>
          </div>

          <!-- 4. ملخص أمر الطباعة -->
          <div class="rounded-xl border-2 border-brand-200 bg-brand-50/50 p-3.5 flex flex-wrap items-center justify-between gap-3">
            <div class="text-xs space-y-0.5">
              <p class="font-extrabold text-brand-900">
                إجمالي الأسر المشمولة: <span class="text-base">{{ printTargetFamilies.length }}</span> أسرة
                ({{ printTargetMembers }} فرداً)
              </p>
              <p class="text-[11px] text-slate-600">
                الاتجاه: <strong>{{ printOrientation === 'landscape' ? 'أفقي' : 'عمودي' }}</strong>
                <span v-if="printDocType === 'register'"> • يُستثنى المرفوضون تلقائياً</span>
              </p>
            </div>
            <div class="flex items-center gap-2">
              <button
                type="button"
                @click="printModalOpen = false"
                class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-3.5 py-2 text-xs font-bold text-slate-700"
              >
                إلغاء
              </button>
              <button
                type="button"
                @click="handleConfirmPrint"
                :disabled="printTargetFamilies.length === 0 || preparingPrint"
                class="inline-flex items-center gap-2 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:bg-slate-300 disabled:text-slate-500 px-4 py-2 text-xs font-extrabold text-white shadow-sm"
              >
                <Printer class="w-4 h-4" />
                <span>{{ preparingPrint ? 'جارٍ التجهيز...' : `بدء الطباعة الآن (${printTargetFamilies.length})` }}</span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>

  <!-- Print-only Area -->
  <div id="print-area" class="print-only">
    <FamilyFormPrint
      v-if="quickSingleFamily"
      :blank="false"
      :families="[quickSingleFamily]"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :priority-tiers="priorityTiersStore.activeTiers"
      :basket-types="basketsStore.basketTypes"
      :avatar-cache="familiesStore.avatarCache"
      :logo-data-uri="printLogoDataUri"
    />

    <DistributionRegisterPrint
      v-else-if="printDocType === 'register'"
      :families="printTargetFamilies"
      title="محضر توزيع قفة رمضان"
      :subtitle="printRegisterSubtitle"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :priority-tiers="priorityTiersStore.activeTiers"
      :basket-types="basketsStore.basketTypes"
      :avatar-cache="familiesStore.avatarCache"
      :logo-data-uri="printLogoDataUri"
    />

    <FamilyFormPrint
      v-else-if="printDocType === 'forms'"
      :blank="false"
      :families="printTargetFamilies"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :priority-tiers="priorityTiersStore.activeTiers"
      :basket-types="basketsStore.basketTypes"
      :avatar-cache="familiesStore.avatarCache"
      :logo-data-uri="printLogoDataUri"
    />

    <SummaryReportPrint
      v-else
      :families="printTargetFamilies"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :priority-tiers="priorityTiersStore.activeTiers"
      :logo-data-uri="printLogoDataUri"
    />
  </div>
  </div>
</template>
