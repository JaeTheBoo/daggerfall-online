//! NPC body assembly, ported from src/formats/morrowind/mwNpc.js: the meshes a character wears, from ESM records.
//! Each body slot takes the race's skin part of the NPC's sex (male fallback), head and hair come off the NPC_.
use crate::esm::{body_type, is_first_person_id, Body, Esm, Npc, Race, MW_BODY_PARTS};
use serde::Serialize;
use std::collections::HashMap;

/// Attach bone(s) per slot for unskinned parts, retail bone names; paired limbs name both sides.
pub fn part_bones(slot: &str) -> &'static [&'static str] {
    match slot {
        "head" | "hair" => &["head"],
        "neck" => &["neck"],
        "chest" => &["chest"],
        "groin" => &["groin"],
        "tail" => &["tail"],
        "hand" => &["left hand", "right hand"],
        "wrist" => &["left wrist", "right wrist"],
        "forearm" => &["left forearm", "right forearm"],
        "upperarm" => &["left upper arm", "right upper arm"],
        "foot" => &["left foot", "right foot"],
        "ankle" => &["left ankle", "right ankle"],
        "knee" => &["left knee", "right knee"],
        "upperleg" => &["left upper leg", "right upper leg"],
        "clavicle" => &["left clavicle", "right clavicle"],
        _ => &[],
    }
}

/// The meshes\ prefix MODL paths are relative to.
pub const MESH_ROOT: &str = "meshes\\";

#[derive(Clone, Debug, Default)]
pub struct SkinPair<'a> {
    pub male: Option<&'a Body>,
    pub female: Option<&'a Body>,
}

/// race -> part index -> {male, female} skin bodies. Skips non-skin, unplayable and first-person records (the
/// reference's getBodyParts filter); vampire bodies are not filtered here.
/// Bodies are walked in file order, so of two bodies for one slot the later in the file wins, as in the JS.
pub fn index_skins(esm: &Esm) -> HashMap<String, HashMap<i32, SkinPair<'_>>> {
    let mut by_race: HashMap<String, HashMap<i32, SkinPair>> = HashMap::new();
    for b in esm.body_order.iter().map(|id| &esm.bodies[id]) {
        let id = b.id.as_deref().unwrap_or("");
        if b.kind != body_type::SKIN || !b.playable || b.part < 0 || is_first_person_id(id) {
            continue;
        }
        let slot = by_race.entry(b.race.clone().unwrap_or_default()).or_default().entry(b.part).or_default();
        if b.female {
            slot.female = Some(b);
        } else {
            slot.male = Some(b);
        }
    }
    by_race
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Part {
    pub slot: String,
    #[serde(rename = "bodyId")]
    pub body_id: String,
    pub model: String,
    #[serde(rename = "attachBones")]
    pub attach_bones: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct NpcAssembly {
    pub npc: Npc,
    pub race: Race,
    #[serde(rename = "animFile")]
    pub anim_file: String,
    pub parts: Vec<Part>,
    pub missing: Vec<String>,
}

/// One NPC's body-part list and skeleton file.
pub fn assemble_npc(esm: &Esm, npc_id: &str) -> Result<NpcAssembly, String> {
    let npc = esm.npcs.get(&npc_id.to_lowercase()).ok_or_else(|| format!("assembleNpc: no NPC_ \"{npc_id}\""))?;
    let race_id = npc.race.clone().unwrap_or_default();
    let race = esm.races.get(&race_id).ok_or_else(|| {
        format!("assembleNpc: NPC \"{}\" names unknown race \"{}\"", npc.id.as_deref().unwrap_or(""), race_id)
    })?;
    let index = index_skins(esm);
    let empty = HashMap::new();
    let skins = index.get(&race_id).unwrap_or(&empty);
    let mut parts = vec![];
    let mut missing = vec![];
    let push = |parts: &mut Vec<Part>, slot: &str, b: &Body| {
        parts.push(Part {
            slot: slot.into(),
            body_id: b.id.clone().unwrap_or_default(),
            model: format!("{MESH_ROOT}{}", b.model.as_deref().unwrap_or("null")),
            attach_bones: part_bones(slot).iter().map(|s| s.to_string()).collect(),
        });
    };
    for (slot, id) in [("head", &npc.head), ("hair", &npc.hair)] {
        match id.as_ref().filter(|s| !s.is_empty()).and_then(|i| esm.bodies.get(i)) {
            Some(b) => push(&mut parts, slot, b),
            None => missing.push(format!("{slot}: {}", id.as_deref().unwrap_or("(none named)"))),
        }
    }
    for (p, slot) in MW_BODY_PARTS.iter().enumerate() {
        if *slot == "head" || *slot == "hair" {
            continue;
        }
        let Some(pair) = skins.get(&(p as i32)) else {
            // Tails only exist on beast races.
            if *slot == "tail" && !race.beast {
                continue;
            }
            missing.push(format!("{slot}: no {race_id} skin"));
            continue;
        };
        let body = if npc.female { pair.female.or(pair.male) } else { pair.male.or(pair.female) };
        if let Some(b) = body {
            push(&mut parts, slot, b);
        }
    }
    // An NPC_ MODL overrides all; beast races walk on their own skeleton; a female non-beast on the female one.
    let anim_file = match &npc.model {
        Some(m) if !m.is_empty() => format!("{MESH_ROOT}{m}"),
        _ if race.beast => format!("{MESH_ROOT}base_animkna.nif"),
        _ if npc.female => format!("{MESH_ROOT}base_anim_female.nif"),
        _ => format!("{MESH_ROOT}base_anim.nif"),
    };
    Ok(NpcAssembly { npc: npc.clone(), race: race.clone(), anim_file, parts, missing })
}

/// A Daggerfall race name to the Morrowind race id: 'DarkElf' -> 'dark elf'.
pub fn mw_race_id(df_race: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in df_race.chars() {
        if prev_lower && c.is_ascii_uppercase() {
            out.push(' ');
        }
        prev_lower = c.is_ascii_lowercase();
        out.push(c);
    }
    out.to_lowercase()
}

/// The inverse spelling: 'dark elf' -> 'DarkElf'.
pub fn df_race_key_of(mw_race: &str) -> String {
    mw_race
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
        })
        .collect()
}
