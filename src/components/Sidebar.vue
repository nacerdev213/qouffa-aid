<script setup>
import { ref, watch } from 'vue'
import {
  LayoutDashboard,
  Users,
  ShoppingBasket,
  HeartHandshake,
  CalendarRange,
  Printer,
  ShieldCheck,
  Settings,
  HelpCircle,
  Code2,
  X,
} from 'lucide-vue-next'
import defaultAppIcon from '../assets/app-icon.png'
import { useAppStore } from '../stores/appStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useFamiliesStore } from '../stores/familiesStore'
import { useBasketsStore } from '../stores/basketsStore'

const appStore = useAppStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()
const basketsStore = useBasketsStore()
const emit = defineEmits(['open-help', 'open-developer'])

const orgLogoUri = ref('')

watch(
  () => settingsStore.settings.logo_filename,
  async (filename) => {
    orgLogoUri.value = ''
    if (!filename) return
    const uri = await familiesStore.loadAvatar(filename)
    if (uri && settingsStore.settings.logo_filename === filename) {
      orgLogoUri.value = uri
    }
  },
  { immediate: true }
)

async function handleSeasonChange(event) {
  const newId = event.target.value
  const res = await seasonsStore.setActiveSeason(newId)
  if (res.ok) {
    await familiesStore.fetchFamilies(newId)
    await basketsStore.fetchBasketTypes(newId)
  }
}

const iconMap = {
  LayoutDashboard,
  Users,
  ShoppingBasket,
  HeartHandshake,
  CalendarRange,
  Printer,
  ShieldCheck,
  Settings,
}
</script>

<template>
  <!-- Mobile backdrop -->
  <div
    v-if="appStore.sidebarOpen"
    @click="appStore.closeSidebar"
    class="fixed inset-0 z-30 bg-slate-900/50 backdrop-blur-[1px] lg:hidden"
  />

  <aside
    :class="[
      'fixed top-0 right-0 z-40 flex h-screen w-64 flex-col bg-brand-900 text-white shadow-xl transition-all duration-200 ease-out lg:static lg:translate-x-0 lg:shadow-none shrink-0',
      appStore.sidebarOpen ? 'translate-x-0' : 'translate-x-full',
      appStore.isSidebarCollapsed ? 'lg:w-20' : 'lg:w-64',
    ]"
  >
    <!-- Org logo & name header -->
    <div
      :class="[
        'flex items-center justify-between gap-3 py-4 border-b border-white/10 transition-all duration-200',
        appStore.isSidebarCollapsed ? 'px-4 lg:justify-center lg:px-2' : 'px-4',
      ]"
    >
      <div
        class="flex items-center gap-3 min-w-0"
        :title="appStore.isSidebarCollapsed ? (settingsStore.settings.org_name || 'جمعية البركة الخيرية') : undefined"
      >
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl overflow-hidden bg-brand-950 ring-1 ring-gold-400/35 shadow-sm">
          <img
            :src="orgLogoUri || defaultAppIcon"
            :alt="settingsStore.settings.org_name || 'شعار نظام توزيع القفة التضامنية'"
            class="h-full w-full rounded-xl object-cover shadow-sm"
          />
        </div>
        <div :class="['min-w-0', appStore.isSidebarCollapsed ? 'lg:hidden' : '']">
          <h2 class="text-xs sm:text-sm font-bold text-white leading-snug line-clamp-2">
            {{ settingsStore.settings.org_name || 'جمعية البركة الخيرية' }}
          </h2>
          <p class="text-[11px] text-emerald-200/80 truncate mt-0.5">نظام توزيع القفة التضامنية</p>
        </div>
      </div>

      <button
        type="button"
        @click="appStore.closeSidebar"
        class="lg:hidden rounded-lg p-1.5 text-emerald-100/80 hover:bg-white/10 hover:text-white"
        aria-label="إغلاق القائمة"
      >
        <X class="w-4 h-4" />
      </button>
    </div>

    <!-- Active season selector -->
    <div :class="['px-4 py-3 border-b border-white/10', appStore.isSidebarCollapsed ? 'lg:hidden' : '']">
      <label for="active-season-select" class="block text-[11px] font-semibold text-emerald-200/90 mb-1.5">
        الموسم النشط
      </label>
      <select
        id="active-season-select"
        :value="seasonsStore.activeSeasonId"
        @change="handleSeasonChange"
        class="w-full rounded-lg border border-white/15 bg-brand-800/90 px-3 py-2 text-xs font-semibold text-white focus:border-gold-400 focus:outline-none focus:ring-1 focus:ring-gold-400"
      >
        <option
          v-for="season in seasonsStore.seasons"
          :key="season.id"
          :value="season.id"
          class="bg-brand-900 text-white"
        >
          {{ season.name }}
        </option>
      </select>
    </div>

    <!-- Navigation links -->
    <nav class="flex-1 overflow-y-auto px-3 py-4 space-y-1" aria-label="التنقل الرئيسي">
      <button
        v-for="item in appStore.navItems"
        :key="item.id"
        type="button"
        @click="appStore.setView(item.id)"
        :title="appStore.isSidebarCollapsed ? item.label : undefined"
        :aria-label="item.label"
        :class="[
          'w-full flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-xs sm:text-sm font-semibold transition-all duration-200 text-right',
          appStore.isSidebarCollapsed ? 'lg:justify-center lg:px-0' : '',
          appStore.activeView === item.id
            ? 'bg-gold-500 text-brand-900 shadow-sm'
            : 'text-emerald-50/90 hover:bg-brand-800 hover:text-white',
        ]"
      >
        <component :is="iconMap[item.icon]" :class="['shrink-0', appStore.isSidebarCollapsed ? 'w-4 h-4 lg:w-5 lg:h-5' : 'w-4 h-4']" />
        <span :class="['truncate', appStore.isSidebarCollapsed ? 'lg:hidden' : '']">{{ item.label }}</span>
      </button>
    </nav>

    <!-- Help center (F1) & Developer info buttons -->
    <div class="p-3 border-t border-white/10 space-y-2">
      <button
        type="button"
        @click="emit('open-help')"
        :title="appStore.isSidebarCollapsed ? 'مركز المساعدة (F1)' : undefined"
        aria-label="مركز المساعدة"
        :class="[
          'w-full flex items-center justify-between rounded-xl bg-brand-800/80 hover:bg-brand-800 px-3.5 py-2.5 text-xs font-semibold text-emerald-50 transition-all duration-200 border border-white/10',
          appStore.isSidebarCollapsed ? 'lg:justify-center lg:px-0' : '',
        ]"
      >
        <span class="flex items-center gap-2.5">
          <HelpCircle :class="['text-gold-400 shrink-0', appStore.isSidebarCollapsed ? 'w-4 h-4 lg:w-5 lg:h-5' : 'w-4 h-4']" />
          <span :class="appStore.isSidebarCollapsed ? 'lg:hidden' : ''">مركز المساعدة</span>
        </span>
        <kbd
          :class="[
            'rounded bg-brand-900/80 px-1.5 py-0.5 text-[10px] font-bold text-gold-300 border border-white/10',
            appStore.isSidebarCollapsed ? 'lg:hidden' : '',
          ]"
        >
          F1
        </kbd>
      </button>

      <button
        type="button"
        @click="emit('open-developer')"
        :title="appStore.isSidebarCollapsed ? 'المطور والدعم الفني (v1.0.0)' : undefined"
        aria-label="المطور والدعم الفني"
        :class="[
          'w-full flex items-center justify-between rounded-xl bg-transparent hover:bg-white/10 px-3.5 py-2 text-xs font-semibold text-emerald-100/90 hover:text-white transition-all duration-200',
          appStore.isSidebarCollapsed ? 'lg:justify-center lg:px-0' : '',
        ]"
      >
        <span class="flex items-center gap-2.5">
          <Code2 :class="['text-emerald-300 shrink-0', appStore.isSidebarCollapsed ? 'w-4 h-4 lg:w-5 lg:h-5' : 'w-4 h-4']" />
          <span :class="appStore.isSidebarCollapsed ? 'lg:hidden' : ''">المطور والدعم الفني</span>
        </span>
        <span :class="['text-[10px] font-bold text-emerald-300/80', appStore.isSidebarCollapsed ? 'lg:hidden' : '']">v1.0.0</span>
      </button>
    </div>
  </aside>
</template>
