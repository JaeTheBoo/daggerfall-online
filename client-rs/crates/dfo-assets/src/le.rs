//! Bounds-checked little-endian reads for the world readers. A JS `DataView` read past the end throws a RangeError,
//! which fails the record; these return the same failure as an `Err`.

use crate::{bsa::BsaEntry, FormatError, Result};

fn take<const N: usize>(b: &[u8], o: usize) -> Result<[u8; N]> {
    o.checked_add(N)
        .and_then(|end| b.get(o..end))
        .map(|s| s.try_into().unwrap())
        .ok_or_else(|| FormatError(format!("Offset {o} is outside the bounds of the record ({} bytes).", b.len())))
}

pub(crate) fn u8_at(b: &[u8], o: usize) -> Result<u8> {
    Ok(take::<1>(b, o)?[0])
}
pub(crate) fn i8_at(b: &[u8], o: usize) -> Result<i8> {
    Ok(take::<1>(b, o)?[0] as i8)
}
pub(crate) fn u16_at(b: &[u8], o: usize) -> Result<u16> {
    take(b, o).map(u16::from_le_bytes)
}
pub(crate) fn i16_at(b: &[u8], o: usize) -> Result<i16> {
    take(b, o).map(i16::from_le_bytes)
}
pub(crate) fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    take(b, o).map(u32::from_le_bytes)
}
pub(crate) fn i32_at(b: &[u8], o: usize) -> Result<i32> {
    take(b, o).map(i32::from_le_bytes)
}

/// `Uint8Array.slice(start, end)`: clamped to the bytes there are, never an error.
pub(crate) fn slice_clamped(b: &[u8], start: usize, end: usize) -> Vec<u8> {
    let s = start.min(b.len());
    b[s..end.clamp(s, b.len())].to_vec()
}

/// A BSA record's bytes as `getRecordBytes` / `getRecordView` take them: the directory's span, clamped to the file
/// (a record running past the end is cut short, not refused).
pub(crate) fn record_clamped<'a>(file: &'a [u8], e: &BsaEntry) -> &'a [u8] {
    let s = e.position.min(file.len());
    let end = e.position.saturating_add(e.size.max(0) as usize).clamp(s, file.len());
    &file[s..end]
}
