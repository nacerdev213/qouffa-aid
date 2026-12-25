<script setup>
import { ref, computed, nextTick, onMounted } from 'vue'
import { Printer, FileSpreadsheet, AlertTriangle, BarChart3 } from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { calculatePriorityScore, getPriorityTier } from '../utils/scoring'
import DistributionRegisterPrint from '../components/print/DistributionRegisterPrint.vue'
import SummaryReportPrint from '../components/print/SummaryReportPrint.vue'

const familiesStore = useFamiliesStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()

const activePrintMode = ref('register_all') // register_all | register_priority | summary
const logoDataUri = ref('')

const allFamiliesSorted = computed(() => {
  return [...familiesStore.families].sort((a, b) => a.serial - b.serial)
})

const topPriorityFamilies = computed(() => {
  return familiesStore.families
    .filter((f) => {
      const code = getPriorityTier(calculatePriorityScore(f, socialCasesStore.cases)).code
      return code === 'critical' || code === 'high'
    })
    .sort((a, b) => {
      const diff =
        calculatePriorityScore(b, socialCasesStore.cases) -
        calculatePriorityScore(a, socialCasesStore.cases)
      return diff !== 0 ? diff : a.serial - b.serial
    })
})

const summaryStats = computed(() => {
  const total = familiesStore.families.length
  const members = familiesStore.families.reduce((s, f) => s + (Number(f.members_count) || 0), 0)
  const delivered = familiesStore.families.filter((f) => f.distribution_status === 'delivered').length
  return { total, members, delivered, pending: total - delivered }
})

async function ensureLogo() {
  const filename = settingsStore.settings.logo_filename
  if (filename) {
    logoDataUri.value = (await familiesStore.loadAvatar(filename)) || ''
  } else {
    logoDataUri.value = ''
  }
}

async function triggerPrint(mode) {
  activePrintMode.value = mode
  await ensureLogo()
  await nextTick()
  window.print()
}

onMounted(() => {
  ensureLogo()
})
</script>

<template>
  <div>
    <!-- On-screen UI -->
    <section class="no-print space-y-5">
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-wrap items-center justify-between gap-4">
        <div class="flex items-center gap-3">
          <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
            <Printer class="w-5 h-5" />
          </div>
          <div>
            <h2 class="text-sm sm:text-base font-bold text-slate-900">الطباعة الرسمية والتقارير (A4)</h2>
            <p class="text-xs text-slate-500">
              نماذج RTL مقتصدة للحبر بهوية الجمعية الرسمية لـ
              <strong class="text-slate-800">{{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}</strong>.
            </p>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-3 text-xs">
          <span class="rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 font-semibold text-slate-700">
            الأسر: <strong class="text-slate-900">{{ summaryStats.total }}</strong>
          </span>
          <span class="rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 font-semibold text-slate-700">
            الأفراد: <strong class="text-slate-900">{{ summaryStats.members }}</strong>
          </span>
          <span class="rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-1.5 font-semibold text-emerald-800">
            مُسلَّم: <strong>{{ summaryStats.delivered }}</strong>
          </span>
        </div>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
        <!-- Full Distribution Register -->
        <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-4">
          <div class="space-y-2">
            <div class="flex h-10 w-10 items-center justify-center rounded-lg bg-slate-100 text-slate-700 border border-slate-200">
              <FileSpreadsheet class="w-5 h-5" />
            </div>
            <h3 class="text-sm font-bold text-slate-900">المحضر الشامل للتسليم</h3>
            <p class="text-xs text-slate-500 leading-relaxed">
              جدول جماعي لجميع أسر الموسم ({{ allFamiliesSorted.length }} أسرة) مرتبة حسب رقم الملف مع عمود واسع للتوقيع / البصمة.
            </p>
          </div>
          <button
            type="button"
            @click="triggerPrint('register_all')"
            class="w-full inline-flex items-center justify-center gap-2 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
          >
            <Printer class="w-4 h-4" />
            <span>طباعة المحضر الشامل</span>
          </button>
        </div>

        <!-- Top Priority Register -->
        <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-4">
          <div class="space-y-2">
            <div class="flex h-10 w-10 items-center justify-center rounded-lg bg-rose-50 text-rose-700 border border-rose-200">
              <AlertTriangle class="w-5 h-5" />
            </div>
            <h3 class="text-sm font-bold text-slate-900">قائمة الأولوية القصوى</h3>
            <p class="text-xs text-slate-500 leading-relaxed">
              محضر تسليم للأسر ذات الأولوية الحرجة والعالية ({{ topPriorityFamilies.length }} أسرة) مرتبة تنازلياً حسب النقاط.
            </p>
          </div>
          <button
            type="button"
            @click="triggerPrint('register_priority')"
            class="w-full inline-flex items-center justify-center gap-2 rounded-lg bg-rose-700 hover:bg-rose-800 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
          >
            <Printer class="w-4 h-4" />
            <span>طباعة قائمة الأولوية</span>
          </button>
        </div>

        <!-- Final Summary Report -->
        <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-4">
          <div class="space-y-2">
            <div class="flex h-10 w-10 items-center justify-center rounded-lg bg-emerald-50 text-emerald-700 border border-emerald-200">
              <BarChart3 class="w-5 h-5" />
            </div>
            <h3 class="text-sm font-bold text-slate-900">التقرير الإحصائي الختامي</h3>
            <p class="text-xs text-slate-500 leading-relaxed">
              تقرير رسمي ممهور بهوية الجمعية يلخص الأسر والأفراد وحالات التسليم وفئات الأولوية وتوزيع الأحياء.
            </p>
          </div>
          <button
            type="button"
            @click="triggerPrint('summary')"
            class="w-full inline-flex items-center justify-center gap-2 rounded-lg bg-slate-800 hover:bg-slate-900 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
          >
            <Printer class="w-4 h-4" />
            <span>طباعة التقرير الختامي</span>
          </button>
        </div>
      </div>

      <div class="rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-xs text-slate-600">
        تلميح: جميع النماذج مصممة لورق <strong>A4</strong> بهوامش <strong>12mm</strong> وخلفية بيضاء لتوفير الحبر.
        لطباعة استمارة فردية أو قائمة مصفّاة، انتقل إلى صفحة <strong>سجل الأسر</strong>.
      </div>
    </section>

    <!-- Print-only Area -->
    <div id="print-area" class="print-only">
      <DistributionRegisterPrint
        v-if="activePrintMode === 'register_all'"
        :families="allFamiliesSorted"
        title="محضر تسليم قفة رمضان — السجل الشامل"
        :subtitle="`جميع الأسر المسجلة (${allFamiliesSorted.length} أسرة) مرتبة حسب رقم الملف`"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :logo-data-uri="logoDataUri"
      />

      <DistributionRegisterPrint
        v-else-if="activePrintMode === 'register_priority'"
        :families="topPriorityFamilies"
        title="محضر تسليم قفة رمضان — قائمة الأولوية القصوى"
        :subtitle="`الأسر ذات الأولوية الحرجة والعالية (فئة أ + ب: ${topPriorityFamilies.length} أسرة)`"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :logo-data-uri="logoDataUri"
      />

      <SummaryReportPrint
        v-else
        :families="allFamiliesSorted"
        :settings="settingsStore.settings"
        :season-name="seasonsStore.activeSeason?.name || ''"
        :social-cases="socialCasesStore.cases"
        :logo-data-uri="logoDataUri"
      />
    </div>
  </div>
</template>
