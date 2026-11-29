use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_millis(50);
pub const DEFAULT_DIDA_CLI_PATH: &str = "dida";
pub const DIDA_SYNC_ENABLED_KEY: &str = "dida_sync_enabled";
pub const DIDA_CLI_PATH_KEY: &str = "dida_cli_path";
pub const DIDA_USERNAME_KEY: &str = "dida_username";
pub const DIDA_HELP_URL: &str = "https://help.dida365.com/articles/7464976698707017728";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DidaError {
    CliMissing { message: String },
    NotLoggedIn { message: String },
    Timeout { message: String },
    Parse { message: String },
    Network { message: String },
}

impl DidaError {
    pub fn message(&self) -> &str {
        match self {
            DidaError::CliMissing { message }
            | DidaError::NotLoggedIn { message }
            | DidaError::Timeout { message }
            | DidaError::Parse { message }
            | DidaError::Network { message } => message,
        }
    }

    fn cli_missing(message: impl Into<String>) -> Self {
        DidaError::CliMissing {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for DidaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            DidaError::CliMissing { .. } => "DIDA CLI 缺失",
            DidaError::NotLoggedIn { .. } => "DIDA 未登录",
            DidaError::Timeout { .. } => "DIDA 请求超时",
            DidaError::Parse { .. } => "DIDA 输出解析失败",
            DidaError::Network { .. } => "DIDA 网络失败",
        };
        write!(f, "{label}: {}", self.message())
    }
}

/// Injectable CLI boundary. Implementations must not use a shell.
pub trait DidaRunner: Send + Sync {
    fn run(&self, cli_path: &str, args: &[String]) -> Result<String, DidaError>;
}

pub struct SystemDidaRunner {
    timeout: Duration,
}

impl Default for SystemDidaRunner {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(20))
    }
}

impl SystemDidaRunner {
    pub fn with_timeout(timeout: Duration) -> Self {
        Self { timeout }
    }
}

fn cli_search_dirs(
    path_var: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path_var) = path_var {
        dirs.extend(std::env::split_paths(path_var));
    }
    if let Some(home) = home {
        dirs.push(PathBuf::from(home).join(".local/bin"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    dirs.push(PathBuf::from("/usr/bin"));
    dirs.push(PathBuf::from("/bin"));
    dirs
}

fn cli_search_path_var(
    path_var: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> std::ffi::OsString {
    std::env::join_paths(cli_search_dirs(path_var, home)).unwrap_or_default()
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn resolve_cli_path_with(
    cli_path: &str,
    path_var: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> String {
    let cli_path = cli_path.trim();
    // Absolute and relative file paths are intentional overrides; only bare
    // names need lookup because GUI apps often get a minimal PATH.
    if cli_path.contains('/') || cli_path.contains('\\') {
        return cli_path.to_string();
    }

    cli_search_dirs(path_var, home)
        .into_iter()
        .map(|directory| directory.join(cli_path))
        .find(|path| is_executable_file(path))
        .and_then(|path| path.to_str().map(str::to_string))
        .unwrap_or_else(|| cli_path.to_string())
}

pub(crate) fn resolve_cli_path(cli_path: &str) -> String {
    resolve_cli_path_with(
        cli_path,
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

impl DidaRunner for SystemDidaRunner {
    fn run(&self, cli_path: &str, args: &[String]) -> Result<String, DidaError> {
        let executable = resolve_cli_path(cli_path);
        // Node-based CLIs use `/usr/bin/env node`. GUI processes often receive
        // a minimal PATH even when Homebrew was used to install the CLI, so
        // give the child the same lookup list used to resolve `dida`.
        let child_path = cli_search_path_var(
            std::env::var_os("PATH").as_deref(),
            std::env::var_os("HOME").as_deref(),
        );
        let mut child = Command::new(&executable)
            .args(args)
            .env("PATH", child_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => {
                    DidaError::cli_missing(format!(
                        "无法启动 DIDA CLI `{cli_path}`: {error}；也可在设置中填完整路径，例如 /opt/homebrew/bin/dida"
                    ))
                }
                _ => DidaError::Network {
                    message: format!("无法启动 DIDA CLI `{executable}`: {error}"),
                },
            })?;

        // Reader threads avoid pipe-buffer deadlocks while the poll loop waits.
        let mut stdout_handle = child.stdout.take().expect("stdout piped");
        let mut stderr_handle = child.stderr.take().expect("stderr piped");
        let stdout_reader = std::thread::spawn(move || {
            let mut output = String::new();
            let _ = stdout_handle.read_to_string(&mut output);
            output
        });
        let stderr_reader = std::thread::spawn(move || {
            let mut output = String::new();
            let _ = stderr_handle.read_to_string(&mut output);
            output
        });

        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() >= self.timeout => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(DidaError::Timeout {
                        message: format!("DIDA CLI 在 {} 秒内未返回", self.timeout.as_secs()),
                    });
                }
                Ok(None) => std::thread::sleep(POLL_INTERVAL),
                Err(error) => {
                    return Err(DidaError::Network {
                        message: format!("等待 DIDA CLI 失败: {error}"),
                    });
                }
            }
        };
        let stdout = stdout_reader.join().unwrap_or_default();
        let stderr = stderr_reader.join().unwrap_or_default();

        if status.success() {
            return Ok(stdout);
        }
        Err(classify_cli_failure(&stderr, &stdout))
    }
}

fn classify_cli_failure(stderr: &str, stdout: &str) -> DidaError {
    let normalized = stderr.to_lowercase();
    if normalized.contains("env: node:") && normalized.contains("no such file") {
        return DidaError::cli_missing(
            "DIDA CLI 依赖 Node.js，但应用运行环境找不到 node。请确认 Node.js 已安装，或在设置中填写完整 dida 路径",
        );
    }
    let login_markers = [
        "not logged in",
        "please login",
        "unauthorized",
        "login required",
        "401",
    ];
    if login_markers
        .iter()
        .any(|marker| normalized.contains(marker))
    {
        DidaError::NotLoggedIn {
            message: stderr.trim().to_string(),
        }
    } else {
        let stderr = stderr.trim();
        let stdout = stdout.trim();
        let message = if !stderr.is_empty() {
            stderr.to_string()
        } else if !stdout.is_empty() {
            stdout.to_string()
        } else {
            "DIDA CLI 返回失败，且未提供错误信息".to_string()
        };
        DidaError::Network { message }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DidaCandidateDto {
    pub project_id: String,
    pub task_id: String,
    pub title: String,
    pub note: Option<String>,
    pub due_date: Option<String>,
    pub assignee: Option<String>,
    pub owner_known: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DidaIgnoredTaskDto {
    pub project_id: String,
    pub task_id: String,
    pub title: Option<String>,
    pub ignored_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DidaCliStatusDto {
    pub installed: bool,
    pub logged_in: bool,
    pub cli_path: String,
    pub message: String,
    pub help_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawCandidate {
    pub(crate) project_id: String,
    pub(crate) task_id: String,
    pub(crate) title: String,
    pub(crate) note: Option<String>,
    pub(crate) due_date: Option<String>,
    pub(crate) assignee: Option<String>,
    pub(crate) member_self_name: Option<String>,
}

fn text_field(value: &serde_json::Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value.get(*key))
        .and_then(|v| v.as_str())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Duplicate-aware JSON value used because some DIDA CLI responses repeat
/// object keys (for example `content`) and the final duplicate may be empty.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum JsonNode {
    Null,
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Array(Vec<JsonNode>),
    Object(Vec<(String, JsonNode)>),
}

impl JsonNode {
    fn as_array(&self) -> Option<&[JsonNode]> {
        match self {
            JsonNode::Array(items) => Some(items),
            _ => None,
        }
    }

    fn as_object(&self) -> Option<&[(String, JsonNode)]> {
        match self {
            JsonNode::Object(items) => Some(items),
            _ => None,
        }
    }
}

struct JsonNodeVisitor;

impl<'de> serde::de::Visitor<'de> for JsonNodeVisitor {
    type Value = JsonNode;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<JsonNode, E> {
        Ok(JsonNode::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<JsonNode, E> {
        Ok(JsonNode::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<JsonNode, E> {
        Ok(JsonNode::Number(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<JsonNode, E>
    where
        E: serde::de::Error,
    {
        Ok(JsonNode::Number(
            serde_json::Number::from_f64(value)
                .ok_or(serde::de::Error::custom("non-finite JSON number"))?,
        ))
    }

    fn visit_str<E>(self, value: &str) -> Result<JsonNode, E> {
        Ok(JsonNode::String(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<JsonNode, E> {
        Ok(JsonNode::Null)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<JsonNode, A::Error>
    where
        A: serde::de::SeqAccess<'de>,
    {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element::<JsonNode>()? {
            items.push(item);
        }
        Ok(JsonNode::Array(items))
    }

    fn visit_map<A>(self, mut map: A) -> Result<JsonNode, A::Error>
    where
        A: serde::de::MapAccess<'de>,
    {
        let mut items = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value::<JsonNode>()?;
            items.push((key, value));
        }
        Ok(JsonNode::Object(items))
    }
}

impl<'de> Deserialize<'de> for JsonNode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(JsonNodeVisitor)
    }
}

fn scalar_text(value: &JsonNode) -> Option<String> {
    match value {
        JsonNode::String(value) => Some(value.trim().to_owned()).filter(|value| !value.is_empty()),
        JsonNode::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

/// Selects the first non-empty duplicate across the requested field names.
fn node_text(value: &JsonNode, keys: &[&str]) -> Option<String> {
    let fields = value.as_object()?;
    keys.iter().find_map(|key| {
        fields
            .iter()
            .filter(|(field, _)| field == key)
            .find_map(|(_, value)| scalar_text(value))
    })
}

fn nested_member_self_name(value: &JsonNode) -> Option<String> {
    let members = value
        .as_object()?
        .iter()
        .find(|(key, _)| key == "members")
        .and_then(|(_, value)| value.as_array())?;
    members
        .iter()
        .find(|member| {
            member
                .as_object()
                .and_then(|fields| {
                    fields
                        .iter()
                        .find(|(key, _)| key == "self")
                        .map(|(_, value)| matches!(value, JsonNode::Bool(true)))
                })
                .unwrap_or(false)
        })
        .and_then(|member| node_text(member, &["username", "name", "userId", "id"]))
}

/// Parses the documented `dida task filter --json` shape. The root may be an
/// array or an object that nests the array under `tasks` or `data`.
pub(crate) fn parse_search_output(raw: &str) -> Result<Vec<RawCandidate>, DidaError> {
    let root: JsonNode = serde_json::from_str(raw).map_err(|error| DidaError::Parse {
        message: error.to_string(),
    })?;
    let items = match &root {
        JsonNode::Array(items) => items.as_slice(),
        JsonNode::Object(_) => root
            .as_object()
            .and_then(|fields| {
                fields
                    .iter()
                    .find(|(key, _)| key == "tasks" || key == "data")
                    .and_then(|(_, value)| value.as_array())
            })
            .ok_or(DidaError::Parse {
                message: "DIDA 搜索输出缺少任务数组".to_string(),
            })?,
        _ => {
            return Err(DidaError::Parse {
                message: "DIDA 搜索输出缺少任务数组".to_string(),
            });
        }
    };

    let mut candidates = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let project_id = node_text(item, &["projectId", "project_id"]).ok_or(DidaError::Parse {
            message: format!("第 {index} 个任务缺少 projectId"),
        })?;
        let task_id = node_text(item, &["id", "taskId", "task_id"]).ok_or(DidaError::Parse {
            message: format!("第 {index} 个任务缺少 id"),
        })?;
        let title = node_text(item, &["title", "name"]).ok_or(DidaError::Parse {
            message: format!("第 {index} 个任务缺少 title"),
        })?;
        let note = node_text(item, &["note", "content", "desc"]);
        let due_date = node_text(
            item,
            &["dueDate", "due_date", "due", "startDate", "start_date"],
        );
        let assignee = node_text(item, &["assignee", "assigneeUsername", "owner", "username"]);
        let member_self_name = nested_member_self_name(item);
        candidates.push(RawCandidate {
            project_id,
            task_id,
            title,
            note,
            due_date,
            assignee,
            member_self_name,
        });
    }
    Ok(candidates)
}

/// Project member `self=true` is authoritative; the configured username is a
/// fallback for projects where the member query is unavailable. A display name
/// in settings must not hide a task whose actual username differs.
pub(crate) fn owner_state(
    candidate: &RawCandidate,
    username: Option<&str>,
) -> Option<(Option<String>, bool)> {
    if let Some(member_name) = candidate.member_self_name.as_ref() {
        return Some((Some(member_name.clone()), true));
    }
    if let Some(username) = username.map(str::trim).filter(|v| !v.is_empty()) {
        return candidate
            .assignee
            .as_ref()
            .filter(|assignee| assignee.eq_ignore_ascii_case(username))
            .map(|assignee| (Some(assignee.clone()), true));
    }
    Some((candidate.assignee.clone(), false))
}

pub(crate) fn filter_command_args(
    due_from: Option<&str>,
    due_to: Option<&str>,
) -> Result<Vec<String>, DidaError> {
    let mut args = vec![
        "task".to_string(),
        "filter".to_string(),
        "--json".to_string(),
        "--status".to_string(),
        "0".to_string(),
    ];
    if let Some(from) = due_from {
        args.push("--start-date".to_string());
        args.push(local_day_bound(from, false)?);
    }
    if let Some(to) = due_to {
        args.push("--end-date".to_string());
        args.push(local_day_bound(to, true)?);
    }
    Ok(args)
}

pub(crate) fn project_members_args(project_id: &str) -> Vec<String> {
    vec![
        "project".to_string(),
        "members".to_string(),
        project_id.to_string(),
        "--json".to_string(),
    ]
}

pub(crate) fn parse_project_members_output(raw: &str) -> Option<String> {
    let root: serde_json::Value = serde_json::from_str(raw).ok()?;
    let members = root.as_array()?;
    members
        .iter()
        .find(|member| {
            member
                .get("self")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
        })
        .and_then(|member| {
            ["username", "name", "userId", "id"]
                .iter()
                .find_map(|key| member.get(*key))
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
}

fn mentions_login_problem(raw: &str) -> bool {
    let normalized = raw.to_lowercase();
    [
        "not logged in",
        "please login",
        "unauthorized",
        "login required",
        "401",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
}

fn display_message(raw: &str, fallback: &str) -> String {
    let message = raw
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(fallback);
    message.chars().take(300).collect()
}

/// Checks the configured executable and its login state without a shell.
/// `auth status` success is considered logged in unless its output explicitly
/// reports a login problem; other non-missing failures mean "found but unknown".
pub fn check_cli_status(cli_path: &str, runner: &dyn DidaRunner) -> DidaCliStatusDto {
    let cli_path = cli_path.trim();
    if cli_path.is_empty() {
        return DidaCliStatusDto {
            installed: false,
            logged_in: false,
            cli_path: DEFAULT_DIDA_CLI_PATH.to_string(),
            message: "CLI 路径为空".into(),
            help_url: DIDA_HELP_URL.into(),
        };
    }

    let result = runner.run(cli_path, &["auth".into(), "status".into()]);
    match result {
        Ok(output) if mentions_login_problem(&output) => DidaCliStatusDto {
            installed: true,
            logged_in: false,
            cli_path: cli_path.to_string(),
            message: display_message(&output, "DIDA CLI 未登录"),
            help_url: DIDA_HELP_URL.into(),
        },
        Ok(output) => DidaCliStatusDto {
            installed: true,
            logged_in: true,
            cli_path: cli_path.to_string(),
            message: display_message(&output, "已找到 DIDA CLI，登录状态正常"),
            help_url: DIDA_HELP_URL.into(),
        },
        Err(DidaError::NotLoggedIn { message }) => DidaCliStatusDto {
            installed: true,
            logged_in: false,
            cli_path: cli_path.to_string(),
            message: display_message(&message, "DIDA CLI 未登录"),
            help_url: DIDA_HELP_URL.into(),
        },
        Err(DidaError::CliMissing { message }) => DidaCliStatusDto {
            installed: false,
            logged_in: false,
            cli_path: cli_path.to_string(),
            message: display_message(&message, "未找到 DIDA CLI"),
            help_url: DIDA_HELP_URL.into(),
        },
        Err(error) => DidaCliStatusDto {
            installed: true,
            logged_in: false,
            cli_path: cli_path.to_string(),
            message: display_message(error.message(), "已找到 CLI，但无法确认登录状态"),
            help_url: DIDA_HELP_URL.into(),
        },
    }
}

/// Converts a local YYYY-MM-DD input to the ISO 8601 boundary expected by the
/// task filter API. Bare dates are ambiguous across time zones, so traceTime
/// always sends an explicit local offset.
pub(crate) fn local_day_bound(value: &str, end_of_day: bool) -> Result<String, DidaError> {
    let day = NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| DidaError::Parse {
        message: format!("日期格式必须是 YYYY-MM-DD: {value}"),
    })?;
    let time = if end_of_day {
        NaiveDateTime::parse_from_str("2000-01-01T23:59:59", "%Y-%m-%dT%H:%M:%S")
    } else {
        NaiveDateTime::parse_from_str("2000-01-01T00:00:00", "%Y-%m-%dT%H:%M:%S")
    }
    .map(|value| value.time())
    .map_err(|error| DidaError::Parse {
        message: format!("无法构造日期边界: {error}"),
    })?;
    let naive = day.and_time(time);
    let resolved = if end_of_day {
        Local.from_local_datetime(&naive).latest()
    } else {
        Local.from_local_datetime(&naive).earliest()
    };
    let Some(datetime): Option<DateTime<Local>> = resolved else {
        return Err(DidaError::Parse {
            message: format!("无法解析本地日期边界: {value}"),
        });
    };
    Ok(datetime.format("%Y-%m-%dT%H:%M:%S%:z").to_string())
}

#[derive(Debug, Clone)]
pub(crate) struct CompletionSummary<'a> {
    pub id: &'a str,
    pub started_at: &'a str,
    pub finished_at: &'a str,
    pub net_seconds: i64,
    pub gross_seconds: i64,
    pub est_seconds: i64,
    pub pause_count: i64,
}

pub(crate) fn completion_summary(summary: &CompletionSummary<'_>) -> String {
    let deviation = summary.net_seconds - summary.est_seconds;
    let pause_total = (summary.gross_seconds - summary.net_seconds).max(0);
    format!(
        "[traceTime 完成摘要]\ntraceTime ID: {}\n开始时间: {}\n完成时间: {}\n净耗时: {} 秒\n墙钟耗时: {} 秒\n预计时长: {} 秒\n偏差: {} 秒\n暂停次数: {}\n暂停总时长: {} 秒\n由 traceTime 标注",
        summary.id,
        summary.started_at,
        summary.finished_at,
        summary.net_seconds,
        summary.gross_seconds,
        summary.est_seconds,
        deviation,
        summary.pause_count,
        pause_total,
    )
}

pub(crate) fn trace_marker(id: &str) -> String {
    format!("traceTime ID: {id}")
}

pub(crate) fn contains_summary_marker(content: &str, id: &str) -> bool {
    content.contains(&trace_marker(id))
}

/// Appends one deterministic summary; an existing marker short-circuits.
pub(crate) fn content_with_summary(content: &str, summary: &str, id: &str) -> String {
    if contains_summary_marker(content, id) {
        return content.to_string();
    }
    if content.trim().is_empty() {
        summary.to_string()
    } else {
        format!("{}\n\n{summary}", content.trim_end())
    }
}

pub(crate) fn show_command_args(project_id: &str, task_id: &str) -> Vec<String> {
    vec![
        "task".to_string(),
        "show".to_string(),
        "--json".to_string(),
        "--project-id".to_string(),
        project_id.to_string(),
        "--task-id".to_string(),
        task_id.to_string(),
    ]
}

pub(crate) fn update_command_args(project_id: &str, task_id: &str, content: &str) -> Vec<String> {
    vec![
        "task".to_string(),
        "update".to_string(),
        "--project-id".to_string(),
        project_id.to_string(),
        "--task-id".to_string(),
        task_id.to_string(),
        "--status".to_string(),
        "completed".to_string(),
        "--content".to_string(),
        content.to_string(),
    ]
}

/// Reads the task body from `dida task show --json`.
pub(crate) fn parse_task_content(raw: &str) -> Result<String, DidaError> {
    let root: serde_json::Value = serde_json::from_str(raw).map_err(|error| DidaError::Parse {
        message: error.to_string(),
    })?;
    let task = root.get("task").unwrap_or(&root);
    text_field(task, &["content", "note", "desc"]).ok_or(DidaError::Parse {
        message: "DIDA 任务详情缺少 content 字段".to_string(),
    })
}

pub type SharedRunner = Arc<dyn DidaRunner>;

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn bare_cli_paths_search_path_then_common_gui_fallbacks() {
        let root = std::env::temp_dir().join(format!("traceTime-dida-test-{}", std::process::id()));
        let bin = root.join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let executable = bin.join("dida");
        std::fs::write(&executable, "#!/bin/sh\nexit 0\n").unwrap();

        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(
            resolve_cli_path_with(
                "dida",
                Some("/nonexistent".as_ref()),
                Some(root.as_os_str())
            ),
            executable.to_string_lossy()
        );
        assert_eq!(
            resolve_cli_path_with("/custom/dida", Some("".as_ref()), None),
            "/custom/dida"
        );

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn child_cli_path_includes_common_gui_fallback_dirs() {
        let path = cli_search_path_var(Some("/nonexistent".as_ref()), Some("/tmp".as_ref()));
        let dirs = std::env::split_paths(&path).collect::<Vec<_>>();
        assert!(dirs.contains(&PathBuf::from("/nonexistent")));
        assert!(dirs.contains(&PathBuf::from("/tmp/.local/bin")));
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(dirs.contains(&PathBuf::from("/usr/local/bin")));
    }

    #[test]
    fn parses_object_root_with_flexible_keys() {
        let raw = r#"{
          "tasks": [
            {
              "id": "t-1",
              "projectId": "p-1",
              "title": "写论文",
              "content": "先做实验",
              "dueDate": "2026-11-28",
              "assignee": "zhang",
              "members": [
                {"username": "zhang", "self": false},
                {"username": "li", "self": true}
              ]
            }
          ]
        }"#;
        let parsed = parse_search_output(raw).unwrap();
        assert_eq!(parsed.len(), 1);
        let candidate = &parsed[0];
        assert_eq!(candidate.project_id, "p-1");
        assert_eq!(candidate.task_id, "t-1");
        assert_eq!(candidate.title, "写论文");
        assert_eq!(candidate.note.as_deref(), Some("先做实验"));
        assert_eq!(candidate.due_date.as_deref(), Some("2026-11-28"));
        assert_eq!(candidate.assignee.as_deref(), Some("zhang"));
        assert_eq!(candidate.member_self_name.as_deref(), Some("li"));
    }

    #[test]
    fn duplicate_empty_content_keeps_first_nonempty_note() {
        let raw = r#"[
          {"projectId":"p","id":"t","title":"任务","content":"真实备注","content":"","desc":""}
        ]"#;
        let parsed = parse_search_output(raw).unwrap();
        assert_eq!(parsed[0].note.as_deref(), Some("真实备注"));
    }

    #[test]
    fn parses_array_root_and_snake_case_keys() {
        let raw = r#"[{"task_id":"t-2","project_id":"p-2","title":"B"}]"#;
        let parsed = parse_search_output(raw).unwrap();
        assert_eq!(parsed[0].task_id, "t-2");
    }

    #[test]
    fn malformed_output_returns_parse_error() {
        assert!(matches!(
            parse_search_output("not json"),
            Err(DidaError::Parse { .. })
        ));
        assert!(matches!(
            parse_search_output(r#"{"other": []}"#),
            Err(DidaError::Parse { .. })
        ));
        assert!(matches!(
            parse_search_output(r#"[{"projectId":"p"}]"#),
            Err(DidaError::Parse { .. })
        ));
    }

    #[test]
    fn member_self_wins_over_configured_display_name() {
        let candidate = RawCandidate {
            project_id: "p".into(),
            task_id: "t".into(),
            title: "T".into(),
            note: None,
            due_date: None,
            assignee: Some("zhouyulong@example.com".into()),
            member_self_name: Some("zhouyulong@example.com".into()),
        };
        assert_eq!(
            owner_state(&candidate, Some("ni_ni")),
            Some((Some("zhouyulong@example.com".into()), true))
        );
        assert_eq!(
            owner_state(&candidate, Some("zhouyulong@example.com")),
            Some((Some("zhouyulong@example.com".into()), true))
        );
    }

    #[test]
    fn member_self_is_used_without_username_and_unknown_owner_is_flagged() {
        let with_self = RawCandidate {
            project_id: "p".into(),
            task_id: "t".into(),
            title: "T".into(),
            note: None,
            due_date: None,
            assignee: None,
            member_self_name: Some("li".into()),
        };
        assert_eq!(
            owner_state(&with_self, None),
            Some((Some("li".into()), true))
        );
        let unknown = RawCandidate {
            member_self_name: None,
            assignee: None,
            ..with_self
        };
        assert_eq!(owner_state(&unknown, None), Some((None, false)));
    }

    #[test]
    fn filter_and_member_args_match_installed_cli_contract() {
        let unlimited = filter_command_args(None, None).unwrap();
        assert!(unlimited.starts_with(&[
            "task".into(),
            "filter".into(),
            "--json".into(),
            "--status".into(),
            "0".into()
        ]));
        let ranged = filter_command_args(Some("2026-11-01"), Some("2026-11-30")).unwrap();
        let start_index = ranged.iter().position(|arg| arg == "--start-date").unwrap();
        let end_index = ranged.iter().position(|arg| arg == "--end-date").unwrap();
        assert!(ranged[start_index + 1].starts_with("2026-11-01T00:00:00"));
        assert!(ranged[end_index + 1].starts_with("2026-11-30T23:59:59"));
        assert_eq!(
            project_members_args("p1"),
            ["project", "members", "p1", "--json"]
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn filter_args_use_explicit_local_day_boundaries() {
        let args = filter_command_args(Some("2026-11-29"), Some("2026-11-29")).unwrap();
        let start = args.iter().position(|arg| arg == "--start-date").unwrap();
        let end = args.iter().position(|arg| arg == "--end-date").unwrap();
        assert!(args[start + 1].starts_with("2026-11-29T00:00:00"));
        assert!(args[end + 1].starts_with("2026-11-29T23:59:59"));
        assert!(chrono::DateTime::parse_from_rfc3339(&args[start + 1]).is_ok());
        assert!(chrono::DateTime::parse_from_rfc3339(&args[end + 1]).is_ok());
        assert!(matches!(
            filter_command_args(Some("2026/11/29"), None),
            Err(DidaError::Parse { .. })
        ));
    }

    #[test]
    fn project_members_output_finds_self_username() {
        let raw = r#"[
          {"username":"other","displayName":"Other","self":false},
          {"username":"me@example.com","displayName":"Me","self":true}
        ]"#;
        assert_eq!(
            parse_project_members_output(raw).as_deref(),
            Some("me@example.com")
        );
        assert_eq!(parse_project_members_output("[]"), None);
        assert_eq!(parse_project_members_output("bad"), None);
    }

    #[test]
    fn summary_is_deterministic_and_contains_all_fields() {
        let summary = completion_summary(&CompletionSummary {
            id: "task-uuid",
            started_at: "2026-11-28T09:00:00+08:00",
            finished_at: "2026-11-28T09:40:00+08:00",
            net_seconds: 2100,
            gross_seconds: 2400,
            est_seconds: 1800,
            pause_count: 2,
        });
        assert!(summary.contains("traceTime ID: task-uuid"));
        assert!(summary.contains("净耗时: 2100 秒"));
        assert!(summary.contains("墙钟耗时: 2400 秒"));
        assert!(summary.contains("偏差: 300 秒"));
        assert!(summary.contains("暂停次数: 2"));
        assert!(summary.contains("暂停总时长: 300 秒"));
        assert!(summary.contains("由 traceTime 标注"));
        let repeated = completion_summary(&CompletionSummary {
            id: "task-uuid",
            started_at: "2026-11-28T09:00:00+08:00",
            finished_at: "2026-11-28T09:40:00+08:00",
            net_seconds: 2100,
            gross_seconds: 2400,
            est_seconds: 1800,
            pause_count: 2,
        });
        assert_eq!(summary, repeated);
    }

    #[test]
    fn summary_marker_prevents_duplicate_content() {
        let summary = completion_summary(&CompletionSummary {
            id: "t",
            started_at: "s",
            finished_at: "f",
            net_seconds: 1,
            gross_seconds: 1,
            est_seconds: 1,
            pause_count: 0,
        });
        let once = content_with_summary("已有内容", &summary, "t");
        assert!(once.contains("已有内容"));
        assert!(once.contains("traceTime ID: t"));
        let twice = content_with_summary(&once, &summary, "t");
        assert_eq!(once, twice);
        let empty = content_with_summary("", &summary, "t");
        assert_eq!(empty, summary);
    }

    #[test]
    fn task_content_parsing_accepts_wrapped_and_flat_shapes() {
        assert_eq!(
            parse_task_content(r#"{"task": {"content": "正文"}}"#).unwrap(),
            "正文"
        );
        assert_eq!(
            parse_task_content(r#"{"content":"  abc  "}"#).unwrap(),
            "abc"
        );
        assert!(matches!(
            parse_task_content(r#"{"id":"t"}"#),
            Err(DidaError::Parse { .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn system_runner_classifies_success_and_cli_failure() {
        let runner = SystemDidaRunner::default();
        assert_eq!(runner.run("true", &[]).unwrap(), "");
        let error = runner.run("false", &[]).unwrap_err();
        assert!(matches!(error, DidaError::Network { .. }));
    }

    #[cfg(unix)]
    #[test]
    fn system_runner_reports_timeout_and_missing_cli() {
        let runner = SystemDidaRunner::with_timeout(Duration::from_millis(150));
        assert!(matches!(
            runner.run("sleep", &["1".to_string()]),
            Err(DidaError::Timeout { .. })
        ));
        assert!(matches!(
            runner.run("definitely-not-dida-cli", &[]),
            Err(DidaError::CliMissing { .. })
        ));
    }

    #[test]
    fn cli_failure_classification_detects_login_errors() {
        assert!(matches!(
            classify_cli_failure("error: not logged in", ""),
            DidaError::NotLoggedIn { .. }
        ));
        assert!(matches!(
            classify_cli_failure("network unreachable", ""),
            DidaError::Network { .. }
        ));
        let DidaError::Network { message } = classify_cli_failure("", "fetch failed") else {
            panic!("expected network error")
        };
        assert_eq!(message, "fetch failed");
    }

    struct StatusRunner(Result<String, DidaError>);

    impl DidaRunner for StatusRunner {
        fn run(&self, _cli_path: &str, _args: &[String]) -> Result<String, DidaError> {
            self.0.clone()
        }
    }

    #[test]
    fn cli_status_reports_installed_and_login_state() {
        let status = check_cli_status("/opt/dida", &StatusRunner(Ok("logged in".into())));
        assert!(status.installed);
        assert!(status.logged_in);
        assert_eq!(status.cli_path, "/opt/dida");

        let status = check_cli_status("/opt/dida", &StatusRunner(Ok("not logged in".into())));
        assert!(status.installed);
        assert!(!status.logged_in);

        let status = check_cli_status(
            "missing",
            &StatusRunner(Err(DidaError::CliMissing {
                message: "missing".into(),
            })),
        );
        assert!(!status.installed);
        assert!(!status.logged_in);

        let status = check_cli_status(
            "/opt/dida",
            &StatusRunner(Err(DidaError::Network {
                message: "network unreachable".into(),
            })),
        );
        assert!(status.installed);
        assert!(!status.logged_in);
        assert_eq!(status.message, "network unreachable");
    }
}
