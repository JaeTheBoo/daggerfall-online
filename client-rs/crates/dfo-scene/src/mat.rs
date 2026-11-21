//! The two matrix helpers the layout uses, from `src/world/mat4.js` (`trs`, `multiply`), bit for bit: the JS works in
//! f64 and stores each element in a `Float32Array`, so these do the same. Matrices are column-major `[f32; 16]`.

pub type Mat4 = [f32; 16];

const DEG2RAD: f64 = std::f64::consts::PI / 180.0;

/// Translation * Rotation (euler degrees, Unity's ZXY order: R = Ry * Rx * Rz) * Scale (src/world/mat4.js `trs`).
#[allow(clippy::too_many_arguments)]
pub fn trs(t: [f64; 3], rx_deg: f64, ry_deg: f64, rz_deg: f64, s: [f64; 3]) -> Mat4 {
    let (rx, ry, rz) = (rx_deg * DEG2RAD, ry_deg * DEG2RAD, rz_deg * DEG2RAD);
    let (cx, sxn) = (rx.cos(), rx.sin());
    let (cy, syn) = (ry.cos(), ry.sin());
    let (cz, szn) = (rz.cos(), rz.sin());
    let r00 = cy * cz + syn * sxn * szn;
    let r01 = -cy * szn + syn * sxn * cz;
    let r02 = syn * cx;
    let r10 = cx * szn;
    let r11 = cx * cz;
    let r12 = -sxn;
    let r20 = -syn * cz + cy * sxn * szn;
    let r21 = syn * szn + cy * sxn * cz;
    let r22 = cy * cx;
    #[rustfmt::skip]
    let m = [
        r00 * s[0], r10 * s[0], r20 * s[0], 0.0,
        r01 * s[1], r11 * s[1], r21 * s[1], 0.0,
        r02 * s[2], r12 * s[2], r22 * s[2], 0.0,
        t[0], t[1], t[2], 1.0,
    ];
    m.map(|v| v as f32)
}

/// `a * b` (src/world/mat4.js `multiply`): each sum in f64 in the JS's order, stored as f32.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0f64;
            for k in 0..4 {
                sum += a[k * 4 + row] as f64 * b[col * 4 + k] as f64;
            }
            r[col * 4 + row] = sum as f32;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trs_turns_x_to_minus_z_at_90_degrees_yaw() {
        let m = trs([1.0, 2.0, 3.0], 0.0, 90.0, 0.0, [1.0; 3]);
        // Column 0 is where +x goes: Ry(90) sends it to -z.
        assert!(m[0].abs() < 1e-7 && (m[2] + 1.0).abs() < 1e-7);
        assert_eq!(&m[12..15], &[1.0, 2.0, 3.0]);
        let i = trs([0.0; 3], 0.0, 0.0, 0.0, [1.0; 3]);
        assert_eq!(multiply(&m, &i), m);
    }
}
