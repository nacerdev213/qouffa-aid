<script setup>
import { ref, computed, watch, onUnmounted } from 'vue'
import {
  X,
  Search,
  Printer,
  HelpCircle,
  LayoutDashboard,
  Users,
  HeartHandshake,
  Image as ImageIcon,
  ListOrdered,
  CalendarRange,
  FileSpreadsheet,
  ShieldCheck,
  Building2,
  Keyboard,
  Code2,
  BookOpen,
} from 'lucide-vue-next'
import { useSettingsStore } from '../stores/settingsStore'

const props = defineProps({
  open: {
    type: Boolean,
    default: false,
  },
})

const emit = defineEmits(['close', 'open-developer'])
const settingsStore = useSettingsStore()

const searchQuery = ref('')
const activeSectionId = ref('dashboard')

const sections = [
  {
    id: 'dashboard',
    title: '1. لوحة التحكم والإحصائيات',
    icon: LayoutDashboard,
    summary: 'نظرة لحظية شاملة على تقدم توزيع قفة رمضان للموسم النشط.',
    points: [
      'تعرض بطاقات المؤشرات الرئيسية (KPIs): إجمالي الأسر المسجلة، الأسر التي استلمت، الأسر قيد الانتظار، والملفات ذات الأولوية القصوى.',
      'شريط تقدم التوزيع يوضح نسبة الإنجاز الإجمالية بناءً على بيانات الموسم المحدد من الشريط الجانبي.',
      'رسوم بيانية تفاعلية توضح توزيع الأسر حسب الفئة، وحالة التسليم، والحي أو المنطقة.',
      'قائمة سريعة بالأسر ذات الأولوية القصوى التي لم تستلم بعد لتسريع متابعة التوزيع.',
    ],
  },
  {
    id: 'families',
    title: '2. سجل الأسر وفحص التكرار',
    icon: Users,
    summary: 'إدارة كاملة لملفات الأسر المستفيدة مع حماية تلقائية من التكرار.',
    points: [
      'يمكن البحث الفوري بالاسم، رقم الهوية الوطنية، رقم الهاتف، أو رقم التسلسل داخل الموسم النشط.',
      'يتيح السجل التصفية حسب حالة التسليم، الفئة، الحي، والفرز حسب الأولوية أو الرقم التسلسلي.',
      'عند إضافة أو تعديل أسرة، يفحص النظام تلقائياً وجود تكرار في الاسم الكامل أو رقم الهوية الوطنية أو الهاتف ويعرض تنبيهاً فورياً قبل الحفظ.',
      'يدعم التحديث الجماعي لحالة التسليم لعدة أسر محددة في خطوة واحدة.',
    ],
  },
  {
    id: 'scoring',
    title: '3. الحالات الاجتماعية ونظام التنقيط والفئات',
    icon: HeartHandshake,
    summary: 'حساب تلقائي وشفاف لنقاط الأولوية وتقسيم الأسر إلى فئات استحقاق.',
    points: [
      'من شاشة "الحالات الاجتماعية" يمكن تعديل نقاط كل حالة (أرملة، مطلقة، معاق، مرض مزمن، دخل منعدم، إلخ) وإضافة حالات جديدة أو حذفها.',
      'عند تعديل أي نقطة، يُعاد حساب نقاط جميع الأسر في الخلفية فوراً وتحديث ترتيبها وفئاتها.',
      'تُصنَّف الأسر تلقائياً إلى فئات أولوية (فئة أ، ب، ج، إلخ) وفق مجموع النقاط لتسهيل تنظيم قوائم التوزيع بعدل وشفافية.',
      'النظام مخصص لتنظيم قوائم المستفيدين فقط دون إدارة مخزون المواد الغذائية أو المتبرعين.',
    ],
  },
  {
    id: 'avatars',
    title: '4. الصور الشخصية (WebP)',
    icon: ImageIcon,
    summary: 'إرفاق صور شخصية مقصوصة ومضغوطة بصيغة WebP لتقليل حجم البيانات.',
    points: [
      'يمكن إضافة صورة لرب الأسرة عبر رفع ملف صورة من الحاسوب أو اللصق المباشر من الحافظة (Ctrl+V).',
      'توفر نافذة القص أداة نسبة 1:1 متوازنة مع إمكانية التكبير والتصغير والتحريك قبل الحفظ.',
      'تُحفظ الصور محلياً بصيغة WebP خفيفة الوزن وسريعة العرض داخل مجلد بيانات التطبيق دون الاعتماد على الإنترنت.',
    ],
  },
  {
    id: 'gaps',
    title: '5. فحص الفجوات وإعادة الترقيم',
    icon: ListOrdered,
    summary: 'الحفاظ على تسلسل رقمي نظيف (1..N) بدون أرقام مفقودة.',
    points: [
      'زر "فحص الفجوات" في الشريط العلوي يكشف الأرقام التسلسلية المفقودة داخل الموسم النشط نتيجة حذف بعض الملفات.',
      'يعرض تقرير الفجوات قائمة الأرقام الناقصة بوضوح مع عدد الأسر الفعلي.',
      'يمكن تنفيذ "إعادة الترقيم التسلسلي" بنقرة واحدة لإعادة ترتيب جميع الأسر من 1 إلى N داخل معاملة آمنة دون فقدان أي بيانات.',
    ],
  },
  {
    id: 'seasons',
    title: '6. إدارة المواسم والترحيل',
    icon: CalendarRange,
    summary: 'تنظيم التوزيع عبر مواسم رمضانية متعددة مع إمكانية الترحيل الذكي.',
    points: [
      'يمكن إنشاء موسم رمضاني جديد (مثل: رمضان 2027) والتنقل بين المواسم في أي وقت عبر القائمة المنسدلة أعلى الشريط الجانبي.',
      'كل موسم يحتفظ بسجلاته وحالات التسليم والإحصائيات الخاصة به بشكل مستقل.',
      'تسمح ميزة الترحيل بنسخ قوائم الأسر من موسم سابق إلى موسم جديد بنقرة واحدة مع تصفير حالات التسليم لبدء التوزيع من جديد.',
    ],
  },
  {
    id: 'excel',
    title: '7. استيراد وتصدير Excel الذكي',
    icon: FileSpreadsheet,
    summary: 'قوالب عربية جاهزة (RTL) مع قوائم منسدلة ومعاينة آمنة قبل الاستيراد.',
    points: [
      'يمكن تحميل قالب Excel عربي جاهز يحتوي على الأعمدة المطلوبة وقوائم تحقق منسدلة (Data Validation) لتجنب أخطاء الإدخال.',
      'عند استيراد ملف، تظهر نافذة معاينة تفصيلية تبرز الصفوف السليمة، الأخطاء، والتحذيرات حول التكرار قبل اعتماد الحفظ.',
      'يتم الاستيراد داخل معاملة واحدة (Transactional) لضمان سلامة قاعدة البيانات.',
      'يمكن تصدير البيانات المصفاة حالياً إلى ملف Excel منسق بالعربية من اليمين إلى اليسار للطباعة أو المشاركة الإدارية.',
    ],
  },
  {
    id: 'printing',
    title: '8. الطباعة الرسمية A4',
    icon: Printer,
    summary: 'نماذج رسمية موفرة للحبر متوافقة مع قياس A4 واتجاه RTL.',
    points: [
      'استمارة أسرة فردية: بطاقة تفصيلية تشمل بيانات الأسرة، الحالة الاجتماعية، النقاط، والفئة مع مساحة للملاحظات والتوقيع.',
      'سجل التوزيع الرسمي: جدول مرتب حسب الأولوية أو التسلسل يضم أعمدة الاستلام والتوقيع للمراجعة الميدانية.',
      'التقرير الإحصائي الملخص: عرض رسمي بالأرقام والنسب لإدارة الجمعية بعد أو أثناء حملة التوزيع.',
      'جميع النماذج مصممة بخلفية بيضاء وحدود واضحة لتقليل استهلاك الحبر.',
    ],
  },
  {
    id: 'backup',
    title: '9. النسخ الاحتياطي المشفر (.qaid)',
    icon: ShieldCheck,
    summary: 'حماية عالية لبيانات الجمعية بتشفير AES-256-GCM وفحص سلامة SHA-256.',
    points: [
      'تُحفظ النسخ الاحتياطية بامتداد (.qaid) مشفرة بكلمة مرور يختارها المستخدم باستخدام AES-256-GCM.',
      'يتم التحقق من سلامة الملف عبر بصمة SHA-256 قبل الاستعادة لمنع استخدام ملفات تالفة أو معدلة.',
      'ينشئ النظام نسخة أمان تلقائية (.safety_backup) قبل أي عملية استعادة ذرية أو إعادة ضبط مصنع.',
      'ننصح بحفظ نسخة احتياطية خارجية على قرص USB أو وسيط تخزين آمن بعد كل عملية تحديث كبيرة.',
    ],
  },
  {
    id: 'settings',
    title: '10. هوية الجمعية والإعدادات',
    icon: Building2,
    summary: 'تخصيص اسم الجمعية وبياناتها التي تظهر في الواجهة والطباعة الرسمية.',
    points: [
      'من شاشة "الإعدادات" يمكن تعديل اسم الجمعية، العنوان، رقم الاعتماد، والهاتف.',
      'تنعكس التغييرات فوراً في رأس الشريط الجانبي وفي ترويسات استمارات وسجلات الطباعة A4.',
      'جميع البيانات والإعدادات تُخزن محلياً على جهازك فقط دون أي إرسال للخارج.',
    ],
  },
  {
    id: 'shortcuts',
    title: '11. اختصارات لوحة المفاتيح',
    icon: Keyboard,
    summary: 'اختصارات سريعة لتسهيل العمل اليومي داخل المنظومة.',
    points: [
      'F1 : فتح مركز المساعدة والدليل الإرشادي من أي شاشة في البرنامج.',
      'Esc : إغلاق شاشة البداية أو أي نافذة منبثقة مفتوحة (بما فيها مركز المساعدة ونافذة المطور).',
      'Ctrl + V : لصق صورة مباشرة من الحافظة عند استخدام نافذة قص الصورة الشخصية.',
      'Ctrl + P : طباعة التقرير المفتوح حالياً (يفضل استخدام أزرار الطباعة المخصصة داخل البرنامج).',
    ],
  },
]

const filteredSections = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return sections
  return sections.filter((section) => {
    const inTitle = section.title.toLowerCase().includes(q)
    const inSummary = section.summary.toLowerCase().includes(q)
    const inPoints = section.points.some((p) => p.toLowerCase().includes(q))
    return inTitle || inSummary || inPoints
  })
})

function scrollToSection(id) {
  activeSectionId.value = id
  const el = document.getElementById(`help-sec-${id}`)
  if (el) {
    el.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }
}

function handleAfterPrint() {
  document.body.classList.remove('printing-help-guide')
}

function handlePrintGuide() {
  document.body.classList.add('printing-help-guide')
  window.addEventListener('afterprint', handleAfterPrint, { once: true })
  requestAnimationFrame(() => {
    window.print()
    setTimeout(() => {
      document.body.classList.remove('printing-help-guide')
    }, 1000)
  })
}

function handleKeydown(e) {
  if (!props.open) return
  if (e.key === 'Escape') {
    e.preventDefault()
    emit('close')
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      window.addEventListener('keydown', handleKeydown)
      if (filteredSections.value.length > 0 && !filteredSections.value.some((s) => s.id === activeSectionId.value)) {
        activeSectionId.value = filteredSections.value[0].id
      }
    } else {
      window.removeEventListener('keydown', handleKeydown)
    }
  },
  { immediate: true }
)

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
  document.body.classList.remove('printing-help-guide')
})
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/60 backdrop-blur-[2px] p-3 sm:p-5 no-print"
      @click.self="emit('close')"
    >
      <div
        class="flex flex-col w-full max-w-5xl max-h-[90vh] rounded-2xl bg-white shadow-2xl border border-slate-200 overflow-hidden"
        role="dialog"
        aria-modal="true"
        aria-labelledby="help-center-title"
      >
        <!-- Modal Header -->
        <div class="flex items-center justify-between gap-3 bg-brand-900 text-white px-5 py-4 shrink-0">
          <div class="flex items-center gap-3 min-w-0">
            <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-gold-500 text-brand-900 shadow-sm">
              <BookOpen class="w-5 h-5" />
            </div>
            <div class="min-w-0">
              <h2 id="help-center-title" class="text-base sm:text-lg font-bold truncate">
                مركز المساعدة ودليل الاستخدام
              </h2>
              <p class="text-[11px] sm:text-xs text-emerald-200/90 truncate">
                منظومة تسيير توزيع قفة رمضان — دليل شامل لجميع خصائص البرنامج (بدون إنترنت)
              </p>
            </div>
          </div>

          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              @click="handlePrintGuide"
              class="inline-flex items-center gap-1.5 rounded-xl bg-white/10 hover:bg-white/20 px-3 py-2 text-xs font-semibold text-white transition-colors border border-white/15"
              title="طباعة دليل الاستخدام (A4 موفر للحبر)"
            >
              <Printer class="w-4 h-4 text-gold-300" />
              <span class="hidden sm:inline">طباعة الدليل</span>
            </button>
            <button
              type="button"
              @click="emit('open-developer')"
              class="inline-flex items-center gap-1.5 rounded-xl bg-gold-500 hover:bg-gold-400 px-3 py-2 text-xs font-bold text-brand-900 transition-colors"
              title="المطور والدعم الفني"
            >
              <Code2 class="w-4 h-4" />
              <span class="hidden md:inline">المطور والدعم</span>
            </button>
            <button
              type="button"
              @click="emit('close')"
              class="rounded-xl p-2 text-emerald-100 hover:bg-white/15 hover:text-white transition-colors"
              aria-label="إغلاق مركز المساعدة"
            >
              <X class="w-5 h-5" />
            </button>
          </div>
        </div>

        <!-- Search Bar -->
        <div class="px-5 py-3 bg-slate-50 border-b border-slate-200 shrink-0">
          <div class="relative">
            <Search class="w-4 h-4 text-slate-400 absolute right-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              v-model="searchQuery"
              type="text"
              placeholder="ابحث في دليل الاستخدام (مثال: تكرار، Excel، تشفير، A4، الفجوات...)"
              class="w-full rounded-xl border border-slate-200 bg-white pr-10 pl-10 py-2.5 text-xs sm:text-sm text-slate-900 placeholder:text-slate-400 focus:border-brand-600 focus:outline-none focus:ring-2 focus:ring-brand-500/20"
            />
            <button
              v-if="searchQuery"
              type="button"
              @click="searchQuery = ''"
              class="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-600"
              aria-label="مسح البحث"
            >
              <X class="w-4 h-4" />
            </button>
          </div>
        </div>

        <!-- Body: TOC + Content -->
        <div class="flex flex-1 min-h-0 flex-col md:flex-row">
          <!-- Interactive TOC Sidebar -->
          <aside class="md:w-64 shrink-0 border-b md:border-b-0 md:border-l border-slate-200 bg-slate-50/70 overflow-x-auto md:overflow-y-auto p-3">
            <p class="hidden md:block px-2 pb-2 text-[11px] font-bold text-slate-500">
              فهرس الأقسام ({{ filteredSections.length }})
            </p>
            <nav class="flex md:flex-col gap-1 min-w-max md:min-w-0">
              <button
                v-for="section in filteredSections"
                :key="section.id"
                type="button"
                @click="scrollToSection(section.id)"
                :class="[
                  'flex items-center gap-2 rounded-lg px-2.5 py-2 text-right text-xs font-semibold transition-colors whitespace-nowrap md:whitespace-normal',
                  activeSectionId === section.id
                    ? 'bg-brand-700 text-white shadow-sm'
                    : 'text-slate-700 hover:bg-emerald-50 hover:text-brand-800',
                ]"
              >
                <component :is="section.icon" class="w-3.5 h-3.5 shrink-0" />
                <span class="truncate">{{ section.title }}</span>
              </button>
            </nav>
          </aside>

          <!-- Guide Sections -->
          <div class="flex-1 overflow-y-auto p-5 space-y-4 bg-white">
            <div v-if="filteredSections.length === 0" class="flex flex-col items-center justify-center py-12 text-center">
              <HelpCircle class="w-10 h-10 text-slate-300 mb-3" />
              <p class="text-sm font-bold text-slate-700">لا توجد نتائج مطابقة لبحثك</p>
              <p class="text-xs text-slate-500 mt-1">جرّب كلمات مفتاحية أخرى مثل: الأسر، الفئات، النسخ الاحتياطي، Excel.</p>
            </div>

            <section
              v-for="section in filteredSections"
              :key="section.id"
              :id="`help-sec-${section.id}`"
              :class="[
                'rounded-xl border p-4 transition-colors',
                activeSectionId === section.id
                  ? 'border-brand-500/50 bg-brand-50/40'
                  : 'border-slate-200 bg-white',
              ]"
            >
              <div class="flex items-start gap-3">
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-brand-100 text-brand-800">
                  <component :is="section.icon" class="w-4 h-4" />
                </div>
                <div class="min-w-0 flex-1">
                  <h3 class="text-sm font-bold text-slate-900">{{ section.title }}</h3>
                  <p class="text-xs text-slate-600 mt-0.5">{{ section.summary }}</p>
                  <ul class="mt-3 space-y-1.5 list-disc list-inside text-xs sm:text-[13px] leading-relaxed text-slate-700">
                    <li v-for="(point, idx) in section.points" :key="idx">
                      {{ point }}
                    </li>
                  </ul>
                </div>
              </div>
            </section>
          </div>
        </div>

        <!-- Footer -->
        <div class="flex items-center justify-between gap-3 px-5 py-3 bg-slate-50 border-t border-slate-200 text-xs text-slate-500 shrink-0">
          <span>اضغط <kbd class="rounded bg-white px-1.5 py-0.5 font-bold text-slate-700 border border-slate-300">Esc</kbd> للإغلاق</span>
          <span>الإصدار v1.0.0 — يعمل محلياً بالكامل (Offline)</span>
        </div>
      </div>
    </div>

    <!-- Dedicated ink-saving A4 print layout for the Help Guide -->
    <div id="help-print-area" class="print-only" dir="rtl" lang="ar">
      <div class="border-b-2 border-slate-800 pb-3 mb-4 flex items-center justify-between">
        <div>
          <h1 class="text-xl font-bold text-slate-900">دليل استخدام منظومة تسيير توزيع قفة رمضان</h1>
          <p class="text-xs text-slate-700 mt-1">
            {{ settingsStore.settings.org_name || 'جمعية البركة الخيرية' }} — الإصدار v1.0.0
          </p>
        </div>
        <div class="text-left text-[11px] text-slate-600">
          <p>نسخة إرشادية للطباعة (A4)</p>
          <p>يعمل محلياً دون إنترنت</p>
        </div>
      </div>

      <div class="space-y-3">
        <div
          v-for="section in sections"
          :key="`print-${section.id}`"
          class="border border-slate-400 rounded-md p-3"
          style="break-inside: avoid; page-break-inside: avoid;"
        >
          <h2 class="text-sm font-bold text-slate-900 border-b border-slate-300 pb-1 mb-2">
            {{ section.title }}
          </h2>
          <p class="text-xs text-slate-700 mb-1.5">{{ section.summary }}</p>
          <ul class="list-disc list-inside space-y-1 text-xs text-slate-900 leading-relaxed">
            <li v-for="(point, idx) in section.points" :key="idx">{{ point }}</li>
          </ul>
        </div>
      </div>
    </div>
  </Teleport>
</template>
