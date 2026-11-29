import type { Reminder, ReminderConfig } from './api'
import {
  REMINDER_CUSTOM_SOUND_MAX_BYTES,
  REMINDER_CUSTOM_SOUND_MAX_SECONDS,
} from './settings.ts'
import { invoke } from '@tauri-apps/api/core'

export type ReminderLevel = 'none' | Reminder['level']
export type ReminderSoundKind = Reminder['soundKind']
export type ReminderPulse = Pick<Reminder, 'node' | 'level'>
const PULSE_MS = 3000

const thresholdSeconds = (estSeconds: number, percent: number) =>
  Math.floor(estSeconds * percent / 100)

export function taskCountdown(netSeconds: number, estSeconds: number) {
  const elapsed = Math.max(0, netSeconds)
  const delta = elapsed - estSeconds
  return {
    phase: delta < 0 ? 'remaining' : 'overdue',
    seconds: Math.abs(delta),
    percent: delta >= 0 ? 100 : Math.floor(elapsed / estSeconds * 100),
  } as const
}

type VisualReminderConfig = Pick<ReminderConfig, 'reminderEnabled' | 'warnPercent' | 'nearPercent' | 'duePercent'>
  & Partial<Pick<ReminderConfig, 'warnEnabled' | 'nearEnabled' | 'dueEnabled' | 'overdueEnabled'>>

export function reminderLevel(
  netSeconds: number,
  estSeconds: number,
  config: VisualReminderConfig,
): ReminderLevel {
  if (!config.reminderEnabled || estSeconds <= 0) return 'none'

  const elapsed = Math.max(0, netSeconds)
  const dueAt = thresholdSeconds(estSeconds, config.duePercent)
  if (elapsed > dueAt && config.overdueEnabled !== false) return 'overdue'
  if (elapsed >= dueAt && config.dueEnabled !== false) return 'due'
  if (config.nearEnabled !== false && elapsed >= thresholdSeconds(estSeconds, config.nearPercent)) return 'near'
  if (config.warnEnabled !== false && elapsed >= thresholdSeconds(estSeconds, config.warnPercent)) return 'warn'
  return 'none'
}

export function createReminderPulseQueue(show: (pulse: ReminderPulse | null) => void) {
  const pending: ReminderPulse[] = []
  let timer: ReturnType<typeof setTimeout> | undefined

  function showNext() {
    const pulse = pending.shift() ?? null
    timer = pulse ? setTimeout(showNext, PULSE_MS) : undefined
    show(pulse)
  }

  return {
    enqueue(pulse: ReminderPulse) {
      pending.push(pulse)
      if (timer === undefined) showNext()
    },
    clear() {
      clearTimeout(timer)
      timer = undefined
      pending.length = 0
      show(null)
    },
  }
}

let audioContext: AudioContext | null = null

type SoundStep = { frequency: number; start: number; duration: number; strength: number }
const SOUND_PATTERNS: Partial<Record<ReminderSoundKind, { steps: SoundStep[] }>> = {
  gentle: {
    steps: [
      { frequency: 523, start: 0, duration: 0.24, strength: 0.58 },
      { frequency: 659, start: 0.18, duration: 0.36, strength: 0.68 },
    ],
  },
  clear: {
    steps: [
      { frequency: 660, start: 0, duration: 0.20, strength: 0.72 },
      { frequency: 784, start: 0.18, duration: 0.24, strength: 0.82 },
      { frequency: 988, start: 0.36, duration: 0.38, strength: 0.90 },
    ],
  },
  prominent: {
    steps: [
      { frequency: 740, start: 0, duration: 0.20, strength: 0.90 },
      { frequency: 880, start: 0.20, duration: 0.26, strength: 1.00 },
      { frequency: 1047, start: 0.40, duration: 0.48, strength: 1.08 },
    ],
  },
  urgent: {
    steps: [
      { frequency: 988, start: 0, duration: 0.14, strength: 1.08 },
      { frequency: 880, start: 0.18, duration: 0.20, strength: 1.00 },
      { frequency: 988, start: 0.42, duration: 0.14, strength: 1.08 },
      { frequency: 880, start: 0.60, duration: 0.20, strength: 1.00 },
      { frequency: 988, start: 0.84, duration: 0.16, strength: 1.12 },
      { frequency: 880, start: 1.02, duration: 0.26, strength: 1.05 },
    ],
  },
}

function chimeSegment(
  context: AudioContext,
  frequency: number,
  start: number,
  duration: number,
  peak: number,
) {
  const oscillator = context.createOscillator()
  const gain = context.createGain()
  oscillator.type = 'sine'
  oscillator.frequency.setValueAtTime(frequency, start)
  gain.gain.setValueAtTime(0.0001, start)
  gain.gain.exponentialRampToValueAtTime(peak, start + 0.02)
  gain.gain.exponentialRampToValueAtTime(0.0001, start + duration)
  oscillator.connect(gain)
  gain.connect(context.destination)
  oscillator.start(start)
  oscillator.stop(start + duration)
}

export async function readReminderCustomSound(file: File): Promise<{
  dataUrl: string
  durationSeconds: number
  name: string
}> {
  const name = file.name.trim()
  if (!name.toLowerCase().endsWith('.mp3')) {
    throw new Error('请选择 MP3 文件')
  }
  if (file.type && !file.type.startsWith('audio/mpeg')) {
    throw new Error('请选择 MP3 格式的音频')
  }
  if (file.size <= 0 || file.size > REMINDER_CUSTOM_SOUND_MAX_BYTES) {
    throw new Error('MP3 文件必须大于 0 且不超过 1MB')
  }

  const bytes = await file.arrayBuffer()
  const context = new AudioContext()
  try {
    const buffer = await context.decodeAudioData(bytes.slice(0))
    if (buffer.duration <= 0 || buffer.duration > REMINDER_CUSTOM_SOUND_MAX_SECONDS) {
      throw new Error('MP3 铃声时长必须不超过 5 秒')
    }
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader()
      reader.onload = () => resolve(String(reader.result))
      reader.onerror = () => reject(new Error('读取 MP3 文件失败'))
      reader.readAsDataURL(new Blob([bytes], { type: 'audio/mpeg' }))
    })
    return { dataUrl, durationSeconds: buffer.duration, name }
  } finally {
    void context.close().catch(() => {})
  }
}

let customAudio: HTMLAudioElement | null = null

function stopCustomAudio() {
  if (!customAudio) return
  customAudio.pause()
  customAudio.currentTime = 0
  customAudio = null
}

async function playCustomSound(dataUrl: string, volumePercent: number) {
  stopCustomAudio()
  const audio = new Audio(dataUrl)
  audio.volume = Math.max(0, Math.min(100, Number(volumePercent) || 0)) / 100
  customAudio = audio
  await audio.play()
}

export async function playReminderSound(
  kind: ReminderSoundKind,
  volumePercent = 70,
  customSoundData?: string,
): Promise<void> {
  try {
    await invoke('play_reminder_sound', {
      kind,
      volumePercent,
      customSoundData: customSoundData ?? null,
    })
    return
  } catch {
    // Fall back to the web audio implementation on unsupported platforms or
    // when native sound setup is unavailable.
  }
  try {
    if (kind === 'custom' && customSoundData) {
      await playCustomSound(customSoundData, volumePercent)
      return
    }
    audioContext ??= new AudioContext()
    if (audioContext.state === 'suspended') await audioContext.resume()
    const now = audioContext.currentTime
    const volume = Math.max(0, Math.min(100, Number(volumePercent) || 0)) / 100
    const pattern = kind === 'custom' ? SOUND_PATTERNS.urgent! : SOUND_PATTERNS[kind]!
    for (const step of pattern.steps) {
      const peak = volume * 0.26 * step.strength
      if (peak > 0.0001) {
        chimeSegment(audioContext, step.frequency, now + step.start, step.duration, peak)
      }
    }
  } catch {
    // Browsers may block audio until the user interacts; reminders must keep working silently.
  }
}
