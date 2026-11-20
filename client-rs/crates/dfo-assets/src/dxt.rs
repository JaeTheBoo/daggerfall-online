//! DXT1 / DXT5 (BC1 / BC3) block decoding to RGBA8, as src/formats/dxt.js decodes the textures a Unity AssetBundle
//! stores compressed (TextureFormat 10 DXT1, 12 DXT5). Endpoint interpolation is the integer form with truncation
//! ((2a + b) / 3). Rows come out in block order (Unity's bottom-up); the caller flips.

fn rgb565(v: u32) -> [u32; 3] {
    let (r, g, b) = ((v >> 11) & 31, (v >> 5) & 63, v & 31);
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}

/// One colour block (8 bytes) at texel (x0, y0); `dxt1` enables the 3-colour + transparent mode for c0 <= c1.
#[allow(clippy::too_many_arguments)]
fn colour_block(src: &[u8], out: &mut [u8], width: usize, height: usize, x0: usize, y0: usize, dxt1: bool) {
    let c0 = src[0] as u32 | (src[1] as u32) << 8;
    let c1 = src[2] as u32 | (src[3] as u32) << 8;
    let (p0, p1) = (rgb565(c0), rgb565(c1));
    let mut pal = [p0, p1, [0; 3], [0; 3]];
    let mut alpha = [255u8; 4];
    if !dxt1 || c0 > c1 {
        for i in 0..3 {
            pal[2][i] = (2 * p0[i] + p1[i]) / 3;
            pal[3][i] = (p0[i] + 2 * p1[i]) / 3;
        }
    } else {
        for i in 0..3 {
            pal[2][i] = (p0[i] + p1[i]) >> 1;
        }
        alpha[3] = 0;
    }
    for y in 0..4 {
        let row = src[4 + y];
        for x in 0..4 {
            let (px, py) = (x0 + x, y0 + y);
            if px >= width || py >= height {
                continue;
            }
            let sel = ((row >> (x * 2)) & 3) as usize;
            let o = (py * width + px) * 4;
            out[o] = pal[sel][0] as u8;
            out[o + 1] = pal[sel][1] as u8;
            out[o + 2] = pal[sel][2] as u8;
            out[o + 3] = alpha[sel];
        }
    }
}

/// One DXT5 alpha block (8 bytes) into the alpha channel.
fn alpha_block(src: &[u8], out: &mut [u8], width: usize, height: usize, x0: usize, y0: usize) {
    let (a0, a1) = (src[0] as u32, src[1] as u32);
    let mut pal = [a0, a1, 0, 0, 0, 0, 0, 0];
    if a0 > a1 {
        for i in 1..=6 {
            pal[i + 1] = ((7 - i as u32) * a0 + i as u32 * a1) / 7;
        }
    } else {
        for i in 1..=4 {
            pal[i + 1] = ((5 - i as u32) * a0 + i as u32 * a1) / 5;
        }
        pal[6] = 0;
        pal[7] = 255;
    }
    // 48 selector bits, little-endian, 3 per texel: two 24-bit words hold them with no field straddling.
    let lo = src[2] as u32 | (src[3] as u32) << 8 | (src[4] as u32) << 16;
    let hi = src[5] as u32 | (src[6] as u32) << 8 | (src[7] as u32) << 16;
    for t in 0..16 {
        let sel = if t < 8 { (lo >> (t * 3)) & 7 } else { (hi >> ((t - 8) * 3)) & 7 };
        let (px, py) = (x0 + (t & 3), y0 + (t >> 2));
        if px >= width || py >= height {
            continue;
        }
        out[(py * width + px) * 4 + 3] = pal[sel as usize] as u8;
    }
}

/// src/formats/dxt.js dxtDecode: a DXT1 (`dxt5` false) or DXT5 image to RGBA8, rows in the order the blocks are stored.
pub fn dxt_decode(src: &[u8], width: usize, height: usize, dxt5: bool) -> Result<Vec<u8>, String> {
    let (bw, bh) = (width.div_ceil(4), height.div_ceil(4));
    let block_bytes = if dxt5 { 16 } else { 8 };
    if src.len() < bw * bh * block_bytes {
        return Err(format!("dxt: {} bytes for {bw}x{bh} blocks of {block_bytes}", src.len()));
    }
    let mut out = vec![0u8; width * height * 4];
    let mut off = 0;
    for by in 0..bh {
        for bx in 0..bw {
            if dxt5 {
                colour_block(&src[off + 8..], &mut out, width, height, bx * 4, by * 4, false);
                alpha_block(&src[off..], &mut out, width, height, bx * 4, by * 4);
            } else {
                colour_block(&src[off..], &mut out, width, height, bx * 4, by * 4, true);
            }
            off += block_bytes;
        }
    }
    Ok(out)
}
