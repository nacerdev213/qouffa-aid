<script setup>
import { computed, reactive, ref, watch, onMounted } from 'vue'
import Swal from 'sweetalert2'
import { invoke } from '@tauri-apps/api/core'
import { Settings, Save, CalendarRange, ImagePlus, Trash2 } from 'lucide-vue-next'
import defaultAppIcon from '../assets/app-icon.png'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useFamiliesStore } from '../stores/familiesStore'
import AvatarCropModal from '../components/AvatarCropModal.vue'

const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()

const logoModalOpen = ref(false)
const logoPreview = ref('')

const form = reactive({
  org_name: '',
  license_number: '',
  wilaya: '',
  phone: '',
  email: '',
  address: '',
  logo_filename: '',
  header_lines: '',
  active_season_id: '',
})

const headerLinesPlaceholder = 'مديرية الشؤون الدينية والأوقاف\nمؤسسة المسجد\nمجلس سبل الخيرات\nفرع مسجد الإخلاص'

const parsedHeaderLines = computed(() =>
  String(form.header_lines || '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
)

async function loadLogoPreview(filename) {
  logoPreview.value = ''
  if (!filename) return
  const uri = await familiesStore.loadAvatar(filename)
  if (uri && form.logo_filename === filename) {
    logoPreview.value = uri
  }
}

function syncFromStore() {
  form.org_name = settingsStore.settings.org_name || ''
  form.license_number = settingsStore.settings.license_number || ''
  form.wilaya = settingsStore.settings.wilaya || ''
  form.phone = settingsStore.settings.phone || ''
  form.email = settingsStore.settings.email || ''
  form.address = settingsStore.settings.address || ''
  form.logo_filename = settingsStore.settings.logo_filename || ''
  form.header_lines = settingsStore.settings.header_lines || ''
  form.active_season_id = seasonsStore.activeSeasonId || settingsStore.settings.active_season_id || ''
  loadLogoPreview(form.logo_filename)
}

onMounted(syncFromStore)

watch(
  () => settingsStore.settings,
  () => syncFromStore(),
  { deep: true }
)

watch(
  () => seasonsStore.activeSeasonId,
  (val) => {
    if (val) form.active_season_id = val
  }
)

async function handleLogoSaved({ filename, dataUri }) {
  const prevLogo = settingsStore.settings.logo_filename || ''
  form.logo_filename = filename
  logoPreview.value = dataUri
  familiesStore.setAvatarCache(filename, dataUri)

  const res = await settingsStore.saveSettings({
    org_name: form.org_name.trim() || settingsStore.settings.org_name,
    license_number: form.license_number.trim(),
    wilaya: form.wilaya.trim(),
    phone: form.phone.trim(),
    email: form.email.trim(),
    address: form.address.trim(),
    logo_filename: filename,
    header_lines: form.header_lines.trim(),
    active_season_id: form.active_season_id || null,
  })

  if (res.ok) {
    if (prevLogo && prevLogo !== filename) {
      await invoke('delete_avatar', { filename: prevLogo }).catch(() => {})
      familiesStore.removeAvatarCache(prevLogo)
    }
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم تحديث شعار الجمعية بنجاح',
      showConfirmButton: false,
      timer: 2200,
    })
  }
}

async function handleRemoveLogo() {
  const prevLogo = form.logo_filename || settingsStore.settings.logo_filename || ''
  form.logo_filename = ''
  logoPreview.value = ''

  const res = await settingsStore.saveSettings({
    org_name: form.org_name.trim() || settingsStore.settings.org_name,
    license_number: form.license_number.trim(),
    wilaya: form.wilaya.trim(),
    phone: form.phone.trim(),
    email: form.email.trim(),
    address: form.address.trim(),
    logo_filename: '',
    header_lines: form.header_lines.trim(),
    active_season_id: form.active_season_id || null,
  })

  if (res.ok && prevLogo) {
    await invoke('delete_avatar', { filename: prevLogo }).catch(() => {})
    familiesStore.removeAvatarCache(prevLogo)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تمت إزالة شعار الجمعية',
      showConfirmButton: false,
      timer: 2200,
    })
  }
}

async function handleSave() {
  const orgName = form.org_name.trim()
  if (!orgName) {
    Swal.fire({
      icon: 'warning',
      title: 'حقل مطلوب',
      text: 'يرجى إدخال اسم الجمعية قبل الحفظ.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#047857',
    })
    return
  }

  const prevSeason = seasonsStore.activeSeasonId
  const res = await settingsStore.saveSettings({
    org_name: orgName,
    license_number: form.license_number.trim(),
    wilaya: form.wilaya.trim(),
    phone: form.phone.trim(),
    email: form.email.trim(),
    address: form.address.trim(),
    logo_filename: form.logo_filename,
    header_lines: form.header_lines.trim(),
    active_season_id: form.active_season_id || null,
  })

  if (res.ok) {
    if (form.active_season_id && form.active_season_id !== prevSeason) {
      await seasonsStore.setActiveSeason(form.active_season_id)
      await familiesStore.fetchFamilies(form.active_season_id)
    }
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: 'تم حفظ إعدادات الجمعية بنجاح',
      showConfirmButton: false,
      timer: 2400,
    })
  } else {
    Swal.fire({
      icon: 'error',
      title: 'تعذر حفظ الإعدادات',
      text: res.error || 'حدث خطأ غير متوقع.',
      confirmButtonText: 'حسناً',
      confirmButtonColor: '#e11d48',
    })
  }
}
</script>

<template>
  <section class="max-w-3xl space-y-5">
    <form
      @submit.prevent="handleSave"
      class="rounded-xl border border-slate-200 bg-white shadow-sm overflow-hidden"
    >
      <div class="flex items-center gap-3 px-6 py-4 border-b border-slate-200 bg-slate-50">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-brand-700 text-white">
          <Settings class="w-5 h-5" />
        </div>
        <div>
          <h2 class="text-sm sm:text-base font-bold text-slate-900">بيانات هوية الجمعية</h2>
          <p class="text-xs text-slate-500">
            تظهر هذه البيانات في الشريط الجانبي والترويسات الرسمية
          </p>
        </div>
      </div>

      <div class="p-6 space-y-4">
        <!-- Organization Logo -->
        <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-slate-200 bg-slate-50/70 p-4">
          <div class="flex items-center gap-3.5">
            <div class="h-16 w-16 rounded-xl border border-slate-200 bg-white overflow-hidden flex items-center justify-center shadow-sm shrink-0">
              <img
                :src="logoPreview || defaultAppIcon"
                alt="شعار الجمعية"
                class="h-full w-full rounded-xl object-cover shadow-sm"
              />
            </div>
            <div>
              <p class="text-xs font-bold text-slate-800">شعار الجمعية (WebP 1:1)</p>
              <p class="text-[11px] text-slate-500">يُحفظ محلياً بصيغة WebP ويُستخدم في الهوية الرسمية</p>
            </div>
          </div>

          <div class="flex items-center gap-2">
            <button
              type="button"
              @click="logoModalOpen = true"
              class="inline-flex items-center gap-1.5 rounded-lg border border-brand-200 bg-white hover:bg-brand-50 px-3.5 py-2 text-xs font-semibold text-brand-800 shadow-sm"
            >
              <ImagePlus class="w-4 h-4" />
              <span>{{ logoPreview ? 'تغيير الشعار' : 'رفع شعار' }}</span>
            </button>
            <button
              v-if="logoPreview || form.logo_filename"
              type="button"
              @click="handleRemoveLogo"
              class="inline-flex items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 hover:bg-rose-100 px-3 py-2 text-xs font-semibold text-rose-700"
            >
              <Trash2 class="w-4 h-4" />
              <span>إزالة</span>
            </button>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div class="sm:col-span-2">
            <label class="block text-xs font-bold text-slate-700 mb-1.5">
              اسم الجمعية <span class="text-rose-500">*</span>
            </label>
            <input
              v-model="form.org_name"
              type="text"
              required
              placeholder="جمعية البركة للتضامن والعمل الخيري"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">رقم الاعتماد</label>
            <input
              v-model="form.license_number"
              type="text"
              placeholder="مثال: 123 / 2024"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">الولاية</label>
            <input
              v-model="form.wilaya"
              type="text"
              placeholder="مثال: الجزائر العاصمة"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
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

          <div>
            <label class="block text-xs font-bold text-slate-700 mb-1.5">البريد الإلكتروني</label>
            <input
              v-model="form.email"
              type="email"
              dir="ltr"
              placeholder="contact@example.dz"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 text-right focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="sm:col-span-2">
            <label class="block text-xs font-bold text-slate-700 mb-1.5">العنوان</label>
            <input
              v-model="form.address"
              type="text"
              placeholder="الشارع، البلدية، الولاية"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            />
          </div>

          <div class="sm:col-span-2 space-y-2">
            <label class="block text-xs font-bold text-slate-700">
              أسطر الترويسة الرسمية للمطبوعات (سطر لكل وصف)
            </label>
            <textarea
              v-model="form.header_lines"
              rows="4"
              :placeholder="headerLinesPlaceholder"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 leading-relaxed focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
            ></textarea>
            <div class="rounded-lg border border-dashed border-slate-300 bg-slate-50 px-4 py-2.5">
              <p class="text-[11px] font-semibold text-slate-500 mb-1.5">
                معاينة يمين الترويسة عند الطباعة:
              </p>
              <div v-if="parsedHeaderLines.length > 0" class="inline-block text-center text-[11px] leading-[1.45] text-slate-900">
                <p
                  v-for="(line, index) in parsedHeaderLines"
                  :key="index"
                  :style="index === 0 ? 'font-weight: 700; text-decoration: underline;' : ''"
                >
                  {{ line }}
                </p>
              </div>
              <div v-else class="text-[11px] leading-[1.45] text-slate-600">
                <p class="font-bold text-slate-800">{{ form.org_name || 'الجمعية الخيرية' }}</p>
                <p v-if="form.license_number">رقم الاعتماد: {{ form.license_number }}</p>
                <p v-if="form.address">{{ form.address }}</p>
              </div>
            </div>
          </div>
        </div>

        <div class="pt-4 border-t border-slate-200">
          <div class="flex items-center gap-2 text-xs font-bold text-slate-800 mb-2">
            <CalendarRange class="w-4 h-4 text-brand-700" />
            <span>الموسم النشط</span>
          </div>
          <select
            v-model="form.active_season_id"
            class="w-full sm:w-80 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-900 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-600/20"
          >
            <option
              v-for="season in seasonsStore.seasons"
              :key="season.id"
              :value="season.id"
            >
              {{ season.name }}
            </option>
          </select>
        </div>
      </div>

      <div class="flex items-center justify-end px-6 py-4 border-t border-slate-200 bg-slate-50">
        <button
          type="submit"
          :disabled="settingsStore.saving"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-60 px-5 py-2 text-xs sm:text-sm font-semibold text-white shadow-sm"
        >
          <Save class="w-4 h-4" />
          <span>{{ settingsStore.saving ? 'جارٍ الحفظ...' : 'حفظ الإعدادات' }}</span>
        </button>
      </div>
    </form>

    <AvatarCropModal
      :open="logoModalOpen"
      entity-id="org_logo"
      title="قص شعار الجمعية (1:1)"
      @close="logoModalOpen = false"
      @saved="handleLogoSaved"
    />
  </section>
</template>
