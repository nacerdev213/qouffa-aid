<script setup>
import { watch, onUnmounted } from 'vue'
import Swal from 'sweetalert2'
import {
  X,
  Code2,
  Mail,
  Phone,
  Globe,
  Github,
  Copy,
  ShieldCheck,
  Cpu,
} from 'lucide-vue-next'
import appIcon from '../assets/app-icon.png'

const props = defineProps({
  open: {
    type: Boolean,
    default: false,
  },
})

const emit = defineEmits(['close'])

// بيانات المطور والدعم الفني — قابلة للتخصيص السريع
const developerProfile = {
  appName: 'نظام توزيع القفة التضامنية',
  codeName: 'qouffa-aid',
  version: 'v1.0.0',
  developerName: 'نصرالدين حداد',
  role: 'مطور شامل',
  description: 'تطبيق مكتبي محلي بالكامل (100% Offline) صُمّم لتبسيط تنظيم ملفات الأسر المستفيدة، حساب الأولوية بعدل وشفافية، الطباعة الرسمية A4، وحماية البيانات بنسخ احتياطية مشفرة.',
  contacts: [
    {
      id: 'email',
      label: 'البريد الإلكتروني',
      value: 'haddadnacereddine@gmail.com',
      icon: Mail,
    },
    {
      id: 'phone',
      label: 'الهاتف / واتساب الدعم',
      value: '+213 774 11 99 55',
      icon: Phone,
    },
    {
      id: 'website',
      label: 'الموقع الرسمي',
      value: 'https://nacerdev.com',
      icon: Globe,
    },
    {
      id: 'github',
      label: 'مستودع المشروع',
      value: 'https://github.com/nacerdev213/qouffa-aid',
      icon: Github,
    },
  ],
}

async function copyToClipboard(label, value) {
  try {
    await navigator.clipboard.writeText(value)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم نسخ ${label}`,
      showConfirmButton: false,
      timer: 1800,
    })
  } catch {
    const textarea = document.createElement('textarea')
    textarea.value = value
    textarea.style.position = 'fixed'
    textarea.style.opacity = '0'
    document.body.appendChild(textarea)
    textarea.select()
    document.execCommand('copy')
    document.body.removeChild(textarea)
    Swal.fire({
      toast: true,
      position: 'top-start',
      icon: 'success',
      title: `تم نسخ ${label}`,
      showConfirmButton: false,
      timer: 1800,
    })
  }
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
    } else {
      window.removeEventListener('keydown', handleKeydown)
    }
  },
  { immediate: true }
)

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <Teleport to="body">
    <div v-if="open"
      class="fixed inset-0 z-[60] flex items-center justify-center bg-slate-900/60 backdrop-blur-[2px] p-4 no-print"
      @click.self="emit('close')">
      <div class="w-full max-w-lg rounded-2xl bg-white shadow-2xl border border-slate-200 overflow-hidden" role="dialog"
        aria-modal="true" aria-labelledby="developer-modal-title">
        <!-- Header Card -->
        <div class="relative bg-gradient-to-l from-brand-900 via-brand-800 to-brand-700 text-white px-6 py-5">
          <button type="button" @click="emit('close')"
            class="absolute left-4 top-4 rounded-lg p-1.5 text-emerald-100 hover:bg-white/15 hover:text-white transition-colors"
            aria-label="إغلاق نافذة المطور">
            <X class="w-5 h-5" />
          </button>

          <div class="flex items-center gap-4">
            <div
              class="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl overflow-hidden bg-brand-950 ring-1 ring-gold-400/40 shadow-sm">
              <img :src="appIcon" alt="شعار نظام توزيع القفة التضامنية" class="h-full w-full rounded-xl object-cover shadow-sm" />
            </div>
            <div class="min-w-0">
              <div class="flex items-center gap-2 flex-wrap">
                <h2 id="developer-modal-title" class="text-base sm:text-lg font-bold">
                  {{ developerProfile.appName }}
                </h2>
                <span class="rounded-full bg-gold-500/95 px-2 py-0.5 text-[11px] font-bold text-brand-900">
                  {{ developerProfile.version }}
                </span>
              </div>
              <p class="text-xs text-emerald-100/90 mt-1 flex items-center gap-1.5">
                <Code2 class="w-3.5 h-3.5 text-gold-300" />
                <span>{{ developerProfile.developerName }} — {{ developerProfile.role }}</span>
              </p>
            </div>
          </div>
        </div>

        <!-- Body -->
        <div class="p-5 space-y-4">
          <p
            class="text-xs sm:text-sm leading-relaxed text-slate-600 bg-slate-50 rounded-xl p-3.5 border border-slate-200">
            {{ developerProfile.description }}
          </p>

          <!-- Tech badges -->
          <div class="flex flex-wrap gap-2">
            <span
              class="inline-flex items-center gap-1 rounded-lg bg-brand-50 text-brand-800 border border-brand-100 px-2.5 py-1 text-[11px] font-semibold">
              <Cpu class="w-3.5 h-3.5" />
              Tauri v2 + Rust + SQLite
            </span>
            <span
              class="inline-flex items-center gap-1 rounded-lg bg-gold-50 text-gold-700 border border-gold-100 px-2.5 py-1 text-[11px] font-semibold">
              <ShieldCheck class="w-3.5 h-3.5" />
              AES-256-GCM + SHA-256
            </span>
            <span
              class="inline-flex items-center gap-1 rounded-lg bg-slate-100 text-slate-700 border border-slate-200 px-2.5 py-1 text-[11px] font-semibold">
              100% محلي (Offline)
            </span>
          </div>

          <!-- Contact rows with one-click copy -->
          <div class="space-y-2">
            <h3 class="text-xs font-bold text-slate-700 px-0.5">بيانات التواصل والدعم الفني</h3>
            <div v-for="item in developerProfile.contacts" :key="item.id"
              class="flex items-center justify-between gap-3 rounded-xl border border-slate-200 bg-white px-3.5 py-2.5 hover:border-brand-500/40 transition-colors">
              <div class="flex items-center gap-3 min-w-0">
                <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-emerald-50 text-brand-700">
                  <component :is="item.icon" class="w-4 h-4" />
                </div>
                <div class="min-w-0">
                  <p class="text-[11px] font-semibold text-slate-500">{{ item.label }}</p>
                  <p class="text-xs sm:text-sm font-bold text-slate-900 truncate" dir="ltr">
                    {{ item.value }}
                  </p>
                </div>
              </div>

              <button type="button" @click="copyToClipboard(item.label, item.value)"
                class="inline-flex items-center gap-1 shrink-0 rounded-lg border border-slate-200 bg-slate-50 hover:bg-brand-700 hover:border-brand-700 hover:text-white px-2.5 py-1.5 text-[11px] font-semibold text-slate-700 transition-colors"
                :title="`نسخ ${item.label}`">
                <Copy class="w-3.5 h-3.5" />
                <span>نسخ</span>
              </button>
            </div>
          </div>

          <!-- Usage notice -->
          <p
            class="rounded-xl border border-gold-200/80 bg-gold-50/70 px-3.5 py-2.5 text-[11px] sm:text-xs leading-relaxed text-slate-700">
            هذا البرنامج مجاني ومفتوح الاستخدام للجمعيات واللجان الخيرية. للتطوير أو التخصيص أو بناء أنظمة مشابهة، يُرجى التواصل مباشرة عبر البيانات أعلاه. (المطور لا يجمع أي تبرعات ولا يمثّل أي جمعية).
          </p>
        </div>

        <!-- Footer -->
        <div
          class="flex items-center justify-between px-5 py-3 bg-slate-50 border-t border-slate-200 text-[11px] text-slate-500">
          <span>المعرّف: {{ developerProfile.codeName }}</span>
          <button type="button" @click="emit('close')"
            class="rounded-lg bg-brand-700 hover:bg-brand-800 text-white px-4 py-1.5 text-xs font-semibold transition-colors">
            إغلاق
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>
