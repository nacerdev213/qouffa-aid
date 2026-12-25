<script setup>
import { reactive, ref, watch, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  X,
  Save,
  UserPlus,
  AlertCircle,
  Camera,
  Trash2,
  HeartHandshake,
  Sparkles,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import {
  calculatePriorityScore,
  getPriorityTier,
  getCaseColorMeta,
  getMembersBonus,
  getIncomeBonus,
} from '../utils/scoring'
import AvatarCropModal from './AvatarCropModal.vue'

const props = defineProps({
  open: { type: Boolean, default: false },
  family: { type: Object, default: null },
})

const emit = defineEmits(['close', 'saved'])

const familiesStore = useFamiliesStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()

const isEdit = computed(() => Boolean(props.family && props.family.id))
const formError = ref('')
const cropModalOpen = ref(false)
const avatarPreview = ref('')
const newlyUploadedFiles = ref([])

const form = reactive({
  id: '',
  serial: 1,
  full_name: '',
  nid: '',
  phone: '',
  neighborhood: '',
  members_count: 1,
  monthly_income: 0,
  distribution_status: 'pending',
  delivered_to: '',
  notes: '',
  avatar_filename: '',
  case_ids: [],
})

const liveScore = computed(() =>
  calculatePriorityScore(
    {
      members_count: form.members_count,
      monthly_income: form.monthly_income,
      case_ids: form.case_ids,
    },
    socialCasesStore.cases
  )
)

const liveTier = computed(() => getPriorityTier(liveScore.value))

const initialLetter = computed(() => {
  const n = (form.full_name || '').trim()
  return n ? n[0] : 'أ'
})

async function loadPreviewFor(filename) {
  avatarPreview.value = ''
  if (!filename) return
  const cached = familiesStore.avatarCache[filename]
  if (cached) {
    avatarPreview.value = cached
    return
  }
  const uri = await familiesStore.loadAvatar(filename)
  if (uri && form.avatar_filename === filename) {
    avatarPreview.value = uri
  }
}

function resetForm() {
  formError.value = ''
  newlyUploadedFiles.value = []
  if (props.family && props.family.id) {
    form.id = props.family.id
    form.serial = Number(props.family.serial) || 1
    form.full_name = props.family.full_name || ''
    form.nid = props.family.nid || ''
    form.phone = props.family.phone || ''
    form.neighborhood = props.family.neighborhood || ''
    form.members_count = Number(props.family.members_count) || 1
    form.monthly_income = Number(props.family.monthly_income) || 0
    form.distribution_status = props.family.distribution_status || 'pending'
    form.delivered_to = props.family.delivered_to || ''
    form.notes = props.family.notes || ''
    form.avatar_filename = props.family.avatar_filename || ''
    form.case_ids = Array.isArray(props.family.case_ids) ? [...props.family.case_ids] : []
    loadPreviewFor(form.avatar_filename)
  } else {
    form.id = ''
    form.serial = familiesStore.suggestedSerial
    form.full_name = ''
    form.nid = ''
    form.phone = ''
    form.neighborhood = ''
    form.members_count = 1
    form.monthly_income = 0
    form.distribution_status = 'pending'
    form.delivered_to = ''
    form.notes = ''
    form.avatar_filename = ''
    form.case_ids = []
    avatarPreview.value = ''
  }
}

watch(
  () => [props.open, props.family],
  ([isOpen]) => {
    if (isOpen) {
      if (socialCasesStore.cases.length === 0) {
        socialCasesStore.fetchSocialCases()
      }
      resetForm()
    }
  },
  { immediate: true }
)

function toggleCase(caseId) {
  const idx = form.case_ids.indexOf(caseId)
  if (idx >= 0) {
    form.case_ids.splice(idx, 1)
  } else {
    form.case_ids.push(caseId)
  }
}

function handleAvatarSaved({ filename, dataUri }) {
  form.avatar_filename = filename
  avatarPreview.value = dataUri
  newlyUploadedFiles.value.push(filename)
  familiesStore.setAvatarCache(filename, dataUri)
}

function handleRemoveAvatar() {
  form.avatar_filename = ''
  avatarPreview.value = ''
}

async function handleClose() {
  // Clean up any unsaved uploaded avatars from this session
  for (const fname of newlyUploadedFiles.value) {
    if (fname && fname !== props.family?.avatar_filename) {
      await invoke('delete_avatar', { filename: fname }).catch(() => {})
      familiesStore.removeAvatarCache(fname)
    }
  }
  newlyUploadedFiles.value = []
  emit('close')
}

async function handleSubmit() {
  formError.value = ''

  if (!seasonsStore.activeSeasonId) {
    formError.value = 'يرجى التأكد من تحديد الموسم النشط أولاً.'
    return
  }

  const serialNum = Number(form.serial)
  if (!Number.isInteger(serialNum) || serialNum < 1) {
    formError.value = 'رقم الملف يجب أن يكون عدداً صحيحاً موجباً (1 فأكثر).'
    return
  }

  const fullName = form.full_name.trim()
  if (!fullName) {
    formError.value = 'يرجى إدخال اسم رب الأسرة.'
    return
  }

  const membersCount = Number(form.members_count)
  if (!Number.isInteger(membersCount) || membersCount < 1) {
    formError.value = 'عدد أفراد الأسرة يجب أن يكون 1 على الأقل.'
    return
  }

  const income = Number(form.monthly_income) || 0
  if (income < 0) {
    formError.value = 'الدخل الشهري لا يمكن أن يكون سالباً.'
    return
  }

  const oldAvatar = props.family?.avatar_filename || ''

  const payload = {
    id: isEdit.value ? form.id : null,
    season_id: seasonsStore.activeSeasonId,
    serial: serialNum,
    full_name: fullName,
    nid: form.nid.trim(),
    phone: form.phone.trim(),
    neighborhood: form.neighborhood.trim() || 'غير محدد',
    members_count: membersCount,
    monthly_income: Math.round(income),
    distribution_status: form.distribution_status,
    delivered_at:
      form.distribution_status === 'delivered'
        ? props.family?.delivered_at || new Date().toISOString().slice(0, 16).replace('T', ' ')
        : '',
    delivered_to: form.delivered_to.trim(),
    notes: form.notes.trim(),
    avatar_filename: form.avatar_filename || '',
    case_ids: [...form.case_ids],
  }

  const res = await familiesStore.upsertFamily(payload)
  if (res.ok) {
    // Delete replaced/removed old avatar safely
    if (oldAvatar && oldAvatar !== form.avatar_filename) {
      await invoke('delete_avatar', { filename: oldAvatar }).catch(() => {})
      familiesStore.removeAvatarCache(oldAvatar)
    }
    // Delete any intermediate uploads that weren't the final chosen avatar
    for (const fname of newlyUploadedFiles.value) {
      if (fname && fname !== form.avatar_filename) {
        await invoke('delete_avatar', { filename: fname }).catch(() => {})
        familiesStore.removeAvatarCache(fname)
      }
    }
    newlyUploadedFiles.value = []
    emit('saved', res.data)
    emit('close')
  } else {
    formError.value = res.error || 'تعذر حفظ بيانات الأسرة.'
  }
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-[1px] p-4"
    @click.self="handleClose"
  >
    <div
      class="w-full max-w-2xl rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden flex flex-col max-h-[92vh]"
      role="dialog"
      aria-modal="true"
    >
      <!-- Header -->
      <div class="flex items-center justify-between gap-3 px-6 py-4 border-b border-slate-200 bg-slate-50">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-brand-700 text-white">
            <UserPlus class="w-4 h-4" />
          </div>
          <div>
            <h3 class="text-sm sm:text-base font-bold text-slate-900">
              {{ isEdit ? 'تعديل بيانات الأسرة' : 'إضافة أسرة جديدة' }}
            </h3>
            <p class="text-[11px] text-slate-500">
              {{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}
            </p>
          </div>
        </div>

        <button
          type="button"
          @click="handleClose"
          class="rounded-lg p-1.5 text-slate-500 hover:bg-slate-200/70 hover:text-slate-800"
          aria-label="إغلاق"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <form @submit.prevent="handleSubmit" class="overflow-y-auto px-6 py-5 space-y-5">
        <div
          v-if="formError"
          class="flex items-start gap-2.5 rounded-xl border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-xs font-semibold text-rose-700"
        >
          <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
          <span>{{ formError }}</span>
        </div>

        <!-- Avatar + Live Priority Summary Row -->
        <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-slate-200 bg-slate-50/70 p-4">
          <div class="flex items-center gap-3.5">
            <div
              class="h-16 w-16 rounded-full border-2 border-white shadow-sm overflow-hidden bg-brand-100 text-brand-800 flex items-center justify-center text-xl font-extrabold shrink-0"
            >
              <img
                v-if="avatarPreview"
                :src="avatarPreview"
                alt="صورة رب الأسرة"
                class="h-full w-full object-cover"
              />
              <span v-else>{{ initialLetter }}</span>
            </div>

            <div class="space-y-1.5">
              <p class="text-xs font-bold text-slate-800">الصورة الشخصية لرب الأسرة</p>
              <div class="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  @click="cropModalOpen = true"
                  class="inline-flex items-center gap-1 rounded-lg border border-brand-200 bg-white hover:bg-brand-50 px-3 py-1.5 text-xs font-semibold text-brand-800 shadow-sm"
                >
                  <Camera class="w-3.5 h-3.5" />
                  <span>{{ avatarPreview ? 'تغيير / قص الصورة' : 'اختيار صورة' }}</span>
                </button>
                <button
                  v-if="avatarPreview || form.avatar_filename"
                  type="button"
                  @click="handleRemoveAvatar"
                  class="inline-flex items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 hover:bg-rose-100 px-2.5 py-1.5 text-xs font-semibold text-rose-700"
                >
                  <Trash2 class="w-3.5 h-3.5" />
                  <span>حذف</span>
                </button>
              </div>
            </div>
          </div>

          <!-- Live Score Badge -->
          <div class="text-left space-y-1">
            <div class="flex items-center justify-end gap-1 text-[11px] font-bold text-slate-500">
              <Sparkles class="w-3.5 h-3.5 text-gold-600" />
              <span>مجموع النقاط الفوري</span>
            </div>
            <div class="flex items-center justify-end gap-2">
              <span class="text-2xl font-extrabold text-slate-900">{{ liveScore }}</span>
              <span
                :class="[
                  'inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-bold',
                  liveTier.badgeClass,
                ]"
              >
                {{ liveTier.label }}
              </span>
            </div>
            <p class="text-[10px] text-slate-400">
              الأفراد (+{{ getMembersBonus(form.members_count) }}) · الدخل (+{{ getIncomeBonus(form.monthly_income) }})
            </p>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-4 gap-4">
          <div class="sm:col-span-1">
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              رقم الملف <span class="text-rose-500">*</span>
            </label>
            <input
              v-model.number="form.serial"
              type="number"
              min="1"
              required
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm font-bold text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="sm:col-span-3">
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              اسم ولقب رب الأسرة <span class="text-rose-500">*</span>
            </label>
            <input
              v-model="form.full_name"
              type="text"
              required
              placeholder="مثال: بن علي محمد"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              رقم بطاقة التعريف الوطنية (اختياري)
            </label>
            <input
              v-model="form.nid"
              type="text"
              dir="ltr"
              placeholder="109XXXXXXXXXXXXXXX"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 text-right focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">رقم الهاتف</label>
            <input
              v-model="form.phone"
              type="text"
              dir="ltr"
              placeholder="05 / 06 / 07 ..."
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 text-right focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">الحي / المنطقة</label>
            <input
              v-model="form.neighborhood"
              type="text"
              list="neighborhoods-datalist"
              placeholder="مثال: حي النصر"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <datalist id="neighborhoods-datalist">
              <option v-for="hood in familiesStore.neighborhoods" :key="hood" :value="hood" />
            </datalist>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              عدد الأفراد <span class="text-rose-500">*</span>
            </label>
            <input
              v-model.number="form.members_count"
              type="number"
              min="1"
              required
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">الدخل الشهري (دج)</label>
            <input
              v-model.number="form.monthly_income"
              type="number"
              min="0"
              step="500"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>
        </div>

        <!-- Social Cases Checkbox Grid -->
        <div class="space-y-2.5 pt-1">
          <div class="flex items-center justify-between gap-2">
            <label class="flex items-center gap-1.5 text-xs font-bold text-slate-800">
              <HeartHandshake class="w-4 h-4 text-brand-700" />
              <span>الحالات الاجتماعية (تؤثر مباشرة على نقاط الأولوية)</span>
            </label>
            <span class="text-[11px] font-semibold text-slate-500">
              المختارة: {{ form.case_ids.length }}
            </span>
          </div>

          <div
            v-if="socialCasesStore.cases.length === 0"
            class="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs text-slate-500"
          >
            لا توجد حالات اجتماعية معرفة بعد.
          </div>

          <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-2">
            <label
              v-for="c in socialCasesStore.cases"
              :key="c.id"
              :class="[
                'flex items-center justify-between gap-2 rounded-xl border px-3 py-2.5 cursor-pointer transition-all select-none',
                form.case_ids.includes(c.id)
                  ? 'border-brand-500 bg-brand-50/70 ring-1 ring-brand-500/30'
                  : 'border-slate-200 bg-white hover:bg-slate-50',
              ]"
            >
              <span class="flex items-center gap-2 min-w-0">
                <input
                  type="checkbox"
                  :checked="form.case_ids.includes(c.id)"
                  @change="toggleCase(c.id)"
                  class="rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                />
                <span :class="['h-2 w-2 rounded-full shrink-0', getCaseColorMeta(c.color).dot]" />
                <span class="text-xs font-bold text-slate-800 truncate">{{ c.name }}</span>
              </span>
              <span
                :class="[
                  'shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-bold font-mono',
                  getCaseColorMeta(c.color).badge,
                ]"
                dir="ltr"
              >
                +{{ c.points }}
              </span>
            </label>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">حالة التسليم</label>
            <select
              v-model="form.distribution_status"
              class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            >
              <option value="pending">قيد الانتظار</option>
              <option value="delivered">تم التسليم</option>
              <option value="postponed">مؤجل</option>
              <option value="rejected">مرفوض</option>
            </select>
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              المستلم الفعلي (إن وُجد)
            </label>
            <input
              v-model="form.delivered_to"
              type="text"
              placeholder="اسم المستلم عند التسليم"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>
        </div>

        <div>
          <label class="block text-xs font-bold text-slate-700 mb-1.5">ملاحظات</label>
          <textarea
            v-model="form.notes"
            rows="2"
            placeholder="أي ملاحظات إضافية تخص الملف..."
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
          />
        </div>

        <!-- Footer -->
        <div class="flex items-center justify-end gap-2 pt-3 border-t border-slate-200">
          <button
            type="button"
            @click="handleClose"
            class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          >
            إلغاء
          </button>
          <button
            type="submit"
            :disabled="familiesStore.saving"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-5 py-2 text-xs font-semibold text-white shadow-sm"
          >
            <Save class="w-4 h-4" />
            <span>{{ familiesStore.saving ? 'جارٍ الحفظ...' : isEdit ? 'حفظ التعديلات' : 'إضافة الأسرة' }}</span>
          </button>
        </div>
      </form>
    </div>

    <AvatarCropModal
      :open="cropModalOpen"
      :entity-id="form.id || `family_${form.serial || 'new'}`"
      title="قص الصورة الشخصية لرب الأسرة"
      @close="cropModalOpen = false"
      @saved="handleAvatarSaved"
    />
  </div>
</template>
