//! A realm save's bytes as text (`src/net/realm/realmSaveCodec.js`), the part with no stream: whether bytes are gzip, the
//! size a gzip says it holds, and plain text read within the bound. The host gunzips (the page uses the browser's
//! DecompressionStream) and holds the result to the same bound.

/// `REALM_TEXT_MAX_BYTES`: the most a save's text may be.
pub const REALM_TEXT_MAX_BYTES: usize = 16 * 1024 * 1024;
/// `GZIP_MIN_BYTES`: the fewest bytes a gzip can be.
const GZIP_MIN_BYTES: usize = 20;

/// `isGzip`: the gzip magic, on bytes long enough to hold a gzip.
pub fn is_gzip(bytes: &[u8]) -> bool {
    bytes.len() >= GZIP_MIN_BYTES && bytes[0] == 0x1f && bytes[1] == 0x8b
}

/// `gzipSizeOf`: the size a gzip's trailer says (mod 2^32). None for bytes too short to hold one.
pub fn gzip_size_of(bytes: &[u8]) -> Option<u32> {
    let t: [u8; 4] = bytes.get(bytes.len().checked_sub(4)?..)?.try_into().ok()?;
    Some(u32::from_le_bytes(t))
}

/// What `saveTextOf` makes of bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveText {
    /// Plain text, decoded as `TextDecoder` does (bad bytes become U+FFFD).
    Text(String),
    /// A gzip: the host gunzips it within the bound.
    Gzip,
    /// More than the bound: no text (`null`).
    TooBig,
}

/// `saveTextOf` without the gunzip: plain bytes as text within `max`.
pub fn save_text_of(bytes: &[u8], max: usize) -> SaveText {
    if is_gzip(bytes) {
        SaveText::Gzip
    } else if bytes.len() > max {
        SaveText::TooBig
    } else {
        // TextDecoder drops a leading byte-order mark
        let b = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        SaveText::Text(String::from_utf8_lossy(b).into_owned())
    }
}
