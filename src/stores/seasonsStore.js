import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useSettingsStore } from './settingsStore'

export const useSeasonsStore = defineStore('seasons', () => {
  const seasons = ref([])
  const activeSeasonId = ref('')
  const loading = ref(false)
  const error = ref('')

  const activeSeason = computed(() => {
    return seasons.value.find((s) => s.id === activeSeasonId.value) || null
  })

  async function fetchSeasons(switchToSeasonId = null) {
    loading.value = true
    error.value = ''
    try {
      const data = await invoke('list_seasons', {
        activeSeasonId: switchToSeasonId || null,
      })
      seasons.value = Array.isArray(data) ? data : []

      const settingsStore = useSettingsStore()
      if (switchToSeasonId) {
        activeSeasonId.value = switchToSeasonId
        settingsStore.settings.active_season_id = switchToSeasonId
      } else if (
        settingsStore.settings.active_season_id &&
        seasons.value.some((s) => s.id === settingsStore.settings.active_season_id)
      ) {
        activeSeasonId.value = settingsStore.settings.active_season_id
      } else if (seasons.value.length > 0) {
        activeSeasonId.value = seasons.value[0].id
      }
      return seasons.value
    } catch (err) {
      error.value = String(err)
      return []
    } finally {
      loading.value = false
    }
  }

  async function setActiveSeason(seasonId) {
    if (!seasonId || seasonId === activeSeasonId.value) return { ok: true }
    error.value = ''
    try {
      const data = await invoke('list_seasons', { activeSeasonId: seasonId })
      seasons.value = Array.isArray(data) ? data : seasons.value
      activeSeasonId.value = seasonId
      const settingsStore = useSettingsStore()
      settingsStore.settings.active_season_id = seasonId
      return { ok: true }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function createSeason(
    name,
    year,
    migrateFromId = null,
    basketPeriod = 'monthly',
    cyclesCount = 1
  ) {
    error.value = ''
    try {
      const created = await invoke('create_season', {
        name: String(name || '').trim(),
        year: Number(year),
        migrateFromId: migrateFromId || null,
        basketPeriod: basketPeriod || 'monthly',
        cyclesCount: Number(cyclesCount) >= 1 ? Number(cyclesCount) : 1,
      })
      await fetchSeasons()
      return { ok: true, data: created }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function updateSeasonPeriod(seasonId, basketPeriod, cyclesCount) {
    error.value = ''
    try {
      const updated = await invoke('update_season_period', {
        id: seasonId,
        basketPeriod,
        cyclesCount: Number(cyclesCount),
      })
      const idx = seasons.value.findIndex((s) => s.id === updated.id)
      if (idx >= 0) {
        seasons.value[idx] = updated
      }
      return { ok: true, data: updated }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  async function deleteSeason(seasonId) {
    error.value = ''
    try {
      const nextActiveId = await invoke('delete_season', { id: seasonId })
      await fetchSeasons(nextActiveId || null)
      return { ok: true, activeSeasonId: activeSeasonId.value }
    } catch (err) {
      const msg = String(err)
      error.value = msg
      return { ok: false, error: msg }
    }
  }

  return {
    seasons,
    activeSeasonId,
    activeSeason,
    loading,
    error,
    fetchSeasons,
    setActiveSeason,
    createSeason,
    updateSeasonPeriod,
    deleteSeason,
  }
})
