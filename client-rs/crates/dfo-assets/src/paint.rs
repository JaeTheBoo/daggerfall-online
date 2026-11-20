//! PAINT.DAT, ported from `src/formats/paintFile.js` (DFU's PaintFile.cs): a flat array of 40-byte records, no
//! header. A record is four 10-byte slots of TEXT.RSC record offsets (subject, adjective, prefix 1, prefix 2).

pub const PAINT_RECORD_LENGTH: usize = 40;

#[derive(Debug, Clone)]
pub struct PaintFile<'a> {
    pub data: &'a [u8],
}

impl<'a> PaintFile<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    /// One record, or `None` when it would run past the end (the JS answers null).
    pub fn read(&self, record_index: i64) -> Option<&'a [u8]> {
        let at = usize::try_from(record_index).ok()?.checked_mul(PAINT_RECORD_LENGTH)?;
        self.data.get(at..at.checked_add(PAINT_RECORD_LENGTH)?)
    }
}
