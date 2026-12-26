<script setup>
import { Menu, SearchCheck, UserPlus, PanelRightClose, PanelRightOpen } from 'lucide-vue-next'
import { useAppStore } from '../stores/appStore'

const appStore = useAppStore()
const emit = defineEmits(['check-gaps', 'add-family'])
</script>

<template>
  <header class="sticky top-0 z-20 flex items-center justify-between gap-4 border-b border-slate-200 bg-white/95 backdrop-blur px-4 sm:px-6 py-3.5 shadow-sm">
    <!-- Right side: Mobile menu + Title & Subtitle -->
    <div class="flex items-center gap-3 min-w-0">
      <button
        type="button"
        @click="appStore.toggleSidebar"
        class="lg:hidden flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-slate-200 text-slate-700 hover:bg-slate-50 transition-colors"
        aria-label="فتح القائمة الجانبية"
      >
        <Menu class="w-5 h-5" />
      </button>

      <button
        type="button"
        @click="appStore.toggleSidebarCollapse"
        class="hidden lg:flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-slate-200 text-slate-600 hover:bg-slate-50 hover:text-brand-800 hover:border-slate-300 transition-colors"
        :title="appStore.isSidebarCollapsed ? 'توسيع القائمة الجانبية' : 'طي القائمة الجانبية'"
        :aria-label="appStore.isSidebarCollapsed ? 'توسيع القائمة الجانبية' : 'طي القائمة الجانبية'"
      >
        <PanelRightOpen v-if="appStore.isSidebarCollapsed" class="w-4.5 h-4.5" />
        <PanelRightClose v-else class="w-4.5 h-4.5" />
      </button>

      <div class="min-w-0">
        <h1 class="text-base sm:text-lg font-bold text-slate-900 truncate">
          {{ appStore.currentNav.title }}
        </h1>
        <p class="text-[11px] sm:text-xs text-slate-500 truncate">
          {{ appStore.currentNav.subtitle }}
        </p>
      </div>
    </div>

    <!-- Left side: Secondary & Primary action buttons -->
    <div class="flex items-center gap-2 shrink-0">
      <button
        type="button"
        @click="emit('check-gaps')"
        class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 hover:border-slate-300 transition-colors"
      >
        <SearchCheck class="w-4 h-4 text-brand-700" />
        <span class="hidden sm:inline">فحص الفجوات</span>
      </button>

      <button
        type="button"
        @click="emit('add-family')"
        class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-3.5 py-2 text-xs font-semibold text-white shadow-sm transition-colors"
      >
        <UserPlus class="w-4 h-4" />
        <span>إضافة أسرة</span>
      </button>
    </div>
  </header>
</template>
