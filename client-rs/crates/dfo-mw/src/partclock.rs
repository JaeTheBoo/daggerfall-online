//! A part that moves on its own clock, ported from src/formats/morrowind/mwPartClock.js: a Morrowind bow carries its
//! limbs' morph and its ArrowBone's keyframes baked into its mesh, timed on the weapon group's playhead. `part_clock_of`
//! reads what moves once per parsed file; `pose_part_batch` and `node_affine_at` answer a time. Display data only.
use crate::affine::{mat33_apply, mat33_mul, Affine, World, IDENTITY3, WORLD_IDENTITY};
use crate::anim::{sample_track, track_from_controller, Track};
use crate::character::find_node_by_name;
use crate::keys::sample_key_group;
use crate::mesh::{Batch, GEOMETRY_TYPES};
use crate::nif::{Body, GeometryData, KeyGroup, Nif, Ref};
use crate::particles::{controller_time, Timing};
use crate::skin::quat_to_mat33;
use crate::vfx::active_controllers;
use std::collections::BTreeMap;

/// NiNode's AutoPlay bit: an animation node's controllers run on frame time.
pub const ANIM_FLAG_AUTOPLAY: u16 = 0x20;

/// A keyframed record's track and its controller's clock.
#[derive(Clone, Debug, PartialEq)]
pub struct ClockTrack {
    pub track: Track,
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphTarget {
    pub vectors: Vec<f32>,
    pub keys: KeyGroup,
}

/// An unskinned shape's morph: its base, the weighted targets and the morpher's clock.
#[derive(Clone, Debug, PartialEq)]
pub struct ClockMorph {
    pub base: Vec<f32>,
    pub targets: Vec<MorphTarget>,
    pub timing: Timing,
}

/// What moves in a part, by record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartClock {
    pub tracks: BTreeMap<Ref, ClockTrack>,
    pub morphs: BTreeMap<Ref, ClockMorph>,
    pub animated: bool,
}

fn timing_of(nif: &Nif, c: Ref) -> Option<Timing> {
    nif.get(c).and_then(|r| r.controller()).map(Timing::of)
}

/// The geometry a shape's data record carries, of any geometry kind.
pub fn geometry_of(nif: &Nif, data: Ref) -> Option<&GeometryData> {
    match &nif.get(data)?.body {
        Body::TriShapeData(d) => Some(&d.geom),
        Body::TriStripsData(d) => Some(&d.geom),
        Body::LinesData(d) => Some(&d.geom),
        Body::ParticlesData(d) => Some(&d.geom),
        _ => None,
    }
}

/// Every node or shape's first active keyframe controller with data, and every unskinned shape's first active
/// morpher whose base matches its vertex count and that has more than the base.
pub fn part_clock_of(nif: &Nif) -> PartClock {
    let mut pc = PartClock::default();
    for (i, rec) in nif.records.iter().enumerate() {
        let r = i as Ref;
        if !rec.net().is_some_and(|n| n.controller >= 0) {
            continue;
        }
        for c in active_controllers(nif, Some(rec)) {
            let Some(crec) = nif.get(c) else { continue };
            match &crec.body {
                Body::DataController(_) if crec.kind == "NiKeyframeController" && !pc.tracks.contains_key(&r) => {
                    if let (Some(track), Some(timing)) = (track_from_controller(nif, c), timing_of(nif, c)) {
                        pc.tracks.insert(r, ClockTrack { track, timing });
                    }
                }
                Body::GeomMorpher(m) if !pc.morphs.contains_key(&r) && GEOMETRY_TYPES.contains(&rec.kind.as_str()) => {
                    let Body::Shape(shape) = &rec.body else { continue };
                    if shape.skin >= 0 {
                        continue;
                    }
                    let Some(Body::MorphData(md)) = nif.get(m.data).map(|d| &d.body) else { continue };
                    let n = geometry_of(nif, shape.data).and_then(|g| g.vertices.as_ref()).map(Vec::len);
                    if md.morphs.len() > 1 && n == Some(md.morphs[0].vectors.len()) {
                        pc.morphs.insert(
                            r,
                            ClockMorph {
                                base: md.morphs[0].vectors.clone(),
                                targets: md.morphs[1..]
                                    .iter()
                                    .map(|m| MorphTarget { vectors: m.vectors.clone(), keys: m.keys.clone() })
                                    .collect(),
                                timing: Timing::of(&m.ctl),
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }
    pc.animated = !pc.tracks.is_empty() || !pc.morphs.is_empty();
    pc
}

/// A record's local transform at `value`: its track over its rest.
fn local_at(nif: &Nif, pc: &PartClock, r: Ref, value: f64) -> World {
    let x = nif.get(r).and_then(|rec| rec.xform());
    let rest = World {
        rotation: x.map_or(IDENTITY3, |x| x.rotation),
        translation: x.map_or([0.0; 3], |x| x.translation.map(|v| v as f64)),
        scale: x.map_or(1.0, |x| x.scale as f64),
    };
    let Some(t) = pc.tracks.get(&r) else { return rest };
    let s = sample_track(&t.track, controller_time(&t.timing, value));
    World {
        rotation: s.rotation.map_or(rest.rotation, quat_to_mat33),
        translation: s.translation.unwrap_or(rest.translation),
        scale: s.scale.unwrap_or(rest.scale),
    }
}

/// composeTransform with a local of f64 translation and scale.
fn compose(p: &World, l: &World) -> World {
    let t =
        mat33_apply(&p.rotation, l.translation[0] * p.scale, l.translation[1] * p.scale, l.translation[2] * p.scale);
    World {
        rotation: mat33_mul(&p.rotation, &l.rotation),
        translation: [p.translation[0] + t[0], p.translation[1] + t[1], p.translation[2] + t[2]],
        scale: p.scale * l.scale,
    }
}

/// The transform a chain of records (file root first) composes at `value`.
pub fn chain_at(nif: &Nif, pc: &PartClock, chain: &[Ref], value: f64) -> World {
    chain.iter().fold(WORLD_IDENTITY, |w, &r| compose(&w, &local_at(nif, pc, r, value)))
}

/// The shape's vertices at `value`, morphed; None for a shape no morpher moves.
pub fn morphed_at(pc: &PartClock, shape: Ref, value: f64) -> Option<Vec<f32>> {
    let m = pc.morphs.get(&shape)?;
    let t = controller_time(&m.timing, value);
    let mut out = m.base.clone();
    for target in &m.targets {
        let w =
            if target.keys.keys.is_empty() { 0.0 } else { sample_key_group(&target.keys, 1, t).map_or(0.0, |v| v[0]) };
        if w == 0.0 || w.is_nan() {
            continue;
        }
        for (o, v) in out.iter_mut().zip(&target.vectors) {
            *o = (*o as f64 + *v as f64 * w) as f32;
        }
    }
    Some(out)
}

/// The clock a batch's controllers read: the part's own, or frame time under an AutoPlay node.
pub fn clock_for(anim_flags: u16, value: f64, frame_time: f64) -> f64 {
    if anim_flags & ANIM_FLAG_AUTOPLAY != 0 {
        frame_time
    } else {
        value
    }
}

/// Does anything move this batch: a morph on its shape, or a track anywhere on its chain?
pub fn batch_moves(pc: &PartClock, batch: &Batch) -> bool {
    pc.animated && (pc.morphs.contains_key(&batch.shape) || batch.chain.iter().any(|r| pc.tracks.contains_key(r)))
}

/// A rigid batch posed at `value`: its vertices (morphed) through its chain at that time into `out`, and its normals
/// turned into `out_normals`. False, and nothing written, when nothing moves it.
pub fn pose_part_batch(
    nif: &Nif,
    pc: &PartClock,
    batch: &Batch,
    value: f64,
    out: &mut [f32],
    out_normals: Option<&mut [f32]>,
    frame_time: f64,
) -> bool {
    if !batch_moves(pc, batch) {
        return false;
    }
    let t = clock_for(batch.anim_flags, value, frame_time);
    let w = chain_at(nif, pc, &batch.chain, t);
    let geom = nif.get(batch.shape).and_then(|r| match &r.body {
        Body::Shape(s) => geometry_of(nif, s.data),
        _ => None,
    });
    let morphed = morphed_at(pc, batch.shape, t);
    let empty = vec![];
    let verts = morphed.as_ref().or(geom.and_then(|g| g.vertices.as_ref())).unwrap_or(&empty);
    let mut i = 0;
    while i + 2 < verts.len() && i + 2 < out.len() {
        let s = w.scale;
        let p = mat33_apply(&w.rotation, verts[i] as f64 * s, verts[i + 1] as f64 * s, verts[i + 2] as f64 * s);
        for k in 0..3 {
            out[i + k] = (p[k] + w.translation[k]) as f32;
        }
        i += 3;
    }
    if let (Some(on), Some(n)) = (out_normals, geom.and_then(|g| g.normals.as_ref())) {
        let mut i = 0;
        while i + 2 < n.len() && i + 2 < on.len() {
            let p = mat33_apply(&w.rotation, n[i] as f64, n[i + 1] as f64, n[i + 2] as f64);
            for k in 0..3 {
                on[i + k] = p[k] as f32;
            }
            i += 3;
        }
    }
    true
}

/// The records from the file root down to the named node (case-insensitive, pre-order).
fn chain_to(nif: &Nif, name: &str) -> Option<Vec<Ref>> {
    find_node_by_name(nif, &name.to_lowercase()).map(|(r, mut parents)| {
        parents.push(r);
        parents
    })
}

/// The time the named node's chain is read at (the part's clock, or frame time under an AutoPlay node), or None
/// when nothing on its chain moves.
pub fn node_clock_at(nif: &Nif, pc: &PartClock, name: &str, value: f64, frame_time: f64) -> Option<f64> {
    if !pc.animated {
        return None;
    }
    let chain = chain_to(nif, name)?;
    if !chain.iter().any(|r| pc.tracks.contains_key(r)) {
        return None;
    }
    // the nearest animation node above carries its flags down, as the flattener does
    let mut flags = 0;
    for r in &chain {
        if let Some(rec) = nif.get(*r).filter(|x| x.kind == "NiBSAnimationNode" || x.kind == "NiBSParticleNode") {
            flags = rec.av().map_or(0, |a| a.flags);
        }
    }
    Some(clock_for(flags, value, frame_time))
}

/// The affine from the file root to the named node at `value`, or None when the file has no such node or nothing
/// on its chain moves.
pub fn node_affine_at(nif: &Nif, pc: &PartClock, name: &str, value: f64, frame_time: f64) -> Option<Affine> {
    let t = node_clock_at(nif, pc, name, value, frame_time)?;
    let w = chain_at(nif, pc, &chain_to(nif, name)?, t);
    Some(Affine { a: w.rotation.map(|v| (v as f64 * w.scale) as f32), t: w.translation })
}
