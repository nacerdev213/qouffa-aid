<script setup>
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Swal from 'sweetalert2'
import {
  ShieldCheck,
  Download,
  Upload,
  RotateCcw,
  Trash2,
  Lock,
  Eye,
  EyeOff,
  FileArchive,
  AlertTriangle,
} from 'lucide-vue-next'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useSocialCasesStore } from '../stores/socialCasesStore'
import { usePriorityTiersStore } from '../stores/priorityTiersStore'
import { useBasketsStore } from '../stores/basketsStore'
import { useFamiliesStore } from '../stores/familiesStore'

const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const basketsStore = useBasketsStore()
const familiesStore = useFamiliesStore()

const exportPassword = ref('')
const showExportPwd = ref(false)
const exporting = ref(false)

const importPassword = ref('')
const showImportPwd = ref(false)
const importFile = ref(null)
const importing = ref(false)
const fileInputRef = ref(null)

const restoringSafety = ref(false)
const resetting = ref(false)

async function reloadAllStores() {
  await settingsStore.fetchSettings()
  await seasonsStore.fetchSeasons()
  await socialCasesStore.fetchSocialCases()
  await priorityTiersStore.fetchPriorityTiers()
  if (seasonsStore.activeSeasonId) {
    await basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
    await familiesStore.fetchFamilies(seasonsStore.activeSeasonId)
  } else {
    basketsStore.basketTypes = []
    familiesStore.families = []
  }
}

async function handleExport() {
  exporting.value = true
  try {
    const pwd = exportPassword.value.trim() || null
    const content = await invoke('export_backup_bytes', { password: pwd })

    const blob = new Blob([content], { type: 'application/json;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const link = document.createElement('a')
    const dateStamp = new Date().toISOString().slice(0, 10)
    const suffix = pwd ? 'encrypted' : 'plain'
    link.href = url
    link.download = `qouffa-aid-backup-${dateStamp}-${suffix}.qaid`
    document.body.appendChild(link)
    link.click()
    link.remove()
    URL.revokeObjectURL(url)

    Swal.fire({
      icon: 'success',
      title: 'تم تصدير النسخة الاحتياطية',
      text: pwd
        ? 'تم حفظ ملف (.qaid) مشفّراً بخوارزمية AES-256-GCM ومزوداً ببصمة SHA-256. احتفظ بكلمة المرور في مكان آمن.'
        : 'تم حفظ ملف (.qaid) مع بصمة تحقق SHA-256.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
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

function handleFileChange(event) {
  const file = event.target.files?.[0] || null
  importFile.value = file
}

async function handleImport() {
  if (!importFile.value) {
    Swal.fire({
      icon: 'warning',
      title: 'يرجى اختيار ملف أولاً',
      text: 'اختر ملف نسخة احتياطية بصيغة .qaid أو .json.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'تأكيد استرجاع النسخة الاحتياطية',
    text: 'سيتم حفظ نسخة وقائية تلقائية من بياناتك الحالية، ثم استبدال القاعدة ببيانات الملف المختار. هل تريد المتابعة؟',
    showCancelButton: true,
    confirmButtonText: 'نعم، استرجع الآن',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#047857',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  importing.value = true
  try {
    const content = await importFile.value.text()
    const pwd = importPassword.value.trim() || null
    const msg = await invoke('import_backup_bytes', { content, password: pwd })

    await reloadAllStores()
    importFile.value = null
    importPassword.value = ''
    if (fileInputRef.value) fileInputRef.value.value = ''

    Swal.fire({
      icon: 'success',
      title: 'تم الاسترجاع بنجاح',
      text: msg,
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'فشل استرجاع النسخة الاحتياطية',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    importing.value = false
  }
}

async function handleRestoreSafety() {
  const confirm = await Swal.fire({
    icon: 'question',
    title: 'استرجاع النسخة الوقائية',
    text: 'هل تريد العودة إلى آخر نسخة وقائية تلقائية (qouffa_aid.db.safety_backup)؟',
    showCancelButton: true,
    confirmButtonText: 'نعم، استرجع',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#0284c7',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  restoringSafety.value = true
  try {
    const msg = await invoke('restore_safety_backup')
    await reloadAllStores()
    Swal.fire({
      icon: 'success',
      title: 'تم استرجاع النسخة الوقائية',
      text: msg,
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذر الاسترجاع',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    restoringSafety.value = false
  }
}

async function handleFactoryReset() {
  const confirm = await Swal.fire({
    icon: 'warning',
    title: 'إعادة ضبط المصنع الآمنة',
    html: 'سيتم <strong>مسح جميع الأسر والمواسم الحالية</strong> وإعادة المنظومة لحالتها الافتراضية.<br/><br/>سيتم تلقائياً حفظ نسخة وقائية من بياناتك السابقة قبل الحذف.',
    showCancelButton: true,
    confirmButtonText: 'نعم، أعد ضبط المصنع',
    cancelButtonText: 'إلغاء',
    confirmButtonColor: '#e11d48',
    cancelButtonColor: '#64748b',
  })

  if (!confirm.isConfirmed) return

  resetting.value = true
  try {
    const msg = await invoke('factory_reset')
    await reloadAllStores()
    Swal.fire({
      icon: 'success',
      title: 'تمت إعادة الضبط',
      text: msg,
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
  } catch (err) {
    Swal.fire({
      icon: 'error',
      title: 'تعذرت إعادة الضبط',
      text: String(err),
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  } finally {
    resetting.value = false
  }
}
</script>

<template>
  <section class="space-y-5 max-w-5xl">
    <!-- Header Banner -->
    <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-wrap items-center gap-3">
      <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100 shrink-0">
        <ShieldCheck class="w-6 h-6" />
      </div>
      <div>
        <h2 class="text-sm sm:text-base font-bold text-slate-900">النسخ الاحتياطي المشفر والأمان المحلي</h2>
        <p class="text-xs text-slate-500">
          تشفير محلي 100% بخوارزمية <strong class="text-slate-700">AES-256-GCM</strong> مع اشتقاق مفاتيح
          <strong class="text-slate-700">PBKDF2-HMAC-SHA256</strong> (100,000 تكرار) والتحقق من بصمة
          <strong class="text-slate-700">SHA-256</strong> قبل أي استرجاع.
        </p>
      </div>
    </div>

    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <!-- Export Card -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col gap-4">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-emerald-50 text-emerald-700 border border-emerald-200">
            <Download class="w-4 h-4" />
          </div>
          <div>
            <h3 class="text-sm font-bold text-slate-900">تصدير نسخة احتياطية (.qaid)</h3>
            <p class="text-[11px] text-slate-500">لقطة كاملة لجميع الإعدادات والمواسم والحالات والأسر.</p>
          </div>
        </div>

        <div class="space-y-1.5">
          <label class="text-xs font-semibold text-slate-700 flex items-center gap-1.5">
            <Lock class="w-3.5 h-3.5 text-slate-500" />
            <span>كلمة مرور التشفير (اختياري — يُنصح بها)</span>
          </label>
          <div class="relative">
            <input
              v-model="exportPassword"
              :type="showExportPwd ? 'text' : 'password'"
              placeholder="اتركه فارغاً لنسخة غير مشفّرة..."
              class="w-full rounded-lg border border-slate-300 pl-10 pr-3 py-2 text-xs sm:text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
            <button
              type="button"
              @click="showExportPwd = !showExportPwd"
              class="absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-600"
              :title="showExportPwd ? 'إخفاء' : 'إظهار'"
            >
              <EyeOff v-if="showExportPwd" class="w-4 h-4" />
              <Eye v-else class="w-4 h-4" />
            </button>
          </div>
          <p class="text-[11px] text-slate-500">
            عند فقدان كلمة المرور لا يمكن استرجاع النسخة المشفرة بأي طريقة.
          </p>
        </div>

        <button
          type="button"
          @click="handleExport"
          :disabled="exporting"
          class="mt-auto w-full inline-flex items-center justify-center gap-2 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
        >
          <Download class="w-4 h-4" />
          <span>{{ exporting ? 'جارٍ إنشاء النسخة...' : 'تصدير وتحميل ملف .qaid' }}</span>
        </button>
      </div>

      <!-- Import Card -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col gap-4">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-sky-50 text-sky-700 border border-sky-200">
            <Upload class="w-4 h-4" />
          </div>
          <div>
            <h3 class="text-sm font-bold text-slate-900">استرجاع نسخة احتياطية</h3>
            <p class="text-[11px] text-slate-500">يدعم ملفات <code class="font-mono">.qaid</code> و <code class="font-mono">.json</code>.</p>
          </div>
        </div>

        <div class="space-y-3">
          <div class="space-y-1.5">
            <label class="text-xs font-semibold text-slate-700 flex items-center gap-1.5">
              <FileArchive class="w-3.5 h-3.5 text-slate-500" />
              <span>ملف النسخة الاحتياطية</span>
            </label>
            <input
              ref="fileInputRef"
              type="file"
              accept=".qaid,.json,application/json"
              @change="handleFileChange"
              class="block w-full text-xs text-slate-600 file:ml-3 file:rounded-lg file:border file:border-slate-300 file:bg-slate-50 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-slate-700 hover:file:bg-slate-100 cursor-pointer"
            />
          </div>

          <div class="space-y-1.5">
            <label class="text-xs font-semibold text-slate-700 flex items-center gap-1.5">
              <Lock class="w-3.5 h-3.5 text-slate-500" />
              <span>كلمة المرور (إن كانت النسخة مشفّرة)</span>
            </label>
            <div class="relative">
              <input
                v-model="importPassword"
                :type="showImportPwd ? 'text' : 'password'"
                placeholder="أدخل كلمة مرور الملف المشفر..."
                class="w-full rounded-lg border border-slate-300 pl-10 pr-3 py-2 text-xs sm:text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
              />
              <button
                type="button"
                @click="showImportPwd = !showImportPwd"
                class="absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-600"
                :title="showImportPwd ? 'إخفاء' : 'إظهار'"
              >
                <EyeOff v-if="showImportPwd" class="w-4 h-4" />
                <Eye v-else class="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>

        <button
          type="button"
          @click="handleImport"
          :disabled="importing || !importFile"
          class="mt-auto w-full inline-flex items-center justify-center gap-2 rounded-lg bg-sky-700 hover:bg-sky-800 disabled:opacity-60 px-4 py-2.5 text-xs font-bold text-white shadow-sm transition-colors"
        >
          <Upload class="w-4 h-4" />
          <span>{{ importing ? 'جارٍ التحقق والاسترجاع...' : 'استرجاع البيانات الآن' }}</span>
        </button>
      </div>
    </div>

    <!-- Recovery & Factory Reset -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm flex flex-col justify-between gap-4">
        <div class="space-y-1.5">
          <div class="flex items-center gap-2 text-slate-900">
            <RotateCcw class="w-4 h-4 text-sky-700" />
            <h3 class="text-sm font-bold">استرجاع النسخة الوقائية التلقائية</h3>
          </div>
          <p class="text-xs text-slate-500 leading-relaxed">
            قبل أي استرجاع أو إعادة ضبط، تحفظ المنظومة تلقائياً نسخة أمان باسم
            <code class="font-mono text-[11px] bg-slate-100 px-1 rounded">qouffa_aid.db.safety_backup</code>.
          </p>
        </div>

        <button
          type="button"
          @click="handleRestoreSafety"
          :disabled="restoringSafety"
          class="w-full inline-flex items-center justify-center gap-2 rounded-lg border border-sky-300 bg-sky-50 hover:bg-sky-100 disabled:opacity-60 px-4 py-2 text-xs font-bold text-sky-800 transition-colors"
        >
          <RotateCcw class="w-4 h-4" />
          <span>{{ restoringSafety ? 'جارٍ الاسترجاع...' : 'استرجاع آخر نسخة وقائية' }}</span>
        </button>
      </div>

      <div class="rounded-xl border border-rose-200 bg-rose-50/40 p-5 shadow-sm flex flex-col justify-between gap-4">
        <div class="space-y-1.5">
          <div class="flex items-center gap-2 text-rose-800">
            <AlertTriangle class="w-4 h-4" />
            <h3 class="text-sm font-bold">إعادة ضبط المصنع الآمنة</h3>
          </div>
          <p class="text-xs text-rose-700/90 leading-relaxed">
            يحفظ نسخة وقائية أولاً ثم يعيد القاعدة للوضع الافتراضي (موسم افتراضي + الحالات الاجتماعية + إعدادات الجمعية الافتراضية).
          </p>
        </div>

        <button
          type="button"
          @click="handleFactoryReset"
          :disabled="resetting"
          class="w-full inline-flex items-center justify-center gap-2 rounded-lg bg-rose-600 hover:bg-rose-700 disabled:opacity-60 px-4 py-2 text-xs font-bold text-white shadow-sm transition-colors"
        >
          <Trash2 class="w-4 h-4" />
          <span>{{ resetting ? 'جارٍ إعادة الضبط...' : 'إعادة ضبط المصنع' }}</span>
        </button>
      </div>
    </div>
  </section>
</template>
