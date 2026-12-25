<script setup>
import { computed } from 'vue'
import {
  calculatePriorityScore,
  getPriorityTier,
  getMembersBonus,
  getIncomeBonus,
} from '../../utils/scoring'

const props = defineProps({
  family: {
    type: Object,
    default: null,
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
  avatarDataUri: {
    type: String,
    default: '',
  },
  logoDataUri: {
    type: String,
    default: '',
  },
})

const STATUS_LABELS = {
  pending: 'قيد الانتظار',
  delivered: 'تم التسليم',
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

const score = computed(() => {
  if (!props.family) return 0
  return calculatePriorityScore(props.family, props.socialCases)
})

const tier = computed(() => getPriorityTier(score.value))

const attachedCases = computed(() => {
  if (!props.family || !Array.isArray(props.family.case_ids)) return []
  const map = new Map(props.socialCases.map((c) => [c.id, c]))
  return props.family.case_ids.map((id) => map.get(id)).filter(Boolean)
})

const membersBonus = computed(() => getMembersBonus(props.family?.members_count))
const incomeBonus = computed(() => getIncomeBonus(props.family?.monthly_income))
const statusLabel = computed(() => STATUS_LABELS[props.family?.distribution_status] || 'قيد الانتظار')
</script>

<template>
  <div v-if="family" dir="rtl" class="bg-white text-slate-900 font-sans text-[12px] leading-relaxed">
    <!-- Association Header -->
    <header class="flex items-start justify-between gap-4 border-b-2 border-[#334155] pb-3 mb-4">
      <div class="flex items-center gap-3">
        <div
          v-if="logoDataUri"
          class="h-16 w-16 border border-[#334155] rounded-md overflow-hidden flex items-center justify-center shrink-0 bg-white"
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
            العنوان: {{ settings.address }}
          </p>
        </div>
      </div>

      <div class="text-left text-[11px] space-y-0.5 shrink-0">
        <p class="font-bold text-slate-900">الموسم: {{ seasonName || '—' }}</p>
        <p>تاريخ الطباعة: {{ todayFormatted }}</p>
        <p class="mt-1 inline-block border border-[#334155] bg-[#f1f5f9] px-2 py-0.5 font-extrabold">
          ملف رقم: #{{ family.serial }}
        </p>
      </div>
    </header>

    <!-- Document Title -->
    <div class="text-center border border-[#334155] bg-[#f1f5f9] py-2 mb-4">
      <h2 class="text-sm font-extrabold text-slate-900">استمارة معلومات مستفيد (قفة رمضان)</h2>
    </div>

    <!-- Personal Info + Avatar -->
    <section class="flex items-start gap-4 mb-4">
      <table class="flex-1 border-collapse text-[12px]">
        <tbody>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-36">
              الاسم واللقب
            </th>
            <td class="border border-[#334155] px-3 py-2 font-bold text-slate-900">
              {{ family.full_name }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              رقم بطاقة التعريف
            </th>
            <td class="border border-[#334155] px-3 py-2 font-mono" dir="ltr">
              {{ family.nid || '—' }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              رقم الهاتف
            </th>
            <td class="border border-[#334155] px-3 py-2 font-mono" dir="ltr">
              {{ family.phone || '—' }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              الحي / المنطقة
            </th>
            <td class="border border-[#334155] px-3 py-2">
              {{ family.neighborhood || 'غير محدد' }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              عدد أفراد الأسرة
            </th>
            <td class="border border-[#334155] px-3 py-2 font-bold">
              {{ family.members_count }} فرد
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              الدخل الشهري المصرح
            </th>
            <td class="border border-[#334155] px-3 py-2">
              {{ Number(family.monthly_income || 0).toLocaleString('ar-DZ') }} دج
            </td>
          </tr>
        </tbody>
      </table>

      <div
        class="w-28 h-32 border border-[#334155] shrink-0 flex flex-col items-center justify-center bg-white overflow-hidden"
      >
        <img
          v-if="avatarDataUri"
          :src="avatarDataUri"
          :alt="family.full_name"
          class="w-full h-full object-cover"
        />
        <span v-else class="text-[10px] text-slate-500 text-center px-2">
          بدون صورة شخصية
        </span>
      </div>
    </section>

    <!-- Social Cases & Priority Score -->
    <section class="mb-4">
      <h3 class="text-[12px] font-extrabold border border-b-0 border-[#334155] bg-[#f1f5f9] px-3 py-1.5">
        الحالات الاجتماعية وتقييم الأولوية
      </h3>
      <table class="w-full border-collapse text-[12px]">
        <tbody>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-40">
              الحالات المسجلة
            </th>
            <td class="border border-[#334155] px-3 py-2" colspan="3">
              <span v-if="attachedCases.length === 0">لا توجد حالات اجتماعية خاصة محددة</span>
              <span v-else>
                {{ attachedCases.map((c) => `${c.name} (${c.points} ن)`).join(' • ') }}
              </span>
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-40">
              علاوة عدد الأفراد
            </th>
            <td class="border border-[#334155] px-3 py-2 text-center font-bold">
              +{{ membersBonus }} نقطة
            </td>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-40">
              علاوة الدخل الشهري
            </th>
            <td class="border border-[#334155] px-3 py-2 text-center font-bold">
              +{{ incomeBonus }} نقطة
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              مجموع نقاط الأولوية
            </th>
            <td class="border border-[#334155] px-3 py-2 text-center text-sm font-extrabold">
              {{ score }} نقطة
            </td>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              فئة الأولوية
            </th>
            <td class="border border-[#334155] px-3 py-2 text-center font-extrabold">
              {{ tier.label }}
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <!-- Distribution Status -->
    <section class="mb-4">
      <h3 class="text-[12px] font-extrabold border border-b-0 border-[#334155] bg-[#f1f5f9] px-3 py-1.5">
        حالة التوزيع والملاحظات
      </h3>
      <table class="w-full border-collapse text-[12px]">
        <tbody>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-40">
              حالة التسليم
            </th>
            <td class="border border-[#334155] px-3 py-2 font-bold">
              {{ statusLabel }}
            </td>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold w-40">
              تاريخ التسليم
            </th>
            <td class="border border-[#334155] px-3 py-2" dir="ltr">
              {{ family.delivered_at || '—' }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              المستلم الفعلي
            </th>
            <td class="border border-[#334155] px-3 py-2" colspan="3">
              {{ family.delivered_to || '—' }}
            </td>
          </tr>
          <tr>
            <th class="border border-[#334155] bg-[#f1f5f9] px-3 py-2 text-right font-bold">
              ملاحظات اللجنة
            </th>
            <td class="border border-[#334155] px-3 py-2 min-h-[42px]" colspan="3">
              {{ family.notes || 'لا توجد ملاحظات إضافية.' }}
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <!-- Declaration & Signatures -->
    <section class="border border-[#334155] p-3 mb-6 text-[11px]">
      <p class="font-bold mb-1">تصريح بالاستلام:</p>
      <p>
        أقرّ أنا الممضي أدناه باستلام قفة رمضان الخاصة بموسم <strong>{{ seasonName || 'الحالي' }}</strong> كاملةً
        ودون أي مقابل مادي، والله على ما أقول شهيد.
      </p>
    </section>

    <footer class="grid grid-cols-3 gap-4 mt-8 text-center text-[11px]">
      <div class="border border-[#334155] p-3 h-28 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">توقيع / بصمة المستفيد</p>
        <p class="text-[10px] text-slate-500">التاريخ: .... / .... / 20....</p>
      </div>
      <div class="border border-[#334155] p-3 h-28 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">مسؤول لجنة التوزيع</p>
        <p class="text-[10px] text-slate-500">الاسم والتوقيع</p>
      </div>
      <div class="border border-[#334155] p-3 h-28 flex flex-col justify-between">
        <p class="font-bold border-b border-[#334155] pb-1">رئيس الجمعية والختم</p>
        <p class="text-[10px] text-slate-500">الختم والتوقيع الرسمي</p>
      </div>
    </footer>
  </div>
</template>
