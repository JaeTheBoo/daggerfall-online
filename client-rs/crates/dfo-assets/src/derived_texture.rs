//! A mod's sprite rebuilt from the player's own ARENA2 (src/formats/derivedTexture.js): a classic record, placed on
//! a picture with the author's edited pixels over it, or tiled under the author's paint where one key colour means
//! "the record's pixel here". A render of game data is game data, so such a picture ships as this spec, never as
//! a file. Pictures are top-down RGBA.

use crate::baseimage::DfBitmap;
use crate::palette::DfPalette;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// An edited spec: the classic record, the picture's size (the record's if None), where the record's top-left
/// lands, and the author's pixels as (x, y, 'rrggbbaa').
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSpec {
    pub from: (i32, i32, i32),
    pub size: Option<(usize, usize)>,
    pub at: (i64, i64),
    pub edits: Vec<(i64, i64, String)>,
}

fn hex4(c: &str) -> [u8; 4] {
    let at = |i: usize| c.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).unwrap_or(0);
    [at(0), at(2), at(4), at(6)]
}

/// Builds the picture over a record already read. An uncovered, unedited pixel is clear.
pub fn compose_derived_picture(spec: &DerivedSpec, src: &Picture) -> Result<Picture, String> {
    let (w, h) = spec.size.unwrap_or((src.width, src.height));
    let (ax, ay) = spec.at;
    let mut data = vec![0u8; w * h * 4];
    for y in 0..src.height {
        let ty = y as i64 + ay;
        if ty < 0 || ty >= h as i64 {
            continue;
        }
        for x in 0..src.width {
            let tx = x as i64 + ax;
            if tx < 0 || tx >= w as i64 {
                continue;
            }
            let (s, d) = ((y * src.width + x) * 4, (ty as usize * w + tx as usize) * 4);
            data[d..d + 4].copy_from_slice(&src.data[s..s + 4]);
        }
    }
    for (x, y, c) in &spec.edits {
        if *x < 0 || *y < 0 || *x >= w as i64 || *y >= h as i64 {
            return Err(format!("derived texture: an edit at {x},{y} is off a {w}x{h} picture"));
        }
        let d = (*y as usize * w + *x as usize) * 4;
        data[d..d + 4].copy_from_slice(&hex4(c));
    }
    Ok(Picture { width: w, height: h, data })
}

/// A classic record as a top-down RGBA picture: its palette's colours, index 0 clear (the billboard cutout).
pub fn classic_record_rgba(bitmap: &DfBitmap, palette: &DfPalette) -> Picture {
    let data = bitmap
        .data
        .iter()
        .flat_map(|&i| {
            let [r, g, b] = palette.get(i);
            [r, g, b, if i == 0 { 0 } else { 255 }]
        })
        .collect();
    Picture { width: bitmap.width as usize, height: bitmap.height as usize, data }
}

/// The tool's half: the spec that rebuilds `picture` from `src` placed at `at`, every differing pixel an edit. A
/// pixel clear in both is equal, as the cutout never draws the colour under it.
pub fn derive_spec(from: (i32, i32, i32), picture: &Picture, src: &Picture, at: (i64, i64)) -> DerivedSpec {
    let size = Some((picture.width, picture.height));
    let base = compose_derived_picture(&DerivedSpec { from, size, at, edits: vec![] }, src).expect("no edits");
    let mut edits = vec![];
    for y in 0..picture.height {
        for x in 0..picture.width {
            let i = (y * picture.width + x) * 4;
            let (p, b) = (&picture.data[i..i + 4], &base.data[i..i + 4]);
            if (p[3] == 0 && b[3] == 0) || p == b {
                continue;
            }
            edits.push((x as i64, y as i64, p.iter().map(|v| format!("{v:02x}")).collect()));
        }
    }
    let same = picture.width == src.width && picture.height == src.height;
    DerivedSpec { from, size: if same { None } else { size }, at, edits }
}

/// A tiled spec: the paint's row y is row (y + scroll) mod height; the record's pixel under the frame's (x, y) is
/// ((x + tile.0) mod w, (y + tile.1) mod h).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TiledSpec {
    pub size: (usize, usize),
    pub scroll: i64,
    pub tile: (i64, i64),
    pub key: String,
}

fn wrap(v: i64, n: usize) -> usize {
    v.rem_euclid(n as i64) as usize
}

/// The picture: the paint, a key pixel opaque with the record's colour, every other pixel the author's.
pub fn compose_tiled_picture(spec: &TiledSpec, src: &Picture, paint: &Picture) -> Result<Picture, String> {
    let (w, h) = spec.size;
    if paint.width != w || paint.height != h {
        return Err(format!("derived texture: a {}x{} paint for a {w}x{h} picture", paint.width, paint.height));
    }
    let k = hex4(&spec.key);
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        let sy = wrap(y as i64 + spec.tile.1, src.height);
        let row = wrap(y as i64 + spec.scroll, h);
        data[y * w * 4..(y + 1) * w * 4].copy_from_slice(&paint.data[row * w * 4..(row + 1) * w * 4]);
        for x in 0..w {
            let d = (y * w + x) * 4;
            if data[d..d + 4] != k {
                continue;
            }
            let s = (sy * src.width + wrap(x as i64 + spec.tile.0, src.width)) * 4;
            data[d..d + 3].copy_from_slice(&src.data[s..s + 3]);
            data[d + 3] = 255;
        }
    }
    Ok(Picture { width: w, height: h, data })
}

/// What deriveTiledPaint counts: the paint and its pixels from the record, the author's own and clear.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TiledPaint {
    pub paint: Picture,
    pub from_record: usize,
    pub own: usize,
    pub clear: usize,
}

/// The tool's half of [`compose_tiled_picture`]; refuses a picture that holds the key colour itself.
pub fn derive_tiled_paint(picture: &Picture, src: &Picture, tile: (i64, i64), key: &str) -> Result<TiledPaint, String> {
    let (w, h) = (picture.width, picture.height);
    let k = hex4(key);
    let mut data = vec![0u8; w * h * 4];
    let (mut from_record, mut own, mut clear) = (0, 0, 0);
    for y in 0..h {
        let sy = wrap(y as i64 + tile.1, src.height);
        for x in 0..w {
            let i = (y * w + x) * 4;
            let p = &picture.data[i..i + 4];
            if p[3] == 0 {
                clear += 1;
                continue;
            }
            if p == k {
                return Err(format!("derived texture: the picture holds the key colour {key} itself at {x},{y}"));
            }
            let s = (sy * src.width + wrap(x as i64 + tile.0, src.width)) * 4;
            if p[3] == 255 && p[..3] == src.data[s..s + 3] {
                data[i..i + 4].copy_from_slice(&k);
                from_record += 1;
            } else {
                data[i..i + 4].copy_from_slice(p);
                own += 1;
            }
        }
    }
    Ok(TiledPaint { paint: Picture { width: w, height: h, data }, from_record, own, clear })
}
