<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount, nextTick } from 'vue'
import Swal from 'sweetalert2'
import {
  Chart,
  DoughnutController,
  BarController,
  ArcElement,
  BarElement,
  CategoryScale,
  LinearScale,
  Tooltip,
  Legend,
} from 'chart.js'
import {
  Users,
  CheckCircle2,
  Clock,
  ShieldAlert,
  BarChart3,
  PieChart,
  MapPin,
  ArrowLeft,
  Check,
  HeartHandshake,
  TrendingUp,
  ShoppingBasket,
} from 'lucide-vue-next'
import { useAppStore } from '../stores/appStore'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { usePriorityTiersStore } from '../stores/priorityTiersStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useBasketsStore } from '../stores/basketsStore'
import {
  calculatePriorityScore,
  getPriorityTier,
  getCaseColorMeta,
} from '../utils/scoring'
import DeliverBasketModal from '../components/DeliverBasketModal.vue'

Chart.register(
  DoughnutController,
  BarController,
  ArcElement,
  BarElement,
  CategoryScale,
  LinearScale,
  Tooltip,
  Legend
)

Chart.defaults.font.family = "'Cairo', 'Tajawal', 'Segoe UI', Tahoma, sans-serif"

const appStore = useAppStore()
const familiesStore = useFamiliesStore()
const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const seasonsStore = useSeasonsStore()
const basketsStore = useBasketsStore()

const priorityCanvas = ref(null)
const neighborhoodCanvas = ref(null)
const statusCanvas = ref(null)
const deliverModalOpen = ref(false)
const deliveringFamily = ref(null)

let priorityChart = null
let neighborhoodChart = null
let statusChart = null

const activeSeasonLabel = computed(() => {
  return seasonsStore.activeSeason?.name || 'الموسم النشط'
})

const enrichedFamilies = computed(() => {
  const cases = socialCasesStore.cases
  const activeTiers = priorityTiersStore.activeTiers
  return familiesStore.families.map((f) => {
    const score = calculatePriorityScore(f, cases)
    const tier = getPriorityTier(score, activeTiers)
    return { ...f, score, tier }
  })
})

const stats = computed(() => {
  const list = enrichedFamilies.value
  const activeTiers = priorityTiersStore.activeTiers
  const highestTier = activeTiers[0] || null
  const total = list.length
  let totalMembers = 0
  let delivered = 0
  let pending = 0
  let postponed = 0
  let rejected = 0

  const tierCounts = new Map()
  for (const t of activeTiers) {
    tierCounts.set(t.id, 0)
  }

  for (const f of list) {
    totalMembers += Number(f.members_count) || 0

    if (f.distribution_status === 'delivered') delivered++
    else if (f.distribution_status === 'postponed') postponed++
    else if (f.distribution_status === 'rejected') rejected++
    else pending++

    tierCounts.set(f.tier.id, (tierCounts.get(f.tier.id) || 0) + 1)
  }

  const waiting = pending + postponed
  const completionRate = total > 0 ? Math.round((delivered / total) * 100) : 0
  const highestCount = highestTier ? tierCounts.get(highestTier.id) || 0 : 0
  const highestRate = total > 0 ? Math.round((highestCount / total) * 100) : 0

  const tierBreakdown = activeTiers.map((t) => ({
    id: t.id,
    label: t.name,
    count: tierCounts.get(t.id) || 0,
    chartColor: t.chartColor,
  }))

  return {
    total,
    totalMembers,
    delivered,
    pending,
    postponed,
    rejected,
    waiting,
    completionRate,
    highestTier,
    critical: highestCount,
    criticalRate: highestRate,
    tierBreakdown,
  }
})

const kpiCards = computed(() => {
  const top = stats.value.highestTier
  const topLabel = top
    ? `${top.name} (≥ ${top.min_score} نقطة)`
    : 'الأولوية القصوى'

  return [
    {
      label: 'إجمالي الأسر المسجلة',
      value: stats.value.total.toLocaleString('en-US'),
      hint: `إجمالي الأفراد: ${stats.value.totalMembers.toLocaleString('en-US')} فرد`,
      icon: Users,
      iconBg: 'bg-brand-50 text-brand-700 border-brand-100',
    },
    {
      label: 'القفف الموزعة',
      value: stats.value.delivered.toLocaleString('en-US'),
      hint: `نسبة الإنجاز: ${stats.value.completionRate}%`,
      icon: CheckCircle2,
      iconBg: 'bg-emerald-50 text-emerald-700 border-emerald-100',
    },
    {
      label: 'قيد الانتظار / المؤجلة',
      value: stats.value.waiting.toLocaleString('en-US'),
      hint: `منها ${stats.value.postponed.toLocaleString('en-US')} أسرة مؤجلة`,
      icon: Clock,
      iconBg: 'bg-gold-50 text-gold-700 border-gold-100',
    },
    {
      label: topLabel,
      value: stats.value.critical.toLocaleString('en-US'),
      hint: `تمثل ${stats.value.criticalRate}% من إجمالي الأسر`,
      icon: ShieldAlert,
      iconBg: 'bg-rose-50 text-rose-700 border-rose-100',
    },
  ]
})

const neighborhoodDistribution = computed(() => {
  const counts = new Map()
  for (const f of familiesStore.families) {
    const hood = (f.neighborhood || '').trim() || 'غير محدد'
    counts.set(hood, (counts.get(hood) || 0) + 1)
  }
  return Array.from(counts.entries())
    .map(([name, count]) => ({ name, count }))
    .sort((a, b) => b.count - a.count)
    .slice(0, 8)
})

const topPendingFamilies = computed(() => {
  return enrichedFamilies.value
    .filter((f) => f.distribution_status === 'pending')
    .sort((a, b) => {
      if (b.score !== a.score) return b.score - a.score
      return (a.serial || 0) - (b.serial || 0)
    })
    .slice(0, 6)
})

const topSocialCases = computed(() => {
  const total = familiesStore.families.length
  const counts = new Map()

  for (const f of familiesStore.families) {
    if (!Array.isArray(f.case_ids)) continue
    for (const cid of f.case_ids) {
      counts.set(cid, (counts.get(cid) || 0) + 1)
    }
  }

  return socialCasesStore.cases
    .map((c) => {
      const count = counts.get(c.id) || 0
      const pct = total > 0 ? Math.round((count / total) * 100) : 0
      return {
        id: c.id,
        name: c.name,
        points: c.points,
        count,
        pct,
        colorMeta: getCaseColorMeta(c.color),
      }
    })
    .filter((item) => item.count > 0)
    .sort((a, b) => b.count - a.count)
    .slice(0, 6)
})

const hasData = computed(() => stats.value.total > 0)

function destroyCharts() {
  if (priorityChart) {
    priorityChart.destroy()
    priorityChart = null
  }
  if (neighborhoodChart) {
    neighborhoodChart.destroy()
    neighborhoodChart = null
  }
  if (statusChart) {
    statusChart.destroy()
    statusChart = null
  }
}

function renderCharts() {
  destroyCharts()
  if (!hasData.value) return

  // 1. Priority Tiers — Doughnut (Dynamic)
  if (priorityCanvas.value) {
    const breakdown = stats.value.tierBreakdown
    priorityChart = new Chart(priorityCanvas.value, {
      type: 'doughnut',
      data: {
        labels: breakdown.map((t) => t.label),
        datasets: [
          {
            data: breakdown.map((t) => t.count),
            backgroundColor: breakdown.map((t) => t.chartColor),
            borderColor: '#ffffff',
            borderWidth: 2,
            hoverOffset: 6,
          },
        ],
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        cutout: '62%',
        plugins: {
          legend: {
            position: 'bottom',
            rtl: true,
            labels: {
              boxWidth: 12,
              padding: 12,
              font: { size: 11, weight: '600' },
              color: '#334155',
            },
          },
          tooltip: {
            rtl: true,
            callbacks: {
              label(ctx) {
                const value = Number(ctx.raw) || 0
                const total = stats.value.total
                const pct = total > 0 ? Math.round((value / total) * 100) : 0
                return ` ${ctx.label}: ${value} أسرة (${pct}%)`
              },
            },
          },
        },
      },
    })
  }

  // 2. Neighborhood Distribution — Bar
  if (neighborhoodCanvas.value && neighborhoodDistribution.value.length > 0) {
    const labels = neighborhoodDistribution.value.map((item) => item.name)
    const values = neighborhoodDistribution.value.map((item) => item.count)

    neighborhoodChart = new Chart(neighborhoodCanvas.value, {
      type: 'bar',
      data: {
        labels,
        datasets: [
          {
            label: 'عدد الأسر',
            data: values,
            backgroundColor: '#059669',
            hoverBackgroundColor: '#047857',
            borderRadius: 6,
            maxBarThickness: 36,
          },
        ],
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        plugins: {
          legend: { display: false },
          tooltip: {
            rtl: true,
            callbacks: {
              label(ctx) {
                return ` عدد الأسر: ${Number(ctx.raw) || 0}`
              },
            },
          },
        },
        scales: {
          x: {
            grid: { display: false },
            ticks: {
              font: { size: 11, weight: '600' },
              color: '#475569',
            },
          },
          y: {
            beginAtZero: true,
            ticks: {
              precision: 0,
              font: { size: 11 },
              color: '#64748b',
            },
            grid: { color: '#f1f5f9' },
          },
        },
      },
    })
  }

  // 3. Distribution Status — Horizontal Bar
  if (statusCanvas.value) {
    const s = stats.value
    statusChart = new Chart(statusCanvas.value, {
      type: 'bar',
      data: {
        labels: ['تم التسليم', 'قيد الانتظار', 'مؤجل', 'مرفوض'],
        datasets: [
          {
            label: 'عدد الأسر',
            data: [s.delivered, s.pending, s.postponed, s.rejected],
            backgroundColor: ['#10b981', '#f59e0b', '#0ea5e9', '#f43f5e'],
            borderRadius: 6,
            maxBarThickness: 28,
          },
        ],
      },
      options: {
        indexAxis: 'y',
        responsive: true,
        maintainAspectRatio: false,
        plugins: {
          legend: { display: false },
          tooltip: {
            rtl: true,
            callbacks: {
              label(ctx) {
                const value = Number(ctx.raw) || 0
                const total = stats.value.total
                const pct = total > 0 ? Math.round((value / total) * 100) : 0
                return ` ${value} أسرة (${pct}%)`
              },
            },
          },
        },
        scales: {
          x: {
            beginAtZero: true,
            ticks: {
              precision: 0,
              font: { size: 11 },
              color: '#64748b',
            },
            grid: { color: '#f1f5f9' },
          },
          y: {
            grid: { display: false },
            ticks: {
              font: { size: 11, weight: '600' },
              color: '#334155',
            },
          },
        },
      },
    })
  }
}

function handleQuickDeliver(family) {
  deliveringFamily.value = family
  deliverModalOpen.value = true
}

function goToAllFamilies() {
  familiesStore.resetFilters()
  appStore.setView('families')
}

watch(
  [
    () => familiesStore.families,
    () => socialCasesStore.cases,
    () => priorityTiersStore.tiers,
  ],
  async () => {
    await nextTick()
    renderCharts()
  },
  { deep: true }
)

onMounted(async () => {
  await nextTick()
  renderCharts()
})

onBeforeUnmount(() => {
  destroyCharts()
})
</script>

<template>
  <section class="space-y-6">
    <!-- KPI Cards Grid -->
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
      <div
        v-for="card in kpiCards"
        :key="card.label"
        class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm flex items-start justify-between gap-3"
      >
        <div class="min-w-0">
          <p class="text-xs font-semibold text-slate-500">{{ card.label }}</p>
          <p class="mt-2 text-2xl font-extrabold text-slate-900 tabular-nums">{{ card.value }}</p>
          <p class="mt-1 text-[11px] font-medium text-slate-500">{{ card.hint }}</p>
        </div>

        <div
          :class="['flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border', card.iconBg]"
        >
          <component :is="card.icon" class="w-5 h-5" />
        </div>
      </div>
    </div>

    <!-- Active Season Distribution Progress Bar + Basket Sufficiency Summary -->
    <div class="grid grid-cols-1 xl:grid-cols-3 gap-4">
      <div class="xl:col-span-2 rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-3 mb-3">
          <div class="flex items-center gap-2.5">
            <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-brand-50 border border-brand-100 text-brand-700">
              <TrendingUp class="w-4 h-4" />
            </div>
            <div>
              <h2 class="text-sm font-bold text-slate-900">تقدم حملة التوزيع — {{ activeSeasonLabel }}</h2>
              <p class="text-[11px] text-slate-500">
                تم تسليم
                <span class="font-bold text-brand-800 tabular-nums">{{ stats.delivered }}</span>
                من أصل
                <span class="font-bold text-slate-800 tabular-nums">{{ stats.total }}</span>
                أسرة مسجلة
              </p>
            </div>
          </div>

          <span class="rounded-full bg-gold-50 border border-gold-100 px-3 py-1 text-xs font-extrabold text-gold-700 tabular-nums">
            {{ stats.completionRate }}%
          </span>
        </div>

        <div class="h-3.5 w-full rounded-full bg-slate-100 overflow-hidden border border-slate-200/70">
          <div
            class="h-full rounded-full bg-gradient-to-l from-brand-700 via-brand-500 to-gold-500 transition-all duration-500"
            :style="{ width: `${Math.min(100, Math.max(0, stats.completionRate))}%` }"
          ></div>
        </div>

        <div class="mt-3 flex flex-wrap items-center gap-4 text-[11px] text-slate-500">
          <span class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-emerald-500"></span>
            تم التسليم: <strong class="text-slate-800 tabular-nums">{{ stats.delivered }}</strong>
          </span>
          <span class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-amber-500"></span>
            قيد الانتظار: <strong class="text-slate-800 tabular-nums">{{ stats.pending }}</strong>
          </span>
          <span class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-sky-500"></span>
            مؤجل: <strong class="text-slate-800 tabular-nums">{{ stats.postponed }}</strong>
          </span>
          <span class="inline-flex items-center gap-1.5">
            <span class="h-2 w-2 rounded-full bg-rose-500"></span>
            مرفوض: <strong class="text-slate-800 tabular-nums">{{ stats.rejected }}</strong>
          </span>
        </div>
      </div>

      <!-- Compact Basket Sufficiency Card -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-3">
        <div class="flex items-start justify-between gap-2">
          <div class="flex items-center gap-2.5">
            <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-gold-50 border border-gold-100 text-gold-700">
              <ShoppingBasket class="w-4 h-4" />
            </div>
            <div>
              <h2 class="text-sm font-bold text-slate-900">حالة كفاية القفف</h2>
              <p class="text-[11px] text-slate-500">
                قفة {{ basketsStore.activePeriodLabel }} • {{ basketsStore.activeCycles }} {{ basketsStore.activeCycles === 1 ? 'دورة' : 'دورات' }}
              </p>
            </div>
          </div>

          <span
            v-if="basketsStore.summary.types_count > 0"
            :class="[
              'rounded-full border px-2.5 py-0.5 text-[11px] font-bold tabular-nums',
              basketsStore.summary.total_balance >= 0
                ? 'bg-emerald-50 text-emerald-800 border-emerald-200'
                : 'bg-rose-50 text-rose-700 border-rose-200',
            ]"
          >
            {{ Math.round(basketsStore.summary.coverage_pct) }}%
          </span>
        </div>

        <div v-if="basketsStore.summary.types_count > 0" class="flex items-center justify-between gap-3 text-xs">
          <div>
            <p class="text-[11px] text-slate-500">المتوفر</p>
            <p class="text-base font-extrabold text-brand-800 tabular-nums">
              {{ basketsStore.summary.total_available.toLocaleString('en-US') }}
            </p>
          </div>
          <div class="text-slate-300 font-bold">/</div>
          <div>
            <p class="text-[11px] text-slate-500">الاحتياج الكلي</p>
            <p class="text-base font-extrabold text-slate-900 tabular-nums">
              {{ basketsStore.summary.total_needed.toLocaleString('en-US') }}
            </p>
          </div>
          <div class="text-left">
            <p class="text-[11px] text-slate-500">{{ basketsStore.summary.total_balance >= 0 ? 'فائض' : 'عجز' }}</p>
            <p
              :class="[
                'text-base font-extrabold tabular-nums',
                basketsStore.summary.total_balance >= 0 ? 'text-emerald-700' : 'text-rose-600',
              ]"
              dir="ltr"
            >
              {{ basketsStore.summary.total_balance > 0 ? '+' : '' }}{{ basketsStore.summary.total_balance.toLocaleString('en-US') }}
            </p>
          </div>
        </div>
        <p v-else class="text-xs text-slate-500">
          لم تُحدد فئات القفف بعد لهذا الموسم.
        </p>

        <button
          type="button"
          @click="appStore.setView('baskets')"
          class="w-full inline-flex items-center justify-center gap-1.5 rounded-lg border border-brand-200 bg-brand-50/70 hover:bg-brand-50 px-3 py-1.5 text-xs font-bold text-brand-800 transition-colors"
        >
          <span>تفاصيل القفة</span>
          <ArrowLeft class="w-3.5 h-3.5" />
        </button>
      </div>
    </div>

    <!-- 3 Chart.js Charts Grid -->
    <div class="grid grid-cols-1 lg:grid-cols-3 gap-4">
      <!-- Chart 1: Priority Tiers Doughnut -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-sm font-bold text-slate-900">توزيع الأسر حسب فئة الأولوية</h2>
          <span class="rounded-full bg-slate-100 text-slate-600 border border-slate-200 px-2.5 py-0.5 text-[11px] font-semibold">
            {{ priorityTiersStore.activeTiers.length }} فئات
          </span>
        </div>
        <div class="relative h-64">
          <canvas v-if="hasData" ref="priorityCanvas"></canvas>
          <div
            v-else
            class="h-full rounded-lg border border-dashed border-slate-200 bg-slate-50/70 flex flex-col items-center justify-center text-slate-400 gap-2"
          >
            <PieChart class="w-8 h-8 text-slate-300" />
            <p class="text-xs font-medium">لا توجد أسر مسجلة بعد</p>
          </div>
        </div>
      </div>

      <!-- Chart 2: Neighborhoods Bar -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-sm font-bold text-slate-900">توزيع الأسر حسب الحي / المنطقة</h2>
          <span class="rounded-full bg-slate-100 text-slate-600 border border-slate-200 px-2.5 py-0.5 text-[11px] font-semibold">
            أبرز الأحياء
          </span>
        </div>
        <div class="relative h-64">
          <canvas v-if="hasData && neighborhoodDistribution.length > 0" ref="neighborhoodCanvas"></canvas>
          <div
            v-else
            class="h-full rounded-lg border border-dashed border-slate-200 bg-slate-50/70 flex flex-col items-center justify-center text-slate-400 gap-2"
          >
            <MapPin class="w-8 h-8 text-slate-300" />
            <p class="text-xs font-medium">لا توجد بيانات مناطق بعد</p>
          </div>
        </div>
      </div>

      <!-- Chart 3: Distribution Status Horizontal Bar -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-sm font-bold text-slate-900">حالة التسليم</h2>
          <span class="rounded-full bg-slate-100 text-slate-600 border border-slate-200 px-2.5 py-0.5 text-[11px] font-semibold">
            توزيع حي
          </span>
        </div>
        <div class="relative h-64">
          <canvas v-if="hasData" ref="statusCanvas"></canvas>
          <div
            v-else
            class="h-full rounded-lg border border-dashed border-slate-200 bg-slate-50/70 flex flex-col items-center justify-center text-slate-400 gap-2"
          >
            <BarChart3 class="w-8 h-8 text-slate-300" />
            <p class="text-xs font-medium">لا توجد بيانات تسليم بعد</p>
          </div>
        </div>
      </div>
    </div>

    <!-- Bottom Grid: Top Pending Families + Top Social Cases -->
    <div class="grid grid-cols-1 xl:grid-cols-3 gap-4">
      <!-- Top Priority Pending Families -->
      <div class="xl:col-span-2 rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex items-center justify-between gap-3 mb-4">
          <div>
            <h2 class="text-sm font-bold text-slate-900">أعلى الأسر استحقاقاً (قيد الانتظار)</h2>
            <p class="text-[11px] text-slate-500">مرتبة تنازلياً حسب مجموع نقاط الأولوية</p>
          </div>

          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-semibold text-brand-700 hover:bg-brand-50 hover:border-brand-200 transition-colors"
            @click="goToAllFamilies"
          >
            <span>عرض الكل</span>
            <ArrowLeft class="w-3.5 h-3.5" />
          </button>
        </div>

        <div
          v-if="topPendingFamilies.length === 0"
          class="rounded-lg border border-dashed border-slate-200 bg-slate-50/70 py-10 text-center"
        >
          <CheckCircle2 class="w-8 h-8 text-emerald-400 mx-auto mb-2" />
          <p class="text-xs font-semibold text-slate-600">
            {{ hasData ? 'تم تسليم جميع الأسر قيد الانتظار في هذا الموسم.' : 'لا توجد أسر مسجلة في هذا الموسم بعد.' }}
          </p>
        </div>

        <div v-else class="overflow-x-auto">
          <table class="w-full text-right text-xs sm:text-sm">
            <thead>
              <tr class="border-b border-slate-200 text-[11px] font-bold text-slate-500 bg-slate-50/80">
                <th class="p-3 rounded-tr-lg">#</th>
                <th class="p-3">رب الأسرة</th>
                <th class="p-3">الحي</th>
                <th class="p-3">النقاط / الفئة</th>
                <th class="p-3 text-left rounded-tl-lg">إجراء</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr
                v-for="family in topPendingFamilies"
                :key="family.id"
                class="hover:bg-slate-50/70 transition-colors"
              >
                <td class="p-3 font-bold text-slate-500 tabular-nums">{{ family.serial }}</td>
                <td class="p-3">
                  <p class="font-bold text-slate-900">{{ family.full_name }}</p>
                  <p class="text-[11px] text-slate-500">{{ family.members_count }} أفراد</p>
                </td>
                <td class="p-3 text-slate-600">{{ family.neighborhood || 'غير محدد' }}</td>
                <td class="p-3">
                  <span
                    :class="[
                      'inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold',
                      family.tier.badgeClass,
                    ]"
                  >
                    <span class="tabular-nums font-extrabold">{{ family.score }}</span>
                    <span>•</span>
                    <span>{{ family.tier.label }}</span>
                  </span>
                </td>
                <td class="p-3 text-left">
                  <button
                    type="button"
                    class="inline-flex items-center gap-1 rounded-lg bg-brand-700 px-3 py-1.5 text-[11px] font-bold text-white hover:bg-brand-800 transition-colors"
                    @click="handleQuickDeliver(family)"
                  >
                    <Check class="w-3.5 h-3.5" />
                    <span>تسليم سريع</span>
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Most Common Social Cases -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
        <div class="flex items-center gap-2 mb-4">
          <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-brand-50 border border-brand-100 text-brand-700">
            <HeartHandshake class="w-4 h-4" />
          </div>
          <div>
            <h2 class="text-sm font-bold text-slate-900">توزيع الحالات الاجتماعية</h2>
            <p class="text-[11px] text-slate-500">الأكثر تكراراً بين الأسر المسجلة</p>
          </div>
        </div>

        <div
          v-if="topSocialCases.length === 0"
          class="rounded-lg border border-dashed border-slate-200 bg-slate-50/70 py-10 text-center"
        >
          <HeartHandshake class="w-8 h-8 text-slate-300 mx-auto mb-2" />
          <p class="text-xs font-medium text-slate-500">لا توجد حالات اجتماعية مرتبطة بأسر بعد.</p>
        </div>

        <div v-else class="space-y-3.5">
          <div v-for="item in topSocialCases" :key="item.id" class="space-y-1.5">
            <div class="flex items-center justify-between gap-2 text-xs">
              <span class="inline-flex items-center gap-2 font-semibold text-slate-800 truncate">
                <span :class="['h-2.5 w-2.5 shrink-0 rounded-full', item.colorMeta.dot]"></span>
                <span class="truncate">{{ item.name }}</span>
              </span>
              <span class="shrink-0 text-[11px] font-bold text-slate-600 tabular-nums">
                {{ item.count }} أسرة ({{ item.pct }}%)
              </span>
            </div>
            <div class="h-2 w-full rounded-full bg-slate-100 overflow-hidden">
              <div
                :class="['h-full rounded-full transition-all duration-500', item.colorMeta.dot]"
                :style="{ width: `${Math.min(100, Math.max(0, item.pct))}%` }"
              ></div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <DeliverBasketModal
      :open="deliverModalOpen"
      :family="deliveringFamily"
      @close="deliverModalOpen = false"
    />
  </section>
</template>
