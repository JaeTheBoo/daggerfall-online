//! src/player/cameraView.js: the melee's in-view gate, a point inside the projection of the live view.
//!
//! Full paths of the JS this module ports: `src/player/cameraView.js`.

/// src/world/mat4.js multiply: `a * b` (b applied first), column-major, summed in doubles and stored as singles.
pub fn multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut r = [0f32; 16];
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

/// makeInView's predicate: the projection times the view, taken once.
#[derive(Clone, Copy, Debug)]
pub struct InView {
    pv: [f32; 16],
}

impl InView {
    /// makeInView(proj, view, multiply).
    pub fn new(proj: &[f32; 16], view: &[f32; 16]) -> Self {
        InView { pv: multiply(proj, view) }
    }

    /// A point is in view when it lies inside the clip square with positive w.
    pub fn contains(&self, [x, y, z]: [f64; 3]) -> bool {
        let pv = self.pv.map(|v| v as f64);
        let w = pv[3] * x + pv[7] * y + pv[11] * z + pv[15];
        if w <= 0.0 {
            return false;
        }
        let nx = (pv[0] * x + pv[4] * y + pv[8] * z + pv[12]) / w;
        let ny = (pv[1] * x + pv[5] * y + pv[9] * z + pv[13]) / w;
        nx >= -1.0 && nx <= 1.0 && ny >= -1.0 && ny <= 1.0
    }
}
