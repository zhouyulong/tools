import assert from 'node:assert/strict'
import { afterEach, test } from 'node:test'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import { applyBackgroundMode, getWidgetBackgroundMode, setWidgetIdleFade, finishTask, abandonTask, resume, deleteTask, deleteTasks, saveSettings, sendReminderNotification, setWidgetHeight, setIdleFadeOpacity, getTaskPresets, addTagPreset, updateTagPreset, deleteTagPreset, addDurationPreset, updateDurationPreset, deleteDurationPreset, listPendingTasks, createPendingTask, updatePendingTask, deletePendingTask, startPendingTask, listDidaCandidates, importDidaCandidates, ignoreDidaTasks, listDidaIgnoredTasks, retryDidaSync } from '../src/lib/api.ts'

globalThis.window = {} as Window & typeof globalThis
afterEach(clearMocks)

for (const [command, action] of [
  ['finish_task', finishTask], ['abandon_task', abandonTask], ['resume', resume],
] as const) {
  test(`${command} binds the clicked task id and propagates a stale-task rejection`, async () => {
    const calls: unknown[] = []
    mockIPC((cmd, payload) => {
      calls.push([cmd, payload])
      return Promise.reject('task changed, please refresh')
    })
    await assert.rejects(action('child-B'), e => e === 'task changed, please refresh')
    assert.deepEqual(calls, [[command, { expectedTaskId: 'child-B' }]])
  })
}


test('soft deletion and resizing call registered commands with the explicit id/height', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => { calls.push([command, payload]) })
  await deleteTask('finished-A')
  await deleteTasks(['A', 'B'])
  await setWidgetHeight(180)
  assert.deepEqual(calls, [
    ['delete_task', { taskId: 'finished-A' }],
    ['delete_tasks', { ids: ['A', 'B'] }],
    ['set_widget_height', { height: 180 }],
  ])
})

test('batch settings save uses one IPC command with the complete values map', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => { calls.push([command, payload]) })
  const values = { reminder_enabled: 'true', reminder_warn_percent: '75' }
  await saveSettings(values)
  assert.deepEqual(calls, [['set_settings', { values }]])
})


test('reminder notification IPC includes its task, persisted node and level', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => { calls.push([command, payload]) })
  await sendReminderNotification('task-B', 'overdue:at:600', 'overdue', 'Title', 'Body')
  assert.deepEqual(calls, [['send_reminder_notification', {
    taskId: 'task-B', node: 'overdue:at:600', level: 'overdue', title: 'Title', body: 'Body',
  }]])
})

test('background mode IPC returns requested and effective modes', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => {
    calls.push([command, payload])
    return { requested: 'glass', effective: 'translucent', backgroundOpacity: 65 }
  })

  assert.deepEqual(await applyBackgroundMode('glass', 65), {
    requested: 'glass',
    effective: 'translucent',
    backgroundOpacity: 65,
  })
  assert.deepEqual(calls, [['apply_background_mode', { mode: 'glass', opacity: 65 }]])
})


test('background startup reads the actual mode and forwards both idle transitions', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => {
    calls.push([command, payload])
    if (command === 'get_widget_background_mode') return { requested: 'glass', effective: 'translucent', backgroundOpacity: 65 }
  })
  assert.deepEqual(await getWidgetBackgroundMode(), { requested: 'glass', effective: 'translucent', backgroundOpacity: 65 })
  await setWidgetIdleFade(true)
  await setWidgetIdleFade(false)
  assert.deepEqual(calls, [
    ['get_widget_background_mode', {}],
    ['set_widget_idle_fade', { faded: true }],
    ['set_widget_idle_fade', { faded: false }],
  ])
})


test('idle fade opacity IPC forwards the configured percentage', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => { calls.push([command, payload]) })
  await setIdleFadeOpacity(60)
  assert.deepEqual(calls, [['set_idle_fade_opacity', { opacity: 60 }]])
})


test('task preset CRUD uses explicit backend commands and camelCase payloads', async () => {
  const calls: unknown[] = []
  const presets = { tags: ['科研'], durationMinutes: [25] }
  mockIPC((command, payload) => {
    calls.push([command, payload])
    return presets
  })

  await assert.deepEqual(await getTaskPresets(), presets)
  await addTagPreset('学习')
  await updateTagPreset('学习', '阅读')
  await deleteTagPreset('阅读')
  await addDurationPreset(30)
  await updateDurationPreset(30, 90)
  await deleteDurationPreset(90)
  assert.deepEqual(calls, [
    ['list_task_presets', {}],
    ['add_tag_preset', { name: '学习' }],
    ['update_tag_preset', { oldName: '学习', newName: '阅读' }],
    ['delete_tag_preset', { name: '阅读' }],
    ['add_duration_preset', { minutes: 30 }],
    ['update_duration_preset', { oldMinutes: 30, newMinutes: 90 }],
    ['delete_duration_preset', { minutes: 90 }],
  ])
})


test('pending queue IPC binds camelCase queue payloads and task ids', async () => {
  const calls: unknown[] = []
  const pending = {
    id: 'q1', title: '写综述', note: null, estSeconds: 600, tag: null, targetDate: null,
    source: 'manual', didaProjectId: null, didaTaskId: null, createdAt: '', updatedAt: '',
  }
  const task = { id: 't1', name: '写综述', status: 'running' }
  mockIPC((command, payload) => {
    calls.push([command, payload])
    if (command === 'list_pending_tasks') return [pending]
    if (command === 'create_pending_task') return pending
    if (command === 'update_pending_task') return pending
    if (command === 'start_pending_task') return task
  })

  const input = { title: '写综述', estSeconds: 600 }
  assert.deepEqual(await listPendingTasks(), [pending])
  assert.deepEqual(await createPendingTask(input), pending)
  await updatePendingTask('q1', { ...input, note: '备注' })
  await deletePendingTask('q1')
  await startPendingTask('q1')
  assert.deepEqual(calls, [
    ['list_pending_tasks', {}],
    ['create_pending_task', { input }],
    ['update_pending_task', { id: 'q1', input: { ...input, note: '备注' } }],
    ['delete_pending_task', { id: 'q1' }],
    ['start_pending_task', { id: 'q1' }],
  ])
})

test('DIDA sync IPC forwards typed candidates and reports typed errors', async () => {
  const calls: unknown[] = []
  const candidate = {
    projectId: 'p1', taskId: 't1', title: '滴答任务', note: null,
    dueDate: '2026-11-28', assignee: 'zhang', ownerKnown: true,
  }
  mockIPC((command, payload) => {
    calls.push([command, payload])
    if (command === 'list_dida_candidates') return [candidate]
    if (command === 'import_dida_candidates') return []
    if (command === 'ignore_dida_tasks') return []
    if (command === 'list_dida_ignored_tasks') return []
    if (command === 'retry_dida_sync') {
      return Promise.reject({ kind: 'not_logged_in', message: 'please login' })
    }
  })

  assert.deepEqual(await listDidaCandidates({ username: 'zhang', dueFrom: '2026-11-01' }), [candidate])
  assert.deepEqual(await listDidaCandidates(), [candidate])
  await importDidaCandidates([candidate])
  const ignored = await ignoreDidaTasks([candidate])
  assert.deepEqual(ignored, [])
  assert.deepEqual(await listDidaIgnoredTasks(), [])
  await assert.rejects(retryDidaSync('task-A'), e => {
    assert.equal(e.kind, 'not_logged_in')
    return true
  })
  assert.deepEqual(calls, [
    ['list_dida_candidates', { username: 'zhang', dueFrom: '2026-11-01', dueTo: null }],
    ['list_dida_candidates', { username: null, dueFrom: null, dueTo: null }],
    ['import_dida_candidates', { candidates: [candidate] }],
    ['ignore_dida_tasks', { candidates: [candidate] }],
    ['list_dida_ignored_tasks', {}],
    ['retry_dida_sync', { taskId: 'task-A' }],
  ])
})
