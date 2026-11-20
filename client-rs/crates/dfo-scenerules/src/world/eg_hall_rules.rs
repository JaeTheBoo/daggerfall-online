//! A hall's rule parts from `src/world/eliteGates/egHall.js`: the lane ends no floor meets. The hall's meshes are the
//! drawing thread's (dfo-scene `ruin`, dfo-hosts `eg_look_draw`).

use serde_json::Value;

use crate::js::jsmath::hypot2;

/// A field read as `v ?? 0`.
pub(crate) fn or0(v: &Value, k: &str) -> f64 {
    match v.get(k) {
        None | Some(Value::Null) => 0.0,
        Some(x) => x.as_f64().unwrap_or(f64::NAN),
    }
}

/// A field read as a number (missing reads NaN).
pub(crate) fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

pub(crate) fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// JS `x || 1` for a number: 0 and NaN read 1.
fn or1(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// Distance from (px, pz) to the segment a-b (a zero-length segment's divisor reads 1).
fn seg(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (vx, vz) = (bx - ax, bz - az);
    let l2 = or1(vx * vx + vz * vz);
    let t = crate::js::max(0.0, crate::js::min(1.0, ((px - ax) * vx + (pz - az) * vz) / l2));
    hypot2(px - ax - vx * t, pz - az - vz * t)
}

/// The even-odd point-in-polygon test over `[x, z]` pairs.
fn in_poly(poly: &[Value], px: f64, pz: f64) -> bool {
    let pt = |p: &Value| {
        (p.get(0).and_then(Value::as_f64).unwrap_or(f64::NAN), p.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN))
    };
    let mut c = false;
    let len = poly.len();
    for i in 0..len {
        let j = if i == 0 { len - 1 } else { i - 1 };
        let ((xi, zi), (xj, zj)) = (pt(&poly[i]), pt(&poly[j]));
        if (zi > pz) != (zj > pz) && px < ((xj - xi) * (pz - zi)) / (zj - zi) + xi {
            c = !c;
        }
    }
    c
}

/// `egLaneOpenEnds(spec, l)`: bit 1 where the lane's a end meets no floor, bit 2 its b end - a point a quarter metre
/// past the end, at the lane's height, on no disc, other lane, band, ramp, step, hero's floor or (roomless) hero box.
pub fn eg_lane_open_ends(spec: &Value, l: &Value) -> u8 {
    const H: f64 = 0.6;
    let (ax, az, bx, bz) = (n(l, "ax"), n(l, "az"), n(l, "bx"), n(l, "bz"));
    let (dx, dz) = (bx - ax, bz - az);
    let len = or1(hypot2(dx, dz));
    let (ux, uz) = (dx / len, dz / len);
    let y = or0(l, "y");
    let near = |q: &Value| (or0(q, "y") - y).abs() < H;
    let met = |px: f64, pz: f64| {
        list(spec, "discs").iter().any(|d| near(d) && hypot2(px - n(d, "x"), pz - n(d, "z")) <= n(d, "r"))
            || list(spec, "lanes").iter().any(|q| {
                // identity, as the JS's `q !== l`: pass `l` from the spec's own lanes
                !std::ptr::eq(q, l)
                    && near(q)
                    && seg(px, pz, n(q, "ax"), n(q, "az"), n(q, "bx"), n(q, "bz")) <= n(q, "hw")
            })
            || list(spec, "bands")
                .iter()
                .any(|b| near(b) && (px - n(b, "x")).abs() <= n(b, "halfW") && pz >= n(b, "z0") && pz <= n(b, "z1"))
            || list(spec, "ramps").iter().any(|q| {
                let (y0, y1) = (n(q, "y0"), n(q, "y1"));
                y >= crate::js::min(y0, y1) - H
                    && y <= crate::js::max(y0, y1) + H
                    && seg(px, pz, n(q, "ax"), n(q, "az"), n(q, "bx"), n(q, "bz")) <= n(q, "hw")
            })
            || list(spec, "steps").iter().any(|q| {
                (n(q, "y") - y).abs() < H
                    && (px - n(q, "x")).abs() <= n(q, "w") / 2.0
                    && (pz - n(q, "z")).abs() <= n(q, "d") / 2.0
            })
            || list(spec, "heroes").iter().any(|q| {
                let b = |i: usize| q.get("box").and_then(|v| v.get(i)).and_then(Value::as_f64).unwrap_or(f64::NAN);
                list(q, "floors").iter().any(|f| (n(f, "y") - y).abs() < H && in_poly(list(f, "poly"), px, pz))
                    || (!crate::js::truthy(q.get("room"))
                        && px >= b(0)
                        && px <= b(3)
                        && pz >= b(2)
                        && pz <= b(5)
                        && y >= b(1) - H
                        && y <= b(4))
            })
    };
    u8::from(!met(ax - ux * 0.25, az - uz * 0.25)) | (u8::from(!met(bx + ux * 0.25, bz + uz * 0.25)) << 1)
}
