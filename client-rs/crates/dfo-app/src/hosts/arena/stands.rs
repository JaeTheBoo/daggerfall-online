//! The colosseum's stands filled for a bout (src/scenes/arena/arenaBouts.js buildCrowd, crowdFrame): the bout's crowd
//! seated on the tiers the floor's ground holds, each figure flipping its frames at the crowd's mood and the tiers
//! hopping when it roars.

use std::collections::HashMap;
use std::path::Path;

use dfo_arena::arena::crowd::{crowd_count, crowd_flip_fps, crowd_hop, seat_people, Crowd, Seat, SeatPerson};
use dfo_arena::arena::ladder::{arena_hash, NextBout, SeededRng};
use dfo_arena::arena::scenes::CROWD_SCALE;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_mobiles::nude_flats::drawn_flat;
use dfo_mobiles::size::SpriteFrame;
use dfo_scene::arena::floor::{crowd_seats, pick_seats};

/// The seats' ring step (crowdSeats' default stride), metres.
const SEAT_STEP: f64 = 1.15;

/// One figure: where it sits (the floor's frame), its drawn flat, its half of the flip, its size and frames.
struct Sat {
    at: [f64; 3],
    archive: u16,
    record: u16,
    half: bool,
    size: [f64; 2],
    frames: i32,
}

#[derive(Default)]
pub struct Stands {
    sat: Vec<Sat>,
}

/// sizeOf(tex, record, scale): the record's size with its own scale or the crowd's override, metres; the JS's
/// 1.1 by 1.95 when the texture will not read.
fn size_of(tex: Option<&TextureFile>, record: u16, scale: Option<i64>) -> ([f64; 2], i32) {
    let Some(t) = tex else { return ([1.1, 1.95], 1) };
    let r = i32::from(record);
    let (w, h) = t.size(r);
    let (sx, sy) = scale.map_or_else(|| t.scale(r), |k| (k as i16, k as i16));
    let grow = |v: i32, k: i16| (f64::from(v) + (f64::from(v) * (f64::from(k) / 256.0)).trunc()) * 0.025;
    ([grow(w, sx), grow(h, sy)], t.frame_count(r).max(1))
}

impl Stands {
    /// buildCrowd: `n` seated by the bout's step (`next`) or an exhibition's house, on the tiers `height_at` finds
    /// (over the sand, the floor's frame). A relay's bout seeds its draws with 0, as startRelay's `seed`.
    // shortcut: an exhibition's house reads tier 0 (the hour's exhibition tier is not carried here), the halves are not
    // washed in their banners' colours (dfo-render's billboards take no tint), and Show Nudity reads off.
    pub fn build(arena2: &Path, next: Option<&NextBout>, height_at: &dyn Fn(f64, f64) -> Option<f64>) -> Stands {
        let seats = crowd_seats(height_at, SEAT_STEP);
        let n = match next {
            Some(nx) => crowd_count("ladder", nx.tier as f64, nx.champion, nx.grand),
            None => crowd_count("exhibition", 0.0, false, false),
        };
        let seed = 0.0;
        let mut pick = SeededRng::new(arena_hash(seed, 3.0));
        let mut who = SeededRng::new(arena_hash(seed, 4.0));
        let picked: Vec<Seat> = pick_seats(&seats, n.max(0) as usize, || pick.next())
            .iter()
            .map(|q| Seat { x: q.x, y: q.y, z: q.z, best: q.best })
            .collect();
        let people: Vec<SeatPerson> = seat_people(&picked, &mut || who.next());
        let mut bytes: HashMap<u16, Option<Vec<u8>>> = HashMap::new();
        let mut sizes: HashMap<(u16, u16), ([f64; 2], i32)> = HashMap::new();
        let mut sat = Vec::with_capacity(people.len());
        for s in people {
            let (a, r) = drawn_flat(s.archive as i32, s.record as i32, false);
            let (archive, record) = (a as u16, r as u16);
            let (size, frames) = *sizes.entry((archive, record)).or_insert_with(|| {
                let name = tex_name(u32::from(archive));
                let b = bytes.entry(archive).or_insert_with(|| dfo_scene::build::read_arena2(arena2, &name).ok());
                let tex = b.as_deref().and_then(|b| TextureFile::load(b, &name, None).ok());
                let scale = CROWD_SCALE.iter().find(|c| c.0 == i64::from(archive)).map(|c| c.1);
                size_of(tex.as_ref(), record, scale)
            });
            sat.push(Sat { at: [s.x, s.y, s.z], archive, record, half: s.phase >= 0.5, size, frames });
        }
        Stands { sat }
    }

    /// crowdFrame at `now`: each figure's frame and the tiers' hop, about the sand's `centre`.
    pub fn frames(&self, crowd: Option<&Crowd>, now: f64, centre: [f64; 3]) -> Vec<SpriteFrame> {
        let (fps, hop) = crowd.map_or((crowd_flip_fps(0.0), 0.0), |c| (crowd_flip_fps(c.mood), crowd_hop(c, now)));
        self.sat
            .iter()
            .map(|s| {
                let half = if s.half { 1.0 } else { 0.0 };
                let up = if s.half { hop } else { hop * 0.6 };
                let n = f64::from(s.frames);
                let frame = if s.frames > 1 { ((now / 1000.0) * fps + half * 0.5 * n).floor() % n } else { 0.0 };
                SpriteFrame {
                    archive: s.archive,
                    record: s.record,
                    frame: frame as u16,
                    size: s.size,
                    mirror: false,
                    base: [centre[0] + s.at[0], centre[1] + up + s.at[1], centre[2] + s.at[2]],
                }
            })
            .collect()
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.sat.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stands_seat_the_houses_count_and_flip_by_halves() {
        // a terrace 8 m over the sand all the way round; no archive: every figure the JS's fallback size
        let tiers = |x: f64, z: f64| ((20.0..38.0).contains(&x.hypot(z))).then_some(8.0);
        let s = Stands::build(Path::new("/nowhere"), None, &tiers);
        assert_eq!(s.len(), crowd_count("exhibition", 0.0, false, false) as usize);
        let f = s.frames(None, 0.0, [1.0, 2.0, 3.0]);
        assert!(f.iter().all(|f| f.size == [1.1, 1.95] && (f.base[1] - 10.0).abs() < 1e-9));
    }
}
