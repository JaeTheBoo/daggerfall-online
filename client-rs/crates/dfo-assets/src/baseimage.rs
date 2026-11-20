//! What every Daggerfall image file shares, ported from `src/formats/baseImageFile.js` (DFU's BaseImageFile.cs): the
//! standard IMG header, the classic RLE decoder, the indexed bitmap and its conversion to RGBA with a palette.
//!
//! The readers keep JavaScript's reading rules where real data could meet them, so the Rust readers fail exactly where
//! the JS throws: a DataView read past the end fails, a plain byte read past the end is `undefined` (written as 0),
//! `subarray` clamps, `Uint8Array.set` past the end fails and a typed-array write past the end is dropped.
//!
//! Not ported yet: GetFireWallColors32 with its Unity colour helpers (the Mantellan Crux fire walls' emission map).

use crate::palette::DfPalette;
use crate::{FormatError, Result};

pub const UNCOMPRESSED: u16 = 0x0000;
pub const RLE_COMPRESSED: u16 = 0x0002;
pub const IMAGE_RLE: u16 = 0x0108;
pub const RECORD_RLE: u16 = 0x1108;

/// An 8-bit indexed image (DFU's DFBitmap). The palette stays on the file that decoded it. `data` is normally
/// `width * height` bytes; a CIF record's raw data is the header's own length, which may differ.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DfBitmap {
    pub width: i32,
    pub height: i32,
    pub data: Vec<u8>,
}

/// Flat RGBA, rows bottom-up as DFU lays them for Unity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba {
    pub width: i32,
    pub height: i32,
    pub colors: Vec<u8>,
}

/// The standard 12-byte IMG header (`readImgFileHeader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImgFileHeader {
    pub position: i64,
    pub x_offset: i16,
    pub y_offset: i16,
    pub width: i16,
    pub height: i16,
    pub compression: u16,
    pub pixel_data_length: u16,
    pub data_position: i64,
}

fn range_error(what: &str, pos: i64) -> FormatError {
    FormatError(format!("{what}: offset {pos} is outside the bounds of the file."))
}

/// `n` little-endian bytes at `pos`, failing outside the slice as a DataView read throws.
fn le<const N: usize>(b: &[u8], pos: i64) -> Result<[u8; N]> {
    usize::try_from(pos)
        .ok()
        .and_then(|p| b.get(p..p.checked_add(N)?))
        .map(|s| s.try_into().unwrap())
        .ok_or_else(|| range_error("DataView", pos))
}
pub(crate) fn i16_at(b: &[u8], pos: i64) -> Result<i16> {
    le(b, pos).map(i16::from_le_bytes)
}
pub(crate) fn u16_at(b: &[u8], pos: i64) -> Result<u16> {
    le(b, pos).map(u16::from_le_bytes)
}
pub(crate) fn i32_at(b: &[u8], pos: i64) -> Result<i32> {
    le(b, pos).map(i32::from_le_bytes)
}
pub(crate) fn u32_at(b: &[u8], pos: i64) -> Result<u32> {
    le(b, pos).map(u32::from_le_bytes)
}

/// `bytes[pos]`: `None` is JavaScript's `undefined`.
pub(crate) fn byte(b: &[u8], pos: i64) -> Option<u8> {
    usize::try_from(pos).ok().and_then(|p| b.get(p).copied())
}

/// `Uint8Array.prototype.subarray(start, end)`: negative ends count from the end, both clamp, a reversed range is empty.
pub(crate) fn subarray(b: &[u8], start: i64, end: i64) -> &[u8] {
    let len = b.len() as i64;
    let fix = |i: i64| if i < 0 { (len + i).max(0) } else { i.min(len) };
    let (s, e) = (fix(start), fix(end));
    if e <= s {
        &[]
    } else {
        &b[s as usize..e as usize]
    }
}

/// `new Uint8Array(n)`: a negative length throws in JS.
pub(crate) fn alloc(n: i64) -> Result<Vec<u8>> {
    usize::try_from(n).map(|n| vec![0; n]).map_err(|_| FormatError(format!("Invalid typed array length: {n}")))
}

/// `dst.set(src, at)`: throws in JS when `src` does not fit.
pub(crate) fn set_at(dst: &mut [u8], src: &[u8], at: i64) -> Result<()> {
    usize::try_from(at)
        .ok()
        .and_then(|a| dst.get_mut(a..a.checked_add(src.len())?))
        .map(|d| d.copy_from_slice(src))
        .ok_or_else(|| FormatError("RangeError: offset is out of bounds".into()))
}

/// `dst[pos] = v` on a typed array: a write outside it is dropped.
pub(crate) fn put(dst: &mut [u8], pos: i64, v: u8) {
    if let Some(d) = usize::try_from(pos).ok().and_then(|p| dst.get_mut(p)) {
        *d = v;
    }
}

/// Reads the standard IMG header at `position`.
pub fn read_img_file_header(b: &[u8], position: i64) -> Result<ImgFileHeader> {
    Ok(ImgFileHeader {
        position,
        x_offset: i16_at(b, position)?,
        y_offset: i16_at(b, position + 2)?,
        width: i16_at(b, position + 4)?,
        height: i16_at(b, position + 6)?,
        compression: u16_at(b, position + 8)?,
        pixel_data_length: u16_at(b, position + 10)?,
        data_position: position + 12,
    })
}

/// Classic RLE (`readRleData`): a code over 127 repeats the next byte `code - 127` times, else copies `code + 1` bytes;
/// until `length` bytes are written (at least one code is read). Returns the source position after the last byte read.
/// A code past the end of the source stops the decode, as `undefined` makes the JS count NaN.
pub fn read_rle_data(src: &[u8], mut src_pos: i64, length: i64, dst: &mut [u8], mut dst_pos: i64) -> i64 {
    let mut pos = 0i64;
    loop {
        let Some(code) = byte(src, src_pos) else {
            return src_pos + 1;
        };
        src_pos += 1;
        if code > 127 {
            let pixel = byte(src, src_pos).unwrap_or(0);
            src_pos += 1;
            for _ in 0..code - 127 {
                put(dst, dst_pos, pixel);
                dst_pos += 1;
            }
            pos += (code - 127) as i64;
        } else {
            for _ in 0..=code {
                put(dst, dst_pos, byte(src, src_pos).unwrap_or(0));
                dst_pos += 1;
                src_pos += 1;
            }
            pos += code as i64 + 1;
        }
        if pos >= length {
            return src_pos;
        }
    }
}

/// Indexed bitmap to RGBA with `palette` (the full GetColor32 overload, verbatim): rows flipped bottom-up, `border`
/// empty pixels around, `alpha_index` cut out, `emission_index` forced opaque, `custom_alpha` everywhere else. The JS
/// defaults are `None, 0, None, 255`. A pixel past the end of `data` is black, as `undefined` reads in the JS. Fails
/// where the JS throws: a negative image size.
pub fn get_color32(
    bitmap: &DfBitmap,
    palette: &DfPalette,
    alpha_index: Option<u8>,
    border: u32,
    emission_index: Option<u8>,
    custom_alpha: u8,
) -> Result<Rgba> {
    let (sw, sh) = (bitmap.width as i64, bitmap.height as i64);
    let (dw, dh) = (sw + border as i64 * 2, sh + border as i64 * 2);
    let mut colors = alloc(dw * dh * 4)?;
    let pal = palette.buffer();
    let head = palette.header_length();
    for y in 0..sh {
        let dst_row = (dh - 1 - border as i64 - y) * dw;
        for x in 0..sw {
            let index = bitmap.data.get((y * sw + x) as usize).copied();
            let rgb = index.map_or([0; 3], |i| {
                let o = head + i as usize * 3;
                [pal[o], pal[o + 1], pal[o + 2]]
            });
            let mut a = if index.is_some() && index == alpha_index { 0 } else { custom_alpha };
            if index.is_some() && index == emission_index {
                a = 255;
            }
            let d = ((dst_row + border as i64 + x) * 4) as usize;
            colors[d..d + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
        }
    }
    Ok(Rgba { width: dw as i32, height: dh as i32, colors })
}

/// [`get_color32`] with the JS defaults.
pub fn get_color32_default(bitmap: &DfBitmap, palette: &DfPalette) -> Result<Rgba> {
    get_color32(bitmap, palette, None, 0, None, 255)
}

/// Window emission mask (GetWindowColors32): opaque white where the bitmap holds `emission_index` (the JS default is
/// 0xff), transparent black elsewhere; rows flipped as in [`get_color32`]. Fails on a negative size, as the JS throws.
pub fn get_window_colors32(bitmap: &DfBitmap, emission_index: u8) -> Result<Rgba> {
    let (w, h) = (bitmap.width as i64, bitmap.height as i64);
    let mut colors = alloc(w * h * 4)?;
    for y in 0..h {
        for x in 0..w {
            if bitmap.data.get((y * w + x) as usize) == Some(&emission_index) {
                let d = (((h - 1 - y) * w + x) * 4) as usize;
                colors[d..d + 4].fill(255);
            }
        }
    }
    Ok(Rgba { width: w as i32, height: h as i32, colors })
}

/// The spectral remap (TextureReader.cs): index 14 (the eyes) becomes 247, any other non-zero index `96 - index`.
pub const SPECTRAL_EYES_RESERVED: u8 = 14;
pub const SPECTRAL_EYES_PATCHED: u8 = 247;
pub const SPECTRAL_GRAY_START: u8 = 96;
/// The spectral transparency (about 70% visible).
pub const SPECTRAL_ALPHA: u8 = 180;

pub fn set_spectral(bitmap: &mut DfBitmap) {
    for d in &mut bitmap.data {
        if *d == SPECTRAL_EYES_RESERVED {
            *d = SPECTRAL_EYES_PATCHED;
        } else if *d > 0 {
            *d = SPECTRAL_GRAY_START.wrapping_sub(*d);
        }
    }
}

/// GetSpectralEmissionColors32, verbatim: a spectral flat's emission map. Texels of `eyes_index` emit `eye` (opaque);
/// every other texel lerps `other` (RGBA) toward the albedo by V^1.9 (V the albedo's largest channel, 0..1), alpha
/// with it, so the lighter features glow. `bitmap` is the remapped one ([`set_spectral`]); `albedo` its RGBA with the
/// same `border`; rows flipped as [`get_color32`]. The game calls it with eyes 247, eye red, other opaque black.
pub fn get_spectral_emission_colors32(
    bitmap: &DfBitmap,
    albedo: &Rgba,
    border: u32,
    eyes_index: u8,
    eye: [u8; 3],
    other: [u8; 4],
) -> Result<Rgba> {
    let (sw, sh) = (bitmap.width as i64, bitmap.height as i64);
    let (dw, dh) = (sw + border as i64 * 2, sh + border as i64 * 2);
    let mut colors = alloc(dw * dh * 4)?;
    // Math.round, which rounds a half up (Rust's round takes it away from zero).
    let lerp = |a: u8, b: u8, t: f64| (a as f64 + (b as f64 - a as f64) * t + 0.5).floor().clamp(0.0, 255.0) as u8;
    for y in 0..sh {
        let dst_row = (dh - 1 - border as i64 - y) * dw;
        for x in 0..sw {
            let d = ((dst_row + border as i64 + x) * 4) as usize;
            let eyes = bitmap.data.get((y * sw + x) as usize) == Some(&eyes_index);
            // A texel past the albedo's end reads `undefined` in the JS, NaN through the maths, 0 in the store.
            let Some(a) = albedo.colors.get(d..d + 4).map(|s| [s[0], s[1], s[2], s[3]]) else {
                if eyes {
                    colors[d..d + 4].copy_from_slice(&[eye[0], eye[1], eye[2], 255]);
                }
                continue;
            };
            colors[d..d + 4].copy_from_slice(&if eyes {
                [eye[0], eye[1], eye[2], 255]
            } else {
                let v = a[0].max(a[1]).max(a[2]) as f64 / 255.0;
                let t = v.powf(1.9).clamp(0.0, 1.0);
                [lerp(other[0], a[0], t), lerp(other[1], a[1], t), lerp(other[2], a[2], t), lerp(other[3], a[3], t)]
            });
        }
    }
    Ok(Rgba { width: dw as i32, height: dh as i32, colors })
}

/// ImageProcessing.ChangeMask: a copy with the mask index 0xff turned into `replace_with` (0 is the cutout).
pub fn change_mask(bitmap: &DfBitmap, replace_with: u8) -> DfBitmap {
    let data = bitmap.data.iter().map(|&i| if i == 0xff { replace_with } else { i }).collect();
    DfBitmap { data, ..*bitmap }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rle_runs_literals_and_a_short_source() {
        let src = [0x81, 7, 1, 2, 3];
        let mut dst = [9u8; 6];
        assert_eq!(read_rle_data(&src, 0, 4, &mut dst, 0), 5);
        assert_eq!(dst, [7, 7, 2, 3, 9, 9]);
        // the source ends mid-literal: missing bytes write 0, then the decode stops
        let mut dst = [9u8; 4];
        read_rle_data(&[3, 5], 0, 8, &mut dst, 0);
        assert_eq!(dst, [5, 0, 0, 0]);
    }
    #[test]
    fn color32_flips_and_cuts_out() {
        let mut pal = DfPalette::new();
        pal.set(1, 10, 20, 30);
        let b = DfBitmap { width: 1, height: 2, data: vec![0, 1] };
        let c = get_color32(&b, &pal, Some(0), 0, None, 255).unwrap();
        assert_eq!(c.colors, [10, 20, 30, 255, 255, 0, 0, 0]);
        // a CIF raw record can be -1 wide with data: the JS throws on the RGBA's negative length
        let neg = DfBitmap { width: -1, height: 5, data: vec![0; 10] };
        assert!(get_color32_default(&neg, &pal).is_err());
        assert!(get_window_colors32(&neg, 0xff).is_err());
        assert_eq!(subarray(&[1, 2, 3], -2, 10), &[2, 3]);
    }
}
