//! The owner's chest (`src/world/chestModel.js`, its bake `src/assets/chest/chest.json`): a base, a lid, a hinge and a
//! latch, shut or open, scaled into a classic chest's box and worn in Daggerfall's own pictures. It stands for ARCH3D's
//! three chests and the Aurum coffer, shut and open.

use super::meshkit::{Model, Sub, Tex};
use crate::GLOBAL_SCALE;
use serde_json::Value;
use std::sync::OnceLock;

/// ARCH3D's chests: every one stands as this model.
pub const CHEST_MODELS: [u32; 3] = [41811, 41812, 41813];
/// The Aurum coffer's own model ids.
pub const AURUM_COFFER_SHUT: u32 = 864320;
pub const AURUM_COFFER_OPEN: u32 = 864321;

/// A box, metres in dfMeshToModel's frame: [min, max].
pub type ChestBox = [[f64; 3]; 2];

/// Which picture each part wears; a hinge or a latch without its own is iron or brass.
#[derive(Clone, Copy)]
pub struct ChestLook {
    pub body: Tex,
    pub lid: Tex,
    pub hinge: Option<Tex>,
    pub latch: Option<Tex>,
}

const IRON: Tex = [0, 90];
const BRASS: Tex = [0, 18];
/// Daggerfall's density: 40 texels a metre; the wood's records are 32 by 64, the grain along the 64.
const TEXELS_M: f64 = 40.0;
const WOOD_PX: [f64; 2] = [32.0, 64.0];

const fn wood(body: u32, lid: u32) -> ChestLook {
    ChestLook { body: [67, body], lid: [67, lid], hinge: None, latch: None }
}

/// A classic chest's box (measured off ARCH3D.BSA) and its wood.
fn classic(id: u32) -> Option<(ChestBox, ChestLook)> {
    Some(match id {
        41811 => ([[-0.325, -0.282, -0.325], [0.325, 0.243, 0.325]], wood(0, 0)),
        41812 => ([[-0.325, -0.32, -0.333], [0.325, 0.205, 0.342]], wood(0, 1)),
        41813 => ([[-0.308, -0.26, -0.309], [0.308, 0.232, 0.306]], wood(0, 3)),
        _ => return None,
    })
}

/// The Aurum coffer: dark oak bound in gold, in the box its picture stood in (33 by 24 texels), on its foot.
fn coffer() -> (ChestBox, ChestLook) {
    let hw = (33.0 * GLOBAL_SCALE) / 2.0;
    let look = ChestLook { body: [67, 3], lid: [67, 3], hinge: Some([0, 3]), latch: Some([0, 2]) };
    ([[-hw, 0.0, -hw], [hw, 24.0 * GLOBAL_SCALE, hw]], look)
}

fn bake() -> &'static Value {
    static BAKE: OnceLock<Value> = OnceLock::new();
    BAKE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../src/assets/chest/chest.json")).expect("chest bake is JSON")
    })
}

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().expect("an array").iter().map(|x| x.as_f64().expect("a number")).collect()
}

/// A face's place on its picture: the grain along the chest's length, or its depth on an end.
pub fn chest_uv(p: [f64; 3], n: [f64; 3]) -> [f64; 2] {
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    let k = TEXELS_M;
    if ax >= ay && ax >= az {
        [(p[1] * k) / WOOD_PX[0], (p[2] * k) / WOOD_PX[1]]
    } else if ay >= az {
        [(p[2] * k) / WOOD_PX[0], (p[0] * k) / WOOD_PX[1]]
    } else {
        [(p[1] * k) / WOOD_PX[0], (p[0] * k) / WOOD_PX[1]]
    }
}

/// How much the bake is scaled to stand inside `bx`: as large as its length, height and depth all fit.
pub fn chest_scale(bx: &ChestBox) -> f64 {
    let size = floats(&bake()["size"]);
    let [lo, hi] = bx;
    ((hi[0] - lo[0]) / size[0]).min((hi[1] - lo[1]) / size[1]).min((hi[2] - lo[2]) / size[2])
}

/// The chest's model: the bake's parts, shut or `open`, scaled into `bx` and stood on its floor in its middle.
pub fn chest_model(bx: &ChestBox, look: &ChestLook, open: bool) -> Model {
    let s = chest_scale(bx);
    let [lo, hi] = bx;
    let at = [(lo[0] + hi[0]) / 2.0, lo[1], (lo[2] + hi[2]) / 2.0];
    struct Group {
        pic: Tex,
        p: Vec<f64>,
        n: Vec<f64>,
        uv: Vec<f64>,
    }
    let mut groups: Vec<Group> = Vec::new();
    let b = bake();
    for part in ["base", "lid", "hinge", "latch"] {
        let src = if open && !b["open"][part].is_null() { &b["open"][part] } else { &b["parts"][part] };
        let pic = match part {
            "hinge" => look.hinge.unwrap_or(IRON),
            "latch" => look.latch.unwrap_or(BRASS),
            "lid" => look.lid,
            _ => look.body,
        };
        let gi = groups.iter().position(|g| g.pic == pic).unwrap_or_else(|| {
            groups.push(Group { pic, p: Vec::new(), n: Vec::new(), uv: Vec::new() });
            groups.len() - 1
        });
        let g = &mut groups[gi];
        let (pos, nrm) = (floats(&src["positions"]), floats(&src["normals"]));
        for t in 0..nrm.len() / 3 {
            let n0 = [nrm[t * 3], nrm[t * 3 + 1], nrm[t * 3 + 2]];
            let l = super::js::hypot(&n0);
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            let n = [n0[0] / l, n0[1] / l, n0[2] / l];
            for c in 0..3 {
                let o = t * 9 + c * 3;
                let p = [pos[o] * s + at[0], pos[o + 1] * s + at[1], pos[o + 2] * s + at[2]];
                g.p.extend_from_slice(&p);
                g.n.extend_from_slice(&n);
                g.uv.extend_from_slice(&chest_uv(p, n));
            }
        }
    }
    let mut m = Model::default();
    let mut v = 0u32;
    for g in groups {
        let k = (g.p.len() / 3) as u32;
        m.positions.extend(g.p.iter().map(|&x| x as f32));
        m.normals.extend(g.n.iter().map(|&x| x as f32));
        m.uvs.extend(g.uv.iter().map(|&x| x as f32));
        m.indices.extend(v..v + k);
        m.sub_meshes.push(Sub { tex: g.pic, start_index: v, primitive_count: k / 3 });
        v += k;
    }
    m
}

/// The model the model door serves for `id` (a classic chest or the coffer), or None.
pub fn model(id: u32) -> Option<Model> {
    if let Some((bx, look)) = classic(id) {
        return Some(chest_model(&bx, &look, false));
    }
    let (bx, look) = coffer();
    match id {
        AURUM_COFFER_SHUT => Some(chest_model(&bx, &look, false)),
        AURUM_COFFER_OPEN => Some(chest_model(&bx, &look, true)),
        _ => None,
    }
}
