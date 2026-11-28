import assert from 'node:assert/strict'
import { afterEach, test } from 'node:test'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import {
  isTaskPageHash,
  taskPageTabFromHash,
} from '../src/lib/routes.ts'
import {
  defaultSettings,
  loadStoredSettings,
  normalizeSettings,
} from '../src/lib/settings.ts'
import { deleteDidaIgnoredTask } from '../src/lib/api.ts'

globalThis.window = {} as Window & typeof globalThis

test('task routing keeps #history on the history tab and adds #tasks', () => {
  assert.equal(isTaskPageHash('#tasks'), true)
  assert.equal(isTaskPageHash('#history'), true)
  assert.equal(isTaskPageHash('#settings'), false)
  assert.equal(taskPageTabFromHash('#tasks'), 'pending')
  assert.equal(taskPageTabFromHash('#history'), 'history')
})

test('DIDA settings default without tokens and normalize empty username', async () => {
  const values = defaultSettings()
  assert.equal(values.dida_sync_enabled, 'false')
  assert.equal(values.dida_cli_path, 'dida')
  assert.equal(values.dida_username, '')

  const normalized = normalizeSettings({
    dida_sync_enabled: 'true',
    dida_cli_path: ' /opt/tools/dida ',
    dida_username: '  zhang ',
  })
  assert.deepEqual(normalized.errors, [])
  assert.equal(normalized.values.dida_sync_enabled, 'true')
  assert.equal(normalized.values.dida_cli_path, '/opt/tools/dida')
  assert.equal(normalized.values.dida_username, 'zhang')

  const invalid = normalizeSettings({ dida_sync_enabled: 'maybe' })
  assert.equal(invalid.errors.length, 1)
  assert.match(invalid.errors[0], /滴答回写/)
  assert.equal(invalid.values.dida_sync_enabled, 'false')
})

test('DIDA settings loading accepts persisted booleans without exposing a token field', async () => {
  const result = await loadStoredSettings(async key => {
    if (key === 'dida_sync_enabled') return '1'
    if (key === 'dida_cli_path') return '/opt/tools/dida'
    if (key === 'dida_username') return 'zhang'
    return null
  })
  assert.equal(result.hasInvalidValues, false)
  assert.equal(result.values.dida_sync_enabled, 'true')
  assert.equal(result.values.dida_cli_path, '/opt/tools/dida')
  assert.equal(result.values.dida_username, 'zhang')
})

test('unignoring DIDA tasks sends project and task ids', async () => {
  const calls: unknown[] = []
  mockIPC((command, payload) => { calls.push([command, payload]) })
  await deleteDidaIgnoredTask('p1', 't1')
  assert.deepEqual(calls, [['delete_dida_ignored_task', { projectId: 'p1', taskId: 't1' }]])
})

afterEach(clearMocks)
