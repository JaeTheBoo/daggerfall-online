//! The party ping (`src/systems/party/partyPing.js`): a look's point said to the party on the pose (`pg`) and drawn
//! for a moment, the place key it belongs to, its fade, and the dotted floor route to a mate's mark. The drawing is
//! the renderer's; this is the geometry it is handed.

use crate::automap::Aabb;
use crate::party_js::{hypot2, hypot3};
use dfo_sheet::js::to_int32;
use dfo_sheet::jsval::JsNum;
use serde_json::Value;

/// How long the marker stays up (ms).
pub const PING_MARK_MS: f64 = 5000.0;
/// How long the floor route stays up (ms).
pub const PING_PATH_MS: f64 = 12000.0;
/// The fade in and out (ms).
pub const PING_IN_MS: f64 = 150.0;
pub const PING_OUT_MS: f64 = 300.0;
/// The look's reach indoors (m).
pub const PING_REACH_M: f64 = 64.0;
/// How far a look may name a point on open ground, and in the travel view (m).
pub const PING_GROUND_M: f64 = 512.0;
pub const PING_TRAVEL_M: f64 = 4000.0;
/// A second ping inside this is the same press (ms).
pub const PING_COOLDOWN_MS: f64 = 350.0;
/// The route stops this close to the point (m).
pub const PING_ARRIVE_M: f64 = 1.8;
/// A place key's bound.
pub const PING_PLACE_MAX: usize = 96;
pub const PING_COLOR_MINE: [f64; 3] = [1.0, 0.84, 0.32];
pub const PING_COLOR_MATE: [f64; 3] = [0.45, 0.95, 0.62];
/// The floor route's dash, gap, lift and half width (m).
pub const PING_DASH_M: f64 = 0.14;
pub const PING_GAP_M: f64 = 0.12;
pub const PING_LIFT_M: f64 = 0.15;
pub const PING_HALF_M: f64 = 0.04;
/// A face whose normal's Y is under this is a wall.
pub const PING_WALL_NY: f64 = 0.5;
/// How far a wall hit is pulled back toward the eye (m).
pub const PING_WALL_BACK: f64 = 0.85;

/// A ray's hit on the host's collider: the distance, the collider bucket's key, the face normal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RayHit {
    pub dist: f64,
    pub key: Option<String>,
    pub normal: Option<[f64; 3]>,
}

/// The host's collider, as the ping, its caption and the automap reveal ask it.
pub trait RayCollider {
    /// The nearest hit along `d` within `max`, or none.
    fn raycast_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit>;
    /// The nearest hit's distance (Infinity or NaN for none, as the JS collider answers).
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64;
}

/// src/player/travelPick.js `groundHit`'s march: where a ray meets the height field, `None` when it stays in the air.
fn ground_hit(
    eye: [f64; 3],
    dir: [f64; 3],
    height_at: &mut dyn FnMut(f64, f64) -> f64,
    max_dist: f64,
    step_min: f64,
    step_share: f64,
    refine: u32,
) -> Option<([f64; 3], f64)> {
    let at = |t: f64| [eye[0] + dir[0] * t, eye[1] + dir[1] * t, eye[2] + dir[2] * t];
    let mut t = 0.0;
    while t < max_dist {
        let t1 = dfo_sheet::js::min(max_dist, t + dfo_sheet::js::max(step_min, t * step_share));
        let p = at(t1);
        let h = height_at(p[0], p[2]);
        if h.is_finite() && p[1] <= h {
            let (mut lo, mut hi) = (t, t1);
            for _ in 0..refine {
                let m = (lo + hi) / 2.0;
                let q = at(m);
                let g = height_at(q[0], q[2]);
                if g.is_finite() && q[1] <= g {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            let q = at(hi);
            let g = height_at(q[0], q[2]);
            return Some(([q[0], if g.is_finite() { g } else { q[1] }, q[2]], hi));
        }
        t = t1;
    }
    None
}

/// `pingGround(eye, dir, ground, reach)`: where a look meets open ground.
pub fn ping_ground(
    eye: [f64; 3],
    dir: [f64; 3],
    ground: &mut dyn FnMut(f64, f64) -> f64,
    reach: f64,
) -> Option<[f64; 3]> {
    let len = hypot3(dir[0], dir[1], dir[2]);
    if !(len > 1e-8) || !(reach > 0.0) {
        return None;
    }
    let far = reach > 600.0;
    let (step_min, step_share) = if far { (2.0, 0.004) } else { (0.4, 0.01) };
    let u = [dir[0] / len, dir[1] / len, dir[2] / len];
    let (point, dist) = ground_hit(eye, u, ground, reach, step_min, step_share, 12)?;
    (dist <= reach).then_some(point)
}

/// `buildingStop(eye, dir, col, buildings, reach)`: the distance where a look meets a static building or a city
/// gate.
pub fn building_stop(
    eye: [f64; 3],
    dir: [f64; 3],
    col: &mut dyn RayCollider,
    buildings: &[Aabb],
    reach: f64,
) -> Option<f64> {
    let len = hypot3(dir[0], dir[1], dir[2]);
    if !(len > 1e-8) || !(reach > 0.0) {
        return None;
    }
    let u = [dir[0] / len, dir[1] / len, dir[2] / len];
    let hit = col.raycast_hit(eye, u, reach)?;
    if !hit.dist.is_finite() || hit.dist < 0.15 || hit.dist > reach {
        return None;
    }
    let at = [eye[0] + u[0] * hit.dist, eye[1] + u[1] * hit.dist, eye[2] + u[2] * hit.dist];
    let gate = hit.key.as_deref().is_some_and(|k| k.starts_with("gate:"));
    if !gate && !buildings.iter().any(|b| b.contains(at, 0.0)) {
        return None;
    }
    Some(hit.dist)
}

/// A drawn mark: where it stands (none for a mark with no point) and whether it is mine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub at: Option<[f64; 3]>,
    pub mine: bool,
}

/// `markUnderLook(eye, dir, marks)`: the index of the mate's mark a look is aimed at; the slack grows with distance.
pub fn mark_under_look(eye: [f64; 3], dir: [f64; 3], marks: &[Mark]) -> Option<usize> {
    let len = hypot3(dir[0], dir[1], dir[2]);
    if !(len > 1e-8) {
        return None;
    }
    let (ux, uy, uz) = (dir[0] / len, dir[1] / len, dir[2] / len);
    let mut best = None;
    let mut best_t = f64::INFINITY;
    for (i, m) in marks.iter().enumerate() {
        let Some(c) = m.at.filter(|_| !m.mine) else { continue };
        let t = (c[0] - eye[0]) * ux + (c[1] - eye[1]) * uy + (c[2] - eye[2]) * uz;
        if t < 0.4 {
            continue;
        }
        let miss = hypot3(eye[0] + ux * t - c[0], eye[1] + uy * t - c[1], eye[2] + uz * t - c[2]);
        if miss <= dfo_sheet::js::max(0.45, t * 0.03) && t < best_t {
            best = Some(i);
            best_t = t;
        }
    }
    best
}

/// `aimPoint(eye, dir, dist, reach)`: the point a look of length `dist` names.
pub fn aim_point(eye: [f64; 3], dir: [f64; 3], dist: f64, reach: f64) -> Option<[f64; 3]> {
    if !dist.is_finite() || dist < 0.15 || dist > reach {
        return None;
    }
    let len = hypot3(dir[0], dir[1], dir[2]);
    if !(len > 1e-8) {
        return None;
    }
    let s = dist / len;
    let p = [eye[0] + dir[0] * s, eye[1] + dir[1] * s, eye[2] + dir[2] * s];
    p.iter().all(|v| v.is_finite()).then_some(p)
}

fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `placeOk(k)`: `^[\w:.,-]{1,96}$`.
pub fn place_ok(k: &str) -> bool {
    !k.is_empty() && k.len() <= PING_PLACE_MAX && k.chars().all(|c| word_char(c) || ":.,-".contains(c))
}

fn field(id: &Value, k: &str) -> JsNum {
    id.get(k).map(JsNum::from_value).unwrap_or_default()
}

/// `safeBit(v, n)`: `String(v ?? '')` with all but `[\w.-]` taken out, cut to `n`.
fn safe_bit(v: &JsNum, n: usize) -> String {
    let s = if v.nullish() { String::new() } else { v.to_js_string() };
    s.chars().filter(|&c| word_char(c) || c == '.' || c == '-').take(n).collect()
}

fn uint32(v: &JsNum) -> u32 {
    to_int32(v.num()) as u32
}

/// `placeTag(id)`: the instance, a private room and a cabin, so two copies of one place do not share a ping.
fn place_tag(id: &Value) -> String {
    let mut bits = Vec::new();
    if let Some(inst) = id.get("instance").filter(|v| v.is_object()) {
        let owner = field(inst, "owner");
        if !owner.nullish() {
            let o = safe_bit(&owner, 24);
            if !o.is_empty() {
                let epoch = field(inst, "epoch").num();
                let epoch = if epoch != 0.0 && !epoch.is_nan() { epoch } else { 0.0 };
                bits.push(format!("{o}.{}", dfo_sheet::js::number_to_string(epoch)));
            }
        }
    }
    let room = field(id, "privateRoom");
    if field(id, "private").truthy() && !room.nullish() {
        let r = safe_bit(&room, 24);
        if !r.is_empty() {
            bits.push(r);
        }
    }
    let boat = field(id, "boatUid");
    if !boat.nullish() {
        let b = safe_bit(&boat, 24);
        if !b.is_empty() {
            bits.push(format!("b{b}"));
        }
    }
    if bits.is_empty() {
        String::new()
    } else {
        format!(":{}", bits.join("."))
    }
}

/// The place a ping belongs to: its key and its space ("world", "dungeon", "interior").
#[derive(Clone, Debug, PartialEq)]
pub struct PingPlace {
    pub k: String,
    pub space: &'static str,
}

/// `pingPlace(mode, id, pixel)`. `id` is the mode host's room identity, read as the JS reads it (any JSON); `mode`
/// none is the exterior.
pub fn ping_place(mode: Option<&str>, id: Option<&Value>, pixel: Option<(f64, f64)>) -> Option<PingPlace> {
    let pixel = pixel.filter(|p| p.0.is_finite() && p.1.is_finite());
    if mode.is_none() || mode == Some("exterior") {
        return Some(match pixel {
            Some((x, y)) => PingPlace { k: format!("w:{}.{}", to_int32(x), to_int32(y)), space: "world" },
            None => PingPlace { k: "w".into(), space: "world" },
        });
    }
    let id = id.filter(|v| JsNum::from_value(v).truthy());
    let mut k = None;
    let mut space = "world";
    if let (Some("dungeon"), Some(id)) = (mode, id) {
        space = "dungeon";
        let kind = id.get("kind");
        if kind.and_then(|v| v.as_str()) == Some("dungeon") {
            if let Some(map_id) = id.get("mapId").and_then(|v| v.as_f64()).filter(|v| v.is_finite()) {
                let size = field(id, "size");
                let size = if size.truthy() { format!(".{}", size.to_js_string()) } else { String::new() };
                k = Some(format!("d:{}{size}", to_int32(map_id) as u32));
            }
        } else if let Some(kind) = kind.and_then(|v| v.as_str()) {
            let mut day = JsNum::Undefined;
            for f in ["day", "s", "b", "o"] {
                let v = field(id, f);
                if !v.nullish() {
                    day = v;
                    break;
                }
            }
            let day = if day.nullish() { JsNum::Str(String::new()) } else { day };
            k = Some(format!("d:{}:{}", safe_bit(&JsNum::Str(kind.into()), 12), safe_bit(&day, 24)));
        }
    } else if let (Some("interior"), Some(id), Some((x, y))) = (mode, id, pixel) {
        let key = field(id, "buildingKey");
        if key.num().is_finite() {
            space = "interior";
            k = Some(format!("i:{}.{}.{}", to_int32(x), to_int32(y), uint32(&key)));
        }
    }
    let k = k?;
    let full = format!("{k}{}", place_tag(id.unwrap_or(&Value::Null)));
    if place_ok(&full) {
        return Some(PingPlace { k: full, space });
    }
    place_ok(&k).then_some(PingPlace { k, space })
}

fn smooth(t: f64) -> f64 {
    // clamp keeps a NaN, as the JS ternary does
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `fadeAlpha(now, born, until, inn, out)`.
pub fn fade_alpha(now: f64, born: f64, until: f64, inn: f64, out: f64) -> f64 {
    if !(now >= born) || !(now < until) {
        return 0.0;
    }
    let mut a = 1.0;
    let since = now - born;
    if since < inn {
        a = smooth(since / inn);
    }
    let left = until - now;
    if left < out {
        a *= smooth(left / out);
    }
    a
}

/// `settleAim(eye, dir, hit, down)`: a floor is the surface hit; a wall's point is the ground in front of it (`down`
/// the distance a ray straight down from the pulled-back point travelled).
pub fn settle_aim(eye: [f64; 3], dir: [f64; 3], hit: Option<&RayHit>, down: Option<f64>) -> Option<[f64; 3]> {
    let hit = hit.filter(|h| h.dist.is_finite())?;
    let wall = hit.normal.is_some_and(|n| n[1] < PING_WALL_NY);
    let dist = if wall { dfo_sheet::js::max(0.2, hit.dist - PING_WALL_BACK) } else { hit.dist };
    let at = aim_point(eye, dir, dist, PING_REACH_M)?;
    if !wall {
        return Some(at);
    }
    match down {
        Some(d) if d.is_finite() && d > 0.02 && d < 8.0 => Some([at[0], at[1] - d, at[2]]),
        _ => Some(at),
    }
}

/// `ground(x, z)`: the surface height.
pub type GroundFn<'a> = &'a mut dyn FnMut(f64, f64) -> f64;
/// `clear(a, b)`: false where a walker cannot step from a to b.
pub type ClearFn<'a> = &'a mut dyn FnMut(&[f64; 3], &[f64; 3]) -> bool;

struct Router<'a> {
    from_y: f64,
    ground: Option<GroundFn<'a>>,
    clear: Option<ClearFn<'a>>,
}

impl Router<'_> {
    fn p(&mut self, x: f64, z: f64) -> Option<[f64; 3]> {
        let y = match self.ground.as_mut() {
            Some(g) => g(x, z),
            None => self.from_y,
        };
        y.is_finite().then_some([x, y, z])
    }

    fn step_ok(&mut self, a: &[f64; 3], b: &[f64; 3]) -> bool {
        let h = hypot2(b[0] - a[0], b[2] - a[2]);
        if !(h > 1e-4) || (b[1] - a[1]).abs() / h > 2.5 {
            return false;
        }
        match self.clear.as_mut() {
            Some(c) => c(a, b),
            None => true,
        }
    }

    fn walk(&mut self, a: [f64; 3], b: [f64; 3]) -> Option<Vec<[f64; 3]>> {
        let h = hypot2(b[0] - a[0], b[2] - a[2]);
        let n = dfo_sheet::js::max(1.0, (h / 2.0).ceil());
        let mut pts = Vec::new();
        let mut prev = a;
        let mut i = 0.0;
        while i <= n {
            let t = i / n;
            let p = if i == 0.0 {
                Some(a)
            } else if i == n {
                Some(b)
            } else {
                self.p(a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t)
            };
            let p = p?;
            if i > 0.0 && !self.step_ok(&prev, &p) {
                return None;
            }
            pts.push(p);
            prev = p;
            i += 1.0;
        }
        Some(pts)
    }
}

/// `groundRoute(from, to, ground, clear)`: straight when the way is open, else a short grid search around the span;
/// none when no way exists. `ground(x, z)` is the surface height; `clear(a, b)` false where a walker cannot step.
pub fn ground_route<'a>(
    from: [f64; 3],
    to: [f64; 3],
    ground: Option<GroundFn<'a>>,
    clear: Option<ClearFn<'a>>,
) -> Option<Vec<[f64; 3]>> {
    let mut r = Router { from_y: from[1], ground, clear };
    let start = r.p(from[0], from[2]).unwrap_or(from);
    let goal = r.p(to[0], to[2])?;
    if let Some(s) = r.walk(start, goal) {
        return Some(s);
    }
    let (cell, margin) = (3.0, 12.0);
    let (min, max) = (dfo_sheet::js::min, dfo_sheet::js::max);
    let x0 = min(start[0], goal[0]) - margin;
    let z0 = min(start[2], goal[2]) - margin;
    let x1 = max(start[0], goal[0]) + margin;
    let z1 = max(start[2], goal[2]) + margin;
    let nxf = ((x1 - x0) / cell).ceil() + 1.0;
    let nzf = ((z1 - z0) / cell).ceil() + 1.0;
    if !(nxf >= 2.0) || !(nzf >= 2.0) || nxf * nzf > 4000.0 {
        return None;
    }
    let (nx, nz) = (nxf as i64, nzf as i64);
    let clamp = |v: f64, n: i64| -> i64 {
        if v < 0.0 {
            0
        } else if v >= n as f64 {
            n - 1
        } else {
            v as i64
        }
    };
    let jr = dfo_sheet::js::round;
    let sx = clamp(jr((start[0] - x0) / cell), nx);
    let sz = clamp(jr((start[2] - z0) / cell), nz);
    let gx = clamp(jr((goal[0] - x0) / cell), nx);
    let gz = clamp(jr((goal[2] - z0) / cell), nz);
    let n = (nx * nz) as usize;
    let id = |ix: i64, iz: i64| (iz * nx + ix) as usize;
    let mut g_score = vec![f64::INFINITY; n];
    let mut prev = vec![-1i64; n];
    let mut closed = vec![false; n];
    let mut open = vec![id(sx, sz)];
    g_score[open[0]] = 0.0;
    let heur = |ix: i64, iz: i64| hypot2((ix - gx) as f64, (iz - gz) as f64);
    let mut guard = 0;
    let mut found = false;
    while !open.is_empty() && guard < 4000 {
        guard += 1;
        let mut bi = 0;
        for i in 1..open.len() {
            let (ia, ib) = (open[i] as i64, open[bi] as i64);
            let fa = g_score[ia as usize] + heur(ia % nx, ia / nx);
            let fb = g_score[ib as usize] + heur(ib % nx, ib / nx);
            if fa < fb {
                bi = i;
            }
        }
        let cur = open.remove(bi);
        if closed[cur] {
            continue;
        }
        closed[cur] = true;
        let (cx, cz) = (cur as i64 % nx, cur as i64 / nx);
        if cx == gx && cz == gz {
            found = true;
            break;
        }
        let Some(a) = r.p(x0 + cx as f64 * cell, z0 + cz as f64 * cell) else { continue };
        for dz in -1..=1i64 {
            for dx in -1..=1i64 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let (ix, iz) = (cx + dx, cz + dz);
                if ix < 0 || iz < 0 || ix >= nx || iz >= nz {
                    continue;
                }
                let q = id(ix, iz);
                if closed[q] {
                    continue;
                }
                let Some(b) = r.p(x0 + ix as f64 * cell, z0 + iz as f64 * cell) else { continue };
                if !r.step_ok(&a, &b) {
                    continue;
                }
                let ng = g_score[cur] + hypot2(dx as f64, dz as f64);
                if ng < g_score[q] {
                    g_score[q] = ng;
                    prev[q] = cur as i64;
                    if !open.contains(&q) {
                        open.push(q);
                    }
                }
            }
        }
    }
    if !found {
        return None;
    }
    let mut pts = vec![start];
    let mut cells = Vec::new();
    let mut c = id(gx, gz) as i64;
    while c >= 0 {
        cells.push(c);
        c = prev[c as usize];
    }
    cells.reverse();
    for c in cells {
        if let Some(p) = r.p(x0 + (c % nx) as f64 * cell, z0 + (c / nx) as f64 * cell) {
            pts.push(p);
        }
    }
    pts.push(goal);
    Some(pts)
}

/// The floor route's dash shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RibbonShape {
    pub dash: f64,
    pub gap: f64,
    pub lift: f64,
    pub half: f64,
}

impl Default for RibbonShape {
    fn default() -> Self {
        RibbonShape { dash: PING_DASH_M, gap: PING_GAP_M, lift: PING_LIFT_M, half: PING_HALF_M }
    }
}

/// `pathRibbon(points, shape)`: the floor route as triangles (x, y, z triples), each dash a short flat on the floor.
pub fn path_ribbon(points: &[[f64; 3]], shape: &RibbonShape) -> Vec<f64> {
    let mut out = Vec::new();
    if points.len() < 2 {
        return out;
    }
    let RibbonShape { dash, gap, lift, half } = *shape;
    let period = dash + gap;
    let mut carry = 0.0;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let len = hypot3(dx, dy, dz);
        if !(len > 1e-3) {
            continue;
        }
        let (ux, uy, uz) = (dx / len, dy / len, dz / len);
        let (mut px, mut pz) = (-uz, ux);
        let pl = hypot2(px, pz);
        let pl = if pl != 0.0 && !pl.is_nan() { pl } else { 1.0 };
        px = (px / pl) * half;
        pz = (pz / pl) * half;
        let mut t = 0.0;
        while t < len - 1e-6 {
            let into = carry % period;
            let on = into < dash;
            let room = (if on { dash } else { period }) - into;
            let step = dfo_sheet::js::min(room, len - t);
            if !(step > 1e-6) {
                t += 1e-4;
                carry += 1e-4;
                continue;
            }
            if on && step > 0.02 {
                let (ax, ay, az) = (a[0] + ux * t, a[1] + uy * t + lift, a[2] + uz * t);
                let (bx, by, bz) = (a[0] + ux * (t + step), a[1] + uy * (t + step) + lift, a[2] + uz * (t + step));
                out.extend_from_slice(&[
                    ax + px,
                    ay,
                    az + pz,
                    bx + px,
                    by,
                    bz + pz,
                    bx - px,
                    by,
                    bz - pz,
                    ax + px,
                    ay,
                    az + pz,
                    bx - px,
                    by,
                    bz - pz,
                    ax - px,
                    ay,
                    az - pz,
                ]);
            }
            t += step;
            carry += step;
        }
    }
    out
}
