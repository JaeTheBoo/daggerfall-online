//! BC7 (BPTC, Unity TextureFormat 25) block decoding to RGBA8, as src/formats/bc7.js decodes it: the D3D11 /
//! KHR_texture_BPTC layout (8 modes, 1-3 subsets, 64-entry partition tables, the 2/3/4-bit index weights). Rows come
//! out in block order (Unity's bottom-up); the bundle reader flips.

const WEIGHTS2: [u32; 4] = [0, 21, 43, 64];
const WEIGHTS3: [u32; 8] = [0, 9, 18, 27, 37, 46, 55, 64];
const WEIGHTS4: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// Two-subset partitions: one digit per texel, row-major 4x4.
const P2: [&[u8; 16]; 64] = [
    b"0011001100110011",
    b"0001000100010001",
    b"0111011101110111",
    b"0001001100110111",
    b"0000000100010011",
    b"0011011101111111",
    b"0001001101111111",
    b"0000000100110111",
    b"0000000000010011",
    b"0011011111111111",
    b"0000000101111111",
    b"0000000000010111",
    b"0001011111111111",
    b"0000000011111111",
    b"0000111111111111",
    b"0000000000001111",
    b"0000100011101111",
    b"0111000100000000",
    b"0000000010001110",
    b"0111001100010000",
    b"0011000100000000",
    b"0000100011001110",
    b"0000000010001100",
    b"0111001100110001",
    b"0011000100010000",
    b"0000100010001100",
    b"0110011001100110",
    b"0011011001101100",
    b"0001011111101000",
    b"0000111111110000",
    b"0111000110001110",
    b"0011100110011100",
    b"0101010101010101",
    b"0000111100001111",
    b"0101101001011010",
    b"0011001111001100",
    b"0011110000111100",
    b"0101010110101010",
    b"0110100101101001",
    b"0101101010100101",
    b"0111001111001110",
    b"0001001111001000",
    b"0011001001001100",
    b"0011101111011100",
    b"0110100110010110",
    b"0011110011000011",
    b"0110011010011001",
    b"0000011001100000",
    b"0100111001000000",
    b"0010011100100000",
    b"0000001001110010",
    b"0000010011100100",
    b"0110110010010011",
    b"0011011011001001",
    b"0110001110011100",
    b"0011100111000110",
    b"0110110011001001",
    b"0110001100111001",
    b"0111111010000001",
    b"0001100011100111",
    b"0000111100110011",
    b"0011001111110000",
    b"0010001011101110",
    b"0100010001110111",
];
/// Three-subset partitions.
const P3: [&[u8; 16]; 64] = [
    b"0011001102212222",
    b"0001001122112221",
    b"0000200122112211",
    b"0222002200110111",
    b"0000000011221122",
    b"0011001100220022",
    b"0022002211111111",
    b"0011001122112211",
    b"0000000011112222",
    b"0000111111112222",
    b"0000111122222222",
    b"0012001200120012",
    b"0112011201120112",
    b"0122012201220122",
    b"0011011211221222",
    b"0011200122002220",
    b"0001001101121122",
    b"0111001120012200",
    b"0000112211221122",
    b"0022002200221111",
    b"0111011102220222",
    b"0001000122212221",
    b"0000001101220122",
    b"0000110022102210",
    b"0122012200110000",
    b"0012001211222222",
    b"0110122112210110",
    b"0000011012211221",
    b"0022110211020022",
    b"0110011020022222",
    b"0011012201220011",
    b"0000200022112221",
    b"0000000211221222",
    b"0222002200120011",
    b"0011001200220222",
    b"0120012001200120",
    b"0000111122220000",
    b"0120120120120120",
    b"0120201212010120",
    b"0011220011220011",
    b"0011112222000011",
    b"0101010122222222",
    b"0000000021212121",
    b"0022112200221122",
    b"0022001100220011",
    b"0220122102201221",
    b"0101222222220101",
    b"0000212121212121",
    b"0101010101012222",
    b"0222011102220111",
    b"0002111200021112",
    b"0000211221122112",
    b"0222011101110222",
    b"0002111211120002",
    b"0110011001102222",
    b"0000000021122112",
    b"0110011022222222",
    b"0022001100110022",
    b"0022112211220022",
    b"0000000000002112",
    b"0002000100020001",
    b"0222122202221222",
    b"0101222222222222",
    b"0111201122012220",
];
/// Anchor (fix-up) indices.
const A2: [usize; 64] = [
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 2, 8, 2, 2, 8, 8, 15, 2, 8, 2, 2, 8, 8, 2, 2,
    15, 15, 6, 8, 2, 8, 15, 15, 2, 8, 2, 2, 2, 15, 15, 6, 6, 2, 6, 8, 15, 15, 2, 2, 15, 15, 15, 15, 15, 2, 2, 15,
];
const A3A: [usize; 64] = [
    3, 3, 15, 15, 8, 3, 15, 15, 8, 8, 6, 6, 6, 5, 3, 3, 3, 3, 8, 15, 3, 3, 6, 10, 5, 8, 8, 6, 8, 5, 15, 15, 8, 15, 3,
    5, 6, 10, 8, 15, 15, 3, 15, 5, 15, 15, 15, 15, 3, 15, 5, 5, 5, 8, 5, 10, 5, 10, 8, 13, 15, 12, 3, 3,
];
const A3B: [usize; 64] = [
    15, 8, 8, 3, 15, 15, 3, 8, 15, 15, 15, 15, 15, 15, 15, 8, 15, 8, 15, 3, 15, 8, 15, 8, 3, 15, 6, 10, 15, 15, 10, 8,
    15, 3, 15, 10, 10, 8, 9, 10, 6, 15, 8, 15, 3, 6, 6, 8, 15, 3, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 3, 15, 15, 8,
];

/// Per mode: subsets, partition bits, rotation bits, index-select bit, colour bits, alpha bits, endpoint P-bits,
/// shared P-bits, index bits, second index bits.
const MODES: [[u32; 10]; 8] = [
    [3, 4, 0, 0, 4, 0, 1, 0, 3, 0],
    [2, 6, 0, 0, 6, 0, 0, 1, 3, 0],
    [3, 6, 0, 0, 5, 0, 0, 0, 2, 0],
    [2, 6, 0, 0, 7, 0, 1, 0, 2, 0],
    [1, 0, 2, 1, 5, 6, 0, 0, 2, 3],
    [1, 0, 2, 0, 7, 8, 0, 0, 2, 2],
    [1, 0, 0, 0, 7, 7, 1, 0, 4, 0],
    [2, 6, 0, 0, 5, 5, 1, 0, 2, 0],
];

struct Bits<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn get(&mut self, n: u32) -> u32 {
        let mut v = 0;
        for i in 0..n as usize {
            let p = self.pos + i;
            v |= ((self.src[p >> 3] as u32 >> (p & 7)) & 1) << i;
        }
        self.pos += n as usize;
        v
    }
}

fn interp(e0: u32, e1: u32, w: u32) -> u32 {
    ((64 - w) * e0 + w * e1 + 32) >> 6
}

fn weights_for(bits: u32) -> &'static [u32] {
    match bits {
        2 => &WEIGHTS2,
        3 => &WEIGHTS3,
        _ => &WEIGHTS4,
    }
}

/// src/formats/bc7.js decodeBc7Block: one 16-byte block into 16 RGBA texels, row-major.
pub fn decode_bc7_block(block: &[u8], px: &mut [u8; 64]) {
    let mode = (0..8).find(|m| (block[0] >> m) & 1 != 0);
    let Some(mode) = mode else {
        // reserved: transparent black, as the spec says
        px.fill(0);
        return;
    };
    let [ns, pb, rb, isb, cb, ab, epb, spb, ib, ib2] = MODES[mode];
    let mut r = Bits { src: block, pos: 0 };
    r.get(mode as u32 + 1);
    let partition = r.get(pb) as usize;
    let rotation = r.get(rb);
    let idx_sel = r.get(isb);
    let n_end = (ns * 2) as usize;
    let mut ep = [[0u32, 0, 0, 255]; 6];
    for c in 0..3 {
        for e in ep.iter_mut().take(n_end) {
            e[c] = r.get(cb);
        }
    }
    if ab != 0 {
        for e in ep.iter_mut().take(n_end) {
            e[3] = r.get(ab);
        }
    }
    let (mut c_bits, mut a_bits) = (cb, ab);
    if epb != 0 {
        for e in ep.iter_mut().take(n_end) {
            let p = r.get(1);
            for c in e.iter_mut().take(3) {
                *c = (*c << 1) | p;
            }
            if ab != 0 {
                e[3] = (e[3] << 1) | p;
            }
        }
        c_bits += 1;
        if ab != 0 {
            a_bits += 1;
        }
    } else if spb != 0 {
        for s in 0..ns as usize {
            let p = r.get(1);
            for e in &mut ep[s * 2..s * 2 + 2] {
                for c in e.iter_mut().take(3) {
                    *c = (*c << 1) | p;
                }
            }
        }
        c_bits += 1;
    }
    for e in ep.iter_mut().take(n_end) {
        for c in e.iter_mut().take(3) {
            let v = *c << (8 - c_bits);
            *c = v | (v >> c_bits);
        }
        if ab != 0 {
            let v = e[3] << (8 - a_bits);
            e[3] = v | (v >> a_bits);
        }
    }
    let part: Option<&[u8; 16]> = match ns {
        1 => None,
        2 => Some(P2[partition]),
        _ => Some(P3[partition]),
    };
    let is_anchor = |i: usize| {
        i == 0 || (ns == 2 && i == A2[partition]) || (ns == 3 && (i == A3A[partition] || i == A3B[partition]))
    };
    let mut idx = [0usize; 16];
    for (i, x) in idx.iter_mut().enumerate() {
        *x = r.get(if is_anchor(i) { ib - 1 } else { ib }) as usize;
    }
    let mut idx2 = [0usize; 16];
    if ib2 != 0 {
        for (i, x) in idx2.iter_mut().enumerate() {
            *x = r.get(if i == 0 { ib2 - 1 } else { ib2 }) as usize;
        }
    }
    let w1 = weights_for(ib);
    let w2 = weights_for(ib2);
    for i in 0..16 {
        let s = part.map_or(0, |p| (p[i] - b'0') as usize);
        let (e0, e1) = (ep[s * 2], ep[s * 2 + 1]);
        let (cw, aw) = if ib2 != 0 {
            if idx_sel != 0 {
                (w2[idx2[i]], w1[idx[i]])
            } else {
                (w1[idx[i]], w2[idx2[i]])
            }
        } else {
            (w1[idx[i]], w1[idx[i]])
        };
        let mut t =
            [interp(e0[0], e1[0], cw), interp(e0[1], e1[1], cw), interp(e0[2], e1[2], cw), interp(e0[3], e1[3], aw)];
        if (1..=3).contains(&rotation) {
            t.swap(3, rotation as usize - 1);
        }
        for (k, v) in t.iter().enumerate() {
            px[i * 4 + k] = *v as u8;
        }
    }
}

/// src/formats/bc7.js bc7Decode: a BC7 mip-0 run to RGBA8, block order (bottom-up for Unity).
pub fn bc7_decode(src: &[u8], width: usize, height: usize) -> Result<Vec<u8>, String> {
    let (bw, bh) = (width.div_ceil(4), height.div_ceil(4));
    if src.len() < bw * bh * 16 {
        return Err(format!("bc7: {} bytes for {width}x{height} (needs {})", src.len(), bw * bh * 16));
    }
    let mut out = vec![0u8; width * height * 4];
    let mut px = [0u8; 64];
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 16;
            decode_bc7_block(&src[off..off + 16], &mut px);
            for y in 0..4 {
                let ty = by * 4 + y;
                if ty >= height {
                    break;
                }
                for x in 0..4 {
                    let tx = bx * 4 + x;
                    if tx >= width {
                        break;
                    }
                    let (s, d) = ((y * 4 + x) * 4, (ty * width + tx) * 4);
                    out[d..d + 4].copy_from_slice(&px[s..s + 4]);
                }
            }
        }
    }
    Ok(out)
}
