<script setup>
import { ref, reactive, computed, onMounted } from 'vue'
import Swal from 'sweetalert2'
import {
  HeartHandshake,
  Plus,
  Pencil,
  Trash2,
  X,
  Save,
  Users,
  AlertCircle,
  Sparkles,
  RotateCcw,
  Layers,
} from 'lucide-vue-next'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { usePriorityTiersStore } from '../stores/priorityTiersStore'
import { useFamiliesStore } from '../stores/familiesStore'
import {
  CASE_COLOR_META,
  getCaseColorMeta,
  TIER_COLOR_META,
  calculatePriorityScore,
  getPriorityTier,
} from '../utils/scoring'

const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const familiesStore = useFamiliesStore()

const activeTab = ref('cases') // 'cases' | 'tiers'

// ---------- Social Cases State ----------
const modalOpen = ref(false)
const editingCase = ref(null)
const formError = ref('')

const form = reactive({
  id: '',
  name: '',
  points: 15,
  color: 'emerald',
  sort_order: 1,
})

const colorOptions = Object.entries(CASE_COLOR_META).map(([key, meta]) => ({
  key,
  ...meta,
}))

const isEdit = computed(() => Boolean(editingCase.value && editingCase.value.id))

const familyCountByCase = computed(() => {
  const counts = new Map()
  for (const fam of familiesStore.families) {
    if (!Array.isArray(fam.case_ids)) continue
    for (const cid of fam.case_ids) {
      counts.set(cid, (counts.get(cid) || 0) + 1)
    }
  }
  return counts
})

function getFamilyCount(caseId) {
  return familyCountByCase.value.get(caseId) || 0
}

function openAdd() {
  editingCase.value = null
  formError.value = ''
  form.id = ''
  form.name = ''
  form.points = 15
  form.color = 'emerald'
  const maxOrder = socialCasesStore.cases.reduce(
    (max, c) => Math.max(max, Number(c.sort_order) || 0),
    0
  )
  form.sort_order = maxOrder + 1
  modalOpen.value = true
}

function openEdit(c) {
  editingCase.value = c
  formError.value = ''
  form.id = c.id
  form.name = c.name || ''
  form.points = Number(c.points) ?? 0
  form.color = c.color || 'emerald'
  form.sort_order = Number(c.sort_order) || 0
  modalOpen.value = true
}

async function handleSubmit() {
  formError.value = ''
  const name = form.name.trim()
  if (!name) {
    formError.value = 'يرجى إدخال اسم الحالة الاجتماعية.'
    return
  }

  const pts = Number(form.points)
  if (!Number.isFinite(pts) || pts < 0) {
    formError.value = 'وزن النقاط يجب أن يكون عدداً موجباً (0 فأكثر).'
    return
  }

  const res = await socialCasesStore.upsertSocialCase({
    id: isEdit.value ? form.id : null,
    name,
    points: Math.round(pts),
    color: form.color || 'emerald',
    sort_order: Number.isFinite(Number(form.sort_order)) ? Math.round(Number(form.sort_order)) : null,
  })

  if (res.ok) {
    modalOpen.value = false
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: isEdit.value
        ? 'تم تحديث الحالة الاجتماعية وإعادة احتساب نقاط الأسر'
        : 'تمت إضافة الحالة الاجتماعية بنجاح',
      showConfirmButton: false,
      timer: 2500,
    })
  } else {
    formError.value = res.error || 'تعذر حفظ الحالة الاجتماعية.'
  }
}

async function handleDelete(c) {
  const count = getFamilyCount(c.id)
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف الحالة الاجتماعية',
    text:
      count > 0
        ? `هذه الحالة مرتبطة حالياً بـ ${count} أسرة في الموسم النشط. حذفها سيُزيل ارتباطها ويعيد احتساب النقاط فوراً. هل تريد المتابعة؟`
        : `هل أنت متأكد من حذف الحالة الاجتماعية "${c.name}"؟`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await socialCasesStore.deleteSocialCase(c.id)
  if (res.ok) {
    familiesStore.families = familiesStore.families.map((fam) => {
      if (!Array.isArray(fam.case_ids) || !fam.case_ids.includes(c.id)) return fam
      return { ...fam, case_ids: fam.case_ids.filter((id) => id !== c.id) }
    })
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف الحالة الاجتماعية',
      showConfirmButton: false,
      timer: 2200,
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

// ---------- Priority Tiers State ----------
const tierModalOpen = ref(false)
const editingTier = ref(null)
const tierFormError = ref('')

const tierForm = reactive({
  id: '',
  name: '',
  min_score: 0,
  color: 'sky',
  sort_order: 1,
})

const tierColorOptions = Object.entries(TIER_COLOR_META).map(([key, meta]) => ({
  key,
  ...meta,
}))

const isEditTier = computed(() => Boolean(editingTier.value && editingTier.value.id))

const familyCountByTier = computed(() => {
  const counts = new Map()
  const cases = socialCasesStore.cases
  const activeTiers = priorityTiersStore.activeTiers
  for (const fam of familiesStore.families) {
    const score = calculatePriorityScore(fam, cases)
    const tier = getPriorityTier(score, activeTiers)
    counts.set(tier.id, (counts.get(tier.id) || 0) + 1)
  }
  return counts
})

function getTierFamilyCount(tierId) {
  return familyCountByTier.value.get(tierId) || 0
}

function getTierRangeLabel(tier, index) {
  const list = priorityTiersStore.activeTiers
  if (index === 0) {
    return `≥ ${tier.min_score} نقطة`
  }
  const prevMin = list[index - 1]?.min_score ?? tier.min_score
  const upper = prevMin - 1
  if (upper <= tier.min_score) {
    return `${tier.min_score} نقطة`
  }
  return `${tier.min_score} – ${upper} نقطة`
}

function openAddTier() {
  editingTier.value = null
  tierFormError.value = ''
  tierForm.id = ''
  tierForm.name = ''
  tierForm.min_score = 50
  tierForm.color = 'emerald'
  const maxOrder = priorityTiersStore.activeTiers.reduce(
    (max, t) => Math.max(max, Number(t.sort_order) || 0),
    0
  )
  tierForm.sort_order = maxOrder + 1
  tierModalOpen.value = true
}

function openEditTier(tier) {
  editingTier.value = tier
  tierFormError.value = ''
  tierForm.id = tier.id
  tierForm.name = tier.name || ''
  tierForm.min_score = Number(tier.min_score) || 0
  tierForm.color = tier.color || 'slate'
  tierForm.sort_order = Number(tier.sort_order) || 0
  tierModalOpen.value = true
}

async function handleSubmitTier() {
  tierFormError.value = ''
  const name = tierForm.name.trim()
  if (!name) {
    tierFormError.value = 'يرجى إدخال اسم فئة الأولوية.'
    return
  }

  const minScore = Number(tierForm.min_score)
  if (!Number.isFinite(minScore) || minScore < 0) {
    tierFormError.value = 'الحد الأدنى للنقاط يجب أن يكون عدداً موجباً (0 فأكثر).'
    return
  }

  const res = await priorityTiersStore.upsertPriorityTier({
    id: isEditTier.value ? tierForm.id : null,
    name,
    min_score: Math.round(minScore),
    color: tierForm.color || 'slate',
    sort_order: Number.isFinite(Number(tierForm.sort_order))
      ? Math.round(Number(tierForm.sort_order))
      : null,
  })

  if (res.ok) {
    tierModalOpen.value = false
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: isEditTier.value
        ? 'تم تحديث فئة الأولوية وإعادة تصنيف الأسر'
        : 'تمت إضافة فئة الأولوية بنجاح',
      showConfirmButton: false,
      timer: 2500,
    })
  } else {
    tierFormError.value = res.error || 'تعذر حفظ فئة الأولوية.'
  }
}

async function handleDeleteTier(tier) {
  if (priorityTiersStore.activeTiers.length <= 1) {
    Swal.fire({
      icon: 'warning',
      title: 'لا يمكن الحذف',
      text: 'يجب الإبقاء على فئة أولوية واحدة على الأقل.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  const count = getTierFamilyCount(tier.id)
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف فئة الأولوية',
    text:
      count > 0
        ? `تضم هذه الفئة حالياً ${count} أسرة. حذفها سيعيد تصنيف هذه الأسر تلقائياً ضمن الفئات المتبقية. هل تريد المتابعة؟`
        : `هل أنت متأكد من حذف فئة الأولوية "${tier.name}"؟`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await priorityTiersStore.deletePriorityTier(tier.id)
  if (res.ok) {
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف فئة الأولوية',
      showConfirmButton: false,
      timer: 2200,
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

async function handleResetDefaultTiers() {
  const confirm = await Swal.fire({
    icon: 'question',
    title: 'استعادة الفئات الافتراضية',
    text: 'سيتم استبدال الفئات الحالية بالفئات الأربع الافتراضية (حرجة ≥ 70، عالية ≥ 45، متوسطة ≥ 25، عادية ≥ 0). هل تريد المتابعة؟',
    showCancelButton: true,
    confirmButtonText: 'نعم، استعد الافتراضي',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#047857',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await priorityTiersStore.resetDefaultPriorityTiers()
  if (res.ok) {
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تمت استعادة الفئات الأربع الافتراضية',
      showConfirmButton: false,
      timer: 2300,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذرت الاستعادة',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

onMounted(() => {
  if (socialCasesStore.cases.length === 0) {
    socialCasesStore.fetchSocialCases()
  }
  if (priorityTiersStore.tiers.length === 0) {
    priorityTiersStore.fetchPriorityTiers()
  }
})
</script>

<template>
  <section class="space-y-5">
    <!-- Top Header & Tabs -->
    <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-wrap items-center justify-between gap-4">
      <div class="flex items-center gap-3">
        <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-brand-700 text-white shadow-sm">
          <HeartHandshake v-if="activeTab === 'cases'" class="w-5 h-5" />
          <Layers v-else class="w-5 h-5" />
        </div>
        <div>
          <h2 class="text-sm sm:text-base font-bold text-slate-900">
            {{ activeTab === 'cases' ? 'الحالات الاجتماعية وأوزان التنقيط' : 'فئات الأولوية وحدود النقاط' }}
          </h2>
          <p class="text-xs text-slate-500">
            {{
              activeTab === 'cases'
                ? 'أي تعديل في نقاط الحالة ينعكس تلقائياً وفوراً على ترتيب وفئات جميع الأسر'
                : 'تحكم كامل في أسماء الفئات وألوانها وحدود النقاط الدنيا، مع إعادة تصنيف لحظي للأسر'
            }}
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <template v-if="activeTab === 'cases'">
          <button
            type="button"
            @click="openAdd"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs sm:text-sm font-semibold text-white shadow-sm"
          >
            <Plus class="w-4 h-4" />
            <span>إضافة حالة جديدة</span>
          </button>
        </template>
        <template v-else>
          <button
            type="button"
            @click="handleResetDefaultTiers"
            :disabled="priorityTiersStore.saving"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 disabled:opacity-60 px-3.5 py-2 text-xs font-semibold text-slate-700"
          >
            <RotateCcw class="w-3.5 h-3.5" />
            <span>استعادة الفئات الافتراضية</span>
          </button>
          <button
            type="button"
            @click="openAddTier"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs sm:text-sm font-semibold text-white shadow-sm"
          >
            <Plus class="w-4 h-4" />
            <span>إضافة فئة جديدة</span>
          </button>
        </template>
      </div>
    </div>

    <!-- Navigation Tabs -->
    <div class="inline-flex items-center gap-1 rounded-xl border border-slate-200 bg-white p-1 shadow-sm">
      <button
        type="button"
        @click="activeTab = 'cases'"
        :class="[
          'inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-bold transition-colors',
          activeTab === 'cases'
            ? 'bg-brand-700 text-white shadow-sm'
            : 'text-slate-600 hover:bg-slate-100',
        ]"
      >
        <HeartHandshake class="w-4 h-4" />
        <span>الحالات الاجتماعية ({{ socialCasesStore.cases.length }})</span>
      </button>

      <button
        type="button"
        @click="activeTab = 'tiers'"
        :class="[
          'inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-bold transition-colors',
          activeTab === 'tiers'
            ? 'bg-brand-700 text-white shadow-sm'
            : 'text-slate-600 hover:bg-slate-100',
        ]"
      >
        <Sparkles class="w-4 h-4" />
        <span>فئات الأولوية وحدود النقاط ({{ priorityTiersStore.activeTiers.length }})</span>
      </button>
    </div>

    <!-- TAB 1: Social Cases -->
    <template v-if="activeTab === 'cases'">
      <!-- Priority Tiers Live Legend -->
      <div class="rounded-xl border border-slate-200 bg-white px-5 py-3.5 shadow-sm flex flex-wrap items-center justify-between gap-3">
        <div class="flex flex-wrap items-center gap-3">
          <div class="flex items-center gap-1.5 text-xs font-bold text-slate-700">
            <Sparkles class="w-4 h-4 text-gold-600" />
            <span>فئات الأولوية:</span>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <span
              v-for="tier in priorityTiersStore.activeTiers"
              :key="tier.id"
              :class="[
                'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-bold',
                tier.badgeClass,
              ]"
            >
              <span>{{ tier.label }}</span>
              <span class="opacity-75 font-mono" dir="ltr">≥ {{ tier.min_score }}</span>
            </span>
          </div>
        </div>
        <button
          type="button"
          @click="activeTab = 'tiers'"
          class="text-xs font-bold text-brand-700 hover:text-brand-800 hover:underline"
        >
          تخصيص الفئات ←
        </button>
      </div>

      <!-- Cases Grid -->
      <div
        v-if="socialCasesStore.loading"
        class="rounded-xl border border-slate-200 bg-white p-10 text-center text-xs font-semibold text-slate-500 shadow-sm"
      >
        جارٍ تحميل الحالات الاجتماعية...
      </div>

      <div
        v-else-if="socialCasesStore.cases.length === 0"
        class="rounded-xl border border-slate-200 bg-white p-10 text-center shadow-sm"
      >
        <div class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-slate-100 text-slate-400">
          <HeartHandshake class="w-6 h-6" />
        </div>
        <h3 class="text-sm font-bold text-slate-900 mb-1">لا توجد حالات اجتماعية مسجلة</h3>
        <p class="text-xs text-slate-500 mb-4">ابدأ بإضافة الحالات الاجتماعية لتفعيل نظام التنقيط.</p>
        <button
          type="button"
          @click="openAdd"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs font-semibold text-white"
        >
          <Plus class="w-4 h-4" />
          <span>إضافة حالة</span>
        </button>
      </div>

      <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        <article
          v-for="c in socialCasesStore.cases"
          :key="c.id"
          :class="[
            'rounded-xl border border-slate-200 border-r-4 bg-white p-4 shadow-sm hover:shadow-md transition-shadow flex flex-col justify-between gap-4',
            getCaseColorMeta(c.color).accent,
          ]"
        >
          <div class="space-y-3">
            <div class="flex items-start justify-between gap-2">
              <span
                :class="[
                  'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-bold',
                  getCaseColorMeta(c.color).badge,
                ]"
              >
                <span :class="['h-2 w-2 rounded-full', getCaseColorMeta(c.color).dot]" />
                <span>{{ c.name }}</span>
              </span>

              <span class="text-[11px] font-mono text-slate-400">#{{ c.sort_order }}</span>
            </div>

            <div class="flex items-baseline justify-between gap-2 pt-1">
              <div>
                <p class="text-[11px] text-slate-500 mb-0.5">وزن النقاط</p>
                <p class="text-2xl font-extrabold text-slate-900">
                  +{{ c.points }}
                  <span class="text-xs font-semibold text-slate-500">نقطة</span>
                </p>
              </div>

              <div class="text-left">
                <p class="text-[11px] text-slate-500 mb-0.5">الأسر المرتبطة</p>
                <p class="inline-flex items-center gap-1 text-sm font-bold text-brand-800 bg-brand-50 border border-brand-100 rounded-lg px-2 py-0.5">
                  <Users class="w-3.5 h-3.5" />
                  <span>{{ getFamilyCount(c.id) }}</span>
                </p>
              </div>
            </div>
          </div>

          <div class="flex items-center justify-end gap-1.5 pt-3 border-t border-slate-100">
            <button
              type="button"
              @click="openEdit(c)"
              class="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-700"
            >
              <Pencil class="w-3.5 h-3.5" />
              <span>تعديل</span>
            </button>
            <button
              type="button"
              @click="handleDelete(c)"
              class="inline-flex items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 hover:bg-rose-100 px-3 py-1.5 text-xs font-semibold text-rose-700"
            >
              <Trash2 class="w-3.5 h-3.5" />
              <span>حذف</span>
            </button>
          </div>
        </article>
      </div>
    </template>

    <!-- TAB 2: Priority Tiers -->
    <template v-else>
      <div class="rounded-xl border border-amber-200 bg-amber-50/60 px-4 py-3 text-xs text-amber-900 flex items-start gap-2">
        <Sparkles class="w-4 h-4 shrink-0 mt-0.5 text-amber-600" />
        <span>
          يتم ترتيب الفئات تلقائياً تنازلياً حسب الحد الأدنى للنقاط (<strong>min_score</strong>). تُصنَّف كل أسرة في أعلى فئة تحقق فيها:
          <strong class="font-mono" dir="ltr">score ≥ min_score</strong>.
        </span>
      </div>

      <div
        v-if="priorityTiersStore.loading"
        class="rounded-xl border border-slate-200 bg-white p-10 text-center text-xs font-semibold text-slate-500 shadow-sm"
      >
        جارٍ تحميل فئات الأولوية...
      </div>

      <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        <article
          v-for="(tier, idx) in priorityTiersStore.activeTiers"
          :key="tier.id"
          :class="[
            'rounded-xl border border-slate-200 border-r-4 bg-white p-4 shadow-sm hover:shadow-md transition-shadow flex flex-col justify-between gap-4',
            tier.accent,
          ]"
        >
          <div class="space-y-3">
            <div class="flex items-start justify-between gap-2">
              <span
                :class="[
                  'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-bold',
                  tier.badgeClass,
                ]"
              >
                <span :class="['h-2 w-2 rounded-full', tier.dot]" />
                <span>{{ tier.name }}</span>
              </span>

              <span
                v-if="idx === 0"
                class="rounded-md bg-rose-50 border border-rose-200 px-1.5 py-0.5 text-[10px] font-bold text-rose-700"
              >
                الأعلى
              </span>
            </div>

            <div class="flex items-baseline justify-between gap-2 pt-1">
              <div>
                <p class="text-[11px] text-slate-500 mb-0.5">نطاق النقاط</p>
                <p class="text-lg font-extrabold text-slate-900">
                  {{ getTierRangeLabel(tier, idx) }}
                </p>
                <p class="text-[11px] text-slate-500 font-mono" dir="ltr">
                  min: {{ tier.min_score }}
                </p>
              </div>

              <div class="text-left">
                <p class="text-[11px] text-slate-500 mb-0.5">الأسر الحالية</p>
                <p class="inline-flex items-center gap-1 text-sm font-bold text-brand-800 bg-brand-50 border border-brand-100 rounded-lg px-2 py-0.5">
                  <Users class="w-3.5 h-3.5" />
                  <span>{{ getTierFamilyCount(tier.id) }}</span>
                </p>
              </div>
            </div>
          </div>

          <div class="flex items-center justify-end gap-1.5 pt-3 border-t border-slate-100">
            <button
              type="button"
              @click="openEditTier(tier)"
              class="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-700"
            >
              <Pencil class="w-3.5 h-3.5" />
              <span>تعديل</span>
            </button>
            <button
              type="button"
              @click="handleDeleteTier(tier)"
              :disabled="priorityTiersStore.activeTiers.length <= 1"
              class="inline-flex items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 hover:bg-rose-100 disabled:opacity-40 disabled:cursor-not-allowed px-3 py-1.5 text-xs font-semibold text-rose-700"
            >
              <Trash2 class="w-3.5 h-3.5" />
              <span>حذف</span>
            </button>
          </div>
        </article>
      </div>
    </template>

    <!-- Add/Edit Social Case Modal -->
    <div
      v-if="modalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-[1px] p-4"
      @click.self="modalOpen = false"
    >
      <div
        class="w-full max-w-md rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden"
        role="dialog"
        aria-modal="true"
      >
        <div class="flex items-center justify-between px-5 py-4 border-b border-slate-200 bg-slate-50">
          <h3 class="text-sm sm:text-base font-bold text-slate-900">
            {{ isEdit ? 'تعديل الحالة الاجتماعية' : 'إضافة حالة اجتماعية جديدة' }}
          </h3>
          <button
            type="button"
            @click="modalOpen = false"
            class="rounded-lg p-1.5 text-slate-500 hover:bg-slate-200/70 hover:text-slate-800"
            aria-label="إغلاق"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <form @submit.prevent="handleSubmit" class="p-5 space-y-4">
          <div
            v-if="formError"
            class="flex items-start gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-xs font-semibold text-rose-700"
          >
            <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
            <span>{{ formError }}</span>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              اسم الحالة الاجتماعية <span class="text-rose-500">*</span>
            </label>
            <input
              v-model="form.name"
              type="text"
              required
              placeholder="مثال: أرملة معولة"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-bold text-slate-700 mb-1.5">
                وزن النقاط <span class="text-rose-500">*</span>
              </label>
              <input
                v-model.number="form.points"
                type="number"
                min="0"
                max="500"
                required
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm font-bold text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>

            <div>
              <label class="block text-xs font-bold text-slate-700 mb-1.5">ترتيب العرض</label>
              <input
                v-model.number="form.sort_order"
                type="number"
                min="0"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-2">لون الشارة</label>
            <div class="grid grid-cols-5 gap-2">
              <button
                v-for="opt in colorOptions"
                :key="opt.key"
                type="button"
                @click="form.color = opt.key"
                :title="opt.label"
                :class="[
                  'flex flex-col items-center justify-center gap-1 rounded-lg border p-2 text-[10px] font-semibold transition-all',
                  form.color === opt.key
                    ? 'border-brand-600 bg-brand-50 ring-2 ring-brand-600/20 text-brand-900'
                    : 'border-slate-200 hover:bg-slate-50 text-slate-600',
                ]"
              >
                <span :class="['h-3.5 w-3.5 rounded-full', opt.dot]" />
                <span class="truncate max-w-full">{{ opt.label }}</span>
              </button>
            </div>
          </div>

          <div class="flex items-center justify-end gap-2 pt-3 border-t border-slate-200">
            <button
              type="button"
              @click="modalOpen = false"
              class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="socialCasesStore.saving"
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-5 py-2 text-xs font-semibold text-white shadow-sm"
            >
              <Save class="w-4 h-4" />
              <span>{{ socialCasesStore.saving ? 'جارٍ الحفظ...' : isEdit ? 'حفظ التعديلات' : 'إضافة الحالة' }}</span>
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Add/Edit Priority Tier Modal -->
    <div
      v-if="tierModalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-[1px] p-4"
      @click.self="tierModalOpen = false"
    >
      <div
        class="w-full max-w-md rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden"
        role="dialog"
        aria-modal="true"
      >
        <div class="flex items-center justify-between px-5 py-4 border-b border-slate-200 bg-slate-50">
          <h3 class="text-sm sm:text-base font-bold text-slate-900">
            {{ isEditTier ? 'تعديل فئة الأولوية' : 'إضافة فئة أولوية جديدة' }}
          </h3>
          <button
            type="button"
            @click="tierModalOpen = false"
            class="rounded-lg p-1.5 text-slate-500 hover:bg-slate-200/70 hover:text-slate-800"
            aria-label="إغلاق"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <form @submit.prevent="handleSubmitTier" class="p-5 space-y-4">
          <div
            v-if="tierFormError"
            class="flex items-start gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-xs font-semibold text-rose-700"
          >
            <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
            <span>{{ tierFormError }}</span>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              اسم الفئة <span class="text-rose-500">*</span>
            </label>
            <input
              v-model="tierForm.name"
              type="text"
              required
              placeholder="مثال: أولوية قصوى (فئة أ+)"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              الحد الأدنى للنقاط (min_score) <span class="text-rose-500">*</span>
            </label>
            <input
              v-model.number="tierForm.min_score"
              type="number"
              min="0"
              max="1000"
              required
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm font-bold text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <p class="mt-1 text-[11px] text-slate-500">
              يُمنع تكرار نفس الحد الأدنى بين فئتين.
            </p>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-2">لون الفئة</label>
            <div class="grid grid-cols-3 gap-2">
              <button
                v-for="opt in tierColorOptions"
                :key="opt.key"
                type="button"
                @click="tierForm.color = opt.key"
                :class="[
                  'flex items-center justify-center gap-1.5 rounded-lg border px-2.5 py-2 text-xs font-semibold transition-all',
                  tierForm.color === opt.key
                    ? 'border-brand-600 bg-brand-50 ring-2 ring-brand-600/20 text-brand-900'
                    : 'border-slate-200 hover:bg-slate-50 text-slate-600',
                ]"
              >
                <span :class="['h-3 w-3 rounded-full shrink-0', opt.dot]" />
                <span class="truncate">{{ opt.label.split(' ')[0] }}</span>
              </button>
            </div>
          </div>

          <div class="flex items-center justify-end gap-2 pt-3 border-t border-slate-200">
            <button
              type="button"
              @click="tierModalOpen = false"
              class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="priorityTiersStore.saving"
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-5 py-2 text-xs font-semibold text-white shadow-sm"
            >
              <Save class="w-4 h-4" />
              <span>{{ priorityTiersStore.saving ? 'جارٍ الحفظ...' : isEditTier ? 'حفظ التعديلات' : 'إضافة الفئة' }}</span>
            </button>
          </div>
        </form>
      </div>
    </div>
  </section>
</template>
