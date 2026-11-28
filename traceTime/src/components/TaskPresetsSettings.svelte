<script lang="ts">
  import { onMount } from 'svelte'
  import {
    addDurationPreset,
    addTagPreset,
    deleteDurationPreset,
    deleteTagPreset,
    updateDurationPreset,
    updateTagPreset,
    type TaskPresets,
  } from '../lib/api'
  import { DEFAULT_TASK_PRESETS, loadTaskPresets, taskPresets } from '../lib/taskPresets'

  export let disabled = false

  let presets: TaskPresets = DEFAULT_TASK_PRESETS
  let loading = true
  let busy = false
  let error = ''
  let newTag = ''
  let newMinutes: number | undefined = 30

  onMount(() => {
    const unbind = taskPresets.subscribe(value => (presets = value))
    void loadTaskPresets().catch(e => (error = String(e))).finally(() => (loading = false))
    return () => unbind()
  })

  async function run(action: () => Promise<TaskPresets>) {
    if (disabled || busy) return
    busy = true
    error = ''
    try {
      presets = await action()
      taskPresets.set(presets)
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  const updateTag = (oldName: string, newName: string) =>
    run(() => updateTagPreset(oldName, newName.trim()))
  const removeTag = (name: string) => run(() => deleteTagPreset(name))
  const addTag = () => {
    const name = newTag.trim()
    void run(async () => {
      const result = await addTagPreset(name)
      newTag = ''
      return result
    })
  }
  const updateDuration = (oldMinutes: number, newMinutes: number) =>
    run(() => updateDurationPreset(oldMinutes, newMinutes))
  const removeDuration = (minutes: number) => run(() => deleteDurationPreset(minutes))
  const addDuration = () => {
    const minutes = newMinutes
    if (minutes === undefined) return
    void run(async () => {
      const result = await addDurationPreset(minutes)
      newMinutes = undefined
      return result
    })
  }
</script>

<section>
  <h2>任务预设</h2>
  {#if loading}
    <p class="state">加载中…</p>
  {:else}
    <div class="preset-group">
      <div class="preset-title">标签</div>
      {#each presets.tags as tag (tag)}
        <div class="preset-row">
          <input
            aria-label={`标签 ${tag}`}
            value={tag}
            maxlength="20"
            disabled={busy || disabled}
            on:change={(event) => updateTag(tag, event.currentTarget.value)}
          />
          <button type="button" disabled={busy || disabled} on:click={() => removeTag(tag)}>删除</button>
        </div>
      {/each}
      <div class="preset-row">
        <input
          aria-label="新标签"
          placeholder="新增标签"
          maxlength="20"
          bind:value={newTag}
          disabled={busy || disabled}
          on:keydown={(event) => event.key === 'Enter' && addTag()}
        />
        <button type="button" disabled={busy || disabled || !newTag.trim()} on:click={addTag}>新增</button>
      </div>
    </div>

    <div class="preset-group">
      <div class="preset-title">常用时长</div>
      {#each presets.durationMinutes as minutes (minutes)}
        <div class="preset-row">
          <input
            aria-label={`常用时长 ${minutes} 分钟`}
            type="number"
            min="1"
            max="1440"
            step="1"
            value={minutes}
            disabled={busy || disabled}
            on:change={(event) => updateDuration(minutes, event.currentTarget.valueAsNumber)}
          />
          <span class="unit">分钟</span>
          <button type="button" disabled={busy || disabled} on:click={() => removeDuration(minutes)}>删除</button>
        </div>
      {/each}
      <div class="preset-row">
        <input
          aria-label="新常用时长"
          type="number"
          min="1"
          max="1440"
          step="1"
          placeholder="新增时长"
          bind:value={newMinutes}
          disabled={busy || disabled}
          on:keydown={(event) => event.key === 'Enter' && addDuration()}
        />
        <span class="unit">分钟</span>
        <button type="button" disabled={busy || disabled || newMinutes === undefined} on:click={addDuration}>新增</button>
      </div>
    </div>

    {#if error}<p class="preset-error">{error}</p>{/if}
    <p class="settings-note">只影响以后新建任务的选择，不修改历史任务。</p>
  {/if}
</section>

<style>
  .preset-group { display: grid; gap: 4px; margin-top: 6px; }
  .preset-title { color: #d8d9dc; font-weight: 600; }
  .preset-row { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px; align-items: center; }
  .preset-row .unit { min-width: 34px; font-size: 11px; color: #aaaeb5; }
  .preset-row:has(.unit) { grid-template-columns: minmax(0, 1fr) auto auto; }
  .preset-row input { min-width: 0; height: 22px; padding: 1px 4px; }
  .preset-row button { height: 22px; min-width: 44px; padding: 1px 5px; cursor: pointer; }
  .preset-row button:disabled { cursor: default; opacity: 0.45; }
  .preset-error { margin: 6px 0 0; color: #ff8177; font-size: 11px; }
  .state { color: #aaaeb5; }
  .settings-note { margin: 6px 0 0; font-size: 12px; color: #b9bbc2; }
</style>
