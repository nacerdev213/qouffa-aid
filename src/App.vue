<script setup>
import { ref, computed, nextTick, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import Swal from 'sweetalert2'
import { useAppStore } from './stores/appStore'
import { useSettingsStore } from './stores/settingsStore'
import { useSeasonsStore } from './stores/seasonsStore'
import { useFamiliesStore } from './stores/familiesStore'
import { useSocialCasesStore } from './stores/socialCasesStore'
import { usePriorityTiersStore } from './stores/priorityTiersStore'
import { useBasketsStore } from './stores/basketsStore'
import Sidebar from './components/Sidebar.vue'
import HeaderBar from './components/HeaderBar.vue'
import GapReportModal from './components/GapReportModal.vue'
import FamilyFormModal from './components/FamilyFormModal.vue'
import HelpCenterModal from './components/HelpCenterModal.vue'
import DeveloperModal from './components/DeveloperModal.vue'

import DashboardView from './views/DashboardView.vue'
import FamiliesView from './views/FamiliesView.vue'
import BasketsView from './views/BasketsView.vue'
import SocialCasesView from './views/SocialCasesView.vue'
import SeasonsView from './views/SeasonsView.vue'
import ReportsView from './views/ReportsView.vue'
import BackupView from './views/BackupView.vue'
import SettingsView from './views/SettingsView.vue'

const appStore = useAppStore()
const settingsStore = useSettingsStore()
const seasonsStore = useSeasonsStore()
const familiesStore = useFamiliesStore()
const socialCasesStore = useSocialCasesStore()
const priorityTiersStore = usePriorityTiersStore()
const basketsStore = useBasketsStore()

const gapModalOpen = ref(false)
const quickAddModalOpen = ref(false)
const prefillSerial = ref(null)
const helpModalOpen = ref(false)
const developerModalOpen = ref(false)

const viewsMap = {
  dashboard: DashboardView,
  families: FamiliesView,
  baskets: BasketsView,
  'social-cases': SocialCasesView,
  seasons: SeasonsView,
  reports: ReportsView,
  backup: BackupView,
  settings: SettingsView,
}

const currentViewComponent = computed(() => viewsMap[appStore.activeView] || DashboardView)

function handleOpenHelp() {
  helpModalOpen.value = true
}

function handleOpenDeveloper() {
  developerModalOpen.value = true
}

function handleCheckGaps() {
  gapModalOpen.value = true
}

function handleAddFamily() {
  prefillSerial.value = null
  quickAddModalOpen.value = true
}

function handleFillSerial(serial) {
  gapModalOpen.value = false
  prefillSerial.value = serial
  quickAddModalOpen.value = true
}

function handleCloseQuickAdd() {
  quickAddModalOpen.value = false
  prefillSerial.value = null
}

function handleQuickFamilySaved() {
  appStore.setView('families')
  Swal.fire({
    toast: true,
    position: 'top-start',
    icon: 'success',
    title: 'تم حفظ بيانات الأسرة بنجاح',
    showConfirmButton: false,
    timer: 2200,
  })
}

function handleGlobalKeydown(e) {
  if (e.key === 'F1') {
    e.preventDefault()
    handleOpenHelp()
  }
}

let splashClosed = false
let splashFallbackTimer = null

async function closeNativeSplash() {
  if (splashClosed) return
  splashClosed = true
  if (splashFallbackTimer) {
    clearTimeout(splashFallbackTimer)
    splashFallbackTimer = null
  }
  try {
    await invoke('close_splashscreen')
  } catch {
    // Ignore outside Tauri runtime (e.g. plain browser dev)
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalKeydown)
  splashFallbackTimer = window.setTimeout(() => {
    closeNativeSplash()
  }, 4000)

  try {
    await settingsStore.fetchSettings()
    await seasonsStore.fetchSeasons()
    await socialCasesStore.fetchSocialCases()
    await priorityTiersStore.fetchPriorityTiers()
    if (seasonsStore.activeSeasonId) {
      await basketsStore.fetchBasketTypes(seasonsStore.activeSeasonId)
      await familiesStore.fetchFamilies(seasonsStore.activeSeasonId)
    }
  } catch (err) {
    console.error('Initialization error:', err)
  } finally {
    await nextTick()
    await new Promise((resolve) => requestAnimationFrame(() => resolve()))
    await closeNativeSplash()
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleGlobalKeydown)
  if (splashFallbackTimer) {
    clearTimeout(splashFallbackTimer)
    splashFallbackTimer = null
  }
})
</script>

<template>
  <div class="h-screen overflow-hidden flex bg-slate-50 text-slate-900 print:h-auto print:overflow-visible print:block print:bg-white print:min-h-0">
    <!-- Right-docked Sidebar -->
    <Sidebar
      class="no-print"
      @open-help="handleOpenHelp"
      @open-developer="handleOpenDeveloper"
    />

    <!-- Main workspace -->
    <div class="flex-1 flex flex-col min-w-0 min-h-0 h-full print:block print:h-auto">
      <HeaderBar
        class="no-print"
        @check-gaps="handleCheckGaps"
        @add-family="handleAddFamily"
      />

      <main class="flex-1 p-4 sm:p-6 overflow-y-auto overflow-x-hidden print:p-0 print:overflow-visible">
        <component :is="currentViewComponent" />
      </main>
    </div>

    <GapReportModal
      class="no-print"
      :open="gapModalOpen"
      @close="gapModalOpen = false"
      @fill-serial="handleFillSerial"
    />

    <FamilyFormModal
      class="no-print"
      :open="quickAddModalOpen"
      :family="null"
      :prefill-serial="prefillSerial"
      @close="handleCloseQuickAdd"
      @saved="handleQuickFamilySaved"
    />

    <HelpCenterModal
      :open="helpModalOpen"
      @close="helpModalOpen = false"
      @open-developer="handleOpenDeveloper"
    />

    <DeveloperModal
      :open="developerModalOpen"
      @close="developerModalOpen = false"
    />
  </div>
</template>
