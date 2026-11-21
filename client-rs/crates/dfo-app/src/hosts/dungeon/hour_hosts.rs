//! The Shattered Hour's hosts on its place (the realm's arm of dungeonContext.js): sdHall's orrery, sdSteps' steps,
//! sdRemnant and its rig, sdHang's chains, Works and far islands, and the readers that draw nothing yet (sdFx,
//! sdRemnantVoice, sdAir, sdArenaRead, sdArenaWatch, sdLanes). Each frame runs in the JS's order: the hall, the
//! Steps, the Remnant, the hang. Every one shows the fight's word; none decides it.

use dfo_audio::sd_air::{AirFrame, SdAir};
use dfo_events::super_dungeon::fight::{sd_body_at, sd_fight_empty, SdFightState};
use dfo_hosts::halls::remnant_rig::{arena_base, remnant_rig, rig_matrices};
use dfo_hosts::halls::remnant_voice::{Play, RemnantVoice};
use dfo_hosts::halls::sd_arena_read::{sd_peril_at, Peril};
use dfo_hosts::halls::sd_fx::{FxLight, SdFx};
use dfo_hosts::sd::arena_watch::{arena_at, sd_lamp_dim_at, DimView};
use dfo_hosts::sd::hang::hang_frame;
use dfo_hosts::sd::lanes::sd_focus;
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, Renderer};
use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::island::{build_chain_model, build_far_islands_model, sd_hang_islands, Axle};
use dfo_scene::sd::orrery::{
    build_orbit_ring, build_orrery_hub, hub_matrix, ring_hang, ring_matrix, ring_pose, ring_ticks, rings, Hang,
};
use dfo_scene::sd::remnant::{build_remnant_parts, remnant_scale};
use dfo_scene::sd::remnant_art::Metal;
use dfo_scene::sd::steps::build_step_model;
use dfo_scene::sd::steps_law::{sd_course, Course, Kind, Step, SD_BEAT_CYCLE, SD_BEAT_SOLID};
use dfo_scene::sd::works::{build_works_gear, sd_works, TrainGear};
use dfo_scene::sd::{realm_to_dungeon, SD_STONE_COUNT};

use super::abyss::mesh_of;

/// The Hour's mesh keys: their own range beside the Abyss end's.
const KEY_BASE: u64 = 0x5D3E_0002_0000;
const KINDS: [Kind; 4] = [Kind::Drift, Kind::Beat, Kind::Riser, Kind::Crumble];

/// src/net/eliteGates/egSpanLaw.js stepAt: a step's top-centre at `t` (the realm's seconds), the Drift swung across x.
fn step_at(s: &Step, t: f64) -> [f64; 3] {
    let dx = if s.kind == Kind::Drift { s.amp * (std::f64::consts::TAU * t / s.period + s.phase).sin() } else { 0.0 };
    [s.x + dx, s.y, s.z]
}

/// egSpanLaw.js beatStands: a Beat step stands SD_BEAT_SOLID of every SD_BEAT_CYCLE from its own half beat.
fn beat_stands(s: &Step, t: f64) -> bool {
    s.kind != Kind::Beat || (t - s.beat).rem_euclid(SD_BEAT_CYCLE) < SD_BEAT_SOLID
}

fn translate(p: [f64; 3]) -> [f32; 16] {
    let mut m = [0.0; 16];
    (m[0], m[5], m[10], m[15]) = (1.0, 1.0, 1.0, 1.0);
    (m[12], m[13], m[14]) = (p[0] as f32, p[1] as f32, p[2] as f32);
    m
}

/// What the hosts last put on the renderer.
#[derive(Default)]
struct Drawn {
    next: u64,
    rings: Vec<u64>,
    hub: Option<u64>,
    steps: Vec<u64>,
    remnant: Vec<u64>,
    chains: Vec<(u64, Axle)>,
    works: Vec<(u64, TrainGear)>,
    far: Option<u64>,
}

impl Drawn {
    fn put(&mut self, gpu: &Gpu, r: &mut Renderer, m: ModelMesh) -> Result<u64, String> {
        let key = KEY_BASE + self.next;
        self.next += 1;
        r.put_mesh(gpu, key, &mesh_of(m))?;
        Ok(key)
    }
    fn up(gpu: &Gpu, r: &mut Renderer) -> Result<Self, String> {
        let mut d = Drawn::default();
        for k in 0..SD_STONE_COUNT {
            let key = d.put(gpu, r, build_orbit_ring(k, rings::SEGS))?;
            d.rings.push(key);
        }
        d.hub = Some(d.put(gpu, r, build_orrery_hub())?);
        for kind in KINDS {
            let key = d.put(gpu, r, build_step_model(kind))?;
            d.steps.push(key);
        }
        for part in build_remnant_parts(Metal::Brass, None) {
            let key = d.put(gpu, r, part)?;
            d.remnant.push(key);
        }
        for isl in sd_hang_islands() {
            let (m, axle) = build_chain_model(&isl, false);
            let key = d.put(gpu, r, m)?;
            d.chains.push((key, axle));
        }
        for g in sd_works() {
            let key = d.put(gpu, r, build_works_gear(&g))?;
            d.works.push((key, g));
        }
        d.far = Some(d.put(gpu, r, build_far_islands_model())?);
        Ok(d)
    }
    fn drop_all(&mut self, r: &mut Renderer) {
        let keys = self.rings.iter().chain(&self.steps).chain(&self.remnant).copied();
        let keys = keys.chain(self.hub).chain(self.far).chain(self.chains.iter().map(|c| c.0));
        for k in keys.chain(self.works.iter().map(|w| w.0)).collect::<Vec<_>>() {
            r.drop_mesh(k);
        }
        *self = Drawn::default();
    }
}

/// The Hour's hosts, made when its place is shown.
pub struct Hour {
    /// The fight's word (the relay's; offline the still Remnant before its fight).
    pub fight: SdFightState,
    course: Course,
    hang: Vec<Hang>,
    fx: SdFx,
    voice: RemnantVoice,
    air: SdAir,
    /// What the readers held this frame, waiting on a seam: the voice's and the air's sounds (no 3D cue in HostOut),
    /// the peril under the crosshair (no HUD line for it), the arena lamps' share, and the focus of the lanes.
    pub heard: Vec<Play>,
    pub air_frame: Option<AirFrame>,
    pub peril: Option<Peril>,
    pub dim: f64,
    pub focus: u32,
    /// The realm's seconds and the fight's ms of the last frame.
    t: f64,
    ms: f64,
    drawn: Option<Drawn>,
    /// The Hollow's slot this Hour is (the place's `sdRealm`, worldModes.js sdRealmSlot). // pkg-worldhosts-passes
    pub slot: u32,
}

impl Hour {
    /// `slot` the Hollow's (the orrery's hang is drawn from it).
    pub fn new(slot: u32) -> Self {
        Hour {
            fight: sd_fight_empty(),
            course: sd_course(),
            hang: ring_hang(slot),
            slot, // pkg-worldhosts-passes
            fx: SdFx::default(),
            voice: RemnantVoice::default(),
            air: SdAir::new(),
            heard: Vec::new(),
            air_frame: None,
            peril: None,
            dim: 1.0,
            focus: 0,
            t: 0.0,
            ms: 0.0,
            drawn: None,
        }
    }

    /// One frame at the wall clock `ms`, `feet` mine (the dungeon's frame), `yaw` my heading: the shakes asked.
    pub fn frame(&mut self, ms: f64, feet: [f64; 3], yaw: f64) -> Vec<f64> {
        (self.ms, self.t) = (ms, ms / 1000.0);
        let s = Some(&self.fight);
        self.fx.frame(s, ms, Some(feet), true);
        self.heard = self.voice.frame(s, ms, Some(feet));
        let on_beat = self.course.steps.iter().any(|st| st.kind == Kind::Beat && (feet[2] - st.z).abs() < st.d);
        self.air_frame = self.air.frame(self.t, feet, on_beat);
        let c = arena_at();
        self.peril = sd_peril_at(s, ms, feet[0] - c[0], feet[2] - c[2], Some(yaw), false);
        let f = &self.fight;
        let dv = DimView {
            fighting: f.fi > 0.0,
            lost: f.lost > 0.0,
            fell: f.fell.is_some(),
            su: f.su,
            stun_at: f.stun_at,
            atk: None,
        };
        self.dim = sd_lamp_dim_at(Some(&dv), ms);
        self.focus = sd_focus(None, None, &[]);
        self.fx.take_shakes()
    }

    /// The fx's lights this frame (the dungeon's frame).
    pub fn lights(&self) -> Vec<FxLight> {
        self.fx.lights(self.ms)
    }

    /// The meshes put once, then this frame's views: the orrery, the steps, the Remnant's parts, the hang's movers.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer) -> Result<Vec<MeshView>, String> {
        if self.drawn.is_none() {
            self.drawn = Some(Drawn::up(gpu, r)?);
        }
        let d = self.drawn.as_ref().expect("put above");
        let t = self.t;
        let v = |k: u64, m: [f32; 16]| MeshView { mesh: ViewOf::Keyed(k), model: Some(m), ranges: None, keep: 1.0 };
        let mut out = Vec::new();
        // sdHall: the rings on the realm's seconds, no fray, snap or Concord heard
        for (k, &key) in d.rings.iter().enumerate() {
            let pose = ring_pose(k, &self.hang, t, 0.0, -1.0, -1.0);
            out.push(v(key, ring_matrix(k, &self.hang, pose)));
        }
        out.extend(d.hub.map(|k| v(k, hub_matrix(ring_ticks(t) * 0.13))));
        // sdSteps: each step where its law has it, a Beat gone while it is down
        for s in self.course.steps.iter().filter(|s| beat_stands(s, t)) {
            let kind = KINDS.iter().position(|k| *k == s.kind).expect("every kind");
            let [x, y, z] = step_at(s, t);
            out.push(v(d.steps[kind], translate(realm_to_dungeon(x, y, z))));
        }
        // sdRemnant: the body on the arena where the word stands it, its parts on its rig
        let [x, z] = sd_body_at(Some(&self.fight.rem), self.ms);
        let mut base = arena_base(x, z, self.fight.rem.yw, remnant_scale(false));
        let c = arena_at();
        (base[12], base[13], base[14]) = (base[12] + c[0], base[13] + c[1], base[14] + c[2]);
        let parts = rig_matrices(&base, &remnant_rig(&self.fight, -1, self.ms));
        let f32m = |m: &[f64; 16]| m.map(|x| x as f32);
        for (i, &key) in d.remnant.iter().enumerate() {
            out.push(v(key, f32m(if i == 0 { &base } else { &parts[i - 1] })));
        }
        // sdHang: the chains, the Works and the far islands
        let chains: Vec<Axle> = d.chains.iter().map(|c| c.1).collect();
        let works: Vec<TrainGear> = d.works.iter().map(|w| w.1).collect();
        let (cm, wm, fm) = hang_frame(t, &chains, &works, true);
        out.extend(d.chains.iter().zip(cm).map(|(c, m)| v(c.0, m)));
        out.extend(d.works.iter().zip(wm).map(|(w, m)| v(w.0, m)));
        out.extend(d.far.zip(fm).map(|(k, m)| v(k, m)));
        Ok(out)
    }

    /// The place left: its meshes off the renderer, the readers told.
    pub fn leave(&mut self, r: &mut Renderer) {
        if let Some(mut d) = self.drawn.take() {
            d.drop_all(r);
        }
        self.fx.leave();
        self.voice.leave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beat_step_comes_and_goes_and_a_drift_swings() {
        let course = sd_course();
        let beat = course.steps.iter().find(|s| s.kind == Kind::Beat).expect("a Beat");
        assert!(beat_stands(beat, beat.beat + 0.1));
        assert!(!beat_stands(beat, beat.beat + SD_BEAT_SOLID + 0.1));
        let drift = course.steps.iter().find(|s| s.kind == Kind::Drift).expect("a Drift");
        let quarter = (std::f64::consts::FRAC_PI_2 - drift.phase) * drift.period / std::f64::consts::TAU;
        assert!((step_at(drift, quarter)[0] - (drift.x + drift.amp)).abs() < 1e-9);
    }

    #[test]
    fn the_hour_steps_its_readers_without_a_fight() {
        let mut h = Hour::new(1);
        let feet = realm_to_dungeon(0.0, 0.0, 1.0);
        assert!(h.frame(1.0e6, feet, 0.0).is_empty(), "no shake before the fight");
        assert!(h.heard.is_empty() && h.peril.is_none());
        assert!(h.air_frame.is_some(), "the void's air plays from the first frame");
        assert_eq!(h.dim, 1.0, "the lamps at rest");
    }
}
