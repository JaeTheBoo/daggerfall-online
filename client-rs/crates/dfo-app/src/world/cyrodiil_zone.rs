//! pkg-dungeon: the open zone's mask (src/systems/wild/cyrodiilZone.js cyrodiilMask): the Imperial Province's box off
//! the land trace's picture (`cyrodiilBox`), then dfo-arena's `cyrodiil_mask_of` over it with the province's theatre
//! as the pixel law. Made once, off the frame's thread; the PvP hosts read the ring under my map pixel
//! (world.js wildFrame `wildRingAt`).
//!
//! Departure, named: the province's own water (cyrodiilZone.js provinceWaterAt, NIBEN-SEA) is not in the law, so the
//! Niben and Lake Rumare stand outside the zone until it is ported.

use std::sync::mpsc::Receiver;

use dfo_arena::wild::mask::{wild_ring_at, CellBox, WildMask};
use dfo_terrain::tamriel_land::{PICTURE_H, PICTURE_W};

use super::tamriel_trace::TamrielTrace;
use super::theatres::theatre_at;

/// cyrodiilZone.js CYRODIIL_THEATRE: tamrielLand.js IMPERIAL_ID, the province's THEATRE_KEYS index.
pub const CYRODIIL_THEATRE: i64 = 9;

/// `cyrodiilBox`: every picture unit whose middle is the province's, widened a unit each way, in map pixels.
pub fn cyrodiil_box(t: &TamrielTrace) -> Option<CellBox> {
    let key = dfo_society::town_tables::THEATRE_KEYS[CYRODIIL_THEATRE as usize];
    let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    for py in 0..PICTURE_H as i64 {
        for px in 0..PICTURE_W as i64 {
            if t.law.province_key_at(px as f64 + 0.5, py as f64 + 0.5) != Some(key) {
                continue;
            }
            (x0, x1, y0, y1) = (x0.min(px), x1.max(px), y0.min(py), y1.max(py));
        }
    }
    if x1 < x0 {
        return None;
    }
    let (ax, ay) = t.fit.picture_to_bay((x0 - 1) as f64, (y0 - 1) as f64);
    let (bx, by) = t.fit.picture_to_bay((x1 + 2) as f64, (y1 + 2) as f64);
    Some(CellBox { x0: ax.floor() as i64, y0: ay.floor() as i64, x1: bx.ceil() as i64, y1: by.ceil() as i64 })
}

/// The zone's mask over the trace (`cyrodiilMask`), None where the picture holds no such province.
pub fn cyrodiil_mask(t: &TamrielTrace) -> Option<WildMask> {
    let law = |x: i64, y: i64| theatre_at(t, x, y) == CYRODIIL_THEATRE;
    dfo_arena::wild::cyrodiil::cyrodiil_mask_of(cyrodiil_box(t), &law)
}

/// The mask, loaded once off the frame's thread.
#[derive(Default)]
pub struct CyrodiilZone {
    rx: Option<Receiver<Result<Option<WildMask>, String>>>,
    asked: bool,
    pub mask: Option<WildMask>,
}

impl CyrodiilZone {
    /// Ask the load once (the trace under `arena2`).
    pub fn ask(&mut self, arena2: Option<&std::path::Path>) {
        let Some(a) = arena2.filter(|_| !std::mem::replace(&mut self.asked, true)) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        let a = a.to_path_buf();
        std::thread::spawn(move || {
            let _ = tx.send(TamrielTrace::load(&a).map(|t| cyrodiil_mask(&t)));
        });
        self.rx = Some(rx);
    }

    /// A landed load becomes the mask (said once when it would not load).
    pub fn take(&mut self) {
        let Some(got) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.rx = None;
        match got {
            Ok(m) => self.mask = m,
            Err(e) => eprintln!("dfo-app: the open zone's mask did not load ({e})"),
        }
    }

    /// `wildRingAt`: the ring under map pixel (x, y), 1 the outer to 4 the heart, 0 outside or before the load.
    pub fn ring_at(&self, x: f64, y: f64) -> u32 {
        wild_ring_at(x, y, self.mask.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mask_holds_the_imperial_city_and_not_daggerfall() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(t) = TamrielTrace::load(&a).map_err(|e| eprintln!("tamriel trace: {e}, skipped")) else { return };
        let b = cyrodiil_box(&t).expect("the picture holds the Imperial Province");
        let mask = cyrodiil_mask(&t).expect("a mask over the box");
        let zone = CyrodiilZone { mask: Some(mask), ..Default::default() };
        assert_eq!(zone.ring_at(207.0, 213.0), 0, "Daggerfall stands outside the zone");
        // the box's middle row holds the province's heart somewhere past the Bay
        let my = (b.y0 + b.y1) as f64 / 2.0;
        let rings: Vec<u32> = (b.x0..=b.x1).step_by(4).map(|x| zone.ring_at(x as f64, my)).collect();
        assert!(rings.iter().any(|&r| r >= 1), "the province's middle row is in the zone");
        assert!(rings.iter().all(|&r| r <= 4));
    }
}
