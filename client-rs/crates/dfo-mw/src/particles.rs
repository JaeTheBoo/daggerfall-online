//! The NIF particle system, ported from src/formats/morrowind/mwParticles.js: OpenMW's handleParticleSystem and
//! osgParticle's update, pure. `particle_systems_of` reads a file's systems into descriptors through the flattener's
//! own walk; `ParticleSystem` is one running: `update` emits, operates and ages, `quads` answers the billboards.
//! Display data only. Not carried, as in the JS: NiBSPArrayController emission over a target's vertices (refused by
//! name), NiParticleBomb (parsed, skipped), the soft-particle shader effect.
//!
//! Arithmetic is f64 where the JS uses numbers and f32 where it stores into a Float32Array. The dice are the
//! caller's: every call that may roll takes `rolls`, uniform on [0, 1].
use crate::affine::{
    affine_apply, affine_mul, affine_of, compose, mat33_apply, Affine, World, AFFINE_IDENTITY, WORLD_IDENTITY,
};
use crate::jsmath::{hypot3, v8math};
use crate::keys::sample_key_group;
use crate::mesh::{flatten_nif, resolve_material, vertex_color_mode, EffectBundle, FlattenOpts, Material};
use crate::nif::{Body, Key, KeyGroup, KeyValue, Nif, Ref};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// NiNode::BSParticleFlags.
pub const PARTICLE_FLAG_AUTOPLAY: u16 = 0x0020;
pub const PARTICLE_FLAG_LOCAL_SPACE: u16 = 0x0080;
/// NiTimeController::Flag_Active.
pub const CONTROLLER_FLAG_ACTIVE: u16 = 0x0008;
/// The extrapolation bits of a controller's flags, unshifted.
pub mod extrapolation {
    pub const CYCLE: u16 = 0;
    pub const REVERSE: u16 = 2;
    pub const CONSTANT: u16 = 4;
}
/// NiParticleSystemController::EmitFlags NoAutoAdjust.
pub const EMIT_FLAG_NO_AUTO_ADJUST: u8 = 0x1;
pub const BSP_AT_NODE: u16 = 0x8;
pub const BSP_AT_VERTEX: u16 = 0x10;
/// NiGravity's field types.
pub const FORCE_WIND: u32 = 0;
pub const FORCE_POINT: u32 = 1;
/// GravityAffector's own constant.
pub const GRAVITY_MAGIC: f64 = 1.6;

/// JS Math.max / Math.min: NaN wins, and +0 beats -0.
pub(crate) fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() {
            b
        } else {
            a
        }
    } else {
        a.max(b)
    }
}
pub(crate) fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() {
            a
        } else {
            b
        }
    } else {
        a.min(b)
    }
}

// ---- affine helpers --------------------------------------------------------------------------------------------

/// A direction through an affine's linear part alone.
pub fn affine_rotate(m: &Affine, x: f64, y: f64, z: f64) -> [f64; 3] {
    mat33_apply(&m.a, x, y, z)
}

/// The inverse of an affine whose 3x3 is a rotation times a uniform scale (cofactors over the determinant).
pub fn affine_inverse(m: &Affine) -> Affine {
    let a = m.a.map(|v| v as f64);
    let det =
        a[0] * (a[4] * a[8] - a[5] * a[7]) - a[1] * (a[3] * a[8] - a[5] * a[6]) + a[2] * (a[3] * a[7] - a[4] * a[6]);
    let d = if det != 0.0 { 1.0 / det } else { 0.0 };
    let inv = [
        (a[4] * a[8] - a[5] * a[7]) * d,
        (a[2] * a[7] - a[1] * a[8]) * d,
        (a[1] * a[5] - a[2] * a[4]) * d,
        (a[5] * a[6] - a[3] * a[8]) * d,
        (a[0] * a[8] - a[2] * a[6]) * d,
        (a[2] * a[3] - a[0] * a[5]) * d,
        (a[3] * a[7] - a[4] * a[6]) * d,
        (a[1] * a[6] - a[0] * a[7]) * d,
        (a[0] * a[4] - a[1] * a[3]) * d,
    ]
    .map(|v| v as f32);
    let t = mat33_apply(&inv, m.t[0], m.t[1], m.t[2]);
    Affine { a: inv, t: [-t[0], -t[1], -t[2]] }
}

/// The uniform scale an affine carries: the length of its first column.
pub fn affine_scale(m: &Affine) -> f64 {
    hypot3(m.a[0] as f64, m.a[3] as f64, m.a[6] as f64)
}

/// The rotation with its scale divided out, the translation kept.
pub fn affine_ortho_normalize(m: &Affine) -> Affine {
    let s = affine_scale(m);
    let s = if s == 0.0 || s.is_nan() { 1.0 } else { s };
    Affine { a: m.a.map(|v| (v as f64 / s) as f32), t: m.t }
}

/// A file transform ({rotation, translation, scale}) as an affine.
pub fn affine_of_world(w: &World) -> Affine {
    affine_of(&w.rotation, w.translation, w.scale)
}

/// The composed transform of any node in the file, root to node. The emitter may sit anywhere relative to the
/// particle geometry, so it is found through a parent map (the last listing parent wins).
pub fn node_world_transform(nif: &Nif, r: Ref) -> World {
    let mut parents: HashMap<Ref, Ref> = HashMap::new();
    for (i, rec) in nif.records.iter().enumerate() {
        for &c in rec.children() {
            if c >= 0 {
                parents.insert(c, i as Ref);
            }
        }
    }
    let mut chain = vec![];
    let mut seen = HashSet::new();
    let mut cur = Some(r);
    while let Some(c) = cur.filter(|&c| c >= 0 && !seen.contains(&c)) {
        seen.insert(c);
        let Some(x) = nif.get(c).and_then(|rec| rec.xform()) else { break };
        chain.push(x);
        cur = parents.get(&c).copied();
    }
    chain.iter().rev().fold(WORLD_IDENTITY, |w, x| compose(&w, x))
}

// ---- the descriptor --------------------------------------------------------------------------------------------

/// A controller's clock terms, as `controller_time` takes them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Timing {
    pub frequency: f32,
    pub phase: f32,
    #[serde(rename = "startTime")]
    pub start_time: f32,
    #[serde(rename = "stopTime")]
    pub stop_time: f32,
    pub extrapolation: u16,
}

impl Timing {
    pub fn of(c: &crate::nif::TimeController) -> Timing {
        Timing {
            frequency: c.frequency,
            phase: c.phase,
            start_time: c.start_time,
            stop_time: c.stop_time,
            extrapolation: c.flags & 0x6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InitialParticle {
    pub velocity: [f32; 3],
    pub age: f32,
    #[serde(rename = "lifeSpan")]
    pub life_span: f32,
    pub code: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ParticleController {
    #[serde(rename = "type")]
    pub kind: String,
    pub flags: u16,
    #[serde(flatten)]
    pub timing: Timing,
    pub speed: f32,
    #[serde(rename = "speedVariation")]
    pub speed_variation: f32,
    pub declination: f32,
    #[serde(rename = "declinationVariation")]
    pub declination_variation: f32,
    #[serde(rename = "planarAngle")]
    pub planar_angle: f32,
    #[serde(rename = "planarAngleVariation")]
    pub planar_angle_variation: f32,
    #[serde(rename = "initialColor")]
    pub initial_color: [f32; 4],
    #[serde(rename = "initialSize")]
    pub initial_size: f32,
    #[serde(rename = "emitStart")]
    pub emit_start: f32,
    #[serde(rename = "emitStop")]
    pub emit_stop: f32,
    #[serde(rename = "birthRate")]
    pub birth_rate: f32,
    pub lifetime: f32,
    #[serde(rename = "lifetimeVariation")]
    pub lifetime_variation: f32,
    #[serde(rename = "emitFlags")]
    pub emit_flags: u8,
    #[serde(rename = "emitterDimensions")]
    pub emitter_dimensions: [f32; 3],
    #[serde(rename = "bspFlags")]
    pub bsp_flags: u16,
    pub particles: Vec<InitialParticle>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EmitterDesc {
    #[serde(rename = "ref")]
    pub node: Ref,
    pub world: World,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ParticleData {
    #[serde(rename = "numParticles")]
    pub num_particles: usize,
    #[serde(rename = "numActive")]
    pub num_active: u16,
    pub vertices: Option<Vec<f32>>,
    pub sizes: Option<Vec<f32>>,
    pub radius: f32,
}

/// A colour key as the descriptor carries it: absent tangents are null.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ColorKey {
    pub time: f32,
    pub value: Vec<f32>,
    #[serde(rename = "inTan")]
    pub in_tan: Option<Vec<f32>>,
    #[serde(rename = "outTan")]
    pub out_tan: Option<Vec<f32>>,
    pub tbc: Option<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Modifier {
    GrowFade {
        grow: f32,
        fade: f32,
    },
    Gravity {
        decay: f32,
        force: f32,
        #[serde(rename = "fieldType")]
        field_type: u32,
        position: [f32; 3],
        direction: [f32; 3],
    },
    Color {
        keys: Vec<ColorKey>,
        interpolation: u32,
        /// The same keys as the sampler takes them.
        #[serde(skip)]
        group: KeyGroup,
    },
    Bomb {
        unsupported: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Collider {
    Planar {
        bounce: f32,
        height: f32,
        width: f32,
        position: [f32; 3],
        #[serde(rename = "xVector")]
        x_vector: [f32; 3],
        #[serde(rename = "yVector")]
        y_vector: [f32; 3],
        normal: [f32; 3],
        constant: f32,
    },
    Spherical {
        bounce: f32,
        radius: f32,
        position: [f32; 3],
    },
}

/// One particle system, read once: the controller's terms, the emitter's frame, the modifier chain, the
/// colliders, the file's own particles and the material.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ParticleDesc {
    pub kind: &'static str,
    pub name: String,
    /// The particle geometry's record.
    #[serde(rename = "ref")]
    pub shape: Ref,
    /// The particle node's frame in the file: the particles' space under the relative frame.
    pub world: World,
    #[serde(rename = "localSpace")]
    pub local_space: bool,
    #[serde(rename = "autoPlay")]
    pub auto_play: bool,
    pub controller: ParticleController,
    pub emitter: Option<EmitterDesc>,
    pub data: ParticleData,
    pub modifiers: Vec<Modifier>,
    pub colliders: Vec<Collider>,
    pub material: Material,
}

/// The records of a `next` chain from `first`, stopping at a missing record or a loop.
fn chain_of(nif: &Nif, first: Ref) -> Vec<Ref> {
    let mut out = vec![];
    let mut seen = HashSet::new();
    let mut r = first;
    while r >= 0 && seen.insert(r) {
        let Some(rec) = nif.get(r) else { break };
        out.push(r);
        r = rec.next().unwrap_or(-1);
    }
    out
}

fn vec_of(v: &KeyValue) -> Vec<f32> {
    match v {
        KeyValue::Scalar(s) => vec![*s],
        KeyValue::Vector(v) => v.clone(),
    }
}

/// One particle system's descriptor from the bundle the flattener sinks; None when the geometry has no active
/// particle controller (the last active one on the chain wins).
pub fn particle_system_of(nif: &Nif, bundle: &EffectBundle) -> Option<ParticleDesc> {
    let rec = nif.get(bundle.shape)?;
    let Body::Shape(shape) = &rec.body else { return None };
    let ctrl = chain_of(nif, shape.av.net.controller)
        .into_iter()
        .filter_map(|r| match &nif.get(r)?.body {
            Body::ParticleSystem(c) => Some((nif.get(r)?.kind.clone(), c)),
            _ => None,
        })
        .rfind(|(_, c)| c.ctl.flags & CONTROLLER_FLAG_ACTIVE != 0);
    let (ctrl_kind, ctrl) = ctrl?;
    let data = nif.get(shape.data);
    // The particle colour is the vertex colour: resolved as though the geometry had vertex colours.
    let material = resolve_material(nif, &bundle.props, true);
    let mut modifiers = vec![];
    for r in chain_of(nif, ctrl.particle_modifier) {
        match &nif.get(r).unwrap().body {
            Body::GrowFade(m) => modifiers.push(Modifier::GrowFade { grow: m.grow, fade: m.fade }),
            Body::Gravity(m) => modifiers.push(Modifier::Gravity {
                decay: m.decay,
                force: m.force,
                field_type: m.field_type,
                position: m.position,
                direction: m.direction,
            }),
            Body::ColorModifier(m) => {
                if let Some(Body::KeyData(cd)) = nif.get(m.color_data).map(|r| &r.body) {
                    if !cd.data.keys.is_empty() {
                        let keys = cd
                            .data
                            .keys
                            .iter()
                            .map(|k| ColorKey {
                                time: k.time,
                                value: vec_of(&k.value),
                                in_tan: k.in_tan.as_ref().map(vec_of),
                                out_tan: k.out_tan.as_ref().map(vec_of),
                                tbc: k.tbc,
                            })
                            .collect();
                        modifiers.push(Modifier::Color { keys, interpolation: cd.data.kind, group: cd.data.clone() });
                    }
                }
            }
            Body::Bomb(_) => modifiers.push(Modifier::Bomb { unsupported: true }),
            _ => {} // NiParticleRotation is unused by the reference
        }
    }
    let mut colliders = vec![];
    for r in chain_of(nif, ctrl.particle_collider) {
        match &nif.get(r).unwrap().body {
            Body::PlanarCollider(c) => colliders.push(Collider::Planar {
                bounce: c.bounce,
                height: c.height,
                width: c.width,
                position: c.position,
                x_vector: c.x_vector,
                y_vector: c.y_vector,
                normal: c.plane.normal,
                constant: c.plane.constant,
            }),
            Body::SphericalCollider(c) => {
                colliders.push(Collider::Spherical { bounce: c.bounce, radius: c.radius, position: c.position })
            }
            _ => {}
        }
    }
    let emitter =
        (ctrl.emitter >= 0).then(|| EmitterDesc { node: ctrl.emitter, world: node_world_transform(nif, ctrl.emitter) });
    let pdata = match data.map(|d| &d.body) {
        Some(Body::ParticlesData(d)) => {
            Some((d.num_particles as usize, d.num_active, &d.geom, d.sizes.clone(), d.particle_radius))
        }
        Some(Body::TriShapeData(d)) => Some((0, 0, &d.geom, None, 0.0)),
        Some(Body::TriStripsData(d)) => Some((0, 0, &d.geom, None, 0.0)),
        Some(Body::LinesData(d)) => Some((0, 0, &d.geom, None, 0.0)),
        _ => None,
    };
    let declared = pdata.as_ref().map_or(0, |p| p.0);
    let num_particles = if declared > 0 { declared } else { ctrl.particles.len() };
    let data = match pdata {
        Some((_, num_active, geom, sizes, radius)) => {
            ParticleData { num_particles, num_active, vertices: geom.vertices.clone(), sizes, radius }
        }
        None => ParticleData { num_particles, num_active: 0, vertices: None, sizes: None, radius: 0.0 },
    };
    Some(ParticleDesc {
        kind: "particles",
        name: rec.name().to_string(),
        shape: bundle.shape,
        world: bundle.world,
        local_space: bundle.anim_flags & PARTICLE_FLAG_LOCAL_SPACE != 0,
        auto_play: bundle.anim_flags & PARTICLE_FLAG_AUTOPLAY != 0,
        controller: ParticleController {
            kind: ctrl_kind.clone(),
            flags: ctrl.ctl.flags,
            timing: Timing::of(&ctrl.ctl),
            speed: ctrl.speed,
            speed_variation: ctrl.speed_variation,
            declination: ctrl.declination,
            declination_variation: ctrl.declination_variation,
            planar_angle: ctrl.planar_angle,
            planar_angle_variation: ctrl.planar_angle_variation,
            initial_color: ctrl.initial_color,
            initial_size: ctrl.initial_size,
            emit_start: ctrl.emit_start_time,
            emit_stop: ctrl.emit_stop_time,
            birth_rate: ctrl.birth_rate,
            lifetime: ctrl.lifetime,
            lifetime_variation: ctrl.lifetime_variation,
            emit_flags: ctrl.use_birth_rate,
            emitter_dimensions: ctrl.emitter_dimensions,
            bsp_flags: if ctrl_kind == "NiBSPArrayController" {
                ctrl.ctl.flags & (BSP_AT_NODE | BSP_AT_VERTEX)
            } else {
                0
            },
            particles: ctrl
                .particles
                .iter()
                .map(|p| InitialParticle { velocity: p.velocity, age: p.age, life_span: p.life_span, code: p.code })
                .collect(),
        },
        emitter,
        data,
        modifiers,
        colliders,
        material,
    })
}

/// Every particle system in a file, through the flattener's own walk.
pub fn particle_systems_of(nif: &Nif, opts: &FlattenOpts) -> Result<Vec<ParticleDesc>, String> {
    let (_, effects) = flatten_nif(nif, opts)?;
    Ok(effects.iter().filter_map(|b| particle_system_of(nif, b)).collect())
}

// ---- the running system ----------------------------------------------------------------------------------------

/// ControllerFunction::calculate: the controller's own clock over the caller's.
pub fn controller_time(c: &Timing, value: f64) -> f64 {
    let (start, stop) = (c.start_time as f64, c.stop_time as f64);
    let time = c.frequency as f64 * value + c.phase as f64;
    if time >= start && time <= stop {
        return time;
    }
    let delta = stop - start;
    match c.extrapolation {
        extrapolation::CYCLE => {
            if delta <= 0.0 {
                return start;
            }
            let cycles = (time - start) / delta;
            start + (cycles - cycles.floor()) * delta
        }
        extrapolation::REVERSE => {
            if delta <= 0.0 {
                return start;
            }
            let cycles = (time - start) / delta;
            let remainder = (cycles - cycles.floor()) * delta;
            if cycles.floor().abs() % 2.0 == 0.0 {
                start + remainder
            } else {
                stop - remainder
            }
        }
        _ => js_min(stop, js_max(start, time)),
    }
}

/// A colour key list at a time; (1, 1, 1, 1) with no keys.
pub fn interp_color_key(group: &KeyGroup, time: f64) -> [f64; 4] {
    match sample_key_group(group, 4, time) {
        Some(v) => [v[0], v[1], v[2], v[3]],
        None => [1.0; 4],
    }
}

/// `(Quat(vdir, Y) * Quat(hdir, Z)) * (0, 0, 1)`: +Z turned about Y by the vertical angle, then about Z.
pub fn shoot_direction(hdir: f64, vdir: f64) -> [f64; 3] {
    let (x1, y1, z1) = (v8math::sin(vdir), 0.0, v8math::cos(vdir));
    let (ch, sh) = (v8math::cos(hdir), v8math::sin(hdir));
    [x1 * ch - y1 * sh, x1 * sh + y1 * ch, z1]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let l = hypot3(v[0], v[1], v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}
fn f64s(v: &[f32; 3]) -> [f64; 3] {
    v.map(|x| x as f64)
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// PlanarCollider::operate: the reflected velocity, or None when the particle does not cross the plane inside its
/// bounds this step. The plane is `Plane(-normal, distance)`.
pub fn planar_collide(col: &Collider, pos: [f64; 3], vel: [f64; 3], dt: f64) -> Option<[f64; 3]> {
    let Collider::Planar { bounce, height, width, position, x_vector, y_vector, normal, constant } = col else {
        return None;
    };
    let n = [-(normal[0] as f64), -(normal[1] as f64), -(normal[2] as f64)];
    let dist = n[0] * pos[0] + n[1] * pos[1] + n[2] * pos[2] + *constant as f64;
    let vel_dot = vel[0] * n[0] + vel[1] * n[1] + vel[2] * n[2];
    if dist * vel_dot >= 0.0 {
        return None;
    }
    let next = dist + vel_dot * dt;
    if dist * next > 0.0 {
        return None;
    }
    let p = f64s(position);
    let rel = [pos[0] - p[0], pos[1] - p[1], pos[2] - p[2]];
    let xd = dot(rel, f64s(x_vector));
    let yd = dot(rel, f64s(y_vector));
    // The extent components are swapped on purpose, as the reference has them.
    let (w, h) = (*width as f64, *height as f64);
    if -w * 0.5 > xd || w * 0.5 < xd || -h * 0.5 > yd || h * 0.5 < yd {
        return None;
    }
    let k = 2.0 * vel_dot;
    let b = *bounce as f64;
    Some([(vel[0] - n[0] * k) * b, (vel[1] - n[1] * k) * b, (vel[2] - n[2] * k) * b])
}

/// SphericalCollider::operate.
pub fn spherical_collide(col: &Collider, pos: [f64; 3], vel: [f64; 3], dt: f64) -> Option<[f64; 3]> {
    let Collider::Spherical { bounce, radius, position } = col else { return None };
    let c = f64s(position);
    let cent = [pos[0] - c[0], pos[1] - c[1], pos[2] - c[2]];
    let r = *radius as f64;
    let r2 = r * r;
    let c2 = cent[0] * cent[0] + cent[1] * cent[1] + cent[2] * cent[2];
    let inside = c2 <= r2;
    let cv = cent[0] * vel[0] + cent[1] * vel[1] + cent[2] * vel[2];
    if !inside && cv >= 0.0 {
        return None;
    }
    let v2 = vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2];
    if v2 == 0.0 {
        return None;
    }
    let b = -cv / v2;
    let u = [cent[0] + vel[0] * b, cent[1] + vel[1] * b, cent[2] + vel[2] * b];
    let u2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
    if !inside && u2 >= r2 {
        return None;
    }
    let d = (r2 - u2) / v2;
    let k = if inside { d.sqrt() + b } else { b - d.sqrt() };
    if k >= dt {
        return None;
    }
    let contact = [pos[0] + vel[0] * k, pos[1] + vel[1] * k, pos[2] + vel[2] * k];
    let n = normalize([contact[0] - c[0], contact[1] - c[1], contact[2] - c[2]]);
    let d = dot(vel, n);
    let bo = *bounce as f64;
    Some([(vel[0] - n[0] * 2.0 * d) * bo, (vel[1] - n[1] * 2.0 * d) * bo, (vel[2] - n[2] * 2.0 * d) * bo])
}

/// One live particle.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Particle {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub age: f64,
    pub life: f64,
    pub size: f64,
    pub color: [f64; 3],
    #[serde(rename = "colorA")]
    pub color_a: f64,
    pub alpha: f64,
}

/// A billboard as osgParticle draws it: centre, half-extent, colour, and the alpha the colour's a is multiplied by.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Quad {
    pub pos: [f64; 3],
    pub size: f64,
    pub color: [f64; 3],
    pub alpha: f64,
}

/// The system, running.
#[derive(Clone, Debug)]
pub struct ParticleSystem<'a> {
    pub desc: &'a ParticleDesc,
    pub particles: Vec<Particle>,
    pub quota: usize,
    pub rate: f64,
    pub emitter_to_ps: Affine,
    pub frozen: bool,
    pub enabled: bool,
    pub unsupported: Option<&'static str>,
    carry: f64,
    min_speed: f64,
    max_speed: f64,
    hdim: [f64; 3],
}

impl<'a> ParticleSystem<'a> {
    pub fn new(desc: &'a ParticleDesc) -> Self {
        let c = &desc.controller;
        let quota = desc.data.num_particles;
        let unsupported = (c.bsp_flags & BSP_AT_VERTEX != 0)
            .then_some("NiBSPArrayController emits at a target\u{2019}s vertices, which this port does not draw");
        let (lifetime, lifetime_var) = (c.lifetime as f64, c.lifetime_variation as f64);
        let rate = if c.emit_flags & EMIT_FLAG_NO_AUTO_ADJUST != 0 {
            c.birth_rate as f64
        } else if lifetime == 0.0 && lifetime_var == 0.0 {
            0.0
        } else {
            c.particles.len() as f64 / (lifetime + lifetime_var / 2.0)
        };
        let (speed, speed_var) = (c.speed as f64, c.speed_variation as f64);
        let dims = f64s(&c.emitter_dimensions);
        let ps_world = affine_of_world(&desc.world);
        let emitter_to_ps = match &desc.emitter {
            Some(e) => affine_ortho_normalize(&affine_mul(&affine_inverse(&ps_world), &affine_of_world(&e.world))),
            None => AFFINE_IDENTITY,
        };
        let mut particles = vec![];
        let d = &desc.data;
        if let Some(verts) = &d.vertices {
            let colour = c.initial_color.map(|v| v as f64);
            for (i, p) in c.particles.iter().enumerate() {
                if i >= d.num_active as usize {
                    break;
                }
                let code = p.code as usize;
                if p.life_span <= 0.0 || code * 3 + 2 >= verts.len() {
                    continue;
                }
                if particles.len() >= quota {
                    break;
                }
                let mut size = c.initial_size as f64;
                if let Some(s) = d.sizes.as_ref().filter(|s| code < s.len()) {
                    size *= s[code] as f64;
                }
                particles.push(Particle {
                    pos: [verts[code * 3] as f64, verts[code * 3 + 1] as f64, verts[code * 3 + 2] as f64],
                    vel: f64s(&p.velocity),
                    age: js_max(0.0, p.age as f64),
                    life: p.life_span as f64,
                    size,
                    color: [colour[0], colour[1], colour[2]],
                    color_a: colour[3],
                    alpha: 1.0,
                });
            }
        }
        ParticleSystem {
            desc,
            particles,
            quota,
            rate,
            emitter_to_ps,
            // a node without AutoPlay starts frozen
            frozen: !desc.auto_play,
            enabled: true,
            unsupported,
            carry: 0.0,
            min_speed: speed - speed_var * 0.5,
            max_speed: speed + speed_var * 0.5,
            hdim: [dims[0] / 2.0, dims[1] / 2.0, dims[2] / 2.0],
        }
    }

    /// ConstantRateCounter::numParticlesToCreate.
    fn count(&mut self, dt: f64) -> usize {
        let v = dt * self.rate;
        let mut n = v.trunc();
        self.carry += v - n;
        if self.carry > 1.0 {
            n += 1.0;
            self.carry -= 1.0;
        }
        if n > 0.0 {
            n as usize
        } else {
            0
        }
    }

    /// The emitter's counter, box placer and shooter, then the emitter's frame, then `frame` when the particles are
    /// kept outside the node's space.
    fn emit(&mut self, dt: f64, frame: Option<&Affine>, e_to_ps: &Affine, rolls: &mut dyn FnMut() -> f64) {
        if !self.enabled || self.frozen {
            return;
        }
        let c = &self.desc.controller;
        let n = self.count(dt);
        let colour = c.initial_color.map(|v| v as f64);
        let mut i = 0;
        while i < n && self.particles.len() < self.quota {
            let x = (2.0 * rolls() - 1.0) * self.hdim[0];
            let y = (2.0 * rolls() - 1.0) * self.hdim[1];
            let z = (2.0 * rolls() - 1.0) * self.hdim[2];
            let hdir = c.planar_angle as f64 + c.planar_angle_variation as f64 * (2.0 * rolls() - 1.0);
            let vdir = c.declination as f64 + c.declination_variation as f64 * (2.0 * rolls() - 1.0);
            let dir = shoot_direction(hdir, vdir);
            let speed = self.min_speed + (self.max_speed - self.min_speed) * rolls();
            let life = js_max(f64::EPSILON, c.lifetime as f64 + c.lifetime_variation as f64 * rolls());
            let mut pos = affine_apply(e_to_ps, x, y, z);
            let mut vel = affine_rotate(e_to_ps, dir[0] * speed, dir[1] * speed, dir[2] * speed);
            if let Some(f) = frame {
                pos = affine_apply(f, pos[0], pos[1], pos[2]);
                vel = affine_rotate(f, vel[0], vel[1], vel[2]);
            }
            self.particles.push(Particle {
                pos,
                vel,
                age: 0.0,
                life,
                size: c.initial_size as f64,
                color: [colour[0], colour[1], colour[2]],
                color_a: colour[3],
                alpha: 1.0,
            });
            i += 1;
        }
    }

    /// Every operator over every live particle: the modifiers in chain order, the colliders after them.
    fn operate(&mut self, dt: f64, frame: Option<&Affine>) {
        let desc = self.desc;
        let c = &desc.controller;
        let inv = frame.map(affine_inverse);
        let grow_fade = desc.modifiers.iter().find_map(|m| match m {
            Modifier::GrowFade { grow, fade } => Some((*grow as f64, *fade as f64)),
            _ => None,
        });
        let colour = desc.modifiers.iter().find_map(|m| match m {
            Modifier::Color { group, .. } => Some(group),
            _ => None,
        });
        let to_q = |p: [f64; 3]| inv.as_ref().map_or(p, |i| affine_apply(i, p[0], p[1], p[2]));
        let turn = |v: [f64; 3]| frame.map_or(v, |f| affine_rotate(f, v[0], v[1], v[2]));
        for p in &mut self.particles {
            if let Some((grow, fade)) = grow_fade {
                // off the default size, not the particle's own
                let mut size = c.initial_size as f64;
                if p.age < grow && grow != 0.0 {
                    size *= p.age / grow;
                }
                if p.life - p.age < fade && fade != 0.0 {
                    size *= (p.life - p.age) / fade;
                }
                p.size = size;
            }
            if let Some(group) = colour {
                let k = interp_color_key(group, p.age / p.life);
                p.color = [k[0], k[1], k[2]];
                p.color_a = 1.0;
                p.alpha = k[3];
            }
            for m in &desc.modifiers {
                let Modifier::Gravity { decay, force, field_type, position, direction } = m else { continue };
                let pos = f64s(position);
                let dir = normalize(f64s(direction));
                let decay = *decay as f64;
                // the field is authored in the particle node's space
                let q = to_q(p.pos);
                let w = if *field_type == FORCE_WIND {
                    let mut dec = 1.0;
                    if decay != 0.0 {
                        let dist =
                            (dir[0] * (q[0] - pos[0]) + dir[1] * (q[1] - pos[1]) + dir[2] * (q[2] - pos[2])).abs();
                        dec = v8math::exp(-decay * dist);
                    }
                    let k = *force as f64 * dt * dec * GRAVITY_MAGIC;
                    let w = turn(dir);
                    [w[0] * k, w[1] * k, w[2] * k]
                } else {
                    let diff = [pos[0] - q[0], pos[1] - q[1], pos[2] - q[2]];
                    let len = hypot3(diff[0], diff[1], diff[2]);
                    let dec = if decay != 0.0 { v8math::exp(-decay * len) } else { 1.0 };
                    let n = if len > 0.0 { [diff[0] / len, diff[1] / len, diff[2] / len] } else { [0.0; 3] };
                    let k = *force as f64 * dt * dec * GRAVITY_MAGIC;
                    let w = turn(n);
                    [w[0] * k, w[1] * k, w[2] * k]
                };
                p.vel[0] += w[0];
                p.vel[1] += w[1];
                p.vel[2] += w[2];
            }
            for col in &desc.colliders {
                let q = to_q(p.pos);
                let v = inv.as_ref().map_or(p.vel, |i| affine_rotate(i, p.vel[0], p.vel[1], p.vel[2]));
                let r = match col {
                    Collider::Planar { .. } => planar_collide(col, q, v, dt),
                    Collider::Spherical { .. } => spherical_collide(col, q, v, dt),
                };
                if let Some(r) = r {
                    p.vel = turn(r);
                }
            }
        }
    }

    /// Particle::update: the age is judged before it advances, then the position moves.
    fn age(&mut self, dt: f64) {
        for i in (0..self.particles.len()).rev() {
            let p = &mut self.particles[i];
            let x = if p.life > 0.0 { p.age / p.life } else { 0.0 };
            p.age += dt;
            if x > 1.0 {
                self.particles.remove(i);
                continue;
            }
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.pos[2] += p.vel[2] * dt;
        }
    }

    /// One frame. `clock` is the controller's input (None: no source, a frozen system). `frame` is the particle
    /// node's frame in the space world particles are kept in (absolute frame only). `emitter_frame` is the emitter's
    /// frame in the particle node's space this frame, when it moves; None keeps the file's own.
    pub fn update(
        &mut self,
        dt: f64,
        clock: Option<f64>,
        frame: Option<&Affine>,
        emitter_frame: Option<&Affine>,
        rolls: &mut dyn FnMut() -> f64,
    ) {
        let Some(clock) = clock else {
            self.frozen = true;
            return;
        };
        let c = &self.desc.controller;
        let t = controller_time(&c.timing, clock);
        self.frozen = false;
        self.enabled = t >= c.emit_start as f64 && t < c.emit_stop as f64;
        if self.unsupported.is_some() {
            return;
        }
        let e_to_ps = emitter_frame.map_or(self.emitter_to_ps, affine_ortho_normalize);
        self.emit(dt, frame, &e_to_ps, rolls);
        self.operate(dt, frame);
        self.age(dt);
    }

    pub fn quads(&self) -> Vec<Quad> {
        self.particles
            .iter()
            .map(|p| Quad { pos: p.pos, size: p.size, color: p.color, alpha: p.color_a * p.alpha })
            .collect()
    }
}

// ---- the quad stream -------------------------------------------------------------------------------------------

/// Floats per vertex: centre xyz, corner xy, uv, rgba, size.
pub const PARTICLE_FLOATS: usize = 12;
/// Corner and texel of each of a quad's six vertices; the picture's top is v = 0.
pub const PARTICLE_CORNERS: [[f32; 4]; 6] = [
    [-1.0, -1.0, 0.0, 1.0],
    [1.0, -1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0, 0.0],
    [-1.0, -1.0, 0.0, 1.0],
    [1.0, 1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0, 0.0],
];

/// Quads as the vertex stream the renderer's particle program reads (six vertices each). `place` maps a centre into
/// the stream's space, `size_scale` is the uniform scale that trip carries.
pub fn pack_particle_quads(
    quads: &[Quad],
    place: Option<&dyn Fn(f64, f64, f64) -> [f64; 3]>,
    size_scale: f64,
) -> Vec<f32> {
    let mut buf = Vec::with_capacity(quads.len() * 6 * PARTICLE_FLOATS);
    for q in quads {
        let p = place.map_or(q.pos, |f| f(q.pos[0], q.pos[1], q.pos[2]));
        let size = (q.size * size_scale) as f32;
        for [cx, cy, u, v] in PARTICLE_CORNERS {
            buf.extend([p[0] as f32, p[1] as f32, p[2] as f32, cx, cy, u, v]);
            buf.extend([q.color[0] as f32, q.color[1] as f32, q.color[2] as f32, q.alpha as f32, size]);
        }
    }
    buf
}

/// The draw state a particle (or effect) material asks for.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DrawState {
    pub blend: bool,
    #[serde(rename = "srcBlend")]
    pub src_blend: u16,
    #[serde(rename = "dstBlend")]
    pub dst_blend: u16,
    #[serde(rename = "alphaCut")]
    pub alpha_cut: f64,
    #[serde(rename = "depthTest")]
    pub depth_test: bool,
    #[serde(rename = "depthWrite")]
    pub depth_write: bool,
    #[serde(rename = "textureFile")]
    pub texture_file: Option<String>,
    #[serde(rename = "clampMode")]
    pub clamp_mode: u32,
    /// The colour substitutes for the emission: the room's light does not matter.
    pub emissive: bool,
}

pub fn particle_draw_state(m: &Material) -> DrawState {
    DrawState {
        blend: m.alpha_blend,
        src_blend: m.src_blend,
        dst_blend: m.dst_blend,
        alpha_cut: if m.alpha_test { m.alpha_threshold as f64 / 255.0 } else { 0.0 },
        depth_test: m.depth_test,
        depth_write: m.depth_write,
        texture_file: m.texture_file.clone(),
        clamp_mode: m.clamp_mode,
        emissive: m.vertex_color_mode == vertex_color_mode::EMISSION || m.emissive.iter().any(|&v| v > 0.0),
    }
}

/// A colour key list as the sampler takes it, from descriptor keys (for callers building one by hand).
pub fn color_group(keys: &[ColorKey], interpolation: u32) -> KeyGroup {
    let kv = |v: &Vec<f32>| KeyValue::Vector(v.clone());
    KeyGroup {
        kind: interpolation,
        keys: keys
            .iter()
            .map(|k| Key {
                time: k.time,
                value: kv(&k.value),
                in_tan: k.in_tan.as_ref().map(kv),
                out_tan: k.out_tan.as_ref().map(kv),
                tbc: k.tbc,
            })
            .collect(),
    }
}
