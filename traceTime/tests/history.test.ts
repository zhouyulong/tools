import assert from 'node:assert/strict'
import { test } from 'node:test'
import { historyTimeline } from '../src/lib/history.ts'
import type { TaskDetail, Event } from '../src/lib/api.ts'

const at = (s: number) => new Date(Date.UTC(2026, 10, 26, 0, 0, s)).toISOString()
let eventId = 0
const event = (s: number, kind: string): Event => ({ id: ++eventId, at: at(s), kind, detail: null })
function detail(events: Event[], status = 'done', finished_at: string | null = at(50)): TaskDetail {
  return {
    task: { id: 'A', name: 'A', est_seconds: 60, status, tag: null, net_seconds: 10,
      created_at: at(0), finished_at, paused_since: null },
    segments: [{ started_at: at(0), ended_at: at(10), kind: 'work' }], events,
  }
}

test('pause intervals pair with the nearest resume/terminal event and merge without mutation', () => {
  const input = detail([event(10, 'paused'), event(12, 'note'), event(20, 'resumed'),
    event(30, 'paused'), event(40, 'finished')])
  const before = structuredClone(input)
  const result = historyTimeline(input)
  assert.equal(result.pauseCount, 2)
  assert.equal(result.pauseSeconds, 20)
  assert.deepEqual(result.segments.map(s => [s.kind, s.started_at, s.ended_at]), [
    ['work', at(0), at(10)], ['pause', at(10), at(20)], ['pause', at(30), at(40)],
  ])
  assert.deepEqual(input, before)
})

test('abandoned event closes a trailing pause', () => {
  const result = historyTimeline(detail([event(10, 'paused'), event(45, 'abandoned')], 'abandoned', null))
  assert.equal(result.pauseSeconds, 35)
  assert.equal(result.segments.at(-1)?.ended_at, at(45))
})

test('terminal task without closing event falls back to finished_at', () => {
  for (const status of ['done', 'abandoned']) {
    const result = historyTimeline(detail([event(10, 'paused')], status))
    assert.equal(result.pauseSeconds, 40)
    assert.equal(result.segments.at(-1)?.ended_at, at(50))
  }
})

test('still-paused task counts the pause but emits no unfinished trailing interval', () => {
  const result = historyTimeline(detail([event(10, 'paused')], 'paused', null))
  assert.equal(result.pauseCount, 1)
  assert.equal(result.pauseSeconds, 0)
  assert.equal(result.segments.length, 1)
})

test('empty detail and clock rollback never yield negative pause duration', () => {
  assert.deepEqual(historyTimeline(null), { segments: [], pauseCount: 0, pauseSeconds: 0 })
  const result = historyTimeline(detail([event(20, 'paused'), event(10, 'resumed')]))
  assert.equal(result.pauseSeconds, 0)
  assert.equal(result.segments.at(-1)?.ended_at, at(20))
})


test('append order pairs pause @20 with resume @10, not finish @40 after clock rollback', () => {
  const input = detail([event(20, 'paused'), event(10, 'resumed'), event(40, 'finished')], 'done', at(40))
  input.segments = [{ kind: 'work', started_at: at(10), ended_at: at(40) }]
  const before = structuredClone(input)
  const result = historyTimeline(input)
  const pauses = result.segments.filter(s => s.kind === 'pause')
  assert.equal(result.pauseCount, 1)
  assert.equal(result.pauseSeconds, 0)
  assert.deepEqual(pauses, [{ kind: 'pause', started_at: at(20), ended_at: at(20) }])
  assert.deepEqual(input, before)
})

test('wall-clock and interval percentages use the task lifetime, not the painted span', async () => {
  const { wallClockSeconds, segmentSeconds, durationPercent } = await import('../src/lib/history.ts')
  const input = detail([])
  assert.equal(wallClockSeconds(input.task, input.segments), 50)
  assert.equal(segmentSeconds(input.segments[0]), 10)
  assert.equal(durationPercent(10, 50), 20)
  assert.equal(durationPercent(1, 3), 33)
  input.task.finished_at = null
  input.segments.push({ kind: 'work', started_at: at(30), ended_at: at(40) })
  assert.equal(wallClockSeconds(input.task, input.segments), 40)
  assert.equal(wallClockSeconds(input.task, []), 0)
})

test('zero, invalid and rollback wall-clock/interval durations have zero percentages', async () => {
  const { wallClockSeconds, segmentSeconds, durationPercent } = await import('../src/lib/history.ts')
  const input = detail([], 'done', at(0))
  assert.equal(durationPercent(10, wallClockSeconds(input.task, input.segments)), 0)
  input.task.finished_at = at(-10)
  assert.equal(wallClockSeconds(input.task, input.segments), 0)
  assert.equal(segmentSeconds({ kind: 'pause', started_at: at(20), ended_at: at(10) }), 0)
  assert.equal(durationPercent(-1, 10), 0)
  assert.equal(durationPercent(10, NaN), 0)
})

test('export payload preserves the full DTO and derived pause intervals', async () => {
  const { buildTaskExport, exportFileName } = await import('../src/lib/history.ts')
  const input = detail([event(10, 'paused'), event(20, 'resumed'), event(30, 'finished')], 'done', at(30))
  input.segments.push({ kind: 'work', started_at: at(20), ended_at: at(30) })
  const result = buildTaskExport(input)
  assert.deepEqual(result, {
    version: 1,
    task: input.task,
    segments: input.segments,
    events: input.events,
    pause_intervals: [{ kind: 'pause', started_at: at(10), ended_at: at(20) }],
  })
  assert.deepEqual(structuredClone(input), structuredClone(input))
  const task = input.task
  assert.equal(exportFileName(task), `tracetime-${encodeURIComponent(task.name)}-${task.id.slice(0, 8)}.json`)
})

test('batch export keeps single-task items and uses a stable local-date filename', async () => {
  const { buildTasksExport, batchExportFileName } = await import('../src/lib/history.ts')
  const input = detail([event(10, 'paused'), event(20, 'resumed'), event(30, 'finished')], 'done', at(30))
  const exportedAt = '2026-11-26T10:00:00.000Z'
  assert.deepEqual(buildTasksExport([input], exportedAt), [
    {
      version: 1,
      task: input.task,
      segments: input.segments,
      events: input.events,
      pause_intervals: [{ kind: 'pause', started_at: at(10), ended_at: at(20) }],
      exported_at: exportedAt,
    },
  ])
  assert.deepEqual(buildTasksExport([], exportedAt), [])
  assert.equal(batchExportFileName(3, new Date('2026-11-26T10:00:00Z')), 'tracetime-tasks-3-2026-11-26.json')
})

test('export date selection uses the task local calendar day', async () => {
  const { taskLocalDay } = await import('../src/lib/history.ts')
  assert.equal(taskLocalDay('2026-11-26T00:30:00+08:00'), '2026-11-26')
  assert.equal(taskLocalDay('2026-11-26T05:30:00+08:00'), '2026-11-26')
  assert.equal(taskLocalDay(null), '')
  assert.equal(taskLocalDay('invalid'), '')
})

test('date-range selection previews task IDs instead of exporting directly', async () => {
  const { selectTaskIdsByDateRange, historyDayLabel } = await import('../src/lib/history.ts')
  const makeTask = (id: string, finishedAt: string) => ({
    id, finished_at: finishedAt,
  } as any)
  const tasks = [
    makeTask('a', '2026-11-26T00:30:00+08:00'),
    makeTask('b', '2026-11-27T00:30:00+08:00'),
    makeTask('c', '2026-11-28T00:30:00+08:00'),
    makeTask('invalid', 'not-a-date'),
  ]
  assert.deepEqual(selectTaskIdsByDateRange(tasks, '2026-11-26', '2026-11-27'), ['a', 'b'])
  assert.deepEqual(selectTaskIdsByDateRange(tasks, '2026-11-26', '2026-11-26'), ['a'])
  assert.deepEqual(selectTaskIdsByDateRange(tasks, '', '2026-11-28'), [])
  assert.deepEqual(selectTaskIdsByDateRange(tasks, '2026-11-28', '2026-11-26'), [])
  assert.equal(historyDayLabel('2026-11-29'), '2026-11-29 · 周日')
  assert.equal(historyDayLabel('bad-date'), 'bad-date')
})
