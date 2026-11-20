//! Unity Crunch, TextureFormat 28 (DXT1Crunched) and 29 (DXT5Crunched), back to plain DXT1/DXT5 blocks, as
//! src/formats/crunch.js unpacks it: the decoder half of crnlib's crnd (the header, the canonical-Huffman symbol
//! codec, the four palettes, unpack_dxt1 / unpack_dxt5). Only the DXT1 and DXT5 families; the others are refused.
//! Out: the level's DXT blocks, row-major, ready for `dxt::dxt_decode`.
//!
//! Departure: a stream shorter than its own header or offsets is an error here; the JS reads `undefined` and goes on.

const FMT_DXT1: u8 = 0;
const DXT5_FAMILY: [u8; 5] = [2, 3, 4, 5, 6];
const MAX_SUPPORTED_SYMS: u32 = 8192;
const TOTAL_BITS_MAX_SYMS: u32 = 14;
const MOST_PROBABLE_CODELENGTH_CODES: [usize; 21] =
    [17, 18, 19, 20, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15, 16];
const DXT5_FROM_LINEAR: [u32; 8] = [0, 2, 3, 4, 5, 6, 7, 1];
const FAST: u32 = 10;

type R<T> = Result<T, String>;

fn err<T>(m: &str) -> R<T> {
    Err(format!("crunch: {m}"))
}

/// Big-endian packed unsigned (crn_packed_uint<N>).
fn be(b: &[u8], o: usize, n: usize) -> R<u32> {
    let s = b.get(o..o + n).ok_or("crunch: short header")?;
    Ok(s.iter().fold(0u32, |v, &x| (v << 8) | x as u32))
}

#[derive(Clone, Copy)]
struct Pal {
    ofs: usize,
    size: usize,
    num: usize,
}

struct Header {
    width: u32,
    height: u32,
    levels: usize,
    faces: usize,
    format: u8,
    color_endpoints: Pal,
    color_selectors: Pal,
    alpha_endpoints: Pal,
    alpha_selectors: Pal,
    tables_size: usize,
    tables_ofs: usize,
    level_ofs: Vec<usize>,
}

fn read_header(b: &[u8]) -> R<Header> {
    if b.len() < 62 || be(b, 0, 2)? != ((0x48 << 8) | 0x78) {
        return err("not a CRN stream");
    }
    let pal = |o: usize| -> R<Pal> {
        Ok(Pal { ofs: be(b, o, 3)? as usize, size: be(b, o + 3, 3)? as usize, num: be(b, o + 6, 2)? as usize })
    };
    let levels = be(b, 16, 1)? as usize;
    let mut level_ofs = Vec::with_capacity(levels);
    for i in 0..levels {
        level_ofs.push(be(b, 70 + i * 4, 4)? as usize);
    }
    Ok(Header {
        width: be(b, 12, 2)?,
        height: be(b, 14, 2)?,
        levels,
        faces: b[17] as usize,
        format: b[18],
        color_endpoints: pal(33)?,
        color_selectors: pal(41)?,
        alpha_endpoints: pal(49)?,
        alpha_selectors: pal(57)?,
        tables_size: be(b, 65, 2)? as usize,
        tables_ofs: be(b, 67, 3)? as usize,
        level_ofs,
    })
}

/// A canonical Huffman model from code sizes (codes by length, then by symbol), with a 10-bit fast table.
struct Model {
    counts: [u32; 17],
    first: [i32; 17],
    offset: [usize; 17],
    sorted: Vec<u16>,
    fast: Vec<i32>,
}

fn make_model(sizes: &[u8]) -> Model {
    let mut counts = [0u32; 17];
    for &s in sizes {
        if s != 0 {
            counts[s as usize] += 1;
        }
    }
    let (mut first, mut offset) = ([0i32; 17], [0usize; 17]);
    let (mut code, mut used) = (0i32, 0usize);
    for len in 1..=16 {
        first[len] = code;
        offset[len] = used;
        code = (code + counts[len] as i32) << 1;
        used += counts[len] as usize;
    }
    let mut cursor = offset;
    let mut sorted = vec![0u16; used];
    for (sym, &s) in sizes.iter().enumerate() {
        if s != 0 {
            sorted[cursor[s as usize]] = sym as u16;
            cursor[s as usize] += 1;
        }
    }
    let mut fast = vec![-1i32; 1 << FAST];
    for len in 1..=FAST as usize {
        for i in 0..counts[len] as usize {
            let c = first[len] + i as i32;
            let sym = sorted[offset[len] + i] as i32;
            let shift = FAST as usize - len;
            for k in 0..1usize << shift {
                fast[((c as usize) << shift) | k] = ((len as i32) << 16) | sym;
            }
        }
    }
    Model { counts, first, offset, sorted, fast }
}

/// The symbol codec: MSB-first bits, bytes past the end read as zero.
struct Codec<'a> {
    b: &'a [u8],
    p: usize,
    end: usize,
    bits: u64,
    n: u32,
}

impl<'a> Codec<'a> {
    fn new(b: &'a [u8], ofs: usize, size: usize) -> Self {
        Codec { b, p: ofs, end: ofs + size, bits: 0, n: 0 }
    }
    fn fill(&mut self, k: u32) {
        while self.n < k {
            let c = if self.p < self.end { self.b.get(self.p).copied().unwrap_or(0) } else { 0 };
            self.p += 1;
            self.bits = (self.bits * 256 + c as u64) % (1 << 32);
            self.n += 8;
        }
    }
    fn peek(&mut self, k: u32) -> u32 {
        self.fill(k);
        ((self.bits >> (self.n - k)) % (1u64 << k)) as u32
    }
    fn skip(&mut self, k: u32) {
        self.n -= k;
        self.bits %= 1u64 << self.n;
    }
    fn get_bits(&mut self, k: u32) -> u32 {
        if k == 0 {
            return 0;
        }
        if k > 16 {
            let a = self.get_bits(k - 16);
            return a * 65536 + self.get_bits(16);
        }
        let v = self.peek(k);
        self.skip(k);
        v
    }
    fn decode(&mut self, m: &Model) -> R<u32> {
        let t = m.fast[self.peek(FAST) as usize];
        if t >= 0 {
            self.skip((t as u32) >> 16);
            return Ok((t & 0xffff) as u32);
        }
        let mut code = 0i32;
        for len in 1..=16 {
            code = (code << 1) | self.get_bits(1) as i32;
            let i = code - m.first[len];
            if i >= 0 && (i as u32) < m.counts[len] {
                return Ok(m.sorted[m.offset[len] + i as usize] as u32);
            }
        }
        err("bad Huffman code")
    }
    fn receive_model(&mut self) -> R<Model> {
        let total = self.get_bits(TOTAL_BITS_MAX_SYMS);
        if total == 0 {
            return Ok(make_model(&[]));
        }
        if total > MAX_SUPPORTED_SYMS {
            return err("too many symbols");
        }
        let total = total as usize;
        let mut sizes = vec![0u8; total];
        let n_codes = self.get_bits(5) as usize;
        if !(1..=21).contains(&n_codes) {
            return err("bad code-length table");
        }
        let mut cl = [0u8; 21];
        for &c in MOST_PROBABLE_CODELENGTH_CODES.iter().take(n_codes) {
            cl[c] = self.get_bits(3) as u8;
        }
        let dm = make_model(&cl);
        let mut ofs = 0;
        while ofs < total {
            let left = total - ofs;
            let code = self.decode(&dm)?;
            if code <= 16 {
                sizes[ofs] = code as u8;
                ofs += 1;
            } else if code == 17 || code == 18 {
                let len = if code == 17 { self.get_bits(3) + 3 } else { self.get_bits(7) + 11 } as usize;
                if len > left {
                    return err("run");
                }
                ofs += len;
            } else {
                let len = if code == 19 { self.get_bits(2) + 3 } else { self.get_bits(6) + 7 } as usize;
                if ofs == 0 || len > left {
                    return err("repeat");
                }
                let prev = sizes[ofs - 1];
                if prev == 0 {
                    return err("repeat of zero");
                }
                sizes[ofs..ofs + len].fill(prev);
                ofs += len;
            }
        }
        Ok(make_model(&sizes))
    }
}

/// One mip level unpacked: `dxt5` false is DXT1.
pub struct Unpacked {
    pub dxt5: bool,
    pub width: u32,
    pub height: u32,
    pub blocks: Vec<u8>,
}

fn need(m: &Option<Model>) -> R<&Model> {
    m.as_ref().ok_or_else(|| "crunch: no delta model".to_string())
}

/// src/formats/crunch.js unpackUnityCrunch: one mip level of a Unity crunch stream to DXT blocks.
pub fn unpack_unity_crunch(b: &[u8], level: usize) -> R<Unpacked> {
    let h = read_header(b)?;
    let is_dxt1 = h.format == FMT_DXT1;
    if !is_dxt1 && !DXT5_FAMILY.contains(&h.format) {
        return Err(format!("crunch: format {} is not a DXT1/DXT5 family this reader decodes", h.format));
    }
    if level >= h.levels {
        return err("no such level");
    }
    let mut t = Codec::new(b, h.tables_ofs, h.tables_size);
    let ref_model = t.receive_model()?;
    let (mut ep_delta, mut sel_delta): ([Option<Model>; 2], [Option<Model>; 2]) = ([None, None], [None, None]);
    if h.color_endpoints.num != 0 {
        ep_delta[0] = Some(t.receive_model()?);
        sel_delta[0] = Some(t.receive_model()?);
    }
    if h.alpha_endpoints.num != 0 {
        ep_delta[1] = Some(t.receive_model()?);
        sel_delta[1] = Some(t.receive_model()?);
    }

    let (mut color_endpoints, mut color_selectors) = (Vec::<u32>::new(), Vec::<u32>::new());
    let (mut alpha_endpoints, mut alpha_selectors) = (Vec::<u16>::new(), Vec::<u16>::new());
    if h.color_endpoints.num != 0 {
        let mut c = Codec::new(b, h.color_endpoints.ofs, h.color_endpoints.size);
        let dm0 = c.receive_model()?;
        let dm1 = c.receive_model()?;
        let (mut a, mut bb, mut cc, mut d, mut e, mut f) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
        for _ in 0..h.color_endpoints.num {
            a = (a + c.decode(&dm0)?) & 31;
            bb = (bb + c.decode(&dm1)?) & 63;
            cc = (cc + c.decode(&dm0)?) & 31;
            d = (d + c.decode(&dm0)?) & 31;
            e = (e + c.decode(&dm1)?) & 63;
            f = (f + c.decode(&dm0)?) & 31;
            color_endpoints.push(cc | (bb << 5) | (a << 11) | (f << 16) | (e << 21) | (d << 27));
        }
        let mut s = Codec::new(b, h.color_selectors.ofs, h.color_selectors.size);
        let dm = s.receive_model()?;
        let mut x = 0u32;
        for _ in 0..h.color_selectors.num {
            for j in (0..32).step_by(4) {
                x ^= s.decode(&dm)? << j;
            }
            color_selectors.push(((x ^ (x << 1)) & 0xaaaa_aaaa) | ((x >> 1) & 0x5555_5555));
        }
    }
    if h.alpha_endpoints.num != 0 {
        let mut c = Codec::new(b, h.alpha_endpoints.ofs, h.alpha_endpoints.size);
        let dm = c.receive_model()?;
        let (mut a, mut bb) = (0u32, 0u32);
        for _ in 0..h.alpha_endpoints.num {
            a = (a + c.decode(&dm)?) & 255;
            bb = (bb + c.decode(&dm)?) & 255;
            alpha_endpoints.push((a | (bb << 8)) as u16);
        }
        let mut s = Codec::new(b, h.alpha_selectors.ofs, h.alpha_selectors.size);
        let sdm = s.receive_model()?;
        let from_linear: Vec<u32> =
            (0..64).map(|i| DXT5_FROM_LINEAR[i & 7] | (DXT5_FROM_LINEAR[i >> 3] << 3)).collect();
        let (mut s0l, mut s1l) = (0u32, 0u32);
        for _ in 0..h.alpha_selectors.num {
            let (mut s0, mut s1) = (0u32, 0u32);
            for j in (0..24).step_by(6) {
                s0l = (s0l ^ (s.decode(&sdm)? << j)) & 0xff_ffff;
                s0 |= from_linear[((s0l >> j) & 0x3f) as usize] << j;
            }
            for j in (0..24).step_by(6) {
                s1l = (s1l ^ (s.decode(&sdm)? << j)) & 0xff_ffff;
                s1 |= from_linear[((s1l >> j) & 0x3f) as usize] << j;
            }
            alpha_selectors.push((s0 & 0xffff) as u16);
            alpha_selectors.push(((s0 >> 16) | (s1 << 8)) as u16);
            alpha_selectors.push((s1 >> 8) as u16);
        }
    }

    let width = (h.width >> level).max(1);
    let height = (h.height >> level).max(1);
    let (bx, by) = (width.div_ceil(4) as usize, height.div_ceil(4) as usize);
    let block_bytes = if is_dxt1 { 8 } else { 16 };
    let mut out = vec![0u8; bx * by * block_bytes];
    let start = h.level_ofs[level];
    let end = if level + 1 < h.levels { h.level_ofs[level + 1] } else { b.len() };
    let mut c = Codec::new(b, start, end.saturating_sub(start));
    let (w, hh) = ((bx + 1) & !1, (by + 1) & !1);
    let (mut buf_ref, mut buf_color, mut buf_alpha) = (vec![0u32; w], vec![0usize; w], vec![0usize; w]);
    let (mut color_idx, mut alpha_idx, mut group) = (0usize, 0usize, 0u32);
    let (n_color, n_alpha) = (color_endpoints.len(), alpha_endpoints.len());
    // An index past a palette reads as 0, as a typed array's `undefined` stores.
    let put = |out: &mut [u8], o: usize, v: u32| out[o..o + 4].copy_from_slice(&v.to_le_bytes());
    for f in 0..h.faces {
        for y in 0..hh {
            for x in 0..w {
                let visible = y < by && x < bx;
                if y & 1 == 0 && x & 1 == 0 {
                    group = c.decode(&ref_model)?;
                }
                let r = if y & 1 != 0 {
                    buf_ref[x]
                } else {
                    let r = group & 3;
                    group >>= 2;
                    buf_ref[x] = group & 3;
                    group >>= 2;
                    r
                };
                if r == 0 {
                    color_idx += c.decode(need(&ep_delta[0])?)? as usize;
                    if color_idx >= n_color {
                        color_idx -= n_color;
                    }
                    buf_color[x] = color_idx;
                    if !is_dxt1 {
                        alpha_idx += c.decode(need(&ep_delta[1])?)? as usize;
                        if alpha_idx >= n_alpha {
                            alpha_idx -= n_alpha;
                        }
                        buf_alpha[x] = alpha_idx;
                    }
                } else if r == 1 {
                    buf_color[x] = color_idx;
                    if !is_dxt1 {
                        buf_alpha[x] = alpha_idx;
                    }
                } else {
                    color_idx = buf_color[x];
                    if !is_dxt1 {
                        alpha_idx = buf_alpha[x];
                    }
                }
                let cs = c.decode(need(&sel_delta[0])?)? as usize;
                let as_ = if is_dxt1 { 0 } else { c.decode(need(&sel_delta[1])?)? as usize };
                if !visible || f != 0 {
                    continue;
                }
                let o = (y * bx + x) * block_bytes;
                let ce = color_endpoints.get(color_idx).copied().unwrap_or(0);
                let csel = color_selectors.get(cs).copied().unwrap_or(0);
                if is_dxt1 {
                    put(&mut out, o, ce);
                    put(&mut out, o + 4, csel);
                } else {
                    let a = as_ * 3;
                    let asel = |i: usize| alpha_selectors.get(i).copied().unwrap_or(0) as u32;
                    let ae = alpha_endpoints.get(alpha_idx).copied().unwrap_or(0) as u32;
                    put(&mut out, o, ae | (asel(a) << 16));
                    put(&mut out, o + 4, asel(a + 1) | (asel(a + 2) << 16));
                    put(&mut out, o + 8, ce);
                    put(&mut out, o + 12, csel);
                }
            }
        }
    }
    Ok(Unpacked { dxt5: !is_dxt1, width, height, blocks: out })
}
