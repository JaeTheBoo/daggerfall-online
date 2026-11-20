//! JavaScript math the readers lean on, written as V8 computes it so results match the JS bit for bit.

/// V8's Math.hypot: scale by the largest magnitude, Kahan-sum the squares, then sqrt times the scale.
pub fn hypot(xs: &[f64]) -> f64 {
    let mut max = 0.0f64;
    let mut nan = false;
    for &x in xs {
        let a = x.abs();
        if a == f64::INFINITY {
            return f64::INFINITY;
        }
        if a.is_nan() {
            nan = true;
        }
        max = max.max(a);
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut comp = 0.0f64;
    for &x in xs {
        let n = x.abs() / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

/// Math.round: halves go up, and x - floor(x) keeps 0.49999999999999994 below the half that x + 0.5 would reach.
pub fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

pub fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    hypot(&[x, y, z])
}

/// V8's Math.sin, cos, exp, atan2 and asin: fdlibm 5.3 as V8's ieee754.cc carries it. The platform libm rounds some
/// results one ulp away from V8, which breaks the bit-for-bit match with the JS. The constants keep fdlibm's digits.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
pub mod v8math {
    fn hi(x: f64) -> u32 {
        (x.to_bits() >> 32) as u32
    }
    fn lo(x: f64) -> u32 {
        x.to_bits() as u32
    }
    fn with_hi(hi: u32) -> f64 {
        f64::from_bits((hi as u64) << 32)
    }

    fn k_sin(x: f64, y: f64, iy: bool) -> f64 {
        const S1: f64 = -1.66666666666666324348e-01;
        const S2: f64 = 8.33333333332248946124e-03;
        const S3: f64 = -1.98412698298579493134e-04;
        const S4: f64 = 2.75573137070700676789e-06;
        const S5: f64 = -2.50507602534068634195e-08;
        const S6: f64 = 1.58969099521155010221e-10;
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
        const C1: f64 = 4.16666666666666019037e-02;
        const C2: f64 = -1.38888888888741095749e-03;
        const C3: f64 = 2.48015872894767294178e-05;
        const C4: f64 = -2.75573143513906633035e-07;
        const C5: f64 = 2.08757232129817482790e-09;
        const C6: f64 = -1.13596475577881948265e-11;
        let ix = hi(x) & 0x7fffffff;
        if ix < 0x3e400000 && x as i32 == 0 {
            return 1.0;
        }
        let z = x * x;
        let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
        if ix < 0x3fd33333 {
            return 1.0 - (0.5 * z - (z * r - x * y));
        }
        let qx = if ix > 0x3fe90000 { 0.28125 } else { with_hi(ix - 0x00200000) };
        let hz = 0.5 * z - qx;
        (1.0 - qx) - (hz - (z * r - x * y))
    }

    /// x reduced by pi/2: (n, y0, y1). None past 2^19 * pi/2, where fdlibm needs its long-division kernel.
    fn rem_pio2(x: f64) -> Option<(i32, f64, f64)> {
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
        let neg = x.is_sign_negative();
        let ix = hi(x) & 0x7fffffff;
        if ix <= 0x3fe921fb {
            return Some((0, x, 0.0));
        }
        if ix < 0x4002d97c {
            let s = if neg { -1.0 } else { 1.0 };
            let mut z = x - s * PIO2_1;
            let (y0, y1) = if ix != 0x3ff921fb {
                let y0 = z - s * PIO2_1T;
                (y0, (z - y0) - s * PIO2_1T)
            } else {
                z -= s * PIO2_2;
                let y0 = z - s * PIO2_2T;
                (y0, (z - y0) - s * PIO2_2T)
            };
            return Some((if neg { -1 } else { 1 }, y0, y1));
        }
        if ix <= 0x413921fb {
            let t = x.abs();
            let n = (t * INVPIO2 + 0.5) as i32;
            let f = n as f64;
            let mut r = t - f * PIO2_1;
            let mut w = f * PIO2_1T;
            let mut y0 = r - w;
            if !(n < 32 && ix != NPIO2_HW[n as usize - 1]) {
                let j = (ix >> 20) as i32;
                let mut i = j - ((hi(y0) >> 20) & 0x7ff) as i32;
                if i > 16 {
                    let t = r;
                    w = f * PIO2_2;
                    r = t - w;
                    w = f * PIO2_2T - ((t - r) - w);
                    y0 = r - w;
                    i = j - ((hi(y0) >> 20) & 0x7ff) as i32;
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
            return Some(if neg { (-n, -y0, -y1) } else { (n, y0, y1) });
        }
        None
    }

    // shortcut: past 2^19 * pi/2 this falls back to the platform libm, which may differ by an ulp; port fdlibm's
    // __kernel_rem_pio2 if an effect ever feeds angles that large.
    pub fn sin(x: f64) -> f64 {
        if !x.is_finite() {
            return f64::NAN;
        }
        match rem_pio2(x) {
            None => x.sin(),
            Some((0, y0, _)) if hi(x) & 0x7fffffff <= 0x3fe921fb => k_sin(y0, 0.0, false),
            Some((n, y0, y1)) => match n & 3 {
                0 => k_sin(y0, y1, true),
                1 => k_cos(y0, y1),
                2 => -k_sin(y0, y1, true),
                _ => -k_cos(y0, y1),
            },
        }
    }

    pub fn cos(x: f64) -> f64 {
        if !x.is_finite() {
            return f64::NAN;
        }
        match rem_pio2(x) {
            None => x.cos(),
            Some((n, y0, y1)) => match n & 3 {
                0 => k_cos(y0, y1),
                1 => -k_sin(y0, y1, true),
                2 => -k_cos(y0, y1),
                _ => k_sin(y0, y1, true),
            },
        }
    }

    pub fn exp(x: f64) -> f64 {
        const LN2HI: f64 = 6.93147180369123816490e-01;
        const LN2LO: f64 = 1.90821492927058770002e-10;
        const INVLN2: f64 = 1.44269504088896338700e+00;
        const P1: f64 = 1.66666666666666019037e-01;
        const P2: f64 = -2.77777777770155933842e-03;
        const P3: f64 = 6.61375632143793436117e-05;
        const P4: f64 = -1.65339022054652515390e-06;
        const P5: f64 = 4.13813679705723846039e-08;
        const TWOM1000: f64 = 9.33263618503218878990e-302;
        const TWO1023: f64 = 8.988465674311579539e307;
        let neg = x.is_sign_negative();
        let hx = hi(x) & 0x7fffffff;
        if hx >= 0x40862e42 {
            if x.is_nan() {
                return x + x;
            }
            if x.is_infinite() {
                return if neg { 0.0 } else { x };
            }
            if x > 7.09782712893383973096e+02 {
                return f64::INFINITY;
            }
            if x < -7.45133219101941108420e+02 {
                return 0.0;
            }
        }
        let (mut hi_part, mut lo_part, mut k, mut x) = (0.0, 0.0, 0i32, x);
        if hx > 0x3fd62e42 {
            if hx < 0x3ff0a2b2 {
                if x == 1.0 {
                    return std::f64::consts::E;
                }
                let s = if neg { -1.0 } else { 1.0 };
                hi_part = x - s * LN2HI;
                lo_part = s * LN2LO;
                k = if neg { -1 } else { 1 };
            } else {
                k = (INVLN2 * x + if neg { -0.5 } else { 0.5 }) as i32;
                let t = k as f64;
                hi_part = x - t * LN2HI;
                lo_part = t * LN2LO;
            }
            x = hi_part - lo_part;
        } else if hx < 0x3e300000 {
            return 1.0 + x;
        }
        let t = x * x;
        let twopk = if k >= -1021 {
            with_hi((0x3ff00000 + (k << 20)) as u32)
        } else {
            with_hi((0x3ff00000 + ((k + 1000) << 20)) as u32)
        };
        let c = x - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
        if k == 0 {
            return 1.0 - ((x * c) / (c - 2.0) - x);
        }
        let y = 1.0 - ((lo_part - (x * c) / (2.0 - c)) - hi_part);
        if k >= -1021 {
            if k == 1024 {
                return y * 2.0 * TWO1023;
            }
            return y * twopk;
        }
        y * twopk * TWOM1000
    }

    fn atan(x: f64) -> f64 {
        const ATANHI: [f64; 4] = [
            4.63647609000806093515e-01,
            7.85398163397448278999e-01,
            9.82793723247329054082e-01,
            1.57079632679489655800e+00,
        ];
        const ATANLO: [f64; 4] = [
            2.26987774529616870924e-17,
            3.06161699786838301793e-17,
            1.39033110312309984516e-17,
            6.12323399573676603587e-17,
        ];
        const AT: [f64; 11] = [
            3.33333333333329318027e-01,
            -1.99999999998764832476e-01,
            1.42857142725034663711e-01,
            -1.11111104054623557880e-01,
            9.09088713343650656196e-02,
            -7.69187620504482999495e-02,
            6.66107313738753120669e-02,
            -5.83357013379057348645e-02,
            4.97687799461593236017e-02,
            -3.65315727442169155270e-02,
            1.62858201153657823623e-02,
        ];
        let neg = x.is_sign_negative();
        let ix = hi(x) & 0x7fffffff;
        if ix >= 0x44100000 {
            if x.is_nan() {
                return x + x;
            }
            return if neg { -ATANHI[3] - ATANLO[3] } else { ATANHI[3] + ATANLO[3] };
        }
        let (id, x) = if ix < 0x3fdc0000 {
            if ix < 0x3e400000 {
                return x;
            }
            (None, x)
        } else {
            let x = x.abs();
            if ix < 0x3ff30000 {
                if ix < 0x3fe60000 {
                    (Some(0), (2.0 * x - 1.0) / (2.0 + x))
                } else {
                    (Some(1), (x - 1.0) / (x + 1.0))
                }
            } else if ix < 0x40038000 {
                (Some(2), (x - 1.5) / (1.0 + 1.5 * x))
            } else {
                (Some(3), -1.0 / x)
            }
        };
        let z = x * x;
        let w = z * z;
        let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
        let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
        let Some(id) = id else { return x - x * (s1 + s2) };
        let z = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
        if neg {
            -z
        } else {
            z
        }
    }

    pub fn atan2(y: f64, x: f64) -> f64 {
        const TINY: f64 = 1.0e-300;
        const PI_O_4: f64 = 7.8539816339744827900e-01;
        const PI_O_2: f64 = 1.5707963267948965580e+00;
        const PI: f64 = 3.1415926535897931160e+00;
        const PI_LO: f64 = 1.2246467991473531772e-16;
        if x.is_nan() || y.is_nan() {
            return x + y;
        }
        if x == 1.0 {
            return atan(y);
        }
        let (hx, hy) = (hi(x), hi(y));
        let (ix, iy) = (hx & 0x7fffffff, hy & 0x7fffffff);
        let mut m = ((hy >> 31) & 1) | ((hx >> 30) & 2);
        if y == 0.0 {
            return match m {
                0 | 1 => y,
                2 => PI + TINY,
                _ => -PI - TINY,
            };
        }
        if x == 0.0 {
            return if y < 0.0 { -PI_O_2 - TINY } else { PI_O_2 + TINY };
        }
        if x.is_infinite() {
            return if y.is_infinite() {
                match m {
                    0 => PI_O_4 + TINY,
                    1 => -PI_O_4 - TINY,
                    2 => 3.0 * PI_O_4 + TINY,
                    _ => -3.0 * PI_O_4 - TINY,
                }
            } else {
                match m {
                    0 => 0.0,
                    1 => -0.0,
                    2 => PI + TINY,
                    _ => -PI - TINY,
                }
            };
        }
        if y.is_infinite() {
            return if y < 0.0 { -PI_O_2 - TINY } else { PI_O_2 + TINY };
        }
        let k = (iy as i32 - ix as i32) >> 20;
        let z = if k > 60 {
            m &= 1;
            PI_O_2 + 0.5 * PI_LO
        } else if x < 0.0 && k < -60 {
            0.0
        } else {
            atan((y / x).abs())
        };
        match m {
            0 => z,
            1 => -z,
            2 => PI - (z - PI_LO),
            _ => (z - PI_LO) - PI,
        }
    }

    pub fn asin(x: f64) -> f64 {
        const PIO2_HI: f64 = 1.57079632679489655800e+00;
        const PIO2_LO: f64 = 6.12323399573676603587e-17;
        const PIO4_HI: f64 = 7.85398163397448278999e-01;
        const PS: [f64; 6] = [
            1.66666666666666657415e-01,
            -3.25565818622400915405e-01,
            2.01212532134862925881e-01,
            -4.00555345006794114027e-02,
            7.91534994289814532176e-04,
            3.47933107596021167570e-05,
        ];
        const QS: [f64; 4] = [
            -2.40339491173441421878e+00,
            2.02094576023350569471e+00,
            -6.88283971605453293030e-01,
            7.70381505559019352791e-02,
        ];
        let pq = |t: f64| {
            let p = t * (PS[0] + t * (PS[1] + t * (PS[2] + t * (PS[3] + t * (PS[4] + t * PS[5])))));
            let q = 1.0 + t * (QS[0] + t * (QS[1] + t * (QS[2] + t * QS[3])));
            (p, q)
        };
        let ix = hi(x) & 0x7fffffff;
        if ix >= 0x3ff00000 {
            if ix == 0x3ff00000 && lo(x) == 0 {
                return x * PIO2_HI + x * PIO2_LO;
            }
            return f64::NAN;
        }
        if ix < 0x3fe00000 {
            if ix < 0x3e400000 {
                return x;
            }
            let (p, q) = pq(x * x);
            return x + x * (p / q);
        }
        let t = (1.0 - x.abs()) * 0.5;
        let (p, q) = pq(t);
        let s = t.sqrt();
        let t = if ix >= 0x3fef3333 {
            PIO2_HI - (2.0 * (s + s * (p / q)) - PIO2_LO)
        } else {
            let w = f64::from_bits(s.to_bits() & 0xffffffff_00000000);
            let c = (t - w * w) / (s + w);
            let p = 2.0 * s * (p / q) - (PIO2_LO - 2.0 * c);
            let q = PIO4_HI - 2.0 * w;
            PIO4_HI - (p - q)
        };
        if x.is_sign_negative() {
            -t
        } else {
            t
        }
    }
}
