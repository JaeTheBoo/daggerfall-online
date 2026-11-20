//! `src/formats/rawDeflate.js`: raw deflate (RFC 1951, no zlib or gzip wrapper), both ways. The writer is LZ77 over a
//! 32 KiB window (a hash of three bytes, chains of 32) in one final fixed-Huffman block, so the same bytes always
//! pack the same way. The reader takes the whole format: stored, fixed and dynamic blocks.

const LEN_BASE: [u32; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u32; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] =
    [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const CL_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

const WINDOW: usize = 32768;
const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
const CHAIN: usize = 32;
const HASH_BITS: u32 = 15;

/// A code's bits reversed, the order deflate puts a Huffman code on the wire.
fn reverse(mut code: u32, len: u32) -> u32 {
    let mut r = 0;
    for _ in 0..len {
        r = (r << 1) | (code & 1);
        code >>= 1;
    }
    r
}

/// The fixed literal/length code of `sym` as `(bits, length)`: RFC 1951 3.2.6.
fn fixed_lit(sym: u32) -> (u32, u32) {
    match sym {
        0..=143 => (reverse(0x30 + sym, 8), 8),
        144..=255 => (reverse(0x190 + sym - 144, 9), 9),
        256..=279 => (reverse(sym - 256, 7), 7),
        _ => (reverse(0xc0 + sym - 280, 8), 8),
    }
}

/// The table index of the largest base at or under `v`.
fn code_of(base: &[u32], v: u32) -> usize {
    let mut i = base.len() - 1;
    while base[i] > v {
        i -= 1;
    }
    i
}

struct BitOut {
    out: Vec<u8>,
    acc: u32,
    nbits: u32,
}

impl BitOut {
    fn put(&mut self, (bits, len): (u32, u32)) {
        self.acc |= bits << self.nbits;
        self.nbits += len;
        while self.nbits >= 8 {
            self.out.push((self.acc & 255) as u8);
            self.acc >>= 8;
            self.nbits -= 8;
        }
    }
}

/// `deflateRaw`: `input` as one final fixed-Huffman block.
pub fn deflate_raw(input: &[u8]) -> Vec<u8> {
    let mut w = BitOut { out: Vec::new(), acc: 0, nbits: 0 };
    w.put((1, 1));
    w.put((1, 2)); // BFINAL, BTYPE = 01 (fixed Huffman)
    let n = input.len();
    let mask = (1usize << HASH_BITS) - 1;
    let mut head = vec![usize::MAX; 1 << HASH_BITS];
    let mut prev = vec![usize::MAX; WINDOW];
    let hash = |i: usize| {
        ((usize::from(input[i]) << 10) ^ (usize::from(input[i + 1]) << 5) ^ usize::from(input[i + 2])) & mask
    };
    let insert = |i: usize, head: &mut [usize], prev: &mut [usize]| {
        if i + 2 < n {
            let h = hash(i);
            prev[i & (WINDOW - 1)] = head[h];
            head[h] = i;
        }
    };
    let mut i = 0;
    while i < n {
        let (mut best_len, mut best_dist) = (0usize, 0usize);
        if i + MIN_MATCH <= n {
            // usize::MAX is the JS's -1: no candidate
            let mut cand = head[hash(i)];
            let mut chain = CHAIN;
            let max = MAX_MATCH.min(n - i);
            while cand != usize::MAX && i - cand <= WINDOW && chain > 0 {
                chain -= 1;
                let mut l = 0;
                while l < max && input[cand + l] == input[i + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = i - cand;
                    if l == max {
                        break;
                    }
                }
                cand = prev[cand & (WINDOW - 1)];
            }
        }
        if best_len >= MIN_MATCH {
            let li = code_of(&LEN_BASE, best_len as u32);
            w.put(fixed_lit(257 + li as u32));
            if LEN_EXTRA[li] > 0 {
                w.put((best_len as u32 - LEN_BASE[li], LEN_EXTRA[li]));
            }
            let di = code_of(&DIST_BASE, best_dist as u32);
            w.put((reverse(di as u32, 5), 5));
            if DIST_EXTRA[di] > 0 {
                w.put((best_dist as u32 - DIST_BASE[di], DIST_EXTRA[di]));
            }
            for k in 0..best_len {
                insert(i + k, &mut head, &mut prev);
            }
            i += best_len;
        } else {
            w.put(fixed_lit(u32::from(input[i])));
            insert(i, &mut head, &mut prev);
            i += 1;
        }
    }
    w.put(fixed_lit(256)); // end of block
    if w.nbits > 0 {
        w.out.push((w.acc & 255) as u8);
    }
    w.out
}

/// A canonical Huffman decoding table from code lengths (RFC 1951 3.2.2). Counts wrap at 16 bits as the JS's
/// `Uint16Array`s do.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

fn huffman(lengths: &[u8]) -> Huffman {
    let (mut counts, mut offs) = ([0u16; 16], [0u16; 16]);
    for &l in lengths {
        counts[usize::from(l)] = counts[usize::from(l)].wrapping_add(1);
    }
    counts[0] = 0;
    for l in 1..16 {
        offs[l] = offs[l - 1].wrapping_add(counts[l - 1]);
    }
    let mut symbols = vec![0u16; lengths.len()];
    for (s, &l) in lengths.iter().enumerate() {
        if l > 0 {
            let o = &mut offs[usize::from(l)];
            if let Some(slot) = symbols.get_mut(usize::from(*o)) {
                *slot = s as u16;
            }
            *o = o.wrapping_add(1);
        }
    }
    Huffman { counts, symbols }
}

struct BitIn<'a> {
    input: &'a [u8],
    pos: usize,
    buf: u32,
    cnt: u32,
}

impl BitIn<'_> {
    fn bits(&mut self, need: u32) -> Result<u32, String> {
        while self.cnt < need {
            let Some(&b) = self.input.get(self.pos) else {
                return Err("inflateRaw: the stream ends early".into());
            };
            self.pos += 1;
            self.buf |= u32::from(b) << self.cnt;
            self.cnt += 8;
        }
        let v = self.buf & ((1u32 << need) - 1);
        self.buf >>= need;
        self.cnt -= need;
        Ok(v)
    }

    fn decode(&mut self, h: &Huffman) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= self.bits(1)? as i32;
            let count = i32::from(h.counts[len]);
            if code - count < first {
                // in range for every table `huffman` builds; an out-of-range read is the JS's undefined, a bad code
                return h
                    .symbols
                    .get((index + (code - first)) as usize)
                    .copied()
                    .ok_or_else(|| "inflateRaw: a bad Huffman code".to_string());
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err("inflateRaw: a bad Huffman code".into())
    }
}

/// `inflateRaw`: a raw deflate stream inflated to the end of its final block, or the JS's error.
pub fn inflate_raw(input: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = BitIn { input, pos: 0, buf: 0, cnt: 0 };
    let mut out: Vec<u8> = Vec::with_capacity(64.max(input.len().saturating_mul(4)).min(1 << 24));
    let mut fixed = [8u8; 288];
    fixed[144..256].fill(9);
    fixed[256..280].fill(7);
    let fixed_lit = huffman(&fixed);
    let fixed_dist = huffman(&[5u8; 30]);
    let mut last = 0;
    while last == 0 {
        last = r.bits(1)?;
        let kind = r.bits(2)?;
        if kind == 0 {
            r.buf = 0;
            r.cnt = 0; // to the byte
            let p = r.pos;
            if p + 4 > input.len() {
                return Err("inflateRaw: a stored block ends early".into());
            }
            let len = usize::from(input[p]) | (usize::from(input[p + 1]) << 8);
            let nlen = usize::from(input[p + 2]) | (usize::from(input[p + 3]) << 8);
            if (len ^ 0xffff) != nlen {
                return Err("inflateRaw: a stored block with a bad length".into());
            }
            r.pos += 4;
            if r.pos + len > input.len() {
                return Err("inflateRaw: a stored block ends early".into());
            }
            out.extend_from_slice(&input[r.pos..r.pos + len]);
            r.pos += len;
            continue;
        }
        let dynamic;
        let (lit, dist) = match kind {
            1 => (&fixed_lit, &fixed_dist),
            2 => {
                let hlit = r.bits(5)? as usize + 257;
                let hdist = r.bits(5)? as usize + 1;
                let hclen = r.bits(4)? as usize + 4;
                let mut cl_lens = [0u8; 19];
                for &k in &CL_ORDER[..hclen] {
                    cl_lens[k] = r.bits(3)? as u8;
                }
                let cl = huffman(&cl_lens);
                let mut lens = vec![0u8; hlit + hdist];
                let mut k = 0;
                while k < hlit + hdist {
                    let sym = r.decode(&cl)?;
                    if sym < 16 {
                        lens[k] = sym as u8;
                        k += 1;
                        continue;
                    }
                    let (rep, val) = match sym {
                        16 => {
                            if k == 0 {
                                return Err("inflateRaw: a repeat with nothing before it".into());
                            }
                            (3 + r.bits(2)? as usize, lens[k - 1])
                        }
                        17 => (3 + r.bits(3)? as usize, 0),
                        _ => (11 + r.bits(7)? as usize, 0),
                    };
                    if k + rep > hlit + hdist {
                        return Err("inflateRaw: too many code lengths".into());
                    }
                    lens[k..k + rep].fill(val);
                    k += rep;
                }
                dynamic = (huffman(&lens[..hlit]), huffman(&lens[hlit..]));
                (&dynamic.0, &dynamic.1)
            }
            _ => return Err("inflateRaw: a reserved block type".into()),
        };
        loop {
            let sym = usize::from(r.decode(lit)?);
            if sym < 256 {
                out.push(sym as u8);
                continue;
            }
            if sym == 256 {
                break;
            }
            let li = sym - 257;
            if li >= 29 {
                return Err("inflateRaw: a bad length code".into());
            }
            let len = (LEN_BASE[li] + r.bits(LEN_EXTRA[li])?) as usize;
            let di = usize::from(r.decode(dist)?);
            if di >= 30 {
                return Err("inflateRaw: a bad distance code".into());
            }
            let d = (DIST_BASE[di] + r.bits(DIST_EXTRA[di])?) as usize;
            if d > out.len() {
                return Err("inflateRaw: a distance before the start".into());
            }
            for _ in 0..len {
                out.push(out[out.len() - d]);
            }
        }
    }
    Ok(out)
}
