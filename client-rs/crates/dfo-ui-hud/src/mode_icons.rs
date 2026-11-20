//! The interaction mode icons' names, ported from `src/ui/modeIcons.js`: which DFU icon set a crosshair style picks
//! and each mode's file. The PNGs are served from `art/dfu-icons/`; the app loads the style's whole set at once, as
//! LoadAssets does, and draws the mode's name while a picture is missing.

/// LoadAssets' switch: the setting's word to the file-name prefix of its set.
pub fn mode_icon_set(style: &str) -> &'static str {
    match style.to_lowercase().as_str() {
        "classic" | "classicxhair" => "classic",
        "monochrome" => "mono",
        "colour" | "colourxhair" => "colour",
        _ => "icon",
    }
}

/// The port's mode names to DFU's file suffixes (the port's `dialogue` is DFU's Talk).
pub const MODE_ICON_SUFFIX: [(&str, &str); 4] =
    [("steal", "steal"), ("grab", "grab"), ("info", "info"), ("dialogue", "talk")];

/// The icon's served path under the app root (`art/dfu-icons/classic-grab.png`), or `None` for an unknown mode.
pub fn mode_icon_path(style: &str, mode: &str) -> Option<String> {
    let (_, suffix) = MODE_ICON_SUFFIX.iter().find(|(m, _)| *m == mode)?;
    Some(format!("art/dfu-icons/{}-{suffix}.png", mode_icon_set(style)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_pick_their_sets() {
        assert_eq!(mode_icon_path("ClassicXhair", "dialogue").as_deref(), Some("art/dfu-icons/classic-talk.png"));
        assert_eq!(mode_icon_path("anything", "grab").as_deref(), Some("art/dfu-icons/icon-grab.png"));
        assert_eq!(mode_icon_path("colour", "fly"), None);
    }
}
