<script setup>
import { onMounted, onUnmounted } from 'vue'
import { X } from 'lucide-vue-next'
import { useSettingsStore } from '../stores/settingsStore'
import splashBg from '../assets/splash-bg.jpg'

const emit = defineEmits(['close'])
const settingsStore = useSettingsStore()

let autoTimer = null

function handleKeydown(e) {
  if (e.key === 'Escape') {
    emit('close')
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
  autoTimer = window.setTimeout(() => {
    emit('close')
  }, 2800)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
  if (autoTimer) {
    clearTimeout(autoTimer)
    autoTimer = null
  }
})
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/65 backdrop-blur-sm p-4"
    role="dialog"
    aria-modal="true"
    aria-label="شاشة الترحيب"
  >
    <div
      data-tauri-drag-region
      class="relative w-full max-w-2xl aspect-[16/9] rounded-2xl bg-brand-950 shadow-2xl border border-gold-400/35 select-none overflow-hidden"
    >
      <!-- Full-bleed splash background image -->
      <img
        :src="splashBg"
        alt=""
        draggable="false"
        data-tauri-drag-region
        class="pointer-events-none absolute inset-0 h-full w-full object-cover select-none"
      />

      <!-- Subtle gradient scrim on the left calm space for crisp text readability -->
      <div
        data-tauri-drag-region
        class="pointer-events-none absolute inset-0 bg-gradient-to-r from-brand-950/65 via-brand-950/25 to-transparent"
      />

      <!-- Close button -->
      <button
        type="button"
        @click="emit('close')"
        class="absolute top-3 left-3 z-20 flex h-8 w-8 items-center justify-center rounded-lg bg-black/25 text-white/90 hover:bg-black/45 hover:text-white transition-colors backdrop-blur-sm border border-white/15"
        title="إغلاق شاشة الترحيب (Esc)"
        aria-label="إغلاق شاشة الترحيب"
      >
        <X class="w-4 h-4" />
      </button>

      <!-- Text & gold progress bar placed in the calm left area -->
      <div
        data-tauri-drag-region
        dir="rtl"
        class="relative z-10 flex h-full w-[58%] mr-auto flex-col justify-center px-7 sm:px-9 text-right"
      >
        <h1
          data-tauri-drag-region
          class="text-xl sm:text-2xl font-extrabold leading-snug tracking-tight text-white drop-shadow-sm mb-2"
        >
          نظام توزيع<br />القفة التضامنية
        </h1>

        <p
          data-tauri-drag-region
          class="text-xs sm:text-sm font-semibold text-gold-300/95 drop-shadow-sm mb-6 truncate"
        >
          {{ settingsStore.settings.org_name || 'جمعية البركة للتضامن والعمل الخيري' }}
        </p>

        <!-- Gold progress bar -->
        <div class="w-full h-1.5 rounded-full bg-white/15 overflow-hidden mb-2.5">
          <div class="h-full rounded-full bg-gradient-to-l from-gold-300 via-gold-400 to-gold-500 animate-splash-progress" />
        </div>

        <p data-tauri-drag-region class="text-[11px] text-emerald-100/85">
          جاري تهيئة الواجهة الأساسية... (Esc أو ✕ للتخطي)
        </p>
      </div>
    </div>
  </div>
</template>
