//! The UI packs (src/systems/uiPack.js): art that re-dresses the classic screens, the way Daggerfall Unity's
//! loose-file injection does. GrimoireUI ships under `public/art/grimoire-ui/` byte for byte, and its listing
//! (`vendor/grimoire-ui/grimoire-ui.files.json`, the `Files` array) is the one authority on what it holds: the
//! caller reads it and hands the list here. A pack is worn only over the classic skin.

use std::collections::HashMap;

pub const UI_PACK_NONE: &str = "none";
/// The one pack today: its pref token and its directory under the app's public root.
pub const GRIMOIRE_ID: &str = "grimoire";
pub const GRIMOIRE_DIR: &str = "art/grimoire-ui";

/// src/systems/uiPack.js clean: 'none' or a known pack id, else None.
fn clean(v: Option<&str>) -> Option<&str> {
    v.filter(|v| *v == UI_PACK_NONE || *v == GRIMOIRE_ID)
}

/// src/systems/uiPack.js activeUiPack: the pack being worn, or None. `skin` is uiSkin's answer, `url` the page's `uipack`,
/// `skin_override` whether the URL overrides the skin, `pref` the stored choice.
pub fn active_ui_pack(skin: &str, url: Option<&str>, skin_override: bool, pref: Option<&str>) -> Option<&'static str> {
    if skin != "classic" {
        return None;
    }
    let id = clean(url).or(if skin_override { Some(UI_PACK_NONE) } else { clean(pref) }).unwrap_or(UI_PACK_NONE);
    (id == GRIMOIRE_ID).then_some(GRIMOIRE_ID)
}

/// src/systems/uiPack.js setUiPack: whether a choice is one to store (a bad value is a typo and changes nothing).
pub fn ui_pack_choice_ok(id: &str) -> bool {
    clean(Some(id)).is_some()
}

/// A pack's files by the name the port asks for, each its path under the pack's directory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackIndex {
    /// By IMG name, upper case (`INVE00I0.IMG`).
    pub img: HashMap<String, String>,
    /// By `FILE_r-f`, upper case (`BUTTONS.RCI_21-0`).
    pub cif_rci: HashMap<String, String>,
    /// The save window's colour textures, by name lower case.
    pub colours: HashMap<String, String>,
    /// By font file (`FONT0003.FNT`).
    pub fonts: HashMap<String, String>,
}

fn strip_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len()).filter(|h| h.eq_ignore_ascii_case(prefix)).map(|_| &s[prefix.len()..])
}

fn strip_suffix_ci<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let at = s.len().checked_sub(suffix.len())?;
    s.get(at..).filter(|t| t.eq_ignore_ascii_case(suffix)).map(|_| &s[..at])
}

/// Where a shipped file stands: `Textures/...` and `Fonts/...` keep their folders under the pack's directory.
fn served_path(file: &str) -> &str {
    file.strip_prefix("StreamingAssets/Textures/").or_else(|| file.strip_prefix("StreamingAssets/")).unwrap_or(file)
}

/// src/systems/uiPack.js packIndex: the pack's index from its listing.
pub fn pack_index(files: &[&str]) -> PackIndex {
    let mut ix = PackIndex::default();
    for f in files {
        let served = served_path(f);
        let png = strip_suffix_ci(served, ".png").filter(|s| !s.is_empty());
        if let Some(n) = png.and_then(|s| strip_ci(s, "Img/")).filter(|n| !n.is_empty()) {
            ix.img.insert(n.to_uppercase(), served.to_string());
        } else if let Some(n) = png.and_then(|s| strip_ci(s, "CifRci/")).filter(|n| !n.is_empty()) {
            ix.cif_rci.insert(n.to_uppercase(), served.to_string());
        } else if let Some(font) = font_name(served) {
            ix.fonts.insert(format!("{font}.FNT"), served.to_string());
        } else if let Some(n) = png.filter(|n| !n.contains('/')) {
            ix.colours.insert(n.to_lowercase(), served.to_string());
        }
    }
    ix
}

/// `Fonts/FONT0003-SDF.ttf` (or .otf) to `FONT0003`.
fn font_name(served: &str) -> Option<String> {
    let rest = strip_ci(served, "Fonts/")?;
    let stem = strip_suffix_ci(rest, ".ttf").or_else(|| strip_suffix_ci(rest, ".otf"))?;
    let name = strip_suffix_ci(stem, "-SDF")?;
    let digits = strip_ci(name, "FONT")?;
    (digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit())).then(|| name.to_uppercase())
}

impl PackIndex {
    /// packImgUrl: the pack's file for an IMG, as a path under the pack's directory.
    pub fn img_path(&self, name: &str) -> Option<&str> {
        self.img.get(&name.to_uppercase()).map(String::as_str)
    }
    /// packCifRciUrl: one CIF/RCI record's frame.
    pub fn cif_rci_path(&self, file: &str, record: u32, frame: u32) -> Option<&str> {
        self.cif_rci.get(&format!("{}_{record}-{frame}", file.to_uppercase())).map(String::as_str)
    }
    /// packColourUrl: a save window colour texture (DFU's camelCase name).
    pub fn colour_path(&self, name: &str) -> Option<&str> {
        self.colours.get(&name.to_lowercase()).map(String::as_str)
    }
    /// packFontUrl: a font, `FONT0003` or `FONT0003.FNT`.
    pub fn font_path(&self, fnt: &str) -> Option<&str> {
        let up = fnt.to_uppercase();
        let stem = up.strip_suffix(".FNT").unwrap_or(&up);
        self.fonts.get(&format!("{stem}.FNT")).map(String::as_str)
    }
}
