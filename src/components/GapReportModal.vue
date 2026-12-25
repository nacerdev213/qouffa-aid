<script setup>
import { watch, computed } from 'vue'
import Swal from 'sweetalert2'
import { X, SearchCheck, CheckCircle2, AlertTriangle, RefreshCw } from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSeasonsStore } from '../stores/seasonsStore'

const props = defineProps({
  open: { type: Boolean, default: false },
})

const emit = defineEmits(['close'])

const familiesStore = useFamiliesStore()
const seasonsStore = useSeasonsStore()

const missing = computed(() => familiesStore.gapReport?.missing || [])
const duplicates = computed(() => familiesStore.gapReport?.duplicates || [])
const isClean = computed(() => missing.value.length === 0 && duplicates.value.length === 0)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen && seasonsStore.activeSeasonId) {
      familiesStore.checkSerialGaps(seasonsStore.activeSeasonId)
    }
  }
)

async function handleRenumber() {
  if (!seasonsStore.activeSeasonId) return

  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد إعادة الترقيم 1..N',
    text: 'سيتم إعادة ترتيب أرقام الملفات تسلسلياً من 1 إلى آخر أسرة حسب الترتيب الحالي داخل معاملة آمنة. هل تريد المتابعة؟',
    showCancelButton: true,
    confirmButtonText: 'نعم، أعد الترقيم',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#047857',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await familiesStore.renumberSerials(seasonsStore.activeSeasonId)
  if (res.ok) {
    await Swal.fire({
      icon: 'success',
      title: 'تمت إعادة الترقيم بنجاح',
      text: `تم ترقيم ${res.count} أسرة تسلسلياً من 1 إلى ${res.count}.`,
      confirmButtonText: 'موافق',
      confirmButtonColor: '#047857',
    })
  } else {
    await Swal.fire({
      icon: 'error',
      title: 'تعذرت إعادة الترقيم',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-[1px] p-4"
    @click.self="emit('close')"
  >
    <div
      class="w-full max-w-lg rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden"
      role="dialog"
      aria-modal="true"
    >
      <!-- Header -->
      <div class="flex items-center justify-between gap-3 px-6 py-4 border-b border-slate-200 bg-slate-50">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
            <SearchCheck class="w-4 h-4" />
          </div>
          <div>
            <h3 class="text-sm sm:text-base font-bold text-slate-900">فحص فجوات الترقيم التسلسلي</h3>
            <p class="text-[11px] text-slate-500">
              {{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}
            </p>
          </div>
        </div>

        <button
          type="button"
          @click="emit('close')"
          class="rounded-lg p-1.5 text-slate-500 hover:bg-slate-200/70 hover:text-slate-800"
          aria-label="إغلاق"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <div class="px-6 py-5 space-y-4">
        <div v-if="familiesStore.checkingGaps" class="py-8 text-center text-xs font-semibold text-slate-500">
          جارٍ فحص تسلسل أرقام الملفات...
        </div>

        <template v-else>
          <div
            v-if="isClean"
            class="flex flex-col items-center justify-center rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-6 text-center"
          >
            <CheckCircle2 class="w-9 h-9 text-emerald-600 mb-2" />
            <h4 class="text-sm font-bold text-emerald-900">الترقيم سليم ومتسلسل بالكامل</h4>
            <p class="text-xs text-emerald-700 mt-1">
              لا توجد أرقام مفقودة أو مكررة في هذا الموسم (إجمالي الأسر: {{ familiesStore.families.length }}).
            </p>
          </div>

          <div v-else class="space-y-3">
            <!-- Missing serials -->
            <div
              v-if="missing.length > 0"
              class="rounded-xl border border-amber-200 bg-amber-50 p-4"
            >
              <div class="flex items-center gap-2 text-amber-900 font-bold text-xs mb-2">
                <AlertTriangle class="w-4 h-4 text-amber-600" />
                <span>أرقام مفقودة / فجوات ({{ missing.length }})</span>
              </div>
              <div class="flex flex-wrap gap-1.5 max-h-32 overflow-y-auto">
                <span
                  v-for="num in missing"
                  :key="'m-' + num"
                  class="rounded-md bg-white border border-amber-300 px-2 py-0.5 text-xs font-bold text-amber-800"
                >
                  {{ num }}
                </span>
              </div>
            </div>

            <!-- Duplicate serials -->
            <div
              v-if="duplicates.length > 0"
              class="rounded-xl border border-rose-200 bg-rose-50 p-4"
            >
              <div class="flex items-center gap-2 text-rose-900 font-bold text-xs mb-2">
                <AlertTriangle class="w-4 h-4 text-rose-600" />
                <span>أرقام مكررة ({{ duplicates.length }})</span>
              </div>
              <div class="flex flex-wrap gap-1.5 max-h-32 overflow-y-auto">
                <span
                  v-for="num in duplicates"
                  :key="'d-' + num"
                  class="rounded-md bg-white border border-rose-300 px-2 py-0.5 text-xs font-bold text-rose-800"
                >
                  {{ num }}
                </span>
              </div>
            </div>
          </div>
        </template>
      </div>

      <!-- Footer -->
      <div class="flex items-center justify-between gap-2 px-6 py-4 border-t border-slate-200 bg-slate-50">
        <button
          type="button"
          :disabled="familiesStore.checkingGaps || familiesStore.families.length === 0"
          @click="handleRenumber"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-white shadow-sm"
        >
          <RefreshCw class="w-3.5 h-3.5" />
          <span>إعادة الترقيم 1..N</span>
        </button>

        <button
          type="button"
          @click="emit('close')"
          class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100"
        >
          إغلاق
        </button>
      </div>
    </div>
  </div>
</template>
