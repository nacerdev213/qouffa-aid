<script setup>
import { ref, watch, onBeforeUnmount, nextTick } from 'vue'
import Cropper from 'cropperjs'
import { invoke } from '@tauri-apps/api/core'
import {
  X,
  Upload,
  Check,
  RotateCw,
  ZoomIn,
  ZoomOut,
  ImagePlus,
  ClipboardPaste,
  AlertCircle,
} from 'lucide-vue-next'

const props = defineProps({
  open: { type: Boolean, default: false },
  entityId: { type: String, default: 'avatar' },
  title: { type: String, default: 'قص الصورة الشخصية (1:1)' },
  initialImageSrc: { type: String, default: '' },
})

const emit = defineEmits(['close', 'saved'])

const fileInput = ref(null)
const imageEl = ref(null)
const imageSrc = ref('')
const saving = ref(false)
const error = ref('')
let cropper = null

function destroyCropper() {
  if (cropper) {
    cropper.destroy()
    cropper = null
  }
}

async function initCropper() {
  destroyCropper()
  await nextTick()
  if (!imageEl.value || !imageSrc.value) return
  cropper = new Cropper(imageEl.value, {
    aspectRatio: 1,
    viewMode: 1,
    dragMode: 'move',
    autoCropArea: 0.9,
    responsive: true,
    background: false,
    guides: true,
    center: true,
  })
}

function loadImageFile(file) {
  error.value = ''
  if (!file || !file.type.startsWith('image/')) {
    error.value = 'يرجى اختيار ملف صورة صالح (PNG, JPG, WebP).'
    return
  }
  const reader = new FileReader()
  reader.onload = async (ev) => {
    imageSrc.value = String(ev.target?.result || '')
    await initCropper()
  }
  reader.onerror = () => {
    error.value = 'تعذر قراءة ملف الصورة.'
  }
  reader.readAsDataURL(file)
}

function onFileChange(e) {
  const file = e.target?.files?.[0]
  if (file) {
    loadImageFile(file)
  }
  if (e.target) {
    e.target.value = ''
  }
}

function handlePaste(e) {
  if (!props.open) return
  const items = e.clipboardData?.items
  if (!items) return
  for (const item of items) {
    if (item.type && item.type.startsWith('image/')) {
      const file = item.getAsFile()
      if (file) {
        e.preventDefault()
        loadImageFile(file)
        return
      }
    }
  }
}

function rotateRight() {
  if (cropper) cropper.rotate(90)
}

function zoom(ratio) {
  if (cropper) cropper.zoom(ratio)
}

function clearSelection() {
  destroyCropper()
  imageSrc.value = ''
  error.value = ''
}

function canvasToWebpBlob(canvas, quality = 0.85) {
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => {
        if (blob) resolve(blob)
        else reject(new Error('تعذر تحويل الصورة إلى صيغة WebP.'))
      },
      'image/webp',
      quality
    )
  })
}

async function handleSave() {
  if (!cropper) {
    error.value = 'يرجى اختيار صورة أو لصقها أولاً.'
    return
  }
  saving.value = true
  error.value = ''
  try {
    const canvas = cropper.getCroppedCanvas({
      width: 300,
      height: 300,
      imageSmoothingEnabled: true,
      imageSmoothingQuality: 'high',
      fillColor: '#ffffff',
    })
    if (!canvas) {
      throw new Error('تعذر اقتصاص الصورة.')
    }

    const blob = await canvasToWebpBlob(canvas, 0.85)
    const buffer = await blob.arrayBuffer()
    const webpBytes = Array.from(new Uint8Array(buffer))

    const filename = await invoke('save_avatar', {
      entityId: props.entityId || 'avatar',
      webpBytes,
    })

    const dataUri = await invoke('get_avatar_base64', { filename }).catch(() =>
      canvas.toDataURL('image/webp', 0.85)
    )

    emit('saved', { filename, dataUri })
    clearSelection()
    emit('close')
  } catch (err) {
    error.value = String(err)
  } finally {
    saving.value = false
  }
}

function handleClose() {
  clearSelection()
  emit('close')
}

watch(
  () => [props.open, props.initialImageSrc],
  async ([isOpen, initialSrc]) => {
    if (isOpen) {
      window.addEventListener('paste', handlePaste)
      if (initialSrc) {
        error.value = ''
        imageSrc.value = initialSrc
        await initCropper()
      }
    } else {
      window.removeEventListener('paste', handlePaste)
      clearSelection()
    }
  },
  { immediate: true }
)

onBeforeUnmount(() => {
  window.removeEventListener('paste', handlePaste)
  destroyCropper()
})
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-[60] flex items-center justify-center bg-slate-900/60 backdrop-blur-[1px] p-4"
    @click.self="handleClose"
  >
    <div
      class="w-full max-w-lg rounded-2xl border border-slate-200 bg-white shadow-2xl overflow-hidden flex flex-col max-h-[90vh]"
      role="dialog"
      aria-modal="true"
    >
      <!-- Header -->
      <div class="flex items-center justify-between px-5 py-4 border-b border-slate-200 bg-slate-50">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-brand-700 text-white">
            <ImagePlus class="w-4 h-4" />
          </div>
          <div>
            <h3 class="text-sm sm:text-base font-bold text-slate-900">{{ title }}</h3>
            <p class="text-[11px] text-slate-500">يتم ضغط الصورة تلقائياً بصيغة WebP (300×300)</p>
          </div>
        </div>
        <button
          type="button"
          @click="handleClose"
          class="rounded-lg p-1.5 text-slate-500 hover:bg-slate-200/70 hover:text-slate-800"
          aria-label="إغلاق"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <div class="p-5 space-y-4 overflow-y-auto">
        <div
          v-if="error"
          class="flex items-start gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-xs font-semibold text-rose-700"
        >
          <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
          <span>{{ error }}</span>
        </div>

        <input
          ref="fileInput"
          type="file"
          accept="image/*"
          class="hidden"
          @change="onFileChange"
        />

        <!-- Picker / Paste drop area -->
        <div
          v-if="!imageSrc"
          class="rounded-xl border-2 border-dashed border-slate-300 bg-slate-50 p-8 text-center space-y-3"
        >
          <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-xl bg-brand-50 text-brand-700 border border-brand-100">
            <Upload class="w-6 h-6" />
          </div>
          <div class="space-y-1">
            <p class="text-sm font-bold text-slate-800">اختر صورة من جهازك</p>
            <p class="text-xs text-slate-500 flex items-center justify-center gap-1">
              <ClipboardPaste class="w-3.5 h-3.5" />
              <span>أو اضغط Ctrl+V للصق صورة مباشرة من الحافظة</span>
            </p>
          </div>
          <button
            type="button"
            @click="fileInput?.click()"
            class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 px-4 py-2 text-xs font-semibold text-white shadow-sm"
          >
            <Upload class="w-4 h-4" />
            <span>استعراض ملف صورة</span>
          </button>
        </div>

        <!-- Cropper workspace -->
        <div v-else class="space-y-3">
          <div class="relative h-72 w-full overflow-hidden rounded-xl border border-slate-200 bg-slate-900/5">
            <img
              ref="imageEl"
              :src="imageSrc"
              alt="معاينة القص"
              class="block max-w-full"
            />
          </div>

          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-1.5">
              <button
                type="button"
                @click="zoom(0.1)"
                title="تكبير"
                class="rounded-lg border border-slate-200 bg-white hover:bg-slate-50 p-2 text-slate-700"
              >
                <ZoomIn class="w-4 h-4" />
              </button>
              <button
                type="button"
                @click="zoom(-0.1)"
                title="تصغير"
                class="rounded-lg border border-slate-200 bg-white hover:bg-slate-50 p-2 text-slate-700"
              >
                <ZoomOut class="w-4 h-4" />
              </button>
              <button
                type="button"
                @click="rotateRight"
                title="تدوير 90 درجة"
                class="rounded-lg border border-slate-200 bg-white hover:bg-slate-50 p-2 text-slate-700"
              >
                <RotateCw class="w-4 h-4" />
              </button>
            </div>

            <button
              type="button"
              @click="fileInput?.click()"
              class="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 px-3 py-1.5 text-xs font-semibold text-slate-700"
            >
              <Upload class="w-3.5 h-3.5" />
              <span>تغيير الصورة</span>
            </button>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="flex items-center justify-end gap-2 px-5 py-3.5 border-t border-slate-200 bg-slate-50">
        <button
          type="button"
          @click="handleClose"
          class="rounded-lg border border-slate-200 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
        >
          إلغاء
        </button>
        <button
          type="button"
          :disabled="!imageSrc || saving"
          @click="handleSave"
          class="inline-flex items-center gap-1.5 rounded-lg bg-brand-700 hover:bg-brand-800 disabled:opacity-50 px-5 py-2 text-xs font-semibold text-white shadow-sm"
        >
          <Check class="w-4 h-4" />
          <span>{{ saving ? 'جارٍ الضغط والحفظ...' : 'اعتماد وحفظ الصورة' }}</span>
        </button>
      </div>
    </div>
  </div>
</template>
