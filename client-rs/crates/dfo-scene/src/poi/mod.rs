//! The POI editor's geometry and documents, ported from `src/poi`: the UV editor's mesh session and tools
//! ([`uv_mesh`], [`uv_edit`], with the unwrap's off-thread job in [`unwrap_client`] and its direct solver in
//! [`sparse`]), the editor's working set and undo ([`edit`]), the move, turn and size handles ([`gizmo`]) and a
//! library entry's picture drawn in software ([`thumb`]). The editor's windows are dfo-ui-world's `poi`.

pub mod edit;
pub mod editor_eye;
pub mod gizmo;
pub mod sparse;
pub mod thumb;
pub mod unwrap_client;
pub mod uv_edit;
pub mod uv_mesh;

/// A POI mesh as `src/poi/poiMesh.js` decodes it: positions, normals and UVs as float32, triangle indices, and each
/// submesh's run of indices.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PoiMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub submeshes: Vec<Submesh>,
}

/// A submesh: `count` indices from `start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Submesh {
    pub start: usize,
    pub count: usize,
}

/// The JS numerics these ports must match: Math.hypot (V8's scaled, compensated sum), Math.round and Math.sign.
pub(crate) mod js {
    pub fn hypot(xs: &[f64]) -> f64 {
        let mut max = 0.0f64;
        let mut nan = false;
        for &x in xs {
            let a = x.abs();
            if a == f64::INFINITY {
                return f64::INFINITY;
            }
            nan |= a.is_nan();
            max = max.max(a);
        }
        if nan {
            return f64::NAN;
        }
        if max == 0.0 {
            return 0.0;
        }
        let (mut sum, mut comp) = (0.0f64, 0.0f64);
        for &x in xs {
            let n = x.abs() / max;
            let summand = n * n - comp;
            let pre = sum + summand;
            comp = (pre - sum) - summand;
            sum = pre;
        }
        sum.sqrt() * max
    }

    /// Math.round: halves up.
    pub fn round(x: f64) -> f64 {
        let f = x.floor();
        if x - f >= 0.5 {
            f + 1.0
        } else {
            f
        }
    }

    /// Math.sign: 0 (and -0, NaN) stay as they are.
    pub fn sign(x: f64) -> f64 {
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            x
        }
    }

    /// Number(x.toFixed(digits)) for |x| < 1e21: the nearest decimal, a tie to the larger magnitude (toFixed works on
    /// |x|), where Rust's own formatting would take the even digit.
    pub fn to_fixed(x: f64, digits: usize) -> f64 {
        if !x.is_finite() {
            return x;
        }
        let a = x.abs();
        // the exact expansion: a tie's digits stop at digits + 1, well inside 60
        let exact = format!("{a:.60}");
        let dot = exact.find('.').unwrap_or(exact.len());
        let tail = &exact[dot + 1..];
        let tie = tail.as_bytes().get(digits) == Some(&b'5') && tail[digits + 1..].bytes().all(|b| b == b'0');
        let text = if tie {
            let kept = format!("{}{}", &exact[..dot], &tail[..digits]);
            let n: u128 = kept.parse().unwrap_or(0) + 1;
            let s = format!("{n:0>width$}", width = digits + 1);
            format!("{}.{}", &s[..s.len() - digits], &s[s.len() - digits..])
        } else {
            format!("{a:.digits$}")
        };
        let v: f64 = text.parse().unwrap_or(a);
        if x < 0.0 {
            -v
        } else {
            v
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn to_fixed_takes_a_tie_upward() {
            assert_eq!(super::to_fixed(0.0390625, 6), 0.039063);
            assert_eq!(super::to_fixed(-0.0390625, 6), -0.039063);
            assert_eq!(super::to_fixed(1.23456789, 6), 1.234568);
            assert_eq!(super::to_fixed(2.5, 0), 3.0);
        }
    }
}
