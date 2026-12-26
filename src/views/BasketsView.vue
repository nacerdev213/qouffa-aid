<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import Swal from 'sweetalert2'
import {
  ShoppingBasket,
  Plus,
  Pencil,
  Trash2,
  AlertTriangle,
  CheckCircle2,
  CalendarClock,
  Copy,
  X,
  TrendingUp,
  TrendingDown,
  PackageCheck,
  Target,
  Users,
} from 'lucide-vue-next'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useFamiliesStore } from '../stores/familiesStore'
import {
  useBasketsStore,
  BASKET_PERIOD_LABELS,
  getDefaultCyclesForPeriod,
} from '../stores/basketsStore'

const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()
const basketsStore = useBasketsStore()

// Add/Edit basket type modal
const formModalOpen = ref(false)
const editingId = ref(null)
const formName = ref('')
const formMinMembers = ref(1)
const formMaxMembers = ref(3)
const formAvailableQty = ref(0)
const formError = ref('')

// Quick edit season period modal
const periodModalOpen = ref(false)
const periodSaving = ref(false)
const editPeriod = ref('monthly')
const editCycles = ref(1)

const otherSeasons = computed(() =>
  seasonsStore.seasons.filter((s) => s.id !== seasonsStore.activeSeasonId)
)

const activeSeasonName = computed(() => seasonsStore.activeSeason?.name || 'الموسم النشط')

const uncoveredPreviewNames = computed(() => {
  const list = basketsStore.uncoveredFamilies
  if (list.length <= 5) {
    return list.map((f) => `${f.full_name} (${f.members_count} أفراد)`).join('، ')
  }
  return (
    list
      .slice(0, 5)
      .map((f) => `${f.full_name} (${f.members_count} أفراد)`)
      .join('، ') + ` و${list.length - 5} أسرة أخرى`
  )
})

function formatPct(val) {
  const num = Number(val)
  if (!Number.isFinite(num)) return '0%'
  return `${Math.round(num)}%`
}

function progressBarClass(item) {
  if (item.total_needed === 0) return 'bg-emerald-500'
  if (item.raw_coverage_pct >= 100) return 'bg-emerald-600'
  if (item.raw_coverage_pct >= 70) return 'bg-amber-500'
  return 'bg-rose-500'
}

function openAddModal() {
  editingId.value = null
  formName.value = ''
  formError.value = ''
  const existing = basketsStore.basketTypes
  if (existing.length > 0) {
    const maxSoFar = Math.max(...existing.map((b) => Number(b.max_members) || 0))
    formMinMembers.value = maxSoFar + 1
    formMaxMembers.value = maxSoFar + 2
  } else {
    formMinMembers.value = 1
    formMaxMembers.value = 3
  }
  formAvailableQty.value = 0
  formModalOpen.value = true
}

function openEditModal(item) {
  editingId.value = item.id
  formName.value = item.name
  formMinMembers.value = Number(item.min_members) || 1
  formMaxMembers.value = Number(item.max_members) || 1
  formAvailableQty.value = Number(item.available_qty) || 0
  formError.value = ''
  formModalOpen.value = true
}

function closeFormModal() {
  if (basketsStore.saving) return
  formModalOpen.value = false
  formError.value = ''
}

async function handleSaveBasketType() {
  formError.value = ''
  const name = formName.value.trim()
  const min = Number(formMinMembers.value)
  const max = Number(formMaxMembers.value)
  const qty = Number(formAvailableQty.value)

  if (!name) {
    formError.value = 'يرجى إدخال اسم نوع القفة.'
    return
  }
  if (!Number.isInteger(min) || min < 1) {
    formError.value = 'الحد الأدنى لعدد الأفراد يجب أن يكون عدداً صحيحاً لا يقل عن 1.'
    return
  }
  if (!Number.isInteger(max) || max < min) {
    formError.value = 'الحد الأقصى يجب أن يكون أكبر من أو يساوي الحد الأدنى.'
    return
  }
  if (!Number.isInteger(qty) || qty < 0) {
    formError.value = 'الكمية المتوفرة يجب أن تكون عدداً صحيحاً (0 أو أكثر).'
    return
  }

  const res = await basketsStore.upsertBasketType({
    id: editingId.value,
    season_id: seasonsStore.activeSeasonId,
    name,
    min_members: min,
    max_members: max,
    available_qty: qty,
  })

  if (!res.ok) {
    formError.value = res.error || 'تعذر حفظ نوع القفة.'
    return
  }

  formModalOpen.value = false
  Swal.fire({
    toast: true,
    position: 'top-start',
    icon: 'success',
    title: editingId.value ? 'تم تحديث نوع القفة بنجاح' : 'تمت إضافة نوع القفة بنجاح',
    showConfirmButton: false,
    timer: 2200,
  })
}

async function handleDeleteBasketType(item) {
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف نوع القفة',
    html: `هل أنت متأكد من حذف فئة <strong>${item.name}</strong> (${item.min_members} - ${item.max_members} أفراد)؟`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await basketsStore.deleteBasketType(item.id)
  if (res.ok) {
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف نوع القفة',
      showConfirmButton: false,
      timer: 2000,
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

function openPeriodModal() {
  editPeriod.value = basketsStore.activePeriod
  editCycles.value = basketsStore.activeCycles
  periodModalOpen.value = true
}

function onPeriodChange(newPeriod) {
  editPeriod.value = newPeriod
  editCycles.value = getDefaultCyclesForPeriod(newPeriod)
}

async function handleSavePeriod() {
  if (!seasonsStore.activeSeasonId) return
  const cycles = Number(editCycles.value)
  if (!Number.isInteger(cycles) || cycles < 1) {
    Swal.fire({
      icon: 'warning',
      title: 'قيمة غير صالحة',
      text: 'عدد الدورات يجب أن يكون عدداً صحيحاً لا يقل عن 1.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  periodSaving.value = true
  const res = await seasonsStore.updateSeasonPeriod(
    seasonsStore.activeSeasonId,
    editPeriod.value,
    cycles
  )
  periodSaving.value = false

  if (!res.ok) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التحديث',
      text: res.error || 'حدث خطأ أثناء تحديث زمن القفة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
    return
  }

  periodModalOpen.value = false
  Swal.fire({
    toast: true,
    position: 'top-start',
    icon: 'success',
    title: 'تم تحديث زمن القفة وعدد الدورات',
    showConfirmButton: false,
    timer: 2200,
  })
}

async function handleDuplicateFromSeason() {
  if (otherSeasons.value.length === 0) return
  const inputOptions = {}
  for (const s of otherSeasons.value) {
    inputOptions[s.id] = `${s.name} (${s.year})`
  }

  const pick = await Swal.fire({
    title: 'نسخ أنواع القفف من موسم آخر',
    text: 'سيتم نسخ الفئات التي لا تتداخل نطاقاتها مع الفئات الحالية في هذا الموسم.',
    input: 'select',
    inputOptions,
    inputPlaceholder: 'اختر الموسم المصدر',
    showCancelButton: true,
    confirmButtonText: 'نسخ الفئات',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#047857',
    cancelButtonColor: '#64748b',
  })

  if (!pick.isConfirmed || !pick.value) return

  const res = await basketsStore.duplicateFromSeason(
    pick.value,
    seasonsStore.activeSeasonId
  )
  if (res.ok) {
    Swal.fire({
      icon: 'success',
      title: 'تم نسخ أنواع القفف',
      text: `تم نسخ ${res.count} فئة قفة إلى موسم ${activeSeasonName.value}.`,
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  } else {
    Swal.fire({
      icon: 'warning',
      title: 'تنبيه',
      text: res.error || 'تعذر نسخ أنواع القفف.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  }
}

watch(
  () => seasonsStore.activeSeasonId,
  (sid) => {
    if (sid) {
      basketsStore.fetchBasketTypes(sid)
    }
  }
)

onMounted(async () => {
  if (seasonsStore.activeSeasonId) {
    if (familiesStore.families.length === 0) {
      await familiesStore.fetchFamilies(seasonsStore.activeSeasonId)
    }
    await basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
  }
})
</script>

<template>
  <section class="space-y-5">
    <!-- Top bar: Active season basket period & cycles -->
    <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
      <div class="flex flex-wrap items-center gap-3">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
          <CalendarClock class="w-5 h-5" />
        </div>
        <div>
          <div class="flex flex-wrap items-center gap-2">
            <h2 class="text-sm font-bold text-slate-900">
              معيار القفة لموسم: <span class="text-brand-800">{{ activeSeasonName }}</span>
            </h2>
            <span class="inline-flex items-center rounded-full bg-gold-50 border border-gold-200 px-2.5 py-0.5 text-[11px] font-bold text-gold-700">
              قفة {{ basketsStore.activePeriodLabel }}
            </span>
            <span class="inline-flex items-center rounded-full bg-brand-50 border border-brand-200 px-2.5 py-0.5 text-[11px] font-bold text-brand-800 tabular-nums">
              {{ basketsStore.activeCycles }} {{ basketsStore.activeCycles === 1 ? 'دورة' : 'دورات' }}
            </span>
          </div>
          <p class="text-xs text-slate-500 mt-0.5">
            تخطيط الكفاية يعتمد على الأسر المؤهلة (مع استثناء المرفوضين):
            <strong class="text-slate-700 tabular-nums">{{ basketsStore.summary.total_eligible }}</strong> أسرة مؤهلة.
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          @click="openPeriodModal"
          class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 px-3 py-2 text-xs font-semibold text-slate-700 transition-colors"
        >
          <Pencil class="w-3.5 h-3.5 text-gold-600" />
          <span>تعديل الزمن والدورات</span>
        </button>

        <button
          v-if="otherSeasons.length > 0"
          type="button"
          @click="handleDuplicateFromSeason"
          class="inline-flex items-center gap-1.5 rounded-lg border border-brand-200 bg-brand-50/70 hover:bg-brand-50 px-3 py-2 text-xs font-semibold text-brand-800 transition-colors"
        >
          <Copy class="w-3.5 h-3.5" />
          <span>نسخ من موسم سابق</span>
        </button>

        <button
          type="button"
          @click="openAddModal"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs font-semibold text-white shadow-sm transition-colors"
        >
          <Plus class="w-4 h-4" />
          <span>إضافة نوع قفة</span>
        </button>
      </div>
    </div>

    <!-- Uncovered families warning -->
    <div
      v-if="basketsStore.summary.uncovered_count > 0"
      class="flex items-start gap-3 rounded-xl border border-amber-200 bg-amber-50 p-4 text-amber-900 shadow-sm"
    >
      <AlertTriangle class="w-5 h-5 text-amber-600 shrink-0 mt-0.5" />
      <div class="min-w-0 flex-1 space-y-1">
        <p class="text-xs sm:text-sm font-bold">
          تنبيه: توجد
          <span class="tabular-nums underline decoration-amber-400">{{ basketsStore.summary.uncovered_count }}</span>
          أسرة مؤهلة غير مغطاة بأي فئة قفة حالياً!
        </p>
        <p class="text-[11px] sm:text-xs text-amber-800/90 leading-relaxed">
          {{ uncoveredPreviewNames }}. يرجى إضافة فئة قفة تشمل نطاق عدد أفرادها أو تعديل النطاقات الحالية.
        </p>
      </div>
    </div>

    <!-- Summary KPI Cards -->
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
      <!-- Total Available -->
      <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex items-start justify-between gap-3">
        <div>
          <p class="text-xs font-semibold text-slate-500">إجمالي القفف المتوفرة</p>
          <p class="mt-2 text-2xl font-extrabold text-slate-900 tabular-nums">
            {{ basketsStore.summary.total_available.toLocaleString('en-US') }}
          </p>
          <p class="mt-1 text-[11px] text-slate-500">
            عبر <strong class="tabular-nums">{{ basketsStore.summary.types_count }}</strong> فئات قفف
          </p>
        </div>
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border bg-brand-50 text-brand-700 border-brand-100">
          <ShoppingBasket class="w-5 h-5" />
        </div>
      </div>

      <!-- Total Needed -->
      <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex items-start justify-between gap-3">
        <div>
          <p class="text-xs font-semibold text-slate-500">الاحتياج الكلي للموسم</p>
          <p class="mt-2 text-2xl font-extrabold text-slate-900 tabular-nums">
            {{ basketsStore.summary.total_needed.toLocaleString('en-US') }}
          </p>
          <p class="mt-1 text-[11px] text-slate-500">
            <strong class="tabular-nums">{{ basketsStore.summary.total_matched }}</strong> أسرة ×
            <strong class="tabular-nums">{{ basketsStore.activeCycles }}</strong> {{ basketsStore.activeCycles === 1 ? 'دورة' : 'دورات' }}
          </p>
        </div>
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border bg-gold-50 text-gold-700 border-gold-100">
          <Users class="w-5 h-5" />
        </div>
      </div>

      <!-- Balance (Surplus / Deficit) -->
      <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex items-start justify-between gap-3">
        <div>
          <p class="text-xs font-semibold text-slate-500">الرصيد (فائض / عجز)</p>
          <p
            :class="[
              'mt-2 text-2xl font-extrabold tabular-nums',
              basketsStore.summary.total_balance >= 0 ? 'text-emerald-700' : 'text-rose-600',
            ]"
            dir="ltr"
          >
            {{ basketsStore.summary.total_balance > 0 ? '+' : '' }}{{ basketsStore.summary.total_balance.toLocaleString('en-US') }}
          </p>
          <p class="mt-1 text-[11px] font-medium" :class="basketsStore.summary.total_balance >= 0 ? 'text-emerald-700' : 'text-rose-600'">
            {{ basketsStore.summary.total_balance >= 0 ? 'فائض عن الاحتياج الكلي' : 'عجز يتطلب تعزيز الكمية أو الفرز' }}
          </p>
        </div>
        <div
          :class="[
            'flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border',
            basketsStore.summary.total_balance >= 0
              ? 'bg-emerald-50 text-emerald-700 border-emerald-100'
              : 'bg-rose-50 text-rose-700 border-rose-100',
          ]"
        >
          <TrendingUp v-if="basketsStore.summary.total_balance >= 0" class="w-5 h-5" />
          <TrendingDown v-else class="w-5 h-5" />
        </div>
      </div>

      <!-- Coverage % -->
      <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex items-start justify-between gap-3">
        <div class="min-w-0 flex-1">
          <p class="text-xs font-semibold text-slate-500">نسبة التغطية الإجمالية</p>
          <p class="mt-2 text-2xl font-extrabold text-slate-900 tabular-nums">
            {{ formatPct(basketsStore.summary.coverage_pct) }}
          </p>
          <div class="mt-2 h-2 w-full rounded-full bg-slate-100 overflow-hidden">
            <div
              :class="[
                'h-full rounded-full transition-all duration-300',
                basketsStore.summary.coverage_pct >= 100
                  ? 'bg-emerald-600'
                  : basketsStore.summary.coverage_pct >= 70
                    ? 'bg-amber-500'
                    : 'bg-rose-500',
              ]"
              :style="{ width: `${Math.min(100, Math.max(0, basketsStore.summary.coverage_pct))}%` }"
            />
          </div>
        </div>
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border bg-sky-50 text-sky-700 border-sky-100">
          <Target class="w-5 h-5" />
        </div>
      </div>
    </div>

    <!-- Detailed Basket Types Table -->
    <div class="rounded-xl border border-slate-200 bg-white shadow-sm overflow-hidden">
      <div class="flex flex-wrap items-center justify-between gap-2 px-5 py-4 border-b border-slate-100 bg-slate-50/70">
        <div class="flex items-center gap-2">
          <PackageCheck class="w-4 h-4 text-brand-700" />
          <h3 class="text-sm font-bold text-slate-900">تفصيل فئات القفف وتخطيط الكفاية</h3>
        </div>
        <span class="text-[11px] font-semibold text-slate-500">
          النطاقات لا تقبل التداخل داخل نفس الموسم
        </span>
      </div>

      <div
        v-if="basketsStore.loading"
        class="p-10 text-center text-xs font-semibold text-slate-500"
      >
        جارٍ تحميل أنواع القفف...
      </div>

      <div
        v-else-if="basketsStore.basketAnalytics.length === 0"
        class="p-10 text-center space-y-3"
      >
        <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-2xl bg-brand-50 text-brand-600 border border-brand-100">
          <ShoppingBasket class="w-6 h-6" />
        </div>
        <div class="space-y-1">
          <p class="text-sm font-bold text-slate-800">لم تُضف أي فئة قفة بعد لهذا الموسم</p>
          <p class="text-xs text-slate-500">
            أضف فئات مثل: «قفة صغيرة (1–3 أفراد)»، «قفة متوسطة (4–6 أفراد)»، «قفة كبيرة (7+ أفراد)».
          </p>
        </div>
        <button
          type="button"
          @click="openAddModal"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs font-semibold text-white shadow-sm transition-colors"
        >
          <Plus class="w-4 h-4" />
          <span>إضافة أول نوع قفة</span>
        </button>
      </div>

      <div v-else class="overflow-x-auto">
        <table class="w-full text-right text-xs sm:text-sm">
          <thead>
            <tr class="border-b border-slate-200 bg-slate-50 text-[11px] font-bold text-slate-600">
              <th class="px-4 py-3 whitespace-nowrap">نوع القفة</th>
              <th class="px-4 py-3 whitespace-nowrap">نطاق الأفراد</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">الأسر المطابقة</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">الاحتياج/الدورة</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">الاحتياج الكلي</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">المتوفر</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">الموزَّع فعلياً</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">المتبقي من المتوفر</th>
              <th class="px-4 py-3 whitespace-nowrap text-center">الرصيد</th>
              <th class="px-4 py-3 whitespace-nowrap min-w-[140px]">نسبة التغطية</th>
              <th class="px-4 py-3 whitespace-nowrap text-left">إجراءات</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <template v-for="item in basketsStore.basketAnalytics" :key="item.id">
              <tr class="hover:bg-slate-50/70 transition-colors">
                <td class="px-4 py-3.5 font-bold text-slate-900 whitespace-nowrap">
                  {{ item.name }}
                </td>
                <td class="px-4 py-3.5 whitespace-nowrap">
                  <span class="inline-flex items-center rounded-full bg-slate-100 border border-slate-200 px-2.5 py-0.5 text-[11px] font-semibold text-slate-700 tabular-nums">
                    {{ item.min_members }} – {{ item.max_members }} أفراد
                  </span>
                </td>
                <td class="px-4 py-3.5 text-center font-semibold text-slate-800 tabular-nums">
                  {{ item.matched_families }}
                </td>
                <td class="px-4 py-3.5 text-center text-slate-600 tabular-nums">
                  {{ item.needed_per_cycle }}
                </td>
                <td class="px-4 py-3.5 text-center font-bold text-slate-900 tabular-nums">
                  {{ item.total_needed }}
                </td>
                <td class="px-4 py-3.5 text-center font-bold text-brand-800 tabular-nums">
                  {{ item.available_qty }}
                </td>
                <td class="px-4 py-3.5 text-center font-bold text-emerald-700 tabular-nums">
                  {{ item.delivered_qty }}
                </td>
                <td class="px-4 py-3.5 text-center whitespace-nowrap">
                  <span
                    :class="[
                      'inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-[11px] font-extrabold tabular-nums',
                      item.is_over_distributed
                        ? 'bg-rose-50 text-rose-700 border-rose-300'
                        : 'bg-slate-50 text-slate-800 border-slate-200',
                    ]"
                  >
                    <AlertTriangle v-if="item.is_over_distributed" class="w-3 h-3 text-rose-600 shrink-0" />
                    <span dir="ltr">{{ item.remaining_qty }}</span>
                  </span>
                </td>
                <td class="px-4 py-3.5 text-center whitespace-nowrap">
                  <span
                    :class="[
                      'inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-[11px] font-extrabold tabular-nums',
                      item.balance >= 0
                        ? 'bg-emerald-50 text-emerald-800 border-emerald-200'
                        : 'bg-rose-50 text-rose-700 border-rose-200',
                    ]"
                    dir="ltr"
                  >
                    {{ item.balance > 0 ? '+' : '' }}{{ item.balance }}
                  </span>
                </td>
                <td class="px-4 py-3.5">
                  <div class="flex items-center gap-2">
                    <div class="h-2 flex-1 rounded-full bg-slate-100 overflow-hidden">
                      <div
                        :class="['h-full rounded-full transition-all duration-300', progressBarClass(item)]"
                        :style="{ width: `${Math.min(100, Math.max(0, item.coverage_pct))}%` }"
                      />
                    </div>
                    <span class="text-[11px] font-bold text-slate-700 tabular-nums w-10 text-left">
                      {{ formatPct(item.raw_coverage_pct) }}
                    </span>
                  </div>
                </td>
                <td class="px-4 py-3.5 text-left whitespace-nowrap">
                  <div class="inline-flex items-center gap-1.5">
                    <button
                      type="button"
                      @click="openEditModal(item)"
                      class="rounded-lg border border-slate-200 p-1.5 text-slate-600 hover:bg-brand-50 hover:text-brand-700 hover:border-brand-200 transition-colors"
                      title="تعديل"
                    >
                      <Pencil class="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      @click="handleDeleteBasketType(item)"
                      class="rounded-lg border border-slate-200 p-1.5 text-rose-600 hover:bg-rose-50 hover:border-rose-200 transition-colors"
                      title="حذف"
                    >
                      <Trash2 class="w-3.5 h-3.5" />
                    </button>
                  </div>
                </td>
              </tr>

              <!-- Over-distribution warning row -->
              <tr v-if="item.is_over_distributed" class="bg-rose-50/75">
                <td colspan="11" class="px-4 py-2">
                  <div class="flex items-center gap-2 text-[11px] sm:text-xs font-bold text-rose-800">
                    <AlertTriangle class="w-4 h-4 text-rose-600 shrink-0" />
                    <span>
                      تنبيه تجاوز: الموزَّع فعلياً ({{ item.delivered_qty }}) تجاوز الكمية المتوفرة المسجلة ({{ item.available_qty }}) بمقدار {{ Math.abs(item.remaining_qty) }} قفة!
                    </span>
                  </div>
                </td>
              </tr>

              <!-- Priority threshold message row when in deficit -->
              <tr v-if="item.has_deficit" class="bg-rose-50/50">
                <td colspan="11" class="px-4 py-2.5">
                  <div class="flex flex-wrap items-center gap-2 text-[11px] sm:text-xs text-rose-800">
                    <AlertTriangle class="w-4 h-4 text-rose-600 shrink-0" />
                    <span>
                      <strong>توجيه نظام الأولوية ({{ item.name }}):</strong>
                      الكمية المتوفرة ({{ item.available_qty }} قفة) تغطي فعلياً
                      <strong class="tabular-nums">{{ item.coverable_families }}</strong>
                      أسرة من أصل
                      <strong class="tabular-nums">{{ item.matched_families }}</strong>
                      لجميع الدورات ({{ basketsStore.activeCycles }}).
                    </span>
                    <span
                      v-if="item.coverable_families > 0 && item.score_threshold !== null"
                      class="inline-flex items-center rounded-full bg-rose-100 border border-rose-200 px-2.5 py-0.5 font-bold text-rose-900"
                    >
                      الحد الأدنى لنقاط الأولوية للتغطية الكاملة: ≥ {{ item.score_threshold }} نقطة
                    </span>
                    <span
                      v-else
                      class="inline-flex items-center rounded-full bg-rose-100 border border-rose-200 px-2.5 py-0.5 font-bold text-rose-900"
                    >
                      الكمية لا تكفي لتغطية أي أسرة لكل الدورات — يرجى زيادة المتوفر
                    </span>
                  </div>
                </td>
              </tr>
              <tr v-else-if="item.matched_families > 0" class="bg-emerald-50/25">
                <td colspan="11" class="px-4 py-1.5">
                  <div class="flex items-center gap-1.5 text-[11px] text-emerald-700">
                    <CheckCircle2 class="w-3.5 h-3.5 shrink-0" />
                    <span>تغطية كاملة متوفرة لجميع الأسر المطابقة في هذه الفئة عبر كامل الدورات.</span>
                  </div>
                </td>
              </tr>
            </template>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Add/Edit Basket Type Modal -->
    <div
      v-if="formModalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-[1px]"
      @click.self="closeFormModal"
    >
      <div class="w-full max-w-md rounded-2xl bg-white shadow-xl border border-slate-200 overflow-hidden">
        <div class="flex items-center justify-between px-5 py-4 bg-brand-900 text-white">
          <div class="flex items-center gap-2">
            <ShoppingBasket class="w-5 h-5 text-gold-400" />
            <h3 class="text-sm font-bold">
              {{ editingId ? 'تعديل نوع القفة' : 'إضافة نوع قفة جديد' }}
            </h3>
          </div>
          <button
            type="button"
            @click="closeFormModal"
            class="rounded-lg p-1 text-emerald-100/80 hover:bg-white/10 hover:text-white"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <form @submit.prevent="handleSaveBasketType" class="p-5 space-y-4">
          <div
            v-if="formError"
            class="flex items-start gap-2 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2.5 text-xs font-semibold text-rose-700"
          >
            <AlertTriangle class="w-4 h-4 shrink-0 mt-0.5" />
            <span>{{ formError }}</span>
          </div>

          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">اسم نوع القفة</label>
            <input
              v-model="formName"
              type="text"
              required
              placeholder="مثال: قفة متوسطة"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1.5">
              <label class="block text-xs font-bold text-slate-700">من (عدد الأفراد)</label>
              <input
                v-model.number="formMinMembers"
                type="number"
                required
                min="1"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>
            <div class="space-y-1.5">
              <label class="block text-xs font-bold text-slate-700">إلى (عدد الأفراد)</label>
              <input
                v-model.number="formMaxMembers"
                type="number"
                required
                :min="formMinMembers || 1"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>
          </div>

          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">الكمية المتوفرة (عدد القفف)</label>
            <input
              v-model.number="formAvailableQty"
              type="number"
              required
              min="0"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <p class="text-[11px] text-slate-500">
              أدخل إجمالي عدد القفف الجاهزة من هذا النوع لكامل الموسم ({{ basketsStore.activeCycles }} {{ basketsStore.activeCycles === 1 ? 'دورة' : 'دورات' }}).
            </p>
          </div>

          <div class="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              @click="closeFormModal"
              :disabled="basketsStore.saving"
              class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="basketsStore.saving"
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2 text-xs font-semibold text-white shadow-sm"
            >
              <CheckCircle2 class="w-4 h-4" />
              <span>{{ basketsStore.saving ? 'جارٍ الحفظ...' : editingId ? 'حفظ التعديلات' : 'إضافة الفئة' }}</span>
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Quick Edit Season Period Modal -->
    <div
      v-if="periodModalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-[1px]"
      @click.self="periodModalOpen = false"
    >
      <div class="w-full max-w-sm rounded-2xl bg-white shadow-xl border border-slate-200 overflow-hidden">
        <div class="flex items-center justify-between px-5 py-4 bg-brand-900 text-white">
          <div class="flex items-center gap-2">
            <CalendarClock class="w-5 h-5 text-gold-400" />
            <h3 class="text-sm font-bold">زمن القفة وعدد الدورات</h3>
          </div>
          <button
            type="button"
            @click="periodModalOpen = false"
            class="rounded-lg p-1 text-emerald-100/80 hover:bg-white/10 hover:text-white"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <form @submit.prevent="handleSavePeriod" class="p-5 space-y-4">
          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">زمن القفة</label>
            <div class="grid grid-cols-3 gap-2">
              <button
                v-for="(label, key) in BASKET_PERIOD_LABELS"
                :key="key"
                type="button"
                @click="onPeriodChange(key)"
                :class="[
                  'rounded-lg border px-2.5 py-2 text-xs font-bold transition-colors',
                  editPeriod === key
                    ? 'border-brand-600 bg-brand-50 text-brand-800 ring-1 ring-brand-600'
                    : 'border-slate-200 bg-white text-slate-600 hover:bg-slate-50',
                ]"
              >
                {{ label }}
              </button>
            </div>
          </div>

          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">عدد الدورات في الموسم</label>
            <input
              v-model.number="editCycles"
              type="number"
              required
              min="1"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <p class="text-[11px] text-slate-500">
              الافتراضي: أسبوعية (4 أو 5 دورات) • نصف شهرية (دورتان) • شهرية (دورة واحدة).
            </p>
          </div>

          <div class="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              @click="periodModalOpen = false"
              :disabled="periodSaving"
              class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="periodSaving"
              class="rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2 text-xs font-semibold text-white shadow-sm"
            >
              {{ periodSaving ? 'جارٍ الحفظ...' : 'حفظ' }}
            </button>
          </div>
        </form>
      </div>
    </div>
  </section>
</template>
