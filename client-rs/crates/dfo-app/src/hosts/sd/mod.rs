//! The Abyss Dungeon's hosts in the Shattered Hour (src/scenes/superDungeon/*.js), beside the Hour's own host
//! (hosts/dungeon/hour_hosts.rs, which stands the orrery, the steps, the Remnant's waiting body, the hang and the
//! readers sdFx, sdRemnantVoice, sdAir, sdArenaRead's peril, sdArenaWatch's dimming and sdLanes). These turn that host's
//! readings and the fight's word into what the client shows: the bodies and their tells, gears, dials and hearts
//! ([`remnant`]), the blows heard and called ([`blows`]), the hall's hands and word ([`hall`]), the Steps' sounds and
//! cast-back ([`steps`]), the fight's turns ([`arena_read`]), the pillars' watch and the Reset's dimming
//! ([`arena_watch`]), the voice's and the air's cues ([`remnant_voice`], [`air`]), every line paced by the Hour's voice
//! ([`voice`]), the copy taken ([`copy`]) and the spoils' word ([`spoils`]).
//!
//! The client makes [`SdHosts`] and steps it after the dungeon's hosts (its cues and lines join theirs); its meshes join
//! the dungeon's one view list through [`take_views`], the dungeon host's one line. The fight decides nothing here.

pub mod air;
pub mod arena_read;
pub mod arena_watch;
pub mod blows;
// shortcut: the copy's doors wait for the online driver's step through the Rift (its owner digests and party); drop
// the allow when it calls them.
#[allow(dead_code)]
pub mod copy;
pub mod fx;
pub mod hall;
pub mod host;
pub mod lanes;
pub mod remnant;
pub mod remnant_voice;
pub mod spoils;
pub mod steps;
pub mod voice;

use std::cell::RefCell;

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_hosts::halls::remnant_rig::M4;
use dfo_hosts::sd::arena_watch::Mark;
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::{Gpu, Lighting, MeshData, MeshDraw, Renderer, TexKey};
use dfo_scene::build::EYE_HEIGHT;
use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::{realm_to_dungeon, SD_ARENA};
use dfo_worldrules::sd::hall::SD_REALM_ORIGIN;
use serde_json::Value;

use super::dungeon::hour::lamp_lights;
use super::dungeon::hour_hosts::Hour;
use super::exterior::{HostFrame, HostOut};

/// The Abyss hosts' mesh keys: their own range beside the Abyss end's and the Hour's.
const KEY_BASE: u64 = 0x5D3E_0003_0000;

thread_local! {
    /// The views the last draw made, waiting for the dungeon host's one view list.
    static VIEWS: RefCell<Vec<MeshView>> = const { RefCell::new(Vec::new()) };
}

/// More views for the dungeon host's list this frame (the ketch's deck joins the Abyss hosts' here).
pub fn push_views(views: Vec<MeshView>) {
    VIEWS.with(|v| v.borrow_mut().extend(views));
}

/// The views [`SdHosts::draw`] made this frame, taken once (the dungeon host's draw joins them to its own).
// shortcut: handed over through the render thread's own slot so the dungeon host needs one line; pass them in its
// draw's arguments when the hosts' view lists are joined in one place.
pub fn take_views() -> Vec<MeshView> {
    VIEWS.with(|v| std::mem::take(&mut *v.borrow_mut()))
}

/// The mesh keys handed out.
#[derive(Default)]
pub struct Keys {
    next: u64,
}

impl Keys {
    /// Put `m` on the renderer under a fresh key: the key and its draws.
    pub fn put(&mut self, gpu: &Gpu, r: &mut Renderer, m: ModelMesh) -> Result<(u64, Vec<MeshDraw>), String> {
        let draws: Vec<MeshDraw> = (m.draws.iter())
            .map(|d| MeshDraw {
                first_index: d.start_index,
                index_count: d.index_count,
                texture: TexKey::new(d.archive as u16, d.record as u16, 0),
            })
            .collect();
        let md = MeshData {
            positions: m.positions,
            normals: m.normals,
            uvs: m.uvs,
            indices: m.indices,
            draws: draws.clone(),
            model: dfo_render::IDENTITY,
        };
        let key = KEY_BASE + self.next;
        self.next += 1;
        r.put_mesh(gpu, key, &md)?;
        Ok((key, draws))
    }
}

/// A keyed mesh at `m` (the dungeon's frame), with its runs swapped where `ranges` says.
pub fn view(key: u64, m: &M4, ranges: Option<Vec<MeshDraw>>) -> MeshView {
    MeshView { mesh: ViewOf::Keyed(key), model: Some(m.map(|v| v as f32)), ranges, keep: 1.0 }
}

/// audio.play3d with the Hour's cues' options: a linear fall over `reach`, pitched.
pub fn play3d(clip: u32, at: [f64; 3], volume: f64, reach: f64, pitch: f64) -> Cue {
    let opts =
        Opts3d { max_distance: Some(reach), pitch: Some(pitch), distance_model: Some("linear"), ..Default::default() };
    Cue::Play3d { clip: Clip::Index(clip), pos: at, volume, opts }
}

/// A point of the arena's frame (x, z from its centre, y over the realm's floor) in the dungeon's.
pub fn arena_point(x: f64, y: f64, z: f64) -> [f64; 3] {
    realm_to_dungeon(SD_ARENA.x + x, y, SD_ARENA.z + z)
}

/// The Abyss hosts, kept while the Hour is shown.
#[derive(Default)]
pub struct SdHosts {
    pub remnant: remnant::RemnantHost,
    blows: blows::BlowsHost,
    hall: Option<hall::HallHost>,
    steps: steps::StepsHost,
    read: arena_read::ArenaRead,
    voice: voice::Voice,
    spoils: spoils::SpoilsHost,
    fx: fx::SparkFx,
    /// The hub's word on the Hollows, lane by lane (fed by the online driver's social link), and the lines it owes.
    pub hub: lanes::Lanes,
    /// The Hour-Hand's beams this frame, drawn as the kill pass's streaks ([`fx`]).
    pub beams: Vec<dfo_hosts::halls::remnant_rig::BeamDraw>,
    keys: Keys,
    /// The realm's latest word on the hall (the online driver's; offline none).
    pub hall_word: Option<Value>,
    /// Whether my spoils' receipt came, and whether the realm counted me in the fight (the online driver's).
    pub receipt: bool,
    pub counted: bool,
    /// The spoils' burst this frame, held for the online driver's roll and pool.
    pub spew: Option<spoils::Spew>,
    /// Whether my feet stand (the motor's; taken as standing until it says).
    pub grounded: bool,
    /// Held for passes and doors this client has not stood: the cast-back's landing (the motor's), the pillars' hands
    /// (the pillars' pass) and the marks under the bodies (the telegraph pass).
    pub cast_to: Option<[f64; 3]>,
    pub hands: [f64; 16],
    pub marks: Vec<Mark>,
    /// The ground view under my feet (the blow to come, the burning brass), held: no ground view is drawn yet.
    pub ground: Option<dfo_ui_world::gate::GroundView>,
    /// The Reset's dimming of the arena's lamps this frame (1 at rest).
    dim: f64,
    /// The fight's ms of the last frame, whether the Hour was shown, and whether the meshes need leaving.
    t: f64,
    on: bool,
    stood: bool,
}

impl SdHosts {
    pub fn new() -> Self {
        SdHosts { grounded: true, dim: 1.0, ..Default::default() }
    }

    /// One frame: `hour` the Hour's host while its place is shown (its fight and readings), `slot` the Hollow's.
    pub fn step(&mut self, hour: Option<&Hour>, slot: f64, f: &HostFrame, out: &mut HostOut) {
        out.says.extend(self.hub.frame(f.wall_ms));
        let Some(h) = hour else {
            if std::mem::take(&mut self.on) {
                out.cues.extend(air::stop());
                self.blows.leave();
                self.read.leave();
                self.voice.leave();
                self.fx.leave();
                self.spoils.leave();
                self.steps = steps::StepsHost::on_course(None);
                self.cast_to = None;
            }
            return;
        };
        self.on = true;
        let (t, s) = (f.wall_ms, &h.fight);
        self.t = t;
        let feet = [f.eye[0], f.eye[1] - EYE_HEIGHT, f.eye[2]];
        let covered = f.paused;
        self.remnant.frame(s, t, f.dt);
        let b = self.blows.frame(s, t);
        out.cues.extend(b.cues);
        for (line, key) in b.lines {
            self.voice.say(&line, voice::TURN, key, t, covered);
        }
        let hall = self.hall.get_or_insert_with(|| hall::HallHost::new(slot));
        let w = hall.frame(f.dt, t, self.hall_word.as_ref());
        out.cues.extend(w.cues);
        for line in w.lines {
            self.voice.say(&line, voice::NOTE, None, t, covered);
        }
        let st = self.steps.frame(t / 1000.0, feet, self.grounded);
        out.cues.extend(st.cues);
        if let Some(line) = st.line {
            self.voice.say(line, voice::NOTE, None, t, covered);
        }
        self.cast_to = st.cast_to;
        if let Some(line) = self.read.frame(s, t) {
            self.voice.say(&line, voice::TURN, None, t, covered);
        }
        self.spew = self.spoils.due(s, t, self.receipt, Some(feet));
        if let Some(line) = self.spoils.frame(s, t, self.receipt, self.counted) {
            self.voice.say(line, voice::NOTE, None, t, covered);
        }
        out.cues.extend(remnant_voice::cues_of(&h.heard));
        out.cues.extend(h.air_frame.as_ref().map(air::cues_of).unwrap_or_default());
        self.hands = arena_watch::hands_at(s, t);
        self.marks = arena_watch::marks_at(s, t);
        self.beams = dfo_hosts::halls::remnant_rig::sd_beam_draws(s, t);
        self.fx.frame(s, t, feet);
        let alive = f.view.hud.health.0 > 0.0;
        let at = alive.then(|| {
            let r = [feet[0] - SD_REALM_ORIGIN[0], feet[1] - SD_REALM_ORIGIN[1], feet[2] - SD_REALM_ORIGIN[2]];
            [r[0] - SD_ARENA.x, r[1], r[2] - SD_ARENA.z]
        });
        self.ground = arena_read::ground_view(s, t, at, f64::from(f.view.pose.yaw), &self.blows.pools);
        self.dim = h.dim;
        out.says.extend(self.voice.frame(t, covered));
    }

    /// The hearts' lights joined to the frame's, the Reset's dimming laid on the realm's lamps (the carried torch kept
    /// first, the rest the nearest to the eye).
    pub fn light(&self, lighting: &mut Lighting, carried: bool, eye: [f32; 3]) {
        if !self.on {
            return;
        }
        let lamps: Vec<[f64; 3]> = lamp_lights().iter().map(|l| l.pos).collect();
        arena_watch::dim_lamps(&mut lighting.points, &lamps, self.dim);
        let mut mine = self.remnant.lights().to_vec();
        mine.extend(self.hall.as_ref().and_then(hall::HallHost::light));
        if mine.is_empty() {
            return;
        }
        let keep = (carried as usize).min(lighting.points.len());
        let mut rest = lighting.points.split_off(keep);
        rest.extend(mine);
        let room = MAX_POINT_LIGHTS - keep;
        lighting.points.extend(dfo_render::lights::nearest_lights(&rest, eye, room, 0.0));
    }

    /// The blows' sparks and the Hour-Hand's beams this frame, as the kill pass's added instances (none out of the Hour).
    pub fn sparks(&mut self) -> Vec<f32> {
        if !self.on {
            return Vec::new();
        }
        let mut out = self.fx.instances(&self.beams);
        if let Some(h) = &self.hall {
            fx::halo_instances(&h.halos(), &mut out);
        }
        out
    }

    /// The meshes put once, then this frame's views, left for the dungeon host's view list; the Hour left, they go.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        r: &mut Renderer,
        fight: Option<&dfo_events::super_dungeon::fight::SdFightState>,
    ) -> Result<(), String> {
        let Some(s) = fight.filter(|_| self.on) else {
            if std::mem::take(&mut self.stood) {
                self.remnant.leave(r);
                if let Some(h) = &mut self.hall {
                    h.leave(r);
                }
                self.hall = None;
                self.keys = Keys::default();
            }
            return Ok(());
        };
        self.stood = true;
        let mut views = self.remnant.views(gpu, r, &mut self.keys, s, self.t)?;
        if let Some(h) = &mut self.hall {
            views.extend(h.views(gpu, r, &mut self.keys)?);
        }
        push_views(views);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn frame<'a>(view: &'a dfo_intent::WorldView, store: &'a Store, ms: f64) -> HostFrame<'a> {
        HostFrame {
            dt: 0.05,
            wall_ms: ms,
            view,
            eye: realm_to_dungeon(0.0, EYE_HEIGHT, 1.0),
            fwd: [0.0, 0.0, 1.0],
            outside: false,
            loaded: None,
            sea: None,
            enhanced: false,
            own_sounds: false,
            paused: false,
            fog: [0.0; 3],
            store,
        }
    }

    #[test]
    fn the_hour_plays_its_air_and_stops_it_when_left() {
        let (view, store) = (dfo_intent::WorldView::default(), Store::default());
        let mut sd = SdHosts::new();
        let mut hour = Hour::new(1);
        let f = frame(&view, &store, 1.0e6);
        hour.frame(f.wall_ms, [f.eye[0], f.eye[1] - EYE_HEIGHT, f.eye[2]], 0.0);
        let mut out = HostOut::default();
        sd.step(Some(&hour), 1.0, &f, &mut out);
        assert!(out.cues.iter().any(|c| matches!(c, Cue::SetBed { name: dfo_audio::sd_air::VOID_LOOP, .. })));
        assert!(out.says.is_empty(), "nothing said before the fight");
        let mut out = HostOut::default();
        sd.step(None, 1.0, &f, &mut out);
        assert_eq!(out.cues.last(), Some(&Cue::FadeFar(dfo_audio::sd_air::SD_AIR_FAR)));
        let mut out = HostOut::default();
        sd.step(None, 1.0, &f, &mut out);
        assert!(out.cues.is_empty(), "stopped once");
    }

    #[test]
    fn the_waiting_remnant_lights_its_heart() {
        let (view, store) = (dfo_intent::WorldView::default(), Store::default());
        let mut sd = SdHosts::new();
        let hour = Hour::new(1);
        sd.step(Some(&hour), 1.0, &frame(&view, &store, 0.0), &mut HostOut::default());
        assert_eq!(take_views().len(), 0, "nothing drawn before a draw");
        let mut l = Lighting::default();
        sd.light(&mut l, false, [0.0; 3]);
        assert!(l.points.is_empty(), "its heart lights once its body is drawn");
    }
}
