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
  pending_task_id: string | null
  dida_project_id: string | null
  dida_task_id: string | null
  dida_sync_status: DidaSyncStatus | null
  dida_synced_at: string | null
  dida_sync_error: string | null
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
  reminderVolume: number
  warnSoundKind: ReminderSoundKind
  nearSoundKind: ReminderSoundKind
  dueSoundEnabled: boolean
  dueSoundKind: ReminderSoundKind
  overdueSoundEnabled: boolean
  overdueSoundKind: ReminderSoundKind
}

export interface Reminder {
  node: string
  level: 'warn' | 'near' | 'due' | 'overdue'
  title: string
  body: string
  notify: boolean
  sound: boolean
  soundKind: ReminderSoundKind
}

export type ReminderSoundKind = 'gentle' | 'clear' | 'prominent' | 'urgent' | 'custom'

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

export type PendingTaskSource = 'manual' | 'dida'
export type DidaSyncStatus = 'pending' | 'success' | 'failed'

export interface PendingTask {
  id: string
  title: string
  note: string | null
  estSeconds: number | null
  tag: string | null
  targetDate: string | null
  source: PendingTaskSource
  didaProjectId: string | null
  didaTaskId: string | null
  createdAt: string
  updatedAt: string
}

export interface PendingTaskInput {
  title: string
  note?: string | null
  estSeconds?: number | null
  tag?: string | null
  targetDate?: string | null
  source?: PendingTaskSource
  didaProjectId?: string | null
  didaTaskId?: string | null
}

export type DidaSyncErrorKind =
  | 'cli_missing'
  | 'not_logged_in'
  | 'timeout'
  | 'parse'
  | 'network'

export interface DidaSyncError {
  kind: DidaSyncErrorKind
  message: string
}

export interface DidaCandidate {
  projectId: string
  taskId: string
  title: string
  note: string | null
  dueDate: string | null
  assignee: string | null
  ownerKnown: boolean
}

export interface DidaIgnoredTask {
  projectId: string
  taskId: string
  title: string | null
  ignoredAt: string
}

export interface DidaCliStatus {
  installed: boolean
  loggedIn: boolean
  cliPath: string
  message: string
  helpUrl: string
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
export const setUiFontScale = (scale: number) =>
  invoke<number>('set_ui_font_scale', { scale: Math.round(Number(scale)) })
export const applyBackgroundMode = (mode: BackgroundMode, opacity: number) =>
  invoke<BackgroundModeResult>('apply_background_mode', { mode, opacity: Number(opacity) })
export const getWidgetBackgroundMode = () => invoke<BackgroundModeResult>('get_widget_background_mode')
export const setWidgetIdleFade = (faded: boolean) => invoke<void>('set_widget_idle_fade', { faded })
export const setIdleFadeOpacity = (opacity: number) =>
  invoke<void>('set_idle_fade_opacity', { opacity: Number(opacity) })

export const setWidgetHeight = (height: number) => invoke<void>('set_widget_height', { height })
export const deleteTask = (taskId: string) => invoke<void>('delete_task', { taskId })
export const deleteTasks = (ids: string[]) => invoke<void>('delete_tasks', { ids })


export const listPendingTasks = () => invoke<PendingTask[]>('list_pending_tasks')
export const createPendingTask = (input: PendingTaskInput) =>
  invoke<PendingTask>('create_pending_task', { input })
export const updatePendingTask = (id: string, input: PendingTaskInput) =>
  invoke<PendingTask>('update_pending_task', { id, input })
export const deletePendingTask = (id: string) => invoke<void>('delete_pending_task', { id })
export const startPendingTask = (id: string) => invoke<Task>('start_pending_task', { id })

export const listDidaCandidates = (
  options: { username?: string | null; dueFrom?: string | null; dueTo?: string | null } = {},
) =>
  invoke<DidaCandidate[]>('list_dida_candidates', {
    username: options.username ?? null,
    dueFrom: options.dueFrom ?? null,
    dueTo: options.dueTo ?? null,
  })
export const importDidaCandidates = (candidates: DidaCandidate[]) =>
  invoke<PendingTask[]>('import_dida_candidates', { candidates })
export const ignoreDidaTasks = (candidates: DidaCandidate[]) =>
  invoke<DidaIgnoredTask[]>('ignore_dida_tasks', { candidates })
export const listDidaIgnoredTasks = () => invoke<DidaIgnoredTask[]>('list_dida_ignored_tasks')
export const deleteDidaIgnoredTask = (projectId: string, taskId: string) =>
  invoke<void>('delete_dida_ignored_task', { projectId, taskId })
export const retryDidaSync = (taskId: string) => invoke<void>('retry_dida_sync', { taskId })

export const checkReminders = (expectedTaskId: string) =>
  invoke<ReminderCheck>('check_reminders', { expectedTaskId })
export const checkDidaCli = (cliPath?: string | null) =>
  invoke<DidaCliStatus>('check_dida_cli', { cliPath: cliPath ?? null })
export const setReminderMuted = (expectedTaskId: string, muted: boolean) =>
  invoke<Task>('set_reminder_muted', { expectedTaskId, muted })
export const sendReminderNotification = (taskId: string, node: string, level: Reminder['level'], title: string, body: string) =>
  invoke<void>('send_reminder_notification', { taskId, node, level, title, body })
