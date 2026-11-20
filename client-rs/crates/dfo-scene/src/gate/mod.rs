//! The Oblivion gate's drawing part (`src/world/gate`): the gate's stone off Mac's bake, its pictures, and the Burning
//! Court past it. The gate's rules (where and when it stands, the court's plan, the clearing it keeps) are the server's.

pub mod arena;
pub mod art;
pub mod model;

/// `Math.sin` and `Math.cos` as V8 answers them: its fdlibm (base/ieee754.cc), whose argument reduction past pi/4
/// (__ieee754_rem_pio2's medium path) can round an ulp apart from musl's (the libm crate, makers::js), as at
/// sin(0.842121364087264). Past 2^19 * pi/2 the libm crate's answers stand in.
#[allow(clippy::excessive_precision, clippy::approx_constant)] // fdlibm's constants as it writes them
pub(crate) mod trig {
    const S1: f64 = -1.66666666666666324348e-01;
    const S2: f64 = 8.33333333332248946124e-03;
    const S3: f64 = -1.98412698298579493134e-04;
    const S4: f64 = 2.75573137070700676789e-06;
    const S5: f64 = -2.50507602534068634195e-08;
    const S6: f64 = 1.58969099521155010221e-10;
    const C1: f64 = 4.16666666666666019037e-02;
    const C2: f64 = -1.38888888888741095749e-03;
    const C3: f64 = 2.48015872894767294178e-05;
    const C4: f64 = -2.75573143513906633035e-07;
    const C5: f64 = 2.08757232129817482790e-09;
    const C6: f64 = -1.13596475577881948265e-11;
    const INVPIO2: f64 = 6.36619772367581382433e-01;
    const PIO2_1: f64 = 1.57079632673412561417e+00;
    const PIO2_1T: f64 = 6.07710050650619224932e-11;
    const PIO2_2: f64 = 6.07710050630396597660e-11;
    const PIO2_2T: f64 = 2.02226624879595063154e-21;
    const PIO2_3: f64 = 2.02226624871116645580e-21;
    const PIO2_3T: f64 = 8.47842766036889956997e-32;
    const NPIO2_HW: [u32; 32] = [
        0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C, 0x4025FDBB, 0x402921FB, 0x402C463A,
        0x402F6A7A, 0x4031475C, 0x4032D97C, 0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB, 0x403AB41B, 0x403C463A,
        0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C, 0x4042106C, 0x4042D97C, 0x4043A28C, 0x40446B9C, 0x404534AC,
        0x4045FDBB, 0x4046C6CB, 0x40478FDB, 0x404858EB, 0x404921FB,
    ];

    fn hi(x: f64) -> u32 {
        (x.to_bits() >> 32) as u32
    }

    fn k_sin(x: f64, y: f64, iy: bool) -> f64 {
        if hi(x) & 0x7fffffff < 0x3e400000 && x as i32 == 0 {
            return x;
        }
        let z = x * x;
        let v = z * x;
        let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
        if !iy {
            x + v * (S1 + z * r)
        } else {
            x - ((z * (0.5 * y - v * r) - y) - v * S1)
        }
    }

    fn k_cos(x: f64, y: f64) -> f64 {
        let ix = hi(x) & 0x7fffffff;
        if ix < 0x3e400000 && x as i32 == 0 {
            return 1.0;
        }
        let z = x * x;
        let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
        if ix < 0x3FD33333 {
            return 1.0 - (0.5 * z - (z * r - x * y));
        }
        let qx = if ix > 0x3fe90000 { 0.28125 } else { f64::from_bits(((ix - 0x00200000) as u64) << 32) };
        let hz = 0.5 * z - qx;
        let a = 1.0 - qx;
        a - (hz - (z * r - x * y))
    }

    /// __ieee754_rem_pio2 for |x| up to 2^19 * pi/2: `x` less n * pi/2 as (y0, y1), and n; None past it.
    fn rem_pio2(x: f64) -> Option<(i32, f64, f64)> {
        let hx = hi(x);
        let ix = hx & 0x7fffffff;
        let neg = (hx as i32) < 0;
        if ix < 0x4002d97c {
            let (z, y0, y1);
            if !neg {
                if ix != 0x3ff921fb {
                    z = x - PIO2_1;
                    y0 = z - PIO2_1T;
                    y1 = (z - y0) - PIO2_1T;
                } else {
                    z = x - PIO2_1 - PIO2_2;
                    y0 = z - PIO2_2T;
                    y1 = (z - y0) - PIO2_2T;
                }
                return Some((1, y0, y1));
            }
            if ix != 0x3ff921fb {
                z = x + PIO2_1;
                y0 = z + PIO2_1T;
                y1 = (z - y0) + PIO2_1T;
            } else {
                z = x + PIO2_1 + PIO2_2;
                y0 = z + PIO2_2T;
                y1 = (z - y0) + PIO2_2T;
            }
            return Some((-1, y0, y1));
        }
        if ix > 0x413921fb {
            return None;
        }
        let t = x.abs();
        let n = (t * INVPIO2 + 0.5) as i32;
        let f = n as f64;
        let mut r = t - f * PIO2_1;
        let mut w = f * PIO2_1T;
        let mut y0 = r - w;
        if !(n < 32 && ix != NPIO2_HW[(n - 1) as usize]) {
            let j = (ix >> 20) as i32;
            let i = j - ((hi(y0) >> 20) & 0x7ff) as i32;
            if i > 16 {
                let t = r;
                w = f * PIO2_2;
                r = t - w;
                w = f * PIO2_2T - ((t - r) - w);
                y0 = r - w;
                let i = j - ((hi(y0) >> 20) & 0x7ff) as i32;
                if i > 49 {
                    let t = r;
                    w = f * PIO2_3;
                    r = t - w;
                    w = f * PIO2_3T - ((t - r) - w);
                    y0 = r - w;
                }
            }
        }
        let y1 = (r - y0) - w;
        Some(if neg { (-n, -y0, -y1) } else { (n, y0, y1) })
    }

    pub fn sin(x: f64) -> f64 {
        let ix = hi(x) & 0x7fffffff;
        if ix <= 0x3fe921fb {
            return k_sin(x, 0.0, false);
        }
        if ix >= 0x7ff00000 {
            return f64::NAN;
        }
        let Some((n, y0, y1)) = rem_pio2(x) else { return libm::sin(x) };
        match n & 3 {
            0 => k_sin(y0, y1, true),
            1 => k_cos(y0, y1),
            2 => -k_sin(y0, y1, true),
            _ => -k_cos(y0, y1),
        }
    }

    pub fn cos(x: f64) -> f64 {
        let ix = hi(x) & 0x7fffffff;
        if ix <= 0x3fe921fb {
            return k_cos(x, 0.0);
        }
        if ix >= 0x7ff00000 {
            return f64::NAN;
        }
        let Some((n, y0, y1)) = rem_pio2(x) else { return libm::cos(x) };
        match n & 3 {
            0 => k_cos(y0, y1),
            1 => -k_sin(y0, y1, true),
            2 => -k_cos(y0, y1),
            _ => k_sin(y0, y1, true),
        }
    }

    #[cfg(test)]
    mod tests {
        /// Node 22's answers where musl's reduction rounds apart.
        #[test]
        fn v8_rounds() {
            assert_eq!(super::sin(0.842121364087264), 0.7460573750616994);
        }
    }
}
