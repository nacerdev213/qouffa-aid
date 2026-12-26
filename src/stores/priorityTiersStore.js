import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { DEFAULT_PRIORITY_TIERS, normalizeTier } from '../utils/scoring'

export const usePriorityTiersStore = defineStore('priorityTiers', () => {
  const tiers = ref([])
  const loading = ref(false)
  const saving = ref(false)
  const error = ref('')

  // Always sorted descending by min_score, falling back to defaults before first load
  const activeTiers = computed(() => {
    const source = tiers.value.length > 0 ? tiers.value : DEFAULT_PRIORITY_TIERS
    return [...source]
      .sort((a, b) => {
        const diff = (Number(b.min_score ?? b.min) || 0) - (Number(a.min_score ?? a.min) || 0)
        if (diff !== 0) return diff
        return (Number(a.sort_order) || 0) - (Number(b.sort_order) || 0)
      })
      .map(normalizeTier)
  })

  const highestTier = computed(() => activeTiers.value[0] || null)

  async function fetchPriorityTiers() {
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('list_priority_tiers')
      tiers.value = Array.isArray(data) ? data : []
      return tiers.value
    } catch (err) {
      error.value = String(err)
      tiers.value = []
      return []
    } finally {
      loading.value = false
    }
  }

  async function upsertPriorityTier(payload) {
    saving.value = true
    error.value = ''
    try {
      const saved = await invoke('upsert_priority_tier', { payload })
      const idx = tiers.value.findIndex((t) => t.id === saved.id)
      if (idx >= 0) {
        tiers.value[idx] = saved
      } else {
        tiers.value.push(saved)
      }
      tiers.value.sort((a, b) => {
        const diff = (Number(b.min_score) || 0) - (Number(a.min_score) || 0)
        if (diff !== 0) return diff
        return (Number(a.sort_order) || 0) - (Number(b.sort_order) || 0)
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

  async function deletePriorityTier(id) {
    error.value = ''
    try {
      await invoke('delete_priority_tier', { id })
      tiers.value = tiers.value.filter((t) => t.id !== id)
      return { ok: true }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function resetDefaultPriorityTiers() {
    saving.value = true
    error.value = ''
    try {
      const data = await invoke('reset_default_priority_tiers')
      tiers.value = Array.isArray(data) ? data : []
      return { ok: true, data: tiers.value }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    } finally {
      saving.value = false
    }
  }

  return {
    tiers,
    activeTiers,
    highestTier,
    loading,
    saving,
    error,
    fetchPriorityTiers,
    upsertPriorityTier,
    deletePriorityTier,
    resetDefaultPriorityTiers,
  }
})
