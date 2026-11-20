//! What moves under and round the body: a mover's meet with it (src/player/moverBody.js, driven as
//! src/world/actionSystem.js stands a mover), the gate that withholds a late solid from a body it would close on
//! (src/player/lateSolid.js), and the hands-full carry's step (src/player/carryStep.js). The 4x4 maths is
//! src/world/mat4.js's and tapRay.js's, on singles as their `Float32Array`s keep them.

use crate::collider::{Collider, SKIN};
use crate::jsmath::{ceil, cos, hypot3, max, min, sin};
use crate::motor::{PlayerMotor, CAPSULE_HEIGHT, CAPSULE_RADIUS};

/// A column-major 4x4, as mat4.js keeps it.
pub type Mat4 = [f32; 16];

/// The identity.
pub const IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// A matrix as the collider takes it.
pub fn widen(m: &Mat4) -> [f64; 16] {
    m.map(|v| v as f64)
}

/// mat4.js multiply: a * b.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0f64;
            for k in 0..4 {
                sum += a[k * 4 + row] as f64 * b[col * 4 + k] as f64;
            }
            r[col * 4 + row] = sum as f32;
        }
    }
    r
}

/// mat4.js trs: translation * rotation (degrees, Unity's Ry * Rx * Rz), unit scale.
pub fn trs(tx: f64, ty: f64, tz: f64, rx_deg: f64, ry_deg: f64, rz_deg: f64) -> Mat4 {
    let d2r = std::f64::consts::PI / 180.0;
    let (rx, ry, rz) = (rx_deg * d2r, ry_deg * d2r, rz_deg * d2r);
    let (cx, sxn) = (cos(rx), sin(rx));
    let (cy, syn) = (cos(ry), sin(ry));
    let (cz, szn) = (cos(rz), sin(rz));
    let r00 = cy * cz + syn * sxn * szn;
    let r01 = -cy * szn + syn * sxn * cz;
    let r02 = syn * cx;
    let r10 = cx * szn;
    let r11 = cx * cz;
    let r12 = -sxn;
    let r20 = -syn * cz + cy * sxn * szn;
    let r21 = syn * szn + cy * sxn * cz;
    let r22 = cy * cx;
    [
        r00 as f32, r10 as f32, r20 as f32, 0.0, r01 as f32, r11 as f32, r21 as f32, 0.0,
        r02 as f32, r12 as f32, r22 as f32, 0.0, tx as f32, ty as f32, tz as f32, 1.0,
    ]
}

/// tapRay.js invert4, or None for a singular matrix.
pub fn invert4(m: &Mat4) -> Option<Mat4> {
    let a = m.map(|v| v as f64);
    let (a00, a01, a02, a03) = (a[0], a[1], a[2], a[3]);
    let (a10, a11, a12, a13) = (a[4], a[5], a[6], a[7]);
    let (a20, a21, a22, a23) = (a[8], a[9], a[10], a[11]);
    let (a30, a31, a32, a33) = (a[12], a[13], a[14], a[15]);
    let b00 = a00 * a11 - a01 * a10;
    let b01 = a00 * a12 - a02 * a10;
    let b02 = a00 * a13 - a03 * a10;
    let b03 = a01 * a12 - a02 * a11;
    let b04 = a01 * a13 - a03 * a11;
    let b05 = a02 * a13 - a03 * a12;
    let b06 = a20 * a31 - a21 * a30;
    let b07 = a20 * a32 - a22 * a30;
    let b08 = a20 * a33 - a23 * a30;
    let b09 = a21 * a32 - a22 * a31;
    let b10 = a21 * a33 - a23 * a31;
    let b11 = a22 * a33 - a23 * a32;
    let mut det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    det = 1.0 / det;
    let o = [
        (a11 * b11 - a12 * b10 + a13 * b09) * det,
        (a02 * b10 - a01 * b11 - a03 * b09) * det,
        (a31 * b05 - a32 * b04 + a33 * b03) * det,
        (a22 * b04 - a21 * b05 - a23 * b03) * det,
        (a12 * b08 - a10 * b11 - a13 * b07) * det,
        (a00 * b11 - a02 * b08 + a03 * b07) * det,
        (a32 * b02 - a30 * b05 - a33 * b01) * det,
        (a20 * b05 - a22 * b02 + a23 * b01) * det,
        (a10 * b10 - a11 * b08 + a13 * b06) * det,
        (a01 * b08 - a00 * b10 - a03 * b06) * det,
        (a30 * b04 - a31 * b02 + a33 * b00) * det,
        (a21 * b02 - a20 * b04 - a23 * b00) * det,
        (a11 * b07 - a10 * b09 - a12 * b06) * det,
        (a00 * b09 - a01 * b07 + a02 * b06) * det,
        (a31 * b01 - a30 * b03 - a32 * b00) * det,
        (a20 * b03 - a21 * b01 + a22 * b00) * det,
    ];
    Some(o.map(|v| v as f32))
}

/// mat4.js transformPoint.
pub fn transform_point(m: &Mat4, x: f64, y: f64, z: f64) -> [f64; 3] {
    let m = m.map(|v| v as f64);
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

/// How deep a mover's face may stand inside the body's capsule before it presses it, m.
pub const MOVER_PRESS: f64 = 1e-3;
/// The farthest one meet carries the body, m.
pub const MOVER_STEP: f64 = CAPSULE_RADIUS / 2.0;
/// The most meets one frame's step is taken in.
pub const MOVER_STEPS_MAX: f64 = 16.0;

fn feet_of(body: &PlayerMotor) -> [f64; 3] {
    body.pos.map(|v| v as f64)
}

fn centre_of(body: &PlayerMotor) -> [f64; 3] {
    let p = feet_of(body);
    [p[0], p[1] + body.height() / 2.0, p[2]]
}

/// moverPresses: whether the mover's bucket, where it stands now, presses the body's capsule.
pub fn mover_presses(collider: &Collider, key: &str, body: &PlayerMotor) -> bool {
    let Some(b) = collider.bucket_of(key) else {
        return false;
    };
    collider
        .capsule_contact(feet_of(body), body.height(), -MOVER_PRESS, Some(b))
        .is_some()
}

/// carriedBy: how far the mover carries the point `p` going from pose `m0` to pose `m1`.
pub fn carried_by(m0: &Mat4, m1: &Mat4, p: [f64; 3]) -> [f64; 3] {
    let Some(inv) = invert4(m0) else {
        return [0.0; 3];
    };
    let l = transform_point(&inv, p[0], p[1], p[2]);
    let q = transform_point(m1, l[0], l[1], l[2]);
    [q[0] - p[0], q[1] - p[1], q[2] - p[2]]
}

fn ground_is(collider: &Collider, body: &PlayerMotor, key: &str) -> bool {
    body.ground_key.is_some_and(|g| collider.key(g) == key)
}

/// moverSteps: how many meets the step from `m0` to `m1` (its bucket stood at `m1`) is taken in.
pub fn mover_steps(
    collider: &Collider,
    key: &str,
    m0: &Mat4,
    m1: &Mat4,
    body: &PlayerMotor,
) -> usize {
    let d = carried_by(m0, m1, centre_of(body));
    let travel = hypot3(d[0], d[1], d[2]);
    let reaches = collider.bucket_of(key).is_some_and(|b| {
        collider
            .capsule_contact(feet_of(body), body.height(), travel, Some(b))
            .is_some()
    });
    if !ground_is(collider, body, key) && !reaches {
        return 0;
    }
    min(MOVER_STEPS_MAX, max(1.0, ceil(travel / MOVER_STEP))) as usize
}

/// meetBody: the mover `key` stood at `m1` from `m0`, the body on it or pressed by it carried by its motion at the
/// body's centre through everything but the mover. `place(collider, m)` stands its bucket at a pose (None takes it
/// away). Answers whether the pose stands: false when it still presses the body after the carry and did not at `m0`.
pub fn meet_body(
    collider: &mut Collider,
    key: &str,
    m0: &Mat4,
    m1: &Mat4,
    body: &mut PlayerMotor,
    place: &mut dyn FnMut(&mut Collider, Option<&Mat4>),
) -> bool {
    if !ground_is(collider, body, key) && !mover_presses(collider, key, body) {
        return true;
    }
    place(collider, Some(m0));
    let before = mover_presses(collider, key, body);
    let want = carried_by(m0, m1, centre_of(body));
    let mut to = feet_of(body);
    place(collider, None);
    collider.move_feet(&mut to, want[0], want[1], want[2], body.height(), false);
    let p = feet_of(body);
    body.carry_by(collider, to[0] - p[0], to[1] - p[1], to[2] - p[2]);
    place(collider, Some(m1));
    before || !mover_presses(collider, key, body)
}

/// An action object that moves (actionSystem.js's `action` kind): its mesh, its rest pose and its Move's
/// translation and rotation (degrees), at tween `t`.
#[derive(Clone, Debug)]
pub struct Mover {
    pub key: String,
    pub positions: Vec<f64>,
    pub indices: Vec<usize>,
    pub base: Mat4,
    pub translation: [f64; 3],
    pub rotation: [f64; 3],
    pub t: f64,
    pub matrix: Mat4,
}

impl Mover {
    /// actionSystem.js _applyMatrix (a mover, not a door): the pose at `t`.
    pub fn apply_matrix(&mut self) {
        let p = self.t;
        let (tr, ro) = (self.translation, self.rotation);
        let translate = trs(tr[0] * p, tr[1] * p, tr[2] * p, 0.0, 0.0, 0.0);
        let rotate = trs(0.0, 0.0, 0.0, ro[0] * p, ro[1] * p, ro[2] * p);
        self.matrix = multiply(&translate, &multiply(&self.base, &rotate));
    }

    /// standBucket: the bucket stood at a pose, or taken away.
    pub fn place(&self, collider: &mut Collider, m: Option<&Mat4>) {
        let m = m.map(widen);
        collider.restand(&self.key, &self.positions, &self.indices, m.as_ref());
    }

    /// actionSystem.js update's step of one tween: `t` moved `dir` (1 or -1) by `dt` over `duration`, clamped to
    /// 0..1, the pose applied and the bucket stood there, meeting the body. Answers whether the tween reached its end.
    pub fn tween(
        &mut self,
        collider: &mut Collider,
        dt: f64,
        dir: f64,
        duration: f64,
        body: Option<&mut PlayerMotor>,
    ) -> bool {
        let (t0, m0) = (self.t, self.matrix);
        self.t = max(
            0.0,
            min(
                1.0,
                self.t
                    + if duration > 0.0 {
                        (dir * dt) / duration
                    } else {
                        dir
                    },
            ),
        );
        self.apply_matrix();
        self.stand(collider, t0, m0, body);
        if dir > 0.0 {
            self.t >= 1.0
        } else {
            self.t <= 0.0
        }
    }

    /// actionSystem.js _standMover: the bucket stood at the new pose and the body met in MOVER_STEP pieces; a body
    /// the carry cannot clear holds the mover at the last pose that closed on nobody.
    pub fn stand(
        &mut self,
        collider: &mut Collider,
        t0: f64,
        m0: Mat4,
        body: Option<&mut PlayerMotor>,
    ) {
        let me = self.clone();
        let mut place = |c: &mut Collider, m: Option<&Mat4>| me.place(c, m);
        place(collider, Some(&self.matrix));
        let Some(body) = body else {
            return;
        };
        let (t1, m1) = (self.t, self.matrix);
        let n = mover_steps(collider, &self.key, &m0, &m1, body);
        let (mut t, mut m) = (t0, m0);
        for k in 1..=n {
            self.t = if k == n {
                t1
            } else {
                t0 + ((t1 - t0) * k as f64) / n as f64
            };
            if k < n {
                self.apply_matrix();
                place(collider, Some(&self.matrix));
            } else if n > 1 {
                self.matrix = m1;
                place(collider, Some(&m1));
            }
            let now = self.matrix;
            if !meet_body(collider, &self.key, &m, &now, body, &mut place) {
                self.t = t;
                self.matrix = m;
                place(collider, Some(&m));
                return;
            }
            t = self.t;
            m = self.matrix;
        }
    }
}

/// A body a late solid is asked against: its feet and its capsule's height (None is CAPSULE_HEIGHT).
#[derive(Clone, Copy, Debug)]
pub struct LateBody {
    pub pos: [f64; 3],
    pub height: Option<f64>,
}

impl LateBody {
    /// The motor's body as it stands.
    pub fn of(m: &PlayerMotor) -> Self {
        LateBody {
            pos: feet_of(m),
            height: Some(m.height()),
        }
    }
}

fn box_meets_body(b: &[f64; 6], feet: [f64; 3], height: f64) -> bool {
    b[0] <= feet[0] + CAPSULE_RADIUS
        && b[3] >= feet[0] - CAPSULE_RADIUS
        && b[1] <= feet[1] + height
        && b[4] >= feet[1]
        && b[2] <= feet[2] + CAPSULE_RADIUS
        && b[5] >= feet[2] - CAPSULE_RADIUS
}

/// enterExit.js heldInSolid: the body's feet or head inside a closed part.
pub fn held_in_solid(collider: &Collider, feet: [f64; 3], height: f64) -> bool {
    collider.inside_solid([feet[0], feet[1] + CAPSULE_RADIUS, feet[2]])
        || collider.inside_solid([feet[0], feet[1] + height - CAPSULE_RADIUS, feet[2]])
}

/// lateSolidCloses: whether the solid `probe` holds would close on the body.
pub fn late_solid_closes(probe: &Collider, body: &LateBody) -> bool {
    let height = body.height.unwrap_or(CAPSULE_HEIGHT);
    let Some((mn, mx)) = probe.bounds() else {
        return false;
    };
    if !box_meets_body(
        &[mn[0], mn[1], mn[2], mx[0], mx[1], mx[2]],
        body.pos,
        height,
    ) {
        return false;
    }
    probe
        .capsule_contact(body.pos, height, -SKIN, None)
        .is_some()
        || held_in_solid(probe, body.pos, height)
}

/// frustum.js localAabb.
fn local_aabb(p: &[f64]) -> [f64; 6] {
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for v in p.chunks(3) {
        let at = |k: usize| v.get(k).copied().unwrap_or(f64::NAN);
        let (x, y, z) = (at(0), at(1), at(2));
        if x < b[0] {
            b[0] = x;
        }
        if x > b[3] {
            b[3] = x;
        }
        if y < b[1] {
            b[1] = y;
        }
        if y > b[4] {
            b[4] = y;
        }
        if z < b[2] {
            b[2] = z;
        }
        if z > b[5] {
            b[5] = z;
        }
    }
    b
}

/// frustum.js transformedAabb.
fn transformed_aabb(b: &[f64; 6], m: &[f64; 16]) -> [f64; 6] {
    let mut o = [
        f64::INFINITY,
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for i in 0..8 {
        let x = if i & 1 != 0 { b[3] } else { b[0] };
        let y = if i & 2 != 0 { b[4] } else { b[1] };
        let z = if i & 4 != 0 { b[5] } else { b[2] };
        let t = [
            m[0] * x + m[4] * y + m[8] * z + m[12],
            m[1] * x + m[5] * y + m[9] * z + m[13],
            m[2] * x + m[6] * y + m[10] * z + m[14],
        ];
        for k in 0..3 {
            if t[k] < o[k] {
                o[k] = t[k];
            }
            if t[k] > o[k + 3] {
                o[k + 3] = t[k];
            }
        }
    }
    o
}

/// A late solid's part: addMesh's arguments, its own probe collider and box once asked.
struct LatePart {
    positions: Vec<f64>,
    indices: Vec<usize>,
    matrix: [f64; 16],
    sight: Option<Vec<bool>>,
    probe: Option<Collider>,
    bx: Option<[f64; 6]>,
}

impl LatePart {
    fn closes(&mut self, body: &LateBody) -> bool {
        let b = *self
            .bx
            .get_or_insert_with(|| transformed_aabb(&local_aabb(&self.positions), &self.matrix));
        let b = b.map(|v| v + 0.0);
        if !box_meets_body(&b, body.pos, body.height.unwrap_or(CAPSULE_HEIGHT)) {
            return false;
        }
        let probe = self.probe.get_or_insert_with(|| {
            let mut c = Collider::new();
            c.add_mesh(
                "late",
                &self.positions,
                &self.indices,
                &self.matrix,
                self.sight.as_deref(),
            );
            c
        });
        late_solid_closes(probe, body)
    }

    fn stand(&self, collider: &mut Collider, key: &str) {
        collider.add_mesh(
            key,
            &self.positions,
            &self.indices,
            &self.matrix,
            self.sight.as_deref(),
        );
    }
}

/// lateSolidsOf's gate for one collider: late solids withheld from the body they would close on, stood once it is
/// clear. The JS gate reads its guarded body live; here a caller hands the body as it stands (`settle`, `add`).
/// The collider's own removeBucket forgets a key's withheld parts in the JS; here `remove` and `forget` do.
#[derive(Default)]
pub struct LateSolids {
    held: Vec<(String, Vec<LatePart>)>,
    guarded: Option<LateBody>,
}

impl LateSolids {
    pub fn new() -> Self {
        Self::default()
    }

    /// The body the last settle guarded.
    pub fn guarded(&self) -> Option<LateBody> {
        self.guarded
    }

    /// add: stand the triangles as a part of `key`'s bucket at once where `body` (None: no body) is clear of them,
    /// else withhold them (answers false). The arguments are addMesh's and the gate's, as the JS takes them.
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        collider: &mut Collider,
        key: &str,
        positions: &[f64],
        indices: &[usize],
        matrix: &[f64; 16],
        sight: Option<&[bool]>,
        body: Option<LateBody>,
    ) -> bool {
        let mut h = LatePart {
            positions: positions.to_vec(),
            indices: indices.to_vec(),
            matrix: *matrix,
            sight: sight.map(|s| s.to_vec()),
            probe: None,
            bx: None,
        };
        if !body.is_some_and(|b| h.closes(&b)) {
            h.stand(collider, key);
            return true;
        }
        match self.held.iter_mut().find(|(k, _)| k == key) {
            Some((_, parts)) => parts.push(h),
            None => self.held.push((key.to_string(), vec![h])),
        }
        false
    }

    /// replace: a key of one solid stood again: its bucket taken down, the triangles stood at once, or held still
    /// in its place where they were withheld.
    pub fn replace(
        &mut self,
        collider: &mut Collider,
        key: &str,
        positions: &[f64],
        indices: &[usize],
        matrix: &[f64; 16],
    ) {
        let h = LatePart {
            positions: positions.to_vec(),
            indices: indices.to_vec(),
            matrix: *matrix,
            sight: None,
            probe: None,
            bx: None,
        };
        let was = self.withheld(key);
        collider.remove_bucket(key);
        self.forget(key);
        if was {
            self.held.push((key.to_string(), vec![h]));
        } else {
            h.stand(collider, key);
        }
    }

    /// remove: the key's bucket taken down and its withheld parts forgotten.
    pub fn remove(&mut self, collider: &mut Collider, key: &str) {
        self.forget(key);
        collider.remove_bucket(key);
    }

    /// forget: the key's withheld parts dropped.
    pub fn forget(&mut self, key: &str) {
        self.held.retain(|(k, _)| k != key);
    }

    /// rename: withheld parts under `from` (and its `from:...` keys) held under `to` from now.
    pub fn rename(&mut self, from: &str, to: &str) {
        let keys: Vec<String> = self.held.iter().map(|(k, _)| k.clone()).collect();
        for k in keys {
            let sub = format!("{from}:");
            let as_key = if k == from {
                to.to_string()
            } else if let Some(rest) = k.strip_prefix(&sub) {
                format!("{to}:{rest}")
            } else {
                continue;
            };
            let Some(i) = self.held.iter().position(|(h, _)| *h == k) else {
                continue;
            };
            let (_, parts) = self.held.remove(i);
            match self.held.iter_mut().find(|(h, _)| *h == as_key) {
                Some((_, list)) => list.extend(parts),
                None => self.held.push((as_key, parts)),
            }
        }
    }

    /// settle: the body guarded from now (None keeps the last); every withheld part it is clear of stands. Answers
    /// how many stood.
    pub fn settle(&mut self, collider: &mut Collider, body: Option<LateBody>) -> usize {
        if body.is_some() {
            self.guarded = body;
        }
        let Some(now) = self.guarded else {
            return 0;
        };
        if self.held.is_empty() {
            return 0;
        }
        let mut n = 0;
        let mut i = 0;
        while i < self.held.len() {
            let (key, parts) = &mut self.held[i];
            let mut left = Vec::new();
            for mut h in std::mem::take(parts) {
                if h.closes(&now) {
                    left.push(h);
                } else {
                    h.stand(collider, key);
                    n += 1;
                }
            }
            if left.is_empty() {
                self.held.remove(i);
            } else {
                *parts = left;
                i += 1;
            }
        }
        n
    }

    /// Whether `key` has parts held back.
    pub fn withheld(&self, key: &str) -> bool {
        self.held.iter().any(|(k, _)| k == key)
    }

    /// How many parts are held back.
    pub fn size(&self) -> usize {
        self.held.iter().map(|(_, p)| p.len()).sum()
    }
}

/// carryStep.js: the hands given back this long after a let-go before the room's word is waited on again, ms.
pub const CARRY_LET_GO_MS: f64 = 1500.0;

/// carryStep.js's state: carrying, the readied weapon's word (None: unknown), forced, the last let-go's time.
#[derive(Clone, Copy, Debug)]
pub struct CarryState {
    pub carrying: bool,
    pub sheathed: Option<bool>,
    pub forced: bool,
    pub let_go_at: f64,
}

/// What a carry step says to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrySay {
    HandsFull,
    LetGo,
}

/// carryStep.js's answer: `say` None for none (or an explicit null).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarryOut {
    pub forced: bool,
    pub let_go_at: Option<f64>,
    pub sheathe: bool,
    pub say: Option<CarrySay>,
}

/// carryStep.js carryStep: a carrier's readied weapon put up, said once; readied again after that, the piece let go.
pub fn carry_step(st: CarryState, t: f64, send_drop: &mut dyn FnMut() -> bool) -> CarryOut {
    let out = |forced, let_go_at, sheathe, say| CarryOut {
        forced,
        let_go_at,
        sheathe,
        say,
    };
    if !st.carrying {
        return out(false, None, false, None);
    }
    if t - st.let_go_at < CARRY_LET_GO_MS {
        return out(st.forced, None, false, None);
    }
    if st.forced && st.sheathed == Some(false) {
        return if send_drop() {
            out(false, Some(t), false, Some(CarrySay::LetGo))
        } else {
            out(true, None, true, None)
        };
    }
    if st.sheathed != Some(true) {
        return out(
            true,
            None,
            true,
            if st.forced {
                None
            } else {
                Some(CarrySay::HandsFull)
            },
        );
    }
    out(true, None, false, None)
}
