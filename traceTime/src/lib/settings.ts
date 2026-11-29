export const REMINDER_SETTING_KEYS = [
  'reminder_enabled',
  'reminder_warn_enabled',
  'reminder_warn_percent',
  'reminder_warn_sound',
  'reminder_warn_sound_kind',
  'reminder_near_enabled',
  'reminder_near_percent',
  'reminder_near_sound',
  'reminder_near_sound_kind',
  'reminder_due_enabled',
  'reminder_due_percent',
  'reminder_due_notify',
  'reminder_due_sound_enabled',
  'reminder_due_sound_kind',
  'reminder_overdue_enabled',
  'reminder_overdue_notify',
  'reminder_overdue_sound_enabled',
  'reminder_overdue_sound_kind',
  'reminder_overdue_interval_minutes',
  'reminder_volume',
  'reminder_custom_sound_data',
  'reminder_custom_sound_name',
  'ui_font_scale',
]

export const DIDA_SETTING_KEYS = [
  'dida_sync_enabled',
  'dida_cli_path',
  'dida_username',
] as const

export const DIDA_SYNC_ENABLED_KEY = 'dida_sync_enabled' as const
export const DIDA_CLI_PATH_KEY = 'dida_cli_path' as const
export const DIDA_USERNAME_KEY = 'dida_username' as const
export const DEFAULT_DIDA_CLI_PATH = 'dida'

export const BACKGROUND_MODES = ['glass', 'translucent', 'opaque'] as const
export const DEFAULT_BACKGROUND_MODE = 'glass' as const
export const BACKGROUND_MODE_KEY = 'background_mode' as const
export const BACKGROUND_OPACITY_KEY = 'background_opacity' as const
export const DEFAULT_BACKGROUND_OPACITY = 78
export const BACKGROUND_OPACITY_MIN = 40
export const BACKGROUND_OPACITY_MAX = 90
export const IDLE_FADE_OPACITY_KEY = 'idle_fade_opacity' as const
export const DEFAULT_IDLE_FADE_OPACITY = 20
export const IDLE_FADE_OPACITY_MIN = 10
export const IDLE_FADE_OPACITY_MAX = 90
export const HISTORY_SIDEBAR_WIDTH_KEY = 'history_sidebar_width'
export const DEFAULT_HISTORY_SIDEBAR_WIDTH = 280
export const HISTORY_SIDEBAR_WIDTH_MIN = 220
export const HISTORY_SIDEBAR_WIDTH_MAX = 520
export const UI_FONT_SCALE_KEY = 'ui_font_scale'
export const DEFAULT_UI_FONT_SCALE = 100
export const UI_FONT_SCALE_MIN = 80
export const UI_FONT_SCALE_MAX = 150

export function normalizeHistorySidebarWidth(value: unknown): number {
  const parsed = Number(String(value ?? '').trim())
  return Number.isInteger(parsed)
    && parsed >= HISTORY_SIDEBAR_WIDTH_MIN
    && parsed <= HISTORY_SIDEBAR_WIDTH_MAX
    ? parsed
    : DEFAULT_HISTORY_SIDEBAR_WIDTH
}

export function normalizeUiFontScale(value: unknown): number {
  const parsed = Number(String(value ?? '').trim())
  return Number.isInteger(parsed)
    && parsed >= UI_FONT_SCALE_MIN
    && parsed <= UI_FONT_SCALE_MAX
    ? parsed
    : DEFAULT_UI_FONT_SCALE
}

export type ReminderSettingKey = typeof REMINDER_SETTING_KEYS[number]
export type ReminderSettingValues = Record<ReminderSettingKey, string>
export type BackgroundMode = typeof BACKGROUND_MODES[number]
export const REMINDER_CUSTOM_SOUND_DATA_KEY = 'reminder_custom_sound_data' as const
export const REMINDER_CUSTOM_SOUND_NAME_KEY = 'reminder_custom_sound_name' as const
export const REMINDER_CUSTOM_SOUND_MAX_BYTES = 1024 * 1024
export const REMINDER_CUSTOM_SOUND_MAX_SECONDS = 5
export const REMINDER_CUSTOM_SOUND_MAX_DATA_LENGTH = 1_600_000

export type ReminderSoundKind = 'gentle' | 'clear' | 'prominent' | 'urgent' | 'custom'
export const REMINDER_SOUND_KINDS: readonly ReminderSoundKind[] = ['gentle', 'clear', 'prominent', 'urgent', 'custom']
export const REMINDER_SOUND_LABELS: Record<ReminderSoundKind, string> = {
  gentle: '轻柔',
  clear: '清晰',
  prominent: '明显',
  urgent: '紧急',
  custom: '自定义 MP3',
}
export function isReminderCustomSoundData(value: unknown): value is string {
  return typeof value === 'string'
    && value.startsWith('data:audio/mpeg;base64,')
    && value.length <= REMINDER_CUSTOM_SOUND_MAX_DATA_LENGTH
}

export function normalizeReminderCustomSoundName(value: unknown): string {
  const name = String(value ?? '').trim()
  return name.length <= 200 ? name : ''
}
export type SettingKey = ReminderSettingKey | typeof BACKGROUND_MODE_KEY | typeof BACKGROUND_OPACITY_KEY | typeof IDLE_FADE_OPACITY_KEY | typeof DIDA_SYNC_ENABLED_KEY | typeof DIDA_CLI_PATH_KEY | typeof DIDA_USERNAME_KEY
export type SettingValues = ReminderSettingValues & Record<typeof BACKGROUND_MODE_KEY, BackgroundMode> & Record<typeof BACKGROUND_OPACITY_KEY, string> & Record<typeof IDLE_FADE_OPACITY_KEY, string> & Record<typeof DIDA_SYNC_ENABLED_KEY, string> & Record<typeof DIDA_CLI_PATH_KEY, string> & Record<typeof DIDA_USERNAME_KEY, string>

export type SettingSpec = {
  key: ReminderSettingKey
  label: string
  kind: 'boolean' | 'number' | 'choice' | 'text' | 'custom-sound-data'
  default: string
  min?: number
  max?: number
  choices?: readonly string[]
}

export const SETTINGS: readonly SettingSpec[] = [
  { key: 'reminder_enabled', label: '启用提醒', kind: 'boolean', default: 'true' },
  { key: 'reminder_warn_enabled', label: '提前预警视觉提醒', kind: 'boolean', default: 'true' },
  { key: 'reminder_warn_percent', label: '第 1 档触发百分比', kind: 'number', default: '75', min: 1, max: 1000 },
  { key: 'reminder_warn_sound', label: '提前预警声音', kind: 'boolean', default: 'false' },
  { key: 'reminder_warn_sound_kind', label: '提前预警铃声', kind: 'choice', default: 'clear', choices: REMINDER_SOUND_KINDS },
  { key: 'reminder_near_enabled', label: '临近截止视觉提醒', kind: 'boolean', default: 'true' },
  { key: 'reminder_near_percent', label: '第 2 档触发百分比', kind: 'number', default: '90', min: 1, max: 1000 },
  { key: 'reminder_near_sound', label: '临近截止声音', kind: 'boolean', default: 'false' },
  { key: 'reminder_near_sound_kind', label: '临近截止铃声', kind: 'choice', default: 'prominent', choices: REMINDER_SOUND_KINDS },
  { key: 'reminder_due_enabled', label: '到期视觉提醒', kind: 'boolean', default: 'true' },
  { key: 'reminder_due_percent', label: '第 3 档触发百分比', kind: 'number', default: '100', min: 1, max: 1000 },
  { key: 'reminder_due_notify', label: '到期系统通知', kind: 'boolean', default: 'true' },
  { key: 'reminder_due_sound_enabled', label: '到期应用内声音', kind: 'boolean', default: 'true' },
  { key: 'reminder_due_sound_kind', label: '到期铃声', kind: 'choice', default: 'urgent', choices: REMINDER_SOUND_KINDS },
  { key: 'reminder_overdue_enabled', label: '启用超时提醒', kind: 'boolean', default: 'true' },
  { key: 'reminder_overdue_notify', label: '超时系统通知', kind: 'boolean', default: 'true' },
  { key: 'reminder_overdue_sound_enabled', label: '超时应用内声音', kind: 'boolean', default: 'true' },
  { key: 'reminder_overdue_sound_kind', label: '超时铃声', kind: 'choice', default: 'urgent', choices: REMINDER_SOUND_KINDS },
  { key: 'reminder_overdue_interval_minutes', label: '超时重复周期', kind: 'number', default: '10', min: 1, max: 1440 },
  { key: 'reminder_volume', label: '提醒音量', kind: 'number', default: '70', min: 0, max: 100 },
  { key: 'reminder_custom_sound_data', label: '自定义 MP3 铃声', kind: 'custom-sound-data', default: '' },
  { key: 'reminder_custom_sound_name', label: '自定义 MP3 名称', kind: 'text', default: '', max: 200 },
  { key: 'ui_font_scale', label: '界面字体缩放', kind: 'number', default: '100', min: 80, max: 150 },
]

const SPEC_BY_KEY = new Map(SETTINGS.map(spec => [spec.key, spec]))

export function defaultReminderSettings(): ReminderSettingValues {
  return Object.fromEntries(SETTINGS.map(spec => [spec.key, spec.default])) as ReminderSettingValues
}

export function defaultSettings(): SettingValues {
  return {
    ...defaultReminderSettings(),
    background_mode: DEFAULT_BACKGROUND_MODE,
    background_opacity: String(DEFAULT_BACKGROUND_OPACITY),
    idle_fade_opacity: String(DEFAULT_IDLE_FADE_OPACITY),
    dida_sync_enabled: 'false',
    dida_cli_path: DEFAULT_DIDA_CLI_PATH,
    dida_username: '',
  }
}

export function normalizeBackgroundMode(value: unknown): BackgroundMode {
  const normalized = String(value ?? '').trim()
  return BACKGROUND_MODES.includes(normalized as BackgroundMode)
    ? normalized as BackgroundMode
    : DEFAULT_BACKGROUND_MODE
}

export function normalizeBackgroundOpacity(value: unknown): number {
  const parsed = Number(String(value ?? '').trim())
  return Number.isInteger(parsed)
    && parsed >= BACKGROUND_OPACITY_MIN
    && parsed <= BACKGROUND_OPACITY_MAX
    ? parsed
    : DEFAULT_BACKGROUND_OPACITY
}

export function normalizeIdleFadeOpacity(value: unknown): number {
  const parsed = Number(String(value ?? '').trim())
  return Number.isInteger(parsed)
    && parsed >= IDLE_FADE_OPACITY_MIN
    && parsed <= IDLE_FADE_OPACITY_MAX
    ? parsed
    : DEFAULT_IDLE_FADE_OPACITY
}

export function backgroundClass(mode: BackgroundMode): `background-${BackgroundMode}` {
  return `background-${mode}`
}

function normalizeValue(spec: SettingSpec, raw: string, stored = false): string | undefined {
  const value = raw.trim()
  if (spec.kind === 'boolean') {
    if (stored && (value === '1' || value === '0')) return String(value === '1')
    return value === 'true' || value === 'false' ? value : undefined
  }
  if (spec.kind === 'choice') {
    return spec.choices!.includes(value) ? value : undefined
  }
  if (spec.kind === 'text') {
    return value.length <= (spec.max ?? 200) ? value : undefined
  }
  if (spec.kind === 'custom-sound-data') {
    return raw === '' || isReminderCustomSoundData(raw) ? raw : undefined
  }
  if (stored && !/^[+-]?\d+$/.test(value)) return undefined
  const parsed = Number(value)
  return Number.isInteger(parsed) && parsed >= spec.min! && parsed <= spec.max! ? String(parsed) : undefined
}

// Loading is tolerant and field-local. Only saving sorts thresholds and rejects invalid edits.
export async function loadStoredSettings(get: (key: SettingKey) => Promise<string | null>) {
  const values = defaultSettings()
  let hasInvalidValues = false
  let readFailed = false
  const keys = [...REMINDER_SETTING_KEYS, BACKGROUND_MODE_KEY, BACKGROUND_OPACITY_KEY, IDLE_FADE_OPACITY_KEY, ...DIDA_SETTING_KEYS] as const
  const results = await Promise.allSettled(keys.map(async key => get(key)))
  keys.forEach((key, index) => {
    const result = results[index]
    if (result.status === 'rejected') {
      readFailed = true
      return
    }
    const raw = result.value
    if (raw === null) return
    if (typeof raw !== 'string') {
      hasInvalidValues = true
      return
    }
    const value = raw.trim()
    if (key === BACKGROUND_MODE_KEY) {
      const mode = normalizeBackgroundMode(value)
      if (mode === value) values[key] = mode
      else hasInvalidValues = true
    } else if (key === BACKGROUND_OPACITY_KEY) {
      const opacity = normalizeBackgroundOpacity(value)
      if (String(opacity) === value) values[key] = String(opacity)
      else hasInvalidValues = true
    } else if (key === IDLE_FADE_OPACITY_KEY) {
      const opacity = normalizeIdleFadeOpacity(value)
      if (String(opacity) === value) values[key] = String(opacity)
      else hasInvalidValues = true
    } else if (key === DIDA_SYNC_ENABLED_KEY) {
      if (value === 'true' || value === 'false' || value === '1' || value === '0') {
        values[key] = value === '1' ? 'true' : value === '0' ? 'false' : value
      } else hasInvalidValues = true
    } else if (key === DIDA_CLI_PATH_KEY || key === DIDA_USERNAME_KEY) {
      values[key] = value
    } else {
      const normalized = normalizeValue(SPEC_BY_KEY.get(key)!, value, true)
      if (normalized === undefined) hasInvalidValues = true
      else values[key] = normalized
    }
  })
  if (values.reminder_custom_sound_data === '') {
    for (const key of [
      'reminder_warn_sound_kind',
      'reminder_near_sound_kind',
      'reminder_due_sound_kind',
      'reminder_overdue_sound_kind',
    ] as const) {
      if (values[key] === 'custom') {
        values[key] = SPEC_BY_KEY.get(key)!.default
      }
    }
  }
  return { values, hasInvalidValues, readFailed }
}

export function normalizeReminderSettings(
  input: Partial<Record<ReminderSettingKey, string>>,
): { values: ReminderSettingValues; errors: string[] } {
  const values = defaultReminderSettings()
  const errors: string[] = []

  for (const key of REMINDER_SETTING_KEYS) {
    const spec = SPEC_BY_KEY.get(key)!
    const raw = input[key]
    if (raw === undefined || raw === null) continue
    const value = normalizeValue(spec, raw)
    if (value !== undefined) values[key] = value
    else if (spec.kind === 'boolean') errors.push(`${spec.label}必须为 true 或 false`)
    else if (spec.kind === 'custom-sound-data') errors.push('自定义 MP3 铃声无效，请重新上传')
    else if (spec.kind === 'text') errors.push(`${spec.label}不能超过 ${spec.max ?? 200} 个字符`)
    else errors.push(`${spec.label}必须是 ${spec.min}–${spec.max} 的整数`)
  }

  if (values.reminder_custom_sound_data === '') {
    for (const key of [
      'reminder_warn_sound_kind',
      'reminder_near_sound_kind',
      'reminder_due_sound_kind',
      'reminder_overdue_sound_kind',
    ] as const) {
      if (values[key] === 'custom') values[key] = SETTINGS.find(spec => spec.key === key)!.default
    }
  }

  if (errors.length === 0) {
    const ordered = [
      Number(values.reminder_warn_percent),
      Number(values.reminder_near_percent),
      Number(values.reminder_due_percent),
    ].sort((a, b) => a - b)
    values.reminder_warn_percent = String(ordered[0])
    values.reminder_near_percent = String(ordered[1])
    values.reminder_due_percent = String(ordered[2])
  }

  return { values, errors }
}

export function normalizeSettings(
  input: Partial<Record<SettingKey, string>>,
): { values: SettingValues; errors: string[] } {
  const reminder = normalizeReminderSettings(input)
  const rawBackground = input.background_mode
  const background = normalizeBackgroundMode(rawBackground)
  const rawOpacity = input.background_opacity
  const opacity = normalizeBackgroundOpacity(rawOpacity)
  const rawIdleOpacity = input.idle_fade_opacity
  const idleOpacity = normalizeIdleFadeOpacity(rawIdleOpacity)
  const errors = [...reminder.errors]
  if (rawBackground !== undefined && String(rawBackground).trim() !== background) {
    errors.push('背景模式必须为 glass、translucent 或 opaque')
  }
  if (rawOpacity !== undefined && String(opacity) !== String(rawOpacity).trim()) {
    errors.push(`背景透明度必须是 ${BACKGROUND_OPACITY_MIN}–${BACKGROUND_OPACITY_MAX} 的整数`)
  }
  if (rawIdleOpacity !== undefined && String(idleOpacity) !== String(rawIdleOpacity).trim()) {
    errors.push(`闲置不透明度必须是 ${IDLE_FADE_OPACITY_MIN}–${IDLE_FADE_OPACITY_MAX} 的整数`)
  }
  const rawDidaEnabled = input.dida_sync_enabled
  const didaEnabled = rawDidaEnabled === undefined || String(rawDidaEnabled).trim() === ''
    ? undefined
    : String(rawDidaEnabled).trim()
  if (didaEnabled !== undefined && didaEnabled !== 'true' && didaEnabled !== 'false') {
    errors.push('滴答回写启用状态必须为 true 或 false')
  }
  const didaCliPath = String(input.dida_cli_path ?? '').trim() || DEFAULT_DIDA_CLI_PATH
  const didaUsername = String(input.dida_username ?? '').trim()
  if (errors.length > 0) return { values: defaultSettings(), errors }
  return {
    values: {
      ...reminder.values,
      background_mode: background,
      background_opacity: String(opacity),
      idle_fade_opacity: String(idleOpacity),
      dida_sync_enabled: didaEnabled ?? 'false',
      dida_cli_path: didaCliPath,
      dida_username: didaUsername,
    },
    errors,
  }
}
