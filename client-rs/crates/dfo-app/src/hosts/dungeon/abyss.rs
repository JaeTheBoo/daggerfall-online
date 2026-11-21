//! An Abyss Dungeon's end in the dungeon frame (src/scenes/dungeonContext.js standSdEnd, sdEndFrame, sdRiftStep, with
//! src/scenes/superDungeon/sdHost.js's collapse and fade readouts): the Rift and the Return stood once the player stands
//! in the Hollow, the Return taken out once its boss falls (asked once a second), the step into either answered by the
//! hub's word, and the readouts said as the Hollow nears its end. dfo-hosts' `SdEnd` turns the parts; this puts them on
//! the renderer as keyed meshes and their lights in the frame's.
//!
//! The record is the hub's word on this Hollow (dfo-worldrules `SdRecord`). Whether the Rift takes a player is
//! `sd_rift_word`'s; nothing here decides it.

use dfo_hosts::halls::sd_end::{EndOptions, EndSound, SdEnd, Step};
use dfo_hosts::halls::sd_host::{sd_collapse_due, sd_collapse_line, sd_fade_due, sd_fade_readout};
use dfo_hosts::halls::sd_voice::{SdVoice, READOUT, TURN};
use dfo_hosts::sd::through::{EndWord, SdThrough, ThroughStep, SD_THROUGH_KEY, TEXT_OPENS, TEXT_TITLE, TEXT_TO};
use dfo_motor::collider::Collider;
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, MeshData, MeshDraw, PointLight, Renderer, TexKey};
use dfo_scene::dungeon_dress::DressBlock;
use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::dungeon::{rift_look, sd_end_marks, sd_return_place, sd_rift_place, RiftLook, SdProbe, SdRec};
use dfo_scene::sd::hall_art::{hall_glow_art, SD_GLOW_COLORS, SD_HALL_GLOW_RECORD};
use dfo_scene::sd::realm_art::realm_art;
use dfo_scene::sd::rift::{
    build_hour_ring, build_return_hand, build_return_model, build_return_parts, build_return_plate, build_rift_gear,
    build_rift_shard, build_rift_static, build_rift_studs, iris_model, iris_positions, SD_RIFT_STUDS,
};
use dfo_scene::sd::rift_art::{sd_rift_art, SD_RIFT_PLATE_RECORD, SD_RIFT_RECORD};
use dfo_scene::sd::{SD_REALM_ARCHIVE, SD_REALM_BRASS_RECORD, SD_REALM_COBBLE_RECORD, SD_REALM_EDGE_RECORD};
use dfo_worldrules::dungeon_end::dungeon_end_of;
use dfo_worldrules::sd::dungeon::{
    sd_phase, sd_return_stands, sd_rift_word, sd_through_stands, SdRecord, SD_COLLAPSE_MS,
};

type V3 = [f64; 3];

/// The movers' keys of the end's meshes and the Way Through's (the boats start at 0xB0A7_0000_0000, the towers at
/// 0x1164_7000_0000).
const KEY_BASE: u64 = 0x5D3E_0000_0000;
const THROUGH_KEY_BASE: u64 = 0x5D3E_0001_0000;
/// The Return's check on its boss: once a second (dungeonContext.js `_sdEndCheckAt`).
const RETURN_CHECK_MS: f64 = 1000.0;

/// The hub's word on the Hollow this dungeon is: its record, the slot this dungeon stands, whether this player went
/// through its Rift before and whether they died in its Hour.
#[derive(Clone, Debug, PartialEq)]
pub struct AbyssWord {
    pub rec: Option<SdRecord>,
    pub slot: f64,
    pub entered: bool,
    pub fallen: bool,
}

/// What the end asks of the client this frame beyond its lines: the step through (the realm's door) or back to the
/// way in (the dungeon's own teleport door).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbyssAsk {
    Enter,
    Return,
}

/// The collider's answers as the end's laws ask them (sdEnd.js sdProbeOf).
fn ray_of(c: &Collider) -> impl Fn(V3, V3, f64) -> Option<f64> + '_ {
    move |o, d, max| Some(c.raycast(o, d, max, false)).filter(|d| d.is_finite())
}
fn floor_of(c: &Collider) -> impl Fn(V3) -> Option<f64> + '_ {
    move |at| {
        let d = c.raycast([at[0], at[1] + 1.0, at[2]], [0.0, -1.0, 0.0], 3.0, false);
        d.is_finite().then(|| at[1] + 1.0 - d)
    }
}
/// src/player/enterExit.js floorLanding.
// shortcut: one ray down from the point (10 m), where floorLanding casts a ring of rays and lifts the start; port
// floorLanding when a seam under a marker misses.
fn landing(c: &Collider, p: V3) -> V3 {
    let d = c.raycast(p, [0.0, -1.0, 0.0], 10.0, false);
    if d.is_finite() {
        [p[0], p[1] - d, p[2]]
    } else {
        p
    }
}

/// A mesh the end stands: its key and its own draws (a tone swaps their pictures).
struct Part {
    key: u64,
    draws: Vec<MeshDraw>,
}

pub(super) fn mesh_of(m: ModelMesh) -> MeshData {
    let draws = (m.draws.iter())
        .map(|d| MeshDraw {
            first_index: d.start_index,
            index_count: d.index_count,
            texture: TexKey::new(d.archive as u16, d.record as u16, 0),
        })
        .collect();
    MeshData {
        positions: m.positions,
        normals: m.normals,
        uvs: m.uvs,
        indices: m.indices,
        draws,
        model: dfo_render::IDENTITY,
    }
}

fn f32m(m: &[f64; 16]) -> dfo_render::camera::Mat4 {
    m.map(|v| v as f32)
}

/// The Rift's and the Return's meshes on the renderer.
#[derive(Default)]
struct Drawn {
    art: bool,
    up: bool,
    statics: Option<Part>,
    gear: Option<Part>,
    ring: Option<Part>,
    iris: Option<Part>,
    shards: Vec<Part>,
    studs: Option<Part>,
    arch: Option<Part>,
    hand: Option<Part>,
    plate: Option<Part>,
    parts: Vec<Part>,
    next: u64,
    base: u64,
}

impl Drawn {
    fn put(&mut self, gpu: &Gpu, r: &mut Renderer, m: ModelMesh) -> Result<Part, String> {
        let md = mesh_of(m);
        let key = self.base + self.next;
        self.next += 1;
        r.put_mesh(gpu, key, &md)?;
        Ok(Part { key, draws: md.draws })
    }
    /// sdEnd.js ensureSdEndArt: the atlas and the realm's records it wears, each with its own light.
    fn art(&mut self, gpu: &Gpu, r: &mut Renderer) {
        if std::mem::replace(&mut self.art, true) {
            return;
        }
        let realm = realm_art();
        let worn = |rec: u32| realm.iter().find(|(n, _)| *n == rec).map(|(n, a)| (*n, a.clone()));
        let mut all = sd_rift_art();
        all.extend([SD_REALM_BRASS_RECORD, SD_REALM_COBBLE_RECORD, SD_REALM_EDGE_RECORD].into_iter().filter_map(worn));
        all.push((SD_HALL_GLOW_RECORD.fray, hall_glow_art(SD_GLOW_COLORS.fray)));
        for (rec, a) in all {
            let key = TexKey::new(SD_REALM_ARCHIVE as u16, rec as u16, 0);
            let (w, h) = (a.albedo.width as u32, a.albedo.height as u32);
            r.add_texture(gpu, key, w, h, &a.albedo.colors, Some(&a.emission.colors));
        }
    }
    fn drop_all(&mut self, r: &mut Renderer) {
        let parts = [&mut self.statics, &mut self.gear, &mut self.ring, &mut self.iris, &mut self.studs];
        for p in parts.into_iter().chain([&mut self.arch, &mut self.hand, &mut self.plate]).filter_map(Option::take) {
            r.drop_mesh(p.key);
        }
        for p in self.shards.drain(..).chain(self.parts.drain(..)) {
            r.drop_mesh(p.key);
        }
        self.up = false;
    }

    /// Put an end on the renderer: its meshes made once it stands, the studs rebuilt as their count changes, the
    /// iris's vertices moved as it eases; answers this frame's views.
    fn views(&mut self, end: &SdEnd, look: &RiftLook, gpu: &Gpu, r: &mut Renderer) -> Result<Vec<MeshView>, String> {
        let d = self;
        let Some(rift) = &end.rift else {
            if d.up {
                d.drop_all(r);
            }
            return Ok(Vec::new());
        };
        if !d.up {
            d.art(gpu, r);
            d.up = true;
            let s = rift.size;
            d.statics = Some(d.put(gpu, r, build_rift_static(s, None))?);
            d.gear = Some(d.put(gpu, r, build_rift_gear(s))?);
            d.ring = Some(d.put(gpu, r, build_hour_ring(s))?);
            d.iris = Some(d.put(gpu, r, iris_model(s, rift.aperture))?);
            for k in 0..3 {
                let p = d.put(gpu, r, build_rift_shard(s, k))?;
                d.shards.push(p);
            }
            if end.ret.is_some() {
                let (w, h) = dfo_scene::sd::dungeon::SD_RETURN_SIZE;
                d.arch = Some(d.put(gpu, r, build_return_model(w, h))?);
                d.hand = Some(d.put(gpu, r, build_return_hand())?);
                d.plate = Some(d.put(gpu, r, build_return_plate())?);
                for m in build_return_parts(w, h) {
                    let p = d.put(gpu, r, m)?;
                    d.parts.push(p);
                }
            }
        }
        if rift.studs_changed || d.studs.is_none() {
            if let Some(p) = d.studs.take() {
                r.drop_mesh(p.key);
            }
            let (lit, ember) = (look.studs as usize, look.ember as usize);
            let lit = lit.min(SD_RIFT_STUDS);
            d.studs = Some(d.put(gpu, r, build_rift_studs(rift.size, lit, ember.min(SD_RIFT_STUDS - lit)))?);
        }
        if rift.iris_moved {
            if let Some(p) = &d.iris {
                let (pos, nrm) = iris_positions(rift.size, rift.aperture);
                r.move_vertices(gpu, p.key, &pos, &nrm)?;
            }
        }
        // the hall's tone: cold records when closed, cracked red when refused for good
        let lit = SD_RIFT_RECORD.lit;
        let tone = match rift.tone {
            "cold" => Some((lit, SD_RIFT_RECORD.cold)),
            "red" => Some((lit, SD_RIFT_RECORD.red)),
            _ => None,
        };
        let mut out = Vec::new();
        let toned = [(&d.statics, &rift.base), (&d.gear, &rift.gear), (&d.ring, &rift.ring), (&d.iris, &rift.centre)];
        for (p, m) in toned {
            out.extend(p.as_ref().map(|p| view(p, m, tone)));
        }
        out.extend(d.shards.iter().zip(&rift.shards).map(|(p, m)| view(p, m, tone)));
        out.extend(d.studs.as_ref().map(|p| view(p, &rift.ring, None)));
        match &end.ret {
            Some(ret) => {
                let whole = !ret.parts_shown;
                if whole {
                    out.extend(d.arch.as_ref().map(|p| view(p, &ret.base, None)));
                    let plate = ret.plate_lit.then_some((lit, SD_RIFT_PLATE_RECORD));
                    out.extend(d.plate.as_ref().map(|p| view(p, &ret.base, plate)));
                }
                if ret.hand_shown {
                    out.extend(d.hand.as_ref().map(|p| view(p, &ret.hand, None)));
                }
                if let (Some(ms), false) = (&ret.parts, whole) {
                    out.extend(d.parts.iter().zip(ms).map(|(p, m)| view(p, m, None)));
                }
            }
            None => {
                for p in [d.arch.take(), d.hand.take(), d.plate.take()].into_iter().flatten() {
                    r.drop_mesh(p.key);
                }
                for p in d.parts.drain(..) {
                    r.drop_mesh(p.key);
                }
            }
        }
        Ok(out)
    }
}

/// A view of `p` at `m`, its lit atlas worn as `swap` says (the tone's record, the plate's).
fn view(p: &Part, m: &[f64; 16], swap: Option<(u32, u32)>) -> MeshView {
    let ranges = swap.map(|(from, to)| {
        (p.draws.iter())
            .map(|d| {
                let mut d = *d;
                if d.texture.archive as u32 == SD_REALM_ARCHIVE && d.texture.record as u32 == from {
                    d.texture.record = to as u16;
                }
                d
            })
            .collect()
    });
    MeshView { mesh: ViewOf::Keyed(p.key), model: Some(f32m(m)), ranges, keep: 1.0 }
}

/// The end of one Abyss Dungeon.
pub struct Abyss {
    pub word: AbyssWord,
    end: SdEnd,
    collider: Collider,
    blocks: Vec<DressBlock>,
    from: Option<V3>,
    asked: bool,
    check_at: f64,
    /// The collapse's and the fade's last readouts said: (slot, mark).
    warned: Option<(f64, f64)>,
    fade_warned: Option<(f64, f64)>,
    drawn: Drawn,
    through: SdThrough,
    through_end: SdEnd,
    through_drawn: Drawn,
    voice: SdVoice,
}

impl Abyss {
    /// The end of the dungeon whose blocks (`blocks`, the end's marker candidates) and collider are these, `from` where
    /// the player came in.
    pub fn new(word: AbyssWord, collider: Collider, blocks: Vec<DressBlock>, from: Option<V3>) -> Abyss {
        Abyss {
            word,
            end: SdEnd::new(EndOptions::default()),
            collider,
            blocks,
            from,
            asked: false,
            check_at: 0.0,
            warned: None,
            fade_warned: None,
            drawn: Drawn { base: KEY_BASE, ..Default::default() },
            through: SdThrough::new(),
            through_end: SdEnd::new(EndOptions {
                rift_key: SD_THROUGH_KEY.into(),
                rift_title: TEXT_TITLE.into(),
                rift_to: TEXT_TO.into(),
                walk_in: false,
                rift_yields: true,
                ..EndOptions::default()
            }),
            through_drawn: Drawn { base: THROUGH_KEY_BASE, ..Default::default() },
            voice: SdVoice::default(),
        }
    }

    /// The Rift's look now, by the hub's record.
    pub fn look(&self, now: f64) -> RiftLook {
        let rec = self.word.rec.as_ref().map(|r| SdRec {
            s: r.s as u32,
            ph: r.ph.clone(),
            until: r.until,
            fell_at: r.fell_at,
        });
        rift_look(rec.as_ref(), self.word.slot as u32, now, self.word.entered, self.word.fallen)
    }

    /// standSdEnd: the end's foot under its marker, the Rift where its hall is widest about it, the Return beside it.
    // shortcut: the end's candidates are the blocks' start markers alone (sdEndMarks' last arm): dfo-scene's RdbLayout
    // keeps no enemy markers (archive 199's foes); read them when it does, and the Rift stands where the JS stands it.
    fn stand(&mut self, t: f64) -> Option<V3> {
        let c = &self.collider;
        let floor = |m: V3| landing(c, [m[0], m[1] + 0.2, m[2]])[1];
        let marks = sd_end_marks(&[], &self.blocks, Some(&floor));
        let xz: Vec<(f64, f64)> = marks.iter().map(|m| (m[0], m[2])).collect();
        let end = marks[dungeon_end_of(self.from.map(|f| (f[0], f[2])), &xz)?];
        let (ray, fl) = (ray_of(c), floor_of(c));
        let probe = SdProbe { floor: &fl, ray: &ray, water: None };
        let rift = sd_rift_place(landing(c, [end[0], end[1] + 0.2, end[2]]), &probe);
        let ret = sd_return_place(&rift, &probe);
        self.end.stand(t, rift.at, rift.size, Some(rift.face), Some(ret), &ray, false);
        Some(rift.at)
    }

    /// One frame at `now` (ms) with the feet and the eye: the lines owed and what the client is asked.
    pub fn frame(&mut self, now: f64, feet: Option<V3>, yaw: f64, eye: Option<V3>) -> (Vec<String>, Option<AbyssAsk>) {
        let mut lines: Vec<(String, usize)> = Vec::new();
        if feet.is_some() && !std::mem::replace(&mut self.asked, true) {
            self.stand(now);
        }
        let phase = sd_phase(self.word.rec.as_ref(), now).to_owned();
        if self.end.ret.is_some() && now >= self.check_at {
            self.check_at = now + RETURN_CHECK_MS;
            if !sd_return_stands(self.word.rec.as_ref(), self.word.slot, now) {
                self.end.return_out();
            }
        }
        let look = self.look(now);
        let w = &self.word;
        let rec = w.rec.as_ref();
        let word = EndWord {
            through: sd_through_stands(rec, w.slot, now),
            word: sd_rift_word(rec, w.slot, now, w.entered, w.fallen).is_some(),
            returns: sd_return_stands(rec, w.slot, now),
        };
        let (step, through) = {
            let (c, end) = (&self.collider, &mut self.end);
            let (ray, fl) = (ray_of(c), floor_of(c));
            let step = end.frame(now, None, &look, feet, eye, &ray);
            // SD-THROUGH: the Way Through beside me once the Rift has been stepped through (sdThrough.js frame)
            let probe = SdProbe { floor: &fl, ray: &ray, water: None };
            match self.through.frame(now, feet, yaw, Some(word), end.rift.as_ref().map(|r| r.at), Some(&probe)) {
                Some(ThroughStep::Stand(ring)) => {
                    if self.through_end.stand(now, ring.at, ring.size, Some(ring.face), None, &ray, false) {
                        lines.push((TEXT_OPENS.to_owned(), TURN));
                    }
                }
                Some(ThroughStep::Clear) => self.through_end.clear(),
                None => {}
            }
            (step, self.through_end.frame(now, None, &look, feet, eye, &ray))
        };
        // the Way Through is the Rift's own step (walked into never: pressed alone)
        let step = step.or(through.filter(|s| *s == Step::Rift));
        let mut ask = None;
        match step {
            Some(Step::Rift) => {
                let r = self.word.rec.as_ref();
                match sd_rift_word(r, self.word.slot, now, self.word.entered, self.word.fallen) {
                    None => ask = Some(AbyssAsk::Enter),
                    Some(no) => lines.push((no.to_owned(), TURN)),
                }
                self.end.answer_rift(Some(true), &look, now);
            }
            Some(Step::Return) => ask = Some(AbyssAsk::Return),
            None => {}
        }
        for s in self.end.take_sounds() {
            // shortcut: dfo-audio builds no Rift bell yet (src/scenes/superDungeon/sdEnd.js startRiftBell over
            // arenaSound.js's voices): the bell is answered as not sounding, and the ring ratchets on the clock.
            if let EndSound::StartBell(_) = s {
                self.end.bell_started(false, now);
            }
        }
        for s in self.through_end.take_sounds() {
            if let EndSound::StartBell(_) = s {
                self.through_end.bell_started(false, now);
            }
        }
        // sdHost.js: the collapse's readouts, then the fade's, to whoever stands in it.
        if let (Some(rec), true) = (self.word.rec.as_ref(), self.asked && rec_is(&self.word)) {
            if phase == "fell" {
                if let Some(fell) = rec.fell_at {
                    let left = fell + SD_COLLAPSE_MS - now;
                    let said = self.warned.filter(|w| w.0 == rec.s).map_or(f64::INFINITY, |w| w.1);
                    if let Some(due) = sd_collapse_due(left, said) {
                        let first = self.warned.is_none_or(|w| w.0 != rec.s);
                        self.warned = Some((rec.s, due));
                        lines.push((sd_collapse_line(left, false, first), READOUT));
                    }
                }
            } else if (phase == "risen" || phase == "found") && rec.until.is_finite() {
                let left = rec.until - now;
                let said = self.fade_warned.filter(|w| w.0 == rec.s).map_or(f64::INFINITY, |w| w.1);
                if let Some(due) = sd_fade_due(left, said) {
                    self.fade_warned = Some((rec.s, due));
                    lines.push((sd_fade_readout(left, false), READOUT));
                }
            }
        }
        // world.js sdSay: every line through the Hour's voice, paced by its rank (the readouts wait for the turns)
        for (text, rank) in lines {
            self.voice.say(&text, rank, None, now, false);
        }
        self.voice.frame(now, false);
        (self.voice.take_shown().into_iter().map(|s| s.text).collect(), ask)
    }

    /// The end's lights this frame (sdEnd.js `lights`, the mode machine's list).
    pub fn lights(&self, now: f64) -> Vec<PointLight> {
        let look = self.look(now);
        (self.end.lights(&look, now).into_iter().chain(self.through_end.lights(&look, now)))
            .map(|g| PointLight { pos: g.at.map(|v| v as f32), range: g.size as f32, color: g.color.map(|v| v as f32) })
            .collect()
    }

    /// Put the end and the Way Through on the renderer; answers this frame's views.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer, now: f64) -> Result<Vec<MeshView>, String> {
        let look = self.look(now);
        let mut out = self.drawn.views(&self.end, &look, gpu, r)?;
        out.extend(self.through_drawn.views(&self.through_end, &look, gpu, r)?);
        Ok(out)
    }

    /// Where the Rift stands (its foot), once it is stood.
    #[cfg(test)]
    pub fn rift_at(&self) -> Option<V3> {
        self.end.rift.as_ref().map(|r| r.at)
    }

    /// Gone with the dungeon: the end's meshes off the renderer.
    pub fn leave(&mut self, r: &mut Renderer) {
        self.end.clear();
        self.through_end.clear();
        self.voice.leave();
        self.drawn.drop_all(r);
        self.through_drawn.drop_all(r);
    }
}

/// Whether the record is this dungeon's own Hollow (the readouts are said only in it).
fn rec_is(w: &AbyssWord) -> bool {
    w.rec.as_ref().is_some_and(|r| r.s == w.slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat floor 40 m square at y 0 with walls 6 m high round it.
    fn hall() -> Collider {
        let mut c = Collider::new();
        let p = [-20.0, 0.0, -20.0, 20.0, 0.0, -20.0, 20.0, 0.0, 20.0, -20.0, 0.0, 20.0];
        let id: [f64; 16] = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
        c.add_mesh("floor", &p, &[0, 1, 2, 0, 2, 3], &id, None);
        for (k, (a, b)) in [
            ((-20.0, -20.0), (20.0, -20.0)),
            ((20.0, -20.0), (20.0, 20.0)),
            ((20.0, 20.0), (-20.0, 20.0)),
            ((-20.0, 20.0), (-20.0, -20.0)),
        ]
        .iter()
        .enumerate()
        {
            let w = [a.0, 0.0, a.1, b.0, 0.0, b.1, b.0, 6.0, b.1, a.0, 6.0, a.1];
            c.add_mesh(&format!("wall{k}"), &w, &[0, 1, 2, 0, 2, 3], &id, None);
        }
        c
    }
    fn block(start: V3) -> DressBlock {
        DressBlock {
            name: "W0000001.RDB".into(),
            layout: Some(dfo_scene::dungeon_dress::DressLayout { start_markers: vec![start], ..Default::default() }),
            ..Default::default()
        }
    }
    fn word(ph: &str, until: f64, fell_at: Option<f64>) -> AbyssWord {
        let rec = SdRecord { s: 3.0, ph: ph.into(), until, fell_at, in_at: None };
        AbyssWord { rec: Some(rec), slot: 3.0, entered: false, fallen: false }
    }

    #[test]
    fn the_end_stands_at_the_farthest_marker_and_says_its_fade() {
        let blocks = vec![block([0.0, 0.5, -15.0]), block([0.0, 0.5, 12.0])];
        let mut a = Abyss::new(word("found", 250_000.0, None), hall(), blocks, Some([0.0, 0.0, -15.0]));
        let (lines, ask) = a.frame(0.0, Some([0.0, 0.0, -15.0]), 0.0, Some([0.0, 1.6, -15.0]));
        let at = a.rift_at().expect("stood the first frame I stand here");
        assert!(at[2] > 5.0 && at[1].abs() < 1e-6, "on the floor at the far end: {at:?}");
        assert_eq!(ask, None);
        assert_eq!(lines, vec!["The Abyss Dungeon fades in 4:10.".to_string()]);
        // said once per mark
        assert!(a.frame(16.0, Some([0.0, 0.0, -15.0]), 0.0, None).0.is_empty());
        assert!(!a.lights(16.0).is_empty(), "an open Rift lights the hall");
    }

    #[test]
    fn a_step_into_a_closed_rift_is_refused_and_the_collapse_counts_down() {
        let blocks = vec![block([0.0, 0.5, 12.0])];
        let mut a = Abyss::new(word("risen", 9e9, None), hall(), blocks, None);
        a.frame(0.0, Some([0.0, 0.0, -15.0]), 0.0, None);
        let at = a.rift_at().unwrap();
        a.frame(100.0, Some([at[0], at[1], at[2] - 1.4]), 0.0, None);
        let (lines, ask) = a.frame(200.0, Some(at), 0.0, None);
        assert_eq!((lines, ask), (vec!["The Rift will not take you yet.".to_string()], None));
        // its boss falls: the collapse's first readout, the Return taken out
        a.word = word("found", 9e9, Some(1000.0));
        // the Hour's voice holds the readout while the refusal stands its 2 s
        assert!(a.frame(2000.0, None, 0.0, None).0.is_empty());
        let (lines, _) = a.frame(2300.0, None, 0.0, None);
        assert_eq!(lines, vec!["The Hour is broken. The Abyss Dungeon collapses in 2:59.".to_string()]);
        assert!(a.end.ret.is_none());
    }
}
