//! The first-person arm and the body's parts, ported from src/formats/morrowind/mwFirstPerson.js: which BODY
//! records a race and sex wear (getBodyParts whole, the chargen face law, the werewolf's and the vampire's heads),
//! the arm assembly (bind once: rule 12's skinned and rigid paths, rule 13's mirror, rule 15's shape filter) and its
//! pose (poseSkeleton, the first-person neck's RotateController, then each piece placed in graph space).
use crate::affine::{mat33_mul, Affine, Mat3};
use crate::anim::Track;
use crate::character::{attachment_transform, bind_part, BindOpts, BoundEffect};
use crate::fp_records::{map_set, BodyPart};
use crate::fp_tables::{shape_matches_bone, FP_NECK_BONE};
use crate::jsmath::hypot3;
use crate::mesh::{Batch, Material};
use crate::nif::{parse_nif, Ref};
use crate::npc::part_bones;
use crate::place::{hang_affine, place_at_bone, place_normals_at_bone, Hang};
use crate::skin::{
    build_skeleton, inject_skeleton_nodes, pose_skeleton, skeleton_space_matrices, skin_batch, Pose, Skeleton,
    GRAPH_ROOT,
};
use crate::skintransfer::{fit_lift, lift_batch, source_skin, transfer_skin, SkinCtx};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

/// The four parts allowed to fall back to a third-person mesh in first person (rule 3).
pub const ARM_PARTS: [&str; 4] = ["hand", "wrist", "forearm", "upperarm"];

/// sBodyPartMap's slots (npcanimation.cpp:1187-1197): no head, no hair, no clavicle.
pub const SKIN_SWEEP_SLOTS: [&str; 12] =
    ["neck", "chest", "groin", "hand", "wrist", "forearm", "upperarm", "foot", "ankle", "knee", "upperleg", "tail"];

fn is_arm_slot(slot: &str) -> bool {
    ARM_PARTS.contains(&slot)
}

/// getBodyParts (npcanimation.cpp:1167-1297): one sweep in load order, slot to the chosen record, in the order the
/// slots were first filled.
pub fn resolve_body_parts(parts: &[BodyPart], race: &str, female: bool, first_person: bool) -> Vec<(String, BodyPart)> {
    let want = race.to_lowercase();
    let mut out: Vec<(String, BodyPart)> = vec![];
    let get = |out: &Vec<(String, BodyPart)>, slot: &str| out.iter().find(|(k, _)| k == slot).map(|e| e.1.clone());
    for p in parts {
        if !p.playable || !p.skin || p.race != want {
            continue;
        }
        let slot = p.slot.as_str();
        if !SKIN_SWEEP_SLOTS.contains(&slot) {
            continue;
        }
        let is_hand = is_arm_slot(slot);
        let same_gender = p.female == female;
        if first_person && is_hand && !p.first_person {
            let cur = get(&out, slot);
            match cur {
                None if same_gender || female => map_set(&mut out, slot.into(), p.clone()),
                Some(c) if same_gender && c.female != female => map_set(&mut out, slot.into(), p.clone()),
                _ => {}
            }
            continue;
        }
        if p.first_person != first_person {
            continue;
        }
        if female && !p.female {
            match get(&out, slot) {
                None => map_set(&mut out, slot.into(), p.clone()),
                Some(c) if is_hand && !c.first_person && p.first_person => map_set(&mut out, slot.into(), p.clone()),
                _ => {}
            }
            continue;
        }
        if female != p.female {
            continue;
        }
        map_set(&mut out, slot.into(), p.clone());
    }
    out
}

fn lookup<'a>(m: &'a [(String, BodyPart)], slot: &str) -> Option<&'a BodyPart> {
    m.iter().find(|(k, _)| k == slot).map(|e| &e.1)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ArmCounts {
    #[serde(rename = "firstPerson")]
    pub first_person: usize,
    #[serde(rename = "thirdPerson")]
    pub third_person: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ArmRow {
    pub slot: String,
    #[serde(rename = "firstPerson")]
    pub first_person: Option<BodyPart>,
    #[serde(rename = "thirdPersonFallback")]
    pub third_person_fallback: Option<BodyPart>,
    pub verdict: String,
    pub counts: ArmCounts,
}

/// For one race and sex, which first-person arm records exist and what each slot falls back to.
pub fn arm_report(parts: &[BodyPart], race: &str, female: bool) -> Vec<ArmRow> {
    let want = race.to_lowercase();
    let fp = resolve_body_parts(parts, race, female, true);
    let tp = resolve_body_parts(parts, race, female, false);
    ARM_PARTS
        .iter()
        .map(|slot| {
            let for_slot: Vec<&BodyPart> =
                parts.iter().filter(|p| p.race == want && p.slot == *slot && p.skin && p.playable).collect();
            let resolved = lookup(&fp, slot);
            let chosen_fp = resolved.filter(|r| r.first_person).cloned();
            let chosen_tp = match resolved {
                Some(r) if !r.first_person => Some(r.clone()),
                _ => lookup(&tp, slot).cloned(),
            };
            let verdict = if chosen_fp.is_some() {
                "first-person record found"
            } else if chosen_tp.is_some() {
                "no .1st record - falls back to the third-person mesh (allowed for arms)"
            } else {
                "NOTHING for this slot"
            };
            ArmRow {
                slot: slot.to_string(),
                first_person: chosen_fp,
                third_person_fallback: chosen_tp,
                verdict: verdict.into(),
                counts: ArmCounts {
                    first_person: for_slot.iter().filter(|p| p.first_person).count(),
                    third_person: for_slot.iter().filter(|p| !p.first_person).count(),
                },
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ArmMeshPath {
    pub slot: String,
    pub record: Option<String>,
    #[serde(rename = "firstPerson")]
    pub first_person: bool,
    pub path: Option<String>,
}

/// Where each arm slot's mesh lives: the chosen record's own MODL under meshes/.
pub fn arm_mesh_paths(rows: &[ArmRow]) -> Vec<ArmMeshPath> {
    rows.iter()
        .map(|row| {
            let rec = row.first_person.as_ref().or(row.third_person_fallback.as_ref());
            ArmMeshPath {
                slot: row.slot.clone(),
                record: rec.map(|r| r.id.clone()),
                first_person: row.first_person.is_some(),
                path: rec.filter(|r| !r.model.is_empty()).map(|r| format!("meshes/{}", r.model)),
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FacePools {
    pub heads: Vec<BodyPart>,
    pub hairs: Vec<BodyPart>,
}

fn own_record(race: &str, female: bool, slot: &str, id: &str) -> BodyPart {
    BodyPart {
        id: id.into(),
        model: format!("{id}.nif"),
        race: race.into(),
        part: if slot == "head" { 0 } else { 1 },
        female,
        playable: true,
        skin: true,
        vampire: false,
        body_kind: Some(0),
        slot: slot.into(),
        first_person: false,
    }
}

/// The port's own heads and hairs where it carries them (src/characters/ownModels/ownHeadModels.js OWN_HEADS).
pub fn own_face_pools(race: &str, female: bool) -> Option<FacePools> {
    if race.to_lowercase() != "breton" || female {
        return None;
    }
    let heads = ["breton_m_head_h04", "breton_m_head_h0411", "breton_m_head_h0423"];
    let hairs = ["breton_m_hair_01", "breton_m_hair_0111", "breton_m_hair_widow"];
    Some(FacePools {
        heads: heads.iter().map(|id| own_record("breton", false, "head", id)).collect(),
        hairs: hairs.iter().map(|id| own_record("breton", false, "hair", id)).collect(),
    })
}

/// The race and sex's head and hair pools, id-sorted (the matching sex, else the male); the port's own pools when
/// asked for and every one of their meshes is in the archives.
pub fn face_pools(
    parts: &[BodyPart],
    race: &str,
    female: bool,
    has: Option<&dyn Fn(&str) -> bool>,
    own: bool,
) -> FacePools {
    if let Some(o) = own.then(|| own_face_pools(race, female)).flatten() {
        if has.is_none_or(|h| o.heads.iter().chain(&o.hairs).all(|r| h(&format!("meshes/{}", r.model)))) {
            return o;
        }
    }
    let want = race.to_lowercase();
    let pool = |slot: &str| {
        let for_slot: Vec<&BodyPart> = parts
            .iter()
            .filter(|p| p.race == want && p.slot == slot && p.skin && p.playable && !p.first_person)
            .collect();
        let sexed: Vec<&BodyPart> = for_slot.iter().copied().filter(|p| p.female == female).collect();
        let mut v: Vec<BodyPart> = if sexed.is_empty() {
            for_slot.iter().copied().filter(|p| !p.female).cloned().collect()
        } else {
            sexed.into_iter().cloned().collect()
        };
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    };
    FacePools { heads: pool("head"), hairs: pool("hair") }
}

pub const WEREWOLF_HEAD_ID: &str = "werewolfhead";
pub const WEREWOLF_HAIR_ID: &str = "werewolfhair";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SlotRecord {
    pub slot: String,
    pub record: Option<BodyPart>,
}

/// The werewolf's head and hair, by id alone, the last record of each winning.
pub fn werewolf_head_rows(parts: &[BodyPart]) -> Vec<SlotRecord> {
    let find = |id: &str| parts.iter().rev().find(|p| p.id.to_lowercase() == id).cloned();
    vec![
        SlotRecord { slot: "head".into(), record: find(WEREWOLF_HEAD_ID) },
        SlotRecord { slot: "hair".into(), record: find(WEREWOLF_HAIR_ID) },
    ]
}

/// The curated face table's `{ head, hair }` for a race, sex and portrait (src/formats/mwFaceTable.json's shape).
pub fn curated_face<'a>(race: &str, female: bool, face_index: i64, table: Option<&'a Value>) -> Option<&'a Value> {
    let v = table?
        .get(race.to_lowercase())?
        .get(if female { "female" } else { "male" })?
        .get((face_index as i32).to_string())?;
    (!v.is_null()).then_some(v)
}

/// The pool's record of this id, compared without case.
pub fn pool_record<'a>(pool: &'a [BodyPart], id: &str) -> Option<&'a BodyPart> {
    let w = id.to_lowercase();
    if w.is_empty() {
        return None;
    }
    pool.iter().find(|p| p.id.to_lowercase() == w)
}

fn curated_id(c: Option<&Value>, slot: &str) -> String {
    c.and_then(|c| c.get(slot)).map_or(String::new(), |v| match v {
        Value::String(s) => s.clone(),
        Value::Null | Value::Bool(false) => String::new(),
        other => other.to_string(),
    })
}

/// Does the curated table answer both halves of this face among these pools?
pub fn curated_answers_face(
    pools: &FacePools,
    race: &str,
    female: bool,
    face_index: i64,
    table: Option<&Value>,
) -> bool {
    let c = curated_face(race, female, face_index, table);
    c.is_some()
        && pool_record(&pools.heads, &curated_id(c, "head")).is_some()
        && pool_record(&pools.hairs, &curated_id(c, "hair")).is_some()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AllCount {
    pub all: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BodyRow {
    pub slot: String,
    pub record: Option<BodyPart>,
    pub verdict: String,
    pub counts: AllCount,
}

/// playerBodyRows' options; `walk` an NPC's own head and hair steps, `face_match` the measured match's ids.
#[derive(Default)]
pub struct BodyRowsOpts<'a> {
    pub beast: bool,
    pub face_index: i64,
    pub face_table: Option<&'a Value>,
    pub face_match: Option<(Option<String>, Option<String>)>,
    pub vampire: bool,
    pub walk: Option<(Option<i64>, Option<i64>)>,
    pub has: Option<&'a dyn Fn(&str) -> bool>,
    pub own_heads: bool,
}

/// The third-person body, one row per slot: the sweep's picks, then the head and hair by the face law (an NPC's
/// walk, the curated table, the measured match, else the face index modulo the pool), then a vampire's head.
pub fn player_body_rows(parts: &[BodyPart], race: &str, female: bool, o: &BodyRowsOpts) -> Vec<BodyRow> {
    let want = race.to_lowercase();
    let resolved = resolve_body_parts(parts, race, female, false);
    let mut rows = vec![];
    for slot in SKIN_SWEEP_SLOTS {
        let all = parts
            .iter()
            .filter(|p| p.race == want && p.slot == slot && p.skin && p.playable && !p.first_person)
            .count();
        let chosen = lookup(&resolved, slot).cloned();
        if chosen.is_none() && slot == "tail" && !o.beast {
            continue;
        }
        let verdict = if chosen.is_some() { "third-person record found" } else { "NOTHING for this slot" };
        rows.push(BodyRow { slot: slot.into(), record: chosen, verdict: verdict.into(), counts: AllCount { all } });
    }
    let curated = curated_face(race, female, o.face_index, o.face_table);
    let pools = face_pools(parts, race, female, o.has, o.own_heads);
    for slot in ["head", "hair"] {
        let sorted = if slot == "head" { &pools.heads } else { &pools.hairs };
        let mut chosen: Option<BodyPart> = None;
        let mut how: Option<String> = None;
        let step = o.walk.as_ref().and_then(|w| if slot == "head" { w.0 } else { w.1 });
        let n = sorted.len() as i64;
        if n > 0 && step.is_some_and(|s| s >= 0) {
            chosen = Some(sorted[(step.unwrap() % n) as usize].clone());
            how = Some("walked for an NPC".into());
        } else if n > 0 {
            let want_id = if curated.is_some() { curated_id(curated, slot).to_lowercase() } else { String::new() };
            chosen = pool_record(sorted, &want_id).cloned();
            how = chosen.as_ref().map(|_| "curated".into());
            let matched = o.face_match.as_ref().and_then(|m| if slot == "head" { m.0.clone() } else { m.1.clone() });
            if chosen.is_none() {
                if let Some(m) = matched.filter(|m| !m.is_empty()) {
                    chosen = pool_record(sorted, &m).cloned();
                    how = chosen.as_ref().map(|_| "matched to the portrait".into());
                }
            }
            if chosen.is_none() {
                chosen = Some(sorted[(((o.face_index % n) + n) % n) as usize].clone());
                how = Some(if want_id.is_empty() {
                    "derived".into()
                } else {
                    format!("derived (curated \"{want_id}\" is not in these archives)")
                });
            }
        }
        let verdict = match (&chosen, &how) {
            (Some(_), Some(h)) => format!("third-person record found, {h}"),
            (Some(_), None) => "third-person record found".into(),
            _ => "NOTHING for this slot".into(),
        };
        rows.push(BodyRow { slot: slot.into(), record: chosen, verdict, counts: AllCount { all: sorted.len() } });
    }
    if let Some(vamp) = o.vampire.then(|| vampire_head_record(parts, race, female)).flatten() {
        if let Some(row) = rows.iter_mut().find(|r| r.slot == "head") {
            row.record = Some(vamp.clone());
            row.verdict = "third-person record found, a vampire's (getVampireHead)".into();
        }
    }
    rows
}

/// getVampireHead: the last vampire skin head of the race and sex (NotPlayable is no bar).
pub fn vampire_head_record<'a>(parts: &'a [BodyPart], race: &str, female: bool) -> Option<&'a BodyPart> {
    let want = race.to_lowercase();
    parts
        .iter()
        .rev()
        .find(|p| p.vampire && p.skin && p.slot == "head" && p.female == female && p.race == want && !p.first_person)
}

/// Axis-aligned bounds; a box over nothing holds the infinities (JSON null), as the JS one does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bounds {
    #[serde(rename = "minX")]
    pub min_x: f64,
    #[serde(rename = "minY")]
    pub min_y: f64,
    #[serde(rename = "minZ")]
    pub min_z: f64,
    #[serde(rename = "maxX")]
    pub max_x: f64,
    #[serde(rename = "maxY")]
    pub max_y: f64,
    #[serde(rename = "maxZ")]
    pub max_z: f64,
}

const EMPTY_BOUNDS: Bounds = Bounds {
    min_x: f64::INFINITY,
    min_y: f64::INFINITY,
    min_z: f64::INFINITY,
    max_x: f64::NEG_INFINITY,
    max_y: f64::NEG_INFINITY,
    max_z: f64::NEG_INFINITY,
};

fn grow(b: &mut Bounds, p: &[f32]) {
    for v in p.chunks_exact(3) {
        let (x, y, z) = (v[0] as f64, v[1] as f64, v[2] as f64);
        if x < b.min_x {
            b.min_x = x;
        }
        if x > b.max_x {
            b.max_x = x;
        }
        if y < b.min_y {
            b.min_y = y;
        }
        if y > b.max_y {
            b.max_y = y;
        }
        if z < b.min_z {
            b.min_z = z;
        }
        if z > b.max_z {
            b.max_z = z;
        }
    }
}

/// Bounds over every position list; None when nothing is finite.
pub fn mesh_bounds(shapes: &[&[f32]]) -> Option<Bounds> {
    let mut b = EMPTY_BOUNDS;
    for p in shapes {
        grow(&mut b, p);
    }
    b.min_x.is_finite().then_some(b)
}

/// meshBounds' fold piece by piece: each piece's own box written onto it, the union answered.
pub fn fold_piece_bounds(pieces: &mut [Piece]) -> Option<Bounds> {
    let mut u = EMPTY_BOUNDS;
    for p in pieces.iter_mut() {
        let mut b = EMPTY_BOUNDS;
        grow(&mut b, &p.positions);
        p.bbox = Some(b);
        u.min_x = if b.min_x < u.min_x { b.min_x } else { u.min_x };
        u.max_x = if b.max_x > u.max_x { b.max_x } else { u.max_x };
        u.min_y = if b.min_y < u.min_y { b.min_y } else { u.min_y };
        u.max_y = if b.max_y > u.max_y { b.max_y } else { u.max_y };
        u.min_z = if b.min_z < u.min_z { b.min_z } else { u.min_z };
        u.max_z = if b.max_z > u.max_z { b.max_z } else { u.max_z };
    }
    u.min_x.is_finite().then_some(u)
}

/// A part's pre-transform baked into its vertices (f32 out, f64 arithmetic).
pub fn apply_pre(positions: &[f32], pre: Option<&Affine>) -> Vec<f32> {
    let Some(pre) = pre else { return positions.to_vec() };
    let a = pre.a.map(|v| v as f64);
    let mut out = vec![0.0f32; positions.len()];
    for v in (0..positions.len() / 3).map(|i| i * 3) {
        let (x, y, z) = (positions[v] as f64, positions[v + 1] as f64, positions[v + 2] as f64);
        out[v] = (a[0] * x + a[1] * y + a[2] * z + pre.t[0]) as f32;
        out[v + 1] = (a[3] * x + a[4] * y + a[5] * z + pre.t[1]) as f32;
        out[v + 2] = (a[6] * x + a[7] * y + a[8] * z + pre.t[2]) as f32;
    }
    out
}

/// A part's pre-transform applied to its normals: turned and renormalised, never moved.
pub fn apply_pre_normals(normals: &[f32], pre: Option<&Affine>) -> Vec<f32> {
    let Some(pre) = pre else { return normals.to_vec() };
    let a = pre.a.map(|v| v as f64);
    let mut out = vec![0.0f32; normals.len()];
    for v in (0..normals.len() / 3).map(|i| i * 3) {
        let (x, y, z) = (normals[v] as f64, normals[v + 1] as f64, normals[v + 2] as f64);
        let nx = a[0] * x + a[1] * y + a[2] * z;
        let ny = a[3] * x + a[4] * y + a[5] * z;
        let nz = a[6] * x + a[7] * y + a[8] * z;
        let h = hypot3(nx, ny, nz);
        let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        out[v] = (nx / len) as f32;
        out[v + 1] = (ny / len) as f32;
        out[v + 2] = (nz / len) as f32;
    }
    out
}

fn transpose33(m: &Mat3) -> Mat3 {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}

/// The rotation of a rotation-times-uniform-scale 3x3: the scale divided out (f32), unchanged at unit scale.
pub fn rotation_of(m: &Mat3) -> Mat3 {
    let s = hypot3(m[0] as f64, m[3] as f64, m[6] as f64);
    if !(s > 1e-8) || (s - 1.0).abs() < 1e-6 {
        return *m;
    }
    m.map(|v| (v as f64 / s) as f32)
}

/// A turn about -X by `rad` (the neck controller's axis).
pub fn rot_neg_x(rad: f64) -> Mat3 {
    let (c, s) = (rad.cos() as f32, rad.sin() as f32);
    [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c]
}

/// RotateController's line in this port's convention: local' = local * W^T * rotate * W.
fn root_space_turn(local: &Mat3, w: &Mat3, rotate: &Mat3) -> Mat3 {
    mat33_mul(&mat33_mul(&mat33_mul(local, &transpose33(w)), rotate), w)
}

/// The first-person neck: the pitch (times rotateFactor) turned in the object root's frame on the animated neck,
/// and rule 32(a)'s sneak offset added through the neck's inverse world rotation. False when nothing applies.
pub fn apply_first_person_neck(
    skeleton: &Skeleton,
    pose: &mut Pose,
    root_ref: Ref,
    pitch: f64,
    aim: f64,
    offset: Option<[f64; 3]>,
) -> bool {
    let Some(&r) = skeleton.by_name.get(FP_NECK_BONE) else { return false };
    let sinking = offset.is_some_and(|o| o.iter().any(|v| *v != 0.0 && !v.is_nan()));
    let pitched = pitch != 0.0 && !pitch.is_nan();
    if !pitched && !sinking {
        return false;
    }
    let Some(world) = skeleton_space_matrices(skeleton, pose, root_ref).get(&r).copied() else { return false };
    let Some(local) = pose.get(&r).copied().or_else(|| skeleton.node(r).map(|n| n.rest)) else { return false };
    let w = rotation_of(&world.a);
    let rotate = rot_neg_x(pitch * crate::fp_tables::neck_rotate_factor(aim));
    let rotation = root_space_turn(&local.rotation, &w, &rotate);
    let mut translation = local.translation;
    if let (true, Some(o)) = (sinking, offset) {
        let inv = transpose33(&w).map(|v| v as f64);
        let t = local.translation;
        translation = [
            t[0] + inv[0] * o[0] + inv[1] * o[1] + inv[2] * o[2],
            t[1] + inv[3] * o[0] + inv[4] * o[1] + inv[5] * o[2],
            t[2] + inv[6] * o[0] + inv[7] * o[1] + inv[8] * o[2],
        ];
    }
    pose.insert(r, crate::skin::Local { rotation, translation, scale: local.scale });
    true
}

/// RotateController's rotation alone on node `r`: `rotate`, in the object root's space, laid on the node's world.
pub fn apply_rotate_controller(skeleton: &Skeleton, pose: &mut Pose, root_ref: Ref, r: Ref, rotate: &Mat3) -> bool {
    let Some(node) = skeleton.node(r) else { return false };
    let Some(world) = skeleton_space_matrices(skeleton, pose, root_ref).get(&r).copied() else { return false };
    let local = pose.get(&r).copied().unwrap_or(node.rest);
    let w = rotation_of(&world.a);
    pose.insert(
        r,
        crate::skin::Local {
            rotation: root_space_turn(&local.rotation, &w, rotate),
            translation: local.translation,
            scale: local.scale,
        },
    );
    true
}

fn invert33(m: &Mat3) -> Option<[f64; 9]> {
    let [a, b, c, d, e, f, g, h, i] = m.map(|v| v as f64);
    let big_a = e * i - f * h;
    let big_b = -(d * i - f * g);
    let big_c = d * h - e * g;
    let det = a * big_a + b * big_b + c * big_c;
    if !(det.abs() > 1e-12) {
        return None;
    }
    let k = 1.0 / det;
    Some([
        big_a * k,
        -(b * i - c * h) * k,
        (b * f - c * e) * k,
        big_b * k,
        (a * i - c * g) * k,
        -(a * f - c * d) * k,
        big_c * k,
        -(a * h - b * g) * k,
        (a * e - b * d) * k,
    ])
}

/// A rig-space offset from a bone's rest position, as the point fixed to that bone (a hang's `hook_local`).
pub fn hook_on_bone(skeleton: &Skeleton, bone_name: &str, offset: [f64; 3]) -> Option<[f64; 3]> {
    let r = *skeleton.by_name.get(&bone_name.to_lowercase())?;
    let pose = pose_skeleton(skeleton, &HashMap::new(), 0.0, None);
    let rest = *skeleton_space_matrices(skeleton, &pose, GRAPH_ROOT).get(&r)?;
    let inv = invert33(&rest.a)?;
    Some([
        inv[0] * offset[0] + inv[1] * offset[1] + inv[2] * offset[2],
        inv[3] * offset[0] + inv[4] * offset[1] + inv[5] * offset[2],
        inv[6] * offset[0] + inv[7] * offset[1] + inv[8] * offset[2],
    ])
}

/// Where a hanging part hangs from: the centred top of every rigid piece `of_part` picks, in placed coordinates.
/// Answers (anchor, height); a part with no vertices hangs from the origin.
pub fn hang_anchor(pieces: &[Piece], of_part: &dyn Fn(&Piece) -> bool) -> ([f64; 3], f64) {
    let mut b = EMPTY_BOUNDS;
    for p in pieces.iter().filter(|p| of_part(p)) {
        let Some(src) = &p.source else { continue };
        let o = p.bone_offset.map_or([0.0; 3], |o| o.map(|v| v as f64));
        for v in src.chunks_exact(3) {
            let x = (if p.mirrored { -v[0] } else { v[0] }) as f64 + o[0];
            let (y, z) = (v[1] as f64 + o[1], v[2] as f64 + o[2]);
            b.min_x = b.min_x.min(x);
            b.max_x = b.max_x.max(x);
            b.min_y = b.min_y.min(y);
            b.max_y = b.max_y.max(y);
            b.min_z = b.min_z.min(z);
            b.max_z = b.max_z.max(z);
        }
    }
    if b.max_z.is_finite() {
        ([(b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0, b.max_z], b.max_z - b.min_z)
    } else {
        ([0.0; 3], 0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PieceKind {
    #[serde(rename = "skinned")]
    Skinned,
    #[serde(rename = "rigid")]
    Rigid,
}

/// One drawable piece of an assembly: a skinned batch posed by the skeleton, or rigid vertices placed at a bone.
#[derive(Clone, Debug)]
pub struct Piece {
    pub slot: String,
    pub bone: Option<String>,
    pub kind: PieceKind,
    pub mirrored: bool,
    pub tag: Option<i64>,
    pub hang: Option<Hang>,
    /// The skinned piece's own batch.
    pub batch: Option<Batch>,
    /// The rigid piece's authored vertices, its pre-transform baked in.
    pub source: Option<Vec<f32>>,
    pub source_normals: Option<Vec<f32>>,
    pub attach_ref: Option<Ref>,
    pub bone_offset: Option<[f32; 3]>,
    pub uvs: Option<Vec<f32>>,
    pub colors: Option<Vec<f32>>,
    pub material: Option<Material>,
    pub shape: Option<String>,
    pub positions: Vec<f32>,
    pub indices: Vec<u16>,
    pub normals: Option<Vec<f32>>,
    pub bbox: Option<Bounds>,
}

/// A rigid part's particle system, placed as its rigid shapes are.
#[derive(Clone, Debug)]
pub struct EffectPiece {
    pub slot: String,
    pub bone: Option<String>,
    pub mirrored: bool,
    pub tag: Option<i64>,
    pub hang: Option<Hang>,
    pub attach_ref: Option<Ref>,
    pub bone_offset: Option<[f32; 3]>,
    pub pre: Option<Affine>,
    pub desc: BoundEffect,
}

/// A body part a garment is skinned from: its slot, bones (else the slot's) and mesh.
#[derive(Clone, Debug, Default)]
pub struct SkinSource {
    pub slot: String,
    pub bones: Option<Vec<String>>,
    pub bytes: Vec<u8>,
}

/// One part to bind. `bones` overrides the slot's table; `part_name` is the part's own identity (the hair
/// exception keys on it); `ammo`, `bare` and `inherit_offset_from` choose whose BoneOffset a rigid piece wears.
#[derive(Clone, Debug, Default)]
pub struct FpPart {
    pub slot: String,
    pub part_name: Option<String>,
    pub bones: Option<Vec<String>>,
    pub bytes: Vec<u8>,
    pub under_node: Option<String>,
    pub exclude_node: Option<String>,
    pub tag: Option<i64>,
    pub hang: Option<Hang>,
    pub pre_transform: Option<Affine>,
    pub ammo: bool,
    pub bare: bool,
    pub inherit_offset_from: Option<String>,
    pub skin_from: Option<Vec<SkinSource>>,
    pub fit_to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Injected {
    pub name: String,
    pub added: Vec<String>,
    pub skipped: Vec<String>,
}

/// A bound and posed arm (or body).
#[derive(Clone, Debug, Default)]
pub struct FpAssembly {
    pub ok: bool,
    pub pieces: Vec<Piece>,
    pub effects: Vec<EffectPiece>,
    pub notes: Vec<String>,
    pub skeleton: Skeleton,
    pub bounds: Option<Bounds>,
    pub injected: Vec<Injected>,
    pub error: Option<String>,
    pub pose: Option<Pose>,
    pub mats: Option<HashMap<Ref, Affine>>,
    pub time: f64,
    pub cpu_skinned: bool,
}

fn posed_normals(batch: &Batch) -> Option<Vec<f32>> {
    batch.normals.as_ref().filter(|n| n.len() == batch.positions.len()).map(|n| vec![0.0; n.len()])
}

fn trimmed(name: &str) -> &str {
    name.trim()
}

fn skinned_piece(slot: &str, bone: Option<String>, batch: Batch, colors: bool) -> Piece {
    Piece {
        slot: slot.into(),
        bone,
        kind: PieceKind::Skinned,
        mirrored: false,
        tag: None,
        hang: None,
        uvs: batch.uvs.clone(),
        colors: if colors { batch.colors.clone() } else { None },
        material: Some(batch.material.clone()),
        shape: None,
        positions: vec![0.0; batch.positions.len()],
        indices: batch.indices.clone(),
        normals: posed_normals(&batch),
        source: None,
        source_normals: None,
        attach_ref: None,
        bone_offset: None,
        bbox: None,
        batch: Some(batch),
    }
}

/// The part loop, callable on a live assembly (a weapon swap binds through the same paths).
pub fn bind_parts_into(asm: &mut FpAssembly, parts: &[FpPart]) {
    let mut weapon_bone_offset: Option<[f32; 3]> = None;
    let mut sheath_bone_offset: Option<[f32; 3]> = None;
    for part in parts {
        let bones: Vec<String> =
            part.bones.clone().unwrap_or_else(|| part_bones(&part.slot).iter().map(|s| s.to_string()).collect());
        if part.skin_from.is_some() {
            bind_skinned_from_body(asm, part, &bones);
            continue;
        }
        let nif = match parse_nif(&part.bytes) {
            Ok(n) => n,
            Err(e) => {
                asm.notes.push(format!("{}: {e}", part.slot));
                continue;
            }
        };
        let mut took_nameless = false;
        let pieces_before = asm.pieces.len();
        let mut shape_census: Option<Vec<String>> = None;
        let bone_list: Vec<Option<String>> =
            if bones.is_empty() { vec![None] } else { bones.iter().cloned().map(Some).collect() };
        for bone in bone_list {
            if let Some(b) = &bone {
                if !asm.skeleton.by_name.contains_key(&b.to_lowercase()) {
                    asm.notes.push(format!("{}: this skeleton has no bone \"{b}\"", part.slot));
                    continue;
                }
            }
            let opts = BindOpts {
                attach_bone: bone.clone(),
                under_node: part.under_node.clone(),
                exclude_node: part.exclude_node.clone(),
            };
            let bound = match bind_part(&asm.skeleton, &nif, &opts) {
                Ok(b) => b,
                Err(e) => {
                    asm.notes.push(format!("{} @ {}: {e}", part.slot, bone.as_deref().unwrap_or("null")));
                    continue;
                }
            };
            let bone_pieces_before = asm.pieces.len();
            if !bound.missing_bones.is_empty() {
                let names: Vec<String> = bound.missing_bones.iter().map(|b| format!("\"{b}\"")).collect();
                let say = format!(
                    "{}: this skeleton has no bone {} - those influences are skipped (rule 40)",
                    part.slot,
                    names.join(", ")
                );
                if !asm.notes.contains(&say) {
                    asm.notes.push(say);
                }
            }
            if shape_census.is_none() {
                shape_census = Some(
                    bound
                        .skinned
                        .iter()
                        .map(
                            |b| if trimmed(&b.name).is_empty() { "(nameless)".into() } else { trimmed(&b.name).into() },
                        )
                        .collect(),
                );
            }
            let geom_filter = if part.part_name.as_deref().unwrap_or(&part.slot) == "hair" {
                Some("hair".to_string())
            } else {
                bone.clone()
            };
            let mut nameless_here = false;
            for batch in &bound.skinned {
                let nameless = trimmed(&batch.name).is_empty();
                if nameless && took_nameless {
                    continue;
                }
                if let Some(f) = geom_filter.as_deref().filter(|f| !f.is_empty()) {
                    if !shape_matches_bone(&batch.name, f) {
                        continue;
                    }
                }
                asm.pieces.push(skinned_piece(&part.slot, bone.clone(), batch.clone(), true));
                if nameless {
                    nameless_here = true;
                }
            }
            took_nameless = took_nameless || nameless_here;
            if !bound.attached.is_empty() && !bound.skinned.is_empty() {
                let say = format!(
                    "{}: {} unskinned shape(s) in a RIG file are not attached (attach.cpp:42-46 seeds only skinned geometry)",
                    part.slot,
                    bound.attached.len()
                );
                if !asm.notes.contains(&say) {
                    asm.notes.push(say);
                }
            } else if !bound.attached.is_empty() {
                let node_name = bone
                    .as_ref()
                    .and_then(|b| asm.skeleton.by_name.get(&b.to_lowercase()))
                    .and_then(|r| asm.skeleton.node(*r))
                    .map_or_else(|| bone.clone().unwrap_or_default(), |n| n.name.clone());
                // rule 13 tests the resolved node's own name, case-sensitively
                let mirror = node_name.contains("Left");
                let bone_offset = if part.ammo {
                    part.pre_transform.as_ref().and(weapon_bone_offset)
                } else if part.bare {
                    if part.inherit_offset_from.as_deref() == Some("sheath") {
                        sheath_bone_offset
                    } else {
                        None
                    }
                } else {
                    bound.bone_offset
                };
                for batch in &bound.attached {
                    let normals = posed_normals(batch);
                    let source_normals = match (&normals, &batch.normals) {
                        (Some(_), Some(n)) => Some(apply_pre_normals(n, part.pre_transform.as_ref())),
                        _ => None,
                    };
                    asm.pieces.push(Piece {
                        slot: part.slot.clone(),
                        bone: bone.clone(),
                        kind: PieceKind::Rigid,
                        mirrored: mirror,
                        tag: part.tag,
                        hang: part.hang.clone(),
                        batch: None,
                        source: Some(apply_pre(&batch.positions, part.pre_transform.as_ref())),
                        source_normals,
                        attach_ref: bound.attach_ref,
                        bone_offset,
                        uvs: batch.uvs.clone(),
                        colors: batch.colors.clone(),
                        material: Some(batch.material.clone()),
                        shape: (!batch.name.is_empty()).then(|| batch.name.clone()),
                        positions: vec![0.0; batch.positions.len()],
                        indices: batch.indices.clone(),
                        normals,
                        bbox: None,
                    });
                }
                for desc in &bound.effects {
                    asm.effects.push(EffectPiece {
                        slot: part.slot.clone(),
                        bone: bone.clone(),
                        mirrored: mirror,
                        tag: part.tag,
                        hang: part.hang.clone(),
                        attach_ref: bound.attach_ref,
                        bone_offset: bound.bone_offset,
                        pre: part.pre_transform,
                        desc: desc.clone(),
                    });
                }
                if part.slot == "weapon" {
                    weapon_bone_offset = bound.bone_offset;
                }
                if part.slot == "sheath" {
                    sheath_bone_offset = bound.bone_offset;
                }
            }
            if asm.pieces.len() == bone_pieces_before {
                if let Some(b) = &bone {
                    let named: Vec<String> = bound
                        .skinned
                        .iter()
                        .map(|s| trimmed(&s.name))
                        .filter(|s| !s.is_empty())
                        .map(|s| format!("\"{s}\""))
                        .collect();
                    if !named.is_empty() {
                        asm.notes.push(format!(
                            "{} @ {b}: no shape matched - the mesh offers {} (rule 15's filter is a case-insensitive prefix, \"tri \" stripped first)",
                            part.slot,
                            named.join(", ")
                        ));
                    }
                }
            }
        }
        if asm.pieces.len() == pieces_before && shape_census.as_ref().is_some_and(|c| c.is_empty()) {
            asm.notes.push(format!("{}: nothing bound - the mesh has no geometry to bind", part.slot));
        }
    }
}

/// Number.prototype.toFixed(1): the nearest tenth, a tie going away from zero.
fn to_fixed1(x: f64) -> String {
    let a = x.abs();
    let scaled = a * 10.0;
    let n = if scaled.fract() == 0.5 { scaled.floor() + 1.0 } else { scaled.round() };
    let body = format!("{}.{}", (n / 10.0).floor() as i64, (n % 10.0) as i64);
    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

/// A garment skinned from the body under it: each source part bound as the body binds it, the garment first moved
/// onto the part it hides (`fit_to`), then every vertex given the skin of the body vertex under it.
fn bind_skinned_from_body(asm: &mut FpAssembly, part: &FpPart, bones: &[String]) {
    let nif = match parse_nif(&part.bytes) {
        Ok(n) => n,
        Err(e) => {
            asm.notes.push(format!("{}: {e}", part.slot));
            return;
        }
    };
    let sk = &asm.skeleton;
    let mut sources: Vec<Batch> = vec![];
    let mut slot_of: Vec<String> = vec![];
    let skin_from = part.skin_from.as_deref().unwrap_or(&[]);
    for src in skin_from {
        let src_nif = match parse_nif(&src.bytes) {
            Ok(n) => n,
            Err(e) => {
                asm.notes.push(format!("{}: body {}: {e}", part.slot, src.slot));
                continue;
            }
        };
        let mut took_nameless = false;
        let src_bones: Vec<String> =
            src.bones.clone().unwrap_or_else(|| part_bones(&src.slot).iter().map(|s| s.to_string()).collect());
        for bone in src_bones {
            let lb = bone.to_lowercase();
            let Some(&r) = sk.by_name.get(&lb) else { continue };
            let Ok(bound) =
                bind_part(sk, &src_nif, &BindOpts { attach_bone: Some(bone.clone()), ..Default::default() })
            else {
                continue;
            };
            for b in &bound.skinned {
                let nameless = trimmed(&b.name).is_empty();
                if if nameless { took_nameless } else { !shape_matches_bone(&b.name, &bone) } {
                    continue;
                }
                if nameless {
                    took_nameless = true;
                }
                sources.push(b.clone());
                slot_of.push(src.slot.clone());
            }
            if !bound.skinned.is_empty() {
                continue;
            }
            let mirrored = sk.node(r).is_some_and(|n| n.name.contains("Left"));
            for b in &bound.attached {
                sources.push(source_skin(b, bound.attach_ref, mirrored, bound.bone_offset));
                slot_of.push(src.slot.clone());
            }
        }
    }
    if sources.is_empty() {
        let named: Vec<&str> = skin_from.iter().map(|x| x.slot.as_str()).collect();
        let list = if named.is_empty() { "none named".to_string() } else { named.join(", ") };
        asm.notes.push(format!("{}: no body part to skin it from ({list}) - not drawn", part.slot));
        return;
    }
    let first_bone = bones.first().filter(|b| !b.is_empty()).cloned();
    let garment = match bind_part(sk, &nif, &BindOpts { attach_bone: first_bone.clone(), ..Default::default() }) {
        Ok(g) => g,
        Err(e) => {
            asm.notes.push(format!("{}: {e}", part.slot));
            return;
        }
    };
    let pose = pose_skeleton(sk, &HashMap::new(), 0.0, None);
    let mats = skeleton_space_matrices(sk, &pose, GRAPH_ROOT);
    let ctx = SkinCtx { skeleton: sk, pose: &pose, mats: &mats };
    let mut worn: Vec<Batch> = garment.attached.iter().chain(&garment.skinned).cloned().collect();
    let mut notes = vec![];
    if let Some(fit_to) = &part.fit_to {
        let anchors: Vec<Batch> =
            sources.iter().zip(&slot_of).filter(|(_, s)| *s == fit_to).map(|(b, _)| b.clone()).collect();
        match fit_lift(&worn, &anchors, &ctx) {
            Some((lift, top, anchor_top)) => {
                worn = worn.iter().map(|g| lift_batch(g, lift)).collect();
                notes.push(format!(
                    "{}: fitted to the {fit_to} - moved {} {} (its top from {} to the {fit_to}'s top at {})",
                    part.slot,
                    if lift >= 0.0 { "up" } else { "down" },
                    to_fixed1(lift.abs()),
                    to_fixed1(top),
                    to_fixed1(anchor_top)
                ));
            }
            None => notes.push(format!("{}: no {fit_to} to fit it to - drawn at its baked height", part.slot)),
        }
    }
    let mut pieces = vec![];
    for g in &worn {
        for batch in transfer_skin(g, &sources, &ctx) {
            pieces.push(skinned_piece(&part.slot, bones.first().cloned(), batch, false));
        }
    }
    asm.notes.extend(notes);
    asm.pieces.extend(pieces);
}

/// Bind every part onto the skeleton (after the bone addons join it), then pose at rest.
pub fn assemble_first_person_arm(
    skeleton_bytes: &[u8],
    parts: &[FpPart],
    bone_sources: &[(String, Vec<u8>)],
) -> Result<FpAssembly, String> {
    let skeleton = build_skeleton(&parse_nif(skeleton_bytes)?);
    let mut asm = FpAssembly { skeleton, cpu_skinned: true, ..Default::default() };
    for (name, bytes) in bone_sources {
        match parse_nif(bytes) {
            Ok(addon) => {
                let (added, skipped) = inject_skeleton_nodes(&mut asm.skeleton, &addon);
                asm.injected.push(Injected { name: name.clone(), added, skipped });
            }
            Err(e) => asm.notes.push(format!("bones: {name}: {e}")),
        }
    }
    bind_parts_into(&mut asm, parts);
    asm.ok = !asm.pieces.is_empty();
    if asm.ok {
        pose_assembly(&mut asm, &PoseOpts::default());
    } else {
        asm.error = Some("nothing bound - see the notes for why".into());
    }
    Ok(asm)
}

/// What a pose reads: the clip's tracks at a time, the accum root, the neck's pitch, aim and sneak offset; `skin`
/// false poses the skeleton only (the GPU skins the pieces).
pub struct PoseOpts<'a> {
    pub tracks: Option<&'a HashMap<String, Track>>,
    pub time: f64,
    pub accum_root: Option<Ref>,
    pub neck_pitch: f64,
    pub neck_aim: f64,
    pub neck_offset: Option<[f64; 3]>,
    pub skin: bool,
}
impl Default for PoseOpts<'_> {
    fn default() -> Self {
        PoseOpts {
            tracks: None,
            time: 0.0,
            accum_root: None,
            neck_pitch: 0.0,
            neck_aim: 0.0,
            neck_offset: None,
            skin: true,
        }
    }
}

/// Pose the assembly: one poseSkeleton, the neck, the graph-space matrices, then every piece (skinned by
/// skinBatch, rigid placed at its bone or hung from it) and the bounds.
pub fn pose_assembly(asm: &mut FpAssembly, o: &PoseOpts) {
    let empty = HashMap::new();
    let mut pose = pose_skeleton(&asm.skeleton, o.tracks.unwrap_or(&empty), o.time, o.accum_root);
    apply_first_person_neck(&asm.skeleton, &mut pose, GRAPH_ROOT, o.neck_pitch, o.neck_aim, o.neck_offset);
    let mats = skeleton_space_matrices(&asm.skeleton, &pose, GRAPH_ROOT);
    asm.cpu_skinned = o.skin;
    if o.skin {
        for p in &mut asm.pieces {
            match p.kind {
                PieceKind::Skinned => {
                    let (pos, nrm) = skin_batch(p.batch.as_ref().unwrap(), &asm.skeleton, &pose, &mats);
                    p.positions = pos;
                    if let (Some(out), Some(n)) = (p.normals.as_mut(), nrm) {
                        *out = n;
                    }
                }
                PieceKind::Rigid => {
                    let at = attachment_transform(&mats, p.attach_ref.unwrap_or(-1));
                    let placed = p.hang.as_ref().map_or(at, |h| hang_affine(&at, h));
                    p.positions = place_at_bone(p.source.as_deref().unwrap_or(&[]), &placed, p.mirrored, p.bone_offset);
                    if let (Some(out), Some(src)) = (p.normals.as_mut(), p.source_normals.as_ref()) {
                        *out = place_normals_at_bone(src, &placed, p.mirrored);
                    }
                }
            }
        }
        asm.bounds = if asm.pieces.is_empty() { None } else { fold_piece_bounds(&mut asm.pieces) };
    }
    asm.pose = Some(pose);
    asm.mats = Some(mats);
    asm.time = o.time;
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PieceRow {
    pub key: String,
    pub slot: String,
    pub bone: Option<String>,
    pub kind: PieceKind,
    pub mirrored: bool,
    #[serde(rename = "boneOffset")]
    pub bone_offset: Option<[f32; 3]>,
    pub vertices: usize,
    pub triangles: usize,
    pub bounds: Option<Bounds>,
}

/// One row per piece, keyed by slot and bone, with the piece's own bounds.
pub fn arm_piece_rows(pieces: &[Piece]) -> Vec<PieceRow> {
    pieces
        .iter()
        .map(|p| PieceRow {
            key: format!("{} @ {}", p.slot, p.bone.as_deref().unwrap_or("(no bone)")),
            slot: p.slot.clone(),
            bone: p.bone.clone(),
            kind: p.kind,
            mirrored: p.mirrored,
            bone_offset: p.bone_offset,
            vertices: p.positions.len() / 3,
            triangles: p.indices.len() / 3,
            bounds: mesh_bounds(&[&p.positions]),
        })
        .collect()
}
