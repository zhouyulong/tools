import { writable } from 'svelte/store'
import { getTaskPresets, type TaskPresets } from './api'

export const DEFAULT_TASK_PRESETS: TaskPresets = {
  tags: ['科研', '行政', '杂务'],
  durationMinutes: [15, 25, 45, 60, 120],
}

export const taskPresets = writable<TaskPresets>(DEFAULT_TASK_PRESETS)

export function setTaskPresets(value: TaskPresets) {
  taskPresets.set(value)
}

export async function loadTaskPresets() {
  const value = await getTaskPresets()
  taskPresets.set(value)
  return value
}
