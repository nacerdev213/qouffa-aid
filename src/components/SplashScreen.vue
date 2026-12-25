<script setup>
import { onMounted, onUnmounted } from 'vue'
import { X, MoonStar } from 'lucide-vue-next'

const emit = defineEmits(['close'])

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
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/60 backdrop-blur-sm p-4"
    role="dialog"
    aria-modal="true"
    aria-label="شاشة الترحيب"
  >
    <div
      data-tauri-drag-region
      class="relative w-full max-w-md rounded-2xl bg-gradient-to-br from-brand-900 via-brand-800 to-brand-700 p-8 text-center text-white shadow-2xl border border-gold-400/30 select-none overflow-hidden"
    >
      <!-- Close button -->
      <button
        type="button"
        @click="emit('close')"
        class="absolute top-3 left-3 flex h-8 w-8 items-center justify-center rounded-lg bg-white/10 text-white/80 hover:bg-white/20 hover:text-white transition-colors"
        title="إغلاق شاشة الترحيب (Esc)"
        aria-label="إغلاق شاشة الترحيب"
      >
        <X class="w-4 h-4" />
      </button>

      <!-- Subtle decorative glow -->
      <div
        data-tauri-drag-region
        class="pointer-events-none absolute -top-16 -right-16 h-40 w-40 rounded-full bg-gold-400/15 blur-2xl"
      />
      <div
        data-tauri-drag-region
        class="pointer-events-none absolute -bottom-16 -left-16 h-40 w-40 rounded-full bg-brand-500/20 blur-2xl"
      />

      <!-- Gold Emblem -->
      <div
        data-tauri-drag-region
        class="mx-auto mb-5 flex h-20 w-20 items-center justify-center rounded-2xl bg-gradient-to-br from-gold-400 to-gold-600 text-brand-900 shadow-lg ring-4 ring-gold-400/25"
      >
        <MoonStar class="w-10 h-10" />
      </div>

      <h1 data-tauri-drag-region class="text-xl font-extrabold tracking-tight text-white mb-1.5">
        منظومة تسيير توزيع قفة رمضان
      </h1>
      <p data-tauri-drag-region class="text-xs font-medium text-gold-100/90 mb-6">
        تنظيم ملفات الأسر المستفيدة وترتيب الأولويات — عمل محلي بالكامل
      </p>

      <!-- Progress bar -->
      <div class="w-full h-1.5 rounded-full bg-white/15 overflow-hidden mb-3">
        <div class="h-full rounded-full bg-gradient-to-l from-gold-400 to-gold-500 animate-splash-progress" />
      </div>

      <p data-tauri-drag-region class="text-[11px] text-emerald-100/80">
        جاري تهيئة الواجهة الأساسية... (اضغط Esc أو ✕ للتخطي الفوري)
      </p>
    </div>
  </div>
</template>
