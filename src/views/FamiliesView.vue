<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import Swal from 'sweetalert2'
import {
  Search,
  CheckCircle2,
  Clock,
  Pencil,
  Trash2,
  Users,
  RotateCcw,
  UserPlus,
  FileSpreadsheet,
  Download,
  Printer,
} from 'lucide-vue-next'
import { useFamiliesStore } from '../stores/familiesStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import {
  calculatePriorityScore,
  getPriorityTier,
  getCaseColorMeta,
  PRIORITY_TIERS,
} from '../utils/scoring'
import { exportFamiliesToExcel } from '../utils/excel'
import FamilyFormModal from '../components/FamilyFormModal.vue'
import ImportExcelModal from '../components/ImportExcelModal.vue'
import FamilyFormPrint from '../components/print/FamilyFormPrint.vue'
import DistributionRegisterPrint from '../components/print/DistributionRegisterPrint.vue'

const familiesStore = useFamiliesStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()

const selectedIds = ref([])
const modalOpen = ref(false)
const importModalOpen = ref(false)
const editingFamily = ref(null)
const exporting = ref(false)

// Print state
const printMode = ref('list') // list | single
const printFamily = ref(null)
const printAvatarDataUri = ref('')
const printLogoDataUri = ref('')

async function ensurePrintLogo() {
  const filename = settingsStore.settings.logo_filename
  if (filename) {
    printLogoDataUri.value = (await familiesStore.loadAvatar(filename)) || ''
  } else {
    printLogoDataUri.value = ''
  }
}

async function handlePrintList() {
  if (filtered.value.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للطباعة',
      text: 'القائمة الحالية فارغة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  printMode.value = 'list'
  await ensurePrintLogo()
  await nextTick()
  window.print()
}

async function handlePrintSingle(fam) {
  printFamily.value = fam
  printMode.value = 'single'
  await ensurePrintLogo()
  if (fam.avatar_filename) {
    printAvatarDataUri.value =
      familiesStore.avatarCache[fam.avatar_filename] ||
      (await familiesStore.loadAvatar(fam.avatar_filename)) ||
      ''
  } else {
    printAvatarDataUri.value = ''
  }
  await nextTick()
  window.print()
}

const STATUS_META = {
  pending: { label: 'قيد الانتظار', cls: 'bg-amber-50 text-amber-800 border-amber-200' },
  delivered: { label: 'تم التسليم', cls: 'bg-emerald-50 text-emerald-800 border-emerald-200' },
  postponed: { label: 'مؤجل', cls: 'bg-sky-50 text-sky-800 border-sky-200' },
  rejected: { label: 'مرفوض', cls: 'bg-rose-50 text-rose-800 border-rose-200' },
}

function getStatusMeta(status) {
  return STATUS_META[status] || STATUS_META.pending
}

function getScore(fam) {
  return calculatePriorityScore(fam, socialCasesStore.cases)
}

function getTier(fam) {
  return getPriorityTier(getScore(fam))
}

function getFamilyCases(fam) {
  if (!Array.isArray(fam.case_ids) || fam.case_ids.length === 0) return []
  return fam.case_ids
    .map((id) => socialCasesStore.casesById.get(id))
    .filter(Boolean)
}

function getInitial(name) {
  const n = (name || '').trim()
  return n ? n[0] : 'أ'
}

const filtered = computed(() => familiesStore.filteredFamilies)

// Lazily fetch WebP avatars for visible rows
watch(
  filtered,
  (rows) => {
    for (const fam of rows) {
      if (fam.avatar_filename && !familiesStore.avatarCache[fam.avatar_filename]) {
        familiesStore.loadAvatar(fam.avatar_filename)
      }
    }
  },
  { immediate: true }
)

const allVisibleSelected = computed(() => {
  if (filtered.value.length === 0) return false
  return filtered.value.every((f) => selectedIds.value.includes(f.id))
})

function toggleSelectAll() {
  if (allVisibleSelected.value) {
    const visibleSet = new Set(filtered.value.map((f) => f.id))
    selectedIds.value = selectedIds.value.filter((id) => !visibleSet.has(id))
  } else {
    const set = new Set(selectedIds.value)
    for (const f of filtered.value) set.add(f.id)
    selectedIds.value = Array.from(set)
  }
}

function toggleRow(id) {
  const idx = selectedIds.value.indexOf(id)
  if (idx >= 0) {
    selectedIds.value.splice(idx, 1)
  } else {
    selectedIds.value.push(id)
  }
}

watch(
  () => seasonsStore.activeSeasonId,
  () => {
    selectedIds.value = []
  }
)

function openAdd() {
  editingFamily.value = null
  modalOpen.value = true
}

function openEdit(fam) {
  editingFamily.value = fam
  modalOpen.value = true
}

async function handleToggleStatus(fam) {
  const nextStatus = fam.distribution_status === 'delivered' ? 'pending' : 'delivered'
  const res = await familiesStore.bulkUpdateStatus([fam.id], nextStatus)
  if (!res.ok) {
    Swal.fire({
      icon: 'error',
      title: 'خطأ في تحديث الحالة',
      text: res.error || 'تعذر تغيير حالة التسليم.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

async function handleBulkStatus(status) {
  if (selectedIds.value.length === 0) return
  const label = status === 'delivered' ? 'تم التسليم' : 'قيد الانتظار'
  const res = await familiesStore.bulkUpdateStatus([...selectedIds.value], status)
  if (res.ok) {
    selectedIds.value = []
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تحديث ${res.count} أسرة إلى "${label}"`,
      showConfirmButton: false,
      timer: 2500,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التحديث الجماعي',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}

async function handleDelete(fam) {
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد حذف الأسرة',
    text: `هل أنت متأكد من حذف ملف الأسرة رقم ${fam.serial} (${fam.full_name})؟ لا يمكن التراجع عن هذا الإجراء.`,
    showCancelButton: true,
    confirmButtonText: 'نعم، احذف',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  const res = await familiesStore.deleteFamily(fam.id)
  if (res.ok) {
    selectedIds.value = selectedIds.value.filter((id) => id !== fam.id)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حذف ملف الأسرة',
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

function handleSaved() {
  Swal.fire({
    toast: true,
    position: 'top-start',
    icon: 'success',
    title: 'تم حفظ بيانات الأسرة بنجاح',
    showConfirmButton: false,
    timer: 2200,
  })
}

async function handleExportExcel() {
  if (filtered.value.length === 0) {
    Swal.fire({
      icon: 'info',
      title: 'لا توجد بيانات للتصدير',
      text: 'القائمة الحالية فارغة.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }
  exporting.value = true
  try {
    await exportFamiliesToExcel(
      filtered.value,
      socialCasesStore.cases,
      seasonsStore.activeSeason?.name || ''
    )
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم تصدير ${filtered.value.length} أسرة إلى Excel`,
      showConfirmButton: false,
      timer: 2200,
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر التصدير',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    exporting.value = false
  }
}
</script>

<template>
  <div>
  <section class="no-print space-y-4">
    <!-- Filter & Search Bar -->
    <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm space-y-3">
      <div class="grid grid-cols-1 md:grid-cols-12 gap-2.5">
        <!-- Live Search -->
        <div class="md:col-span-4 relative">
          <Search class="w-4 h-4 text-slate-400 absolute right-3 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="familiesStore.searchQuery"
            type="text"
            placeholder="بحث بالاسم، رقم الملف، بطاقة التعريف، الهاتف، أو الحي..."
            class="w-full rounded-lg border border-slate-300 pr-9 pl-3 py-2 text-xs sm:text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
          />
        </div>

        <!-- Neighborhood Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.neighborhoodFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الأحياء</option>
            <option v-for="hood in familiesStore.neighborhoods" :key="hood" :value="hood">
              {{ hood }}
            </option>
          </select>
        </div>

        <!-- Social Case Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.socialCaseFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الحالات الاجتماعية</option>
            <option v-for="c in socialCasesStore.cases" :key="c.id" :value="c.id">
              {{ c.name }}
            </option>
          </select>
        </div>

        <!-- Priority Tier Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.priorityTierFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع الفئات</option>
            <option v-for="tier in PRIORITY_TIERS" :key="tier.code" :value="tier.code">
              {{ tier.label }}
            </option>
          </select>
        </div>

        <!-- Status Filter -->
        <div class="md:col-span-2">
          <select
            v-model="familiesStore.statusFilter"
            class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-brand-600 focus:outline-none"
          >
            <option value="all">جميع حالات التسليم</option>
            <option value="pending">قيد الانتظار</option>
            <option value="delivered">تم التسليم</option>
            <option value="postponed">مؤجل</option>
            <option value="rejected">مرفوض</option>
          </select>
        </div>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500 pt-1">
        <div class="flex flex-wrap items-center gap-3">
          <span>
            إجمالي النتائج: <strong class="text-slate-900">{{ filtered.length }}</strong> من أصل
            <strong class="text-slate-900">{{ familiesStore.families.length }}</strong> أسرة
          </span>

          <select
            v-model="familiesStore.sortBy"
            class="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-semibold text-slate-700 focus:border-brand-600 focus:outline-none"
          >
            <option value="serial_asc">الترتيب: رقم الملف (تصاعدي)</option>
            <option value="serial_desc">الترتيب: رقم الملف (تنازلي)</option>
            <option value="priority_desc">الترتيب: نقاط الأولوية (الأعلى أولاً)</option>
            <option value="name_asc">الترتيب: الاسم (أ-ي)</option>
            <option value="members_desc">الترتيب: عدد الأفراد (الأكثر)</option>
          </select>

          <button
            type="button"
            @click="familiesStore.resetFilters"
            title="إعادة ضبط التصفية"
            class="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 px-2.5 py-1 text-xs font-semibold text-slate-700"
          >
            <RotateCcw class="w-3.5 h-3.5" />
            <span>ضبط</span>
          </button>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            @click="importModalOpen = true"
            class="inline-flex items-center gap-1.5 rounded-lg border border-brand-300 bg-white hover:bg-brand-50 px-3 py-1.5 text-xs font-semibold text-brand-800 transition-colors"
          >
            <FileSpreadsheet class="w-3.5 h-3.5" />
            <span>استيراد Excel</span>
          </button>

          <button
            type="button"
            @click="handleExportExcel"
            :disabled="exporting"
            class="inline-flex items-center gap-1.5 rounded-lg border border-emerald-300 bg-emerald-50 hover:bg-emerald-100 disabled:opacity-60 px-3 py-1.5 text-xs font-semibold text-emerald-800 transition-colors"
          >
            <Download class="w-3.5 h-3.5" />
            <span>{{ exporting ? 'جارٍ التصدير...' : 'تصدير Excel' }}</span>
          </button>

          <button
            type="button"
            @click="handlePrintList"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-semibold text-slate-800 transition-colors"
          >
            <Printer class="w-3.5 h-3.5" />
            <span>طباعة القائمة</span>
          </button>

          <button
            type="button"
            @click="openAdd"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3 py-1.5 text-xs font-semibold text-white shadow-sm"
          >
            <UserPlus class="w-3.5 h-3.5" />
            <span>إضافة أسرة</span>
          </button>
        </div>
      </div>
    </div>

    <!-- Bulk Actions Bar -->
    <div
      v-if="selectedIds.length > 0"
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-brand-200 bg-brand-50 px-4 py-3 shadow-sm"
    >
      <span class="text-xs sm:text-sm font-bold text-brand-900">
        تم تحديد {{ selectedIds.length }} أسرة
      </span>
      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          @click="handleBulkStatus('delivered')"
          class="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-700 px-3.5 py-1.5 text-xs font-semibold text-white shadow-sm"
        >
          <CheckCircle2 class="w-3.5 h-3.5" />
          <span>تحديد كـ تم التسليم</span>
        </button>
        <button
          type="button"
          @click="handleBulkStatus('pending')"
          class="inline-flex items-center gap-1.5 rounded-lg border border-amber-300 bg-amber-50 hover:bg-amber-100 px-3.5 py-1.5 text-xs font-semibold text-amber-800"
        >
          <Clock class="w-3.5 h-3.5" />
          <span>إرجاع لقيد الانتظار</span>
        </button>
      </div>
    </div>

    <!-- Table Card -->
    <div class="rounded-xl border border-slate-200 bg-white shadow-sm overflow-hidden">
      <div v-if="familiesStore.loading" class="p-10 text-center text-xs font-semibold text-slate-500">
        جارٍ تحميل سجل الأسر...
      </div>

      <div v-else-if="filtered.length === 0" class="p-10 text-center">
        <div class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-slate-100 text-slate-400">
          <Users class="w-6 h-6" />
        </div>
        <h3 class="text-sm font-bold text-slate-900 mb-1">لا توجد أسر مطابقة</h3>
        <p class="text-xs text-slate-500">
          {{ familiesStore.families.length === 0 ? 'ابدأ بإضافة أول أسرة في هذا الموسم.' : 'جرّب تعديل عبارات البحث أو التصفية.' }}
        </p>
      </div>

      <div v-else class="overflow-x-auto">
        <table class="w-full text-right text-xs sm:text-sm">
          <thead class="bg-slate-50 border-b border-slate-200 text-slate-600 font-bold">
            <tr>
              <th class="px-3 py-3 w-10 text-center">
                <input
                  type="checkbox"
                  :checked="allVisibleSelected"
                  @change="toggleSelectAll"
                  class="rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                  aria-label="تحديد الكل"
                />
              </th>
              <th class="px-3 py-3 w-16">الملف</th>
              <th class="px-3 py-3">رب الأسرة والحالات الاجتماعية</th>
              <th class="px-3 py-3">الهاتف</th>
              <th class="px-3 py-3">الحي</th>
              <th class="px-3 py-3 w-16 text-center">الأفراد</th>
              <th class="px-3 py-3 w-36 text-center">النقاط والفئة</th>
              <th class="px-3 py-3 w-28 text-center">الحالة</th>
              <th class="px-3 py-3 w-32 text-center">الإجراءات</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr
              v-for="fam in filtered"
              :key="fam.id"
              :class="[
                'transition-colors hover:bg-slate-50/80',
                selectedIds.includes(fam.id) ? 'bg-brand-50/40' : '',
              ]"
            >
              <td class="px-3 py-3 text-center">
                <input
                  type="checkbox"
                  :checked="selectedIds.includes(fam.id)"
                  @change="toggleRow(fam.id)"
                  class="rounded border-slate-300 text-brand-700 focus:ring-brand-600"
                />
              </td>
              <td class="px-3 py-3 font-bold text-brand-800">#{{ fam.serial }}</td>
              <td class="px-3 py-3">
                <div class="flex items-center gap-3">
                  <div
                    class="h-9 w-9 rounded-full border border-slate-200 overflow-hidden bg-brand-50 text-brand-800 flex items-center justify-center text-xs font-extrabold shrink-0"
                  >
                    <img
                      v-if="fam.avatar_filename && familiesStore.avatarCache[fam.avatar_filename]"
                      :src="familiesStore.avatarCache[fam.avatar_filename]"
                      :alt="fam.full_name"
                      class="h-full w-full object-cover"
                    />
                    <span v-else>{{ getInitial(fam.full_name) }}</span>
                  </div>
                  <div class="min-w-0 space-y-1">
                    <p class="font-semibold text-slate-900 truncate">{{ fam.full_name }}</p>
                    <div
                      v-if="getFamilyCases(fam).length > 0"
                      class="flex flex-wrap items-center gap-1"
                    >
                      <span
                        v-for="c in getFamilyCases(fam)"
                        :key="c.id"
                        :class="[
                          'inline-flex items-center rounded-full border px-2 py-0.5 text-[10px] font-bold',
                          getCaseColorMeta(c.color).badge,
                        ]"
                      >
                        {{ c.name }}
                      </span>
                    </div>
                  </div>
                </div>
              </td>
              <td class="px-3 py-3 text-slate-600 font-mono text-xs" dir="ltr">
                {{ fam.phone || '—' }}
              </td>
              <td class="px-3 py-3 text-slate-700">{{ fam.neighborhood }}</td>
              <td class="px-3 py-3 text-center font-bold text-slate-800">{{ fam.members_count }}</td>
              <td class="px-3 py-3 text-center">
                <div class="flex flex-col items-center gap-1">
                  <span class="text-sm font-extrabold text-slate-900">{{ getScore(fam) }} نقطة</span>
                  <span
                    :class="[
                      'inline-flex items-center rounded-full border px-2 py-0.5 text-[10px] font-bold whitespace-nowrap',
                      getTier(fam).badgeClass,
                    ]"
                  >
                    {{ getTier(fam).label }}
                  </span>
                </div>
              </td>
              <td class="px-3 py-3 text-center">
                <span
                  :class="[
                    'inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-bold whitespace-nowrap',
                    getStatusMeta(fam.distribution_status).cls,
                  ]"
                >
                  {{ getStatusMeta(fam.distribution_status).label }}
                </span>
              </td>
              <td class="px-3 py-3">
                <div class="flex items-center justify-center gap-1">
                  <button
                    type="button"
                    @click="handleToggleStatus(fam)"
                    :title="fam.distribution_status === 'delivered' ? 'إرجاع لقيد الانتظار' : 'تحديد كـ تم التسليم'"
                    :class="[
                      'rounded-lg p-1.5 transition-colors',
                      fam.distribution_status === 'delivered'
                        ? 'text-amber-600 hover:bg-amber-50'
                        : 'text-emerald-600 hover:bg-emerald-50',
                    ]"
                  >
                    <Clock v-if="fam.distribution_status === 'delivered'" class="w-4 h-4" />
                    <CheckCircle2 v-else class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="handlePrintSingle(fam)"
                    title="طباعة استمارة فردية"
                    class="rounded-lg p-1.5 text-slate-600 hover:bg-slate-100 hover:text-slate-900 transition-colors"
                  >
                    <Printer class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="openEdit(fam)"
                    title="تعديل"
                    class="rounded-lg p-1.5 text-slate-600 hover:bg-slate-100 hover:text-brand-700 transition-colors"
                  >
                    <Pencil class="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    @click="handleDelete(fam)"
                    title="حذف"
                    class="rounded-lg p-1.5 text-rose-600 hover:bg-rose-50 transition-colors"
                  >
                    <Trash2 class="w-4 h-4" />
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <FamilyFormModal
      :open="modalOpen"
      :family="editingFamily"
      @close="modalOpen = false"
      @saved="handleSaved"
    />

    <ImportExcelModal
      :open="importModalOpen"
      @close="importModalOpen = false"
    />
  </section>

  <!-- Print-only Area -->
  <div id="print-area" class="print-only">
    <FamilyFormPrint
      v-if="printMode === 'single' && printFamily"
      :family="printFamily"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :avatar-data-uri="printAvatarDataUri"
      :logo-data-uri="printLogoDataUri"
    />

    <DistributionRegisterPrint
      v-else
      :families="filtered"
      title="محضر تسليم قفة رمضان — قائمة مصفّاة"
      :subtitle="`عدد الأسر المدرجة: ${filtered.length} أسرة`"
      :settings="settingsStore.settings"
      :season-name="seasonsStore.activeSeason?.name || ''"
      :social-cases="socialCasesStore.cases"
      :logo-data-uri="printLogoDataUri"
    />
  </div>
  </div>
</template>
