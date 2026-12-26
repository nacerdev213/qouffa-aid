<script setup>
import { ref, computed, watch, onUnmounted } from 'vue'
import {
  X,
  Search,
  Printer,
  HelpCircle,
  LayoutDashboard,
  Users,
  ShoppingBasket,
  HeartHandshake,
  Image as ImageIcon,
  ListOrdered,
  CalendarRange,
  FileSpreadsheet,
  ShieldCheck,
  Building2,
  Keyboard,
  Code2,
} from 'lucide-vue-next'
import appIcon from '../assets/app-icon.png'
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
    summary: 'نظرة لحظية شاملة على تقدم توزيع قفة رمضان وحالة الكفاية للموسم النشط.',
    points: [
      'تعرض 4 بطاقات مؤشرات (KPIs): إجمالي الأسر المسجلة (+ إجمالي الأفراد)، القفف الموزعة ونسبة الإنجاز، الأسر قيد الانتظار/المؤجلة، وأعلى فئة أولوية ديناميكية.',
      'شريط تقدم حملة التوزيع يعرض تفصيل الحالات: تم التسليم، قيد الانتظار، مؤجل، ومرفوض.',
      'بطاقة "حالة كفاية القفف" تعرض زمن القفة وعدد الدورات، المتوفر مقابل الاحتياج الكلي، الرصيد (فائض أو عجز)، ونسبة التغطية مع زر انتقال مباشر لصفحة القفة.',
      '3 رسوم بيانية تفاعلية (Chart.js): توزيع الأسر حسب فئات الأولوية، حسب الحي/المنطقة، وحسب حالة التسليم.',
      'جدول "أعلى الأسر استحقاقاً (قيد الانتظار)" مع زر "تسليم سريع" يفتح نافذة تأكيد تسليم القفة مباشرة، بالإضافة إلى ملخص أكثر الحالات الاجتماعية تكراراً.',
      'يمكن طيّ أو توسيع القائمة الجانبية على الشاشات الكبيرة عبر الزر الموجود في الشريط العلوي.',
    ],
  },
  {
    id: 'families',
    title: '2. سجل الأسر وتسليم القفة',
    icon: Users,
    summary: 'إدارة كاملة لملفات الأسر المستفيدة مع فحص التكرار وتسليم القفة المفصل.',
    points: [
      'بحث فوري بالاسم، رقم الملف (serial)، بطاقة التعريف الوطنية، رقم الهاتف، أو الحي.',
      'تصفية متعددة حسب: الحي، الحالة الاجتماعية، فئة الأولوية، وحالة التسليم (قيد الانتظار، تم التسليم، مؤجل، مرفوض)، مع زر إعادة ضبط التصفية.',
      'خيارات ترتيب مرنة: رقم الملف (تصاعدي/تنازلي)، نقاط الأولوية (الأعلى أولاً)، الاسم (أ-ي)، أو عدد الأفراد (الأكثر).',
      'فحص تلقائي للتكرار عند إضافة أو تعديل أسرة مع تنبيه فوري قبل الحفظ.',
      'نافذة تسليم القفة المخصصة تتيح اختيار نوع القفة (يُحدَّد تلقائياً حسب عدد الأفراد مع إمكانية التعديل)، عدد القفف المسلّمة، تاريخ التسليم، واسم المستلم، مع تنبيه فوري عند تجاوز المتوفر، وإمكانية تعديل بيانات التسليم أو إلغاء التسليم وإرجاع الأسرة إلى "قيد الانتظار".',
      'يدعم التحديد الجماعي لتحديث حالة عدة أسر دفعة واحدة أو طباعة المحددين، كما يوفر أزراراً سريعة لاستيراد/تصدير Excel والتصدير لبرنامج المحفظة وطباعة استمارة فردية لكل أسرة.',
    ],
  },
  {
    id: 'baskets',
    title: '3. معيار القفة وتخطيط الكفاية',
    icon: ShoppingBasket,
    summary: 'تحديد فئات القفف حسب عدد الأفراد وحساب الاحتياج والفائض والعجز للموسم.',
    points: [
      'إعداد زمن القفة للموسم النشط (أسبوعية، نصف شهرية، أو شهرية) وتحديد عدد الدورات لحساب الاحتياج الكلي (عدد الأسر المطابقة × عدد الدورات).',
      'إضافة وتعديل وحذف فئات القفف حسب نطاق عدد الأفراد (مثال: قفة صغيرة 1–3 أفراد، متوسطة 4–6 أفراد، إلخ) مع منع تداخل النطاقات داخل نفس الموسم.',
      'زر "نسخ من موسم سابق" يتيح نسخ فئات القفف التي لا تتداخل نطاقاتها مع الموسم الحالي بنقرة واحدة.',
      'تعرض لوحة الكفاية: إجمالي القفف المتوفرة، الاحتياج الكلي، الرصيد (فائض/عجز)، نسبة التغطية، الموزَّع فعلياً، والمتبقي من المتوفر لكل فئة.',
      'تنبيهات ذكية: تنبيه بالأسر المؤهلة غير المغطاة بأي فئة قفة، تنبيه تجاوز إذا تخطى الموزَّع فعلياً الكمية المتوفرة، وتوجيه نظام الأولوية عند العجز بتحديد عدد الأسر القابلة للتغطية والحد الأدنى لنقاط الأولوية المطلوب.',
      'ملاحظة: يركّز هذا القسم على تخطيط الكفاية وتنظيم التوزيع فقط دون إدارة مخزون المواد الغذائية التفصيلية أو المتبرعين.',
    ],
  },
  {
    id: 'scoring',
    title: '4. الحالات الاجتماعية وفئات الأولوية',
    icon: HeartHandshake,
    summary: 'تحكم كامل في أوزان التنقيط وتخصيص فئات الأولوية بحدود نقاط مرنة.',
    points: [
      'تبويب "الحالات الاجتماعية": إضافة، تعديل، وحذف الحالات مع تحديد اسم الحالة، وزن النقاط، لون الشارة، وترتيب العرض، مع عرض عدد الأسر المرتبطة بكل حالة.',
      'أي تعديل في نقاط حالة اجتماعية يعيد حساب نقاط جميع الأسر وتحديث ترتيبها وفئاتها تلقائياً وفوراً.',
      'تبويب "فئات الأولوية وحدود النقاط": إنشاء فئات مخصصة وتعديل أسمائها وألوانها وحدها الأدنى للنقاط (min_score)؛ تُرتَّب تلقائياً تنازلياً وتُصنَّف كل أسرة في أعلى فئة تحقق فيها (score ≥ min_score).',
      'يتوفر زر "استعادة الفئات الافتراضية" للعودة إلى الفئات الأربع الأساسية (حرجة ≥ 70، عالية ≥ 45، متوسطة ≥ 25، عادية ≥ 0).',
    ],
  },
  {
    id: 'avatars',
    title: '5. الصور الشخصية وشعار الجمعية (WebP)',
    icon: ImageIcon,
    summary: 'إرفاق صور شخصية للأسر وشعار للجمعية بصيغة WebP مضغوطة بنسبة 1:1.',
    points: [
      'يمكن إضافة صورة لرب الأسرة أو شعار للجمعية عبر رفع ملف صورة من الحاسوب أو اللصق المباشر من الحافظة (Ctrl+V).',
      'توفر نافذة القص أداة نسبة 1:1 متوازنة مع إمكانية التكبير والتصغير والتحريك قبل الحفظ.',
      'تُحفظ الصور والشعار محلياً بصيغة WebP خفيفة الوزن وسريعة العرض داخل مجلد بيانات التطبيق دون الاعتماد على الإنترنت.',
    ],
  },
  {
    id: 'gaps',
    title: '6. فحص الفجوات وإعادة الترقيم',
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
    title: '7. إدارة المواسم والترحيل',
    icon: CalendarRange,
    summary: 'تنظيم التوزيع عبر مواسم وحملات توزيع متعددة مع ضبط زمن القفة والترحيل الذكي.',
    points: [
      'يمكن فتح موسم جديد مع تحديد الاسم، السنة، زمن القفة (أسبوعية / نصف شهرية / شهرية)، وعدد الدورات الافتراضي (4 أو 5 / 2 / 1).',
      'كل موسم يحتفظ بسجلاته وفئات قففه وحالات التسليم والإحصائيات الخاصة به بشكل مستقل، ويمكن التبديل بينها من القائمة الجانبية أو من شاشة المواسم.',
      'يدعم خيار الترحيل التلقائي نسخ جميع الأسر وحالاتها الاجتماعية من الموسم النشط إلى الموسم الجديد مع تصفير حالة التسليم إلى "قيد الانتظار" وتفريغ تاريخ التسليم.',
      'يمنع النظام حذف آخر موسم متبقي لضمان استمرارية العمل.',
    ],
  },
  {
    id: 'excel',
    title: '8. استيراد وتصدير Excel والتكامل مع المحفظة',
    icon: FileSpreadsheet,
    summary: 'قوالب عربية جاهزة (RTL) ومعاينة آمنة وتصدير متوافق مع برنامج المحفظة.',
    points: [
      'يمكن تحميل قالب Excel عربي جاهز (RTL) يحتوي على الأعمدة المطلوبة وقوائم تحقق منسدلة (Data Validation) لتجنب أخطاء الإدخال.',
      'عند استيراد ملف، تظهر نافذة معاينة تفصيلية تبرز الصفوف السليمة، الأخطاء، وتحذيرات التكرار قبل اعتماد الحفظ داخل معاملة واحدة (Transactional).',
      'يمكن تصدير البيانات المصفاة حالياً إلى ملف Excel منسق بالعربية من اليمين إلى اليسار.',
      'يتوفر زر "تصدير لبرنامج المحفظة" في سجل الأسر وشاشة الطباعة لإخراج ملف متوافق مباشرة مع برنامج المحفظة (mahfedha-aid).',
    ],
  },
  {
    id: 'printing',
    title: '9. الطباعة والتقارير الرسمية (A4)',
    icon: Printer,
    summary: 'نماذج رسمية موفرة للحبر (A4 RTL) مع تحكم متقدم في النطاق والدفعات والاتجاه.',
    points: [
      'محضر التوزيع: جدول إحصاء وتسليم ميداني مع عمود إمضاء واسع للتوقيع (يُستثنى المرفوضون تلقائياً).',
      'استمارة قفة رمضان: بطاقة رسمية (صفحة A4 لكل أسرة)، تدعم طباعة استمارة فردية مباشرة من سجل الأسر، طباعة استمارات متعددة، أو طباعة "استمارة فارغة" بعدد نسخ (1 إلى 100).',
      'التقرير الإحصائي الختامي: ملخص رسمي شامل للأسر والأفراد وحالات التسليم وفئات الأولوية والأحياء.',
      'خيارات النطاق المتقدمة: جميع المسجلين، المحددون من السجل، نطاق أرقام الملفات (serial)، أو الأكثر استحقاقاً (تنازلياً) مع أزرار عدد سريعة (5/10/20/50/الكل)، نمط الدفعات (من الترتيب X إلى Y)، والتصفية حسب فئات الأولوية وحالة التسليم.',
      'يدعم اختيار اتجاه الصفحة: أفقي (Landscape) أو عمودي (Portrait)، مع استخدام شعار الجمعية وأسطر الترويسة الرسمية المخصصة.',
    ],
  },
  {
    id: 'backup',
    title: '10. النسخ الاحتياطي المشفر (.qaid) والأمان',
    icon: ShieldCheck,
    summary: 'حماية عالية لبيانات الجمعية بتشفير AES-256-GCM وفحص سلامة SHA-256.',
    points: [
      'تصدير النسخ الاحتياطية بامتداد (.qaid) مع تشفير اختياري (موصى به) بكلمة مرور باستخدام AES-256-GCM واشتقاق مفاتيح PBKDF2-HMAC-SHA256 (100,000 تكرار).',
      'استرجاع ملفات (.qaid) و(.json) مع التحقق الإلزامي من بصمة SHA-256 قبل الاستبدال لمنع استخدام ملفات تالفة أو معدلة.',
      'حفظ نسخة وقائية تلقائية (qouffa_aid.db.safety_backup) قبل أي استرجاع أو إعادة ضبط مصنع، مع زر مخصص لاسترجاع آخر نسخة وقائية.',
      'ميزة "إعادة ضبط المصنع الآمنة" تحفظ نسخة وقائية أولاً ثم تعيد القاعدة إلى الوضع الافتراضي. (ملاحظة: عند فقدان كلمة مرور النسخة المشفرة لا يمكن استرجاعها).',
    ],
  },
  {
    id: 'settings',
    title: '11. إعدادات هوية الجمعية والترويسة',
    icon: Building2,
    summary: 'تخصيص اسم الجمعية والشعار وأسطر الترويسة الرسمية للطباعة والواجهة.',
    points: [
      'تعديل اسم الجمعية، رقم الاعتماد، الولاية، رقم الهاتف، البريد الإلكتروني، والعنوان.',
      'رفع أو تغيير أو إزالة شعار الجمعية (WebP 1:1) عبر أداة القص المدمجة.',
      'تخصيص "أسطر الترويسة الرسمية للمطبوعات" (سطر لكل وصف) مع معاينة حية ليمين الترويسة عند الطباعة.',
      'اختيار الموسم النشط وحفظ الإعدادات محلياً على جهازك فقط دون أي إرسال للخارج.',
    ],
  },
  {
    id: 'shortcuts',
    title: '12. اختصارات لوحة المفاتيح',
    icon: Keyboard,
    summary: 'اختصارات سريعة لتسهيل العمل اليومي داخل المنظومة.',
    points: [
      'F1 : فتح مركز المساعدة والدليل الإرشادي من أي شاشة في البرنامج.',
      'Esc : إغلاق شاشة البداية أو أي نافذة منبثقة مفتوحة (بما فيها مركز المساعدة ونافذة المطور).',
      'Ctrl + V : لصق صورة مباشرة من الحافظة عند استخدام نافذة قص الصورة الشخصية أو شعار الجمعية.',
      'Ctrl + P : طباعة التقرير المفتوح حالياً (يفضّل استخدام أزرار الطباعة المخصصة داخل البرنامج).',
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
            <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl overflow-hidden bg-brand-950 ring-1 ring-gold-400/40 shadow-sm">
              <img :src="appIcon" alt="شعار نظام توزيع القفة التضامنية" class="h-full w-full rounded-xl object-cover shadow-sm" />
            </div>
            <div class="min-w-0">
              <h2 id="help-center-title" class="text-base sm:text-lg font-bold truncate">
                مركز المساعدة ودليل الاستخدام
              </h2>
              <p class="text-[11px] sm:text-xs text-emerald-200/90 truncate">
                نظام توزيع القفة التضامنية — دليل شامل لجميع خصائص البرنامج (بدون إنترنت)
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
              placeholder="ابحث في دليل الاستخدام (مثال: القفة، الدورات، المحفظة، الأولوية، Excel، تشفير، A4...)"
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
          <h1 class="text-xl font-bold text-slate-900">دليل استخدام نظام توزيع القفة التضامنية</h1>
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
