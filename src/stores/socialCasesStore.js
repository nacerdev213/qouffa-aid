import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export const useSocialCasesStore = defineStore('socialCases', () => {
  const cases = ref([])
  const loading = ref(false)
  const saving = ref(false)
  const error = ref('')

  const casesById = computed(() => {
    const map = new Map()
    for (const c of cases.value) {
      map.set(c.id, c)
    }
    return map
  })

  async function fetchSocialCases() {
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('list_social_cases')
      cases.value = Array.isArray(data) ? data : []
      return cases.value
    } catch (err) {
      error.value = String(err)
      cases.value = []
      return []
    } finally {
      loading.value = false
    }
  }

  async function upsertSocialCase(payload) {
    saving.value = true
    error.value = ''
    try {
      const saved = await invoke('upsert_social_case', { payload })
      const idx = cases.value.findIndex((c) => c.id === saved.id)
      if (idx >= 0) {
        cases.value[idx] = saved
      } else {
        cases.value.push(saved)
      }
      cases.value.sort((a, b) => {
        if (a.sort_order !== b.sort_order) return a.sort_order - b.sort_order
        return (a.name || '').localeCompare(b.name || '', 'ar')
      })
      return { ok: true, data: saved }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  async function deleteSocialCase(id) {
    error.value = ''
    try {
      await invoke('delete_social_case', { id })
      cases.value = cases.value.filter((c) => c.id !== id)
      return { ok: true }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  return {
    cases,
    casesById,
    loading,
    saving,
    error,
    fetchSocialCases,
    upsertSocialCase,
    deleteSocialCase,
  }
})
