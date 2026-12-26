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
    id: 'baskets',
    label: 'القفة',
    title: 'معيار القفة وتخطيط الكفاية',
    subtitle: 'تحديد فئات القفف حسب عدد الأفراد وحساب الفائض والعجز للموسم',
    icon: 'ShoppingBasket',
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
    title: 'إدارة المواسم والترحيل',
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
  let initialCollapsed = false
  try {
    initialCollapsed = window.localStorage.getItem('qouffa_sidebar_collapsed') === 'true'
  } catch {
    initialCollapsed = false
  }
  const isSidebarCollapsed = ref(initialCollapsed)
  const activeSeasonId = ref('ramadan-1447')

  const seasons = ref([
    { id: 'ramadan-1447', name: 'موسم 2026' },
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

  function toggleSidebarCollapse() {
    isSidebarCollapsed.value = !isSidebarCollapsed.value
    try {
      window.localStorage.setItem('qouffa_sidebar_collapsed', String(isSidebarCollapsed.value))
    } catch {
      // Ignore storage errors (e.g. restricted webview context)
    }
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
    isSidebarCollapsed,
    activeSeasonId,
    seasons,
    currentNav,
    navItems: NAV_ITEMS,
    setView,
    toggleSidebar,
    toggleSidebarCollapse,
    closeSidebar,
    dismissSplash,
  }
})
