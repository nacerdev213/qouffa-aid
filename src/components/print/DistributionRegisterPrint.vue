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
    default: 'محضر تسليم قفة رمضان',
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
  logoDataUri: {
    type: String,
    default: '',
  },
})

const STATUS_LABELS = {
  pending: 'انتظار',
  delivered: 'مُسلَّم',
  postponed: 'مؤجل',
  rejected: 'مرفوض',
}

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

function getScore(fam) {
  return calculatePriorityScore(fam, props.socialCases)
}

function getTierShort(fam) {
  const code = getPriorityTier(getScore(fam)).code
  if (code === 'critical') return 'أ'
  if (code === 'high') return 'ب'
  if (code === 'medium') return 'ج'
  return 'د'
}

function getStatusLabel(status) {
  return STATUS_LABELS[status] || 'انتظار'
}
</script>

<template>
  <div dir="rtl" class="bg-white text-slate-900 font-sans text-[11px] leading-snug">
    <!-- Association Header -->
    <header class="flex items-start justify-between gap-4 border-b-2 border-[#334155] pb-2.5 mb-3">
      <div class="flex items-center gap-3">
        <div
          v-if="logoDataUri"
          class="h-14 w-14 border border-[#334155] rounded overflow-hidden flex items-center justify-center shrink-0 bg-white"
        >
          <img :src="logoDataUri" alt="شعار الجمعية" class="h-full w-full object-contain" />
        </div>
        <div>
          <h1 class="text-sm font-extrabold text-slate-900">
            {{ settings.org_name || 'الجمعية الخيرية' }}
          </h1>
          <p v-if="settings.license_number" class="text-[10px] text-slate-700">
            رقم الاعتماد: <strong>{{ settings.license_number }}</strong>
          </p>
          <p class="text-[10px] text-slate-700">
            <span v-if="settings.wilaya">الولاية: {{ settings.wilaya }}</span>
            <span v-if="settings.wilaya && settings.phone"> | </span>
            <span v-if="settings.phone" dir="ltr">الهاتف: {{ settings.phone }}</span>
          </p>
          <p v-if="settings.address" class="text-[10px] text-slate-700">
            {{ settings.address }}
          </p>
        </div>
      </div>

      <div class="text-left text-[10px] space-y-0.5 shrink-0">
        <p class="font-bold text-slate-900">الموسم: {{ seasonName || '—' }}</p>
        <p>تاريخ الطباعة: {{ todayFormatted }}</p>
        <p>عدد الأسر: <strong>{{ families.length }}</strong> | الأفراد: <strong>{{ totalMembers }}</strong></p>
      </div>
    </header>

    <!-- Register Title -->
    <div class="text-center border border-[#334155] bg-[#f1f5f9] py-1.5 mb-3">
      <h2 class="text-sm font-extrabold text-slate-900">{{ title }}</h2>
      <p v-if="subtitle" class="text-[10px] text-slate-700 mt-0.5">{{ subtitle }}</p>
    </div>

    <!-- Distribution Table -->
    <table class="w-full border-collapse text-[10.5px]">
      <thead>
        <tr class="bg-[#f1f5f9] text-slate-900">
          <th class="border border-[#334155] px-1.5 py-1.5 w-10 text-center">رقم</th>
          <th class="border border-[#334155] px-2 py-1.5 text-right">اسم رب الأسرة</th>
          <th class="border border-[#334155] px-1.5 py-1.5 w-24 text-center">الهاتف</th>
          <th class="border border-[#334155] px-1.5 py-1.5 w-24 text-right">الحي</th>
          <th class="border border-[#334155] px-1 py-1.5 w-10 text-center">أفراد</th>
          <th class="border border-[#334155] px-1.5 py-1.5 w-16 text-center">الأولوية</th>
          <th class="border border-[#334155] px-1.5 py-1.5 w-14 text-center">الحالة</th>
          <th class="border border-[#334155] px-2 py-1.5 w-36 text-center">التوقيع / البصمة</th>
        </tr>
      </thead>
      <tbody>
        <tr v-if="families.length === 0">
          <td colspan="8" class="border border-[#334155] px-3 py-6 text-center text-slate-600">
            لا توجد أسر مدرجة في هذا المحضر.
          </td>
        </tr>
        <tr v-for="fam in families" :key="fam.id">
          <td class="border border-[#334155] px-1.5 py-2.5 text-center font-bold">
            {{ fam.serial }}
          </td>
          <td class="border border-[#334155] px-2 py-2.5 font-semibold">
            {{ fam.full_name }}
          </td>
          <td class="border border-[#334155] px-1.5 py-2.5 text-center font-mono text-[10px]" dir="ltr">
            {{ fam.phone || '—' }}
          </td>
          <td class="border border-[#334155] px-1.5 py-2.5">
            {{ fam.neighborhood || '—' }}
          </td>
          <td class="border border-[#334155] px-1 py-2.5 text-center font-bold">
            {{ fam.members_count }}
          </td>
          <td class="border border-[#334155] px-1.5 py-2.5 text-center whitespace-nowrap">
            {{ getScore(fam) }} ({{ getTierShort(fam) }})
          </td>
          <td class="border border-[#334155] px-1.5 py-2.5 text-center whitespace-nowrap">
            {{ getStatusLabel(fam.distribution_status) }}
          </td>
          <td class="border border-[#334155] px-2 py-2.5 h-10">
            <!-- Wide empty signature / fingerprint column -->
          </td>
        </tr>
      </tbody>
    </table>

    <!-- Bottom Official Signatures -->
    <footer class="grid grid-cols-2 gap-8 mt-6 pt-2 text-center text-[11px]" style="break-inside: avoid; page-break-inside: avoid;">
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">مسؤول لجنة التوزيع</p>
        <p class="text-[10px] text-slate-600">الاسم، الصفة والتوقيع</p>
      </div>
      <div class="border border-[#334155] p-3 h-24 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">رئيس الجمعية</p>
        <p class="text-[10px] text-slate-600">الختم والتوقيع الرسمي</p>
      </div>
    </footer>
  </div>
</template>
