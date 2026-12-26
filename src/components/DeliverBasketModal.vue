<script setup>
import { ref, computed, watch } from 'vue'
import Swal from 'sweetalert2'
import {
  ShoppingBasket,
  X,
  CheckCircle2,
  RotateCcw,
  Users,
  Hash,
  Calendar,
  UserCheck,
  AlertTriangle,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useBasketsStore } from '../stores/basketsStore'
import { useSeasonsStore } from '../stores/seasonsStore'

const props = defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  family: {
    type: Object,
    default: null,
  },
})

const emit = defineEmits(['close', 'delivered', 'reverted'])

const familiesStore = useFamiliesStore()
const basketsStore = useBasketsStore()
const seasonsStore = useSeasonsStore()

const selectedBasketTypeId = ref('')
const basketsCount = ref(1)
const deliveredAt = ref('')
const deliveredTo = ref('')
const formError = ref('')
const submitting = ref(false)
const reverting = ref(false)

const isAlreadyDelivered = computed(() => props.family?.distribution_status === 'delivered')

const selectedBasketAnalytics = computed(() => {
  if (!selectedBasketTypeId.value) return null
  return (
    basketsStore.basketAnalytics.find((item) => item.id === selectedBasketTypeId.value) || null
  )
})

const effectiveRemaining = computed(() => {
  const item = selectedBasketAnalytics.value
  if (!item) return null
  // When editing an already delivered family on the same basket type, exclude its old count
  let current = item.remaining_qty
  if (
    isAlreadyDelivered.value &&
    props.family?.delivered_basket_type_id === item.id
  ) {
    current += Number(props.family?.delivered_baskets_count) || 0
  }
  return current
})

function todayIsoDate() {
  const now = new Date()
  const y = now.getFullYear()
  const m = String(now.getMonth() + 1).padStart(2, '0')
  const d = String(now.getDate()).padStart(2, '0')
  return `${y}-${m}-${d}`
}

function normalizeDateValue(raw) {
  const str = String(raw || '').trim()
  if (!str) return todayIsoDate()
  // Extract YYYY-MM-DD prefix if timestamp was stored
  const match = str.match(/^(\d{4}-\d{2}-\d{2})/)
  return match ? match[1] : todayIsoDate()
}

async function initForm() {
  formError.value = ''
  if (!props.family) return

  if (basketsStore.basketTypes.length === 0 && seasonsStore.activeSeasonId) {
    await basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
  }

  const fam = props.family
  if (fam.distribution_status === 'delivered') {
    const existingTypeId = String(fam.delivered_basket_type_id || '').trim()
    const hasExistingType = basketsStore.basketTypes.some((b) => b.id === existingTypeId)
    if (hasExistingType) {
      selectedBasketTypeId.value = existingTypeId
    } else {
      const matched = basketsStore.findBasketTypeForMembers(fam.members_count)
      selectedBasketTypeId.value = matched?.id || basketsStore.basketTypes[0]?.id || ''
    }
    basketsCount.value = Math.max(1, Number(fam.delivered_baskets_count) || 1)
    deliveredAt.value = normalizeDateValue(fam.delivered_at)
    deliveredTo.value = String(fam.delivered_to || '').trim() || fam.full_name || ''
  } else {
    const matched = basketsStore.findBasketTypeForMembers(fam.members_count)
    selectedBasketTypeId.value = matched?.id || basketsStore.basketTypes[0]?.id || ''
    basketsCount.value = 1
    deliveredAt.value = todayIsoDate()
    deliveredTo.value = fam.full_name || ''
  }
}

watch(
  () => [props.open, props.family?.id],
  ([isOpen]) => {
    if (isOpen) {
      initForm()
    }
  },
  { immediate: true }
)

function closeModal() {
  if (submitting.value || reverting.value) return
  formError.value = ''
  emit('close')
}

async function handleConfirmDeliver() {
  if (!props.family) return
  formError.value = ''

  const count = Number(basketsCount.value)
  if (!Number.isInteger(count) || count < 1) {
    formError.value = 'عدد القفف المسلَّمة يجب أن يكون عدداً صحيحاً لا يقل عن 1.'
    return
  }

  const recipient = deliveredTo.value.trim()
  if (!recipient) {
    formError.value = 'يرجى إدخال اسم المستلم.'
    return
  }

  const dateVal = deliveredAt.value.trim() || todayIsoDate()

  submitting.value = true
  try {
    const res = await familiesStore.deliverFamily({
      id: props.family.id,
      basket_type_id: selectedBasketTypeId.value || '',
      baskets_count: count,
      delivered_at: dateVal,
      delivered_to: recipient,
    })

    if (!res.ok) {
      formError.value = res.error || 'تعذر تسجيل عملية التسليم.'
      return
    }

    const sid = seasonsStore.activeSeasonId || props.family.season_id
    if (sid) {
      await Promise.all([
        familiesStore.fetchFamilies(sid),
        basketsStore.fetchBasketTypes(sid),
      ])
    }

    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: isAlreadyDelivered.value
        ? `تم تحديث بيانات تسليم قفة ${props.family.full_name}`
        : `تم تسجيل تسليم قفة ${props.family.full_name}`,
      showConfirmButton: false,
      timer: 2300,
    })

    emit('delivered', res.data)
    emit('close')
  } finally {
    submitting.value = false
  }
}

async function handleRevertToPending() {
  if (!props.family) return

  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'إلغاء التسليم',
    text: `هل تريد إلغاء تسليم قفة الأسرة (${props.family.full_name}) وإرجاعها إلى "قيد الانتظار"؟ سيتم تصفير نوع وعدد القفف وتاريخ التسليم.`,
    showCancelButton: true,
    confirmButtonText: 'نعم، إلغاء التسليم',
    cancelButtonText: 'تراجع',
    confirmButtonColor: '#d97706',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  reverting.value = true
  try {
    const res = await familiesStore.bulkUpdateStatus([props.family.id], 'pending')
    if (!res.ok) {
      formError.value = res.error || 'تعذر إلغاء التسليم.'
      return
    }

    const sid = seasonsStore.activeSeasonId || props.family.season_id
    if (sid) {
      await Promise.all([
        familiesStore.fetchFamilies(sid),
        basketsStore.fetchBasketTypes(sid),
      ])
    }

    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم إرجاع أسرة ${props.family.full_name} إلى قيد الانتظار`,
      showConfirmButton: false,
      timer: 2300,
    })

    emit('reverted', props.family)
    emit('close')
  } finally {
    reverting.value = false
  }
}
</script>

<template>
  <div
    v-if="open && family"
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/55 p-4 backdrop-blur-[1px]"
    @click.self="closeModal"
  >
    <div
      class="w-full max-w-lg rounded-2xl bg-white shadow-2xl border border-slate-200 overflow-hidden"
      dir="rtl"
    >
      <!-- Header (Emerald + Gold) -->
      <div class="flex items-center justify-between px-5 py-4 bg-brand-900 text-white border-b-2 border-gold-500">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-white/10 border border-gold-400/40 text-gold-400">
            <ShoppingBasket class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-sm font-bold">
              {{ isAlreadyDelivered ? 'تعديل بيانات تسليم القفة' : 'تأكيد تسليم قفة رمضان' }}
            </h3>
            <p class="text-[11px] text-emerald-100/80">
              {{ isAlreadyDelivered ? 'يمكنك تعديل تفاصيل التسليم أو إلغائه' : 'حدد نوع القفة والعدد وبيانات المستلم' }}
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="closeModal"
          :disabled="submitting || reverting"
          class="rounded-lg p-1.5 text-emerald-100/80 hover:bg-white/10 hover:text-white transition-colors"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <form @submit.prevent="handleConfirmDeliver" class="p-5 space-y-4">
        <!-- Family Summary Card -->
        <div class="rounded-xl border border-brand-200 bg-brand-50/60 p-3.5 flex flex-wrap items-center justify-between gap-3">
          <div class="min-w-0">
            <p class="text-[11px] font-semibold text-brand-700">الأسرة المستفيدة</p>
            <p class="text-sm font-extrabold text-brand-950 truncate">{{ family.full_name }}</p>
          </div>
          <div class="flex items-center gap-2 text-xs">
            <span class="inline-flex items-center gap-1 rounded-full bg-white border border-brand-200 px-2.5 py-1 font-bold text-brand-800 tabular-nums">
              <Hash class="w-3.5 h-3.5 text-gold-600" />
              {{ family.serial }}
            </span>
            <span class="inline-flex items-center gap-1 rounded-full bg-white border border-gold-200 px-2.5 py-1 font-bold text-gold-800 tabular-nums">
              <Users class="w-3.5 h-3.5 text-gold-600" />
              {{ family.members_count }} أفراد
            </span>
          </div>
        </div>

        <!-- Error Banner -->
        <div
          v-if="formError"
          class="flex items-start gap-2 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2.5 text-xs font-semibold text-rose-700"
        >
          <AlertTriangle class="w-4 h-4 shrink-0 mt-0.5" />
          <span>{{ formError }}</span>
        </div>

        <!-- Basket Type Select -->
        <div class="space-y-1.5">
          <label class="block text-xs font-bold text-slate-700">نوع القفة</label>
          <select
            v-model="selectedBasketTypeId"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-sm font-medium text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
          >
            <option v-if="basketsStore.basketTypes.length === 0" value="">
              — لا توجد أنواع قفف مضافة لهذا الموسم —
            </option>
            <option
              v-for="bt in basketsStore.basketAnalytics"
              :key="bt.id"
              :value="bt.id"
            >
              {{ bt.name }} ({{ bt.min_members }}–{{ bt.max_members }} أفراد) — المتبقي: {{ bt.remaining_qty }}
            </option>
          </select>
          <p v-if="selectedBasketAnalytics" class="text-[11px] text-slate-500">
            تم اختيار الفئة المطابقة تلقائياً لعدد أفراد الأسرة ويمكنك تعديلها يدوياً.
          </p>
        </div>

        <!-- Baskets Count & Delivery Date -->
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">عدد القفف المسلَّمة</label>
            <input
              v-model.number="basketsCount"
              type="number"
              min="1"
              step="1"
              required
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm font-bold text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <p
              v-if="effectiveRemaining !== null"
              :class="[
                'text-[11px] font-semibold tabular-nums',
                effectiveRemaining - (Number(basketsCount) || 0) < 0
                  ? 'text-rose-600'
                  : 'text-emerald-700',
              ]"
            >
              المتبقي المتوفر من هذا النوع: {{ effectiveRemaining }} قفة
              <span v-if="effectiveRemaining - (Number(basketsCount) || 0) < 0">
                (سيتجاوز المتوفر!)
              </span>
            </p>
          </div>

          <div class="space-y-1.5">
            <label class="block text-xs font-bold text-slate-700">تاريخ التسليم</label>
            <div class="relative">
              <Calendar class="w-4 h-4 text-slate-400 absolute right-3 top-1/2 -translate-y-1/2 pointer-events-none" />
              <input
                v-model="deliveredAt"
                type="date"
                required
                class="w-full rounded-lg border border-slate-300 pr-9 pl-3 py-2 text-sm text-slate-900 tabular-nums focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
            </div>
          </div>
        </div>

        <!-- Recipient Name -->
        <div class="space-y-1.5">
          <label class="block text-xs font-bold text-slate-700">اسم المستلم</label>
          <div class="relative">
            <UserCheck class="w-4 h-4 text-slate-400 absolute right-3 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              v-model="deliveredTo"
              type="text"
              required
              placeholder="أدخل اسم الشخص المستلم..."
              class="w-full rounded-lg border border-slate-300 pr-9 pl-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>
        </div>

        <!-- Actions Footer -->
        <div class="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-slate-100">
          <div>
            <button
              v-if="isAlreadyDelivered"
              type="button"
              @click="handleRevertToPending"
              :disabled="submitting || reverting"
              class="inline-flex items-center gap-1.5 rounded-lg border border-amber-300 bg-amber-50 hover:bg-amber-100 disabled:opacity-60 px-3 py-2 text-xs font-bold text-amber-800 transition-colors"
            >
              <RotateCcw class="w-3.5 h-3.5" />
              <span>{{ reverting ? 'جارٍ الإلغاء...' : 'إلغاء التسليم (قيد الانتظار)' }}</span>
            </button>
          </div>

          <div class="flex items-center gap-2">
            <button
              type="button"
              @click="closeModal"
              :disabled="submitting || reverting"
              class="rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-4 py-2 text-xs font-semibold text-slate-700 transition-colors"
            >
              إلغاء
            </button>
            <button
              type="submit"
              :disabled="submitting || reverting"
              class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2 text-xs font-bold text-white shadow-sm transition-colors"
            >
              <CheckCircle2 class="w-4 h-4 text-gold-300" />
              <span>
                {{
                  submitting
                    ? 'جارٍ الحفظ...'
                    : isAlreadyDelivered
                      ? 'حفظ تعديلات التسليم'
                      : 'تأكيد التسليم'
                }}
              </span>
            </button>
          </div>
        </div>
      </form>
    </div>
  </div>
</template>
