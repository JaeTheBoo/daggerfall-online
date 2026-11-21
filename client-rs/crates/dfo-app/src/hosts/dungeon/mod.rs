//! The dungeon's scene hosts in the client's frame (src/scenes/dungeonContext.js): made as a dungeon is shown, stepped
//! once a frame after the world's hosts, in dungeonContext's order, and drawn after the boats. Standing today: the
//! room's claims ([`room_loot`]), the Delve sites' near lines ([`delve`]), an Abyss Dungeon's end ([`abyss`], sdEnd.js
//! and sdHost.js's readouts, fed by the hub's word on its Hollow; the offline viewer's `--scene abyss` gives a sample),
//! the held-foe pool ([`led`]), a bounty pack's lair ([`bounty_pack`]), the dungeon's professions name
//! ([`site::identity_of`]), the living world's divers met ([`divers`]) and the reader's side of a peer's body ([`body_loot`], the encounter pool's, stepped in
//! every place).
//!
//! The dungeon's collider is the motor's (dfo-motor `Collider`) over the place's meshes, as the JS host bakes its own.

pub mod abyss;
pub mod acts;
pub mod body_loot;
pub mod bounty_pack;
pub mod delve;
pub mod delve_arc;
pub mod divers;
pub mod eg_circle;
pub mod gate;
pub mod heard;
pub mod hour;
pub mod hour_hosts;
pub mod realm; // pkg-worldhosts-passes
pub mod trail; // pkg-worldhosts-passes
               // shortcut: the lair door waits for the revenant feud's host (the exterior's) to ask it; drop the allow when it does.
#[allow(dead_code)]
pub mod lair;
pub mod layout_foes;
// shortcut: hosts::gs feeds the hold word and drains the told blows; the page-own pool's doors (list, kept, land,
// flown) resolve blows on foes this page stands loose, and this client stands none (every foe is the server's or a
// peer's, hosts::combat::foes). Drop the allow if a page pool of its own ever stands.
#[allow(dead_code)]
pub mod led;
pub mod room_loot;
pub mod site;
// shortcut: dfo-app has no travel view to step and draw these from; drop the allow when the view's frame calls them.
#[allow(dead_code)]
pub mod tv_models;

use std::path::Path;

use dfo_intent::Place;
use dfo_motor::collider::Collider;
use dfo_render::movers::MeshView;
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::{Gpu, Lighting, Renderer, SceneData};
use dfo_scene::dungeon::DungeonLayout;
use dfo_scene::dungeon_dress::{DressBlock, DressLayout};
use dfo_worldrules::sd::dungeon::SdRecord;

use abyss::{Abyss, AbyssAsk, AbyssWord};
use dfo_scene::build::EYE_HEIGHT;

use super::exterior::{HostFrame, HostOut};
use body_loot::BodyLoot;
use bounty_pack::Pack;
use delve::Delve;
use divers::Divers;
use led::DungeonLed;
use room_loot::RoomLoot;
use serde_json::Value;

/// What the dungeon's hosts hand the client this frame.
#[derive(Debug, Default, PartialEq)]
pub struct DungeonOut {
    /// Lines over the middle of the screen (setMidScreenText).
    pub lines: Vec<String>,
    /// The Abyss end's step: through to the Shattered Hour, or back to the way in.
    pub ask: Option<AbyssAsk>,
    /// The room's containers whose words go again now (roomSayNow), for the room's socket.
    pub room_say: Vec<String>,
    /// Peeks at peers' bodies (body loot), for the hit frames.
    pub peeks: Vec<Value>,
}

/// The dungeon's hosts.
#[derive(Default)]
pub struct DungeonHosts {
    pub abyss: Option<Abyss>,
    /// The word the next Abyss stands with (the offline sample's; the hub's once the feed carries it).
    pub abyss_word: Option<AbyssWord>,
    /// The Abyss end's last step asked (through to the Shattered Hour, or back to the way in); nothing answers it yet.
    pub ask: Option<AbyssAsk>,
    /// The Hollow's slot of the Shattered Hour the next staged place is (`--scene hour`'s 1; the realm's `s` once its
    /// entry, world.js sdEnterRealm, is stood), None for no Hour. // pkg-worldhosts-passes
    pub hour: Option<u32>,
    // pkg-worldhosts-passes
    /// The held map's walked trail in the dungeon shown.
    pub trail: trail::Trail,
    /// Where the fall under way began (the client's motor), None on the ground.
    pub fall_from: Option<f64>,
    /// How many times Info mode was asked for (the client's input).
    pub info_asks: u64,
    // pkg-worldhosts-passes end
    /// The Hour's hosts, while its place is shown.
    pub hours: Option<hour_hosts::Hour>,
    /// The meshes the last frame drew.
    drawn: bool,
    /// The last frame's wall clock (ms since the epoch): the hub's record is on it.
    now: f64,
    /// The dungeon's Delve sites.
    pub delve: Option<Delve>,
    /// The room's shared containers' claims.
    pub room: RoomLoot,
    /// The loose foes the game server holds.
    pub led: DungeonLed,
    /// The room's layout foes as the game server streams them.
    pub layout: layout_foes::LayoutFoes,
    /// The dungeon's action graph, which the automap's reveal follows.
    pub acts: Option<acts::Acts>,
    /// The professions' name for the dungeon shown (dungeonIdentity.js).
    pub identity: Option<Value>,
    /// The bounty pack the next dungeon stands (its mobile type and count), and the pack stood.
    pub pack_word: Option<(u32, u32)>,
    pub pack: Option<Pack>,
    /// Peers' bodies as this reader sees them.
    pub bodies: BodyLoot,
    /// pkg-dungeon: the owner's half of this page's foes' bodies.
    pub own_bodies: body_loot::OwnBodies,
    /// The living world's companies met in the dungeon.
    pub divers: Divers,
    /// Whether the game server holds foes in the room the player stands in (the served doors' word); set by the client.
    pub served: bool,
    /// The encounter pool's bodies lying here (owner, number, feet); set by the client (hosts::combat::foes).
    pub lying: Vec<(String, i64, [f64; 3])>,
    /// The last frame's room words and body peeks, for the room's socket and the hit frames.
    pub last: DungeonOut,
    /// The room's words heard since the last frame, said on the next.
    heard: Vec<String>,
    /// The Burning Court's state and the relay's clock (ms) while a court stands; set by the client.
    pub court: Option<(Value, f64)>,
    /// His host on the court.
    pub gate: gate::GateHost,
    /// An Elite Breach's circle.
    pub eg: eg_circle::EgCircle,
    /// The delve arc's look round, echo and way out, while a dungeon is shown; its feed is set by the client.
    pub arc: Option<delve_arc::DelveArc>,
    pub arc_feed: delve_arc::ArcFeed,
    /// The arc's last frame: the glow's marks, the compass's way out, the held map's echoes.
    pub arc_out: delve_arc::ArcOut,
    // pkg-winrows-lockmode: the dungeon laid on arrival, kept for the hosts that read its doors (lock_meet.rs)
    pub site: Option<site::DungeonData>,
}

/// The motor's collider over the place's meshes (each at its own placement).
pub fn collider_of(scene: &SceneData) -> Collider {
    let mut c = Collider::new();
    for (i, m) in scene.meshes.iter().enumerate() {
        let p: Vec<f64> = m.positions.iter().map(|&v| v as f64).collect();
        let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
        c.add_mesh(&format!("m{i}"), &p, &ix, &m.model.map(f64::from), None);
    }
    c
}

/// The laid blocks as the end's laws read them: each block's start marker (block-local) and its water.
pub fn dress_blocks(laid: &DungeonLayout) -> Vec<DressBlock> {
    (laid.blocks.iter())
        .map(|b| DressBlock {
            name: b.name.clone(),
            origin_x: b.origin[0],
            origin_z: b.origin[1],
            starting: b.starting,
            layout: Some(DressLayout {
                start_markers: b.layout.start_marker.into_iter().collect(),
                water_level: Some(b.layout.water_level as f64),
                castle_block: b.layout.castle_block,
                ..Default::default()
            }),
        })
        .collect()
}

impl DungeonHosts {
    /// A place shown: inside a dungeon its hosts are made (the Abyss end when the Hollow's word is held), elsewhere
    /// they go.
    pub fn arrive(&mut self, renderer: &mut Renderer, place: Option<&Place>, scene: &SceneData, arena2: Option<&Path>) {
        if let Some(a) = &mut self.abyss {
            a.leave(renderer);
        }
        if let Some(h) = &mut self.hours {
            h.leave(renderer);
        }
        self.hours = self.hour.take().filter(|_| place.is_none()).map(hour_hosts::Hour::new); // pkg-worldhosts-passes
        (self.abyss, self.delve, self.identity, self.pack, self.arc) = (None, None, None, None, None);
        self.site = None;
        self.room = RoomLoot::default();
        self.acts = None;
        self.trail = trail::Trail::default(); // pkg-worldhosts-passes
        self.layout.clear();
        self.arc_out = Default::default();
        self.divers.clear();
        self.bodies.clear();
        self.own_bodies.clear();
        let Some(place @ Place::Dungeon { .. }) = place else { return };
        let Some(d) = arena2.and_then(|a| site::dungeon_of(a, place)) else { return };
        let collider = collider_of(scene);
        self.acts = Some(acts::Acts::of(&d.laid, scene));
        self.identity = site::identity_of(&d.loc);
        self.delve = Some(Delve::new(&d, &collider));
        let from = d.laid.enter_marker.or(d.laid.start_marker);
        if let (Some((mobile, count)), Some(feet)) = (self.pack_word.take(), from) {
            // pkg-worldhosts-passes: the lair's spot by the page's roll (bountyDungeonPack.js Math.random)
            let roll = crate::online::driver::rand01();
            self.pack = bounty_pack::stand_pack(
                &bounty_pack::quest_spawn_spots(&d.laid, &d.markers),
                feet,
                roll,
                mobile,
                count,
            );
        }
        if let Some(word) = self.abyss_word.clone() {
            self.abyss = Some(Abyss::new(word, collider_of(scene), dress_blocks(&d.laid), from));
        }
        self.arc = Some(delve_arc::DelveArc::new(collider));
        self.site = Some(d);
    }

    // pkg-worldhosts-passes
    /// world.js sdEnterRealm: the Rift's Enter ask, answered over the dungeon `over`. The realm (its slot) when the
    /// hall builds, its staged place in `staged`; the lost line otherwise. None when nothing was asked.
    pub fn enter_realm(
        &mut self,
        over: Option<&Place>,
        arena2: Option<&Path>,
        staged: &mut Option<crate::places::Loaded>,
    ) -> Option<Result<realm::Realm, &'static str>> {
        if self.ask != Some(AbyssAsk::Enter) {
            return None;
        }
        self.ask = None;
        let slot = self.abyss.as_ref()?.word.slot as u32;
        let over = over.filter(|p| matches!(p, Place::Dungeon { .. }))?.clone();
        let hall = arena2.ok_or(()).and_then(|a| hour::hour_hall(a).map_err(|_| ()));
        Some(match hall {
            Ok(l) => {
                *staged = Some(l);
                self.hour = Some(slot);
                Ok(realm::Realm { slot, over })
            }
            Err(()) => Err(realm::TEXT_LOST),
        })
    }
    // pkg-worldhosts-passes end

    // pkg-worldhosts-passes
    /// bountyDungeonPack.js standBountyDungeonPack: the pack word (`pack_word`) stood now in the dungeon held, round
    /// the hunter's `feet` at a spawn spot the roll picks, and its members added to the page's own foes.
    pub fn stand_bounty(&mut self, feet: [f64; 3], roll: f64, own: &mut crate::hosts::gs::own_foes::OwnFoes) -> bool {
        let (Some((mobile, count)), Some(d)) = (self.pack_word.take(), self.site.as_ref()) else { return false };
        let spots = bounty_pack::quest_spawn_spots(&d.laid, &d.markers);
        let Some(p) = bounty_pack::stand_pack(&spots, feet, roll, mobile, count) else { return false };
        let opts = || dfo_rulesd::ai::enemy_motor::EnemyOpts { is_hostile: true, ..Default::default() };
        for (at, yaw) in p.members() {
            own.stand(p.mobile_type as u16, at, yaw, opts());
        }
        self.pack = Some(p);
        true
    }
    // pkg-worldhosts-passes end

    /// The page's own foes of the dungeon arrived in (dungeonContext.js's spawns, `_gsOwn` once the server holds
    /// them): the last place's let go, and the bounty pack's members stood.
    pub fn stand_own(&self, own: &mut crate::hosts::gs::own_foes::OwnFoes) {
        own.foes.clear();
        let opts = || dfo_rulesd::ai::enemy_motor::EnemyOpts { is_hostile: true, ..Default::default() };
        if let Some(p) = &self.pack {
            for (feet, yaw) in p.members() {
                own.stand(p.mobile_type as u16, feet, yaw, opts());
            }
        }
    }

    /// A room's word the relay told (`on`, its args): the Delve's (`onDelve`), said on the next frame.
    pub fn heard(&mut self, on: &str, args: &[Value]) {
        if let ("onDelve", Some(w), Some(d)) = (on, args.first(), self.delve.as_mut()) {
            self.heard.extend(d.hear(w));
        }
    }

    /// The Elite Breach's circle the world frame shows (None: no breach), stood and its gates moved: `open(h)` the
    /// breach's word on hall `h`'s door (egClient.js gateOpen; offline every portcullis stands closed).
    pub fn step_eg(&mut self, circle: Option<&crate::world::frame::EliteCircle>, open: impl Fn(i64) -> bool) {
        self.eg.frame(circle, open);
    }

    /// One frame of the client's [`HostFrame`] (`yaw` the heading): the lines go on `out`'s says; the room's words
    /// and the body peeks stay in [`Self::last`].
    pub fn step(&mut self, f: &HostFrame, yaw: f64, out: &mut HostOut) {
        self.now = f.wall_ms;
        let now = f.wall_ms;
        let feet = [f.eye[0], f.eye[1] - EYE_HEIGHT, f.eye[2]];
        // the encounter pool's bodies (exteriorFoes.js update), in every place
        let lying = &self.lying;
        let at = |o: &str, n: i64| lying.iter().find(|(lo, ln, _)| lo == o && *ln == n).map(|l| l.2);
        let mut last = DungeonOut { peeks: self.bodies.update(now, Some(feet), &at), ..Default::default() };
        if self.delve.is_some() {
            // world.js steps the divers with the dive's list each frame, before the dungeon's own
            // shortcut: no dive is listed (divers_at needs the living world's towns and rosters in dfo-app); feed it then.
            let d = self.divers.frame(&[], now / 60_000.0, now / 1000.0, Some(feet), true, &|p| p, &|_, _| false);
            out.says.extend(d.lines);
            // dungeonContext.js's frame: the room's claims (7280), the delve's ledgers (7315), the Abyss end (7405),
            // the held foes' pool (7406)
            let room = self.room.frame(now, &[]);
            out.says.extend(room.lines);
            last.room_say = room.say;
            if let Some(d) = &mut self.delve {
                out.says.extend(d.frame(Some(feet), now));
            }
        }
        out.says.append(&mut self.heard);
        // gateCourt.js frame: his host, after his own (the court's frame is the gate feed's)
        match &self.court {
            Some((s, t)) => out.says.extend(self.gate.frame(s, *t)),
            None => self.gate.leave(),
        }
        out.cues.append(&mut self.gate.cues);
        if let Some(a) = &mut self.abyss {
            let (lines, ask) = a.frame(f.wall_ms, Some(feet), yaw, Some(f.eye));
            out.says.extend(lines);
            self.ask = ask.or(self.ask);
        }
        if self.delve.is_some() {
            self.led.step(Some(feet), self.served);
        }
        // senseFrame (look round, echo) and wayOutMark (dungeonContext.js 8613, 8149)
        if let Some(arc) = &mut self.arc {
            // the press's own list: the Delve's vaults and weights (the place's doors and piles are not listed here)
            self.arc_feed.targets = self.delve.as_ref().map_or_else(Vec::new, Delve::targets);
            // pkg-worldhosts-passes: the action objects, the chain keys and the way in (dungeonContext.js arcFeed)
            if let Some(acts) = &self.acts {
                self.arc_feed.objects = acts.graph.objects.iter().map(arc_object).collect();
                self.arc_feed.chain_targets = acts.graph.chain_targets();
            } else {
                self.arc_feed.objects.clear();
                self.arc_feed.chain_targets.clear();
            }
            self.arc_feed.way_in = self.site.as_ref().and_then(|d| d.laid.enter_marker.or(d.laid.start_marker));
            self.trail.tick(feet, self.fall_from);
            self.arc_feed.trail = Some((self.trail.cells.clone(), self.trail.way_steps()));
            self.arc_feed.info_asks = self.info_asks;
            // pkg-worldhosts-passes end
            let pref = |k: &str| Some(f.store.get(k, "")).filter(|v| !v.is_empty()).map(str::to_owned);
            let t = f.wall_ms / 1000.0;
            self.arc_out = arc.frame(&self.arc_feed, f.eye, feet, t, f.enhanced, &pref);
            out.says.append(&mut self.arc_out.lines);
            self.arc_feed.played.clear();
        }
        self.last = last;
        // the realm's: sdHall, sdSteps, sdRemnant, then sdHang (dungeonContext.js 1997-2054, 10502)
        if let Some(h) = &mut self.hours {
            out.shake = h.frame(f.wall_ms, feet, yaw).into_iter().fold(out.shake, f64::max);
        }
    }

    /// The hosts' lights joined to the place's: the carried torch kept first, the rest the nearest to the eye.
    pub fn light(&self, lighting: &mut Lighting, carried: bool, eye: [f32; 3]) {
        let mut mine = self.abyss.as_ref().map_or_else(Vec::new, |a| a.lights(self.now));
        let fx = self.hours.as_ref().map_or_else(Vec::new, |h| h.lights());
        let glow = |l: &gate::HostLight| dfo_render::PointLight {
            pos: l.at.map(|v| v as f32),
            range: l.range as f32,
            color: l.color.map(|v| v as f32),
        };
        mine.extend(self.gate.lights.iter().map(glow));
        let point = |l: &dfo_hosts::halls::sd_fx::FxLight| dfo_render::PointLight {
            pos: l.at.map(|v| v as f32),
            range: l.range as f32,
            color: l.color.map(|v| v as f32),
        };
        mine.extend(fx.iter().map(point));
        if mine.is_empty() {
            return;
        }
        let keep = (carried as usize).min(lighting.points.len());
        let mut rest = lighting.points.split_off(keep);
        rest.extend(mine);
        let room = MAX_POINT_LIGHTS - keep;
        lighting.points.extend(dfo_render::lights::nearest_lights(&rest, eye, room, 0.0));
    }

    /// Put the hosts' meshes on the renderer and set this frame's views.
    // shortcut: the movers' one view list is set here alone, so a dungeon's end and the sea's boats never share a
    // frame; join them when a ship sails inside.
    pub fn draw(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> Result<(), String> {
        let mut views: Vec<MeshView> = match &mut self.abyss {
            Some(a) => a.views(gpu, renderer, self.now)?,
            None => Vec::new(),
        };
        if let Some(h) = &mut self.hours {
            views.extend(h.views(gpu, renderer)?);
        }
        // hosts3-sd
        views.extend(crate::hosts::sd::take_views());
        // the Elite Breach's portcullises (egCircleHost.js egGateStand)
        views.extend(self.eg.views(gpu, renderer)?);
        if !views.is_empty() || std::mem::take(&mut self.drawn) {
            renderer.set_views(gpu, &views);
        }
        self.drawn = !views.is_empty();
        Ok(())
    }
}

/// The offline viewer's sample for `--scene abyss`: a found Hollow in slot 1, its Rift open, fading in 4 minutes, a
/// soul through it a minute ago (so its Way Through opens beside the player).
pub fn sample_word(now_ms: f64) -> AbyssWord {
    let until = now_ms + 4.0 * 60_000.0 + 5_000.0;
    let rec = SdRecord { s: 1.0, ph: "found".into(), until, fell_at: None, in_at: Some(now_ms - 60_000.0) };
    AbyssWord { rec: Some(rec), slot: 1.0, entered: false, fallen: false }
}

// pkg-worldhosts-passes: one action object as the arc reads it (`actions.objects`)
fn arc_object(o: &dfo_rulesq::action_graph::ActObj) -> serde_json::Value {
    let aabb = o.aabb.as_ref().map(|b| serde_json::json!({ "min": b.min, "max": b.max }));
    serde_json::json!({
        "key": o.key, "kind": o.kind.name(), "state": o.state.name(), "moveState": o.move_state.name(),
        "special": o.special, "triggerFlag": o.trigger_flag, "aabb": aabb,
    })
}
// pkg-worldhosts-passes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hosts_step_in_order_and_light_beside_the_torch() {
        let mut h = DungeonHosts::default();
        let view = dfo_intent::WorldView::default();
        let store = crate::store::Store::default();
        let f = HostFrame {
            dt: 0.05,
            wall_ms: 0.0,
            view: &view,
            eye: [0.0; 3],
            fwd: [0.0, 0.0, 1.0],
            outside: false,
            loaded: None,
            sea: None,
            enhanced: false,
            own_sounds: false,
            paused: false,
            fog: [0.0; 3],
            store: &store,
        };
        let mut out = HostOut::default();
        h.step(&f, 0.0, &mut out);
        assert!(out.says.is_empty() && h.ask.is_none(), "no dungeon, no hosts");
        let light = dfo_render::PointLight { pos: [0.0; 3], range: 1.0, color: [1.0; 3] };
        let mut l = Lighting { points: vec![light; MAX_POINT_LIGHTS], ..Default::default() };
        h.light(&mut l, true, [0.0; 3]);
        assert_eq!(l.points.len(), MAX_POINT_LIGHTS);
    }

    #[test]
    fn the_sample_is_a_found_hollow_whose_rift_is_open() {
        let w = sample_word(0.0);
        assert_eq!(dfo_worldrules::sd::dungeon::sd_rift_word(w.rec.as_ref(), w.slot, 0.0, false, false), None);
    }

    // pkg-worldhosts-passes
    #[test]
    fn an_action_object_reads_as_the_arc_wants_it() {
        use dfo_rulesq::action_graph::{Aabb, ActRecord, ActionGraph, Seams};
        let mut g = ActionGraph::new(Seams::default());
        let aabb = Aabb { min: [0.0; 3], max: [1.0; 3] };
        let key = g.add_move_flat("d", 7, &ActRecord::default(), [0.0; 3], Some(aabb));
        let v = super::arc_object(&g.objects[0]);
        assert_eq!(v["key"], key.as_str());
        assert_eq!(v["kind"], "moveFlat");
        assert_eq!(v["aabb"]["max"][0], 1.0);
    }
    // pkg-worldhosts-passes end
}
