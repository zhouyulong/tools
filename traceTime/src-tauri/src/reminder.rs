use serde::{Deserialize, Serialize};

const DEFAULT_EST_SECONDS: i64 = 60;
const DEFAULT_OVERDUE_INTERVAL_MINUTES: i64 = 10;
pub const OVERDUE_INTERVAL_KEY: &str = "reminder_overdue_interval_minutes";
pub const REMINDER_VOLUME_KEY: &str = "reminder_volume";
pub const UI_FONT_SCALE_KEY: &str = "ui_font_scale";
pub const UI_FONT_SCALE_MIN: i64 = 80;
pub const UI_FONT_SCALE_MAX: i64 = 150;
pub const WARN_SOUND_KIND_KEY: &str = "reminder_warn_sound_kind";
pub const NEAR_SOUND_KIND_KEY: &str = "reminder_near_sound_kind";
pub const DUE_SOUND_ENABLED_KEY: &str = "reminder_due_sound_enabled";
pub const DUE_SOUND_KIND_KEY: &str = "reminder_due_sound_kind";
pub const OVERDUE_SOUND_ENABLED_KEY: &str = "reminder_overdue_sound_enabled";
pub const OVERDUE_SOUND_KIND_KEY: &str = "reminder_overdue_sound_kind";
pub const REMINDER_CUSTOM_SOUND_DATA_KEY: &str = "reminder_custom_sound_data";
pub const REMINDER_CUSTOM_SOUND_NAME_KEY: &str = "reminder_custom_sound_name";
pub const REMINDER_CUSTOM_SOUND_MAX_DATA_LENGTH: usize = 1_600_000;
pub const REMINDER_SOUND_KINDS: [&str; 5] = ["gentle", "clear", "prominent", "urgent", "custom"];

pub fn validate_reminder_custom_sound_data(value: &str) -> Result<(), String> {
    if value.starts_with("data:audio/mpeg;base64,")
        && value.len() <= REMINDER_CUSTOM_SOUND_MAX_DATA_LENGTH
    {
        Ok(())
    } else {
        Err("自定义 MP3 铃声无效或超过 1MB".into())
    }
}

pub fn validate_reminder_custom_sound_name(value: &str) -> Result<(), String> {
    if value.chars().count() <= 200 {
        Ok(())
    } else {
        Err("自定义 MP3 名称不能超过 200 个字符".into())
    }
}

fn valid_integer(value: &str, range: std::ops::RangeInclusive<i64>) -> Option<i64> {
    value
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|number| range.contains(number))
}

pub fn parse_overdue_interval(value: Option<&str>) -> Result<i64, String> {
    match value {
        None => Ok(DEFAULT_OVERDUE_INTERVAL_MINUTES),
        Some(value) => valid_integer(value, 1..=1440)
            .ok_or_else(|| format!("invalid integer setting {OVERDUE_INTERVAL_KEY}: {value}")),
    }
}

pub fn load_overdue_interval(value: Option<&str>) -> i64 {
    parse_overdue_interval(value).unwrap_or(DEFAULT_OVERDUE_INTERVAL_MINUTES)
}

pub fn parse_reminder_volume(value: &str) -> Result<i64, String> {
    valid_integer(value, 0..=100)
        .ok_or_else(|| format!("invalid integer setting {REMINDER_VOLUME_KEY}: {value}"))
}

pub fn parse_reminder_sound_kind(key: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    REMINDER_SOUND_KINDS
        .contains(&value)
        .then(|| value.to_string())
        .ok_or_else(|| format!("invalid reminder sound kind setting {key}: {value}"))
}

#[derive(Debug, Clone)]
pub struct ReminderConfig {
    pub reminder_enabled: bool,
    pub warn_enabled: bool,
    pub warn_percent: i64,
    pub near_enabled: bool,
    pub near_percent: i64,
    pub due_enabled: bool,
    pub due_percent: i64,
    pub overdue_enabled: bool,
    pub overdue_notify: bool,
    pub overdue_interval_minutes: i64,
    pub warn_sound: bool,
    pub near_sound: bool,
    pub due_notify: bool,
    pub reminder_volume: i64,
    pub warn_sound_kind: String,
    pub near_sound_kind: String,
    pub due_sound_enabled: bool,
    pub due_sound_kind: String,
    pub overdue_sound_enabled: bool,
    pub overdue_sound_kind: String,
    est_seconds: i64,
    overdue_interval_from_net: Option<i64>,
    overdue_upgrade_cutoff_net: Option<i64>,
}

impl Default for ReminderConfig {
    fn default() -> Self {
        Self {
            reminder_enabled: true,
            warn_enabled: true,
            warn_percent: 75,
            near_enabled: true,
            near_percent: 90,
            due_enabled: true,
            due_percent: 100,
            overdue_enabled: true,
            overdue_notify: true,
            overdue_interval_minutes: DEFAULT_OVERDUE_INTERVAL_MINUTES,
            warn_sound: false,
            near_sound: false,
            due_notify: true,
            reminder_volume: 70,
            warn_sound_kind: "clear".into(),
            near_sound_kind: "prominent".into(),
            due_sound_enabled: true,
            due_sound_kind: "urgent".into(),
            overdue_sound_enabled: true,
            overdue_sound_kind: "urgent".into(),
            est_seconds: DEFAULT_EST_SECONDS,
            overdue_interval_from_net: None,
            overdue_upgrade_cutoff_net: None,
        }
    }
}

impl ReminderConfig {
    pub fn from_settings(
        get: impl Fn(&str) -> Result<Option<String>, String>,
    ) -> Result<Self, String> {
        fn bool_value(
            get: &impl Fn(&str) -> Result<Option<String>, String>,
            key: &str,
            default: bool,
        ) -> Result<bool, String> {
            Ok(match get(key)?.as_deref().map(str::trim) {
                Some("true" | "1") => true,
                Some("false" | "0") => false,
                _ => default,
            })
        }

        fn int_value(
            get: &impl Fn(&str) -> Result<Option<String>, String>,
            key: &str,
            default: i64,
            range: std::ops::RangeInclusive<i64>,
        ) -> Result<i64, String> {
            Ok(get(key)?
                .and_then(|value| valid_integer(&value, range))
                .unwrap_or(default))
        }

        fn sound_kind_value(
            get: &impl Fn(&str) -> Result<Option<String>, String>,
            key: &str,
            default: &str,
        ) -> Result<String, String> {
            match get(key)? {
                None => Ok(default.to_string()),
                Some(value) => parse_reminder_sound_kind(key, &value),
            }
        }

        let defaults = Self::default();
        let mut percentages = [
            int_value(
                &get,
                "reminder_warn_percent",
                defaults.warn_percent,
                1..=1000,
            )?,
            int_value(
                &get,
                "reminder_near_percent",
                defaults.near_percent,
                1..=1000,
            )?,
            int_value(&get, "reminder_due_percent", defaults.due_percent, 1..=1000)?,
        ];
        percentages.sort_unstable();

        Ok(Self {
            reminder_enabled: bool_value(&get, "reminder_enabled", defaults.reminder_enabled)?,
            warn_enabled: bool_value(&get, "reminder_warn_enabled", defaults.warn_enabled)?,
            warn_percent: percentages[0],
            near_enabled: bool_value(&get, "reminder_near_enabled", defaults.near_enabled)?,
            near_percent: percentages[1],
            due_enabled: bool_value(&get, "reminder_due_enabled", defaults.due_enabled)?,
            due_percent: percentages[2],
            overdue_enabled: bool_value(
                &get,
                "reminder_overdue_enabled",
                defaults.overdue_enabled,
            )?,
            overdue_notify: bool_value(&get, "reminder_overdue_notify", defaults.overdue_notify)?,
            overdue_interval_minutes: load_overdue_interval(get(OVERDUE_INTERVAL_KEY)?.as_deref()),
            warn_sound: bool_value(&get, "reminder_warn_sound", defaults.warn_sound)?,
            near_sound: bool_value(&get, "reminder_near_sound", defaults.near_sound)?,
            due_notify: bool_value(&get, "reminder_due_notify", defaults.due_notify)?,
            reminder_volume: int_value(
                &get,
                REMINDER_VOLUME_KEY,
                defaults.reminder_volume,
                0..=100,
            )?,
            warn_sound_kind: sound_kind_value(
                &get,
                WARN_SOUND_KIND_KEY,
                &defaults.warn_sound_kind,
            )?,
            near_sound_kind: sound_kind_value(
                &get,
                NEAR_SOUND_KIND_KEY,
                &defaults.near_sound_kind,
            )?,
            due_sound_enabled: bool_value(&get, DUE_SOUND_ENABLED_KEY, defaults.due_sound_enabled)?,
            due_sound_kind: sound_kind_value(&get, DUE_SOUND_KIND_KEY, &defaults.due_sound_kind)?,
            overdue_sound_enabled: bool_value(
                &get,
                OVERDUE_SOUND_ENABLED_KEY,
                defaults.overdue_sound_enabled,
            )?,
            overdue_sound_kind: sound_kind_value(
                &get,
                OVERDUE_SOUND_KIND_KEY,
                &defaults.overdue_sound_kind,
            )?,
            ..defaults
        })
    }

    pub(crate) fn for_task(
        mut self,
        est_seconds: i64,
        overdue_interval_from_net: Option<i64>,
        overdue_upgrade_cutoff_net: Option<i64>,
    ) -> Self {
        self.est_seconds = est_seconds;
        self.overdue_interval_from_net = overdue_interval_from_net;
        self.overdue_upgrade_cutoff_net = overdue_upgrade_cutoff_net;
        self
    }

    fn overdue_interval_seconds(&self) -> i128 {
        i128::from(self.overdue_interval_minutes) * 60
    }

    fn overdue_milestone_at(&self, net: i128, due_at: i128) -> Option<i128> {
        let interval = self.overdue_interval_seconds();
        let anchor = i128::from(self.overdue_upgrade_cutoff_net.unwrap_or(0)).max(due_at);
        let repeats = (net - anchor).max(0) / interval;
        let reached = anchor + repeats * interval;
        (repeats > 0
            && self
                .overdue_interval_from_net
                .is_none_or(|from| reached >= i128::from(from)))
        .then_some(reached)
    }

    pub(crate) fn repeat_delayed_past_recovery(&self, closed_net: i64) -> bool {
        // Keep a schedule that already reaches a repeat by the time a reset would.
        // Use cadence only: current reminder toggles must not hide a stale boundary.
        let due_at = i128::from(threshold_seconds(self.est_seconds, self.due_percent));
        let first_after_reset =
            i128::from(closed_net).max(due_at) + self.overdue_interval_seconds();
        self.overdue_milestone_at(first_after_reset, due_at)
            .is_none()
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReminderConfigDto {
    pub reminder_enabled: bool,
    pub warn_enabled: bool,
    pub warn_percent: i64,
    pub near_enabled: bool,
    pub near_percent: i64,
    pub due_enabled: bool,
    pub due_percent: i64,
    pub overdue_enabled: bool,
    pub overdue_notify: bool,
    pub overdue_interval_minutes: i64,
    pub warn_sound: bool,
    pub near_sound: bool,
    pub due_notify: bool,
    pub reminder_volume: i64,
    pub warn_sound_kind: String,
    pub near_sound_kind: String,
    pub due_sound_enabled: bool,
    pub due_sound_kind: String,
    pub overdue_sound_enabled: bool,
    pub overdue_sound_kind: String,
}

impl From<&ReminderConfig> for ReminderConfigDto {
    fn from(config: &ReminderConfig) -> Self {
        Self {
            reminder_enabled: config.reminder_enabled,
            warn_enabled: config.warn_enabled,
            warn_percent: config.warn_percent,
            near_enabled: config.near_enabled,
            near_percent: config.near_percent,
            due_enabled: config.due_enabled,
            due_percent: config.due_percent,
            overdue_enabled: config.overdue_enabled,
            overdue_notify: config.overdue_notify,
            overdue_interval_minutes: config.overdue_interval_minutes,
            warn_sound: config.warn_sound,
            near_sound: config.near_sound,
            due_notify: config.due_notify,
            reminder_volume: config.reminder_volume,
            warn_sound_kind: config.warn_sound_kind.clone(),
            near_sound_kind: config.near_sound_kind.clone(),
            due_sound_enabled: config.due_sound_enabled,
            due_sound_kind: config.due_sound_kind.clone(),
            overdue_sound_enabled: config.overdue_sound_enabled,
            overdue_sound_kind: config.overdue_sound_kind.clone(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ReminderLevel {
    Warn,
    Near,
    Due,
    Overdue,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct DueReminder {
    pub node: String,
    pub level: ReminderLevel,
    pub title: String,
    pub body: String,
    pub notify: bool,
    pub sound: bool,
    pub sound_kind: String,
}

impl DueReminder {
    pub fn notification_allowed(&self, task_muted: bool) -> bool {
        self.notify
            && match self.level {
                ReminderLevel::Due => true,
                ReminderLevel::Overdue => !task_muted,
                ReminderLevel::Warn | ReminderLevel::Near => false,
            }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReminderCheckDto {
    pub net_seconds: i64,
    pub config: ReminderConfigDto,
    pub reminders: Vec<DueReminder>,
}

fn threshold_seconds(est_seconds: i64, percent: i64) -> i64 {
    ((est_seconds as i128 * percent as i128) / 100).clamp(0, i64::MAX as i128) as i64
}

pub fn due_reminders(net_seconds: i64, config: &ReminderConfig) -> Vec<DueReminder> {
    if !config.reminder_enabled {
        return Vec::new();
    }

    let net_seconds = net_seconds.max(0);
    let due_at = threshold_seconds(config.est_seconds, config.due_percent);
    let mut reminders = Vec::new();
    if config.warn_enabled
        && net_seconds >= threshold_seconds(config.est_seconds, config.warn_percent)
    {
        reminders.push(DueReminder {
            node: "warn".into(),
            level: ReminderLevel::Warn,
            title: "接近预计时长".into(),
            body: format!("已使用预计时长的 {}%", config.warn_percent),
            notify: false,
            sound: config.warn_sound,
            sound_kind: config.warn_sound_kind.clone(),
        });
    }
    if config.near_enabled
        && net_seconds >= threshold_seconds(config.est_seconds, config.near_percent)
    {
        reminders.push(DueReminder {
            node: "near".into(),
            level: ReminderLevel::Near,
            title: "即将达到预计时长".into(),
            body: format!("已使用预计时长的 {}%", config.near_percent),
            notify: false,
            sound: config.near_sound,
            sound_kind: config.near_sound_kind.clone(),
        });
    }
    if config.due_enabled && net_seconds >= due_at {
        reminders.push(DueReminder {
            node: "due".into(),
            level: ReminderLevel::Due,
            title: "已达到预计时长".into(),
            body: "请尽快收尾".into(),
            notify: config.due_notify,
            sound: config.due_sound_enabled,
            sound_kind: config.due_sound_kind.clone(),
        });
    }
    // Overdue tasks at upgrade start a fresh interval at the saved net time.
    // Otherwise the due deadline is the anchor. A late poll considers only the
    // newest reached milestone, and interval edits never backfill past nodes.
    let due_at = i128::from(due_at);
    let net = i128::from(net_seconds);
    if config.overdue_enabled
        && let Some(reached) = config.overdue_milestone_at(net, due_at)
    {
        let reached_milestone = reached - due_at;
        let current_overtime = net - due_at;
        reminders.push(DueReminder {
            node: format!("overdue:at:{reached_milestone}"),
            level: ReminderLevel::Overdue,
            title: "任务已超时".into(),
            body: format!("已超过到期时间 {} 分钟", current_overtime / 60),
            notify: config.overdue_notify,
            sound: config.overdue_sound_enabled,
            sound_kind: config.overdue_sound_kind.clone(),
        });
    }
    reminders
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_sound_data_and_name_are_validated() {
        assert!(validate_reminder_custom_sound_data("data:audio/mpeg;base64,SGVsbG8=").is_ok());
        assert!(validate_reminder_custom_sound_data("data:text/plain;base64,SGVsbG8=").is_err());
        assert!(
            validate_reminder_custom_sound_data(
                &"x".repeat(REMINDER_CUSTOM_SOUND_MAX_DATA_LENGTH + 1)
            )
            .is_err()
        );
        assert!(validate_reminder_custom_sound_name("alert.mp3").is_ok());
        assert!(validate_reminder_custom_sound_name(&"名".repeat(201)).is_err());
    }

    #[test]
    fn default_config_maps_all_four_stages() {
        let config = ReminderConfig::default();
        let due = due_reminders(46, &config); // 75% of 60s
        assert_eq!(
            due.iter().map(|x| x.node.as_str()).collect::<Vec<_>>(),
            vec!["warn"]
        );
        let due = due_reminders(55, &config);
        assert_eq!(
            due.iter().map(|x| x.node.as_str()).collect::<Vec<_>>(),
            vec!["warn", "near"]
        );
        let due = due_reminders(60, &config);
        assert_eq!(
            due.iter().map(|x| x.node.as_str()).collect::<Vec<_>>(),
            vec!["warn", "near", "due"]
        );
    }

    #[test]
    fn malformed_reminder_values_do_not_disable_valid_stored_thresholds_and_toggles() {
        let config = ReminderConfig::from_settings(|key| {
            Ok(match key {
                "reminder_warn_percent" => Some("82".into()),
                "reminder_near_percent" => Some("nope".into()),
                "reminder_due_percent" => Some("111".into()),
                "reminder_warn_sound" => Some("true".into()),
                "reminder_due_notify" => Some("false".into()),
                "reminder_overdue_interval_minutes" => Some("not an interval".into()),
                _ => None,
            })
        })
        .unwrap();
        assert_eq!(
            (config.warn_percent, config.near_percent, config.due_percent),
            (82, 90, 111)
        );
        assert!(config.warn_sound);
        assert!(!config.due_notify);
        assert_eq!(config.overdue_interval_minutes, 10);
    }

    #[test]
    fn out_of_range_settings_use_defaults_and_stage_percentages_are_sorted() {
        let config = ReminderConfig::from_settings(|key| {
            Ok(match key {
                "reminder_warn_percent" => Some("1200".into()),
                "reminder_near_percent" => Some("50".into()),
                "reminder_due_percent" => Some("25".into()),
                "reminder_overdue_interval_minutes" => Some("0".into()),
                _ => None,
            })
        })
        .unwrap();
        assert_eq!(
            (config.warn_percent, config.near_percent, config.due_percent),
            (25, 50, 75)
        );
        assert_eq!(config.overdue_interval_minutes, 10);
    }

    #[test]
    fn overdue_includes_all_relevant_stages_and_only_latest_reached_milestone() {
        let config = ReminderConfig::default();
        let due = due_reminders(1300, &config); // 1240 seconds overdue
        assert_eq!(
            due.iter().map(|r| r.node.as_str()).collect::<Vec<_>>(),
            ["warn", "near", "due", "overdue:at:1200"]
        );
        assert_eq!(due[3].level, ReminderLevel::Overdue);
        assert!(due[3].notify);
    }

    #[test]
    fn new_interval_includes_an_exact_edit_boundary_but_never_an_earlier_one() {
        let config = ReminderConfig {
            overdue_interval_minutes: 1,
            ..ReminderConfig::default()
        };
        let overdue_at = |edit, elapsed| {
            due_reminders(elapsed, &config.clone().for_task(60, Some(edit), None))
                .into_iter()
                .find(|r| r.level == ReminderLevel::Overdue)
                .map(|r| r.node)
        };
        assert_eq!(overdue_at(180, 182).as_deref(), Some("overdue:at:120"));
        assert_eq!(overdue_at(181, 182), None);
        assert_eq!(overdue_at(181, 245).as_deref(), Some("overdue:at:180"));
    }

    #[test]
    fn upgrade_starts_a_full_interval_and_keeps_due_relative_node_ids() {
        let config = ReminderConfig {
            overdue_interval_minutes: 1,
            ..ReminderConfig::default()
        };
        let overdue_at = |reset, edit, elapsed| {
            due_reminders(elapsed, &config.clone().for_task(60, edit, Some(reset)))
                .into_iter()
                .find(|r| r.level == ReminderLevel::Overdue)
                .map(|r| r.node)
        };
        assert_eq!(overdue_at(95, None, 154), None);
        assert_eq!(overdue_at(95, None, 155).as_deref(), Some("overdue:at:95"));
        assert_eq!(overdue_at(95, None, 277).as_deref(), Some("overdue:at:215"));
        assert_eq!(overdue_at(95, Some(156), 157), None);
        assert_eq!(
            overdue_at(95, Some(155), 155).as_deref(),
            Some("overdue:at:95")
        );
        assert_eq!(overdue_at(45, None, 119), None);
        assert_eq!(overdue_at(45, None, 120).as_deref(), Some("overdue:at:60"));
    }

    #[test]
    fn fractional_thresholds_floor_for_all_stages() {
        // Also exercised by the TypeScript visual/countdown tests.
        let config = ReminderConfig {
            est_seconds: 61,
            due_percent: 95,
            overdue_interval_minutes: 1,
            ..ReminderConfig::default()
        };
        for (elapsed, expected) in [
            (44, vec![]),
            (45, vec!["warn"]),
            (54, vec!["warn", "near"]),
            (56, vec!["warn", "near"]),
            (57, vec!["warn", "near", "due"]),
            (116, vec!["warn", "near", "due"]),
            (117, vec!["warn", "near", "due", "overdue:at:60"]),
        ] {
            let reminders = due_reminders(elapsed, &config);
            assert_eq!(
                reminders
                    .iter()
                    .map(|r| r.node.as_str())
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
}
