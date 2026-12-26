<script setup>
import { computed } from 'vue'
import {
  calculatePriorityScore,
  getPriorityTier,
  DEFAULT_PRIORITY_TIERS,
  normalizeTier,
} from '../../utils/scoring'

const props = defineProps({
  families: {
    type: Array,
    default: () => [],
  },
  settings: {
    type: Object,
    required: true,
  },
  seasonName: {
    type: String,
    default: '',
  },
  socialCases: {
    type: Array,
    default: () => [],
  },
  priorityTiers: {
    type: Array,
    default: () => [],
  },
  logoDataUri: {
    type: String,
    default: '',
  },
})

const headerLines = computed(() =>
  String(props.settings?.header_lines || '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
)

const todayFormatted = computed(() => {
  return new Date().toLocaleDateString('ar-DZ', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  })
})

const stats = computed(() => {
  const total = props.families.length
  let members = 0
  let delivered = 0
  let pending = 0
  let postponed = 0
  let rejected = 0

  for (const f of props.families) {
    members += Number(f.members_count) || 0
    if (f.distribution_status === 'delivered') delivered++
    else if (f.distribution_status === 'postponed') postponed++
    else if (f.distribution_status === 'rejected') rejected++
    else pending++
  }

  const pct = (val) => (total > 0 ? ((val / total) * 100).toFixed(1) : '0.0')

  return {
    total,
    members,
    delivered,
    deliveredPct: pct(delivered),
    pending,
    pendingPct: pct(pending),
    postponed,
    postponedPct: pct(postponed),
    rejected,
    rejectedPct: pct(rejected),
  }
})

const tierBreakdown = computed(() => {
  const activeTiers = (
    Array.isArray(props.priorityTiers) && props.priorityTiers.length > 0
      ? props.priorityTiers
      : DEFAULT_PRIORITY_TIERS
  ).map(normalizeTier)

  const counts = new Map()
  const delivered = new Map()
  for (const t of activeTiers) {
    counts.set(t.id, 0)
    delivered.set(t.id, 0)
  }

  for (const f of props.families) {
    const tier = getPriorityTier(calculatePriorityScore(f, props.socialCases), activeTiers)
    counts.set(tier.id, (counts.get(tier.id) || 0) + 1)
    if (f.distribution_status === 'delivered') {
      delivered.set(tier.id, (delivered.get(tier.id) || 0) + 1)
    }
  }
  const total = props.families.length
  return activeTiers.map((t) => {
    const c = counts.get(t.id) || 0
    return {
      code: t.id,
      label: t.label,
      count: c,
      delivered: delivered.get(t.id) || 0,
      pct: total > 0 ? ((c / total) * 100).toFixed(1) : '0.0',
    }
  })
})

const neighborhoodBreakdown = computed(() => {
  const map = new Map()
  for (const f of props.families) {
    const hood = (f.neighborhood || 'غير محدد').trim() || 'غير محدد'
    if (!map.has(hood)) {
      map.set(hood, { name: hood, total: 0, delivered: 0, pending: 0, members: 0 })
    }
    const row = map.get(hood)
    row.total++
    row.members += Number(f.members_count) || 0
    if (f.distribution_status === 'delivered') row.delivered++
    else if (f.distribution_status === 'pending') row.pending++
  }
  return Array.from(map.values()).sort((a, b) => b.total - a.total)
})
</script>

<template>
  <div dir="rtl" class="bg-white text-slate-900 font-sans text-[12px] leading-snug box-border" style="padding: 12mm 14mm;">
    <!-- Official 3-Column Header -->
    <header class="grid grid-cols-12 items-center gap-3 border-b-2 border-[#334155] pb-3 mb-4">
      <div class="col-span-5 flex items-center gap-3 text-right">
        <div
          v-if="logoDataUri"
          class="h-14 w-14 border border-[#334155] rounded overflow-hidden flex items-center justify-center shrink-0 bg-white"
        >
          <img :src="logoDataUri" alt="شعار الجمعية" class="h-full w-full object-contain" />
        </div>
        <div v-if="headerLines.length > 0" class="min-w-0 text-center text-[11px] leading-[1.45] text-slate-900">
          <p
            v-for="(line, lineIdx) in headerLines"
            :key="lineIdx"
            :style="lineIdx === 0 ? 'font-weight: 700; text-decoration: underline;' : ''"
          >
            {{ line }}
          </p>
        </div>
        <div v-else class="min-w-0">
          <h1 class="text-sm font-extrabold text-slate-900">
            {{ settings.org_name || 'الجمعية الخيرية' }}
          </h1>
          <p v-if="settings.wilaya" class="text-[10.5px] text-slate-700">
            الولاية: <strong>{{ settings.wilaya }}</strong>
          </p>
          <p v-if="settings.license_number" class="text-[10.5px] text-slate-700">
            رقم الاعتماد: <strong>{{ settings.license_number }}</strong>
          </p>
          <p v-if="settings.phone" class="text-[10.5px] text-slate-700">
            الهاتف: <span dir="ltr" class="font-mono">{{ settings.phone }}</span>
          </p>
        </div>
      </div>

      <div class="col-span-4 text-center border border-[#334155] bg-[#f1f5f9] px-2 py-2 rounded-sm">
        <h2 class="text-[13px] font-extrabold text-slate-900 leading-tight">
          التقرير الإحصائي الختامي
        </h2>
        <p class="text-[10.5px] font-bold text-slate-700 mt-0.5">
          {{ seasonName || 'الموسم النشط' }}
        </p>
      </div>

      <div class="col-span-3 text-left text-[10.5px] space-y-1">
        <p>تاريخ الطباعة: <strong>{{ todayFormatted }}</strong></p>
        <p>إجمالي الأسر: <strong>{{ stats.total }}</strong> أسرة</p>
        <p>إجمالي الأفراد: <strong>{{ stats.members }}</strong> فرداً</p>
      </div>
    </header>

    <!-- Overall Summary KPIs -->
    <section class="mb-4">
      <h3 class="text-[12px] font-extrabold border border-b-0 border-[#334155] bg-[#f1f5f9] px-3 py-1.5">
        1. الملخص العام للتوزيع
      </h3>
      <table class="w-full border-collapse text-center text-[11.5px]">
        <thead>
          <tr class="bg-[#f1f5f9]">
            <th class="border border-[#334155] px-2 py-1.5">إجمالي الأسر</th>
            <th class="border border-[#334155] px-2 py-1.5">إجمالي الأفراد</th>
            <th class="border border-[#334155] px-2 py-1.5">الموزّع (تم التسليم)</th>
            <th class="border border-[#334155] px-2 py-1.5">المتبقي (انتظار)</th>
            <th class="border border-[#334155] px-2 py-1.5">المؤجل</th>
            <th class="border border-[#334155] px-2 py-1.5">المرفوض</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="border border-[#334155] px-2 py-2.5 font-extrabold text-sm">{{ stats.total }}</td>
            <td class="border border-[#334155] px-2 py-2.5 font-extrabold text-sm">{{ stats.members }}</td>
            <td class="border border-[#334155] px-2 py-2.5">
              <strong class="text-sm">{{ stats.delivered }}</strong>
              <span class="block text-[10px] text-slate-600">{{ stats.deliveredPct }}%</span>
            </td>
            <td class="border border-[#334155] px-2 py-2.5">
              <strong class="text-sm">{{ stats.pending }}</strong>
              <span class="block text-[10px] text-slate-600">{{ stats.pendingPct }}%</span>
            </td>
            <td class="border border-[#334155] px-2 py-2.5">
              <strong class="text-sm">{{ stats.postponed }}</strong>
              <span class="block text-[10px] text-slate-600">{{ stats.postponedPct }}%</span>
            </td>
            <td class="border border-[#334155] px-2 py-2.5">
              <strong class="text-sm">{{ stats.rejected }}</strong>
              <span class="block text-[10px] text-slate-600">{{ stats.rejectedPct }}%</span>
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <!-- Priority Tier Breakdown -->
    <section class="mb-4">
      <h3 class="text-[12px] font-extrabold border border-b-0 border-[#334155] bg-[#f1f5f9] px-3 py-1.5">
        2. توزيع الأسر حسب فئات الأولوية
      </h3>
      <table class="w-full border-collapse text-[11.5px]">
        <thead>
          <tr class="bg-[#f1f5f9]">
            <th class="border border-[#334155] px-3 py-1.5 text-right">فئة الأولوية</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-24">عدد الأسر</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-24">تم التسليم</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-24">النسبة المئوية</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="t in tierBreakdown" :key="t.code">
            <td class="border border-[#334155] px-3 py-1.5 font-semibold">{{ t.label }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center font-bold">{{ t.count }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center">{{ t.delivered }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center">{{ t.pct }}%</td>
          </tr>
        </tbody>
      </table>
    </section>

    <!-- Neighborhood Breakdown -->
    <section class="mb-6">
      <h3 class="text-[12px] font-extrabold border border-b-0 border-[#334155] bg-[#f1f5f9] px-3 py-1.5">
        3. توزيع الأسر حسب الأحياء
      </h3>
      <table class="w-full border-collapse text-[11.5px]">
        <thead>
          <tr class="bg-[#f1f5f9]">
            <th class="border border-[#334155] px-3 py-1.5 text-right">الحي / المنطقة</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-20">الأسر</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-20">الأفراد</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-20">تم التسليم</th>
            <th class="border border-[#334155] px-3 py-1.5 text-center w-20">انتظار</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="neighborhoodBreakdown.length === 0">
            <td colspan="5" class="border border-[#334155] px-3 py-4 text-center text-slate-600">
              لا توجد بيانات مسجلة.
            </td>
          </tr>
          <tr v-for="hood in neighborhoodBreakdown" :key="hood.name">
            <td class="border border-[#334155] px-3 py-1.5 font-semibold">{{ hood.name }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center font-bold">{{ hood.total }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center">{{ hood.members }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center">{{ hood.delivered }}</td>
            <td class="border border-[#334155] px-3 py-1.5 text-center">{{ hood.pending }}</td>
          </tr>
        </tbody>
      </table>
    </section>

    <!-- Footer Signatures -->
    <footer class="grid grid-cols-2 gap-8 mt-6 text-center text-[11px]" style="break-inside: avoid; page-break-inside: avoid;">
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">مسؤول لجنة التوزيع</p>
        <p class="text-[10px] text-slate-600">الاسم والتوقيع</p>
      </div>
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">رئيس الجمعية والختم</p>
        <p class="text-[10px] text-slate-600">الختم والتوقيع الرسمي</p>
      </div>
    </footer>
  </div>
</template>
