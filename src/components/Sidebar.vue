<script setup>
import {
  LayoutDashboard,
  Users,
  HeartHandshake,
  CalendarRange,
  Printer,
  ShieldCheck,
  Settings,
  HelpCircle,
  Code2,
  MoonStar,
  X,
} from 'lucide-vue-next'
import { useAppStore } from '../stores/appStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useSeasonsStore } from '../stores/seasonsStore'
import { useFamiliesStore } from '../stores/familiesStore'

const appStore = useAppStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()
const emit = defineEmits(['open-help', 'open-developer'])

async function handleSeasonChange(event) {
  const newId = event.target.value
  const res = await seasonsStore.setActiveSeason(newId)
  if (res.ok) {
    await familiesStore.fetchFamilies(newId)
  }
}

const iconMap = {
  LayoutDashboard,
  Users,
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
      'fixed top-0 right-0 z-40 flex h-screen w-64 flex-col bg-brand-900 text-white shadow-xl transition-transform duration-200 ease-out lg:static lg:translate-x-0 lg:shadow-none shrink-0',
      appStore.sidebarOpen ? 'translate-x-0' : 'translate-x-full',
    ]"
  >
    <!-- Org logo & name header -->
    <div class="flex items-center justify-between gap-3 px-4 py-5 border-b border-white/10">
      <div class="flex items-center gap-3 min-w-0">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-gold-400 to-gold-600 text-brand-900 shadow-sm">
          <MoonStar class="w-5 h-5" />
        </div>
        <div class="min-w-0">
          <h2 class="text-sm font-bold text-white truncate">
            {{ settingsStore.settings.org_name || 'جمعية البركة الخيرية' }}
          </h2>
          <p class="text-[11px] text-emerald-200/80 truncate">منظومة قفة رمضان</p>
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
    <div class="px-4 py-3 border-b border-white/10">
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
        :class="[
          'w-full flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-xs sm:text-sm font-semibold transition-colors text-right',
          appStore.activeView === item.id
            ? 'bg-gold-500 text-brand-900 shadow-sm'
            : 'text-emerald-50/90 hover:bg-brand-800 hover:text-white',
        ]"
      >
        <component :is="iconMap[item.icon]" class="w-4 h-4 shrink-0" />
        <span class="truncate">{{ item.label }}</span>
      </button>
    </nav>

    <!-- Help center (F1) & Developer info buttons -->
    <div class="p-3 border-t border-white/10 space-y-2">
      <button
        type="button"
        @click="emit('open-help')"
        class="w-full flex items-center justify-between rounded-xl bg-brand-800/80 hover:bg-brand-800 px-3.5 py-2.5 text-xs font-semibold text-emerald-50 transition-colors border border-white/10"
      >
        <span class="flex items-center gap-2.5">
          <HelpCircle class="w-4 h-4 text-gold-400" />
          <span>مركز المساعدة</span>
        </span>
        <kbd class="rounded bg-brand-900/80 px-1.5 py-0.5 text-[10px] font-bold text-gold-300 border border-white/10">
          F1
        </kbd>
      </button>

      <button
        type="button"
        @click="emit('open-developer')"
        class="w-full flex items-center justify-between rounded-xl bg-transparent hover:bg-white/10 px-3.5 py-2 text-xs font-semibold text-emerald-100/90 hover:text-white transition-colors"
      >
        <span class="flex items-center gap-2.5">
          <Code2 class="w-4 h-4 text-emerald-300" />
          <span>المطور والدعم الفني</span>
        </span>
        <span class="text-[10px] font-bold text-emerald-300/80">v1.0.0</span>
      </button>
    </div>
  </aside>
</template>
