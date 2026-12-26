<script setup>
import { ref, computed, onMounted } from 'vue'
import Swal from 'sweetalert2'
import {
  CalendarRange,
  Plus,
  CheckCircle2,
  Trash2,
  ArrowLeftRight,
  Users,
  PackageCheck,
  X,
  CopyCheck,
} from 'lucide-vue-next'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useFamiliesStore } from '../stores/familiesStore'
import {
  BASKET_PERIOD_LABELS,
  getDefaultCyclesForPeriod,
  getBasketPeriodLabel,
} from '../stores/basketsStore'

const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()

const modalOpen = ref(false)
const creating = ref(false)
const formName = ref('')
const formYear = ref(new Date().getFullYear())
const formBasketPeriod = ref('monthly')
const formCyclesCount = ref(1)
const migrateFromActive = ref(true)

function selectBasketPeriod(period) {
  formBasketPeriod.value = period
  formCyclesCount.value = getDefaultCyclesForPeriod(period)
}

const activeSeasonName = computed(() => seasonsStore.activeSeason?.name || 'الموسم الحالي')
const canDelete = computed(() => seasonsStore.seasons.length > 1)

onMounted(() => {
  seasonsStore.fetchSeasons()
})

function calcPercent(season) {
  const total = Number(season.families_count) || 0
  if (total === 0) return 0
  const delivered = Number(season.delivered_count) || 0
  return Math.round((delivered / total) * 100)
}

function formatDate(dateStr) {
  if (!dateStr) return '—'
  const d = String(dateStr).slice(0, 10)
  return d || '—'
}

function openCreateModal() {
  const nextYear = (seasonsStore.activeSeason?.year || new Date().getFullYear()) + 1
  formYear.value = nextYear
  formName.value = `موسم ${nextYear}`
  formBasketPeriod.value = 'monthly'
  formCyclesCount.value = 1
  migrateFromActive.value = Boolean(seasonsStore.activeSeasonId)
  modalOpen.value = true
}

function closeCreateModal() {
  if (creating.value) return
  modalOpen.value = false
}

async function handleCreateSeason() {
  const name = formName.value.trim()
  const year = Number(formYear.value)

  if (!name) {
    Swal.fire({
      icon: 'warning',
      title: 'بيانات ناقصة',
      text: 'يرجى إدخال اسم الموسم.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  const cycles = Number(formCyclesCount.value)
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

  creating.value = true
  const migrateId =
    migrateFromActive.value && seasonsStore.activeSeasonId
      ? seasonsStore.activeSeasonId
      : null

  const res = await seasonsStore.createSeason(
    name,
    year,
    migrateId,
    formBasketPeriod.value,
    cycles
  )
  creating.value = false

  if (!res.ok) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر إنشاء الموسم',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
    return
  }

  modalOpen.value = false
  const newSeason = res.data
  await seasonsStore.setActiveSeason(newSeason.id)
  await familiesStore.fetchFamilies(newSeason.id)

  Swal.fire({
    icon: 'success',
    title: 'تم فتح الموسم الجديد بنجاح',
    text: migrateId
      ? `تم إنشاء "${newSeason.name}" وترحيل ${newSeason.families_count} أسرة مع تصفير حالة التسليم إلى قيد الانتظار.`
      : `تم إنشاء الموسم "${newSeason.name}" كسجل فارغ.`,
    confirmButtonText: 'حسناً',
    confirmButtonColor: '#047857',
  })
}

async function handleSwitchSeason(season) {
  if (season.id === seasonsStore.activeSeasonId) return
  const res = await seasonsStore.setActiveSeason(season.id)
  if (res.ok) {
    await familiesStore.fetchFamilies(season.id)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم التبديل إلى موسم ${season.name}`,
      showConfirmButton: false,
      timer: 2200,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التبديل',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

async function handleDeleteSeason(season) {
  if (!canDelete.value) {
    Swal.fire({
      icon: 'info',
      title: 'غير مسموح',
      text: 'لا يمكن حذف آخر موسم متبقي في المنظومة. يجب الاحتفاظ بموسم واحد على الأقل.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف الموسم',
    html: `هل أنت متأكد من حذف موسم <strong>${season.name}</strong>؟<br><span style="font-size:12px;color:#e11d48;">سيتم حذف جميع الأسر المسجلة في هذا الموسم (${season.families_count} أسرة) بشكل نهائي.</span>`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف الموسم',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await seasonsStore.deleteSeason(season.id)
  if (res.ok) {
    if (res.activeSeasonId) {
      await familiesStore.fetchFamilies(res.activeSeasonId)
    }
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف الموسم بنجاح',
      showConfirmButton: false,
      timer: 2200,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر حذف الموسم',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}
</script>

<template>
  <section class="space-y-4">
    <!-- Top Bar -->
    <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
      <div class="flex items-center gap-3">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
          <CalendarRange class="w-5 h-5" />
        </div>
        <div>
          <h2 class="text-sm font-bold text-slate-900">إدارة المواسم والترحيل</h2>
          <p class="text-xs text-slate-500">
            إجمالي المواسم المسجلة: <strong class="text-slate-800">{{ seasonsStore.seasons.length }}</strong>
            — الموسم النشط حالياً: <strong class="text-brand-700">{{ activeSeasonName }}</strong>
          </p>
        </div>
      </div>

      <button
        type="button"
        @click="openCreateModal"
        class="inline-flex items-center gap-2 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs sm:text-sm font-semibold text-white shadow-sm transition-colors"
      >
        <Plus class="w-4 h-4" />
        <span>فتح موسم جديد</span>
      </button>
    </div>

    <!-- Loading -->
    <div
      v-if="seasonsStore.loading"
      class="rounded-xl border border-slate-200 bg-white p-10 text-center text-xs font-semibold text-slate-500"
    >
      جارٍ تحميل المواسم...
    </div>

    <!-- Seasons Cards Grid -->
    <div v-else class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
      <article
        v-for="season in seasonsStore.seasons"
        :key="season.id"
        :class="[
          'rounded-xl border bg-white p-5 shadow-sm flex flex-col justify-between gap-4 transition-all',
          season.id === seasonsStore.activeSeasonId
            ? 'border-brand-500 ring-2 ring-brand-500/15'
            : 'border-slate-200 hover:border-slate-300',
        ]"
      >
        <div class="space-y-3">
          <div class="flex items-start justify-between gap-2">
            <div>
              <h3 class="text-base font-extrabold text-slate-900">{{ season.name }}</h3>
              <p class="text-xs text-slate-500 mt-0.5">
                السنة: <strong class="text-slate-700">{{ season.year }}</strong>
                <span class="mx-1.5 text-slate-300">•</span>
                تاريخ الإنشاء: <span dir="ltr">{{ formatDate(season.created_at) }}</span>
              </p>
              <p class="text-[11px] font-semibold text-gold-700 mt-1">
                قفة {{ getBasketPeriodLabel(season.basket_period) }}
                <span class="text-slate-300 mx-1">•</span>
                <span class="tabular-nums">{{ season.cycles_count || 1 }}</span>
                {{ Number(season.cycles_count || 1) === 1 ? 'دورة' : 'دورات' }}
              </p>
            </div>
            <span
              v-if="season.id === seasonsStore.activeSeasonId"
              class="inline-flex items-center gap-1 rounded-full bg-brand-50 border border-brand-200 px-2.5 py-0.5 text-[11px] font-bold text-brand-800 whitespace-nowrap"
            >
              <CheckCircle2 class="w-3.5 h-3.5" />
              نشط
            </span>
          </div>

          <!-- Stats -->
          <div class="grid grid-cols-2 gap-2.5">
            <div class="rounded-lg border border-slate-100 bg-slate-50 p-3">
              <div class="flex items-center gap-1.5 text-[11px] font-semibold text-slate-500">
                <Users class="w-3.5 h-3.5 text-slate-400" />
                <span>عدد الأسر</span>
              </div>
              <p class="text-lg font-extrabold text-slate-900 mt-1">{{ season.families_count }}</p>
            </div>
            <div class="rounded-lg border border-emerald-100 bg-emerald-50/60 p-3">
              <div class="flex items-center gap-1.5 text-[11px] font-semibold text-emerald-700">
                <PackageCheck class="w-3.5 h-3.5 text-emerald-600" />
                <span>تم التسليم</span>
              </div>
              <p class="text-lg font-extrabold text-emerald-800 mt-1">{{ season.delivered_count }}</p>
            </div>
          </div>

          <!-- Progress Bar -->
          <div class="space-y-1.5">
            <div class="flex items-center justify-between text-xs">
              <span class="font-semibold text-slate-600">نسبة الإنجاز</span>
              <span class="font-extrabold text-brand-700">{{ calcPercent(season) }}%</span>
            </div>
            <div class="h-2 w-full rounded-full bg-slate-100 overflow-hidden">
              <div
                class="h-full rounded-full bg-brand-600 transition-all duration-300"
                :style="{ width: `${calcPercent(season)}%` }"
              />
            </div>
          </div>
        </div>

        <!-- Card Actions -->
        <div class="flex items-center gap-2 pt-2 border-t border-slate-100">
          <button
            v-if="season.id !== seasonsStore.activeSeasonId"
            type="button"
            @click="handleSwitchSeason(season)"
            class="flex-1 inline-flex items-center justify-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3 py-2 text-xs font-semibold text-white transition-colors"
          >
            <ArrowLeftRight class="w-3.5 h-3.5" />
            <span>تبديل لهذا الموسم</span>
          </button>
          <div
            v-else
            class="flex-1 inline-flex items-center justify-center gap-1.5 rounded-lg bg-brand-50 border border-brand-200 px-3 py-2 text-xs font-bold text-brand-800"
          >
            <CheckCircle2 class="w-3.5 h-3.5" />
            <span>الموسم المفتوح حالياً</span>
          </div>

          <button
            type="button"
            @click="handleDeleteSeason(season)"
            :title="canDelete ? 'حذف الموسم' : 'لا يمكن حذف آخر موسم متبقي'"
            :class="[
              'inline-flex items-center justify-center gap-1 rounded-lg border px-3 py-2 text-xs font-semibold transition-colors',
              canDelete
                ? 'border-rose-200 text-rose-600 hover:bg-rose-50'
                : 'border-slate-200 text-slate-300 cursor-not-allowed',
            ]"
          >
            <Trash2 class="w-3.5 h-3.5" />
            <span>حذف</span>
          </button>
        </div>
      </article>
    </div>

    <!-- Create Season Modal -->
    <div
      v-if="modalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-[1px]"
      @click.self="closeCreateModal"
    >
      <div class="w-full max-w-md rounded-2xl bg-white shadow-xl border border-slate-200 overflow-hidden">
        <div class="flex items-center justify-between px-5 py-4 border-b border-slate-100 bg-slate-50">
          <div class="flex items-center gap-2">
            <CalendarRange class="w-5 h-5 text-brand-700" />
            <h3 class="text-sm font-bold text-slate-900">فتح موسم جديد</h3>
          </div>
          <button
            type="button"
            @click="closeCreateModal"
            class="rounded-lg p-1 text-slate-400 hover:bg-slate-200 hover:text-slate-700"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <form @submit.prevent="handleCreateSeason" class="p-5 space-y-4">
          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">اسم الموسم</label>
            <input
              v-model="formName"
              type="text"
              required
              placeholder="مثال: موسم 2026 أو حملة 2026"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">السنة</label>
            <input
              v-model.number="formYear"
              type="number"
              required
              min="1900"
              max="3000"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="space-y-2 rounded-xl border border-slate-200 bg-slate-50/70 p-3.5">
            <label class="block text-xs font-bold text-slate-700">زمن القفة</label>
            <div class="grid grid-cols-3 gap-2">
              <button
                v-for="(label, key) in BASKET_PERIOD_LABELS"
                :key="key"
                type="button"
                @click="selectBasketPeriod(key)"
                :class="[
                  'rounded-lg border px-2.5 py-2 text-xs font-bold transition-colors',
                  formBasketPeriod === key
                    ? 'border-brand-600 bg-brand-50 text-brand-800 ring-1 ring-brand-600'
                    : 'border-slate-200 bg-white text-slate-600 hover:bg-slate-50',
                ]"
              >
                {{ label }}
              </button>
            </div>
            <div class="pt-1 flex items-center justify-between gap-3">
              <label class="text-xs font-semibold text-slate-600 whitespace-nowrap">
                عدد الدورات
              </label>
              <input
                v-model.number="formCyclesCount"
                type="number"
                required
                min="1"
                class="w-24 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-sm font-bold text-center text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>
            <p class="text-[11px] text-slate-500">
              الافتراضي: أسبوعية (4 أو 5) • نصف شهرية (2) • شهرية (1).
            </p>
          </div>

          <label
            v-if="seasonsStore.activeSeason"
            class="flex items-start gap-3 rounded-xl border border-brand-200 bg-brand-50/60 p-3.5 cursor-pointer"
          >
            <input
              v-model="migrateFromActive"
              type="checkbox"
              class="mt-0.5 rounded border-slate-300 text-brand-700 focus:ring-brand-600"
            />
            <div class="space-y-1">
              <div class="flex items-center gap-1.5 text-xs font-bold text-brand-900">
                <CopyCheck class="w-4 h-4 text-brand-700" />
                <span>ترحيل جميع الأسر تلقائياً من "{{ activeSeasonName }}"</span>
              </div>
              <p class="text-[11px] leading-relaxed text-brand-800/80">
                سيتم نسخ جميع الأسر وحالاتها الاجتماعية ({{ seasonsStore.activeSeason.families_count }} أسرة) إلى الموسم الجديد مع تصفير حالة التسليم إلى «قيد الانتظار» وتفريغ تاريخ التسليم.
              </p>
            </div>
          </label>

          <div class="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              @click="closeCreateModal"
              :disabled="creating"
              class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="creating"
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2 text-xs font-semibold text-white shadow-sm"
            >
              <Plus class="w-4 h-4" />
              <span>{{ creating ? 'جارٍ الإنشاء...' : 'إنشاء الموسم' }}</span>
            </button>
          </div>
        </form>
      </div>
    </div>
  </section>
</template>
