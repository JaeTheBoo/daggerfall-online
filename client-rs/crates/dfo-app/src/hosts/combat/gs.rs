//! The game server's hosts on the page: the seat's socket (src/scenes/gsShadowHost.js), the page's own foes the server
//! holds (src/scenes/gsLedHost.js), this player's spells where the server counts them (src/scenes/gsMagicHost.js), and
//! the combat feel's page half (src/scenes/combatFeelHost.js). The session and the six feature hosts are dfo-net's
//! (`gs::GsSession`, `gs_hosts::GsHosts`); the feel is dfo-combat's (`feel::CombatFeel`) and its readout dfo-ui-hud's.
//!
//! The session exists only when a server is named (the JS's `?gs=`; here `DFO_GS`). What it heard is routed to the
//! hosts each frame, and what the hosts tell the game is kept as [`GsTold`] for the page; the socket's own effects wait
//! for the online driver ([`GsHostsHere::take_effects`]). Nothing here lands a blow: the server rolls them.

use dfo_combat::feel::{CombatFeel, FEEL_SAMPLES_MAX, FEEL_WINDOW_MS};
use dfo_net::gs::{GsEffect, GsEvent, GsSession};
use dfo_net::gs_hosts::led::{LedFoe, LedWorld};
use dfo_net::gs_hosts::vitals::Vitals;
use dfo_net::gs_hosts::wear::Worn;
use dfo_net::gs_hosts::{Game, GsHosts as NetHosts, HostEvent, Mode, RouteCtx};
use dfo_ui_hud::combat_feel::{combat_feel_text, READOUT_EVERY_MS};
use serde_json::Value;

use super::foes::FoePool;
use super::Out;
use crate::rate::Rate;

/// src/scenes/combatFeelHost.js `perfCombat`: the feel measures only when asked (`?perf=combat`; here `DFO_PERF`).
pub fn perf_combat(search: &str) -> bool {
    search.split(['&', '?', ',']).any(|w| w == "perf=combat" || w == "combat")
}

/// What the game server's hosts read each frame.
#[derive(Clone, Debug, Default)]
pub struct GsFeed {
    /// The world's mode.
    pub mode: Option<Mode>,
    /// This player's relay id and the session's room.
    pub self_id: Option<String>,
    /// Frames this page said and heard on the session since the last frame (the feel's).
    pub said: Vec<Value>,
    pub heard: Vec<Value>,
    /// Events heard by a session the online driver runs (none offline).
    pub events: Vec<GsEvent>,
}

/// What the hosts told the game this frame, for the page to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GsTold {
    pub events: Vec<HostEvent>,
}

/// The game the hosts read: this player's pools and the encounter pool's foes ([`FoePool`], all of them another
/// page's or the server's: the page asks the server to hold none of its own).
pub(crate) struct PageGame {
    vitals: Vitals,
    told: Vec<HostEvent>,
    pub pool: FoePool,
    /// pkg-dungeon: the set the server laid back on a refused wear, for the page's pack to wear (gsWearHost.js).
    pub laid: Option<Worn>,
    /// pkg-worldhosts: the foes whose grant is owed (grantOwed.js `f._grantDue`, `owner|id`), from the social hosts.
    pub grant_due: Vec<String>,
    /// The foes this page runs (pool 1), keyed past every puppet's ([`OWN_KEY_BASE`]).
    pub own: crate::hosts::gs::own_foes::OwnFoes,
}

/// The led host's key of an own foe: its number past this, so no puppet's key meets it.
pub const OWN_KEY_BASE: u64 = 1 << 48;
/// The pool number of the page's own foes for the led host.
pub const OWN_POOL: u32 = 1;

impl LedWorld for PageGame {
    fn pools(&self) -> Vec<u32> {
        let mut p = Vec::new();
        if !self.pool.keys().is_empty() {
            p.push(0);
        }
        if !self.own.foes.is_empty() {
            p.push(OWN_POOL);
        }
        p
    }
    fn list(&self, pool: u32) -> Vec<u64> {
        if pool == OWN_POOL {
            return self.own.foes.iter().map(|f| OWN_KEY_BASE + f.n).collect();
        }
        self.pool.keys()
    }
    fn foe(&self, key: u64) -> Option<LedFoe> {
        if key >= OWN_KEY_BASE {
            return self.own.led_foe(key - OWN_KEY_BASE);
        }
        self.pool.led_foe(key)
    }
    fn puppet_of(&mut self, _pool: u32, owner: &str, n: f64, _dead: bool) -> Option<u64> {
        self.pool.puppet_of(owner, n)
    }
    fn ask_waits(&mut self, key: u64) -> bool {
        // gsLedHost.js stand: a marked foe whose grant is still owed waits for it (`f._grantDue && !f._grant`; a foe
        // owed is one with no grant yet). The event tag's wait (eventTagAwaited) is no foe of this page's here.
        self.pool.get(key).is_some_and(|f| self.grant_due.iter().any(|k| *k == format!("{}|{}", f.owner, f.id)))
    }
    // a held revenant's fall is its owner page's to play, and every foe here is another's
    fn fall(&mut self, _key: u64, _damage: f64, _whole: bool) {}
    fn fell(&mut self, key: u64) {
        self.pool.fell.push(key);
    }
}

impl Game for PageGame {
    fn event(&mut self, e: HostEvent) -> bool {
        self.told.push(e);
        false
    }
    fn vitals(&mut self) -> &mut Vitals {
        &mut self.vitals
    }
    fn led(&mut self) -> &mut dyn LedWorld {
        self
    }
    fn lay_worn(&mut self, worn: &Worn) -> (Worn, Vec<u32>) {
        // The server's set as the page wears it: the wear itself is the server's; the pack lays it next frame.
        self.laid = Some(worn.clone());
        (worn.clone(), Vec::new())
    }
}

/// The game server's hosts of one page.
pub struct GsHostsHere {
    pub session: Option<GsSession>,
    pub hosts: NetHosts,
    pub(crate) game: PageGame,
    pub told: GsTold,
    /// The combat feel, made on the first ask (`on()`); None until then.
    pub feel: Option<CombatFeel>,
    feel_asked: bool,
    readout: Rate,
    /// The feel's readout lines, refreshed once a second while it measures.
    pub readout_text: Option<String>,
    last_ms: Option<f64>,
    /// When the room was first told where the body stands (gsShadowHost.js `bodyAt`); None since the welcome.
    pub(crate) body_at: Option<f64>,
    /// The fatigue last seen, for the drain to nothing (the collapse).
    pub(crate) fatigue_was: Option<f64>,
    /// The own foes' collider over the place's meshes, and the place it was baked for.
    own_collider: Option<(String, dfo_motor::collider::Collider)>,
    /// My own foes that fell (their number and where they lie), for their bodies to be minted; the client drains it.
    pub own_fell: Vec<(u64, [f64; 3], Vec<dfo_items::Item>)>,
    /// The blows my own foes landed at me this frame that the page judges (their reach), for the damage door.
    pub own_at_me: Vec<(u64, bool)>,
    /// My held foes' blows at each other this frame (server numbers), for the maul door to ask.
    pub own_mauls: Vec<(u64, u64)>,
}

/// The name the struct is wired under in the host list.
pub type GsHosts = GsHostsHere;

impl Default for GsHostsHere {
    fn default() -> Self {
        let url = std::env::var("DFO_GS").ok().filter(|u| !u.is_empty());
        let feel_asked = std::env::var("DFO_PERF").is_ok_and(|s| perf_combat(&s));
        GsHostsHere::new(url.as_deref(), feel_asked)
    }
}

impl GsHostsHere {
    /// The hosts, with a session when `url` names a server, measuring the feel when `feel`.
    pub fn new(url: Option<&str>, feel: bool) -> Self {
        let mut seed = 0x9e37_79b9u32;
        let rand = Box::new(move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64
        });
        GsHostsHere {
            session: url.map(|u| GsSession::new(u, true, rand)),
            hosts: NetHosts::new(),
            game: PageGame {
                vitals: Vitals {
                    health: 0.0,
                    max_health: 0.0,
                    magicka: 0.0,
                    max_magicka: 0.0,
                    fatigue: 0.0,
                    max_fatigue: 0.0,
                },
                told: Vec::new(),
                pool: FoePool::default(),
                laid: None,
                grant_due: Vec::new(),
                own: Default::default(),
            },
            told: GsTold::default(),
            feel: None,
            feel_asked: feel,
            readout: Rate::new(1000.0 / READOUT_EVERY_MS),
            readout_text: None,
            last_ms: None,
            body_at: None,
            fatigue_was: None,
            own_collider: None,
            own_fell: Vec::new(),
            own_at_me: Vec::new(),
            own_mauls: Vec::new(),
        }
    }

    /// The socket's effects for the online driver (dfo-net `wire_io::apply_gs`).
    pub fn take_effects(&mut self) -> Vec<GsEffect> {
        self.session.as_mut().map_or_else(Vec::new, GsSession::take_effects)
    }

    /// The player's pools as the view shows them (the vitals host reads them on its pump).
    pub fn set_vitals(&mut self, v: Vitals) {
        self.game.vitals = v;
    }

    /// The player's pools after the server's word this frame (a cast's verdict sets the magicka).
    pub fn vitals(&self) -> Vitals {
        self.game.vitals
    }

    /// One frame: what the session heard is routed to the hosts (gsShadowHost.js onmessage), then the feel's frame.
    pub fn step(&mut self, now: f64, _dt: f64, feed: &GsFeed, out: &mut Out) {
        let mut events = feed.events.clone();
        if let Some(s) = self.session.as_mut() {
            events.extend(s.take_events());
        }
        let mode = feed.mode.unwrap_or(Mode::Other);
        let room = self.session.as_ref().and_then(|s| s.room().map(str::to_owned));
        let ctx = RouteCtx { mode, now, room: room.as_deref(), self_id: feed.self_id.as_deref(), layout_foes: None };
        let mut sent: Vec<Value> = Vec::new();
        for ev in &events {
            let send = &mut |f: &Value| {
                sent.push(f.clone());
                true
            };
            self.hosts.route(ev, &ctx, &mut self.game, send);
        }
        let mut said = Vec::new();
        if let Some(s) = self.session.as_mut() {
            for f in &sent {
                s.send_frame(f);
            }
            said = s.take_said();
        }
        self.told.events = std::mem::take(&mut self.game.told);
        // the feel notes the frames this step said and heard on the session (combatFeelHost.js `said`, `heard`)
        let heard: Vec<Value> =
            events.iter().filter_map(|e| if let GsEvent::Frame(f) = e { Some(f.clone()) } else { None }).collect();
        self.feel_frame(now, feed, &said, &heard, out);
    }

    /// hostCombat.js's foe loop over the page's own foes (pool 1), over the place's collider (baked once a place, and
    /// only while foes stand): a held foe's blow goes up to be rolled (gsLedHost.js `swing`), the foes' sounds play,
    /// and the fallen and the blows at me are kept for the client. `place` names the place shown.
    pub fn own_step(
        &mut self,
        dt: f64,
        place: &str,
        loaded: Option<&crate::places::Loaded>,
        player: [f64; 3],
        out: &mut Out,
    ) {
        use crate::hosts::gs::own_foes::{FoeBlow, OwnFeed};
        if self.game.own.foes.is_empty() {
            return;
        }
        if self.own_collider.as_ref().is_none_or(|(p, _)| p != place) {
            self.own_collider = loaded.map(|l| (place.to_owned(), crate::hosts::dungeon::collider_of(&l.scene)));
        }
        let Some((_, col)) = self.own_collider.as_ref() else { return };
        // shortcut: the Enhancements' CombatVoices, acute hearing and the Audio tab's volumes are read at their
        // defaults (voices on, plain hearing, full volume); read the settings once the page hands them in.
        let feed = OwnFeed { player, ..OwnFeed::default() };
        let frame = self.game.own.step(col, dt, &feed);
        for b in &frame.blows {
            match b {
                FoeBlow::Ask(n) => {
                    if let Some(s) = self.session.as_mut() {
                        self.hosts.led.swing(OWN_KEY_BASE + n, &mut |f: &Value| s.send_frame(f));
                    }
                }
                FoeBlow::AtMe { n, reaches, .. } => self.own_at_me.push((*n, *reaches)),
                FoeBlow::Maul { gs, at } => self.own_mauls.push((*gs, *at)),
                FoeBlow::AtFoe { .. } => {}
            }
        }
        out.cues.extend(frame.plays.iter().map(|p| dfo_audio::cues::Cue::Play3d {
            clip: dfo_audio::cues::Clip::Index(p.clip.max(0) as u32),
            pos: p.at,
            volume: p.volume,
            opts: dfo_audio::cues::Opts3d {
                max_distance: Some(p.max_distance),
                pitch: p.pitch,
                distance_model: p.linear.then_some("linear"),
                ..Default::default()
            },
        }));
        self.own_fell.extend(frame.fell);
    }

    /// src/scenes/combatFeelHost.js: the feel's frame time, the frames it notes, its round trip asked, its readout.
    fn feel_frame(&mut self, now: f64, feed: &GsFeed, said: &[Value], heard: &[Value], out: &mut Out) {
        if !self.feel_asked {
            return;
        }
        let feel = self.feel.get_or_insert_with(|| CombatFeel::new(now, FEEL_WINDOW_MS, FEEL_SAMPLES_MAX));
        if let Some(t) = self.last_ms {
            feel.frame(now - t, now);
        }
        self.last_ms = Some(now);
        for f in feed.said.iter().chain(said) {
            feel.said(f, now);
        }
        for f in feed.heard.iter().chain(heard) {
            feel.heard(f, now);
        }
        if let Some(a) = feel.due(now) {
            out.intents.push(super::ask("gs", "frame", vec![a.to_string()]));
        }
        if self.readout.due(now, false) {
            self.readout_text = Some(combat_feel_text(&feel.snapshot(now)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_own_foe_is_asked_for_by_its_number() {
        use dfo_net::gs_hosts::led::{LedHost, LedPump};
        let mut here = GsHostsHere::new(None, false);
        let opts = dfo_rulesd::ai::enemy_motor::EnemyOpts::default();
        let n = here.game.own.stand(7, [1.0, 0.0, 2.0], 0.0, opts);
        let mut led = LedHost::new();
        led.welcome(true, Some("dungeon:1"));
        let room = dfo_net::gs_hosts::RoomAt::At([0.0; 3]);
        let at = LedPump { now: 0.0, mode: Mode::Dungeon, frame: Some(&room), body: Some([0.0; 3]), body_told: true };
        let mut sent = Vec::new();
        assert!(led.stand(OWN_KEY_BASE + n, OWN_POOL, &at, &mut here.game, &mut |f: &Value| {
            sent.push(f.clone());
            true
        }));
        assert_eq!(
            (&sent[0]["t"], &sent[0]["n"], &sent[0]["m"], &sent[0]["ld"]),
            (&json!("stand"), &json!(1), &json!(7), &json!(1))
        );
    }

    #[test]
    fn a_welcome_reaches_the_hosts_and_they_tell_the_game() {
        let mut h = GsHostsHere::new(None, false);
        let feed = GsFeed {
            mode: Some(Mode::Dungeon),
            events: vec![GsEvent::Welcome(json!({ "foes": true }))],
            ..GsFeed::default()
        };
        h.step(0.0, 0.016, &feed, &mut Out::default());
        assert!(!h.told.events.is_empty(), "the welcome told the game what the server runs");
        assert!(h.feel.is_none(), "the feel waits to be asked");
    }

    #[test]
    fn the_feel_measures_once_asked_and_reads_out_once_a_second() {
        assert!(perf_combat("?perf=combat"));
        assert!(!perf_combat("?perf=cpu"));
        let mut h = GsHostsHere::new(None, true);
        h.step(0.0, 0.016, &GsFeed::default(), &mut Out::default());
        h.step(16.0, 0.016, &GsFeed::default(), &mut Out::default());
        assert!(h.feel.is_some());
        assert!(h.readout_text.is_some());
    }
}
