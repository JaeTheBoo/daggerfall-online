//! Weapon sheathing (src/systems/weaponSheathing.js, src/systems/weaponSheathingAssets.js): which bone a sheathed weapon hangs
//! at, the `_sh` scabbard mesh that goes with it, the arrows in the quiver, and which part hides when the weapon is
//! out. The meshes are the vendored addon's (vendor/weapon-sheathing); binding them to the skeleton is dfo-mw's.

use dfo_mw::affine::Affine;
use dfo_mw::character::{find_node_by_name, node_transform_of};
use dfo_mw::fp_tables::{ammo_type_for, weapon_type as wt};
use dfo_mw::nif::parse_nif;
use std::path::{Path, PathBuf};

pub const SHEATH_WEAPON_NODE: &str = "Bip01 Weapon";
pub const SHEATH_AMMO_NODE: &str = "Bip01 Ammo";
pub const HOLSTER_SLOTS: [&str; 3] = ["holster", "sheath", "quiver"];

/// The bone a weapon type sheathes at. The one-handed axe uses the long blade's bone, as OpenMW does.
pub fn sheathing_bone(mw_type: i32) -> Option<&'static str> {
    Some(match mw_type {
        wt::SHORT_BLADE_ONE_HAND => "Bip01 ShortBladeOneHand",
        wt::LONG_BLADE_ONE_HAND | wt::AXE_ONE_HAND => "Bip01 LongBladeOneHand",
        wt::LONG_BLADE_TWO_HAND => "Bip01 LongBladeTwoClose",
        wt::BLUNT_ONE_HAND => "Bip01 BluntOneHand",
        wt::BLUNT_TWO_CLOSE => "Bip01 BluntTwoClose",
        wt::BLUNT_TWO_WIDE => "Bip01 BluntTwoWide",
        wt::SPEAR_TWO_WIDE => "Bip01 SpearTwoWide",
        wt::AXE_TWO_HAND => "Bip01 AxeTwoClose",
        wt::MARKSMAN_BOW => "Bip01 MarksmanBow",
        wt::MARKSMAN_CROSSBOW => "Bip01 MarksmanCrossbow",
        wt::MARKSMAN_THROWN => "Bip01 MarksmanThrown",
        _ => return None,
    })
}

/// `meshes/x/sword.nif` -> `meshes/x/sword_sh.nif`; a path with no extension gets `_sh` on its end.
pub fn sheathed_mesh_path(model: &str) -> String {
    let dot = model.rfind('.').map_or(-1, |i| i as i64);
    let slash = model.rfind('/').map_or(-1, |i| i as i64);
    if dot <= slash {
        return if model.is_empty() { String::new() } else { format!("{model}_sh") };
    }
    let d = dot as usize;
    format!("{}_sh{}", &model[..d], &model[d..])
}

/// A model's animations folder: `meshes/base_anim.nif` -> `animations/base_anim/`.
pub fn animations_dir_of(model: &str) -> String {
    let mut p = model.replace('\\', "/").to_lowercase();
    if let Some(rest) = p.strip_prefix("meshes/") {
        p = format!("animations/{rest}");
    }
    let dot = p.rfind('.').map_or(-1, |i| i as i64);
    let slash = p.rfind('/').map_or(-1, |i| i as i64);
    if dot > slash {
        p.truncate(dot as usize);
    }
    format!("{p}/")
}

/// The bone addon files for a skeleton: every `.nif` under the base model's animations folder, then the
/// skeleton's own, from each archive's name list, first seen kept.
pub fn bone_sources_for(base_model: &str, skeleton_path: &str, archives: &[Vec<String>]) -> Vec<String> {
    let mut dirs = vec![animations_dir_of(base_model)];
    let own = animations_dir_of(skeleton_path);
    if own != dirs[0] {
        dirs.push(own);
    }
    let mut out: Vec<String> = Vec::new();
    for dir in &dirs {
        for names in archives {
            for raw in names {
                let n = raw.replace('\\', "/").to_lowercase();
                if n.starts_with(dir.as_str()) && n.ends_with(".nif") && !out.contains(&n) {
                    out.push(n);
                }
            }
        }
    }
    out
}

/// Whether the weapon itself hangs sheathed. A thrown weapon shows only its scabbard.
pub fn holsters(mw_type: i32) -> bool {
    sheathing_bone(mw_type).is_some() && mw_type != wt::MARKSMAN_THROWN
}

pub fn holster_part_paths(weapon_model: &str) -> Vec<String> {
    if weapon_model.is_empty() {
        vec![]
    } else {
        vec![sheathed_mesh_path(&format!("meshes/{weapon_model}"))]
    }
}

/// One mesh to bind at the sheathing bone.
#[derive(Clone, Debug, PartialEq)]
pub struct HolsterPart {
    pub slot: &'static str,
    pub bone: &'static str,
    pub bytes: Vec<u8>,
    /// Bind the mesh without this node's subtree.
    pub exclude_node: Option<&'static str>,
    /// Bind only this node's subtree.
    pub under_node: Option<&'static str>,
    pub pre_transform: Option<Affine>,
    /// Inherit the attach offset of the part in this slot.
    pub inherit_offset_from: Option<&'static str>,
    /// The arrow's place in the quiver: (i, n).
    pub tag: Option<(usize, usize)>,
}

impl HolsterPart {
    fn new(slot: &'static str, bone: &'static str, bytes: Vec<u8>) -> Self {
        HolsterPart {
            slot,
            bone,
            bytes,
            exclude_node: None,
            under_node: None,
            pre_transform: None,
            inherit_offset_from: None,
            tag: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HolsterInfo {
    pub bone: &'static str,
    pub reason: Option<&'static str>,
    pub scabbard: Option<String>,
    pub weapon_node: bool,
    pub weapon_node_empty: bool,
    pub quiver: usize,
    pub thrown: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holster {
    pub parts: Vec<HolsterPart>,
    pub info: Option<HolsterInfo>,
    pub notes: Vec<String>,
}

pub struct HolsterIn<'a> {
    pub mw_type: Option<i32>,
    pub weapon_model: &'a str,
    pub weapon_bytes: Option<&'a [u8]>,
    /// The ammunition's mesh and weapon type.
    pub ammo: Option<(&'a [u8], i32)>,
    /// How many to show; a full quiver is `usize::MAX`.
    pub ammo_count: usize,
    /// A data path's bytes, from the vendored addon or the game's archives.
    pub find: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub has_bone: &'a dyn Fn(&str) -> bool,
}

/// The parts a sheathed weapon hangs as: the scabbard (less its weapon node), the weapon (the scabbard's own copy,
/// or the weapon mesh at the scabbard's weapon node), and the quiver's arrows. A weapon with no `_sh` mesh hangs bare.
pub fn resolve_holster_parts(h: &HolsterIn) -> Holster {
    let mut out = Holster::default();
    let (Some(mw_type), Some(weapon_bytes)) = (h.mw_type, h.weapon_bytes) else { return out };
    if mw_type == wt::NONE || h.weapon_model.is_empty() {
        return out;
    }
    let Some(bone) = sheathing_bone(mw_type) else { return out };
    let shown = holsters(mw_type);
    let info = |scabbard: Option<String>, weapon_node: bool| HolsterInfo {
        bone,
        reason: None,
        scabbard,
        weapon_node,
        weapon_node_empty: false,
        quiver: 0,
        thrown: !shown,
    };
    if !(h.has_bone)(bone) {
        out.notes.push(format!(
            "holster: this skeleton has no \"{bone}\" - no bone addon (animations/xbase_anim/xbase_anim_sh.nif) was found"
        ));
        out.info = Some(HolsterInfo { reason: Some("no sheathing bone"), ..info(None, false) });
        return out;
    }
    let sh_path = sheathed_mesh_path(&format!("meshes/{}", h.weapon_model));
    let bare = |out: &mut Holster| {
        if shown {
            out.parts.push(HolsterPart::new("holster", bone, weapon_bytes.to_vec()));
        }
    };
    let Some(sh_bytes) = (h.find)(&sh_path) else {
        bare(&mut out);
        out.info = Some(info(None, false));
        return out;
    };
    let nif = match parse_nif(&sh_bytes) {
        Ok(n) => n,
        Err(e) => {
            out.notes.push(format!("holster: {sh_path}: {e}"));
            bare(&mut out);
            out.info = Some(info(None, false));
            return out;
        }
    };
    let Some((weapon_node, _)) = find_node_by_name(&nif, SHEATH_WEAPON_NODE) else {
        out.parts.push(HolsterPart::new("sheath", bone, sh_bytes));
        out.info = Some(info(Some(sh_path), false));
        return out;
    };
    out.parts.push(HolsterPart {
        exclude_node: Some(SHEATH_WEAPON_NODE),
        ..HolsterPart::new("sheath", bone, sh_bytes.clone())
    });
    let kids = nif.get(weapon_node).map_or(0, |r| r.children().iter().filter(|&&c| c >= 0).count());
    if !shown {
    } else if kids > 0 {
        out.parts.push(HolsterPart {
            under_node: Some(SHEATH_WEAPON_NODE),
            ..HolsterPart::new("holster", bone, sh_bytes.clone())
        });
    } else {
        out.parts.push(HolsterPart {
            pre_transform: node_transform_of(&nif, SHEATH_WEAPON_NODE),
            inherit_offset_from: Some("sheath"),
            ..HolsterPart::new("holster", bone, weapon_bytes.to_vec())
        });
    }
    let mut quiver = 0;
    if let (Some((ammo_node, _)), Some((ammo_bytes, ammo_type))) = (find_node_by_name(&nif, SHEATH_AMMO_NODE), h.ammo) {
        let wanted = if mw_type == wt::MARKSMAN_THROWN { mw_type } else { ammo_type_for(mw_type) };
        if wanted != wt::NONE && ammo_type == wanted {
            let slots: Vec<i32> =
                nif.get(ammo_node).map_or(vec![], |r| r.children().iter().copied().filter(|&c| c >= 0).collect());
            let n = h.ammo_count.min(slots.len());
            for (i, &slot) in slots.iter().take(n).enumerate() {
                let own = nif.get(slot).map(|r| r.name()).unwrap_or("");
                let name = if own.is_empty() { format!("{SHEATH_AMMO_NODE} {i}") } else { own.to_string() };
                out.parts.push(HolsterPart {
                    pre_transform: node_transform_of(&nif, &name),
                    inherit_offset_from: Some("sheath"),
                    tag: Some((i, n)),
                    ..HolsterPart::new("quiver", bone, ammo_bytes.to_vec())
                });
                quiver += 1;
            }
        }
    }
    out.info = Some(HolsterInfo { weapon_node_empty: kids == 0, quiver, ..info(Some(sh_path), true) });
    out
}

/// Whether a part hides: the sheathed weapon while it is drawn, and the quiver's last arrow while one is nocked.
/// `None` for a slot that is not a holster's.
pub fn holster_hidden(slot: &str, weapon_shown: bool, arrow_shown: bool, tag: Option<(usize, usize)>) -> Option<bool> {
    match slot {
        "holster" => Some(weapon_shown),
        "sheath" => Some(false),
        "quiver" => Some(arrow_shown && tag.is_some_and(|(i, n)| i + 1 == n)),
        _ => None,
    }
}

/// A vendored file's data path: everything after `Data Files/`, lower case; else its file name.
pub fn vendored_data_path(file: &str) -> String {
    let p = file.replace('\\', "/").to_lowercase();
    match p.find("data files/") {
        Some(at) => p[at + "data files/".len()..].to_string(),
        None => p[p.rfind('/').map_or(0, |i| i + 1)..].to_string(),
    }
}

/// The vendored addon's `.nif` files by data path (the JS's URL table). `root` is the repo's root.
pub fn sheathing_files(root: &Path) -> Vec<(String, PathBuf)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "nif") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(&root.join("vendor/weapon-sheathing/Data Files"), &mut files);
    let mut out: Vec<(String, PathBuf)> =
        files.into_iter().map(|p| (vendored_data_path(&p.to_string_lossy()), p)).collect();
    out.sort();
    out
}
