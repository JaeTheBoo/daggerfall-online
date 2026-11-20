//! Texture paths and decoders, ported from src/formats/morrowind/mwTexture.js: OpenMW's resource-path ladder
//! (correctTexturePath, correctActorModelPath), the NiTexturingProperty wrap bits, the magenta warning image, and
//! decoding by extension (DDS through dds.rs, TGA, BMP) into the one RGBA8 mip shape.
//!
//! A JS typed-array read past the end yields `undefined`, which a Uint8Array store turns into 0; the decoders
//! read through `at` to keep that, so a truncated file decodes the same picture on both sides.
use crate::dds::{decode_dds, Dds, Mip};

/// VFS path normalisation: backslash to '/', lower case, runs of '/' collapsed, one leading '/' stripped.
pub fn normalize_vfs_path(path: &str) -> String {
    let lower = path.replace('\\', "/").to_lowercase();
    let mut out = String::with_capacity(lower.len());
    for c in lower.chars() {
        if c == '/' && out.ends_with('/') {
            continue;
        }
        out.push(c);
    }
    match out.strip_prefix('/') {
        Some(rest) => rest.to_string(),
        None => out,
    }
}

/// The byte index the corrected path starts at: `directory` as a whole path component that is not the last.
pub fn find_directory(path: &str, directory: &str) -> Option<usize> {
    let size = directory.len();
    let b = path.as_bytes();
    let mut offset = 0;
    loop {
        let pos = offset + path.get(offset..)?.find(directory)?;
        if pos + size >= path.len() {
            return None;
        }
        if (pos == 0 || b[pos - 1] == b'/') && b[pos + size] == b'/' {
            return Some(pos);
        }
        offset = pos + size;
    }
}

/// Replaces from one past the last '.', refusing when a '/' comes first or there is no '.': (path, changed).
pub fn change_extension(path: &str, ext: &str) -> (String, bool) {
    for (i, &c) in path.as_bytes().iter().enumerate().rev() {
        if c == b'/' {
            break;
        }
        if c == b'.' {
            return (format!("{}{ext}", &path[..i + 1]), true);
        }
    }
    (path.to_string(), false)
}

fn filename(path: &str) -> &str {
    path.rfind('/').map_or(path, |at| &path[at + 1..])
}

/// correctResourcePath: re-root at the first matching top-level directory (or prefix the first), swap the
/// extension, then four probes; all missing answers the swapped candidate so the caller shows the warning image.
pub fn correct_resource_path(top: &[&str], res_path: &str, exists: &dyn Fn(&str) -> bool, ext: &str) -> String {
    let path = normalize_vfs_path(res_path);
    let corrected = top
        .iter()
        .find_map(|dir| find_directory(&path, dir).map(|at| path[at..].to_string()))
        .unwrap_or_else(|| format!("{}/{path}", top[0]));
    let orig_ext = corrected.clone();
    let (corrected, changed) = change_extension(&corrected, ext);
    if exists(&corrected) {
        return corrected;
    }
    if changed && exists(&orig_ext) {
        return orig_ext;
    }
    // Both fallbacks use the first directory, never the one that matched.
    let front = top[0];
    let fallback = format!("{front}/{}", filename(&corrected));
    if exists(&fallback) {
        return fallback;
    }
    if changed {
        let fallback_orig = format!("{front}/{}", filename(&orig_ext));
        if exists(&fallback_orig) {
            return fallback_orig;
        }
    }
    corrected
}

pub const TEXTURE_TOP_LEVEL: [&str; 2] = ["textures", "bookart"];
pub const TEXTURE_EXT: &str = "dds";

pub fn correct_texture_path(res_path: &str, exists: &dyn Fn(&str) -> bool) -> String {
    correct_resource_path(&TEXTURE_TOP_LEVEL, res_path, exists, TEXTURE_EXT)
}

pub const GL_REPEAT: u32 = 0x2901;
pub const GL_CLAMP_TO_EDGE: u32 = 0x812f;

/// NiTexturingProperty clamp bits: bit 1 is wrapS, bit 0 is wrapT; set is REPEAT, clear is CLAMP_TO_EDGE.
pub fn wrap_modes(clamp_mode: i32) -> (u32, u32) {
    let pick = |bit: i32| if clamp_mode & bit != 0 { GL_REPEAT } else { GL_CLAMP_TO_EDGE };
    (pick(2), pick(1))
}

/// The 8x8 magenta image every texture failure answers, so a missing texture shows.
pub fn warning_image() -> Dds {
    let rgba = [255u8, 0, 255, 255].repeat(64);
    Dds { width: 8, height: 8, mips: vec![Mip { width: 8, height: 8, rgba }] }
}

/// correctActorModelPath: the 'x'-prefixed name wins only when its .kf (or, for a non-.nif, itself) exists.
pub fn correct_actor_model_path(res_path: &str, exists: &dyn Fn(&str) -> bool) -> String {
    let path = normalize_vfs_path(res_path);
    let xform = match path.rfind('/') {
        None => format!("x{path}"),
        Some(at) => format!("{}x{}", &path[..at + 1], &path[at + 1..]),
    };
    let dot = xform.rfind('.').map_or(-1, |d| d as i64);
    let slash = xform.rfind('/').map_or(-1, |d| d as i64);
    let ext = if dot > slash { &xform[dot as usize + 1..] } else { "" };
    let probe = if ext == "nif" { change_extension(&xform, "kf").0 } else { xform.clone() };
    if exists(&probe) {
        xform
    } else {
        path
    }
}

fn at(b: &[u8], i: i64) -> u8 {
    if i < 0 {
        0
    } else {
        b.get(i as usize).copied().unwrap_or(0)
    }
}

fn image_buffer(width: i64, height: i64) -> Result<Vec<u8>, String> {
    // A header can claim any size: refuse past a 8192 x 8192 image instead of allocating gigabytes from 18 bytes.
    let size = width.checked_mul(height).and_then(|p| p.checked_mul(4)).unwrap_or(-1);
    if !(0..=1 << 28).contains(&size) {
        return Err("Invalid typed array length".into());
    }
    Ok(vec![0u8; size as usize])
}

/// TGA types 1-3 and their RLE forms 9-11 at 8/15/16/24/32 bpp, bottom-up unless descriptor bit 5 is set.
pub fn decode_tga(bytes: &[u8]) -> Result<Dds, String> {
    if bytes.len() < 18 {
        return Err("decodeTga: not a TGA file".into());
    }
    let u16_at = |o: usize| u16::from_le_bytes([bytes[o], bytes[o + 1]]) as i64;
    let id_length = bytes[0] as i64;
    let color_map_type = bytes[1];
    let image_type = bytes[2];
    let map_start = u16_at(3);
    let map_length = u16_at(5);
    let map_depth = bytes[7] as i64;
    let width = u16_at(12);
    let height = u16_at(14);
    let depth = bytes[16] as i64;
    let descriptor = bytes[17];
    let base_type = image_type & 7;
    let rle = image_type & 8 != 0;
    if !(1..=3).contains(&base_type) || width == 0 || height == 0 {
        return Err("decodeTga: unsupported image type".into());
    }
    let mut off = 18 + id_length;
    // A 15-bit pixel or colour-map entry is two bytes: bytes per entry round up.
    let map_bpp = (map_depth + 7) >> 3;
    let palette: Option<&[u8]> = (color_map_type == 1).then(|| {
        let lo = (off as usize).min(bytes.len());
        let hi = ((off + map_length * map_bpp) as usize).min(bytes.len());
        &bytes[lo..hi]
    });
    if color_map_type == 1 {
        off += map_length * map_bpp;
    }
    let bpp = (depth + 7) >> 3;
    let mut rgba = image_buffer(width, height)?;
    // `src_at` None stands for a NaN index (a palette index read past the end): every read of it is 0.
    let put_bgr = |rgba: &mut [u8], o: usize, src: &[u8], src_at: Option<i64>, nb: i64| {
        let g = |k: i64| src_at.map_or(0, |a| at(src, a + k));
        if nb == 1 {
            let v = g(0);
            rgba[o..o + 3].fill(v);
            rgba[o + 3] = 255;
        } else if nb == 2 {
            let px = g(0) as u32 | (g(1) as u32) << 8;
            rgba[o] = ((((px >> 10) & 31) * 255) as f64 / 31.0) as u8;
            rgba[o + 1] = ((((px >> 5) & 31) * 255) as f64 / 31.0) as u8;
            rgba[o + 2] = (((px & 31) * 255) as f64 / 31.0) as u8;
            rgba[o + 3] = 255;
        } else {
            rgba[o] = g(2);
            rgba[o + 1] = g(1);
            rgba[o + 2] = g(0);
            rgba[o + 3] = if nb == 4 { g(3) } else { 255 };
        }
    };
    let put_pixel = |rgba: &mut [u8], i: i64, src_at: i64| -> Result<(), String> {
        let x = i % width;
        let y_row = i / width;
        let y = if descriptor & 0x20 != 0 { y_row } else { height - 1 - y_row };
        let o = ((y * width + x) * 4) as usize;
        if base_type == 1 {
            let pal = palette.ok_or("decodeTga: a paletted image with no colour map")?;
            let idx = if bpp == 2 {
                Some((at(bytes, src_at) as i64 | (at(bytes, src_at + 1) as i64) << 8) - map_start)
            } else if src_at >= 0 && (src_at as usize) < bytes.len() {
                Some(bytes[src_at as usize] as i64 - map_start)
            } else {
                None
            };
            put_bgr(rgba, o, pal, idx.map(|i| i * map_bpp), map_bpp);
        } else if base_type == 3 {
            // Greyscale is grey, with its alpha byte at 16 bpp.
            let v = at(bytes, src_at);
            rgba[o..o + 3].fill(v);
            rgba[o + 3] = if bpp >= 2 { at(bytes, src_at + 1) } else { 255 };
        } else {
            put_bgr(rgba, o, bytes, Some(src_at), bpp);
        }
        Ok(())
    };
    let count = width * height;
    if !rle {
        for i in 0..count {
            put_pixel(&mut rgba, i, off + i * bpp)?;
        }
    } else {
        let mut i = 0;
        while i < count && off < bytes.len() as i64 {
            let packet = bytes[off as usize];
            off += 1;
            let n = (packet & 127) as i64 + 1;
            if packet & 128 != 0 {
                let mut k = 0;
                while k < n && i < count {
                    put_pixel(&mut rgba, i, off)?;
                    i += 1;
                    k += 1;
                }
                off += bpp;
            } else {
                let mut k = 0;
                while k < n && i < count {
                    put_pixel(&mut rgba, i, off)?;
                    i += 1;
                    off += bpp;
                    k += 1;
                }
            }
        }
    }
    let (w, h) = (width as u32, height as u32);
    Ok(Dds { width: w, height: h, mips: vec![Mip { width: w, height: h, rgba }] })
}

/// Uncompressed BMP (8-bit paletted, 24, 32 bpp); a positive height is bottom-up.
pub fn decode_bmp(bytes: &[u8]) -> Result<Dds, String> {
    if bytes.len() < 54 || bytes[0] != 0x42 || bytes[1] != 0x4d {
        return Err("decodeBmp: not a BMP file".into());
    }
    let u32_at = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
    let data_off = u32_at(10) as i64;
    let header_size = u32_at(14) as i64;
    let width = u32_at(18) as i32 as i64;
    let raw_h = u32_at(22) as i32 as i64;
    let height = raw_h.abs();
    let bpp = u16::from_le_bytes([bytes[28], bytes[29]]) as i64;
    let compression = u32_at(30);
    if compression != 0 || !matches!(bpp, 8 | 24 | 32) || width == 0 || height == 0 {
        return Err("decodeBmp: unsupported BMP format".into());
    }
    let pal_off = 14 + header_size;
    let stride = ((width * bpp + 31) >> 5) << 2;
    let mut rgba = image_buffer(width, height)?;
    for row in 0..height {
        let y = if raw_h > 0 { height - 1 - row } else { row };
        for x in 0..width {
            let o = ((y * width + x) * 4) as usize;
            if bpp == 8 {
                let p = pal_off + at(bytes, data_off + row * stride + x) as i64 * 4;
                rgba[o] = at(bytes, p + 2);
                rgba[o + 1] = at(bytes, p + 1);
                rgba[o + 2] = at(bytes, p);
                rgba[o + 3] = 255;
            } else {
                let a = data_off + row * stride + x * (bpp >> 3);
                rgba[o] = at(bytes, a + 2);
                rgba[o + 1] = at(bytes, a + 1);
                rgba[o + 2] = at(bytes, a);
                rgba[o + 3] = if bpp == 32 { at(bytes, a + 3) } else { 255 };
            }
        }
    }
    let (w, h) = (width as u32, height as u32);
    Ok(Dds { width: w, height: h, mips: vec![Mip { width: w, height: h, rgba }] })
}

/// The path's own extension picks the decoder ("targa" is "tga"); a format with no reader is an error the caller
/// turns into the warning image. `levels` caps the DDS chain (None: all of it).
pub fn decode_texture_image(path: &str, bytes: &[u8], levels: Option<u32>) -> Result<Dds, String> {
    let mut ext = path.rfind('.').map_or(String::new(), |d| path[d + 1..].to_lowercase());
    if ext == "targa" {
        ext = "tga".into();
    }
    match ext.as_str() {
        "dds" => decode_dds(bytes, levels),
        "tga" => decode_tga(bytes),
        "bmp" => decode_bmp(bytes),
        _ => Err(format!("no decoder for \".{ext}\"")),
    }
}
