//! The NIF KeyGroup sampler, ported from src/formats/morrowind/mwKeys.js: OpenMW's ValueInterpolator::interpKey
//! (nifosg/controller.hpp). Linear lerps, Constant takes the nearer half, Quadratic is a Hermite on the stored
//! tangents, TBC a Hermite on tangents generated from tension/continuity/bias. Arithmetic is f64 as in the JS.
use crate::nif::{key_type, Key, KeyGroup};

fn hermite(v0: f64, out0: f64, v1: f64, in1: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h1 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h2 = -2.0 * t3 + 3.0 * t2;
    let h3 = t3 - 2.0 * t2 + t;
    let h4 = t3 - t2;
    h1 * v0 + h2 * v1 + h3 * out0 + h4 * in1
}

/// TCB tangents [in, out] for key i (generateTCBTangents, nifkey.hpp): end keys take the half-sum of their one
/// delta, interior keys weight by time span, a zero span or a single key leaves zero tangents.
fn tcb_tangents(keys: &[Key], i: usize, axis: usize) -> [f64; 2] {
    let val = |k: &Key| k.value.axis(axis) as f64;
    if keys.len() <= 1 {
        return [0.0, 0.0];
    }
    let [t, c, b] = keys[i].tbc.unwrap_or([0.0; 3]).map(|v| v as f64);
    let a_ = (1.0 - t) * (1.0 - c) * (1.0 + b);
    let b_ = (1.0 - t) * (1.0 + c) * (1.0 - b);
    let c_ = (1.0 - t) * (1.0 + c) * (1.0 + b);
    let d_ = (1.0 - t) * (1.0 - c) * (1.0 - b);
    if i == 0 || i == keys.len() - 1 {
        let delta = if i == 0 { val(&keys[1]) - val(&keys[0]) } else { val(&keys[i]) - val(&keys[i - 1]) };
        return [delta * ((a_ + b_) * 0.5), delta * ((c_ + d_) * 0.5)];
    }
    let (prev, cur, next) = (&keys[i - 1], &keys[i], &keys[i + 1]);
    let span = next.time as f64 - prev.time as f64;
    if span == 0.0 {
        return [0.0, 0.0];
    }
    let pd = val(cur) - val(prev);
    let nd = val(next) - val(cur);
    [
        (pd * a_ + nd * b_) * ((cur.time as f64 - prev.time as f64) / span),
        (pd * c_ + nd * d_) * ((next.time as f64 - cur.time as f64) / span),
    ]
}

/// The key segment bracketing `time`: (i0, i1, u). Keys are time-sorted.
pub fn segment(keys: &[Key], time: f64) -> (usize, usize, f64) {
    if time <= keys[0].time as f64 {
        return (0, 0, 0.0);
    }
    let last = keys.len() - 1;
    if time >= keys[last].time as f64 {
        return (last, last, 0.0);
    }
    let (mut lo, mut hi) = (1, last);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if (keys[mid].time as f64) < time {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let i = lo - 1;
    let span = keys[i + 1].time as f64 - keys[i].time as f64;
    (i, i + 1, if span > 0.0 { (time - keys[i].time as f64) / span } else { 0.0 })
}

/// One KeyGroup at `time`: `dim` components (1 for a float, 3 for a translation, 4 for a colour). None for no keys.
pub fn sample_key_group(group: &KeyGroup, dim: usize, time: f64) -> Option<Vec<f64>> {
    let keys = &group.keys;
    if keys.is_empty() {
        return None;
    }
    let (i0, i1, u) = segment(keys, time);
    let (k0, k1) = (&keys[i0], &keys[i1]);
    let comp = |axis: usize| -> f64 {
        let v0 = k0.value.axis(axis) as f64;
        let v1 = k1.value.axis(axis) as f64;
        if i0 == i1 {
            return v0;
        }
        match group.kind {
            key_type::CONSTANT => {
                if u > 0.5 {
                    v1
                } else {
                    v0
                }
            }
            key_type::QUADRATIC => {
                // The LEFT key's out tangent, the RIGHT key's in tangent.
                let out0 = k0.out_tan.as_ref().map_or(0.0, |t| t.axis(axis) as f64);
                let in1 = k1.in_tan.as_ref().map_or(0.0, |t| t.axis(axis) as f64);
                hermite(v0, out0, v1, in1, u)
            }
            key_type::TBC => {
                let [_, out0] = tcb_tangents(keys, i0, axis);
                let [in1, _] = tcb_tangents(keys, i1, axis);
                hermite(v0, out0, v1, in1, u)
            }
            _ => v0 + (v1 - v0) * u,
        }
    };
    Some((0..dim).map(comp).collect())
}
