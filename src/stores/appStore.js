import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export const NAV_ITEMS = [
  {
    id: 'dashboard',
    label: 'لوحة التحكم',
    title: 'لوحة التحكم والإحصائيات',
    subtitle: 'نظرة شاملة على مؤشرات توزيع قفة رمضان للموسم النشط',
    icon: 'LayoutDashboard',
  },
  {
    id: 'families',
    label: 'سجل الأسر',
    title: 'سجل الأسر المستفيدة',
    subtitle: 'إدارة ملفات الأسر وترتيب الأولويات وحالات التسليم',
    icon: 'Users',
  },
  {
    id: 'social-cases',
    label: 'الحالات الاجتماعية',
    title: 'الحالات الاجتماعية والأوزان',
    subtitle: 'تنظيم تصنيفات الهشاشة ومعايير حساب نقاط الاستحقاق',
    icon: 'HeartHandshake',
  },
  {
    id: 'seasons',
    label: 'المواسم',
    title: 'إدارة المواسم الرمضانية',
    subtitle: 'إنشاء المواسم وترحيل قوائم الأسر بين السنوات',
    icon: 'CalendarRange',
  },
  {
    id: 'reports',
    label: 'الطباعة',
    title: 'الطباعة والتقارير (A4)',
    subtitle: 'استمارات الأسر الفردية وسجلات التوزيع والتقارير الإحصائية',
    icon: 'Printer',
  },
  {
    id: 'backup',
    label: 'النسخ الاحتياطي',
    title: 'النسخ الاحتياطي والاستعادة',
    subtitle: 'حفظ واسترجاع بيانات المنظومة محلياً بأمان وتشفير',
    icon: 'ShieldCheck',
  },
  {
    id: 'settings',
    label: 'إعدادات الهوية',
    title: 'إعدادات هوية الجمعية',
    subtitle: 'اسم الجمعية والشعار الرسمي ومعلومات الترويسة',
    icon: 'Settings',
  },
]

export const useAppStore = defineStore('app', () => {
  const activeView = ref('dashboard')
  const splashVisible = ref(true)
  const sidebarOpen = ref(false)
  const activeSeasonId = ref('ramadan-1447')

  const seasons = ref([
    { id: 'ramadan-1447', name: 'رمضان 1447 هـ - 2026' },
  ])

  const currentNav = computed(() => {
    return NAV_ITEMS.find((item) => item.id === activeView.value) || NAV_ITEMS[0]
  })

  function setView(viewId) {
    if (NAV_ITEMS.some((item) => item.id === viewId)) {
      activeView.value = viewId
      sidebarOpen.value = false
    }
  }

  function toggleSidebar() {
    sidebarOpen.value = !sidebarOpen.value
  }

  function closeSidebar() {
    sidebarOpen.value = false
  }

  async function dismissSplash() {
    if (!splashVisible.value) return
    splashVisible.value = false
    try {
      await invoke('close_splashscreen')
    } catch {
      // Safe fallback when running outside Tauri webview (e.g. Vite browser preview)
    }
  }

  return {
    activeView,
    splashVisible,
    sidebarOpen,
    activeSeasonId,
    seasons,
    currentNav,
    navItems: NAV_ITEMS,
    setView,
    toggleSidebar,
    closeSidebar,
    dismissSplash,
  }
})
