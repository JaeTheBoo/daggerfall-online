//! The tile set a texture mod or pack dresses a ground archive with (`src/systems/dfmodTextures.js`
//! dfmodGroundLayers, groundLayers, studioGround): one layer per record of the classic TEXTURE file, at one size,
//! with the classic record (resampled to that size) standing for any record nothing replaces.
//!
//! The mod door itself (which mod decides an archive, its bundles, loose files and the decode of their pictures, the
//! cache of built sets) is the app's file plumbing; these take the pictures it found, already in the classic
//! layers' row order (GetColor32's, bottom row first).

use crate::dress::Layer;
use dfo_assets::resample::resample_rgba;

/// classicAt: a layer at `w` x `h` (itself when it is that size already), box-filtered by src/formats/resample.js.
pub fn classic_at(c: &Layer, w: usize, h: usize) -> Layer {
    if c.width == w && c.height == h {
        return c.clone();
    }
    let (width, height, colors) = resample_rgba(&c.colors, c.width, c.height, w as f64, h as f64);
    Layer { width, height, colors }
}

/// A built set and whether every picture it asked for came (`whole`; a set short of one is answered, not kept).
#[derive(Clone, Debug, PartialEq)]
pub struct ModGround {
    pub layers: Option<Vec<Layer>>,
    pub whole: bool,
}

/// groundLayers' array arm: a mod's texture array at the archive's depth. `slices` one per record (None a slice
/// that would not load); refused (None) unless there is one a record, the first loaded and all one size.
pub fn array_ground(classic: &[Layer], slices: &[Option<Layer>]) -> Option<ModGround> {
    let first = slices.iter().flatten().next()?;
    if slices.len() != classic.len()
        || slices.iter().flatten().any(|i| i.width != first.width || i.height != first.height)
    {
        return None;
    }
    let (w, h) = (first.width, first.height);
    let layers = slices.iter().zip(classic).map(|(s, c)| s.clone().unwrap_or_else(|| classic_at(c, w, h))).collect();
    Some(ModGround { layers: Some(layers), whole: slices.iter().all(Option::is_some) })
}

/// groundLayers' records arm: `owners[r]` whether a pack or loose file carries record r, `pics[r]` its picture if it
/// loaded. The set's size is record 0's picture, else the classic record 0's; a picture of another size stands as
/// the classic record.
pub fn record_ground(classic: &[Layer], owners: &[bool], pics: &[Option<Layer>]) -> ModGround {
    if !owners.iter().any(|&o| o) {
        return ModGround { layers: None, whole: true };
    }
    let whole = owners.iter().enumerate().all(|(r, &o)| !o || pics.get(r).is_some_and(Option::is_some));
    if !pics.iter().any(Option::is_some) {
        return ModGround { layers: None, whole };
    }
    let size = pics.first().and_then(Option::as_ref).unwrap_or(&classic[0]);
    let (w, h) = (size.width, size.height);
    let layers = classic
        .iter()
        .enumerate()
        .map(|(r, c)| match pics.get(r).and_then(Option::as_ref) {
            Some(p) if p.width == w && p.height == h => p.clone(),
            _ => classic_at(c, w, h),
        })
        .collect();
    ModGround { layers: Some(layers), whole }
}

/// studioGround: the studio's pictures of `records` laid over `set` (the mod's or the classic layers), the set at
/// its largest picture's size. A picture that would not load leaves its record as the set had it.
pub fn studio_ground(classic: &[Layer], set: ModGround, records: &[usize], pics: &[Option<Layer>]) -> ModGround {
    if !pics.iter().any(Option::is_some) {
        return ModGround { layers: set.layers, whole: false };
    }
    let base = set.layers.unwrap_or_else(|| classic.to_vec());
    let (mut w, mut h) = (base[0].width, base[0].height);
    for p in pics.iter().flatten() {
        if p.width * p.height > w * h {
            (w, h) = (p.width, p.height);
        }
    }
    let mut out: Vec<Layer> = base.iter().map(|l| classic_at(l, w, h)).collect();
    for (k, &r) in records.iter().enumerate() {
        if let Some(Some(p)) = pics.get(k) {
            out[r] = classic_at(p, w, h);
        }
    }
    ModGround { layers: Some(out), whole: set.whole && pics.iter().all(Option::is_some) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: usize, rgba: [u8; 4]) -> Layer {
        Layer { width: w, height: w, colors: rgba.repeat(w * w) }
    }

    #[test]
    fn a_record_set_takes_record_zeros_size_and_the_classic_stands_in() {
        let classic = vec![solid(4, [1, 2, 3, 255]), solid(4, [9, 9, 9, 255]), solid(4, [5, 5, 5, 255])];
        let pics = vec![Some(solid(8, [200, 0, 0, 255])), None, Some(solid(2, [0, 200, 0, 255]))];
        let g = record_ground(&classic, &[true, true, true], &pics);
        assert!(!g.whole, "record 1 was owned and did not come");
        let l = g.layers.unwrap();
        assert_eq!(l.iter().map(|l| l.width).collect::<Vec<_>>(), [8, 8, 8]);
        assert_eq!(&l[2].colors[..4], &[5, 5, 5, 255], "a picture of another size stands as the classic record");
        assert_eq!(record_ground(&classic, &[false; 3], &pics), ModGround { layers: None, whole: true });
    }

    #[test]
    fn an_array_of_another_depth_or_size_is_refused() {
        let classic = vec![solid(4, [1, 2, 3, 255]); 2];
        assert!(array_ground(&classic, &[Some(solid(8, [0; 4]))]).is_none());
        assert!(array_ground(&classic, &[Some(solid(8, [0; 4])), Some(solid(4, [0; 4]))]).is_none());
        let g = array_ground(&classic, &[None, Some(solid(8, [7; 4]))]).unwrap();
        assert!(!g.whole);
        assert_eq!(g.layers.unwrap()[0].width, 8);
    }

    #[test]
    fn the_studio_lays_its_records_at_its_largest_size() {
        let classic = vec![solid(4, [1, 2, 3, 255]); 3];
        let set = ModGround { layers: None, whole: true };
        let g = studio_ground(&classic, set, &[2], &[Some(solid(16, [7, 7, 7, 255]))]);
        let l = g.layers.unwrap();
        assert!(g.whole && l.iter().all(|l| l.width == 16));
        assert_eq!(&l[2].colors[..4], &[7, 7, 7, 255]);
        assert_eq!(&l[0].colors[..4], &[1, 2, 3, 255]);
    }
}
