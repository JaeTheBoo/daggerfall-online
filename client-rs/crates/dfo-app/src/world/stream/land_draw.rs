//! The landmarks' and graht-oaks' draw each frame (src/scenes/landPropsHost.js `frame` and src/scenes/grahtHost.js
//! `frame`): dfo-hosts `land::instanced` culls the held sets about the eye and buckets them by look, variant and LOD;
//! the buckets are baked into one mesh, rebuilt only when what is drawn changes. The graht-oaks wear their pictures
//! (dfo-render `graht_oak_art`, src/render/grahtOakArt.js): the bark, and the leaves and cards tinted by variant
//! (GRAHT_TINTS). Their mesh is grahtOakMesh.js's (dfo-rulesj `graht_oak::graht_oak_mesh`).
//!
//! The reach is the fog's (grahtHost.js fogReach) and the wind leans each tree up its height as BB_VS's low-poly
//! branch does (src/render/renderer.js, WIND3), by its run's sway (GRAHT_DRAW.sway, LAND_KIND_LAW's sway). While
//! Windfall's law is on, its lean stands in WIND3's (src/render/windfallSway.js windfallLean, BB_VS's `uMesh` branch:
//! up the tree linearly), by the run's mask (`windfall`: 0 for the landmarks and the graht-oaks, as the hosts set it).
//!
//! The nearest casters (grahtHost.js and landPropsHost.js `castIn`) each cast as their own level-0 mesh, a mesh the
//! sun's maps draw and the view does not; the drawn runs cast nothing.
//!
//! The jungle's trees (jungleLayout's canopy and young trees, and the roadside pairs' trees) stand as their species'
//! own mesh near the eye (the jungle door's OBJ and picture, src/world/jungle/jungleModels.js, within
//! lowPolyTrees.js LPT_NEAR_M) and as the Tree record they carry past it (pixelBuild.js's fallback batch).
//! A roadside pair's tree is its half of the owner's file near the eye (src/scenes/roadsidePairs.js standRoadside) and
//! its species' Tree record past it.
//!
//! Departures, named: the renderer has no instanced low-poly pass here, so the instances are baked on the CPU and the
//! lean is moved on the CPU too.

use std::collections::HashMap;

use dfo_hosts::land::instanced::{
    fog_reach, graht_frame, land_frame, InstanceFrame, PixelSet, GRAHT_DRAW, GRAHT_LODS, GRAHT_TINTS,
    LPT_INSTANCE_FLOATS,
};
use dfo_hosts::wind_drive::flora_sway_of;
use dfo_hosts::windfall::{windfall_law_on, WINDFALL_ANCHOR_PERIOD, WINDFALL_TURNS_OWN, WINDFALL_TURNS_SHIVER};
use dfo_hosts::windfall_model::windfall_response;
use dfo_render::graht_oak_art::{bark_picture, cards_picture, leaves_picture, Picture};
use dfo_render::{Fog, MeshData, MeshDraw, TexKey};
use dfo_rulesj::graht_oak::graht_oak_mesh;
use dfo_rulesr::jungle_roadside::JUNGLE_PAIRS;
use dfo_rulesr::pair_halves::read_pair;
use dfo_scene::jungle::graht::{graht_measures, GRAHT_TREE_FLOATS, GRAHT_VARIANTS};
use dfo_scene::jungle::models::{jungle_files, read_jungle_species, JUNGLE_ARCHIVE, JUNGLE_SPECIES};
use dfo_scene::jungle::trees_assets::{cut_picture, JUNGLE_SOURCE_DIR};
use dfo_scene::lands::mesh::{land_prop_mesh, LandMesh, LAND_LODS};
use dfo_scene::lands::props::{land_measures, LAND_KIND_LAW, LAND_LOOKS, LAND_PROP_FLOATS};

use crate::world::TextureData;

/// The landmarks' colours' archive (landmarks.rs LAND_ARCHIVE): record look * 3 + submesh.
const LAND_ARCHIVE: u16 = 9104;
/// The graht-oaks' pictures' archive: record 0 the bark, 1 + variant its leaves.
const GRAHT_ARCHIVE: u16 = 9107;
/// The jungle trees' pictures' archive: record the species.
const JUNGLE_TEX_ARCHIVE: u16 = 9108;
/// A far jungle tree: its Tree record and place in the scene.
pub type FarFlat = (u32, [f32; 3]);
/// A jungle tree held: [x, y, z, turn, scale, species, half, half y], pixel-local; `half` a roadside pair's half
/// (pair kind * 2 + side, -1 none) and `half y` the pair's height its half stands at (roadsidePairs.js standRoadside).
pub const JUNGLE_TREE_FLOATS: usize = 8;
/// The roadside pairs' halves: each of JUNGLE_PAIRS' two.
const PAIR_HALVES: usize = 6;
/// lowPolyTrees.js LPT_NEAR_M: inside it a tree is its mesh, past it its far picture.
const LPT_NEAR_M: f64 = 140.0;

/// windfallSway.js `k`: a turn pair as a wave vector over the anchor's period.
fn wave(t: [f64; 2]) -> [f64; 2] {
    let k = std::f64::consts::TAU / WINDFALL_ANCHOR_PERIOD;
    [t[0] * k, t[1] * k]
}

/// windfallSway.js windfallLean (WINDFALL_SWAY_GLSL): the offset at a crown of height 1 and mask 1, a tree's root at
/// `root` (scene x, z) and the view's right axis `right`, under Windfall's eight numbers `u`.
pub fn windfall_lean(u: &[f32; 8], root: [f64; 2], right: [f64; 3]) -> [f64; 3] {
    let f = |i: usize| f64::from(u[i]);
    let w = [root[0] + f(6), root[1] + f(7)];
    let fract = |x: f64| x - x.floor();
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let c = [0, 1].map(|i| (w[i] * f64::from(0.083_333_336_f32)).floor().rem_euclid(4096.0) * 12.0);
    let cell = fract(dot(c, [12.9898, 78.233]).sin() * 43758.5469);
    let pair = |t: [[f64; 2]; 2]| 0.5 + 0.25 * (dot(w, wave(t[0])).sin() + dot(w, wave(t[1])).sin());
    let (own, shiv) = (pair(WINDFALL_TURNS_OWN), pair(WINDFALL_TURNS_SHIVER));
    let tau = f64::from(std::f32::consts::TAU);
    let sway = ((cell + (own - cell) * 0.2) * tau + f(2)).sin();
    let shiver = (shiv * tau + f(3)).sin();
    let d = [f(4), 0.0, f(5)];
    let across = d[0] * right[0] + d[2] * right[2];
    let amp = (f(0) * sway + f(1) * shiver) * (shiv * f64::from(0.400_000_04_f32) + 0.8);
    [0, 1, 2].map(|i| (d[i] * 0.15 + right[i] * across * 0.85) * amp)
}

/// grahtHost.js fogReach over the frame's fog: where it leaves 1/256 of a tree's light (none: no end).
pub fn reach_of(fog: &Fog) -> f64 {
    match *fog {
        Fog::Off => fog_reach(0, 0.0, 0.0),
        Fog::Linear { end, .. } => fog_reach(1, 0.0, f64::from(end)),
        Fog::Exp { density } => fog_reach(2, f64::from(density), 0.0),
        Fog::Exp2 { density } => fog_reach(3, f64::from(density), 0.0),
    }
}

/// BB_VS's low-poly lean (src/render/renderer.js, WIND3's `uMesh` branch): the xz a vertex moves by under `wind`
/// (uFlatWind: rate x, z, the clock, the gust), its tree's root at `root` and `share` its uSway * uSize.y * aScale *
/// lean * lean (lean its height up the tree, clamped to 0..1).
pub fn sway_offset(wind: [f64; 4], root: [f64; 2], share: f64) -> [f64; 2] {
    let wl = wind[0].hypot(wind[1]);
    let wdir = if wl > 1e-4 { [wind[0] / wl, wind[1] / wl] } else { [1.0, 0.0] };
    let along = root[0] * wdir[0] + root[1] * wdir[1];
    let ph = (root[0] * 0.37 + root[1] * 0.91).rem_euclid(1.0) * std::f64::consts::TAU;
    let gust = (wind[2] * 1.7 - along * 0.35 + ph).sin() * 0.5 + 0.5;
    let push = wl * (0.55 + gust * 0.75) * 0.0015 * share;
    [wdir[0] * push, wdir[1] * push]
}

/// A held pixel's sets: its landmarks, its graht-oaks, its jungle trees (JUNGLE_TREE_FLOATS each) and its translation.
pub struct HeldSets<'a> {
    pub props: &'a [f32],
    pub graht: &'a [f32],
    pub trees: &'a [f32],
    pub t: [f64; 3],
}

/// A mesh to stamp: positions, normals and uvs, and its submeshes as [first vertex, count] with their textures.
#[derive(Clone)]
struct Stamp {
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
    subs: Vec<([u32; 2], TexKey)>,
    /// Its run's uSway and uSize.y: the share of the wind's lean, and the height the lean is measured up.
    sway: f64,
    size_y: f64,
    /// Its run's mask under Windfall's law (windfallResponse; the hosts' `windfall`).
    windfall: f64,
}

/// What a frame drew: the landmarks' instances and counts, then the graht-oaks', the casters, then the jungle trees
/// near (by species) and how many stand far.
type Drawn = (Vec<f32>, Vec<usize>, Vec<f32>, Vec<usize>, Vec<[f64; 7]>, Vec<Vec<f32>>, usize);

/// The draw's state: the last frame's buckets, the meshes made, and whether the pictures went up.
#[derive(Default)]
pub struct LandDraw {
    last: Option<Drawn>,
    /// The baked meshes drawn now: what casts no shadow, then the nearest casters (each with its still positions
    /// and each vertex's lean, and whether it casts).
    baked: Vec<Baked>,
    land: HashMap<(usize, u32, usize), Option<LandMesh>>,
    oaks: HashMap<(usize, usize), Stamp>,
    /// The jungle door: each species' mesh and picture (None inside: it would not load).
    door: Option<Option<Vec<(Stamp, TextureData)>>>,
    /// The roadside pairs' halves, as the door reads them (None each: that half would not read).
    halves: Vec<Option<Stamp>>,
    /// The jungle trees past LPT_NEAR_M this frame: their Tree record and place in the scene.
    pub far: Vec<FarFlat>,
    sent: bool,
    /// The fog's reach and the wind (None: still) this frame.
    reach: Option<f64>,
    wind: Option<[f64; 4]>,
    /// Windfall's eight numbers (windfallUniforms) and the view's right axis, while it is handed.
    windfall: Option<([f32; 8], [f64; 3])>,
    /// The meshes lean now (their positions are not `still`).
    leaning: bool,
}

impl LandDraw {
    /// A new place: nothing drawn; the pictures go up again.
    pub fn new_place(&mut self) {
        self.last = None;
        self.baked.clear();
        self.sent = false;
    }

    /// The frame's fog and wind (uFlatWind's [rate x, rate z, clock, gust]; None where the flora stands still).
    pub fn sky(&mut self, fog: &Fog, wind: Option<[f64; 4]>) {
        self.reach = Some(reach_of(fog));
        self.wind = wind;
    }

    /// Windfall's eight numbers this frame (dfo-hosts windfall_uniforms; all zero: its law is off) and the view's
    /// right axis (BB_VS's uRight).
    pub fn windfall(&mut self, u: [f32; 8], right: [f64; 3]) {
        self.windfall = Some((u, right));
    }

    /// The frame about `eye`: the landmarks (landPropsHost.js frame) and the graht-oaks (grahtHost.js frame) culled
    /// and at their LOD. True when what is drawn changed.
    pub fn look(&mut self, held: &[HeldSets], eye: [f64; 3]) -> bool {
        let land_sets: Vec<PixelSet> = held
            .iter()
            .filter(|h| h.props.len() >= LAND_PROP_FLOATS)
            .map(|h| PixelSet { items: h.props, lift: None, t: h.t })
            .collect();
        let oak_sets: Vec<PixelSet> = held
            .iter()
            .filter(|h| h.graht.len() >= GRAHT_TREE_FLOATS)
            .map(|h| PixelSet { items: h.graht, lift: None, t: h.t })
            .collect();
        // fogReach(null) is Infinity: a frame with no sky handed draws every held one
        let reach = self.reach.unwrap_or(f64::INFINITY);
        let lf = land_frame(&land_sets, eye, None, reach, |_| true);
        let gf = graht_frame(&oak_sets, eye, None, reach, None, None);
        let (near, far) = self.trees(held, eye, reach);
        let mut casters = lf.casters.kept.clone();
        casters.extend(&gf.casters.kept);
        let sig = (
            lf.instances.clone(),
            lf.counts.clone(),
            gf.instances.clone(),
            gf.counts.clone(),
            casters,
            near,
            far.len(),
        );
        let moved = if self.last.as_ref() == Some(&sig) {
            false
        } else {
            self.far = far;
            self.last = Some(sig);
            let had = !self.baked.is_empty();
            self.baked = self.bake(&lf, &gf);
            self.leaning = false;
            had || !self.baked.is_empty()
        };
        self.lean() || moved
    }

    /// The jungle trees about `eye`: by species, the rows ([x, y, z, turn, scale] in the scene) within LPT_NEAR_M and
    /// the fog, and the rest as their Tree record's flats.
    fn trees(&mut self, held: &[HeldSets], eye: [f64; 3], reach: f64) -> (Vec<Vec<f32>>, Vec<FarFlat>) {
        let any = held.iter().any(|h| h.trees.len() >= JUNGLE_TREE_FLOATS);
        let door = if any {
            if self.door.is_none() {
                let d = load_door();
                self.halves = d.as_ref().map(|(_, h)| h.clone()).unwrap_or_default();
                self.door = Some(d.map(|(s, _)| s));
            }
            matches!(self.door, Some(Some(_)))
        } else {
            false
        };
        let mut near = vec![Vec::new(); JUNGLE_SPECIES.len() + PAIR_HALVES];
        let mut far = Vec::new();
        for h in held {
            let rows: Vec<&[f32]> = h.trees.chunks_exact(JUNGLE_TREE_FLOATS).collect();
            for (i, r) in rows.iter().enumerate() {
                let s = (r[5] as usize).min(JUNGLE_SPECIES.len() - 1);
                let p = [0, 1, 2].map(|i| (f64::from(r[i]) + h.t[i]) as f32);
                let d = (f64::from(p[0]) - eye[0]).hypot(f64::from(p[2]) - eye[2]);
                // standRoadside: near the eye a pair's tree is its half of the owner's file, at the pair's height,
                // only while the pair is whole: both halves and both trees' species' far pictures to hand over to
                let half = (r[6] >= 0.0).then_some(r[6] as usize).filter(|&k| self.pair_whole(&rows, i, k));
                if door && d < LPT_NEAR_M.min(reach) {
                    match half {
                        Some(k) => {
                            let y = (f64::from(r[7]) + h.t[1]) as f32;
                            near[JUNGLE_SPECIES.len() + k].extend([p[0], y, p[2], r[3], r[4]]);
                        }
                        None => near[s].extend([p[0], p[1], p[2], r[3], r[4]]),
                    }
                } else {
                    far.push((JUNGLE_SPECIES[s].record, p));
                }
            }
        }
        (near, far)
    }

    /// standRoadside's `whole`: the pair of row `i` (half `k`; its other tree the row beside it, side 0 then 1) has both
    /// its halves and both its trees' species' far pictures.
    fn pair_whole(&self, rows: &[&[f32]], i: usize, k: usize) -> bool {
        let other = if k.is_multiple_of(2) { i.checked_add(1) } else { i.checked_sub(1) };
        let Some(o) = other.and_then(|o| rows.get(o)).filter(|o| o[6] >= 0.0 && o[6] as usize == k ^ 1) else {
            return false;
        };
        let pics = match &self.door {
            Some(Some(d)) => d.as_slice(),
            _ => &[],
        };
        [(k, rows[i][5]), (k ^ 1, o[5])].iter().all(|&(h, s)| {
            self.halves.get(h).is_some_and(Option::is_some)
                && pics.get(s as usize).is_some_and(|(_, t)| !t.rgba.is_empty())
        })
    }

    /// The wind's lean on the baked meshes (or the still meshes back once the wind drops). True when they moved.
    fn lean(&mut self) -> bool {
        let law = self.windfall.filter(|w| windfall_law_on(&w.0));
        let share = usize::from(law.is_some()) + 2;
        let leans = self.baked.iter().any(|b| b.leans.iter().any(|l| l[share] > 0.0));
        if let (Some((u, right)), true) = (law, leans) {
            for b in &mut self.baked {
                for (i, l) in b.leans.iter().enumerate() {
                    let d = windfall_lean(&u, [f64::from(l[0]), f64::from(l[1])], right);
                    for (a, o) in d.iter().enumerate() {
                        b.mesh.positions[i * 3 + a] = b.still[i * 3 + a] + (o * f64::from(l[3])) as f32;
                    }
                }
            }
            self.leaning = true;
            return true;
        }
        let Some(wind) = self.wind.filter(|_| leans && law.is_none()) else {
            if std::mem::take(&mut self.leaning) {
                for b in &mut self.baked {
                    b.mesh.positions.clone_from(&b.still);
                }
                return true;
            }
            return false;
        };
        for b in &mut self.baked {
            for (i, l) in b.leans.iter().enumerate() {
                let d = sway_offset(wind, [f64::from(l[0]), f64::from(l[1])], f64::from(l[2]));
                b.mesh.positions[i * 3] = b.still[i * 3] + d[0] as f32;
                b.mesh.positions[i * 3 + 2] = b.still[i * 3 + 2] + d[1] as f32;
            }
        }
        self.leaning = true;
        true
    }

    /// The meshes drawn now.
    #[cfg(test)]
    pub fn meshes(&self) -> impl Iterator<Item = &MeshData> {
        self.baked.iter().map(|b| &b.mesh)
    }

    /// The meshes drawn now with whether each casts into the sun's maps, in [`Self::meshes`]' order: the nearest
    /// casters (grahtHost.js and landPropsHost.js `castIn`, GRAHT_DRAW and LAND_DRAW's castReach and casters, the
    /// landmarks' bodied kinds only) cast, each as its level-0 mesh that only the sun's maps draw; the rest do not.
    pub fn meshes_casting(&self) -> impl Iterator<Item = (&MeshData, bool)> {
        self.baked.iter().map(|b| (&b.mesh, b.casts))
    }

    /// The graht-oaks' pictures, once; the jungle door's once it loads.
    pub fn textures(&mut self) -> Vec<TextureData> {
        let mut jungle = Vec::new();
        if let Some(Some(door)) = self.door.as_mut() {
            for (_, t) in door.iter_mut().filter(|(_, t)| !t.rgba.is_empty()) {
                jungle.push(TextureData::plain(t.key, t.width, t.height, std::mem::take(&mut t.rgba)));
            }
        }
        if std::mem::replace(&mut self.sent, true) {
            return jungle;
        }
        let up = |r: u16, p: Picture| {
            TextureData::plain(TexKey::new(GRAHT_ARCHIVE, r, 0), p.width as u32, p.height as u32, p.data)
        };
        let mut out = vec![up(0, bark_picture())];
        // each variant's leaves, then its cards, tinted (the bark never is)
        for (k, pic) in [leaves_picture(), cards_picture()].into_iter().enumerate() {
            for (v, tint) in GRAHT_TINTS.iter().enumerate() {
                let mut p = pic.clone();
                for px in p.data.chunks_exact_mut(4) {
                    for c in 0..3 {
                        px[c] = (f64::from(px[c]) * tint[c]).round().clamp(0.0, 255.0) as u8;
                    }
                }
                out.push(up(1 + (k * GRAHT_VARIANTS + v) as u16, p));
            }
        }
        out.extend(jungle);
        out
    }

    fn bake(&mut self, lf: &InstanceFrame, gf: &InstanceFrame) -> Vec<Baked> {
        let mut parts = [false, true].map(Baked::new);
        let maxv = dfo_hosts::land::instanced::land_max_variants();
        let lods = LAND_LODS as usize;
        for (b, (&start, &count)) in lf.starts.iter().zip(&lf.counts).enumerate() {
            if count == 0 {
                continue;
            }
            let (li, v, lod) = (b / lods / maxv, (b / lods % maxv) as u32, b % lods);
            let kind = LAND_LOOKS[li].1.kind;
            let made = self.land.entry((kind, v, lod)).or_insert_with(|| land_prop_mesh(kind, v, lod));
            let Some(lm) = made.as_ref() else { continue };
            let stamp = land_stamp(lm, li, kind, v);
            stamp_into(
                &mut parts[0],
                &stamp,
                &lf.instances[start * LPT_INSTANCE_FLOATS..(start + count) * LPT_INSTANCE_FLOATS],
            );
        }
        for (b, (&start, &count)) in gf.starts.iter().zip(&gf.counts).enumerate() {
            if count == 0 {
                continue;
            }
            let (v, lod) = (b / GRAHT_LODS, b % GRAHT_LODS);
            let stamp = self.oaks.entry((v, lod)).or_insert_with(|| oak_stamp(v, lod));
            stamp_into(
                &mut parts[0],
                stamp,
                &gf.instances[start * LPT_INSTANCE_FLOATS..(start + count) * LPT_INSTANCE_FLOATS],
            );
        }
        // castIn's casters: each its own level-0 mesh, at its place, turn and scale
        for c in &lf.casters.kept {
            let (kind, v) = (c[1] as usize / maxv, (c[1] as usize % maxv) as u32);
            let Some(li) = LAND_LOOKS.iter().position(|(_, l)| l.kind == kind) else { continue };
            let made = self.land.entry((kind, v, 0)).or_insert_with(|| land_prop_mesh(kind, v, 0));
            let Some(lm) = made.as_ref() else { continue };
            let row = [c[2], c[3], c[4], c[5], c[6]].map(|x| x as f32);
            stamp_into(&mut parts[1], &land_stamp(lm, li, kind, v), &row);
        }
        for c in &gf.casters.kept {
            let v = c[1] as usize;
            let stamp = self.oaks.entry((v, 0)).or_insert_with(|| oak_stamp(v, 0));
            stamp_into(&mut parts[1], stamp, &[c[2], c[3], c[4], c[5], c[6]].map(|x| x as f32));
        }
        if let (Some(Some(door)), Some(last)) = (self.door.as_ref(), self.last.as_ref()) {
            for (s, rows) in last.5.iter().enumerate() {
                let stamp = match s.checked_sub(door.len()) {
                    None => Some(&door[s].0),
                    Some(k) => self.halves.get(k).and_then(Option::as_ref),
                };
                if let Some(stamp) = stamp {
                    stamp_into(&mut parts[0], stamp, rows);
                }
            }
        }
        parts
            .into_iter()
            .filter(|b| !b.mesh.indices.is_empty())
            .map(|mut b| {
                b.still.clone_from(&b.mesh.positions);
                b
            })
            .collect()
    }
}

/// A baked mesh: its still positions, each vertex's root x, z, its WIND3 lean share (sway_offset's) and its Windfall
/// share, and whether it casts (a caster's mesh casts only).
struct Baked {
    mesh: MeshData,
    still: Vec<f32>,
    leans: Vec<[f32; 4]>,
    casts: bool,
}

impl Baked {
    fn new(casts: bool) -> Baked {
        let mesh = MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            draws: Vec::new(),
            model: dfo_render::IDENTITY,
        };
        Baked { mesh, still: Vec::new(), leans: Vec::new(), casts }
    }
}

/// A landmark's look's variant mesh as a stamp, in its look's colours.
fn land_stamp(lm: &LandMesh, li: usize, kind: usize, v: u32) -> Stamp {
    Stamp {
        positions: lm.positions.clone(),
        normals: lm.normals.clone(),
        uvs: lm.uvs.clone(),
        subs: (0..3).map(|s| (lm.subs[s], TexKey::new(LAND_ARCHIVE, (li * 3 + s) as u16, 0))).collect(),
        sway: LAND_KIND_LAW[kind].sway,
        size_y: land_measures(kind, v).map_or(0.0, |ms| ms.top),
        windfall: 0.0,
    }
}

/// Every instance ([x, y, z, yaw, scale] in the scene) of one mesh, turned by its yaw and scaled, into `part`. Each
/// vertex's lean is its root's x, z and its shares: WIND3's (BB_VS's uSway * uSize.y * aScale * lean²) and
/// Windfall's (its mask * uSize.y * aScale * lean).
fn stamp_into(part: &mut Baked, s: &Stamp, rows: &[f32]) {
    for r in rows.chunks_exact(LPT_INSTANCE_FLOATS) {
        let Baked { mesh: m, leans, .. } = part;
        let (c, sn, k) = (r[3].cos(), r[3].sin(), r[4]);
        for &([first, count], tex) in &s.subs {
            if count == 0 {
                continue;
            }
            let at = m.indices.len() as u32;
            for v in first as usize..(first + count) as usize {
                let (x, y, z) = (s.positions[v * 3], s.positions[v * 3 + 1], s.positions[v * 3 + 2]);
                let (nx, ny, nz) = (s.normals[v * 3], s.normals[v * 3 + 1], s.normals[v * 3 + 2]);
                m.indices.push(m.positions.len() as u32 / 3);
                m.positions.extend([r[0] + k * (x * c + z * sn), r[1] + k * y, r[2] + k * (z * c - x * sn)]);
                m.normals.extend([nx * c + nz * sn, ny, nz * c - nx * sn]);
                m.uvs.extend([s.uvs[v * 2], s.uvs[v * 2 + 1]]);
                let tall = (s.size_y * f64::from(k)).max(1e-3);
                let lean = (f64::from(k * y) / tall).clamp(0.0, 1.0);
                let tall = s.size_y * f64::from(k);
                leans.push([r[0], r[2], (s.sway * tall * lean * lean) as f32, (s.windfall * tall * lean) as f32]);
            }
            m.draws.push(MeshDraw { first_index: at, index_count: count, texture: tex });
        }
    }
}

/// A graht-oak variant at `lod`: dfo-rulesj `graht_oak_mesh` (grahtOakMesh.js), its bark, its leaves and its cards
/// (the leaf sprays and lianas) in their variant's tinted pictures.
fn oak_stamp(v: usize, lod: usize) -> Stamp {
    let v = v.min(GRAHT_VARIANTS - 1);
    let m = graht_oak_mesh(v, lod);
    let tex = [0, 1 + v as u16, 1 + (GRAHT_VARIANTS + v) as u16];
    Stamp {
        positions: m.positions,
        normals: m.normals,
        uvs: m.uvs,
        subs: (0..3).map(|i| (m.subs[i], TexKey::new(GRAHT_ARCHIVE, tex[i], 0))).collect(),
        sway: GRAHT_DRAW.sway,
        size_y: graht_measures()[v].height,
        windfall: 0.0,
    }
}

/// The jungle door (src/systems/jungleTreesAssets.js, src/world/jungle/jungleModels.js readJungleSpecies): each
/// species' mesh as a stamp (its faces unrolled, v turned for a top-down picture) and its picture, cut at a half; then
/// each roadside pair's two halves (jungleRoadside.js readPair, dfo-rulesr `pair_halves`), each run in the picture of
/// the species that wears it, swayed by its tree's record (roadsidePairs.js standRoadside's `sway`).
// shortcut: read from the repository beside the crate; ship the jungle's art with the app when it is packaged.
type Door = (Vec<(Stamp, TextureData)>, Vec<Option<Stamp>>);
fn load_door() -> Option<Door> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(JUNGLE_SOURCE_DIR);
    let read = |n: &str| std::fs::read_to_string(root.join(n)).map_err(|e| format!("{n}: {e}"));
    let go = || -> Result<Door, String> {
        let mut texts = Vec::new();
        for s in JUNGLE_SPECIES.iter() {
            let (obj, mtl) = jungle_files(s);
            texts.push((read(&obj)?, read(&mtl)?));
        }
        let src: Vec<(&str, &str)> = texts.iter().map(|(o, m)| (o.as_str(), m.as_str())).collect();
        let sp = read_jungle_species(&src)?;
        let mut out = Vec::new();
        for (k, m) in sp.meshes.iter().enumerate() {
            let mut pic = crate::panels::decode_png(&root.join(&sp.pictures[k]))?;
            cut_picture(&mut pic.rgba);
            let tex = TexKey::new(JUNGLE_TEX_ARCHIVE, k as u16, 0);
            let (mut positions, mut normals, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
            for &i in &m.indices {
                let v = &m.vertices[usize::from(i) * 8..usize::from(i) * 8 + 8];
                positions.extend(&v[0..3]);
                normals.extend(&v[3..6]);
                uvs.extend([v[6], 1.0 - v[7]]);
            }
            let size_y = m.max[1].max(0.5);
            let record = JUNGLE_SPECIES[k].record;
            let a = JUNGLE_ARCHIVE as i32;
            let stamp = Stamp {
                positions,
                normals,
                uvs,
                subs: vec![([0, m.indices.len() as u32], tex)],
                // pixelBuild.js's jungle sway: floraSwayOf over the rainforest's own archive, and its mask
                sway: flora_sway_of(a, &[a], size_y),
                size_y,
                windfall: windfall_response(a, record as i32, None),
            };
            out.push((stamp, TextureData::plain(tex, pic.width, pic.height, pic.rgba)));
        }
        let low: Vec<f64> = sp.meshes.iter().map(|m| m.min[1]).collect();
        let mut halves = Vec::new();
        for pair in JUNGLE_PAIRS.iter() {
            let read = read(&format!("{}.obj", pair.file))
                .and_then(|o| read_pair(&o, &read(&format!("{}.mtl", pair.file))?, pair, &sp.pictures, &low));
            for side in 0..2 {
                let Ok(rp) = read.as_ref() else {
                    halves.push(None);
                    continue;
                };
                let h = &rp.halves[side];
                let (mut positions, mut normals, mut uvs, mut subs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                for sub in &h.subs {
                    let Some(k) = sp.pictures.iter().position(|p| *p == sub.picture) else { continue };
                    let first = (positions.len() / 3) as u32;
                    for &i in &h.indices[sub.at..sub.at + sub.count] {
                        let v = &h.vertices[usize::from(i) * 8..usize::from(i) * 8 + 8];
                        positions.extend(&v[0..3]);
                        normals.extend(&v[3..6]);
                        uvs.extend([v[6], 1.0 - v[7]]);
                    }
                    subs.push(([first, sub.count as u32], TexKey::new(JUNGLE_TEX_ARCHIVE, k as u16, 0)));
                }
                let size_y = h.max[1].max(0.5);
                let a = JUNGLE_ARCHIVE as i32;
                let record = JUNGLE_SPECIES[pair.trees[side]].record;
                halves.push(Some(Stamp {
                    positions,
                    normals,
                    uvs,
                    subs,
                    sway: flora_sway_of(a, &[a], size_y),
                    size_y,
                    windfall: windfall_response(a, record as i32, None),
                }));
            }
            if let Err(e) = read {
                eprintln!("dfo-app: the roadside pair {} did not load ({e})", pair.key);
            }
        }
        Ok((out, halves))
    };
    go().map_err(|e| eprintln!("dfo-app: the jungle's trees did not load ({e})")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oak_near_is_drawn_finer_than_one_far_and_both_wear_their_pictures() {
        let near = oak_stamp(0, 0);
        let far = oak_stamp(0, 2);
        assert!(near.positions.len() > far.positions.len());
        assert!(near.positions.len().is_multiple_of(9) && near.subs.iter().all(|s| s.0[1] > 0));
        let trees = [10.0f32, 0.0, 10.0, 0.0, 1.0, 1.0, 3000.0, 0.0, 3000.0, 0.0, 1.0, 2.0];
        let held = [HeldSets { props: &[], graht: &trees, trees: &[], t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        for m in d.meshes() {
            assert!(m.check().is_ok());
            assert!(m.draws.iter().all(|dr| dr.texture.archive == GRAHT_ARCHIVE));
        }
        assert!(!d.look(&held, [0.0, 2.0, 0.0]), "nothing changed, nothing rebuilt");
        assert_eq!(d.textures().len(), 1 + 2 * GRAHT_VARIANTS);
        assert!(d.textures().is_empty());
    }

    #[test]
    fn the_fog_sets_the_reach_and_the_wind_leans_the_crown_not_the_root() {
        assert_eq!(reach_of(&Fog::Linear { start: 10.0, end: 900.0 }), 900.0);
        assert!((reach_of(&Fog::Exp { density: 0.01 }) - 256f64.ln() / f64::from(0.01f32)).abs() < 1e-6);
        assert!(reach_of(&Fog::Off).is_infinite());
        let trees = [10.0f32, 0.0, 10.0, 0.0, 1.0, 1.0, 3000.0, 0.0, 3000.0, 0.0, 1.0, 2.0];
        let held = [HeldSets { props: &[], graht: &trees, trees: &[], t: [0.0; 3] }];
        let mut d = LandDraw::default();
        d.sky(&Fog::Linear { start: 0.0, end: 5000.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        let total = |d: &LandDraw| d.meshes().map(|m| m.positions.len()).sum::<usize>();
        let far = total(&d);
        assert_eq!(d.meshes_casting().map(|(_, c)| c).collect::<Vec<_>>(), [false, true], "the far oak casts none");
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert!(total(&d) < far, "the far oak is past the nearer fog");
        let still = d.meshes().next().unwrap().positions.clone();
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, Some([3.0, 0.0, 1.0, 1.0]));
        assert!(d.look(&held, [0.0, 2.0, 0.0]), "the wind moves it every frame");
        let blown = &d.meshes().next().unwrap().positions;
        let (mut root, mut top) = (0.0f32, 0.0f32);
        for i in 0..still.len() / 3 {
            let dx = (blown[i * 3] - still[i * 3]).abs();
            if still[i * 3 + 1] < 0.5 {
                root = root.max(dx);
            } else {
                top = top.max(dx);
            }
        }
        assert!(root < 1e-3 && top > 0.0, "root {root} top {top}");
        d.sky(&Fog::Linear { start: 0.0, end: 500.0 }, None);
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert_eq!(d.meshes().next().unwrap().positions, still, "the wind dropped, the tree stands");
        assert!(!d.look(&held, [0.0, 2.0, 0.0]));
    }

    #[test]
    fn a_caster_casts_its_own_level_zero_mesh_and_windfall_leans_by_the_mask() {
        // the far oak is drawn at a coarse LOD, the near one is the caster: its cast mesh is LOD 0's
        let trees = [100.0f32, 0.0, 0.0, 0.0, 1.0, 1.0];
        let held = [HeldSets { props: &[], graht: &trees, trees: &[], t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        let cast: Vec<_> = d.meshes_casting().filter(|(_, c)| *c).map(|(m, _)| m.positions.len()).collect();
        assert_eq!(cast, [oak_stamp(1, 0).positions.len()]);
        // Windfall's law on: the hosts' mask is 0, so the oak stands still under it
        let u = [0.5f32, 0.2, 1.0, 2.0, 1.0, 0.0, 0.0, 0.0];
        d.sky(&Fog::Off, Some([3.0, 0.0, 1.0, 1.0]));
        d.windfall(u, [0.0, 0.0, 1.0]);
        let still = d.meshes().next().unwrap().positions.clone();
        d.look(&held, [0.0, 2.0, 0.0]);
        assert_eq!(d.meshes().next().unwrap().positions, still);
        // the lean itself: across the view (right) and along the heading, none with the law off
        let l = windfall_lean(&u, [3.0, 7.0], [0.0, 0.0, 1.0]);
        assert!(l[1] == 0.0 && l[0] != 0.0 && l[2] == 0.0, "{l:?}");
        let r = windfall_lean(&u, [3.0, 7.0], [0.6, 0.0, 0.8]);
        assert!(r[2] != 0.0);
        assert_eq!(windfall_lean(&[0.0; 8], [3.0, 7.0], [1.0, 0.0, 0.0]), [0.0; 3]);
    }

    #[test]
    fn a_jungle_tree_is_its_mesh_near_and_its_record_far() {
        let rows = [10.0f32, 0.0, 10.0, 0.0, 1.0, 2.0, -1.0, 0.0, 900.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0];
        let held = [HeldSets { props: &[], graht: &[], trees: &rows, t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert_eq!(d.far, [(JUNGLE_SPECIES[0].record, [900.0, 0.0, 0.0])]);
        let m = d.meshes().next().expect("the near tree's mesh");
        assert!(m.check().is_ok() && m.draws.iter().all(|x| x.texture == TexKey::new(JUNGLE_TEX_ARCHIVE, 2, 0)));
        let t = d.textures();
        assert!(t.iter().filter(|t| t.key.archive == JUNGLE_TEX_ARCHIVE).count() == JUNGLE_SPECIES.len());
        assert!(d.textures().is_empty());
    }

    #[test]
    fn a_pairs_tree_is_its_half_near_and_its_species_far() {
        // the fig pair (kind 1: halves 2 and 3), the fig, at the pair's height 2: its second tree near, its first far
        let rows = [900.0f32, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 10.0, 0.0, 10.0, 0.0, 1.0, 2.0, 3.0, 2.0];
        let held = [HeldSets { props: &[], graht: &[], trees: &rows, t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        assert_eq!(d.halves.iter().filter(|h| h.is_some()).count(), PAIR_HALVES, "every half reads");
        assert_eq!(d.far, [(JUNGLE_SPECIES[2].record, [900.0, 0.0, 0.0])]);
        let m = d.meshes().next().expect("the near half's mesh");
        assert!(m.check().is_ok());
        let half = d.halves[3].as_ref().unwrap();
        assert_eq!(m.positions.len(), half.positions.len(), "the half, not the species' mesh");
        assert!((m.positions[1] - (half.positions[1] + 2.0)).abs() < 1e-4, "stood at the pair's height");
    }

    #[test]
    fn a_tree_whose_pair_is_not_whole_stands_as_its_species() {
        // half 3 with no half 2 beside it: standRoadside's `whole` fails, the tree is the fig's own mesh
        let rows = [10.0f32, 0.0, 10.0, 0.0, 1.0, 2.0, 3.0, 2.0];
        let held = [HeldSets { props: &[], graht: &[], trees: &rows, t: [0.0; 3] }];
        let mut d = LandDraw::default();
        assert!(d.look(&held, [0.0, 2.0, 0.0]));
        let m = d.meshes().next().expect("the near tree's mesh");
        let half = d.halves[3].as_ref().unwrap();
        assert_ne!(m.positions.len(), half.positions.len(), "the species' mesh, not the half");
    }
}
