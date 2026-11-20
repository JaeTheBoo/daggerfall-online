//! Port of src/world/imperialWindows.js: the Imperial facades' glass, read off their own paintings, as the window masks
//! the night window light and the lit glass take. A facade's glass is every texel its tone law paints from ramp 1
//! (the window's own); the arcade's ramp 1 is its loggia's shade, so it carries no mask and stays dark at night.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::paint::{art, imperial_art, Picture, CAPITAL_ARCHIVE};

/// LIT_FACADES: the facades whose ramp 1 is glass.
pub const LIT_FACADES: [u32; 6] =
    [art::FACADE_OCHRE, art::FACADE_BRICK, art::FACADE_WHITE, art::FACADE_STONE, art::FACADE_TIMBER, art::GROUND_SHOP];
/// FACADE_GLASS_RAMP: the ramp a facade's glass is painted in.
pub const FACADE_GLASS_RAMP: usize = 1;

fn masks() -> &'static BTreeMap<u32, Picture> {
    static MASKS: OnceLock<BTreeMap<u32, Picture>> = OnceLock::new();
    MASKS.get_or_init(|| {
        let mut all = BTreeMap::new();
        // the paintings' own tone laws, read for their ramp alone: white where the glass is
        imperial_art(&mut all, |_, _, _, w, h, tone| {
            let mut rgba = vec![0u8; (w * h * 4) as usize];
            for y in 0..h {
                for x in 0..w {
                    if tone(x, y).1 == FACADE_GLASS_RAMP {
                        let at = ((y * w + x) * 4) as usize;
                        rgba[at..at + 4].fill(255);
                    }
                }
            }
            Picture { width: w as u32, height: h as u32, rgba }
        });
        all.retain(|k, _| LIT_FACADES.contains(k));
        all
    })
}

/// facadeGlass: a facade's glass as its window mask's raster (top row first), or `None` for a picture of no window.
pub fn facade_glass(archive: u32, record: u32) -> Option<&'static Picture> {
    if archive == CAPITAL_ARCHIVE {
        masks().get(&record)
    } else {
        None
    }
}

/// standInWindowMask: the mask as the window upload takes it, rows bottom-up (`Picture::bottom_up`), or `None`.
pub fn stand_in_window_mask(archive: u32, record: u32) -> Option<(u32, u32, Vec<u8>)> {
    facade_glass(archive, record).map(|m| (m.width, m.height, m.bottom_up()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(b: &[u8]) -> u64 {
        b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
    }

    #[test]
    fn masks_match_js() {
        // node: standInWindowMask(38400, r) for each lit facade: glass texel count and FNV-1a 64 of its bytes
        let want: [(u32, usize, u64); 6] = [
            (21, 1326, 0x766448331ef356d),
            (22, 1326, 0x766448331ef356d),
            (23, 1322, 0x459ad603ec463f7d),
            (24, 1326, 0x766448331ef356d),
            (25, 1326, 0x766448331ef356d),
            (26, 2660, 0xa8437607def03055),
        ];
        for (record, glass, hash) in want {
            let (w, h, data) = stand_in_window_mask(CAPITAL_ARCHIVE, record).unwrap();
            assert_eq!((w, h), (64, 128));
            assert_eq!(data.chunks(4).filter(|p| p[0] == 255).count(), glass, "record {record}");
            assert_eq!(fnv(&data), hash, "record {record}");
        }
        assert!(stand_in_window_mask(CAPITAL_ARCHIVE, art::GROUND_ARCADE).is_none());
        assert!(stand_in_window_mask(0, art::FACADE_OCHRE).is_none());
    }
}
