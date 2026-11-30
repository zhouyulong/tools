<script lang="ts">
  import { onMount } from 'svelte'
  import { createEventDispatcher } from 'svelte'
  import { createTask } from '../lib/api'
  import { DEFAULT_TASK_PRESETS, loadTaskPresets, taskPresets } from '../lib/taskPresets'

  export let parentTaskId: string

  const dispatch = createEventDispatcher<{ cancel: void; success: void }>()

  let name = ''
  let duration = String(DEFAULT_TASK_PRESETS.durationMinutes[0])
  let customMin: number | undefined = DEFAULT_TASK_PRESETS.durationMinutes[0]
  let tag = localStorage.getItem('traceTime:lastTag') ?? DEFAULT_TASK_PRESETS.tags[0]
  let presets = DEFAULT_TASK_PRESETS
  let unbindPresets: (() => void) | undefined
  let busy = false
  let error = ''

  onMount(() => {
    unbindPresets = taskPresets.subscribe(value => (presets = value))
    void loadTaskPresets().catch(() => {})
    return () => unbindPresets?.()
  })

  $: if (duration !== 'custom' && presets.durationMinutes.length > 0
    && !presets.durationMinutes.includes(Number(duration))) {
    duration = String(presets.durationMinutes[0])
    customMin = presets.durationMinutes[0]
  }
  $: if (tag !== '__none__' && presets.tags.length > 0 && !presets.tags.includes(tag)) {
    tag = presets.tags[0]
  }

  async function submit() {
    if (busy || !name.trim()) return
    const estMin = duration === 'custom' ? customMin : Number(duration)
    if (estMin === undefined || !Number.isInteger(estMin) || estMin < 1) {
      error = '请输入至少 1 分钟的整数时长'
      return
    }

    busy = true
    error = ''
    try {
      await createTask(
        name,
        estMin * 60,
        tag === '__none__' ? undefined : tag,
        parentTaskId,
      )
      if (tag !== '__none__') localStorage.setItem('traceTime:lastTag', tag)
      dispatch('success')
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
</script>

<form class="switch-form" on:submit|preventDefault={submit}>
  <input class="name" placeholder="新任务名" bind:value={name} required />
  <div class="row">
    <select aria-label="预估时长" bind:value={duration}>
      {#each presets.durationMinutes as m}
        <option value={String(m)}>{m} 分钟</option>
      {/each}
      <option value="custom">自定义</option>
    </select>
    <select bind:value={tag} aria-label="标签">
      {#each presets.tags as t}<option value={t}>{t}</option>{/each}
      <option value="__none__">无标签</option>
    </select>
  </div>
  {#if duration === 'custom'}
    <label class="custom-duration">
      自定义分钟
      <input type="number" min="1" step="1" required bind:value={customMin} />
    </label>
  {/if}
  <div class="row actions">
    <button type="submit" disabled={busy || !name.trim()}>开始新任务</button>
    <button type="button" class="ghost" on:click={() => dispatch('cancel')}>取消</button>
  </div>
  {#if error}<p class="error" title={error}>{error}</p>{/if}
</form>

<style>
  .switch-form { display: flex; flex-direction: column; gap: 4px; padding-top: 4px; min-width: 0; overflow: hidden; }
  .name { width: 100%; height: 20px; }
  .row { display: flex; gap: 4px; height: 20px; }
  .row > * { flex: 1; min-width: 0; }
  .custom-duration { display: flex; align-items: center; justify-content: space-between; gap: 4px; height: 20px; font-size: 10px; }
  .custom-duration input { width: 70px; height: 20px; }
  .actions button { cursor: pointer; }
  .ghost { opacity: 0.65; }
  .error { color: #c0392b; font-size: 10px; height: 12px; line-height: 12px; margin: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
