use base64::{Engine as _, engine::general_purpose::STANDARD};
pub fn custom_sound_bytes(data_url: &str) -> Result<Vec<u8>, String> {
    let encoded = data_url
        .strip_prefix("data:audio/mpeg;base64,")
        .ok_or_else(|| "自定义 MP3 铃声无效".to_string())?;
    STANDARD
        .decode(encoded)
        .map_err(|error| format!("自定义 MP3 铃声解码失败: {error}"))
        .and_then(|bytes| {
            if bytes.is_empty() {
                Err("自定义 MP3 铃声为空".to_string())
            } else {
                Ok(bytes)
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_sound_data_url_is_decoded_strictly() {
        assert!(
            custom_sound_bytes("data:audio/mpeg;base64,SGVsbG8=")
                .unwrap()
                .eq(b"Hello")
        );
        assert!(custom_sound_bytes("data:text/plain;base64,SGVsbG8=").is_err());
        assert!(custom_sound_bytes("data:audio/mpeg;base64,###").is_err());
        assert!(custom_sound_bytes("data:audio/mpeg;base64,").is_err());
    }
}

#[cfg(target_os = "macos")]
mod native {
    use super::custom_sound_bytes;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use uuid::Uuid;

    fn system_sound_path(kind: &str) -> Result<PathBuf, String> {
        let file_name = match kind {
            "gentle" => "Pop.aiff",
            "clear" => "Tink.aiff",
            "prominent" => "Glass.aiff",
            "urgent" => "Funk.aiff",
            _ => return Err(format!("不支持的提醒铃声: {kind}")),
        };
        let path = Path::new("/System/Library/Sounds").join(file_name);
        path.is_file()
            .then_some(path)
            .ok_or_else(|| format!("系统铃声不可用: {kind}"))
    }

    pub fn play(
        kind: &str,
        volume_percent: i32,
        custom_sound_data: Option<&str>,
    ) -> Result<(), String> {
        let volume = volume_percent.clamp(0, 100) as f32 / 100.0;
        if kind == "custom" {
            let data_url = custom_sound_data.ok_or_else(|| "自定义 MP3 铃声缺失".to_string())?;
            let bytes = custom_sound_bytes(data_url)?;
            let path =
                std::env::temp_dir().join(format!("tracetime-reminder-{}.mp3", Uuid::new_v4()));
            let play_result = fs::write(&path, bytes)
                .map_err(|error| format!("无法写入临时铃声: {error}"))
                .and_then(|()| run_afplay(&path, volume));
            let _ = fs::remove_file(&path);
            play_result
        } else {
            let path = system_sound_path(kind)?;
            run_afplay(&path, volume)
        }
    }

    fn run_afplay(path: &Path, volume: f32) -> Result<(), String> {
        let output = Command::new("/usr/bin/afplay")
            .arg("-v")
            .arg(volume.to_string())
            .arg(path)
            .output()
            .map_err(|error| format!("无法启动系统音频播放: {error}"))?;
        if output.status.success() {
            return Ok(());
        }

        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(if !stderr.is_empty() {
            format!("提醒铃声播放失败: {stderr}")
        } else if !stdout.is_empty() {
            format!("提醒铃声播放失败: {stdout}")
        } else {
            "提醒铃声播放失败".to_string()
        })
    }
}

#[cfg(target_os = "macos")]
pub fn play_reminder_sound(
    kind: &str,
    volume_percent: i32,
    custom_sound_data: Option<&str>,
) -> Result<(), String> {
    native::play(kind, volume_percent, custom_sound_data)
}

#[cfg(not(target_os = "macos"))]
pub fn play_reminder_sound(
    kind: &str,
    volume_percent: i32,
    custom_sound_data: Option<&str>,
) -> Result<(), String> {
    let _ = (kind, volume_percent, custom_sound_data);
    Err("当前平台没有内置原生铃声播放".to_string())
}
