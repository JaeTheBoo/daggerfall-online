//! The monuments where they stand (src/scenes/lefayMonumentHost.js `createMonuments`): one pool a monument (Julian
//! LeFay's in Gothway Garden, Patrick Stewart's by the White-Gold Tower), each its stone stood on the ground at the
//! site the world names, its collider held back while a body stands where it would rise, the eye's boxes, its press,
//! and the flowers thrown in flight and laid. The pool is dfo-hosts `land::monument::Monument`. The flowers are the
//! character's own pile and are never sent.
//!
//! Where each monument stands is the place's spot (dfo-rulesl `lefay::monument_spot_of`), stood by [`Monuments::stand`];
//! the inscription is dfo-rulesl `lefay`'s TEXT. Seam: the stone's mesh and the flowers' pictures are not drawn here.

use dfo_hosts::land::monument::{press_of, Monument, Press, Toss};
use dfo_rulesl::lefay::{self, Spot, LEFAY_TEXT, STEWART_TEXT};
use dfo_society::lw_town_paths::NavGrid;

use super::{HostFrame, HostOut};

/// world/lefayMonument.js MONUMENTS' ids, in their order.
pub const MONUMENT_IDS: [&str; 2] = ["lefay", "stewart"];

#[derive(Default)]
pub struct Monuments {
    pub pools: [Monument; 2],
    /// Each monument's site this frame: the scene's (x, z) of its middle and the spot's own key, None where its place
    /// is not built.
    pub sites: [Option<[f64; 3]>; 2],
    /// The flowers laid (the character's pile, kept by the host while the place stands).
    pub laid: Vec<(usize, Toss)>,
    gen: u32,
    seed: u32,
    /// The town pixel whose monument stands (its world key), so its leaving takes the stone down.
    stood_by: Option<i64>,
}

impl Monuments {
    /// world.js `site(id)`: the place's monument (`monument_spot_of`, its spot in the location frame) stood at
    /// `frame`, the scene's corner of that frame (pixelTranslation + locOrigin, its y the vertical compensation); the
    /// other monument stands nowhere.
    pub fn stand(&mut self, at: Option<(lefay::Monument, Spot)>, frame: [f64; 3]) {
        self.sites = [None, None];
        if let Some((m, s)) = at {
            let i = match m {
                lefay::Monument::Lefay => 0,
                lefay::Monument::Stewart => 1,
            };
            self.sites[i] = Some([frame[0] + s.x, frame[2] + s.z, frame[1]]);
        }
    }

    /// pixelBuild.js: a town pixel built. Gothway Garden's monument stands on its walk grid's open bench
    /// (`monument_spot_of` over `grid`), in the location frame whose scene origin is `origin` (x, z).
    pub fn town_built(
        &mut self,
        key: i64,
        region: Option<f64>,
        name: Option<&str>,
        grid: &dyn NavGrid,
        origin: [f64; 2],
    ) {
        let lefay_town = matches!((region, name), (Some(r), Some(n)) if lefay::is_lefay_town(r as i64, n));
        if !lefay_town {
            return;
        }
        let (w, h) = (grid.width(), grid.height());
        let bytes = grid.grid().map(<[u8]>::to_vec).unwrap_or_else(|| {
            (0..w * h).map(|i| (grid.weight_at((i % w) as i64, (i / w) as i64) as u8) << 4).collect()
        });
        let nav = lefay::Nav { width: w as i64, height: h as i64, grid: bytes };
        let Some(at) = lefay::monument_spot_of(false, true, Some(&nav)) else { return };
        self.stand(Some(at), [origin[0], 0.0, origin[1]]);
        self.stood_by = Some(key);
    }

    /// The town pixel `key` dropped: its monument no longer stands.
    pub fn town_dropped(&mut self, key: i64) {
        if self.stood_by == Some(key) {
            self.stood_by = None;
            self.stand(None, [0.0; 3]);
        }
    }

    /// `frame()`: each stone stood and each flower in flight moved; a landed one laid.
    pub fn frame(&mut self, f: &HostFrame) -> Option<[f64; 3]> {
        let feet = f.ground_at(f.eye[0], f.eye[2]).map(|y| [f.eye[0], y, f.eye[2]]);
        let mut at = None;
        for (i, p) in self.pools.iter_mut().enumerate() {
            let ground = |x: f64, z: f64| f.ground_at(x, z).unwrap_or(f64::NAN);
            let (a, landed) = p.frame(self.sites[i], ground, feet, f.wall_ms);
            at = a.or(at);
            self.laid.extend(landed.into_iter().filter(|t| t.gen == self.gen).map(|t| (i, t)));
        }
        at
    }

    /// `activate(key, mode, verb)` on monument `i`: Read says its inscription, Steal takes nothing, else a flower.
    pub fn activate(
        &mut self,
        i: usize,
        mode: &str,
        verb: Option<&str>,
        eye: [f64; 3],
        now_ms: f64,
        out: &mut HostOut,
    ) {
        let Some(p) = self.pools.get_mut(i) else { return };
        match press_of(mode, verb) {
            Press::Read => {
                let text = if i == 0 { &LEFAY_TEXT } else { &STEWART_TEXT };
                out.says.extend(text.read.iter().map(|l| (*l).to_owned()));
            }
            Press::Steal => {}
            Press::Throw => {
                let seed = &mut self.seed;
                let rand = move || {
                    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    f64::from(*seed) / 4_294_967_296.0
                };
                p.throw(Some(eye), now_ms, self.gen, rand);
            }
        }
    }

    /// `destroyAll()`: the place torn down; the laid flowers of this restore are let go.
    pub fn destroy_all(&mut self) {
        self.pools.iter_mut().for_each(|p| _ = p.destroy_all());
        self.laid.clear();
        self.gen += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn no_site_no_stone_and_a_read_says_the_inscription() {
        let mut m = Monuments::default();
        assert_eq!(m.frame(&frame_at(0.0)), None, "nothing built: nothing stands");
        let mut out = HostOut::default();
        m.activate(1, "info", None, [0.0; 3], 0.0, &mut out);
        assert_eq!(out.says.len(), 3);
        assert_eq!(out.says[0], STEWART_TEXT.read[0]);
        m.stand(Some((lefay::Monument::Stewart, lefay::stewart_spot())), [100.0, 2.0, -50.0]);
        let s = lefay::stewart_spot();
        assert_eq!(m.sites, [None, Some([100.0 + s.x, -50.0 + s.z, 2.0])]);
    }

    struct Open(usize);
    impl NavGrid for Open {
        fn width(&self) -> usize {
            self.0
        }
        fn height(&self) -> usize {
            self.0
        }
        fn weight_at(&self, _: i64, _: i64) -> f64 {
            1.0
        }
    }

    #[test]
    fn gothway_garden_stands_its_monument_on_the_grid_and_its_leaving_takes_it_down() {
        let mut m = Monuments::default();
        m.town_built(7, Some(17.0), Some("Daggerfall"), &Open(64), [0.0; 2]);
        assert_eq!(m.sites, [None, None], "another town: nothing");
        m.town_built(9, Some(17.0), Some(lefay::LEFAY_TOWN), &Open(64), [1000.0, -500.0]);
        let [x, z, y] = m.sites[0].expect("the stone stands");
        assert!((1000.0..1000.0 + 64.0 * lefay::NAV_CELL).contains(&x), "{x}");
        assert!((-500.0..-500.0 + 64.0 * lefay::NAV_CELL).contains(&z), "{z}");
        assert_eq!(y, 0.0);
        m.town_dropped(7);
        assert!(m.sites[0].is_some(), "another pixel's leaving keeps it");
        m.town_dropped(9);
        assert_eq!(m.sites, [None, None]);
    }
}
