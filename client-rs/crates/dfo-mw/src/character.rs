//! Character assembly, ported from src/formats/morrowind/mwCharacter.js: a base skeleton wearing parts, joined by
//! bone NAME. A part's skin is rebound onto the base skeleton's nodes; rigid parts get an attach bone.
use crate::affine::{Affine, AFFINE_IDENTITY};
use crate::mesh::{flatten_nif, Batch, EffectBundle, FlattenOpts};
use crate::nif::{Nif, Record, Ref};
use crate::skin::{Skeleton, GRAPH_ROOT};
use std::collections::HashMap;

/// A named node (case-insensitive exact), depth-first pre-order, first match: the node and its parents root first.
/// Geometry records are neither matched nor descended into; a non-root "Bounding Box" subtree is cut, as the
/// loader never builds it. Hidden and collision nodes are kept.
pub fn find_node_by_name(nif: &Nif, name: &str) -> Option<(Ref, Vec<Ref>)> {
    fn walk(nif: &Nif, r: Ref, parents: &[Ref], is_root: bool, want: &str) -> Option<(Ref, Vec<Ref>)> {
        let rec = nif.get(r)?;
        if rec.kind == "NiTriShape" || rec.kind == "NiTriStrips" {
            return None;
        }
        let lname = rec.name().to_lowercase();
        if !is_root && lname == "bounding box" {
            return None;
        }
        if lname == want {
            return Some((r, parents.to_vec()));
        }
        let mut chain = parents.to_vec();
        chain.push(r);
        rec.children().iter().filter(|&&c| c >= 0).find_map(|&c| walk(nif, c, &chain, false, want))
    }
    let want = name.to_lowercase();
    nif.roots.iter().filter(|&&r| r >= 0).find_map(|&r| walk(nif, r, &[], true, &want))
}

/// Rule 14: a "BoneOffset" node's own local translation is a rigid part's attach offset.
pub fn bone_offset_of(nif: &Nif) -> Option<[f32; 3]> {
    find_node_by_name(nif, "BoneOffset").map(|(r, _)| nif.get(r).unwrap().av().map_or([0.0; 3], |a| a.translation))
}

/// The affine of a record (identity rotation and unit scale when it has none), as mwCharacter's affineOf.
fn affine_of_record(rec: &Record) -> Affine {
    match rec.av() {
        Some(av) => crate::affine::affine_of(&av.rotation, av.translation.map(|v| v as f64), av.scale as f64),
        None => AFFINE_IDENTITY,
    }
}

/// The accumulated transform of a named node inside a mesh, root first; None when the mesh has no such node.
pub fn node_transform_of(nif: &Nif, name: &str) -> Option<Affine> {
    let (hit, parents) = find_node_by_name(nif, name)?;
    let mut m = AFFINE_IDENTITY;
    for r in parents.iter().chain([&hit]) {
        m = crate::skin::affine_mul_into(&m, &affine_of_record(nif.get(*r).unwrap()));
    }
    Some(m)
}

#[derive(Clone, Debug)]
pub struct BoundPart {
    /// Skinned batches with bones rebound by name onto the base skeleton, posed in graph space.
    pub skinned: Vec<Batch>,
    /// Rigid batches (part-root relative): placed by [`attachment_transform`] each frame.
    pub attached: Vec<Batch>,
    pub attach_ref: Option<Ref>,
    pub bone_offset: Option<[f32; 3]>,
    /// Bone names the skeleton lacks: their influences are skipped, the part still draws (rule 40).
    pub missing_bones: Vec<String>,
    /// The part's particle systems, whole, for the particle builder.
    pub effects: Vec<EffectBundle>,
}

#[derive(Clone, Debug, Default)]
pub struct BindOpts {
    /// Bone for rigid batches; default the skeleton's first root.
    pub attach_bone: Option<String>,
    pub under_node: Option<String>,
    pub exclude_node: Option<String>,
}

/// The skeleton's first root node, -1 when it has none.
pub fn first_root(sk: &Skeleton) -> Ref {
    sk.nodes.iter().find(|n| n.parent < 0).map_or(-1, |n| n.node)
}

/// Rebind one part's batches onto the base skeleton.
pub fn bind_part(sk: &Skeleton, part: &Nif, o: &BindOpts) -> Result<BoundPart, String> {
    let fo =
        FlattenOpts { include_hidden: false, under_node: o.under_node.clone(), exclude_node: o.exclude_node.clone() };
    let (batches, effects) = flatten_nif(part, &fo)?;
    let mut skinned = vec![];
    let mut attached = vec![];
    let mut missing: Vec<String> = vec![];
    for mut b in batches {
        let Some(skin) = b.skin.as_mut().filter(|_| b.skinned) else {
            attached.push(b);
            continue;
        };
        for bone in &mut skin.bones {
            bone.bone = sk.by_name.get(&bone.name).copied();
            if bone.bone.is_none() && !missing.contains(&bone.name) {
                missing.push(bone.name.clone());
            }
        }
        // A rebound part lives in graph space: the copied rig's root lookup always falls back to cancelling the
        // copied chain (riggeometry.cpp updateSkinToSkelMatrix).
        skin.skeleton_root = GRAPH_ROOT;
        skin.root_bone = GRAPH_ROOT;
        skinned.push(b);
    }
    let (mut attach_ref, mut bone_offset) = (None, None);
    if !attached.is_empty() {
        let name = o.attach_bone.as_deref().unwrap_or("").to_lowercase();
        attach_ref = Some(if name.is_empty() {
            first_root(sk)
        } else {
            *sk.by_name.get(&name).ok_or_else(|| {
                format!(
                    "bindPart: base skeleton has no bone \"{}\" to attach to",
                    o.attach_bone.as_deref().unwrap_or("")
                )
            })?
        });
        bone_offset = bone_offset_of(part);
    }
    Ok(BoundPart { skinned, attached, attach_ref, bone_offset, missing_bones: missing, effects })
}

/// A creature model's "Tri Bip" debug shapes, which the reference strips.
pub fn is_tri_bip(name: &str) -> bool {
    name.to_lowercase().starts_with("tri bip")
}

/// Where an attached part sits this frame: the attach bone's skeleton-space affine.
pub fn attachment_transform(mats: &HashMap<Ref, Affine>, attach_ref: Ref) -> Affine {
    mats.get(&attach_ref).copied().unwrap_or(AFFINE_IDENTITY)
}
