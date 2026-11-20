//! The HUD's sound cues, by name only: this crate plays no audio. Ported from `src/ui/uiClickSound.js` (the click
//! under the enhanced skin) and `src/ui/effectPreviewSound.js` (a tried-on effect's sound in the storefront). The app's
//! audio plays them.

/// A press on something clickable under the enhanced skin: DAGGER.SND's ButtonClick (`SOUND.ButtonClick`). It sounds
/// once a gesture: not when the press's own handler already played a one-shot since the pointer went down.
pub const UI_CLICK_SOUND: u32 = 360;
/// A pointer-down older than this is another gesture's (ms).
pub const CLICK_GESTURE_MS: f64 = 10_000.0;

/// `uiClickSound`'s once-a-gesture rule: whether the click sounds, given when its gesture began (`press_at`; `None`
/// for a key's click, which starts its window at itself) and the last one-shot's time.
pub fn click_sounds(now: f64, press_at: Option<f64>, last_one_shot_at: Option<f64>) -> bool {
    let at = press_at.filter(|p| now - p < CLICK_GESTURE_MS).unwrap_or(now);
    last_one_shot_at.is_none_or(|l| l < at)
}

/// A tried-on effect's sound plays at this share of the Sound Volume.
pub const PREVIEW_SOUND_SHARE: f64 = 0.55;

/// `STOREFRONT_SFX`: the storefront's clips, key and file (served under the storefront's sound folder).
pub const STOREFRONT_SFX: [(&str, &str); 10] = [
    ("storefront:kill-ashen", "fx-kill-ashen.wav"),
    ("storefront:kill-voidrend", "fx-kill-voidrend.wav"),
    ("storefront:kill-pyre", "fx-kill-pyre.wav"),
    ("storefront:kill-tonal", "fx-kill-tonal.wav"),
    ("storefront:portal-runic", "fx-portal-runic.wav"),
    ("storefront:portal-daedric", "fx-portal-daedric.wav"),
    ("storefront:portal-aetheric", "fx-portal-aetheric.wav"),
    ("storefront:portal-brass", "fx-portal-brass.wav"),
    ("storefront:season-tremor", "fx-season-tremor.wav"),
    ("storefront:season-hum", "fx-season-hum.wav"),
];

/// `previewSoundKey`: the clip a slot's effect plays (a kill or a portal), `None` for one with none.
pub fn preview_sound_key(slot: &str, key: &str) -> Option<&'static str> {
    let want = match slot {
        "kill" if !key.is_empty() => format!("storefront:kill-{key}"),
        "portal" if !key.is_empty() => format!("storefront:portal-{key}"),
        _ => return None,
    };
    STOREFRONT_SFX.iter().find(|(k, _)| *k == want).map(|(k, _)| *k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cues_are_named_and_sound_once_a_gesture() {
        assert_eq!(preview_sound_key("kill", "pyre"), Some("storefront:kill-pyre"));
        assert_eq!(preview_sound_key("mount", "pyre"), None);
        assert_eq!(preview_sound_key("portal", "nope"), None);
        assert!(click_sounds(100.0, Some(50.0), None));
        assert!(!click_sounds(100.0, Some(50.0), Some(60.0)), "the press already sounded");
        assert!(click_sounds(100.0, None, Some(60.0)), "a key's click opens its window at itself");
    }
}
