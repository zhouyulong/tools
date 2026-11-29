use base64::{Engine as _, engine::general_purpose::STANDARD};
use tauri::AppHandle;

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
    use objc2::AnyThread;
    use objc2::rc::Retained;
    use objc2_app_kit::NSSound;
    use objc2_foundation::{NSData, NSString};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn system_sound_name(kind: &str) -> Option<&'static str> {
        match kind {
            "gentle" => Some("Pop"),
            "clear" => Some("Tink"),
            "prominent" => Some("Glass"),
            "urgent" => Some("Funk"),
            _ => None,
        }
    }

    pub fn play(
        kind: &str,
        volume_percent: i32,
        custom_sound_data: Option<&str>,
    ) -> Result<(), String> {
        let volume = volume_percent.clamp(0, 100) as f32 / 100.0;
        let sound = if kind == "custom" {
            let data_url = custom_sound_data.ok_or_else(|| "自定义 MP3 铃声缺失".to_string())?;
            let bytes = custom_sound_bytes(data_url)?;
            let data = NSData::with_bytes(&bytes);
            NSSound::initWithData(NSSound::alloc(), &data)
                .ok_or_else(|| "自定义 MP3 铃声无法播放".to_string())?
        } else {
            let name =
                system_sound_name(kind).ok_or_else(|| format!("不支持的提醒铃声: {kind}"))?;
            let name = NSString::from_str(name);
            NSSound::soundNamed(&name).ok_or_else(|| format!("系统铃声不可用: {kind}"))?
        };
        sound.setVolume(volume);
        if !sound.play() {
            return Err("提醒铃声播放失败".into());
        }

        thread_local! {
            static ACTIVE_SOUNDS: Rc<RefCell<Vec<Retained<NSSound>>>> = Rc::new(RefCell::new(Vec::new()));
        }

        ACTIVE_SOUNDS.with(|active| {
            let mut active = active.borrow_mut();
            active.retain(|item| item.isPlaying());
            active.push(sound);
        });
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub fn play_reminder_sound_on_main_thread(
    app: &AppHandle,
    kind: &str,
    volume_percent: i32,
    custom_sound_data: Option<&str>,
) -> Result<(), String> {
    let kind = kind.to_string();
    let custom_sound_data = custom_sound_data.map(str::to_string);
    let (sender, receiver) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let result = native::play(&kind, volume_percent, custom_sound_data.as_deref());
        let _ = sender.send(result);
    })
    .map_err(|error| format!("无法调度提醒铃声: {error}"))?;
    receiver
        .recv()
        .map_err(|_| "提醒铃声调度失败".to_string())?
}
