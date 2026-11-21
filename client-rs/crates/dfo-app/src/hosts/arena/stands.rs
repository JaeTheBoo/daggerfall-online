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
    /// Its half's wash (crowdWash), white with none.
    tint: [f32; 3],
}

#[derive(Default)]
pub struct Stands {
    sat: Vec<Sat>,
}

/// sizeOf(tex, record, scale): the record's size with its own scale or the crowd's override, metres; the JS's
/// 1.1 by 1.95 when the texture will not read.
pub(super) fn size_of(tex: Option<&TextureFile>, record: u16, scale: Option<i64>) -> ([f64; 2], i32) {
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
    /// `ex` the watched exhibition's hour (its tier, exhibitionFor's); `nudity` the player's Show Nudity.
    pub fn build(
        arena2: &Path,
        next: Option<&NextBout>,
        ex: Option<f64>,
        nudity: bool,
        halves: &[Option<String>; 2],
        height_at: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Stands {
        let seats = crowd_seats(height_at, SEAT_STEP);
        let n = match next {
            Some(nx) => crowd_count("ladder", nx.tier as f64, nx.champion, nx.grand),
            None => {
                let tier =
                    ex.and_then(|h| dfo_arena::duel::arena_exhibition::exhibition_for(h * 60.0)).map_or(0, |e| e.tier);
                crowd_count("exhibition", tier as f64, false, false)
            }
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
            let (a, r) = drawn_flat(s.archive as i32, s.record as i32, nudity);
            let (archive, record) = (a as u16, r as u16);
            let (size, frames) = *sizes.entry((archive, record)).or_insert_with(|| {
                let name = tex_name(u32::from(archive));
                let b = bytes.entry(archive).or_insert_with(|| dfo_scene::build::read_arena2(arena2, &name).ok());
                let tex = b.as_deref().and_then(|b| TextureFile::load(b, &name, None).ok());
                let scale = CROWD_SCALE.iter().find(|c| c.0 == i64::from(archive)).map(|c| c.1);
                size_of(tex.as_ref(), record, scale)
            });
            // ARENA5: each half of the tiers whose side fights under a banner is washed in its colours
            let split = halves.iter().any(Option::is_some);
            let side = if split { dfo_arena::arena::crowd::crowd_half_of(s.x) as usize } else { 0 };
            let wash = halves.get(side).cloned().flatten().filter(|_| split);
            let tint =
                wash.and_then(|b| dfo_arena::arena::crowd::crowd_wash(&b)).map_or([1.0; 3], |c| c.map(|v| v as f32));
            sat.push(Sat { at: [s.x, s.y, s.z], archive, record, half: s.phase >= 0.5, size, frames, tint });
        }
        Stands { sat }
    }

    /// crowdFrame at `now`: each figure's frame and the tiers' hop, about the sand's `centre`.
    pub fn frames(&self, crowd: Option<&Crowd>, now: f64, centre: [f64; 3]) -> Vec<(SpriteFrame, [f32; 3])> {
        let (fps, hop) = crowd.map_or((crowd_flip_fps(0.0), 0.0), |c| (crowd_flip_fps(c.mood), crowd_hop(c, now)));
        self.sat
            .iter()
            .map(|s| {
                let half = if s.half { 1.0 } else { 0.0 };
                let up = if s.half { hop } else { hop * 0.6 };
                let n = f64::from(s.frames);
                let frame = if s.frames > 1 { ((now / 1000.0) * fps + half * 0.5 * n).floor() % n } else { 0.0 };
                let f = SpriteFrame {
                    archive: s.archive,
                    record: s.record,
                    frame: frame as u16,
                    size: s.size,
                    mirror: false,
                    base: [centre[0] + s.at[0], centre[1] + up + s.at[1], centre[2] + s.at[2]],
                };
                (f, s.tint)
            })
            .collect()
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.sat.len()
    }
}

/// arenaBouts.js THROW_MS: a throw's flight.
pub const THROW_MS: f64 = 900.0;

/// One flat thrown from the stands (throwAt): from the tiers to the sand about a fighter, in the floor's frame.
pub struct Throw {
    archive: u16,
    record: u16,
    size: [f64; 2],
    from: [f64; 3],
    to: [f64; 3],
    at: f64,
}

/// throwAt(C, ids, count, kinds): `count` flats of `kinds` thrown at the fighters standing at `at` (the sand's frame),
/// on the bout's dice (seed 0, as startRelay's), told at `now`.
pub fn throw_at(arena2: &Path, at: &[[f64; 2]], count: i64, kinds: &[[i64; 2]], now: f64) -> Vec<Throw> {
    let mut out = Vec::new();
    if count <= 0 {
        return out;
    }
    let mut rng = SeededRng::new(arena_hash(0.0, (9 + count) as f64));
    let mut dice = || rng.next();
    let mut bytes: HashMap<u16, Option<Vec<u8>>> = HashMap::new();
    for _ in 0..count {
        let [archive, record] = kinds[(dice() * kinds.len() as f64).floor() as usize];
        let (archive, record) = (archive as u16, record as u16);
        let name = tex_name(u32::from(archive));
        let b = bytes.entry(archive).or_insert_with(|| dfo_scene::build::read_arena2(arena2, &name).ok());
        let tex = b.as_deref().and_then(|b| TextureFile::load(b, &name, None).ok());
        let (size, _) = size_of(tex.as_ref(), record, None);
        let a = dice() * std::f64::consts::PI * 2.0;
        let r0 = 22.0 + dice() * 6.0;
        let target = if at.is_empty() { [0.0, 0.0] } else { at[(dice() * at.len() as f64).floor() as usize] };
        let to = [target[0] + (dice() - 0.5) * 5.0, 0.0, target[1] + (dice() - 0.5) * 5.0];
        out.push(Throw {
            archive,
            record,
            size: [size[0] * 0.6, size[1] * 0.6],
            from: [a.cos() * r0, 8.0, a.sin() * r0],
            to,
            at: now + dice() * 600.0,
        });
    }
    out
}

impl Throw {
    /// crowdFrame's throw: its arc at `now` (k unclamped below 0, as the JS's), about the sand's `centre`.
    pub fn frame(&self, now: f64, centre: [f64; 3]) -> SpriteFrame {
        let k = ((now - self.at) / THROW_MS).min(1.0);
        let y = self.from[1] + (self.to[1] - self.from[1]) * k + (std::f64::consts::PI * k).sin() * 3.0;
        let lerp = |i: usize| self.from[i] + (self.to[i] - self.from[i]) * k;
        SpriteFrame {
            archive: self.archive,
            record: self.record,
            frame: 0,
            size: self.size,
            mirror: false,
            base: [centre[0] + lerp(0), centre[1] + y, centre[2] + lerp(2)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stands_seat_the_houses_count_and_flip_by_halves() {
        // a terrace 8 m over the sand all the way round; no archive: every figure the JS's fallback size
        let tiers = |x: f64, z: f64| ((20.0..38.0).contains(&x.hypot(z))).then_some(8.0);
        let s = Stands::build(Path::new("/nowhere"), None, None, false, &[Some("red".into()), None], &tiers);
        assert_eq!(s.len(), crowd_count("exhibition", 0.0, false, false) as usize);
        let f = s.frames(None, 0.0, [1.0, 2.0, 3.0]);
        assert!(f.iter().all(|(f, _)| f.size == [1.1, 1.95] && (f.base[1] - 10.0).abs() < 1e-9));
        let red = dfo_arena::arena::crowd::crowd_wash("red").unwrap().map(|v| v as f32);
        assert!(f
            .iter()
            .all(|(f, t)| *t == if f.base[0] - 1.0 < 0.0 { red } else { [1.0; 3] } || *t == red || *t == [1.0; 3]));
        assert!(f.iter().any(|(_, t)| *t == red) && f.iter().any(|(_, t)| *t == [1.0; 3]), "the Red's half washed");
    }

    #[test]
    fn a_throw_flies_from_the_tiers_to_the_sand_in_throw_ms() {
        let t = throw_at(Path::new("/nowhere"), &[[2.0, 3.0]], 3, &dfo_arena::arena::crowd::THROWN_FLOWERS, 0.0);
        assert_eq!(t.len(), 3);
        let th = &t[0];
        let land = th.frame(th.at + THROW_MS + 5.0, [0.0; 3]);
        assert!((land.base[0] - th.to[0]).abs() < 1e-9 && land.base[1].abs() < 1e-9, "on the sand at its end");
        assert!((th.to[0] - 2.0).abs() <= 2.5 && (th.to[2] - 3.0).abs() <= 2.5, "about its fighter");
        assert!(th.frame(th.at, [0.0; 3]).base[1] == 8.0, "from the tiers");
    }
}
