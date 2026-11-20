//! `src/formats/lz4.js`: LZ4 block decompression (the raw block format, no frame), what a UnityFS bundle built with
//! chunk compression wraps its blocks in. A match may overlap what it copies to, so it copies byte by byte.

const MIN_MATCH: usize = 4;

/// Reads a length's 255-continuations after its 4-bit start of 15.
fn more(src: &[u8], ip: &mut usize, len: &mut usize, past: &str) -> Result<(), String> {
    loop {
        let Some(&s) = src.get(*ip) else { return Err(past.into()) };
        *ip += 1;
        *len += usize::from(s);
        if s != 255 {
            return Ok(());
        }
    }
}

/// `lz4BlockDecompress`: one LZ4 block into exactly `out_size` bytes. A literal or match that would run past either
/// buffer, or a block that ends before filling the output, is an error in the JS's words.
pub fn lz4_block_decompress(src: &[u8], out_size: usize) -> Result<Vec<u8>, String> {
    // a size no JS typed array takes is the JS's RangeError, not an allocation that aborts the process
    // shortcut: a size up to 4 GiB is still allocated as asked, as the JS would; cap it if a header can lie that big
    if out_size > u32::MAX as usize {
        return Err(format!("lz4: invalid typed array length: {out_size}"));
    }
    let mut out = vec![0u8; out_size];
    let (mut ip, mut op) = (0usize, 0usize);
    let n = src.len();
    while ip < n {
        let token = src[ip];
        ip += 1;
        let mut lit = usize::from(token >> 4);
        if lit == 15 {
            more(src, &mut ip, &mut lit, "lz4: literal length runs past the block")?;
        }
        if ip + lit > n || op + lit > out_size {
            return Err("lz4: literals run past a buffer".into());
        }
        out[op..op + lit].copy_from_slice(&src[ip..ip + lit]);
        op += lit;
        ip += lit;
        if ip >= n {
            break; // the last sequence carries literals only
        }
        if ip + 2 > n {
            return Err("lz4: truncated match offset".into());
        }
        let offset = usize::from(src[ip]) | (usize::from(src[ip + 1]) << 8);
        ip += 2;
        if offset == 0 || offset > op {
            return Err("lz4: match offset outside the output written so far".into());
        }
        let mut len = usize::from(token & 15);
        if len == 15 {
            more(src, &mut ip, &mut len, "lz4: match length runs past the block")?;
        }
        len += MIN_MATCH;
        if op + len > out_size {
            return Err("lz4: match runs past the output".into());
        }
        for i in 0..len {
            out[op + i] = out[op - offset + i];
        }
        op += len;
    }
    if op != out_size {
        return Err(format!("lz4: block filled {op} of {out_size} bytes"));
    }
    Ok(out)
}
