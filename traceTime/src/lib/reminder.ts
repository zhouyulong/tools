import type { Reminder, ReminderConfig } from './api'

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
const SOUND_PATTERNS: Record<ReminderSoundKind, { steps: SoundStep[] }> = {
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

export async function playReminderSound(
  kind: ReminderSoundKind,
  volumePercent = 70,
): Promise<void> {
  try {
    audioContext ??= new AudioContext()
    if (audioContext.state === 'suspended') await audioContext.resume()
    const now = audioContext.currentTime
    const volume = Math.max(0, Math.min(100, Number(volumePercent) || 0)) / 100
    for (const step of SOUND_PATTERNS[kind].steps) {
      const peak = volume * 0.26 * step.strength
      if (peak > 0.0001) {
        chimeSegment(audioContext, step.frequency, now + step.start, step.duration, peak)
      }
    }
  } catch {
    // Browsers may block audio until the user interacts; reminders must keep working silently.
  }
}
