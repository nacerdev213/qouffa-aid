<script setup>
import { ref, computed, watch, nextTick, onMounted, onUnmounted } from 'vue'
import Swal from 'sweetalert2'
import {
  Printer,
  FileSpreadsheet,
  FileText,
  BarChart3,
  Download,
  Users,
  CheckSquare,
  Hash,
  Award,
  RectangleHorizontal,
  RectangleVertical,
  Filter,
  Sparkles,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { usePriorityTiersStore } from '../stores/priorityTiersStore'
import { useBasketsStore } from '../stores/basketsStore'
import { calculatePriorityScore, getPriorityTier } from '../utils/scoring'
import { exportFamiliesForMahfedha } from '../utils/excel'
import DistributionRegisterPrint from '../components/print/DistributionRegisterPrint.vue'
import FamilyFormPrint from '../components/print/FamilyFormPrint.vue'
import SummaryReportPrint from '../components/print/SummaryReportPrint.vue'

const SELECTED_IDS_KEY = 'qouffa_selected_family_ids'
const ORIENTATION_STYLE_ID = 'qouffa-dynamic-page-orientation'

const familiesStore = useFamiliesStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const basketsStore = useBasketsStore()

// 1. Document type: register | forms | summary
const docType = ref('register')
// 2. Scope: all | selected | range | priority
const scope = ref('all')
const rangeFrom = ref(1)
const rangeTo = ref(1)
const priorityLimitMode = ref('all') // all | custom
const priorityLimit = ref(50)
const priorityBatchMode = ref(false)
const priorityBatchFrom = ref(1)
const priorityBatchTo = ref(20)
const selectedTierIds = ref([])
const tierSelectionInitialized = ref(false)
const PRIORITY_QUICK_COUNTS = [5, 10, 20, 50]
// Delivery status filter: all | pending | delivered
const deliveryFilter = ref('all')
// 3. Orientation: landscape | portrait
const orientation = ref('landscape')

const selectedIdsFromStorage = ref([])
const logoDataUri = ref('')
const preparingPrint = ref(false)
const exportingMahfedha = ref(false)
const printingBlankForm = ref(false)
const blankCopies = ref(1)

function loadSelectedIds() {
  try {
    const raw = sessionStorage.getItem(SELECTED_IDS_KEY)
    const parsed = raw ? JSON.parse(raw) : []
    selectedIdsFromStorage.value = Array.isArray(parsed) ? parsed : []
  } catch {
    selectedIdsFromStorage.value = []
  }
}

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

function syncDefaultRange() {
  rangeFrom.value = serialBounds.value.min
  rangeTo.value = serialBounds.value.max
}

watch(
  () => familiesStore.families.length,
  () => {
    syncDefaultRange()
  }
)

watch(
  () => seasonsStore.activeSeasonId,
  () => {
    selectedIdsFromStorage.value = []
    syncDefaultRange()
  }
)

// Auto-set recommended default orientation when docType changes
watch(docType, (val) => {
  if (val === 'register') {
    orientation.value = 'landscape'
  } else {
    orientation.value = 'portrait'
  }
})

const allFamiliesSorted = computed(() => {
  return [...familiesStore.families].sort((a, b) => Number(a.serial) - Number(b.serial))
})

const selectedFamiliesSet = computed(() => new Set(selectedIdsFromStorage.value))

const selectedFamiliesCount = computed(() => {
  return familiesStore.families.filter((f) => selectedFamiliesSet.value.has(f.id)).length
})

const baseFilteredByDelivery = computed(() => {
  let list = allFamiliesSorted.value
  // Exclude rejected automatically from distribution register
  if (docType.value === 'register') {
    list = list.filter((f) => f.distribution_status !== 'rejected')
  }
  if (deliveryFilter.value === 'pending') {
    list = list.filter((f) => f.distribution_status === 'pending')
  } else if (deliveryFilter.value === 'delivered') {
    list = list.filter((f) => f.distribution_status === 'delivered')
  }
  return list
})

watch(
  () => priorityTiersStore.activeTiers,
  (tiers) => {
    const ids = tiers.map((t) => t.id)
    if (!tierSelectionInitialized.value && ids.length > 0) {
      selectedTierIds.value = [...ids]
      tierSelectionInitialized.value = true
      return
    }
    const valid = selectedTierIds.value.filter((id) => ids.includes(id))
    selectedTierIds.value = valid.length > 0 || selectedTierIds.value.length === 0 ? valid : [...ids]
  },
  { immediate: true }
)

const selectedTierIdsSet = computed(() => new Set(selectedTierIds.value))

const priorityTierPool = computed(() => {
  const cases = socialCasesStore.cases
  const tiers = priorityTiersStore.activeTiers
  const allowed = selectedTierIdsSet.value
  return baseFilteredByDelivery.value
    .map((family) => {
      const score = calculatePriorityScore(family, cases)
      const tier = getPriorityTier(score, tiers)
      return { family, score, tier }
    })
    .filter((entry) => allowed.has(entry.tier.id))
    .sort((a, b) => {
      const diff = b.score - a.score
      return diff !== 0 ? diff : Number(a.family.serial) - Number(b.family.serial)
    })
})

function setPriorityQuickCount(count) {
  priorityBatchMode.value = false
  if (count === 'all') {
    priorityLimitMode.value = 'all'
    return
  }
  priorityLimitMode.value = 'custom'
  priorityLimit.value = count
}

function onPriorityLimitInput() {
  priorityBatchMode.value = false
  priorityLimitMode.value = 'custom'
}

function togglePriorityBatchMode() {
  priorityBatchMode.value = !priorityBatchMode.value
}

const printFamilies = computed(() => {
  let list = baseFilteredByDelivery.value

  if (scope.value === 'selected') {
    list = list.filter((f) => selectedFamiliesSet.value.has(f.id))
  } else if (scope.value === 'range') {
    const from = Math.min(Number(rangeFrom.value) || 0, Number(rangeTo.value) || 0)
    const to = Math.max(Number(rangeFrom.value) || 0, Number(rangeTo.value) || 0)
    list = list.filter((f) => {
      const s = Number(f.serial)
      return s >= from && s <= to
    })
  } else if (scope.value === 'priority') {
    let entries = priorityTierPool.value
    if (priorityBatchMode.value) {
      const rawFrom = Math.max(1, Math.floor(Number(priorityBatchFrom.value) || 1))
      const rawTo = Math.max(1, Math.floor(Number(priorityBatchTo.value) || 1))
      const from = Math.min(rawFrom, rawTo)
      const to = Math.max(rawFrom, rawTo)
      entries = entries.slice(from - 1, to)
    } else if (priorityLimitMode.value === 'custom') {
      const limit = Math.max(1, Math.floor(Number(priorityLimit.value) || 1))
      entries = entries.slice(0, limit)
    }
    list = entries.map((e) => e.family)
  }

  return list
})

const priorityPreviewStats = computed(() => {
  if (scope.value !== 'priority') {
    return { count: 0, maxScore: 0, minScore: 0, totalBaskets: 0, basketBreakdown: '' }
  }
  const list = printFamilies.value
  const cases = socialCasesStore.cases
  let maxScore = 0
  let minScore = 0
  const countsByBasketId = new Map()

  list.forEach((f, idx) => {
    const s = calculatePriorityScore(f, cases)
    if (idx === 0 || s > maxScore) maxScore = s
    if (idx === 0 || s < minScore) minScore = s

    const bt = basketsStore.findBasketTypeForMembers(f.members_count)
    if (bt) {
      countsByBasketId.set(bt.id, (countsByBasketId.get(bt.id) || 0) + 1)
    }
  })

  const breakdownParts = []
  for (const bt of basketsStore.basketTypes) {
    const c = countsByBasketId.get(bt.id) || 0
    if (c > 0) {
      breakdownParts.push(`${c} ${bt.name}`)
    }
  }

  return {
    count: list.length,
    maxScore,
    minScore,
    totalBaskets: list.length,
    basketBreakdown: breakdownParts.join('، '),
  }
})

const rejectedExcludedCount = computed(() => {
  if (docType.value !== 'register') return 0
  return familiesStore.families.filter((f) => f.distribution_status === 'rejected').length
})

const printTotalMembers = computed(() => {
  return printFamilies.value.reduce((s, f) => s + (Number(f.members_count) || 0), 0)
})

const docTypeLabel = computed(() => {
  if (docType.value === 'register') return 'محضر التوزيع'
  if (docType.value === 'forms') return 'استمارة قفة رمضان'
  return 'التقرير الإحصائي الختامي'
})

const scopeLabel = computed(() => {
  if (scope.value === 'all') return 'جميع المسجلين بالموسم'
  if (scope.value === 'selected') return `المستفيدون المحددون (${selectedFamiliesCount.value})`
  if (scope.value === 'range') return `نطاق أرقام الملفات (${rangeFrom.value} ← ${rangeTo.value})`
  if (priorityBatchMode.value) {
    const from = Math.min(Math.max(1, Math.floor(Number(priorityBatchFrom.value) || 1)), Math.max(1, Math.floor(Number(priorityBatchTo.value) || 1)))
    const to = Math.max(Math.max(1, Math.floor(Number(priorityBatchFrom.value) || 1)), Math.max(1, Math.floor(Number(priorityBatchTo.value) || 1)))
    return `الأكثر استحقاقاً (دفعة: ${from} ← ${to})`
  }
  if (priorityLimitMode.value === 'custom') {
    return `الأكثر استحقاقاً (أول ${priorityLimit.value} أسرة)`
  }
  return 'الأكثر استحقاقاً (الكل مرتب تنازلياً)'
})

const deliveryFilterLabel = computed(() => {
  if (deliveryFilter.value === 'pending') return 'قيد الانتظار فقط (قبل التسليم)'
  if (deliveryFilter.value === 'delivered') return 'المسلّمون فقط'
  return 'الكل'
})

const orientationLabel = computed(() => {
  return orientation.value === 'landscape'
    ? 'أفقي (Landscape / Paysage)'
    : 'عمودي (Portrait)'
})

const registerSubtitle = computed(() => {
  const parts = []
  if (scope.value === 'range') {
    parts.push(`نطاق الملفات: من ${rangeFrom.value} إلى ${rangeTo.value}`)
  } else if (scope.value === 'priority') {
    parts.push('مرتبة تنازلياً حسب الأولوية')
  } else if (scope.value === 'selected') {
    parts.push('قائمة محددة يدوياً')
  }
  if (deliveryFilter.value === 'pending') parts.push('قيد الانتظار فقط')
  else if (deliveryFilter.value === 'delivered') parts.push('المسلّمون فقط')
  return parts.join(' • ')
})

function applyDynamicPageOrientation(orient) {
  removeDynamicPageOrientation()
  const style = document.createElement('style')
  style.id = ORIENTATION_STYLE_ID
  style.textContent = `@media print { @page { size: A4 ${orient}; margin: 0 !important; } }`
  document.head.appendChild(style)
}

function handleAfterPrint() {
  removeDynamicPageOrientation()
  printingBlankForm.value = false
}

function removeDynamicPageOrientation() {
  const existing = document.getElementById(ORIENTATION_STYLE_ID)
  if (existing) existing.remove()
}

async function ensureLogo() {
  const filename = settingsStore.settings.logo_filename
  if (filename) {
    logoDataUri.value = (await familiesStore.loadAvatar(filename)) || ''
  } else {
    logoDataUri.value = ''
  }
}

async function preloadAvatars(list) {
  if (docType.value === 'summary') return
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

async function startPrint() {
  if (printFamilies.value.length === 0) return
  preparingPrint.value = true
  printingBlankForm.value = false
  try {
    await ensureLogo()
    await preloadAvatars(printFamilies.value)
    applyDynamicPageOrientation(orientation.value, docType.value === 'forms' ? '10mm' : null)
    await nextTick()
    window.print()
  } finally {
    preparingPrint.value = false
  }
}

async function startPrintBlankForm() {
  const count = Math.max(1, Math.min(100, Math.floor(Number(blankCopies.value) || 1)))
  blankCopies.value = count
  preparingPrint.value = true
  printingBlankForm.value = true
  try {
    await ensureLogo()
    applyDynamicPageOrientation('portrait', '10mm')
    await nextTick()
    window.print()
  } finally {
    preparingPrint.value = false
  }
}

async function handleExportMahfedha() {
  if (allFamiliesSorted.value.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للتصدير',
      text: 'لا توجد أسر مسجلة في الموسم النشط.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  exportingMahfedha.value = true
  try {
    await exportFamiliesForMahfedha(
      allFamiliesSorted.value,
      socialCasesStore.cases,
      seasonsStore.activeSeason?.name || ''
    )
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تصدير ${allFamiliesSorted.value.length} أسرة لبرنامج المحفظة`,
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

onMounted(() => {
  loadSelectedIds()
  syncDefaultRange()
  ensureLogo()
  if (seasonsStore.activeSeasonId && basketsStore.basketTypes.length === 0) {
    basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
  }
  if (priorityTiersStore.tiers.length === 0) {
    priorityTiersStore.fetchPriorityTiers()
  }
  window.addEventListener('afterprint', handleAfterPrint)
})

onUnmounted(() => {
  window.removeEventListener('afterprint', handleAfterPrint)
  removeDynamicPageOrientation()
})
</script>

<template>
  <div>
    <!-- On-screen UI -->
    <section class="no-print space-y-5">
      <!-- Top Hero Banner -->
      <div
        class="rounded-2xl border border-brand-200 bg-gradient-to-l from-brand-900 via-brand-800 to-brand-700 p-5 text-white shadow-sm flex flex-wrap items-center justify-between gap-4"
      >
        <div class="flex items-center gap-3.5">
          <div
            class="flex h-12 w-12 items-center justify-center rounded-xl bg-white/10 border border-gold-300/40 text-gold-300 shrink-0"
          >
            <Printer class="w-6 h-6" />
          </div>
          <div>
            <h2 class="text-base sm:text-lg font-extrabold tracking-tight">
              خيارات وتخصيص الطباعة (A4)
            </h2>
            <p class="text-xs text-brand-100 mt-0.5">
              جهّز محضر التوزيع الميداني للتوقيع أو الاستمارات الرسمية لـ
              <strong class="text-gold-200">{{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}</strong>.
            </p>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-2 text-xs">
          <span class="rounded-lg bg-white/10 border border-white/15 px-3 py-1.5 font-semibold">
            إجمالي الموسم: <strong class="text-gold-200">{{ familiesStore.families.length }}</strong> أسرة
          </span>
          <span
            v-if="selectedFamiliesCount > 0"
            class="rounded-lg bg-gold-500/20 border border-gold-300/40 px-3 py-1.5 font-bold text-gold-100"
          >
            المحددون من السجل: <strong>{{ selectedFamiliesCount }}</strong>
          </span>
        </div>
      </div>

      <!-- 4-Card Print Customization Grid -->
      <div class="grid grid-cols-1 lg:grid-cols-12 gap-4">
        <!-- Left/Main 8 cols: Cards 1, 2, 3 -->
        <div class="lg:col-span-8 space-y-4">
          <!-- Card 1: نوع المطبوع -->
          <div class="rounded-2xl border border-slate-200 bg-white p-4 sm:p-5 shadow-sm">
            <div class="flex items-center gap-2 mb-3">
              <span
                class="inline-flex h-6 w-6 items-center justify-center rounded-full bg-brand-700 text-white text-xs font-extrabold"
              >
                1
              </span>
              <h3 class="text-sm font-extrabold text-slate-900">نوع المطبوع</h3>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <button
                type="button"
                @click="docType = 'register'"
                :class="[
                  'text-right rounded-xl border-2 p-3.5 transition-all flex flex-col gap-2',
                  docType === 'register'
                    ? 'border-brand-600 bg-brand-50/70 shadow-sm ring-1 ring-brand-600/20'
                    : 'border-slate-200 bg-white hover:border-brand-300 hover:bg-slate-50',
                ]"
              >
                <div class="flex items-center justify-between">
                  <div
                    :class="[
                      'flex h-9 w-9 items-center justify-center rounded-lg border',
                      docType === 'register'
                        ? 'bg-brand-700 text-white border-brand-700'
                        : 'bg-slate-100 text-slate-600 border-slate-200',
                    ]"
                  >
                    <FileSpreadsheet class="w-4 h-4" />
                  </div>
                  <span
                    v-if="docType === 'register'"
                    class="rounded-full bg-gold-100 border border-gold-300 px-2 py-0.5 text-[10px] font-bold text-gold-800"
                  >
                    مُختار
                  </span>
                </div>
                <div>
                  <p class="text-xs font-extrabold text-slate-900">محضر التوزيع</p>
                  <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                    جدول إحصاء وتسليم القفف مع عمود إمضاء واسع للتوقيع الميداني.
                  </p>
                </div>
              </button>

              <button
                type="button"
                @click="docType = 'forms'"
                :class="[
                  'text-right rounded-xl border-2 p-3.5 transition-all flex flex-col gap-2',
                  docType === 'forms'
                    ? 'border-brand-600 bg-brand-50/70 shadow-sm ring-1 ring-brand-600/20'
                    : 'border-slate-200 bg-white hover:border-brand-300 hover:bg-slate-50',
                ]"
              >
                <div class="flex items-center justify-between">
                  <div
                    :class="[
                      'flex h-9 w-9 items-center justify-center rounded-lg border',
                      docType === 'forms'
                        ? 'bg-brand-700 text-white border-brand-700'
                        : 'bg-slate-100 text-slate-600 border-slate-200',
                    ]"
                  >
                    <FileText class="w-4 h-4" />
                  </div>
                  <span
                    v-if="docType === 'forms'"
                    class="rounded-full bg-gold-100 border border-gold-300 px-2 py-0.5 text-[10px] font-bold text-gold-800"
                  >
                    مُختار
                  </span>
                </div>
                <div>
                  <p class="text-xs font-extrabold text-slate-900">استمارة قفة رمضان</p>
                  <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                    استمارة رسمية لكل مستفيد — تدعم طباعة عدة استمارات (صفحة A4 لكل أسرة).
                  </p>
                </div>
              </button>

              <button
                type="button"
                @click="docType = 'summary'"
                :class="[
                  'text-right rounded-xl border-2 p-3.5 transition-all flex flex-col gap-2',
                  docType === 'summary'
                    ? 'border-brand-600 bg-brand-50/70 shadow-sm ring-1 ring-brand-600/20'
                    : 'border-slate-200 bg-white hover:border-brand-300 hover:bg-slate-50',
                ]"
              >
                <div class="flex items-center justify-between">
                  <div
                    :class="[
                      'flex h-9 w-9 items-center justify-center rounded-lg border',
                      docType === 'summary'
                        ? 'bg-brand-700 text-white border-brand-700'
                        : 'bg-slate-100 text-slate-600 border-slate-200',
                    ]"
                  >
                    <BarChart3 class="w-4 h-4" />
                  </div>
                  <span
                    v-if="docType === 'summary'"
                    class="rounded-full bg-gold-100 border border-gold-300 px-2 py-0.5 text-[10px] font-bold text-gold-800"
                  >
                    مُختار
                  </span>
                </div>
                <div>
                  <p class="text-xs font-extrabold text-slate-900">التقرير الإحصائي الختامي</p>
                  <p class="text-[11px] text-slate-500 mt-0.5 leading-snug">
                    ملخص شامل للأسر والأفراد وحالات التسليم وفئات الأولوية والأحياء.
                  </p>
                </div>
              </button>
            </div>
          </div>

          <!-- Card 2: المستفيدون المشمولون (النطاق) -->
          <div class="rounded-2xl border border-slate-200 bg-white p-4 sm:p-5 shadow-sm space-y-4">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2">
                <span
                  class="inline-flex h-6 w-6 items-center justify-center rounded-full bg-brand-700 text-white text-xs font-extrabold"
                >
                  2
                </span>
                <h3 class="text-sm font-extrabold text-slate-900">المستفيدون المشمولون (النطاق)</h3>
              </div>
              <span
                v-if="docType === 'register' && rejectedExcludedCount > 0"
                class="rounded-full border border-amber-200 bg-amber-50 px-2.5 py-0.5 text-[10.5px] font-bold text-amber-800"
              >
                يُستثنى تلقائياً {{ rejectedExcludedCount }} مرفوض
              </span>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
              <!-- All -->
              <label
                :class="[
                  'cursor-pointer rounded-xl border-2 px-3.5 py-3 flex items-center justify-between gap-2 transition-all',
                  scope === 'all'
                    ? 'border-brand-600 bg-brand-50/70'
                    : 'border-slate-200 hover:border-brand-300',
                ]"
              >
                <div class="flex items-center gap-2.5">
                  <input v-model="scope" type="radio" value="all" class="text-brand-700 focus:ring-brand-600" />
                  <Users class="w-4 h-4 text-brand-700 shrink-0" />
                  <span class="text-xs font-bold text-slate-900">جميع المسجلين بالموسم</span>
                </div>
                <span class="rounded-md bg-slate-100 px-2 py-0.5 text-[11px] font-extrabold text-slate-700">
                  {{ baseFilteredByDelivery.length }}
                </span>
              </label>

              <!-- Selected -->
              <label
                :class="[
                  'cursor-pointer rounded-xl border-2 px-3.5 py-3 flex items-center justify-between gap-2 transition-all',
                  scope === 'selected'
                    ? 'border-brand-600 bg-brand-50/70'
                    : 'border-slate-200 hover:border-brand-300',
                ]"
              >
                <div class="flex items-center gap-2.5">
                  <input v-model="scope" type="radio" value="selected" class="text-brand-700 focus:ring-brand-600" />
                  <CheckSquare class="w-4 h-4 text-brand-700 shrink-0" />
                  <span class="text-xs font-bold text-slate-900">المستفيدون المحددون</span>
                </div>
                <span
                  :class="[
                    'rounded-md px-2 py-0.5 text-[11px] font-extrabold',
                    selectedFamiliesCount > 0
                      ? 'bg-gold-100 text-gold-800 border border-gold-300'
                      : 'bg-slate-100 text-slate-500',
                  ]"
                >
                  {{ selectedFamiliesCount }}
                </span>
              </label>

              <!-- Serial Range -->
              <label
                :class="[
                  'cursor-pointer rounded-xl border-2 px-3.5 py-3 flex items-center gap-2.5 transition-all',
                  scope === 'range'
                    ? 'border-brand-600 bg-brand-50/70'
                    : 'border-slate-200 hover:border-brand-300',
                ]"
              >
                <input v-model="scope" type="radio" value="range" class="text-brand-700 focus:ring-brand-600" />
                <Hash class="w-4 h-4 text-brand-700 shrink-0" />
                <span class="text-xs font-bold text-slate-900">نطاق أرقام الملفات (serial)</span>
              </label>

              <!-- Top Priority -->
              <label
                :class="[
                  'cursor-pointer rounded-xl border-2 px-3.5 py-3 flex items-center gap-2.5 transition-all',
                  scope === 'priority'
                    ? 'border-brand-600 bg-brand-50/70'
                    : 'border-slate-200 hover:border-brand-300',
                ]"
              >
                <input v-model="scope" type="radio" value="priority" class="text-brand-700 focus:ring-brand-600" />
                <Award class="w-4 h-4 text-gold-600 shrink-0" />
                <span class="text-xs font-bold text-slate-900">الأكثر استحقاقاً (تنازلياً)</span>
              </label>
            </div>

            <!-- Serial Range Inputs -->
            <div
              v-if="scope === 'range'"
              class="rounded-xl border border-brand-200 bg-brand-50/40 p-3 flex flex-wrap items-center gap-3 text-xs"
            >
              <span class="font-bold text-brand-900">من الرقم (serial):</span>
              <input
                v-model.number="rangeFrom"
                type="number"
                min="1"
                class="w-24 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-center font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
              />
              <span class="font-bold text-brand-900">إلى الرقم:</span>
              <input
                v-model.number="rangeTo"
                type="number"
                min="1"
                class="w-24 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-center font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
              />
              <span class="text-[11px] text-slate-500">
                (متوفر في الموسم: من {{ serialBounds.min }} إلى {{ serialBounds.max }})
              </span>
            </div>

            <!-- Priority Limit & Batch Panel -->
            <div
              v-if="scope === 'priority'"
              class="rounded-xl border border-gold-200 bg-gradient-to-b from-gold-50/70 to-brand-50/30 p-3.5 space-y-3 text-xs"
            >
              <!-- 1. Quick Count Selection -->
              <div class="space-y-2">
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <label class="font-extrabold text-brand-900">
                    عدد المستفيدين الأكثر استحقاقاً (أول N عائلة):
                  </label>
                  <div class="flex flex-wrap items-center gap-1.5">
                    <input
                      v-model.number="priorityLimit"
                      @input="onPriorityLimitInput"
                      type="number"
                      min="1"
                      class="w-20 rounded-lg border border-gold-300 bg-white px-2.5 py-1.5 text-center font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
                    />
                    <span class="text-[11px] font-semibold text-slate-500">عائلة</span>
                  </div>
                </div>

                <div class="flex flex-wrap items-center gap-1.5">
                  <button
                    v-for="cnt in PRIORITY_QUICK_COUNTS"
                    :key="cnt"
                    type="button"
                    @click="setPriorityQuickCount(cnt)"
                    :class="[
                      'rounded-lg border px-3 py-1 text-[11.5px] font-extrabold transition-colors',
                      !priorityBatchMode && priorityLimitMode === 'custom' && Number(priorityLimit) === cnt
                        ? 'border-brand-700 bg-brand-700 text-white shadow-sm'
                        : 'border-gold-300 bg-white text-slate-800 hover:bg-gold-100/70',
                    ]"
                  >
                    {{ cnt }}
                  </button>
                  <button
                    type="button"
                    @click="setPriorityQuickCount('all')"
                    :class="[
                      'rounded-lg border px-3 py-1 text-[11.5px] font-extrabold transition-colors',
                      !priorityBatchMode && priorityLimitMode === 'all'
                        ? 'border-gold-600 bg-gold-500 text-white shadow-sm'
                        : 'border-gold-300 bg-white text-slate-800 hover:bg-gold-100/70',
                    ]"
                  >
                    الكل ({{ priorityTierPool.length }})
                  </button>
                </div>
              </div>

              <!-- 2. Batch Distribution (Rank From -> To) -->
              <div class="pt-2.5 border-t border-gold-200/80 space-y-2">
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <button
                    type="button"
                    @click="togglePriorityBatchMode"
                    class="inline-flex items-center gap-2 font-extrabold text-brand-900 cursor-pointer"
                  >
                    <span
                      :class="[
                        'relative inline-flex h-5 w-9 shrink-0 rounded-full border-2 border-transparent transition-colors',
                        priorityBatchMode ? 'bg-brand-700' : 'bg-slate-300',
                      ]"
                    >
                      <span
                        :class="[
                          'inline-block h-4 w-4 rounded-full bg-white shadow transition-transform',
                          priorityBatchMode ? '-translate-x-4' : 'translate-x-0',
                        ]"
                      />
                    </span>
                    <span>توزيع على دفعات (من ترتيب إلى ترتيب)</span>
                  </button>
                  <span v-if="priorityBatchMode" class="text-[10.5px] font-bold text-brand-800">
                    متاح: 1 إلى {{ priorityTierPool.length }}
                  </span>
                </div>

                <div
                  v-if="priorityBatchMode"
                  class="rounded-lg border border-brand-200 bg-white/80 p-2.5 flex flex-wrap items-center gap-2.5"
                >
                  <span class="font-bold text-slate-800">من الترتيب:</span>
                  <input
                    v-model.number="priorityBatchFrom"
                    type="number"
                    min="1"
                    class="w-20 rounded-lg border border-slate-300 bg-white px-2.5 py-1 text-center font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
                  />
                  <span class="font-bold text-slate-500">—</span>
                  <span class="font-bold text-slate-800">إلى الترتيب:</span>
                  <input
                    v-model.number="priorityBatchTo"
                    type="number"
                    min="1"
                    class="w-20 rounded-lg border border-slate-300 bg-white px-2.5 py-1 text-center font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
                  />
                </div>
              </div>

              <!-- 3. Dynamic Priority Tiers Checkboxes -->
              <div class="pt-2.5 border-t border-gold-200/80 space-y-2">
                <div class="text-[11.5px] font-extrabold text-brand-900">
                  تصفية حسب فئات الاستحقاق:
                </div>
                <div class="flex flex-wrap gap-2">
                  <label
                    v-for="tier in priorityTiersStore.activeTiers"
                    :key="tier.id"
                    :class="[
                      'cursor-pointer inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11px] font-bold transition-all select-none',
                      selectedTierIdsSet.has(tier.id)
                        ? tier.badgeClass + ' shadow-sm ring-1 ring-current/15'
                        : 'border-slate-200 bg-white text-slate-400 opacity-75 hover:opacity-100',
                    ]"
                  >
                    <input
                      v-model="selectedTierIds"
                      type="checkbox"
                      :value="tier.id"
                      class="h-3.5 w-3.5 rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                    />
                    <span :class="['h-2 w-2 rounded-full shrink-0', tier.dot]" />
                    <span>{{ tier.name }}</span>
                  </label>
                </div>
              </div>

              <!-- 4. Live Preview Bar -->
              <div
                class="rounded-xl border border-brand-200 bg-white px-3.5 py-2.5 flex flex-wrap items-center justify-between gap-2 shadow-sm"
              >
                <p class="text-[11.5px] font-bold text-slate-800">
                  <template v-if="priorityPreviewStats.count > 0">
                    سيتم طباعة
                    <strong class="text-brand-800">{{ priorityPreviewStats.count }}</strong>
                    عائلة
                    <span class="text-slate-600 font-semibold">
                      (من <strong>{{ priorityPreviewStats.maxScore }}</strong> إلى <strong>{{ priorityPreviewStats.minScore }}</strong> نقطة)
                    </span>
                  </template>
                  <template v-else>
                    لا توجد عائلات مطابقة للشريحة أو الفئات المحددة.
                  </template>
                </p>

                <span
                  class="inline-flex flex-wrap items-center gap-1 rounded-lg border border-gold-300 bg-gold-50 px-2.5 py-1 text-[11px] font-extrabold text-gold-900"
                >
                  <span>القفف المطلوبة لهذه الدفعة: {{ priorityPreviewStats.totalBaskets }} قفة</span>
                  <span
                    v-if="priorityPreviewStats.basketBreakdown"
                    class="font-semibold text-brand-800"
                  >
                    ({{ priorityPreviewStats.basketBreakdown }})
                  </span>
                </span>
              </div>
            </div>

            <!-- Hint if selected is empty -->
            <p
              v-if="scope === 'selected' && selectedFamiliesCount === 0"
              class="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-[11px] text-amber-800 font-semibold"
            >
              لم يتم تحديد أي أسرة بعد. اذهب إلى صفحة <strong>سجل الأسر</strong> وحدد الأسر عبر مربعات الاختيار (Checkbox).
            </p>

            <!-- Delivery Status Filter -->
            <div class="pt-3 border-t border-slate-100">
              <div class="flex items-center gap-1.5 text-xs font-extrabold text-slate-800 mb-2">
                <Filter class="w-3.5 h-3.5 text-brand-700" />
                <span>فلتر حالة التسليم (للعمل الميداني):</span>
              </div>
              <div class="flex flex-wrap gap-2">
                <button
                  type="button"
                  @click="deliveryFilter = 'all'"
                  :class="[
                    'rounded-lg border px-3 py-1.5 text-xs font-bold transition-colors',
                    deliveryFilter === 'all'
                      ? 'border-brand-700 bg-brand-700 text-white'
                      : 'border-slate-200 bg-slate-50 text-slate-700 hover:bg-slate-100',
                  ]"
                >
                  الكل (الافتراضي)
                </button>
                <button
                  type="button"
                  @click="deliveryFilter = 'pending'"
                  :class="[
                    'rounded-lg border px-3 py-1.5 text-xs font-bold transition-colors',
                    deliveryFilter === 'pending'
                      ? 'border-gold-600 bg-gold-500 text-white'
                      : 'border-gold-200 bg-gold-50 text-gold-900 hover:bg-gold-100',
                  ]"
                >
                  قيد الانتظار فقط (قبل التسليم)
                </button>
                <button
                  type="button"
                  @click="deliveryFilter = 'delivered'"
                  :class="[
                    'rounded-lg border px-3 py-1.5 text-xs font-bold transition-colors',
                    deliveryFilter === 'delivered'
                      ? 'border-emerald-700 bg-emerald-700 text-white'
                      : 'border-emerald-200 bg-emerald-50 text-emerald-900 hover:bg-emerald-100',
                  ]"
                >
                  المسلّمون فقط
                </button>
              </div>
            </div>
          </div>

          <!-- Card 3: اتجاه الصفحة -->
          <div class="rounded-2xl border border-slate-200 bg-white p-4 sm:p-5 shadow-sm">
            <div class="flex items-center gap-2 mb-3">
              <span
                class="inline-flex h-6 w-6 items-center justify-center rounded-full bg-brand-700 text-white text-xs font-extrabold"
              >
                3
              </span>
              <h3 class="text-sm font-extrabold text-slate-900">اتجاه الصفحة (A4)</h3>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <button
                type="button"
                @click="orientation = 'landscape'"
                :class="[
                  'rounded-xl border-2 p-3.5 flex items-center gap-3 text-right transition-all',
                  orientation === 'landscape'
                    ? 'border-brand-600 bg-brand-50/70 shadow-sm'
                    : 'border-slate-200 bg-white hover:border-brand-300',
                ]"
              >
                <div
                  :class="[
                    'flex h-10 w-10 items-center justify-center rounded-lg border shrink-0',
                    orientation === 'landscape'
                      ? 'bg-brand-700 text-white border-brand-700'
                      : 'bg-slate-100 text-slate-600 border-slate-200',
                  ]"
                >
                  <RectangleHorizontal class="w-5 h-5" />
                </div>
                <div>
                  <p class="text-xs font-extrabold text-slate-900">
                    أفقي (Landscape / Paysage)
                  </p>
                  <p class="text-[11px] text-slate-500 mt-0.5">
                    الافتراضي لمحضر التوزيع لتوسيع عمود الإمضاء.
                  </p>
                </div>
              </button>

              <button
                type="button"
                @click="orientation = 'portrait'"
                :class="[
                  'rounded-xl border-2 p-3.5 flex items-center gap-3 text-right transition-all',
                  orientation === 'portrait'
                    ? 'border-brand-600 bg-brand-50/70 shadow-sm'
                    : 'border-slate-200 bg-white hover:border-brand-300',
                ]"
              >
                <div
                  :class="[
                    'flex h-10 w-10 items-center justify-center rounded-lg border shrink-0',
                    orientation === 'portrait'
                      ? 'bg-brand-700 text-white border-brand-700'
                      : 'bg-slate-100 text-slate-600 border-slate-200',
                  ]"
                >
                  <RectangleVertical class="w-5 h-5" />
                </div>
                <div>
                  <p class="text-xs font-extrabold text-slate-900">
                    عمودي (Portrait)
                  </p>
                  <p class="text-[11px] text-slate-500 mt-0.5">
                    الافتراضي لاستمارة المستفيد والتقرير الختامي.
                  </p>
                </div>
              </button>
            </div>
          </div>
        </div>

        <!-- Right 4 cols: Card 4 (ملخص أمر الطباعة) -->
        <div class="lg:col-span-4 flex flex-col gap-4">
          <div
            class="rounded-2xl border-2 border-brand-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-5 lg:sticky lg:top-4"
          >
            <div class="space-y-4">
              <div class="flex items-center gap-2 border-b border-slate-100 pb-3">
                <span
                  class="inline-flex h-6 w-6 items-center justify-center rounded-full bg-gold-500 text-white text-xs font-extrabold"
                >
                  4
                </span>
                <h3 class="text-sm font-extrabold text-slate-900">ملخص أمر الطباعة</h3>
              </div>

              <dl class="space-y-2.5 text-xs">
                <div class="flex items-start justify-between gap-2">
                  <dt class="text-slate-500 font-semibold">نوع المطبوع</dt>
                  <dd class="font-extrabold text-slate-900 text-left">{{ docTypeLabel }}</dd>
                </div>
                <div class="flex items-start justify-between gap-2">
                  <dt class="text-slate-500 font-semibold">النطاق</dt>
                  <dd class="font-bold text-slate-800 text-left">{{ scopeLabel }}</dd>
                </div>
                <div class="flex items-start justify-between gap-2">
                  <dt class="text-slate-500 font-semibold">حالة التسليم</dt>
                  <dd class="font-bold text-slate-800 text-left">{{ deliveryFilterLabel }}</dd>
                </div>
                <div class="flex items-start justify-between gap-2">
                  <dt class="text-slate-500 font-semibold">اتجاه الصفحة</dt>
                  <dd class="font-bold text-brand-800 text-left">{{ orientationLabel }}</dd>
                </div>
              </dl>

              <div class="rounded-xl border border-brand-200 bg-brand-50 p-3.5 text-center">
                <p class="text-[11px] font-bold text-brand-800">إجمالي الأسر المشمولة</p>
                <p class="text-3xl font-extrabold text-brand-900 mt-0.5 leading-none">
                  {{ printFamilies.length }}
                </p>
                <p class="text-[11px] font-semibold text-brand-700 mt-1.5">
                  بإجمالي <strong>{{ printTotalMembers }}</strong> فرداً
                </p>
              </div>
            </div>

            <div class="space-y-2">
              <button
                type="button"
                @click="startPrint"
                :disabled="printFamilies.length === 0 || preparingPrint"
                class="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-brand-700 hover:bg-brand-800 disabled:bg-slate-300 disabled:text-slate-500 disabled:cursor-not-allowed px-4 py-3 text-sm font-extrabold text-white shadow-sm transition-colors"
              >
                <Printer class="w-4 h-4" />
                <span>
                  {{
                    preparingPrint
                      ? 'جارٍ تجهيز الطباعة...'
                      : `بدء الطباعة الآن (${printFamilies.length})`
                  }}
                </span>
              </button>

              <p class="text-[10.5px] text-slate-500 text-center flex items-center justify-center gap-1">
                <Sparkles class="w-3 h-3 text-gold-500 shrink-0" />
                <span>تصميم مقتصد للحبر بهوية الجمعية الرسمية.</span>
              </p>
            </div>
          </div>
        </div>
      </div>

      <!-- Blank Printable Form Card -->
      <div
        class="rounded-xl border border-brand-200 bg-brand-50/40 p-4 shadow-sm flex flex-wrap items-center justify-between gap-4"
      >
        <div class="flex items-center gap-3">
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-brand-100 text-brand-800 border border-brand-200 shrink-0"
          >
            <FileText class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-sm font-bold text-slate-900">
              استمارة قفة رمضان فارغة (للملء اليدوي)
            </h3>
            <p class="text-xs text-slate-600">
              قالب رسمي موفّر للحبر (A4 عمودي — صفحة واحدة لكل نسخة) بخطوط منقطة وجدول 10 أفراد جاهز للكتابة اليدوية.
            </p>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <span class="text-xs font-bold text-slate-700">عدد النسخ:</span>
          <div class="inline-flex items-center rounded-lg border border-slate-200 bg-white overflow-hidden">
            <button
              v-for="n in [1, 5, 10]"
              :key="n"
              type="button"
              @click="blankCopies = n"
              :class="[
                'px-2.5 py-1.5 text-xs font-bold transition-colors border-l border-slate-200 last:border-l-0',
                blankCopies === n
                  ? 'bg-brand-700 text-white'
                  : 'text-slate-700 hover:bg-slate-50',
              ]"
            >
              {{ n }}
            </button>
          </div>
          <input
            v-model.number="blankCopies"
            type="number"
            min="1"
            max="100"
            class="w-16 rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-center text-xs font-bold text-slate-900 focus:border-brand-600 focus:outline-none"
            aria-label="عدد نسخ الاستمارة الفارغة"
          />
          <button
            type="button"
            @click="startPrintBlankForm"
            :disabled="preparingPrint"
            class="inline-flex items-center justify-center gap-2 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2 text-xs font-extrabold text-white shadow-sm transition-colors"
          >
            <Printer class="w-4 h-4" />
            <span>طباعة استمارة قفة رمضان فارغة (للملء اليدوي)</span>
          </button>
        </div>
      </div>

      <!-- Mahfedha Export Card -->
      <div
        class="rounded-xl border border-gold-200 bg-gold-50/50 p-4 shadow-sm flex flex-wrap items-center justify-between gap-3"
      >
        <div class="flex items-center gap-3">
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-gold-100 text-gold-800 border border-gold-200"
          >
            <FileSpreadsheet class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-sm font-bold text-slate-900">تصدير متوافق مع برنامج المحفظة (mahfedha-aid)</h3>
            <p class="text-xs text-slate-600">
              يُصدّر جميع أسر الموسم النشط ({{ allFamiliesSorted.length }} أسرة) بتنسيق Excel الرسمي لبرنامج المحفظة.
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="handleExportMahfedha"
          :disabled="exportingMahfedha"
          class="inline-flex items-center justify-center gap-2 rounded-lg bg-gold-600 hover:bg-gold-700 disabled:opacity-60 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
        >
          <Download class="w-4 h-4" />
          <span>{{ exportingMahfedha ? 'جارٍ التصدير...' : 'تصدير لبرنامج المحفظة' }}</span>
        </button>
      </div>
    </section>

    <!-- Print-only Area -->
    <div id="print-area" class="print-only">
      <FamilyFormPrint
        v-if="printingBlankForm"
        :blank="true"
        :copies="blankCopies"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :priority-tiers="priorityTiersStore.activeTiers"
        :basket-types="basketsStore.basketTypes"
        :logo-data-uri="logoDataUri"
      />

      <DistributionRegisterPrint
        v-else-if="docType === 'register'"
        :families="printFamilies"
        title="محضر توزيع قفة رمضان"
        :subtitle="registerSubtitle"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :priority-tiers="priorityTiersStore.activeTiers"
        :basket-types="basketsStore.basketTypes"
        :avatar-cache="familiesStore.avatarCache"
        :logo-data-uri="logoDataUri"
      />

      <FamilyFormPrint
        v-else-if="docType === 'forms'"
        :blank="false"
        :families="printFamilies"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :priority-tiers="priorityTiersStore.activeTiers"
        :basket-types="basketsStore.basketTypes"
        :avatar-cache="familiesStore.avatarCache"
        :logo-data-uri="logoDataUri"
      />

      <SummaryReportPrint
        v-else
        :families="printFamilies"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :priority-tiers="priorityTiersStore.activeTiers"
        :logo-data-uri="logoDataUri"
      />
    </div>
  </div>
</template>
