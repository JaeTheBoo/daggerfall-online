//! The Aetherbright (src/characters/dwarvenDragonShiny.js): the brass Dwarven dragon's art turned cold blue, the
//! wing membrane violet and the greys cooled, by rewriting an indexed PNG's palette and its chunk CRC. Any other
//! bytes come back as they were, so a truecolour picture draws brass rather than not at all.

/// Hues in degrees and the band the wings' membrane is read in.
pub const AETHER_HUE: f64 = 200.0;
pub const AETHER_WING_HUE: f64 = 275.0;
pub const WING_LO: f64 = 45.0;
pub const WING_HI: f64 = 75.0;
/// Under this saturation a colour is a grey: cooled, never turned.
pub const GREY_SAT: f64 = 0.15;

fn hsv(r: f64, g: f64, b: f64) -> [f64; 3] {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let mut h = 0.0;
    if d > 0.0 {
        h = if mx == r {
            60.0 * (((g - b) / d) % 6.0)
        } else if mx == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
    }
    [(h + 360.0) % 360.0, if mx > 0.0 { d / mx } else { 0.0 }, mx]
}

// Math.round: halves go up.
fn byte(q: f64) -> u8 {
    (q * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
}

fn rgb(h: f64, s: f64, v: f64) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let [r, g, b] = if h < 60.0 {
        [c, x, 0.0]
    } else if h < 120.0 {
        [x, c, 0.0]
    } else if h < 180.0 {
        [0.0, c, x]
    } else if h < 240.0 {
        [0.0, x, c]
    } else if h < 300.0 {
        [x, 0.0, c]
    } else {
        [c, 0.0, x]
    };
    [byte(r + m), byte(g + m), byte(b + m)]
}

/// One colour of the brass dragon as the Aetherbright wears it.
pub fn aetherbright_colour(r: u8, g: u8, b: u8) -> [u8; 3] {
    let [h, s, v] = hsv(f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    if s < GREY_SAT {
        return rgb(AETHER_HUE + 10.0, s.max(0.08), v);
    }
    if (WING_LO..WING_HI).contains(&h) {
        return rgb(AETHER_WING_HUE, (s * 1.1).min(1.0), v);
    }
    rgb(AETHER_HUE, (s * 1.05).min(1.0), (v * 1.08).min(1.0))
}

/// A PLTE chunk's body turned entry by entry; a trailing partial entry stays zero.
pub fn aetherbright_palette(plte: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; plte.len()];
    for (o, p) in out.chunks_exact_mut(3).zip(plte.chunks_exact(3)) {
        o.copy_from_slice(&aetherbright_colour(p[0], p[1], p[2]));
    }
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

const PNG_SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// An indexed PNG with its palette turned and the chunk's CRC written again; any other bytes as they came.
pub fn aetherbright_png(png: &[u8]) -> Vec<u8> {
    if png.len() < 8 || png[..8] != PNG_SIG {
        return png.to_vec();
    }
    let mut out = png.to_vec();
    let mut i = 8;
    while i + 12 <= out.len() {
        let n = u32::from_be_bytes([out[i], out[i + 1], out[i + 2], out[i + 3]]) as usize;
        if i + 12 + n > out.len() {
            return png.to_vec();
        }
        match &out[i + 4..i + 8] {
            b"PLTE" => {
                let turned = aetherbright_palette(&out[i + 8..i + 8 + n]);
                out[i + 8..i + 8 + n].copy_from_slice(&turned);
                let crc = crc32(&out[i + 4..i + 8 + n]);
                out[i + 8 + n..i + 12 + n].copy_from_slice(&crc.to_be_bytes());
                return out;
            }
            // A palette comes before the pixels, or not at all.
            b"IDAT" | b"IEND" => return png.to_vec(),
            _ => i += 12 + n,
        }
    }
    png.to_vec()
}
