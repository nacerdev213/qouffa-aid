<script setup>
import { watch, computed } from 'vue'
import Swal from 'sweetalert2'
import {
  X,
  SearchCheck,
  CheckCircle2,
  AlertTriangle,
  Copy,
  UserPlus,
  Hash,
  FileCheck2,
  ArrowLeftRight,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSeasonsStore } from '../stores/seasonsStore'

const props = defineProps({
  open: { type: Boolean, default: false },
})

const emit = defineEmits(['close', 'fill-serial'])

const familiesStore = useFamiliesStore()
const seasonsStore = useSeasonsStore()

const missing = computed(() => familiesStore.gapReport?.missing || [])
const duplicates = computed(() => familiesStore.gapReport?.duplicates || [])
const firstMissing = computed(() => (missing.value.length > 0 ? missing.value[0] : null))

const serials = computed(() =>
  familiesStore.families
    .map((f) => Number(f.serial))
    .filter((n) => Number.isInteger(n) && n > 0)
)
const registeredCount = computed(() => familiesStore.families.length)
const minSerial = computed(() => (serials.value.length > 0 ? Math.min(...serials.value) : 0))
const maxSerial = computed(() => (serials.value.length > 0 ? Math.max(...serials.value) : 0))

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen && seasonsStore.activeSeasonId) {
      familiesStore.checkSerialGaps(seasonsStore.activeSeasonId)
    }
  }
)

function handleSelectSerial(num) {
  emit('fill-serial', Number(num))
}

async function handleCopyMissing() {
  if (missing.value.length === 0) return
  const text = missing.value.join(', ')
  try {
    await navigator.clipboard.writeText(text)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم نسخ ${missing.value.length} رقم شاغر إلى الحافظة`,
      showConfirmButton: false,
      timer: 2200,
    })
  } catch {
    Swal.fire({
      icon: 'error',
      title: 'تعذر النسخ',
      text: 'لم يتمكن التطبيق من الوصول إلى الحافظة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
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
      class="w-full max-w-2xl rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden flex flex-col max-h-[92vh]"
      role="dialog"
      aria-modal="true"
    >
      <!-- Header -->
      <div class="flex items-center justify-between gap-3 px-6 py-4 bg-brand-900 text-white border-b border-brand-800">
        <div class="flex items-center gap-3">
          <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-gold-500 text-brand-900 shadow-sm shrink-0">
            <SearchCheck class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-sm sm:text-base font-bold text-white">فحص الأرقام المتخلفة والشاغرة</h3>
            <p class="text-[11px] text-emerald-100/90 mt-0.5">
              كشف الأرقام الغائبة في الترقيم التسلسلي لملئها دون تغيير الأرقام الحالية
            </p>
          </div>
        </div>

        <button
          type="button"
          @click="emit('close')"
          class="rounded-lg p-1.5 text-emerald-100 hover:bg-brand-800 hover:text-white transition-colors"
          aria-label="إغلاق"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <div class="px-6 py-5 space-y-5 overflow-y-auto">
        <div v-if="familiesStore.checkingGaps" class="py-10 text-center text-xs font-semibold text-slate-500">
          جارٍ فحص تسلسل أرقام الملفات...
        </div>

        <template v-else>
          <!-- 3 Summary Cards -->
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <!-- Registered -->
            <div class="rounded-xl border border-brand-200 bg-brand-50/70 p-3.5 flex items-center gap-3">
              <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-brand-700 text-white shrink-0">
                <FileCheck2 class="w-4 h-4" />
              </div>
              <div class="min-w-0">
                <p class="text-[11px] font-semibold text-brand-800">الأرقام المسجلة (الموجودة)</p>
                <p class="text-xl font-extrabold text-brand-900 leading-tight">{{ registeredCount }}</p>
              </div>
            </div>

            <!-- Missing -->
            <div
              :class="[
                'rounded-xl border p-3.5 flex items-center gap-3',
                missing.length > 0
                  ? 'border-gold-300 bg-gold-50'
                  : 'border-emerald-200 bg-emerald-50/70',
              ]"
            >
              <div
                :class="[
                  'flex h-9 w-9 items-center justify-center rounded-lg shrink-0',
                  missing.length > 0 ? 'bg-gold-500 text-brand-900' : 'bg-emerald-600 text-white',
                ]"
              >
                <Hash class="w-4 h-4" />
              </div>
              <div class="min-w-0">
                <p
                  :class="[
                    'text-[11px] font-semibold',
                    missing.length > 0 ? 'text-amber-900' : 'text-emerald-800',
                  ]"
                >
                  الأرقام الشاغرة (الغائبة)
                </p>
                <p
                  :class="[
                    'text-xl font-extrabold leading-tight',
                    missing.length > 0 ? 'text-amber-950' : 'text-emerald-900',
                  ]"
                >
                  {{ missing.length }}
                </p>
              </div>
            </div>

            <!-- Full Range -->
            <div class="rounded-xl border border-slate-200 bg-slate-50 p-3.5 flex items-center gap-3">
              <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-slate-700 text-white shrink-0">
                <ArrowLeftRight class="w-4 h-4" />
              </div>
              <div class="min-w-0">
                <p class="text-[11px] font-semibold text-slate-600">نطاق الترقيم الكامل</p>
                <p v-if="serials.length > 0" class="text-sm font-extrabold text-slate-900 leading-tight mt-0.5">
                  من <span class="text-brand-700">{{ minSerial }}</span> إلى <span class="text-brand-700">{{ maxSerial }}</span>
                </p>
                <p v-else class="text-sm font-bold text-slate-400 leading-tight mt-0.5">لا توجد ملفات</p>
              </div>
            </div>
          </div>

          <!-- Clean State -->
          <div
            v-if="missing.length === 0"
            class="flex flex-col items-center justify-center rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-7 text-center"
          >
            <CheckCircle2 class="w-10 h-10 text-emerald-600 mb-2.5" />
            <h4 class="text-sm font-bold text-emerald-900">
              الترقيم سليم ومتسلسل بالكامل — لا توجد أرقام شاغرة
            </h4>
            <p class="text-xs text-emerald-700 mt-1">
              جميع أرقام الملفات متصلة في هذا الموسم ({{ seasonsStore.activeSeason?.name || 'الموسم النشط' }}).
            </p>
          </div>

          <!-- Vacant Serials List -->
          <div v-else class="space-y-4">
            <div class="rounded-xl border border-gold-300 bg-gold-50/70 p-4 space-y-3">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2 text-brand-900 font-bold text-xs">
                  <AlertTriangle class="w-4 h-4 text-gold-600" />
                  <span>انقر على أي رقم شاغر لملئه مباشرة بملف مستفيد جديد:</span>
                </div>

                <button
                  type="button"
                  @click="handleCopyMissing"
                  class="inline-flex items-center gap-1.5 rounded-lg border border-gold-400 bg-white hover:bg-gold-100/70 px-3 py-1.5 text-xs font-semibold text-brand-900 transition-colors"
                >
                  <Copy class="w-3.5 h-3.5 text-gold-600" />
                  <span>نسخ الأرقام الشاغرة</span>
                </button>
              </div>

              <div class="flex flex-wrap gap-2 max-h-48 overflow-y-auto pt-1">
                <button
                  v-for="num in missing"
                  :key="'m-' + num"
                  type="button"
                  @click="handleSelectSerial(num)"
                  :title="`إضافة مستفيد بالرقم ${num}`"
                  class="inline-flex items-center justify-center min-w-[2.5rem] rounded-lg border border-gold-400 bg-white hover:bg-brand-700 hover:border-brand-700 hover:text-white px-2.5 py-1.5 text-xs font-extrabold text-brand-900 shadow-sm transition-all cursor-pointer"
                >
                  {{ num }}
                </button>
              </div>
            </div>

            <!-- Prominent First Vacant Serial Action -->
            <button
              v-if="firstMissing !== null"
              type="button"
              @click="handleSelectSerial(firstMissing)"
              class="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-brand-700 hover:bg-brand-800 px-4 py-3 text-sm font-bold text-white shadow-sm transition-colors"
            >
              <UserPlus class="w-4 h-4 text-gold-400" />
              <span>+ إضافة مستفيد بالرقم الشاغر ({{ firstMissing }})</span>
            </button>
          </div>

          <!-- Duplicate Warning (kept for data integrity visibility) -->
          <div
            v-if="duplicates.length > 0"
            class="rounded-xl border border-rose-200 bg-rose-50 p-4"
          >
            <div class="flex items-center gap-2 text-rose-900 font-bold text-xs mb-2">
              <AlertTriangle class="w-4 h-4 text-rose-600" />
              <span>تنبيه: توجد أرقام مكررة ({{ duplicates.length }})</span>
            </div>
            <div class="flex flex-wrap gap-1.5 max-h-24 overflow-y-auto">
              <span
                v-for="num in duplicates"
                :key="'d-' + num"
                class="rounded-md bg-white border border-rose-300 px-2 py-0.5 text-xs font-bold text-rose-800"
              >
                {{ num }}
              </span>
            </div>
          </div>
        </template>
      </div>

      <!-- Footer -->
      <div class="flex items-center justify-between gap-2 px-6 py-3.5 border-t border-slate-200 bg-slate-50">
        <p class="text-[11px] text-slate-500">
          لا يتم تغيير أرقام الملفات الحالية حفاظاً على مطابقة الملفات الورقية.
        </p>

        <button
          type="button"
          @click="emit('close')"
          class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100 shrink-0"
        >
          إغلاق
        </button>
      </div>
    </div>
  </div>
</template>
