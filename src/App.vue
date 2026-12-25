<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import Swal from 'sweetalert2'
import { useAppStore } from './stores/appStore'
import { useSettingsStore } from './stores/settingsStore'
import { useSeasonsStore } from './stores/seasonsStore'
import { useFamiliesStore } from './stores/familiesStore'
import { useSocialCasesStore } from './stores/socialCasesStore'
import SplashScreen from './components/SplashScreen.vue'
import Sidebar from './components/Sidebar.vue'
import HeaderBar from './components/HeaderBar.vue'
import GapReportModal from './components/GapReportModal.vue'
import FamilyFormModal from './components/FamilyFormModal.vue'
import HelpCenterModal from './components/HelpCenterModal.vue'
import DeveloperModal from './components/DeveloperModal.vue'

import DashboardView from './views/DashboardView.vue'
import FamiliesView from './views/FamiliesView.vue'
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

const gapModalOpen = ref(false)
const quickAddModalOpen = ref(false)
const helpModalOpen = ref(false)
const developerModalOpen = ref(false)

const viewsMap = {
  dashboard: DashboardView,
  families: FamiliesView,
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
  quickAddModalOpen.value = true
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

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalKeydown)
  await settingsStore.fetchSettings()
  await seasonsStore.fetchSeasons()
  await socialCasesStore.fetchSocialCases()
  if (seasonsStore.activeSeasonId) {
    await familiesStore.fetchFamilies(seasonsStore.activeSeasonId)
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleGlobalKeydown)
})
</script>

<template>
  <div class="min-h-screen flex bg-slate-50 text-slate-900 print:block print:bg-white print:min-h-0">
    <!-- Splash Screen Overlay -->
    <SplashScreen
      v-if="appStore.splashVisible"
      class="no-print"
      @close="appStore.dismissSplash"
    />

    <!-- Right-docked Sidebar -->
    <Sidebar
      class="no-print"
      @open-help="handleOpenHelp"
      @open-developer="handleOpenDeveloper"
    />

    <!-- Main workspace -->
    <div class="flex-1 flex flex-col min-w-0 print:block">
      <HeaderBar
        class="no-print"
        @check-gaps="handleCheckGaps"
        @add-family="handleAddFamily"
      />

      <main class="flex-1 p-4 sm:p-6 overflow-x-hidden print:p-0 print:overflow-visible">
        <component :is="currentViewComponent" />
      </main>
    </div>

    <GapReportModal
      class="no-print"
      :open="gapModalOpen"
      @close="gapModalOpen = false"
    />

    <FamilyFormModal
      class="no-print"
      :open="quickAddModalOpen"
      :family="null"
      @close="quickAddModalOpen = false"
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
