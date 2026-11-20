//! DDS textures to RGBA8, ported from src/formats/morrowind/mwDdsFile.js: DXT1, DXT3, DXT5 and masked RGB(A).
//! Strict on anything else so odd files fail loudly.

const DDS_MAGIC: u32 = 0x2053_4444;
const DDPF_FOURCC: u32 = 0x4;
const DDPF_RGB: u32 = 0x40;
const DDPF_ALPHAPIXELS: u32 = 0x1;
const FOURCC_DXT1: u32 = 0x3154_5844;
const FOURCC_DXT3: u32 = 0x3354_5844;
const FOURCC_DXT5: u32 = 0x3554_5844;

#[derive(Clone, Debug, PartialEq)]
pub struct Mip {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dds {
    pub width: u32,
    pub height: u32,
    pub mips: Vec<Mip>,
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, String> {
    b.get(at..at + 2).map(|s| u16::from_le_bytes(s.try_into().unwrap())).ok_or_else(|| "decodeDds: truncated".into())
}
fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap())).ok_or_else(|| "decodeDds: truncated".into())
}
fn u8_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at).map(|&v| v as u32).ok_or_else(|| "decodeDds: truncated".into())
}

/// A 5.6.5 colour to 0..255, bit-replicated as GPUs do.
fn unpack565(c: u32) -> [u32; 3] {
    let r = (c >> 11) & 0x1f;
    let g = (c >> 5) & 0x3f;
    let b = c & 0x1f;
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}

#[allow(clippy::too_many_arguments)]
fn decode_block(
    b: &[u8],
    off: usize,
    four_cc: u32,
    out: &mut [u8],
    bx: u32,
    by: u32,
    w: u32,
    h: u32,
) -> Result<(), String> {
    let color_off = if four_cc == FOURCC_DXT1 { off } else { off + 8 }; // alpha block first for DXT3/5
    let c0 = u16_at(b, color_off)? as u32;
    let c1 = u16_at(b, color_off + 2)? as u32;
    let bits = u32_at(b, color_off + 4)?;
    let [r0, g0, b0] = unpack565(c0);
    let [r1, g1, b1] = unpack565(c1);
    let mut pal = [[r0, g0, b0, 255], [r1, g1, b1, 255], [0; 4], [0; 4]];
    if four_cc == FOURCC_DXT1 && c0 <= c1 {
        pal[2] = [(r0 + r1) >> 1, (g0 + g1) >> 1, (b0 + b1) >> 1, 255];
    } else {
        pal[2] = [(2 * r0 + r1 + 1) / 3, (2 * g0 + g1 + 1) / 3, (2 * b0 + b1 + 1) / 3, 255];
        pal[3] = [(r0 + 2 * r1 + 1) / 3, (g0 + 2 * g1 + 1) / 3, (b0 + 2 * b1 + 1) / 3, 255];
    }
    let mut a_pal = [0u32; 8];
    let (mut lo, mut hi) = (0u32, 0u32);
    if four_cc == FOURCC_DXT5 {
        let a0 = u8_at(b, off)?;
        let a1 = u8_at(b, off + 1)?;
        lo = u8_at(b, off + 2)? | (u8_at(b, off + 3)? << 8) | (u8_at(b, off + 4)? << 16);
        hi = u8_at(b, off + 5)? | (u8_at(b, off + 6)? << 8) | (u8_at(b, off + 7)? << 16);
        a_pal[0] = a0;
        a_pal[1] = a1;
        if a0 > a1 {
            for i in 1..=6 {
                a_pal[1 + i as usize] = ((7 - i) * a0 + i * a1 + 3) / 7;
            }
        } else {
            for i in 1..=4 {
                a_pal[1 + i as usize] = ((5 - i) * a0 + i * a1 + 2) / 5;
            }
            a_pal[6] = 0;
            a_pal[7] = 255;
        }
    }
    for py in 0..4 {
        let y = by * 4 + py;
        if y >= h {
            break;
        }
        for px in 0..4 {
            let x = bx * 4 + px;
            if x >= w {
                continue;
            }
            let idx = (bits >> ((py * 4 + px) * 2)) & 0x3;
            let [r, g, bl, a] = pal[idx as usize];
            let texel = py * 4 + px;
            let alpha = if four_cc == FOURCC_DXT3 {
                let nib = (u16_at(b, off + py as usize * 2)? as u32 >> (px * 4)) & 0xf;
                (nib << 4) | nib
            } else if four_cc == FOURCC_DXT5 {
                let t3 = texel * 3;
                let i = if texel < 8 { (lo >> t3) & 7 } else { (hi >> (t3 - 24)) & 7 };
                a_pal[i as usize]
            } else {
                a
            };
            let o = ((y * w + x) * 4) as usize;
            out[o..o + 4].copy_from_slice(&[r as u8, g as u8, bl as u8, alpha as u8]);
        }
    }
    Ok(())
}

/// Rightmost set-bit shift and width of a channel mask.
fn mask_shift(mask: u32) -> (u32, u32) {
    if mask == 0 {
        return (0, 0);
    }
    (mask.trailing_zeros(), (mask >> mask.trailing_zeros()).trailing_ones())
}

fn channel(px: u32, mask: u32, (shift, bits): (u32, u32)) -> u8 {
    if bits == 0 {
        return 0;
    }
    // JS's `1 << bits` is an i32 shift (a 31- or 32-bit mask wraps), and a Uint8Array store is ToUint8: an
    // infinity or NaN is 0, anything else truncates and wraps modulo 256.
    let v = (((px & mask) >> shift) as f64 * 255.0) / (1i32.wrapping_shl(bits) as f64 - 1.0);
    if v.is_finite() {
        (v.trunc() as i64).rem_euclid(256) as u8
    } else {
        0
    }
}

/// The most RGBA bytes one mip level may decode to: a 8192 x 8192 texture. Players supply these files.
const MAX_LEVEL_BYTES: u64 = 1 << 28;

/// Decode a DDS file to RGBA8 mip levels; `levels` caps how many from the top (None: the whole chain).
pub fn decode_dds(bytes: &[u8], levels: Option<u32>) -> Result<Dds, String> {
    if bytes.len() < 128 || u32_at(bytes, 0)? != DDS_MAGIC {
        return Err("decodeDds: not a DDS file".into());
    }
    if u32_at(bytes, 4)? != 124 {
        return Err("decodeDds: bad header size".into());
    }
    let height = u32_at(bytes, 12)?;
    let width = u32_at(bytes, 16)?;
    let cap = levels.filter(|&l| l > 0).unwrap_or(u32::MAX);
    let count = u32_at(bytes, 28)?.max(1).min(cap);
    let pf_flags = u32_at(bytes, 80)?;
    let four_cc = u32_at(bytes, 84)?;
    let bit_count = u32_at(bytes, 88)?;
    let masks = [u32_at(bytes, 92)?, u32_at(bytes, 96)?, u32_at(bytes, 100)?, u32_at(bytes, 104)?];
    let mut mips = Vec::new();
    let mut off = 128usize;
    let (mut w, mut h) = (width, height);
    for _ in 0..count {
        let size = w as u64 * h as u64 * 4;
        if size > MAX_LEVEL_BYTES {
            return Err(format!("decodeDds: {w}x{h} is too large"));
        }
        let mut rgba = vec![0u8; size as usize];
        if pf_flags & DDPF_FOURCC != 0 {
            if ![FOURCC_DXT1, FOURCC_DXT3, FOURCC_DXT5].contains(&four_cc) {
                return Err(format!("decodeDds: unsupported fourCC 0x{four_cc:x}"));
            }
            let block = if four_cc == FOURCC_DXT1 { 8 } else { 16 };
            let bw = ((w + 3) >> 2).max(1);
            let bh = ((h + 3) >> 2).max(1);
            if off + (bw * bh * block) as usize > bytes.len() {
                return Err("decodeDds: truncated".into()); // the JS's DataView read throws on the same block
            }
            for by in 0..bh {
                for bx in 0..bw {
                    decode_block(bytes, off + ((by * bw + bx) * block) as usize, four_cc, &mut rgba, bx, by, w, h)?;
                }
            }
            off += (bw * bh * block) as usize;
        } else if pf_flags & DDPF_RGB != 0 {
            let per = (bit_count >> 3) as usize;
            if !(1..=4).contains(&per) {
                return Err(format!("decodeDds: bad bit count {bit_count}"));
            }
            let shifts = masks.map(mask_shift);
            let has_alpha = pf_flags & DDPF_ALPHAPIXELS != 0 && masks[3] != 0;
            for i in 0..(w * h) as usize {
                let mut px = 0u32;
                for k in 0..per {
                    // Past the end the JS reads undefined, which shifts as 0: a truncated level decodes black.
                    px |= bytes.get(off + i * per + k).map_or(0, |&b| b as u32) << (8 * k);
                }
                let o = i * 4;
                for c in 0..3 {
                    rgba[o + c] = channel(px, masks[c], shifts[c]);
                }
                rgba[o + 3] = if has_alpha { channel(px, masks[3], shifts[3]) } else { 255 };
            }
            off += (w * h) as usize * per;
        } else {
            return Err("decodeDds: unsupported pixel format".into());
        }
        mips.push(Mip { width: w, height: h, rgba });
        w = (w >> 1).max(1);
        h = (h >> 1).max(1);
    }
    Ok(Dds { width, height, mips })
}
