//! Port of src/formats/lz4.js: LZ4 block decompression (the raw block format, no frame), what a UnityFS bundle built
//! with ChunkBasedCompression wraps its blocks in. Match copies may overlap their destination, so they copy a byte at a
//! time. A malformed block is an error, never a short output.

const MIN_MATCH: usize = 4;

/// lz4BlockDecompress: one block into exactly `out_size` bytes.
pub fn lz4_block_decompress(src: &[u8], out_size: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; out_size];
    let (mut ip, mut op, n) = (0usize, 0usize, src.len());
    let run = |ip: &mut usize, len: &mut usize, what: &str| -> Result<(), String> {
        loop {
            if *ip >= n {
                return Err(format!("lz4: {what} length runs past the block"));
            }
            let s = src[*ip];
            *ip += 1;
            *len += s as usize;
            if s != 255 {
                return Ok(());
            }
        }
    };
    while ip < n {
        let token = src[ip];
        ip += 1;
        let mut lit = (token >> 4) as usize;
        if lit == 15 {
            run(&mut ip, &mut lit, "literal")?;
        }
        if ip + lit > n || op + lit > out_size {
            return Err("lz4: literals run past a buffer".into());
        }
        out[op..op + lit].copy_from_slice(&src[ip..ip + lit]);
        ip += lit;
        op += lit;
        if ip >= n {
            break; // the last sequence carries literals only
        }
        if ip + 2 > n {
            return Err("lz4: truncated match offset".into());
        }
        let offset = src[ip] as usize | (src[ip + 1] as usize) << 8;
        ip += 2;
        if offset == 0 || offset > op {
            return Err("lz4: match offset outside the output written so far".into());
        }
        let mut len = (token & 15) as usize;
        if len == 15 {
            run(&mut ip, &mut len, "match")?;
        }
        len += MIN_MATCH;
        if op + len > out_size {
            return Err("lz4: match runs past the output".into());
        }
        for _ in 0..len {
            out[op] = out[op - offset];
            op += 1;
        }
    }
    if op != out_size {
        return Err(format!("lz4: block filled {op} of {out_size} bytes"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_match_repeats_the_run() {
        // "ab" then a match of 6 at offset 2, then the literal tail "c"
        let block = [0x22, b'a', b'b', 2, 0, 0x10, b'c'];
        assert_eq!(
            lz4_block_decompress(&block, 9).unwrap(),
            b"abababab"[..].iter().copied().chain([b'c']).collect::<Vec<_>>()
        );
        assert!(lz4_block_decompress(&block, 10).is_err());
        assert!(lz4_block_decompress(&[0x10, b'a', 5, 0], 8).is_err());
    }
}
