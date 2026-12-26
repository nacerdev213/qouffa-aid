import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref({
    id: 1,
    org_name: 'جمعية البركة للتضامن والعمل الخيري',
    license_number: '',
    wilaya: '',
    phone: '',
    email: '',
    address: '',
    logo_filename: '',
    header_lines: '',
    active_season_id: null,
    updated_at: '',
  })
  const loading = ref(false)
  const saving = ref(false)
  const error = ref('')

  async function fetchSettings() {
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('get_settings')
      if (data) {
        settings.value = data
      }
      return data
    } catch (err) {
      error.value = String(err)
      return null
    } finally {
      loading.value = false
    }
  }

  async function saveSettings(payload) {
    saving.value = true
    error.value = ''
    try {
      const updated = await invoke('update_settings', { payload })
      if (updated) {
        settings.value = updated
      }
      return { ok: true, data: updated }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  return {
    settings,
    loading,
    saving,
    error,
    fetchSettings,
    saveSettings,
  }
})
