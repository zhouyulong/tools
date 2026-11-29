use crate::dida::{DidaCandidateDto, DidaCliStatusDto, DidaError, DidaIgnoredTaskDto};
use crate::position::PositionWriter;
use crate::reminder::{ReminderCheckDto, ReminderLevel};
use crate::tracker::{
    PendingTaskDto, PendingTaskInput, TaskDetailDto, TaskDto, TaskPresetsDto, Tracker,
};
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

type R<T> = Result<T, String>;

#[tauri::command]
pub fn create_task(
    state: State<'_, Tracker>,
    name: String,
    est_seconds: i64,
    tag: Option<String>,
    parent_task_id: Option<String>,
) -> R<TaskDto> {
    state.create_task(
        &name,
        est_seconds,
        tag.as_deref(),
        parent_task_id.as_deref(),
    )
}

#[tauri::command]
pub fn pause(state: State<'_, Tracker>, reason: String) -> R<TaskDto> {
    state.pause(&reason)
}

#[tauri::command]
pub fn resume(state: State<'_, Tracker>, expected_task_id: String) -> R<TaskDto> {
    state.resume(&expected_task_id)
}

#[tauri::command]
pub fn finish_task(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    expected_task_id: String,
) -> R<TaskDto> {
    // Local completion commits synchronously; DIDA write-back happens in the
    // background and must never fail or block the local finish.
    let task = state.finish(&expected_task_id)?;
    let task_id = task.id.clone();
    tauri::async_runtime::spawn(async move {
        let result = tauri::async_runtime::spawn_blocking(move || {
            let tracker = app.state::<Tracker>();
            tracker.dida_writeback_if_enabled(&task_id)
        })
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
        if let Err(error) = result {
            eprintln!("dida write-back failed: {error}");
        }
    });
    Ok(task)
}

#[tauri::command]
pub fn abandon_task(state: State<'_, Tracker>, expected_task_id: String) -> R<TaskDto> {
    state.abandon(&expected_task_id)
}

#[tauri::command]
pub fn current_task(state: State<'_, Tracker>) -> R<Option<TaskDto>> {
    state.current()
}

#[tauri::command]
pub fn list_finished(state: State<'_, Tracker>) -> R<Vec<TaskDto>> {
    state.list_finished()
}

#[tauri::command]
pub fn list_paused(state: State<'_, Tracker>) -> R<Vec<TaskDto>> {
    state.list_paused()
}

#[tauri::command]
pub fn task_detail(state: State<'_, Tracker>, task_id: String) -> R<TaskDetailDto> {
    state.task_detail(&task_id)
}

#[tauri::command]
pub fn get_setting(state: State<'_, Tracker>, key: String) -> R<Option<String>> {
    state.get_setting(&key)
}

#[tauri::command]
pub fn set_setting(state: State<'_, Tracker>, key: String, value: String) -> R<()> {
    state.set_setting(&key, &value)
}

#[tauri::command]
pub fn set_settings(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    values: std::collections::BTreeMap<String, String>,
) -> R<()> {
    state.set_settings(&values)?;
    if values.contains_key(crate::reminder::REMINDER_CUSTOM_SOUND_DATA_KEY)
        || values.contains_key(crate::reminder::REMINDER_CUSTOM_SOUND_NAME_KEY)
    {
        let _ = app.emit("reminder-custom-sound-changed", ());
    }
    Ok(())
}

#[tauri::command]
pub fn set_ui_font_scale(app: tauri::AppHandle, state: State<'_, Tracker>, scale: i64) -> R<i64> {
    let value = scale.clamp(
        crate::reminder::UI_FONT_SCALE_MIN,
        crate::reminder::UI_FONT_SCALE_MAX,
    );
    state.set_setting(crate::reminder::UI_FONT_SCALE_KEY, &value.to_string())?;
    app.emit("ui-font-scale-changed", value)
        .map(|_| value)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_task_presets(state: State<'_, Tracker>) -> R<TaskPresetsDto> {
    state.task_presets()
}

fn emit_task_presets(app: &tauri::AppHandle, presets: TaskPresetsDto) -> R<TaskPresetsDto> {
    app.emit("task-presets-changed", presets.clone())
        .map(|_| presets)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_tag_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    name: String,
) -> R<TaskPresetsDto> {
    let presets = state.add_tag_preset(&name)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn update_tag_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    old_name: String,
    new_name: String,
) -> R<TaskPresetsDto> {
    let presets = state.update_tag_preset(&old_name, &new_name)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn delete_tag_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    name: String,
) -> R<TaskPresetsDto> {
    let presets = state.delete_tag_preset(&name)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn add_duration_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    minutes: i64,
) -> R<TaskPresetsDto> {
    let presets = state.add_duration_preset(minutes)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn update_duration_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    old_minutes: i64,
    new_minutes: i64,
) -> R<TaskPresetsDto> {
    let presets = state.update_duration_preset(old_minutes, new_minutes)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn delete_duration_preset(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    minutes: i64,
) -> R<TaskPresetsDto> {
    let presets = state.delete_duration_preset(minutes)?;
    emit_task_presets(&app, presets)
}

#[tauri::command]
pub fn check_reminders(state: State<'_, Tracker>, expected_task_id: String) -> R<ReminderCheckDto> {
    state.check_reminders(&expected_task_id)
}

#[tauri::command]
pub fn check_dida_cli(
    state: State<'_, Tracker>,
    cli_path: Option<String>,
) -> Result<DidaCliStatusDto, String> {
    state.check_dida_cli(cli_path.as_deref())
}

#[tauri::command]
pub fn set_reminder_muted(
    state: State<'_, Tracker>,
    expected_task_id: String,
    muted: bool,
) -> R<TaskDto> {
    state.set_reminder_muted(&expected_task_id, muted)
}

#[tauri::command]
pub fn send_reminder_notification(
    app: tauri::AppHandle,
    state: State<'_, Tracker>,
    task_id: String,
    node: String,
    level: ReminderLevel,
    title: String,
    body: String,
) -> R<()> {
    state.with_reminder_notification(&task_id, &node, level, || {
        app.notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn play_reminder_sound(
    app: tauri::AppHandle,
    kind: String,
    volume_percent: i32,
    custom_sound_data: Option<String>,
) -> R<()> {
    #[cfg(target_os = "macos")]
    {
        crate::sound::play_reminder_sound_on_main_thread(
            &app,
            &kind,
            volume_percent,
            custom_sound_data.as_deref(),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, kind, volume_percent, custom_sound_data);
        Err("native reminder sound is unavailable".into())
    }
}

#[tauri::command]
pub async fn open_settings(app: tauri::AppHandle) -> R<()> {
    if let Some(window) = app.get_webview_window("settings") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html#settings".into()),
    )
    .title("traceTime 设置")
    .inner_size(360.0, 480.0)
    .resizable(false)
    .always_on_top(true)
    .build()
    .map(|_| ())
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_history(app: tauri::AppHandle) -> R<()> {
    if let Some(window) = app.get_webview_window("history") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        // Reuse can skip component mounting, and WebView focus events are not a
        // reliable refresh signal on every platform.
        app.emit_to("history", "history-refresh", ())
            .map_err(|e| e.to_string())?;
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(
        &app,
        "history",
        WebviewUrl::App("index.html#history".into()),
    )
    .title("traceTime 任务")
    .inner_size(720.0, 680.0)
    .resizable(true)
    .always_on_top(true)
    .build()
    .map_err(|e| e.to_string())?;
    let _ = window.set_focus();
    Ok(())
}

#[tauri::command]
pub fn delete_task(state: State<'_, Tracker>, task_id: String) -> R<()> {
    state.delete_task(&task_id)
}

#[tauri::command]
pub fn delete_tasks(state: State<'_, Tracker>, ids: Vec<String>) -> R<()> {
    state.delete_tasks(&ids)
}

#[tauri::command]
pub async fn save_text_file_via_dialog(
    app: tauri::AppHandle,
    contents: String,
    file_name: String,
) -> R<Option<String>> {
    // Dialog and filesystem I/O must stay off the main thread.
    tauri::async_runtime::spawn_blocking(move || {
        let selected = app
            .dialog()
            .file()
            .set_file_name(&file_name)
            .add_filter("traceTime JSON", &["json"])
            .blocking_save_file();
        match selected {
            None => Ok(None),
            Some(path) => {
                let path = path.into_path().map_err(|e| e.to_string())?;
                std::fs::write(&path, contents).map_err(|e| e.to_string())?;
                Ok(Some(path.to_string_lossy().into_owned()))
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

fn validate_widget_position(x: i64, y: i64) -> R<(i32, i32)> {
    let x = i32::try_from(x).map_err(|_| "invalid widget x position".to_string())?;
    let y = i32::try_from(y).map_err(|_| "invalid widget y position".to_string())?;
    Ok((x, y))
}

#[tauri::command]
pub fn set_widget_position(writer: State<'_, PositionWriter>, x: i64, y: i64) -> R<()> {
    writer.queue(validate_widget_position(x, y)?)
}

#[tauri::command]
pub fn set_widget_height(app: tauri::AppHandle, height: f64) -> R<()> {
    if !height.is_finite() {
        return Err("invalid widget height".into());
    }
    let window = app
        .get_webview_window("main")
        .ok_or("main window not found")?;
    window
        .set_size(tauri::LogicalSize::new(260.0, height.clamp(140.0, 240.0)))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_pending_tasks(state: State<'_, Tracker>) -> R<Vec<PendingTaskDto>> {
    state.list_pending_tasks()
}

#[tauri::command]
pub fn create_pending_task(
    state: State<'_, Tracker>,
    input: PendingTaskInput,
) -> R<PendingTaskDto> {
    state.create_pending_task(&input)
}

#[tauri::command]
pub fn update_pending_task(
    state: State<'_, Tracker>,
    id: String,
    input: PendingTaskInput,
) -> R<PendingTaskDto> {
    state.update_pending_task(&id, &input)
}

#[tauri::command]
pub fn delete_pending_task(state: State<'_, Tracker>, id: String) -> R<()> {
    state.delete_pending_task(&id)
}

#[tauri::command]
pub fn start_pending_task(state: State<'_, Tracker>, id: String) -> R<TaskDto> {
    state.start_pending_task(&id)
}

#[tauri::command]
pub fn list_dida_candidates(
    state: State<'_, Tracker>,
    username: Option<String>,
    due_from: Option<String>,
    due_to: Option<String>,
) -> Result<Vec<DidaCandidateDto>, DidaError> {
    state.list_dida_candidates(username.as_deref(), due_from.as_deref(), due_to.as_deref())
}

#[tauri::command]
pub fn import_dida_candidates(
    state: State<'_, Tracker>,
    candidates: Vec<DidaCandidateDto>,
) -> R<Vec<PendingTaskDto>> {
    state.import_dida_candidates(&candidates)
}

#[tauri::command]
pub fn ignore_dida_tasks(
    state: State<'_, Tracker>,
    candidates: Vec<DidaCandidateDto>,
) -> R<Vec<DidaIgnoredTaskDto>> {
    state.ignore_dida_tasks(&candidates)
}

#[tauri::command]
pub fn list_dida_ignored_tasks(state: State<'_, Tracker>) -> R<Vec<DidaIgnoredTaskDto>> {
    state.list_dida_ignored_tasks()
}

#[tauri::command]
pub fn retry_dida_sync(state: State<'_, Tracker>, task_id: String) -> R<()> {
    state.retry_dida_sync(&task_id)
}

#[tauri::command]
pub fn delete_dida_ignored_task(
    state: State<'_, Tracker>,
    project_id: String,
    task_id: String,
) -> R<()> {
    state.delete_dida_ignored_task(&project_id, &task_id)
}

#[cfg(test)]
mod tests {
    use super::validate_widget_position;

    #[test]
    fn widget_position_ipc_rejects_values_outside_i32_range() {
        assert_eq!(validate_widget_position(120, -80).unwrap(), (120, -80));
        assert!(validate_widget_position(i64::from(i32::MAX) + 1, 0).is_err());
        assert!(validate_widget_position(0, i64::from(i32::MIN) - 1).is_err());
    }
}
