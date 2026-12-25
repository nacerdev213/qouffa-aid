<script setup>
import { computed } from 'vue'
import {
  calculatePriorityScore,
  getPriorityTier,
  PRIORITY_TIERS,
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
  logoDataUri: {
    type: String,
    default: '',
  },
})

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
  const counts = { critical: 0, high: 0, medium: 0, normal: 0 }
  const delivered = { critical: 0, high: 0, medium: 0, normal: 0 }
  for (const f of props.families) {
    const code = getPriorityTier(calculatePriorityScore(f, props.socialCases)).code
    counts[code] = (counts[code] || 0) + 1
    if (f.distribution_status === 'delivered') {
      delivered[code] = (delivered[code] || 0) + 1
    }
  }
  const total = props.families.length
  return PRIORITY_TIERS.map((t) => ({
    code: t.code,
    label: t.label,
    count: counts[t.code] || 0,
    delivered: delivered[t.code] || 0,
    pct: total > 0 ? (((counts[t.code] || 0) / total) * 100).toFixed(1) : '0.0',
  }))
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
  <div dir="rtl" class="bg-white text-slate-900 font-sans text-[12px] leading-snug">
    <!-- Association Header -->
    <header class="flex items-start justify-between gap-4 border-b-2 border-[#334155] pb-3 mb-4">
      <div class="flex items-center gap-3">
        <div
          v-if="logoDataUri"
          class="h-16 w-16 border border-[#334155] rounded overflow-hidden flex items-center justify-center shrink-0 bg-white"
        >
          <img :src="logoDataUri" alt="شعار الجمعية" class="h-full w-full object-contain" />
        </div>
        <div>
          <h1 class="text-base font-extrabold text-slate-900">
            {{ settings.org_name || 'الجمعية الخيرية' }}
          </h1>
          <p v-if="settings.license_number" class="text-[11px] text-slate-700">
            رقم الاعتماد: <strong>{{ settings.license_number }}</strong>
          </p>
          <p class="text-[11px] text-slate-700">
            <span v-if="settings.wilaya">الولاية: {{ settings.wilaya }}</span>
            <span v-if="settings.wilaya && settings.phone"> | </span>
            <span v-if="settings.phone" dir="ltr">الهاتف: {{ settings.phone }}</span>
          </p>
          <p v-if="settings.address" class="text-[11px] text-slate-700">
            {{ settings.address }}
          </p>
        </div>
      </div>

      <div class="text-left text-[11px] space-y-0.5 shrink-0">
        <p class="font-bold text-slate-900">الموسم: {{ seasonName || '—' }}</p>
        <p>تاريخ الطباعة: {{ todayFormatted }}</p>
      </div>
    </header>

    <!-- Title -->
    <div class="text-center border border-[#334155] bg-[#f1f5f9] py-2 mb-4">
      <h2 class="text-sm font-extrabold text-slate-900">التقرير الإحصائي الختامي لتوزيع قفة رمضان</h2>
    </div>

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
