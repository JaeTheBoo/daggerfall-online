//! `src/player/classSkins.js`: which class sprite record and frame each on-foot table of the body reads, and a
//! record's own scale. The skin table (`vendor/class-skins/skins.json`) is data the host loads and hands in.

use crate::shared::{jsmath, to_i32};
use std::collections::HashMap;

/// `EOTB_FOOT_SET_COUNT`: the mod's own on-foot sets; a class skin is an index past them.
pub const EOTB_FOOT_SET_COUNT: f64 = 16.0;
/// `CLASS_BOW_BASE`.
pub const CLASS_BOW_BASE: f64 = 25.0;

/// One class skin of the manifest.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
pub struct ClassSkin {
    pub archive: f64,
    pub name: String,
    pub gender: Option<String>,
    pub bow: bool,
    #[serde(default)]
    pub scale: Option<HashMap<String, f64>>,
    pub frames: Vec<f64>,
}

/// `CLASS_TABLE_BASE`: the record group each table reads.
pub fn class_table_base(table: &str) -> Option<f64> {
    Some(match table {
        "Idle" | "IdleMelee" | "IdleRanged" | "IdleSpell" => 15.0,
        "Move" | "MoveMelee" | "MoveRanged" | "MoveSpell" => 0.0,
        "Death" => 10.0,
        "AttackMelee" => 5.0,
        "AttackRanged" | "AttackSpell" => 20.0,
        _ => return None,
    })
}

/// `classRecordScale(archive, record)`: the record's scale, 1 for none.
pub fn class_record_scale(skins: &[ClassSkin], archive: f64, record: f64) -> f64 {
    let key = crate::nav::bake::js_num_str(record);
    skins.iter().find(|s| s.archive == archive).and_then(|s| s.scale.as_ref()?.get(&key).copied()).unwrap_or(1.0)
}

/// `FOOT_SKIN_COUNT`.
pub fn foot_skin_count(skins: &[ClassSkin]) -> f64 {
    EOTB_FOOT_SET_COUNT + skins.len() as f64
}

/// `classSkinOf(onFoot)`: the class skin an on-foot index names, or None for one of the mod's sets.
pub fn class_skin_of(skins: &[ClassSkin], on_foot: f64) -> Option<&ClassSkin> {
    if on_foot.fract() != 0.0 || on_foot < EOTB_FOOT_SET_COUNT {
        return None;
    }
    let i = on_foot - EOTB_FOOT_SET_COUNT;
    if i >= skins.len() as f64 {
        return None;
    }
    skins.get(i as usize)
}

/// `classSkinLabel(skin)`: "Healer (female)", "Dark Acolyte".
pub fn class_skin_label(skin: &ClassSkin) -> String {
    match skin.gender.as_deref() {
        Some(g) if !g.is_empty() => format!("{} ({g})", skin.name),
        _ => skin.name.clone(),
    }
}

/// `classRecord(skin, table, offset)`: the record a table's orientation offset reads, or None for an unknown table.
pub fn class_record(skin: &ClassSkin, table: &str, offset: f64) -> Option<f64> {
    let base = if table == "AttackRanged" && skin.bow { Some(CLASS_BOW_BASE) } else { class_table_base(table) };
    base.map(|b| b + offset)
}

/// `classFrame(skin, record, frame, tableFrames)`: the record's own frames spread over the table's clock.
pub fn class_frame(skin: &ClassSkin, record: f64, frame: f64, table_frames: f64) -> f64 {
    let n = if record >= 0.0 && record.fract() == 0.0 { skin.frames.get(record as usize).copied() } else { None }
        .unwrap_or(1.0);
    let t = jsmath::max(1.0, to_i32(table_frames) as f64);
    let f = jsmath::min(jsmath::max(to_i32(frame) as f64, 0.0), t - 1.0);
    jsmath::floor((f * n) / t)
}
