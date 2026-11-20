//! Vanilla Enhanced (`src/systems/vanillaEnhanced/`): which registered texture mods are Vanilla Enhanced, whether it or
//! Daggerfall's own textures are worn, what wearing either switches, and the shipped packs' list and URLs.
//!
//! The door's state (the registered mods, Replace Game Artwork, the loose pack's count, the kept add-ons pref) is the
//! caller's: each rule takes it as plain values, and a wear answers its plan for the caller to apply. The fetch and the
//! PNG decode are the render track's. `vanillaEnhancedDecodeWorker.js` is a web worker (a fetch, a decode and a resample
//! off the page's thread): no rule lives there, so nothing of it is ported.

use serde_json::Value;
use std::collections::BTreeSet;

/// `VE_BASE`: the Base's Mod.FileName, the name its add-ons depend on.
pub const VE_BASE: &str = "vanilla enhanced - base";
/// `VE_BASE_GUID`.
pub const VE_BASE_GUID: &str = "1f124f8c-dd01-48ad-a5b9-0b4a0e4702d2";
/// `VE_LINK`.
pub const VE_LINK: &str = "https://www.nexusmods.com/daggerfallunity/mods/273";
/// `VE_ADDONS_PREF`.
pub const VE_ADDONS_PREF: &str = "veAddons";
// shortcut: private copy of improvedInteriorLighting.js:IIL_MOD.guid, dedupe at merge.
const IIL_GUID: &str = "55d7c31a-c571-45ea-bb72-fb5aa359e106";

/// A registered texture mod as `attachedDfmods()` lists it (the fields the rules read).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexMod {
    /// The JS record's `key`.
    pub key: String,
    /// The JS record's `fileName`.
    pub file_name: String,
    /// The JS record's `title`.
    pub title: String,
    /// The JS record's `guid`.
    pub guid: Option<String>,
    /// The JS record's `deps`.
    pub deps: Vec<String>,
    /// The JS record's `enabled`.
    pub enabled: bool,
}

/// `isVeBase(m)`.
pub fn is_ve_base(m: &TexMod) -> bool {
    m.file_name == VE_BASE || m.guid.as_deref() == Some(VE_BASE_GUID)
}

/// `isVeFamily(m)`: the Base, or a mod that depends on it.
pub fn is_ve_family(m: &TexMod) -> bool {
    is_ve_base(m) || m.deps.iter().any(|d| d == VE_BASE)
}

/// `isIilMod(m)` (improvedInteriorLighting.js): the lighting mod, by its GUID or its title.
pub fn is_iil_mod(m: &TexMod) -> bool {
    m.guid.as_deref() == Some(IIL_GUID)
        || crate::dex::csv::js_trim(&m.title).eq_ignore_ascii_case("improved interior lighting")
}

/// `textureMods()`: the door's mods but the lighting mod.
pub fn texture_mods(mods: &[TexMod]) -> Vec<&TexMod> {
    mods.iter().filter(|m| !is_iil_mod(m)).collect()
}

/// `veBase()`: the registered Base.
pub fn ve_base(mods: &[TexMod]) -> Option<&TexMod> {
    mods.iter().find(|m| is_ve_base(m))
}

/// `veAddons()`: the registered add-ons, in load order.
pub fn ve_addons(mods: &[TexMod]) -> Vec<&TexMod> {
    texture_mods(mods).into_iter().filter(|m| is_ve_family(m) && !is_ve_base(m)).collect()
}

/// `veWorn()`: the Base on behind Replace Game Artwork (`replacement`).
pub fn ve_worn(replacement: bool, mods: &[TexMod]) -> bool {
    replacement && ve_base(mods).is_some_and(|b| b.enabled)
}

/// `classicTexturesWorn()`: Replace Game Artwork off, or no texture mod on and no loose pack (`loose` its count).
pub fn classic_textures_worn(replacement: bool, mods: &[TexMod], loose: usize) -> bool {
    !replacement || (!texture_mods(mods).iter().any(|m| m.enabled) && loose == 0)
}

/// `looseTexturesWorn()`.
pub fn loose_textures_worn(replacement: bool, loose: usize) -> bool {
    replacement && loose > 0
}

/// `classicBlocked()`: why Classic cannot be worn by a switch (a loose pack), or `None`. `packs` is
/// `optionPath('card:packs')`.
pub fn classic_blocked(replacement: bool, loose: usize, packs: &str) -> Option<String> {
    loose_textures_worn(replacement, loose).then(|| {
        format!("A loose texture pack (a folder of pictures) is attached. Remove it on the Replacement packs card ({packs}) to use Classic.")
    })
}

/// `customTextureNote()`.
pub fn custom_texture_note(replacement: bool, mods: &[TexMod], loose: usize, packs: &str) -> String {
    if loose_textures_worn(replacement, loose) && !texture_mods(mods).iter().any(|m| m.enabled) {
        format!("Custom: a loose texture pack (a folder of pictures) is attached. Remove it on the Replacement packs card ({packs}).")
    } else {
        format!("Custom: a mix of texture mods is switched on. The Replacement packs card ({packs}) lists them.")
    }
}

/// `keptAddons()`: the pref's strings (anything but an array is none).
pub fn kept_addons(pref: Option<&Value>) -> Vec<String> {
    pref.and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()
}

/// What a wear switches: Replace Game Artwork turned on (`asset_injection`), the keys switched on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WearPlan {
    /// The JS record's `assetInjection`.
    pub asset_injection: bool,
    /// The JS record's `enable`.
    pub enable: Vec<String>,
}

/// `wearVanillaEnhanced()`: the Base and the kept add-ons on, Replace Game Artwork with them.
pub fn wear_vanilla_enhanced(replacement: bool, mods: &[TexMod], pref: Option<&Value>) -> WearPlan {
    let keep: BTreeSet<String> = kept_addons(pref).into_iter().collect();
    let mut enable: Vec<String> = ve_base(mods).map(|b| b.key.clone()).into_iter().collect();
    enable.extend(ve_addons(mods).into_iter().filter(|m| keep.contains(&m.key)).map(|m| m.key.clone()));
    WearPlan { asset_injection: !replacement, enable }
}

/// `setVeAddon(key, on)`'s new pref (sorted); the caller switches the key.
pub fn set_ve_addon(pref: Option<&Value>, key: &str, on: bool) -> Vec<String> {
    let mut keep: BTreeSet<String> = kept_addons(pref).into_iter().collect();
    if on {
        keep.insert(key.into());
    } else {
        keep.remove(key);
    }
    keep.into_iter().collect()
}

/// `wearClassicTextures()`: the add-ons on to keep (the new pref, while Vanilla Enhanced is worn), and every texture
/// mod's key to switch off.
pub fn wear_classic_textures(replacement: bool, mods: &[TexMod]) -> (Option<Vec<String>>, Vec<String>) {
    let pref = ve_worn(replacement, mods).then(|| {
        let mut on: Vec<String> = ve_addons(mods).into_iter().filter(|m| m.enabled).map(|m| m.key.clone()).collect();
        on.sort();
        on
    });
    (pref, texture_mods(mods).into_iter().map(|m| m.key.clone()).collect())
}

// ---- vanillaEnhancedPack.js: the shipped packs

/// `VE_PACK_SOURCE`.
pub const VE_PACK_SOURCE: (&str, &str) =
    ("https://github.com/drcarademono/vanilla-enhanced", "c0c9041c101ba8b57feb93258dda7a37be1b9433");
/// The Vanilla Enhanced index's root under the served art.
pub const VE_PACK_ROOT: &str = "art/vanilla-enhanced";
/// `VE_PACK_MODS`: (key, dir).
// shortcut: private copy of vendor/vanilla-enhanced/vanilla-enhanced.index.json's Mods keys and dirs, dedupe at merge.
pub const VE_PACK_MODS: [(&str, &str); 3] = [
    ("dfmod/vanilla enhanced - base.dfmod", "base"),
    ("dfmod/vanilla enhanced - masked roads.dfmod", "masked-roads"),
    ("dfmod/vanilla enhanced - snowless swamps and jungles.dfmod", "snowless-swamps-and-jungles"),
];
/// `ON_BY_DEFAULT`: the dirs of the shipped mods on until the player chooses.
pub const ON_BY_DEFAULT: [&str; 1] = ["base"];
/// `ENVIRONMENT_PACK_MODS`: (key, dir, root), on by default.
// shortcut: private copy of the Sands of the Alik'r and Snowfall index.json Mods, dedupe at merge.
pub const ENVIRONMENT_PACK_MODS: [(&str, &str, &str); 2] =
    [("dfmod/sands of the alikr.dfmod", ".", "art/sands-of-the-alikr"), ("dfmod/snowfall.dfmod", ".", "art/snowfall")];

/// `SHIPPED`: every shipped mod's key and its default switch, in the door's order.
pub fn shipped_mods() -> Vec<(&'static str, bool)> {
    let ve = VE_PACK_MODS.iter().map(|(k, d)| (*k, ON_BY_DEFAULT.contains(d)));
    ve.chain(ENVIRONMENT_PACK_MODS.iter().map(|(k, _, _)| (*k, true))).collect()
}

/// `vePackClient`'s file of a texture: `<dir>/<name>.png`, a `.` dir the root itself.
pub fn ve_pack_file(dir: &str, name: &str) -> String {
    if dir == "." {
        format!("{name}.png")
    } else {
        format!("{dir}/{name}.png")
    }
}

fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `vePackUrl(path, root, packRoot)`: each segment URI-encoded under the pack's root, resolved against `root`.
// shortcut: resolves against the root's directory only (no `.`/`..` segments, no URL normalising), enough for the
// pack's own paths; use a URL parser if a caller hands anything else.
pub fn ve_pack_url(path: &str, root: &str, pack_root: &str) -> String {
    let base = root.split(['?', '#']).next().unwrap_or("");
    let dir = base.rfind('/').map_or(base, |i| &base[..=i]);
    let segs: Vec<String> = path.split('/').map(encode_uri_component).collect();
    format!("{dir}{pack_root}/{}", segs.join("/"))
}
