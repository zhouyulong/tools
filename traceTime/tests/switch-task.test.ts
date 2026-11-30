import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { test } from 'node:test'
import { compile } from 'svelte/compiler'
import { render } from 'svelte/server'

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.startsWith('.') && !/\.[a-z]+$/i.test(specifier)) {
      return nextResolve(`${specifier}.ts`, context)
    }
    return nextResolve(specifier, context)
  },
  load(url, context, nextLoad) {
    if (url.endsWith('.svelte')) {
      return { format: 'module', shortCircuit: true,
        source: compile(readFileSync(new URL(url), 'utf8'), { filename: new URL(url).pathname, generate: 'server' }).js.code }
    }
    return nextLoad(url, context)
  },
})

globalThis.localStorage ??= { getItem: () => null, setItem: () => {}, removeItem: () => {} } as Storage

const SwitchTaskForm = (await import('../src/components/SwitchTaskForm.svelte')).default

test('switch task exposes duration presets and a custom duration option', () => {
  const body = render(SwitchTaskForm, { props: { parentTaskId: 'A' } }).body
  assert.match(body, /aria-label="预估时长"/)
  for (const minutes of [15, 25, 45, 60, 120]) {
    assert.match(body, new RegExp(`>${minutes} 分钟</option>`))
  }
  assert.match(body, />自定义</)
})
