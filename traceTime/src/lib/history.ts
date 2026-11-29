import type { Event as TraceEvent, Segment, Task, TaskDetail } from './api'

/** Derived display data only: never persist pause intervals or mutate the detail DTO. */
export function historyTimeline(detail: TaskDetail | null): {
  segments: Segment[]; pauseCount: number; pauseSeconds: number
} {
  if (!detail) return { segments: [], pauseCount: 0, pauseSeconds: 0 }
  const pauses: Segment[] = []
  let pauseCount = 0
  let pauseSeconds = 0
  // task_detail returns append order (events.id), not wall-clock order. Never sort events by at.
  for (const [index, event] of detail.events.entries()) {
    if (event.kind !== 'paused') continue
    pauseCount++
    const closing = detail.events.slice(index + 1).find(e =>
      e.kind === 'resumed' || e.kind === 'finished' || e.kind === 'abandoned')
    const endedAt = closing?.at ?? (
      detail.task.status === 'done' || detail.task.status === 'abandoned'
        ? detail.task.finished_at : null)
    // An ongoing pause has no closed display interval.
    if (!endedAt) continue
    const start = Date.parse(event.at)
    const end = Date.parse(endedAt)
    if (!Number.isFinite(start) || !Number.isFinite(end)) continue
    pauseSeconds += Math.max(0, (end - start) / 1000)
    pauses.push({
      started_at: event.at,
      ended_at: end < start ? event.at : endedAt,
      kind: 'pause',
    })
  }
  const segments = [...detail.segments, ...pauses]
    .sort((a, b) => Date.parse(a.started_at) - Date.parse(b.started_at))
  return { segments, pauseCount, pauseSeconds }
}

/** Same clock-rollback semantics as Rust: elapsed time cannot be negative. */
export function segmentSeconds(segment: Segment): number {
  const seconds = (Date.parse(segment.ended_at) - Date.parse(segment.started_at)) / 1000
  return Number.isFinite(seconds) ? Math.max(0, seconds) : 0
}

export function wallClockSeconds(task: Task, segments: Segment[]): number {
  const ends = segments.map(s => Date.parse(s.ended_at)).filter(Number.isFinite)
  const end = task.finished_at !== null ? Date.parse(task.finished_at)
    : ends.length ? Math.max(...ends) : Date.parse(task.created_at)
  const seconds = (end - Date.parse(task.created_at)) / 1000
  return Number.isFinite(seconds) ? Math.max(0, seconds) : 0
}

export function durationPercent(seconds: number, wallSeconds: number): number {
  if (!Number.isFinite(seconds) || !Number.isFinite(wallSeconds) || wallSeconds <= 0) return 0
  return Math.round(Math.max(0, seconds) / wallSeconds * 100)
}

export interface TaskExport {
  version: number
  task: Task
  segments: Segment[]
  events: TraceEvent[]
  pause_intervals: Segment[]
}

export function buildTaskExport(detail: TaskDetail): TaskExport {
  return {
    version: 1,
    task: detail.task,
    segments: detail.segments,
    events: detail.events,
    pause_intervals: historyTimeline(detail).segments.filter(segment => segment.kind === 'pause'),
  }
}

export interface BatchTaskExport extends TaskExport {
  exported_at?: string
}

export function buildTasksExport(
  details: TaskDetail[],
  exportedAt: string | null = new Date().toISOString(),
): BatchTaskExport[] {
  return details.map(detail => {
    const item = buildTaskExport(detail)
    return exportedAt === null ? item : { ...item, exported_at: exportedAt }
  })
}

export function batchExportFileName(count: number, date: Date = new Date()): string {
  const day = new Intl.DateTimeFormat('en-CA', {
    year: 'numeric', month: '2-digit', day: '2-digit',
  }).format(date)
  return `tracetime-tasks-${count}-${day}.json`
}

export function exportFileName(task: Task): string {
  return `tracetime-${encodeURIComponent(task.name)}-${task.id.slice(0, 8)}.json`
}

/** Local calendar day used by history grouping and date-range exports. */
export function taskLocalDay(value: string | null): string {
  const timestamp = Date.parse(value ?? '')
  if (!Number.isFinite(timestamp)) return ''
  return new Intl.DateTimeFormat('en-CA', {
    year: 'numeric', month: '2-digit', day: '2-digit',
  }).format(new Date(timestamp))
}

export function historyDayLabel(day: string): string {
  const date = new Date(`${day}T00:00:00`)
  if (!Number.isFinite(date.getTime())) return day
  const weekday = new Intl.DateTimeFormat('zh-CN', { weekday: 'short' }).format(date)
  return `${day} · ${weekday}`
}

/** Selects task IDs in an inclusive local-date range so the UI can preview the export set. */
export function selectTaskIdsByDateRange(
  tasks: readonly Task[],
  from: string,
  to: string,
): string[] {
  if (!from || !to || from > to) return []
  return tasks.filter(task => {
    const day = taskLocalDay(task.finished_at)
    return Boolean(day) && day >= from && day <= to
  }).map(task => task.id)
}
