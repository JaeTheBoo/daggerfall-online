//! FileProxy.ReadCString, ported from `src/formats/fileProxy.js`. Classic bytes decode as latin1.

/// Latin1 bytes to a String (each byte is one char), as `String.fromCharCode` does in the JS.
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// `readCStringFixed`: the full length is consumed and only trailing NULs trim.
pub fn read_cstring_fixed(bytes: &[u8], start: usize, length: usize) -> String {
    let s = &bytes[start..start + length];
    let end = s.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    latin1(&s[..end])
}

/// `readCStringScan`: scan to the first NUL (or the end) and read exactly that many bytes.
pub fn read_cstring_scan(bytes: &[u8], start: usize) -> String {
    let rest = &bytes[start.min(bytes.len())..];
    let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
    latin1(&rest[..end])
}

/// A NUL-terminated name bounded at `max` bytes (BsaFile._readCString and the like).
pub fn read_cstring_bounded(bytes: &[u8], start: usize, max: usize) -> String {
    let field = &bytes[start..(start + max).min(bytes.len())];
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    latin1(&field[..end])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_keeps_embedded_nul_trims_trailing() {
        assert_eq!(read_cstring_fixed(b"ab\0c\0\0", 0, 6), "ab\0c");
        assert_eq!(read_cstring_scan(b"ab\0c", 0), "ab");
        assert_eq!(read_cstring_bounded(b"abcdef", 1, 3), "bcd");
    }
}
