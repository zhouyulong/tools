import { invoke } from '@tauri-apps/api/core'

export type BackgroundMode = 'glass' | 'translucent' | 'opaque'
export interface BackgroundModeResult {
  requested: BackgroundMode
  effective: BackgroundMode
  backgroundOpacity: number
}

export interface Task {
  id: string
  name: string
  est_seconds: number
  status: string
  tag: string | null
  net_seconds: number
  created_at: string
  finished_at: string | null
  paused_since: string | null
  reminder_muted: boolean
}

export interface ReminderConfig {
  reminderEnabled: boolean
  warnEnabled: boolean
  warnPercent: number
  nearEnabled: boolean
  nearPercent: number
  dueEnabled: boolean
  duePercent: number
  overdueEnabled: boolean
  overdueNotify: boolean
  overdueIntervalMinutes: number
  warnSound: boolean
  nearSound: boolean
  dueNotify: boolean
}

export interface Reminder {
  node: string
  level: 'warn' | 'near' | 'due' | 'overdue'
  title: string
  body: string
  notify: boolean
  sound: boolean
}

export interface ReminderCheck {
  netSeconds: number
  config: ReminderConfig
  reminders: Reminder[]
}

export interface Segment {
  started_at: string
  ended_at: string
  kind: string
}

export interface Event {
  id: number
  at: string
  kind: string
  detail: string | null
}

export interface TaskDetail {
  task: Task
  segments: Segment[]
  events: Event[]
}

export interface TaskPresets {
  tags: string[]
  durationMinutes: number[]
}

export const PAUSE_REASONS = [
  { value: 'rest', label: '临时离开' },
  { value: 'disturbance', label: '被干扰' },
  { value: 'switch', label: '切换任务' },
  { value: 'other', label: '其他' },
] as const

export const createTask = (name: string, estSeconds: number, tag?: string | null, parentTaskId?: string) =>
  invoke<Task>('create_task', {
    name,
    estSeconds: Math.round(estSeconds),
    tag: tag ?? null,
    parentTaskId: parentTaskId ?? null,
  })
export const pause = (reason: string) => invoke<Task>('pause', { reason })
export const resume = (expectedTaskId: string): Promise<Task> => invoke<Task>('resume', { expectedTaskId })
export const finishTask = (expectedTaskId: string): Promise<Task> => invoke<Task>('finish_task', { expectedTaskId })
export const abandonTask = (expectedTaskId: string): Promise<Task> => invoke<Task>('abandon_task', { expectedTaskId })
export const currentTask = () => invoke<Task | null>('current_task')
export const listFinished = () => invoke<Task[]>('list_finished')
export const openHistory = () => invoke<void>('open_history')
export const openSettings = () => invoke<void>('open_settings')

export const listPaused = () => invoke<Task[]>('list_paused')
export const getTaskPresets = () => invoke<TaskPresets>('list_task_presets')
export const addTagPreset = (name: string) => invoke<TaskPresets>('add_tag_preset', { name })
export const updateTagPreset = (oldName: string, newName: string) =>
  invoke<TaskPresets>('update_tag_preset', { oldName, newName })
export const deleteTagPreset = (name: string) => invoke<TaskPresets>('delete_tag_preset', { name })
export const addDurationPreset = (minutes: number) =>
  invoke<TaskPresets>('add_duration_preset', { minutes: Number(minutes) })
export const updateDurationPreset = (oldMinutes: number, newMinutes: number) =>
  invoke<TaskPresets>('update_duration_preset', { oldMinutes: Number(oldMinutes), newMinutes: Number(newMinutes) })
export const deleteDurationPreset = (minutes: number) =>
  invoke<TaskPresets>('delete_duration_preset', { minutes: Number(minutes) })
export const taskDetail = (id: string) => invoke<TaskDetail>('task_detail', { taskId: id })
export const getSetting = (key: string) => invoke<string | null>('get_setting', { key })
export const setSetting = (key: string, value: string) =>
  invoke<void>('set_setting', { key, value })
export const saveSettings = (values: Record<string, string>) =>
  invoke<void>('set_settings', { values })
export const applyBackgroundMode = (mode: BackgroundMode, opacity: number) =>
  invoke<BackgroundModeResult>('apply_background_mode', { mode, opacity: Number(opacity) })
export const getWidgetBackgroundMode = () => invoke<BackgroundModeResult>('get_widget_background_mode')
export const setWidgetIdleFade = (faded: boolean) => invoke<void>('set_widget_idle_fade', { faded })
export const setIdleFadeOpacity = (opacity: number) =>
  invoke<void>('set_idle_fade_opacity', { opacity: Number(opacity) })

export const setWidgetHeight = (height: number) => invoke<void>('set_widget_height', { height })
export const deleteTask = (taskId: string) => invoke<void>('delete_task', { taskId })
export const deleteTasks = (ids: string[]) => invoke<void>('delete_tasks', { ids })


export const checkReminders = (expectedTaskId: string) =>
  invoke<ReminderCheck>('check_reminders', { expectedTaskId })
export const setReminderMuted = (expectedTaskId: string, muted: boolean) =>
  invoke<Task>('set_reminder_muted', { expectedTaskId, muted })
export const sendReminderNotification = (taskId: string, node: string, level: Reminder['level'], title: string, body: string) =>
  invoke<void>('send_reminder_notification', { taskId, node, level, title, body })
