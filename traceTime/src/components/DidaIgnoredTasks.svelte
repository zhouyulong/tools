<script lang="ts">
  import { listDidaIgnoredTasks, deleteDidaIgnoredTask, type DidaIgnoredTask } from '../lib/api'

  export let compact = false

  let ignored: DidaIgnoredTask[] = []
  let loading = false
  let busyKey: string | null = null
  let error = ''

  const keyOf = (item: DidaIgnoredTask) => `${item.projectId}:${item.taskId}`

  async function reload() {
    loading = true
    error = ''
    try {
      ignored = await listDidaIgnoredTasks()
    } catch (e) {
      error = String(e)
    } finally {
      loading = false
    }
  }

  async function unignore(item: DidaIgnoredTask) {
    const key = keyOf(item)
    if (busyKey) return
    busyKey = key
    error = ''
    try {
      await deleteDidaIgnoredTask(item.projectId, item.taskId)
      ignored = ignored.filter(row => keyOf(row) !== key)
    } catch (e) {
      error = String(e)
    } finally {
      busyKey = null
    }
  }

  void reload()
</script>

<div class="ignored" class:compact>
  <div class="panel-head">
    <h3>已忽略任务</h3>
    <button type="button" disabled={loading || busyKey !== null} on:click={reload}>
      {loading ? '加载中…' : '刷新'}
    </button>
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#if ignored.length === 0}
    <p class="empty">暂无已忽略的滴答任务</p>
  {:else}
    <ul>
      {#each ignored as item (keyOf(item))}
        <li>
          <span class="text">
            <strong>{item.title ?? '未命名任务'}</strong>
            <small>{item.projectId} / {item.taskId}</small>
          </span>
          <button type="button" disabled={loading || busyKey !== null} on:click={() => unignore(item)}>
            {busyKey === keyOf(item) ? '取消忽略…' : '取消忽略'}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .ignored { margin-top: 10px; }
  .panel-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; margin-bottom: 6px; }
  h3 { margin: 0; font-size: 12px; color: #d8d9dc; }
  ul { display: grid; gap: 5px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-height: 24px; padding: 4px 6px; border-radius: 5px; background: rgba(255, 255, 255, 0.05); }
  .text { min-width: 0; display: grid; gap: 1px; }
  .text strong { overflow: hidden; font-size: 11px; text-overflow: ellipsis; white-space: nowrap; }
  .text small { color: #9ca0a8; font-size: 9px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { flex: none; height: 20px; padding: 1px 6px; font-size: 10px; cursor: pointer; }
  button:disabled { opacity: 0.55; cursor: default; }
  .compact ul { max-height: 130px; overflow-y: auto; }
  .empty { margin: 0; color: #90959d; font-size: 10px; }
  .error { margin: 0 0 5px; padding: 5px; border-radius: 4px; color: #ffb2ab; background: rgba(207, 87, 77, 0.15); font-size: 10px; }
</style>
