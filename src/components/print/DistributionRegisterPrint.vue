<script setup>
import { computed } from 'vue'
import { calculatePriorityScore, getPriorityTier } from '../../utils/scoring'

const props = defineProps({
  families: {
    type: Array,
    default: () => [],
  },
  title: {
    type: String,
    default: 'محضر توزيع قفة رمضان',
  },
  subtitle: {
    type: String,
    default: '',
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
  basketTypes: {
    type: Array,
    default: () => [],
  },
  avatarCache: {
    type: Object,
    default: () => ({}),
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

const totalMembers = computed(() => {
  return props.families.reduce((sum, f) => sum + (Number(f.members_count) || 0), 0)
})

const casesById = computed(() => {
  const map = new Map()
  for (const c of props.socialCases || []) {
    if (c && c.id != null) map.set(c.id, c)
  }
  return map
})

function getScore(fam) {
  return calculatePriorityScore(fam, props.socialCases)
}

function getTierShort(fam) {
  const tier = getPriorityTier(getScore(fam), props.priorityTiers)
  const raw = String(tier.name || tier.label || '').trim()
  if (!raw) return '—'
  // Shorten e.g. "أولوية حرجة (فئة أ)" -> "فئة أ" or keep concise label
  const parenMatch = raw.match(/\(([^)]+)\)/)
  if (parenMatch && parenMatch[1]) return parenMatch[1].trim()
  return raw.replace(/^أولوية\s+/, '').trim()
}

function getFamilyCases(fam) {
  if (!Array.isArray(fam.case_ids) || fam.case_ids.length === 0) return []
  return fam.case_ids.map((id) => casesById.value.get(id)).filter(Boolean)
}

function getBasketTypeName(fam) {
  const count = Number(fam.members_count) || 0
  const list = Array.isArray(props.basketTypes) ? props.basketTypes : []
  const matched = list.find(
    (bt) => count >= Number(bt.min_members) && count <= Number(bt.max_members)
  )
  return matched ? matched.name : '—'
}

function getAvatarSrc(fam) {
  if (!fam?.avatar_filename) return ''
  return props.avatarCache?.[fam.avatar_filename] || ''
}
</script>

<template>
  <div dir="rtl" class="bg-white text-slate-900 font-sans text-[10.5px] leading-snug box-border" style="padding: 12mm 14mm;">
    <!-- Official 3-Column Header -->
    <header class="grid grid-cols-12 items-center gap-3 border-b-2 border-[#334155] pb-2.5 mb-3">
      <!-- Right: Association Identity -->
      <div class="col-span-5 flex items-center gap-2.5 text-right">
        <div
          v-if="logoDataUri"
          class="h-14 w-14 border border-[#334155] rounded overflow-hidden flex items-center justify-center shrink-0 bg-white"
        >
          <img :src="logoDataUri" alt="شعار الجمعية" class="h-full w-full object-contain" />
        </div>
        <div v-if="headerLines.length > 0" class="min-w-0 text-center text-[10.5px] leading-[1.45] text-slate-900">
          <p
            v-for="(line, lineIdx) in headerLines"
            :key="lineIdx"
            :style="lineIdx === 0 ? 'font-weight: 700; text-decoration: underline;' : ''"
          >
            {{ line }}
          </p>
        </div>
        <div v-else class="min-w-0">
          <h1 class="text-[13px] font-extrabold text-slate-900 leading-tight">
            {{ settings.org_name || 'الجمعية الخيرية' }}
          </h1>
          <p v-if="settings.wilaya" class="text-[10px] text-slate-700">
            الولاية: <strong>{{ settings.wilaya }}</strong>
          </p>
          <p v-if="settings.license_number" class="text-[10px] text-slate-700">
            رقم الاعتماد: <strong>{{ settings.license_number }}</strong>
          </p>
          <p v-if="settings.phone" class="text-[10px] text-slate-700">
            الهاتف: <span dir="ltr" class="font-mono">{{ settings.phone }}</span>
          </p>
        </div>
      </div>

      <!-- Center: Register Title & Season -->
      <div class="col-span-4 text-center border border-[#334155] bg-[#f1f5f9] px-2 py-2 rounded-sm">
        <h2 class="text-[13px] font-extrabold text-slate-900 leading-tight">{{ title }}</h2>
        <p class="text-[10.5px] font-bold text-slate-700 mt-0.5">
          {{ seasonName || 'الموسم النشط' }}
        </p>
        <p v-if="subtitle" class="text-[9.5px] text-slate-600 mt-0.5 leading-tight">{{ subtitle }}</p>
      </div>

      <!-- Left: Date & Totals -->
      <div class="col-span-3 text-left text-[10px] space-y-1">
        <p>تاريخ الطباعة: <strong>{{ todayFormatted }}</strong></p>
        <p>
          إجمالي الأسر: <strong class="text-[11px]">{{ families.length }}</strong> أسرة
        </p>
        <p>
          إجمالي الأفراد: <strong class="text-[11px]">{{ totalMembers }}</strong> فرداً
        </p>
      </div>
    </header>

    <!-- Distribution Table -->
    <table class="w-full border-collapse text-[10px]">
      <thead>
        <tr class="bg-[#f1f5f9] text-slate-900">
          <th class="border border-[#334155] px-1.5 py-2 w-10 text-center">الرقم</th>
          <th class="border border-[#334155] px-2 py-2 text-right">اسم ولقب رب الأسرة</th>
          <th class="border border-[#334155] px-1.5 py-2 w-24 text-center">الهاتف</th>
          <th class="border border-[#334155] px-1.5 py-2 w-24 text-right">الحي</th>
          <th class="border border-[#334155] px-1.5 py-2 w-28 text-right">الحالة الاجتماعية</th>
          <th class="border border-[#334155] px-1.5 py-2 w-20 text-center">الأولوية</th>
          <th class="border border-[#334155] px-1 py-2 w-10 text-center">الأفراد</th>
          <th class="border border-[#334155] px-1.5 py-2 w-24 text-center">نوع القفة المستحقة</th>
          <th class="border border-[#334155] px-2 py-2 w-44 text-center">الإمضاء / البصمة</th>
        </tr>
      </thead>
      <tbody>
        <tr v-if="families.length === 0">
          <td colspan="9" class="border border-[#334155] px-3 py-6 text-center text-slate-600">
            لا توجد أسر مدرجة في هذا المحضر.
          </td>
        </tr>
        <tr v-for="fam in families" :key="fam.id">
          <td class="border border-[#334155] px-1.5 py-2 text-center font-extrabold text-[10.5px]">
            {{ fam.serial }}
          </td>
          <td class="border border-[#334155] px-2 py-1.5">
            <div class="flex items-center gap-1.5">
              <img
                v-if="getAvatarSrc(fam)"
                :src="getAvatarSrc(fam)"
                :alt="fam.full_name"
                class="h-7 w-7 rounded-full object-cover border border-[#334155] shrink-0"
              />
              <span class="font-bold text-slate-900 leading-tight">{{ fam.full_name }}</span>
            </div>
          </td>
          <td class="border border-[#334155] px-1.5 py-2 text-center font-mono text-[9.5px] whitespace-nowrap" dir="ltr">
            {{ fam.phone || '—' }}
          </td>
          <td class="border border-[#334155] px-1.5 py-2 text-slate-800">
            {{ fam.neighborhood || '—' }}
          </td>
          <td class="border border-[#334155] px-1.5 py-1.5">
            <div v-if="getFamilyCases(fam).length > 0" class="flex flex-wrap gap-1">
              <span
                v-for="c in getFamilyCases(fam)"
                :key="c.id"
                class="inline-block border border-[#64748b] bg-[#f8fafc] rounded px-1.5 py-0.5 text-[8.5px] font-semibold text-slate-800 leading-none"
              >
                {{ c.name }}
              </span>
            </div>
            <span v-else class="text-[9.5px] text-slate-400">—</span>
          </td>
          <td class="border border-[#334155] px-1.5 py-1.5 text-center whitespace-nowrap">
            <div class="font-bold text-slate-900 leading-tight">{{ getTierShort(fam) }}</div>
            <div class="text-[9px] text-slate-700 font-semibold">{{ getScore(fam) }} ن</div>
          </td>
          <td class="border border-[#334155] px-1 py-2 text-center font-bold text-[10.5px]">
            {{ fam.members_count }}
          </td>
          <td class="border border-[#334155] px-1.5 py-2 text-center font-semibold text-slate-800">
            {{ getBasketTypeName(fam) }}
          </td>
          <td class="border border-[#334155] px-2 py-2 h-11">
            <!-- Wide empty signature / fingerprint column -->
          </td>
        </tr>
      </tbody>
    </table>

    <!-- Bottom Official Signatures & Stamp -->
    <footer
      class="grid grid-cols-2 gap-8 mt-5 pt-1 text-center text-[11px]"
      style="break-inside: avoid; page-break-inside: avoid;"
    >
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">مسؤول لجنة التوزيع</p>
        <p class="text-[9.5px] text-slate-600">الاسم، الصفة والتوقيع</p>
      </div>
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">رئيس الجمعية والختم</p>
        <p class="text-[9.5px] text-slate-600">الختم والتوقيع الرسمي</p>
      </div>
    </footer>
  </div>
</template>
