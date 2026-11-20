//! The ruin and the wreck on this screen (`src/scenes/eliteGates/egGroundLook.js`): a circle's ruin (one mesh a hall,
//! `dfo_scene::elite::ruin`) and its band's wreck ([`WreckLook`]), every draw casting no shadow.
//!
//! The ruin is the circle's: stood with it, let go with it. A frame shows only the ruin of the hall the eye stands in
//! (the halls stand `EG_HALL_PITCH` apart, far past the fog). The wreck is the band's: kept while the band's circles
//! follow one another. A frame places its wings about the eye's hall's centre and hangs the underside from the eye.
//!
//! The ruin's tall pieces dither out of a third-person camera's way: each ruin has its own [`Occluders`] pass (no
//! shadow recorded), and only the eye's hall's ruin is tried on the frame's ray. The circle's own pass is the host's;
//! it adds these passes' answers to its own, as the JS's `occluders(circle)` does.
//!
//! Handed in, not made here: the halls' specs (`egCircleSpecs`, the relay's) and the built parts, made from them with
//! `dfo_scene::elite::ruin::build_ruin_part`, which takes each hall's niche boxes and route progress as data.

use dfo_events::elite::law::{eg_band_of_circle, EG_HALL_PITCH};
use dfo_events::super_dungeon::brain::SD_REALM_ORIGIN;
use dfo_scene::elite::ruin::RuinPart;
use serde_json::Value;

use super::eg_occlude::{DitherDraw, Occluders};
use super::eg_wreck_look::{LookDraw, Vista, WreckLook};

type V3 = [f64; 3];

/// A hall as the look needs it: its origin along the level, its course's middle (the wreck's anchor) and whether it
/// is a Court (the wreck stands at its Court places there).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallLook {
    pub x0: f64,
    pub zc: f64,
    pub court: bool,
}

impl HallLook {
    /// From a hall's spec (the relay's JSON): `x0`, `(len ?? 80) / 2` and a truthy `lord`.
    pub fn of_spec(s: &Value) -> Self {
        let lord = &s["lord"];
        let court = match lord {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64().is_some_and(|v| v != 0.0 && !v.is_nan()),
            Value::String(t) => !t.is_empty(),
            _ => true,
        };
        HallLook { x0: s["x0"].as_f64().unwrap_or(0.0), zc: s["len"].as_f64().unwrap_or(80.0) / 2.0, court }
    }
}

/// One hall's ruin held: its part (the model the app makes a mesh of), its draw and its dither pass.
#[derive(Debug)]
pub struct Ruin {
    pub part: RuinPart,
    pub draw: LookDraw,
    pub occ: Occluders,
}

impl Ruin {
    /// Whether its draw is hidden this frame: another hall's, or the dither pass draws it.
    pub fn hidden(&self) -> bool {
        self.draw.hidden || self.occ.hides()
    }
}

/// The ruins' passes summed (the JS's `stats().ruin`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinOccStats {
    pub pieces: usize,
    pub dithering: usize,
    pub gl_draws: usize,
}

/// What the look holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundStats {
    pub ruins: usize,
    pub drawn: usize,
    pub band: i32,
    pub wreck: usize,
    pub wreck_draws: usize,
    pub wreck_tris: usize,
}

/// createEgGroundLook.
#[derive(Debug)]
pub struct GroundLook {
    pub lite: bool,
    pub ruins: Vec<Ruin>,
    pub wreck: WreckLook,
    halls: Vec<HallLook>,
    /// The hall the eye stands in (its origin along the level).
    eye_x0: f64,
}

impl GroundLook {
    /// `lite` the phones' tier.
    pub fn new(lite: bool) -> Self {
        GroundLook { lite, ruins: Vec::new(), wreck: WreckLook::new(lite), halls: Vec::new(), eye_x0: f64::NAN }
    }

    /// Circle `c` stood: its halls, their ruins' parts (built with this look's `lite`) and its band's wreck
    /// (`vista` the band's, when the app has one; kept when the band is held already).
    pub fn stand(&mut self, c: f64, halls: Vec<HallLook>, parts: Vec<RuinPart>, vista: Option<Vista>) {
        self.halls = halls;
        self.drop_ruins();
        for part in parts {
            let mut occ = Occluders::new(false);
            occ.set(&part.model, &part.occluders);
            occ.stand();
            self.ruins.push(Ruin { part, draw: LookDraw::default(), occ });
        }
        self.wreck.stand(eg_band_of_circle(c) as i32, vista);
    }

    fn drop_ruins(&mut self) {
        self.ruins.clear();
        self.eye_x0 = f64::NAN;
    }

    /// A frame: the ruin of the hall `eye` (the dungeon's frame) stands in shown, the others hidden; the wreck placed
    /// about that hall's centre and turned on the shared clock `seconds`. Answers whether the wreck's wings were laid
    /// again (their vertices to upload).
    pub fn frame(&mut self, eye: Option<V3>, seconds: f64) -> bool {
        let Some(e) = eye else { return false };
        let Some(&first) = self.halls.first() else { return false };
        let ex = e[0] - SD_REALM_ORIGIN[0];
        let at = self.halls.iter().fold(first, |at, hl| if (hl.x0 - ex).abs() < (at.x0 - ex).abs() { *hl } else { at });
        if at.x0 != self.eye_x0 {
            // another hall: every ruin's dither let go
            self.eye_x0 = at.x0;
            for r in &mut self.ruins {
                r.occ.stand();
            }
        }
        for r in &mut self.ruins {
            r.draw.hidden = (r.part.x0 - at.x0).abs() > EG_HALL_PITCH / 2.0;
        }
        let (cx, cy, cz) = (SD_REALM_ORIGIN[0] + at.x0, SD_REALM_ORIGIN[1], SD_REALM_ORIGIN[2] + at.zc);
        self.wreck.frame(eye, cx, cy, cz, seconds, at.court)
    }

    /// The circle let go: its ruins dropped (the wreck stays: the band's). Answers how many meshes the app frees.
    pub fn down(&mut self) -> usize {
        let n = self.ruins.len();
        self.drop_ruins();
        self.halls.clear();
        n
    }

    /// The breach's end: the wreck let go too.
    pub fn release(&mut self) {
        self.drop_ruins();
        self.halls.clear();
        self.wreck.release();
    }

    /// The eye's hall's ruins tried on this frame's ray (the circle's pass is the host's). Answers how many pieces
    /// dither.
    pub fn occ_frame(&mut self, eye: Option<V3>, points: &[Option<V3>], dt: f64) -> usize {
        let x0 = self.eye_x0;
        self.ruins.iter_mut().filter(|r| r.part.x0 == x0).map(|r| r.occ.frame(eye, points, dt)).sum()
    }

    /// The eye's hall's ruins' dither draws, after the circle's: `(ruin index, plan)`.
    pub fn occ_draw(&mut self) -> Vec<(usize, DitherDraw)> {
        let x0 = self.eye_x0;
        let mut out = Vec::new();
        for (i, r) in self.ruins.iter_mut().enumerate() {
            if r.part.x0 != x0 {
                continue;
            }
            if let Some(d) = r.occ.draw() {
                out.push((i, d));
            }
        }
        out
    }

    /// The eye's hall's ruins' passes summed.
    pub fn occ_stats(&self) -> RuinOccStats {
        self.ruins.iter().filter(|r| r.part.x0 == self.eye_x0).fold(RuinOccStats::default(), |a, r| {
            let q = r.occ.stats();
            RuinOccStats {
                pieces: a.pieces + q.pieces,
                dithering: a.dithering + q.dithering,
                gl_draws: a.gl_draws + q.gl_draws,
            }
        })
    }

    pub fn stats(&self) -> GroundStats {
        let w = self.wreck.stats();
        GroundStats {
            ruins: self.ruins.len(),
            drawn: self.ruins.iter().filter(|r| !r.hidden()).count(),
            band: w.band,
            wreck: w.wings + usize::from(w.under),
            wreck_draws: w.draws,
            wreck_tris: w.tris,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::elite::ruin::spec::Spec;
    use dfo_scene::elite::ruin::{build_ruin_part, HallIn, Occluder};
    use dfo_scene::mesh::{ModelMesh, SubMeshDraw};
    use serde_json::json;

    /// A one-quad ruin at `x0` whose quad (an occluder) stands across the level at z 2 of the hall.
    fn part(h: f64, x0: f64) -> RuinPart {
        let (x, z) = (SD_REALM_ORIGIN[0] + x0, SD_REALM_ORIGIN[2] + 2.0);
        let positions = [[-1.0, 0.0], [1.0, 0.0], [1.0, 2.0], [-1.0, 2.0]]
            .iter()
            .flat_map(|[dx, y]| [(x + dx) as f32, *y as f32, z as f32])
            .collect();
        let model = ModelMesh {
            positions,
            indices: vec![0, 1, 2, 0, 2, 3],
            draws: vec![SubMeshDraw { archive: 38241, record: 60, start_index: 0, index_count: 6 }],
            ..Default::default()
        };
        let occluders = vec![Occluder { b: [x - 1.0, 0.0, z, x + 1.0, 2.0, z], r: vec![[0, 0, 2]] }];
        RuinPart { h, x0, model, occluders, sphere: [x, 1.0, z, 2.0] }
    }

    #[test]
    fn a_spec_reads_as_its_hall() {
        let a = HallLook::of_spec(&json!({ "x0": 500, "len": 120, "lord": { "kind": "x" } }));
        assert_eq!(a, HallLook { x0: 500.0, zc: 60.0, court: true });
        assert_eq!(HallLook::of_spec(&json!({ "x0": 0 })), HallLook { x0: 0.0, zc: 40.0, court: false });
    }

    #[test]
    fn the_eyes_hall_is_drawn_and_dithers() {
        let mut g = GroundLook::new(false);
        let halls = vec![HallLook { x0: 0.0, zc: 40.0, court: false }, HallLook { x0: 500.0, zc: 50.0, court: true }];
        g.stand(1.0, halls, vec![part(1.0, 0.0), part(2.0, 500.0)], None);
        assert_eq!(g.stats().ruins, 2);
        // the eye in the second hall: the first ruin hidden
        let o = SD_REALM_ORIGIN;
        let eye = [o[0] + 480.0, 1.0, o[2] - 3.0];
        assert!(!g.frame(Some(eye), 0.0));
        assert!(g.ruins[0].hidden() && !g.ruins[1].hidden());
        assert_eq!(g.stats().drawn, 1);
        // a body behind the quad: the second hall's ruin dithers, the first is not tried
        let body = [Some([o[0] + 500.0, 1.0, o[2] + 8.0])];
        let eye = [o[0] + 500.0, 1.2, o[2] - 3.0];
        assert_eq!(g.occ_frame(Some(eye), &body, 0.1), 1);
        let d = g.occ_draw();
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].0, 1);
        assert!(d[0].1.rest.is_empty() && !d[0].1.shadow);
        assert!(g.ruins[1].hidden(), "the pass draws it");
        assert_eq!(g.occ_stats(), RuinOccStats { pieces: 1, dithering: 1, gl_draws: 1 });
        // another hall: the dither let go
        g.frame(Some([o[0] + 2.0, 1.0, o[2]]), 0.0);
        assert_eq!(g.occ_stats().dithering, 0);
        assert!(!g.ruins[0].hidden() && g.ruins[1].hidden());
        assert_eq!(g.down(), 2);
        assert_eq!(g.stats().ruins, 0);
    }

    #[test]
    fn a_built_ruin_stands() {
        // a single disc hall, built here the way the app builds it
        let spec: Spec = serde_json::from_value(
            json!({ "h": 3, "x0": 1000, "seed": 7, "discs": [{ "x": 0, "z": 20, "r": 14, "y": 0 }] }),
        )
        .unwrap();
        let p = build_ruin_part(&HallIn { spec: &spec, niches: vec![], along: None, route_len: None }, false);
        let mut g = GroundLook::new(false);
        g.stand(1.0, vec![HallLook { x0: 1000.0, zc: 40.0, court: false }], vec![p], None);
        assert_eq!(g.ruins.len(), 1);
        assert_eq!(g.ruins[0].occ.stats().pieces, g.ruins[0].part.occluders.len());
    }
}
