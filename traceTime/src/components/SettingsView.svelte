<script lang="ts">
  import { onMount } from 'svelte'
  import { applyBackgroundMode, checkDidaCli, getSetting, getWidgetBackgroundMode, listDidaCandidates, saveSettings, setIdleFadeOpacity, setUiFontScale, type BackgroundModeResult, type DidaCliStatus, type DidaSyncError } from '../lib/api'
  import TaskPresetsSettings from './TaskPresetsSettings.svelte'
  import DidaIgnoredTasks from './DidaIgnoredTasks.svelte'
  import {
    SETTINGS,
    defaultSettings,
    loadStoredSettings,
    normalizeSettings,
    type BackgroundMode,
    type ReminderSettingKey,
    REMINDER_CUSTOM_SOUND_MAX_BYTES,
    REMINDER_CUSTOM_SOUND_MAX_SECONDS,
    REMINDER_SOUND_KINDS,
    REMINDER_SOUND_LABELS,
    type ReminderSoundKind,
    type SettingKey,
    type SettingValues,
  } from '../lib/settings'
  import { playReminderSound, readReminderCustomSound } from '../lib/reminder'

  const backgroundChoices: { value: BackgroundMode; label: string }[] = [
    { value: 'glass', label: '毛玻璃（默认）' },
    { value: 'translucent', label: '半透明纯色' },
    { value: 'opaque', label: '不透明' },
  ]

  let values: SettingValues = defaultSettings()
  let loading = true
  let saving = false
  let errors: string[] = []
  let saved = false
  let invalidStoredValues = false
  let settingsReadFailed = false
  let backgroundResult: BackgroundModeResult | undefined
  let customSoundUploading = false
  let customSoundDuration: number | null = null
  let customSoundInput: HTMLInputElement
  let previewingSound = false

  const spec = (key: ReminderSettingKey) => SETTINGS.find(item => item.key === key)!
  let diagnosingDida = false
  let didaDiagnostic = ''
  let didaDiagnosticError: DidaSyncError | null = null
  let checkingDidaCli = false
  let didaStatus: DidaCliStatus | null = null


  function edit(key: SettingKey, value: string) {
    if (saving) return
    values = { ...values, [key]: value } as SettingValues
    saved = false
    errors = []
  }

  async function load() {
    loading = true
    errors = []
    const [settings, background] = await Promise.all([
      loadStoredSettings(getSetting),
      getWidgetBackgroundMode().catch(() => undefined),
    ])
    values = settings.values
    invalidStoredValues = settings.hasInvalidValues
    settingsReadFailed = settings.readFailed
    backgroundResult = background
    loading = false
    void checkDidaCliPath()
  }

  async function checkDidaCliPath() {
    if (checkingDidaCli) return
    checkingDidaCli = true
    try {
      didaStatus = await checkDidaCli(values.dida_cli_path)
    } catch (error) {
      didaStatus = {
        installed: false,
        loggedIn: false,
        cliPath: values.dida_cli_path,
        message: String(error),
        helpUrl: 'https://help.dida365.com/articles/7464976698707017728',
      }
    } finally {
      checkingDidaCli = false
    }
  }

  async function previewReminderSound(kind: ReminderSoundKind | string) {
    if (previewingSound || saving) return
    if (!REMINDER_SOUND_KINDS.includes(kind as ReminderSoundKind)) return
    previewingSound = true
    try {
      await playReminderSound(
        kind as ReminderSoundKind,
        Number(values.reminder_volume),
        values.reminder_custom_sound_data || undefined,
      )
    } catch (error) {
      errors = [String(error)]
    } finally {
      previewingSound = false
    }
  }

  async function selectCustomSound(event: Event) {
    const input = event.currentTarget as HTMLInputElement
    const file = input.files?.[0]
    if (!file || customSoundUploading) return
    customSoundUploading = true
    errors = []
    saved = false
    try {
      const sound = await readReminderCustomSound(file)
      edit('reminder_custom_sound_data', sound.dataUrl)
      edit('reminder_custom_sound_name', sound.name)
      customSoundDuration = sound.durationSeconds
    } catch (error) {
      errors = [String(error)]
      input.value = ''
    } finally {
      customSoundUploading = false
      input.value = ''
    }
  }

  function clearCustomSound() {
    edit('reminder_custom_sound_data', '')
    edit('reminder_custom_sound_name', '')
    customSoundDuration = null
  }

  async function save() {
    if (saving) return
    const normalized = normalizeSettings(values)
    if (normalized.errors.length > 0) {
      errors = normalized.errors
      saved = false
      return
    }

    saving = true
    errors = []
    saved = false
    values = normalized.values
    try {
      await saveSettings(normalized.values)
      await setUiFontScale(Number(normalized.values.ui_font_scale))
      invalidStoredValues = false
      settingsReadFailed = false
      saved = true
      try {
        backgroundResult = await applyBackgroundMode(normalized.values.background_mode, Number(normalized.values.background_opacity))
      } catch (error) {
        errors = [`设置已保存，但未能应用背景：${String(error)}`]
      }
      try {
        await setIdleFadeOpacity(Number(normalized.values.idle_fade_opacity))
      } catch (error) {
        const message = String(error)
        errors = errors.length > 0
          ? [...errors, `闲置淡化未生效：${message}`]
          : [`设置已保存，但闲置淡化未生效：${message}`]
      }
    } catch (error) {
      errors = [`保存失败：${String(error)}`]
    } finally {
      saving = false
    }
  }

  async function diagnoseDida() {
    if (diagnosingDida) return
    diagnosingDida = true
    didaDiagnostic = ''
    didaDiagnosticError = null
    try {
      // A one-day historical range validates the configured CLI and login/network path
      // without mutating the queue. Result rows are discarded.
      await listDidaCandidates({ dueFrom: '1970-01-01', dueTo: '1970-01-01' })
      didaDiagnostic = '连接正常'
    } catch (error) {
      didaDiagnosticError = error && typeof error === 'object' && 'kind' in error
        ? error as DidaSyncError
        : null
      didaDiagnostic = `诊断失败：${String(error)}`
    } finally {
      diagnosingDida = false
    }
  }

  onMount(() => { void load() })
</script>

<main class="settings-view">
  <header>
    <div>
      <h1>设置</h1>
      <p>修改后将立即用于主窗口</p>
    </div>
    <button type="button" disabled={loading || saving} on:click={save}>保存</button>
  </header>

  {#if loading}
    <p class="state">加载中…</p>
  {:else}
    {#if invalidStoredValues}
      <p class="settings-note warning" role="status">部分设置无效，已显示默认值；保存后修复</p>
    {/if}
    {#if settingsReadFailed}
      <p class="settings-note warning" role="status">部分设置读取失败，已显示默认值</p>
    {/if}
    <section>
      <h2>背景</h2>
      <div class="choice-group">
        {#each backgroundChoices as choice}
          <label class="choice-row">
            <input
              type="radio"
              name="background-mode"
              value={choice.value}
              disabled={saving}
              checked={values.background_mode === choice.value}
              on:change={() => edit('background_mode', choice.value)}
            />
            <span>{choice.label}</span>
          </label>
        {/each}
      </div>
      {#if backgroundResult?.requested === 'glass' && backgroundResult.effective === 'translucent'}
        <p class="settings-note" role="status">当前实际：半透明纯色</p>
      {/if}
      <label class="opacity-row">
        <span>半透明底色不透明度</span>
        <span class="opacity-controls">
          <input
            aria-label="半透明底色不透明度"
            type="range"
            min="40"
            max="90"
            step="1"
            disabled={saving}
            value={values.background_opacity}
            on:input={(event) => edit('background_opacity', event.currentTarget.value)}
          />
          <output>{values.background_opacity}%</output>
        </span>
      </label>
      <div class="opacity-presets" aria-label="透明度快捷值">
        {#each [40, 65, 78, 90] as preset}
          <button type="button" disabled={saving} on:click={() => edit('background_opacity', String(preset))}>
            {preset}%
          </button>
        {/each}
      </div>
      <p class="settings-note">用于半透明纯色；毛玻璃降级为半透明时也生效。</p>
      <label class="opacity-row">
        <span>闲置淡化后不透明度</span>
        <span class="opacity-controls">
          <input
            aria-label="闲置淡化后不透明度"
            type="range"
            min="10"
            max="90"
            step="1"
            disabled={saving}
            value={values.idle_fade_opacity}
            on:input={(event) => edit('idle_fade_opacity', event.currentTarget.value)}
          />
          <output>{values.idle_fade_opacity}%</output>
        </span>
      </label>
      <div class="opacity-presets" aria-label="闲置淡化快捷值">
        {#each [20, 40, 60, 80] as preset}
          <button type="button" disabled={saving} on:click={() => edit('idle_fade_opacity', String(preset))}>
            {preset}%
          </button>
        {/each}
      </div>
      <p class="settings-note">数值越高越清楚；默认 20%。闲置 10 秒后生效。</p>
    </section>

    <TaskPresetsSettings disabled={saving} />

    <section>
      <h2>滴答同步</h2>
      <label class="switch-row">
        <span>启用完成后回写</span>
        <input
          type="checkbox"
          disabled={saving}
          checked={values.dida_sync_enabled === 'true'}
          on:change={(event) => edit('dida_sync_enabled', String(event.currentTarget.checked))}
        />
      </label>
      <label class="number-row">
        <span>CLI 路径</span>
        <input
          aria-label="DIDA CLI 路径"
          type="text"
          disabled={saving}
          value={values.dida_cli_path}
          on:input={(event) => edit('dida_cli_path', event.currentTarget.value)}
        />
      </label>
      <label class="number-row">
        <span>用户名（可选兜底）</span>
        <input
          aria-label="DIDA 用户名"
          type="text"
          disabled={saving}
          value={values.dida_username}
          on:input={(event) => edit('dida_username', event.currentTarget.value)}
        />
      </label>
      <p class="settings-note">优先使用清单成员 self=true；配置用户名只在成员接口不可用时兜底。这里应填账号用户名，不是显示名；通常可留空。</p>
      <div class="dida-actions">
        <button type="button" disabled={saving || checkingDidaCli} on:click={checkDidaCliPath}>
          {checkingDidaCli ? '检测中…' : '检测 CLI'}
        </button>
        <button type="button" disabled={saving || diagnosingDida} on:click={diagnoseDida}>
          {diagnosingDida ? '正在诊断…' : '连接诊断'}
        </button>
        {#if didaDiagnostic}<span class:dida-failed={didaDiagnosticError}>{didaDiagnostic}</span>{/if}
      </div>
      {#if didaDiagnosticError}
        <p class="dida-diagnostic-error">
          <strong>{didaDiagnosticError.kind}</strong>
          <span>{didaDiagnosticError.message}</span>
        </p>
      {/if}
      {#if didaStatus && !didaStatus.installed}
        <div class="install-help">
          <strong>未找到 DIDA CLI（{didaStatus.cliPath}）</strong>
          <span>{didaStatus.message}</span>
          <pre>npm install -g @suibiji/dida-cli
dida auth login</pre>
          <a href={didaStatus.helpUrl} target="_blank" rel="noreferrer">打开安装/使用帮助</a>
        </div>
      {:else if didaStatus && !didaStatus.loggedIn}
        <div class="install-help">
          <strong>DIDA CLI 已找到，但未确认登录</strong>
          <span>{didaStatus.message}</span>
          <pre>dida auth login</pre>
          <a href={didaStatus.helpUrl} target="_blank" rel="noreferrer">打开安装/使用帮助</a>
        </div>
      {:else if didaStatus}
        <p class="settings-note ok">已找到 CLI：{didaStatus.cliPath} · {didaStatus.message}</p>
      {/if}
      <DidaIgnoredTasks />
    </section>

    <section>
      <h2>界面显示</h2>
      <label class="opacity-row">
        <span>字体缩放</span>
        <span class="opacity-controls">
          <input
            aria-label="界面字体缩放"
            type="range"
            min="80"
            max="150"
            step="5"
            disabled={saving}
            value={values.ui_font_scale}
            on:input={(event) => edit('ui_font_scale', event.currentTarget.value)}
          />
          <output>{values.ui_font_scale}%</output>
        </span>
      </label>
      <div class="opacity-presets" aria-label="界面字体缩放快捷值">
        {#each [80, 100, 120, 150] as preset}
          <button type="button" disabled={saving} on:click={() => edit('ui_font_scale', String(preset))}>
            {preset}%
          </button>
        {/each}
      </div>
      <p class="settings-note">保存后应用到小组件、任务页和设置页。</p>
    </section>

    <section>
      <h2>提醒声音</h2>
      <label class="opacity-row">
        <span>提醒音量</span>
        <span class="opacity-controls">
          <input
            aria-label="提醒音量"
            type="range"
            min="0"
            max="100"
            step="1"
            disabled={saving}
            value={values.reminder_volume}
            on:input={(event) => edit('reminder_volume', event.currentTarget.value)}
          />
          <output>{values.reminder_volume}%</output>
        </span>
      </label>
      <div class="opacity-presets" aria-label="提醒音量快捷值">
        {#each [30, 50, 70, 100] as preset}
          <button type="button" disabled={saving} on:click={() => edit('reminder_volume', String(preset))}>
            {preset}%
          </button>
        {/each}
      </div>
      <p class="settings-note">每个阶段可选择铃声并试听；紧急声音更长、更明显。</p>
      <div class="custom-sound">
        <label class="file-row">
          <span>自定义 MP3</span>
          <input
            bind:this={customSoundInput}
            aria-label="选择自定义 MP3 铃声"
            type="file"
            accept=".mp3,audio/mpeg"
            disabled={saving || customSoundUploading}
            on:change={selectCustomSound}
          />
        </label>
        <div class="custom-sound-meta">
          {#if values.reminder_custom_sound_name}
            <span title={values.reminder_custom_sound_name}>当前：{values.reminder_custom_sound_name}</span>
            {#if customSoundDuration !== null}
              <span>{customSoundDuration.toFixed(1)} 秒</span>
            {/if}
            <button type="button" disabled={saving || customSoundUploading} on:click={clearCustomSound}>移除</button>
          {:else}
            <span>未上传；≤ {REMINDER_CUSTOM_SOUND_MAX_SECONDS} 秒、≤ {Math.round(REMINDER_CUSTOM_SOUND_MAX_BYTES / 1024 / 1024)}MB</span>
          {/if}
        </div>
      </div>
    </section>

    <section>
      <h2>总开关</h2>
      <label class="switch-row">
        <span>{spec('reminder_enabled').label}</span>
        <input
          type="checkbox" disabled={saving}
          checked={values.reminder_enabled === 'true'}
          on:change={(event) => edit('reminder_enabled', String(event.currentTarget.checked))}
        />
      </label>
    </section>

    <section>
      <h2>第 1 档提醒</h2>
      <label class="switch-row">
        <span>视觉提醒</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_warn_enabled === 'true'} on:change={(event) => edit('reminder_warn_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>触发百分比</span>
        <span><input aria-label="第 1 档触发百分比" type="number" disabled={saving} min="1" max="1000" step="1" value={values.reminder_warn_percent} on:input={(event) => edit('reminder_warn_percent', event.currentTarget.value)} /> %</span>
      </label>
      <label class="switch-row">
        <span>声音</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_warn_sound === 'true'} on:change={(event) => edit('reminder_warn_sound', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>铃声</span>
        <select aria-label="提前预警铃声" disabled={saving} bind:value={values.reminder_warn_sound_kind}>
          {#each REMINDER_SOUND_KINDS as kind}
            <option value={kind} disabled={kind === 'custom' && !values.reminder_custom_sound_data}>
              {REMINDER_SOUND_LABELS[kind]}
            </option>
          {/each}
        </select>
      </label>
      <button class="preview-button" type="button" disabled={saving || previewingSound} on:click={() => previewReminderSound(values.reminder_warn_sound_kind)}>
        试听第 1 档声音
      </button>
    </section>

    <section>
      <h2>第 2 档提醒</h2>
      <label class="switch-row">
        <span>视觉提醒</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_near_enabled === 'true'} on:change={(event) => edit('reminder_near_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>触发百分比</span>
        <span><input aria-label="第 2 档触发百分比" type="number" disabled={saving} min="1" max="1000" step="1" value={values.reminder_near_percent} on:input={(event) => edit('reminder_near_percent', event.currentTarget.value)} /> %</span>
      </label>
      <label class="switch-row">
        <span>声音</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_near_sound === 'true'} on:change={(event) => edit('reminder_near_sound', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>铃声</span>
        <select aria-label="临近截止铃声" disabled={saving} bind:value={values.reminder_near_sound_kind}>
          {#each REMINDER_SOUND_KINDS as kind}
            <option value={kind} disabled={kind === 'custom' && !values.reminder_custom_sound_data}>
              {REMINDER_SOUND_LABELS[kind]}
            </option>
          {/each}
        </select>
      </label>
      <button class="preview-button" type="button" disabled={saving || previewingSound} on:click={() => previewReminderSound(values.reminder_near_sound_kind)}>
        试听第 2 档声音
      </button>
    </section>

    <section>
      <h2>第 3 档提醒</h2>
      <label class="switch-row">
        <span>视觉提醒</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_due_enabled === 'true'} on:change={(event) => edit('reminder_due_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>触发百分比</span>
        <span><input aria-label="到期百分比" type="number" disabled={saving} min="1" max="1000" step="1" value={values.reminder_due_percent} on:input={(event) => edit('reminder_due_percent', event.currentTarget.value)} /> %</span>
      </label>
      <label class="switch-row">
        <span>系统通知</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_due_notify === 'true'} on:change={(event) => edit('reminder_due_notify', String(event.currentTarget.checked))} />
      </label>
      <label class="switch-row">
        <span>应用内声音</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_due_sound_enabled === 'true'} on:change={(event) => edit('reminder_due_sound_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>铃声</span>
        <select aria-label="到期铃声" disabled={saving} bind:value={values.reminder_due_sound_kind}>
          {#each REMINDER_SOUND_KINDS as kind}
            <option value={kind} disabled={kind === 'custom' && !values.reminder_custom_sound_data}>
              {REMINDER_SOUND_LABELS[kind]}
            </option>
          {/each}
        </select>
      </label>
      <button class="preview-button" type="button" disabled={saving || previewingSound} on:click={() => previewReminderSound(values.reminder_due_sound_kind)}>
        试听第 3 档声音
      </button>
    </section>

    <section>
      <h2>超时</h2>
      <label class="switch-row">
        <span>启用超时提醒</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_overdue_enabled === 'true'} on:change={(event) => edit('reminder_overdue_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="switch-row">
        <span>系统通知</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_overdue_notify === 'true'} on:change={(event) => edit('reminder_overdue_notify', String(event.currentTarget.checked))} />
      </label>
      <label class="switch-row">
        <span>应用内声音</span>
        <input type="checkbox" disabled={saving} checked={values.reminder_overdue_sound_enabled === 'true'} on:change={(event) => edit('reminder_overdue_sound_enabled', String(event.currentTarget.checked))} />
      </label>
      <label class="number-row">
        <span>铃声</span>
        <select aria-label="超时铃声" disabled={saving} bind:value={values.reminder_overdue_sound_kind}>
          {#each REMINDER_SOUND_KINDS as kind}
            <option value={kind} disabled={kind === 'custom' && !values.reminder_custom_sound_data}>
              {REMINDER_SOUND_LABELS[kind]}
            </option>
          {/each}
        </select>
      </label>
      <label class="number-row">
        <span>重复周期</span>
        <span><input aria-label="超时重复周期" type="number" disabled={saving} min="1" max="1440" step="1" value={values.reminder_overdue_interval_minutes} on:input={(event) => edit('reminder_overdue_interval_minutes', event.currentTarget.value)} /> 分钟</span>
      </label>
      <button class="preview-button" type="button" disabled={saving || previewingSound} on:click={() => previewReminderSound(values.reminder_overdue_sound_kind)}>
        试听超时声音
      </button>
    </section>

  {/if}

  {#if errors.length > 0}
    <ul class="errors">
      {#each errors as error}<li>{error}</li>{/each}
    </ul>
  {:else if saved}
    <p class="saved">已保存</p>
  {/if}
</main>

<style>
  .settings-view { width: 100%; height: 100%; padding: 14px; overflow-y: auto; background: #1e1e22; color: #f0f0f0; }
  header { position: sticky; z-index: 1; top: -14px; display: flex; align-items: center; justify-content: space-between; padding: 12px 0 8px; background: #1e1e22; }
  h1 { margin: 0; font-size: 18px; }
  header p { margin: 3px 0 0; color: #9ca0a8; }
  header button { min-width: 58px; height: 28px; border: 1px solid #596173; border-radius: 5px; background: #343946; color: #fff; cursor: pointer; }
  header button:disabled { cursor: default; opacity: 0.5; }
  section { margin: 0 0 10px; padding: 9px 10px; border: 1px solid #383a40; border-radius: 7px; background: #27282d; }
  h2 { margin: 0 0 5px; font-size: 12px; color: #d8d9dc; }
  label { min-height: 24px; }
  .switch-row, .number-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .switch-row input { width: 16px; height: 16px; }
  .number-row input { width: 72px; height: 22px; padding: 1px 4px; }
  .choice-group { display: grid; gap: 3px; }
  .choice-row { display: flex; align-items: center; gap: 7px; cursor: pointer; }
  .choice-row input { width: 14px; height: 14px; margin: 0; }
  .opacity-row { display: grid; gap: 5px; margin-top: 8px; }
  .opacity-controls { display: flex; align-items: center; gap: 8px; }
  .opacity-controls input { flex: 1; min-width: 0; }
  .opacity-controls output { min-width: 34px; text-align: right; font-variant-numeric: tabular-nums; }
  .opacity-presets { display: flex; gap: 4px; }
  .opacity-presets button { flex: 1; min-width: 0; height: 20px; padding: 0 2px; font-size: 10px; cursor: pointer; }
  .state { color: #aaaeb5; }
  .settings-note { margin: 6px 0 0; font-size: 12px; color: #b9bbc2; }
  .warning { margin-bottom: 8px; color: #f3c272; }
  .dida-actions { display: flex; align-items: center; gap: 6px; margin-top: 8px; }
  .dida-actions button { height: 22px; padding: 1px 8px; cursor: pointer; }
  .dida-actions button:disabled { cursor: default; opacity: 0.55; }
  .dida-actions span { font-size: 10px; color: #7bd88f; }
  .dida-actions span.dida-failed { color: #ff8177; }
  .dida-diagnostic-error { margin: 6px 0 0; padding: 6px; border-radius: 5px; color: #ffb2ab; background: rgba(207, 87, 77, 0.15); font-size: 10px; }
  .dida-diagnostic-error strong { display: block; }
  .dida-diagnostic-error span { display: block; word-break: break-word; }
  .install-help { margin-top: 8px; padding: 7px; border: 1px solid rgba(255,177,119,0.35); border-radius: 6px; color: #f3c272; background: rgba(243,194,114,0.08); font-size: 10px; }
  .install-help strong, .install-help span, .install-help pre { display: block; }
  .install-help pre { margin: 5px 0; padding: 6px; overflow-x: auto; color: #e8e8ea; background: #191a1e; border-radius: 4px; white-space: pre; }
  .install-help a { color: #8ab4ff; }
  .settings-note.ok { color: #7bd88f; }
  .custom-sound { display: grid; gap: 6px; margin-top: 9px; }
  .file-row { display: grid; gap: 4px; color: #b9bbc2; font-size: 12px; }
  .file-row input { width: 100%; font-size: 10px; }
  .custom-sound-meta { display: flex; align-items: center; gap: 8px; color: #b9bbc2; font-size: 10px; }
  .custom-sound-meta span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .custom-sound-meta button { height: 20px; padding: 0 8px; cursor: pointer; }
  .preview-button { width: 100%; height: 22px; margin-top: 7px; cursor: pointer; }
  .errors { margin: 6px 0 0; padding-left: 18px; color: #ff8177; }
  .saved { margin: 6px 0 0; color: #7bd88f; font-weight: 600; }
</style>
