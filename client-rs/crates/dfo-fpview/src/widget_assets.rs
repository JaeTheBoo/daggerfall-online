//! Where Weapon Widget's and Shield Widget's pictures come from (src/combat/weapon/weaponWidgetAssets.js,
//! src/combat/shieldWidgetAssets.js): the names a weapon frame's picture is looked up by, which stored files belong to
//! the mod, its manifest's match, and the shield sprites' files and sizes.
//!
//! shortcut: the `.dfmod` door (a Unity AssetBundle opened and its textures decoded) is not ported: no Unity bundle
//! reader exists in Rust yet (dfo-hosts' seasons door says the same); the loose PNGs are. Decoding a PNG and uploading
//! it are the host's.

use crate::shield_widget::{shield_texture_name, SHIELD_TEXTURE_COUNT};

/// A mod's identity as its manifest names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModId {
    pub guid: &'static str,
    pub title: &'static str,
    pub version: &'static str,
    pub author: &'static str,
}

pub const WEAPON_WIDGET_MOD: ModId = ModId {
    guid: "9f301f2b-298b-43d8-8f3f-c54deaa841e0",
    title: "Weapon Widget",
    version: "1.6",
    author: "RedRoryOTheGlen",
};
pub const SHIELD_WIDGET_MOD: ModId = ModId {
    guid: "e59d8114-e9a2-4e8e-84e8-4666475dbb9f",
    title: "Shield Widget",
    version: "1.6",
    author: "RedRoryOTheGlen",
};

// shortcut: private copies of src/systems/seasonsIliacBayAssets.js DFMOD_KEY_PREFIX (dfo-hosts) and src/systems/item/itemInfo.js MATERIAL_NAMES
// (dfo-items), whose crates this one does not reach; dedupe at merge.
pub const DFMOD_KEY_PREFIX: &str = "dfmod/";
const MATERIAL_NAMES: [&str; 10] =
    ["Iron", "Steel", "Silver", "Elven", "Dwarven", "Mithril", "Adamantium", "Ebony", "Orcish", "Daedric"];
/// src/characters/weapons.js WEAPON_MATERIALS.None: bare hands, the werecreature.
pub const MATERIAL_NONE: i32 = -1;

/// widgetMetalName: the metal's name, or None for bare hands (or an index past the table).
pub fn widget_metal_name(material: Option<i32>) -> Option<&'static str> {
    match material {
        Some(m) if m != MATERIAL_NONE => usize::try_from(m).ok().and_then(|i| MATERIAL_NAMES.get(i).copied()),
        _ => None,
    }
}

/// widgetTextureName: a weapon frame's picture name, `w_` under `double_scale` (src/combat/diverseWeapons/diverseWeapons.js
/// customTextureNames' first).
pub fn widget_texture_name(file: &str, record: i64, frame: i64, material: Option<i32>, double_scale: bool) -> String {
    let metal = widget_metal_name(material).map(|m| format!("_{m}")).unwrap_or_default();
    let plain = format!("{file}_{record}-{frame}{metal}");
    if double_scale {
        format!("w_{plain}")
    } else {
        plain
    }
}

fn base_name(n: &str) -> &str {
    &n[n.rfind('/').map_or(0, |i| i + 1)..]
}
/// `/weapon.?widget/i` on the file's own name, and `.dfmod` at its end.
fn is_widget_dfmod(name: &str) -> bool {
    let low = name.to_lowercase();
    if !low.ends_with(".dfmod") {
        return false;
    }
    let b = base_name(&low);
    b.match_indices("weapon").any(|(i, _)| {
        let rest = &b[i + 6..];
        rest.starts_with("widget") || rest.chars().next().is_some_and(|c| rest[c.len_utf8()..].starts_with("widget"))
    })
}
fn is_png(name: &str) -> bool {
    name.to_lowercase().ends_with(".png")
}
/// `/(^|\/)w?_?WEAPO/i`.
fn has_weapon_stem(name: &str) -> bool {
    let low = name.to_lowercase();
    let starts = std::iter::once(0).chain(low.match_indices('/').map(|(i, _)| i + 1));
    starts.into_iter().any(|s| {
        let mut r = &low[s..];
        r = r.strip_prefix('w').filter(|r| r.starts_with('_') || r.starts_with("weapo")).unwrap_or(r);
        r = r.strip_prefix('_').unwrap_or(r);
        r.starts_with("weapo")
    })
}

/// setWeaponWidgetSources' filter: the stored names that can carry the mod's pictures - its bundle and any loose PNG
/// spelt as it asks.
pub fn weapon_widget_source_names<'a>(names: &[&'a str]) -> Vec<&'a str> {
    names
        .iter()
        .copied()
        .filter(|n| (n.starts_with(DFMOD_KEY_PREFIX) && is_widget_dfmod(n)) || (is_png(n) && has_weapon_stem(n)))
        .collect()
}

/// The bundle's manifest is the mod's: by GUID, then title. The second answer: its version is not the port's.
pub fn widget_manifest_matches(manifest: &serde_json::Value) -> Option<bool> {
    let guid = manifest.get("GUID").and_then(|v| v.as_str());
    let title = manifest.get("ModTitle").and_then(|v| v.as_str());
    if guid != Some(WEAPON_WIDGET_MOD.guid) && title != Some(WEAPON_WIDGET_MOD.title) {
        return None;
    }
    let version = match manifest.get("ModVersion") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(s)) if s.is_empty() => None,
        Some(serde_json::Value::String(s)) => Some(s.clone()),
        Some(serde_json::Value::Bool(false)) => None,
        Some(v) if v.as_f64() == Some(0.0) => None,
        Some(v) => Some(v.to_string()),
    };
    Some(version.is_some_and(|v| v != WEAPON_WIDGET_MOD.version))
}

/// weaponWidgetImage's loose arm: the stored PNG whose own name, less `.png`, is the picture's name.
pub fn widget_loose_png<'a>(names: &[&'a str], name: &str) -> Option<&'a str> {
    names.iter().copied().find(|n| {
        let b = base_name(n);
        is_png(n) && &b[..b.len() - 4] == name
    })
}

/// shieldTextureFileName: TextureReplacement's spelling, `archive_record-frame`.
pub fn shield_texture_file_name(index: i32) -> String {
    let (archive, record, frame) = shield_texture_name(index);
    format!("{archive}_{record}-{frame}")
}

/// shieldSpritePath: the vendored sprite's path from the repo's root.
pub fn shield_sprite_path(index: i32) -> String {
    format!("vendor/shield-widget/Textures/{}.png", shield_texture_file_name(index))
}

/// SHIELD_ARCHIVE_SIZES: each archive's one sprite size (width, height): buckler, round, kite, tower.
pub const SHIELD_ARCHIVE_SIZES: [(i32, (f64, f64)); 4] =
    [(112360, (134.0, 131.0)), (112361, (157.0, 132.0)), (112362, (157.0, 125.0)), (112363, (196.0, 146.0))];

/// shieldWidgetSize: the sprite's size, known before any picture loads (the widget's `texture_size`).
pub fn shield_widget_size(index: i32) -> Option<(f64, f64)> {
    if !(0..SHIELD_TEXTURE_COUNT).contains(&index) {
        return None;
    }
    let archive = shield_texture_name(index).0;
    SHIELD_ARCHIVE_SIZES.iter().find(|(a, _)| *a == archive).map(|(_, s)| *s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_names_take_the_mods_files() {
        let names = [
            "dfmod/weapon widget.dfmod",
            "dfmod/weaponwidget.dfmod",
            "dfmod/weapon_x_widget.dfmod",
            "dfmod/seasons.dfmod",
            "loose/w_WEAPON04.CIF_0-1.png",
            "WEAPON04.png",
            "x/_weapo.png",
            "x/ww_weapon.png",
            "x/a_weapon.png",
        ];
        assert_eq!(
            weapon_widget_source_names(&names),
            [
                "dfmod/weapon widget.dfmod",
                "dfmod/weaponwidget.dfmod",
                "loose/w_WEAPON04.CIF_0-1.png",
                "WEAPON04.png",
                "x/_weapo.png"
            ]
        );
    }
}
