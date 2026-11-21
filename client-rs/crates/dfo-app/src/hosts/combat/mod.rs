//! The combat list's scene hosts, stood in the app: what src/scenes/world.js, exterior.js and dungeonContext.js build
//! and step for the fight, the magic, the open zone, the staff tools, the sea and the party. Each host keeps the JS
//! host's own state (its clocks, its latches, what it last said) over the ported laws, and is stepped once a client
//! frame in the JS's order. A host that would decide an outcome in the JS (CLIENT-DECIDES) sends a request instead.
//!
//! The inputs come in a [`Feed`]: the online layer's rows once the app drives a NetWorld, the offline sample's until
//! then (`--scene combat`). What the hosts ask of the game leaves in an [`Out`]: mid-screen lines, talk lines, the
//! Staff tab's lines, and intents for the source.

pub mod fight;
pub mod foes;
pub mod grave_press;
pub mod gs;
pub mod pvp;
pub mod sea;
pub mod social;
pub mod staff;

use dfo_intent::{Intent, Player, UiAsk, WorldView};
use dfo_render::Camera;

/// A request of a host: the screen it comes from, its verb and its words.
pub fn ask(screen: &str, verb: &str, args: Vec<String>) -> Intent {
    Intent::Ui(UiAsk { screen: screen.into(), verb: verb.into(), args })
}

/// What a frame of the hosts asks of the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    /// Mid-screen lines (`setMidScreenText`), in order.
    pub mid: Vec<String>,
    /// Lines in the town talk (`townTalk`).
    pub talk: Vec<String>,
    /// Lines on the Staff tab.
    pub staff: Vec<String>,
    /// Requests for the source.
    pub intents: Vec<Intent>,
    /// Sounds for the audio bus.
    pub cues: Vec<dfo_audio::cues::Cue>,
}

/// What the hosts read each frame beside the world's view and the player.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    pub pvp: pvp::PvpFeed,
    pub staff: staff::StaffFeed,
    pub sea: sea::SeaFeed,
    pub social: social::SocialFeed,
    pub gs: gs::GsFeed,
    pub fight: fight::FightFeed,
}

/// The combat list's hosts of one page.
#[derive(Default)]
pub struct CombatHosts {
    pub feed: Feed,
    pub pvp: pvp::PvpHosts,
    pub staff: staff::StaffHosts,
    pub sea: sea::SeaHosts,
    pub social: social::SocialHosts,
    pub gs: gs::GsHosts,
    pub fight: fight::FightHosts,
    /// The last frame's asks, kept for the draw and the tests.
    pub out: Out,
    /// The drawn screen in pixels (the staff tags crowd in pixels), set by the draw; zero until the first draw.
    pub screen: [f64; 2],
    /// The offline sample's feed, read again every frame (`--host combat`).
    pub sample: Option<Feed>,
}

impl CombatHosts {
    /// One client frame at `now_ms` (the page clock), `dt` s: the hosts in the JS's order. The fight's hosts (the cast
    /// engine and the swing, src/scenes/hostMagic.js and hostCombat.js) step first as the place's own frame does; the
    /// game server's hosts route what the session heard; then the world's pollers (the PvP flag, its rules and the
    /// hunt), the staff follow and view, the party's ping, and the sea's hosts last, as src/scenes/world.js frames them.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now_ms: f64,
        dt: f64,
        view: &WorldView,
        player: Option<&Player>,
        loaded: Option<&crate::places::Loaded>,
        cam: &Camera,
        intents: &[Intent],
    ) -> &Out {
        let mut out = Out::default();
        let feed = self.sample.clone().unwrap_or_else(|| std::mem::take(&mut self.feed));
        let eye = cam.eye.map(f64::from);
        self.fight.step(now_ms, dt, &feed.fight, player, intents, eye, &mut out);
        let (h, m, f) = (view.hud.health, view.hud.magicka, view.hud.fatigue);
        self.gs.set_vitals(dfo_net::gs_hosts::vitals::Vitals {
            health: h.0.into(),
            max_health: h.1.into(),
            magicka: m.0.into(),
            max_magicka: m.1.into(),
            fatigue: f.0.into(),
            max_fatigue: f.1.into(),
        });
        // pkg-worldhosts: the owed grants the led host waits on (grantOwed.js f._grantDue)
        self.gs.game.grant_due = self.social.owing.due_keys();
        self.gs.step(now_ms, dt, &feed.gs, &mut out);
        let feet = [eye[0], eye[1] - dfo_scene::build::EYE_HEIGHT, eye[2]];
        self.gs.own_step(dt, &format!("{:?}", view.place), loaded, feet, &mut out);
        self.pvp.step(now_ms, &feed.pvp, player, &mut out);
        let [w, h] = if self.screen[0] > 0.0 { self.screen } else { [1280.0, 720.0] };
        let project = |p: [f64; 3]| project(cam, p).map(|[x, y]| [x * w, y * h]);
        self.staff.step(now_ms, &feed.staff, &project, &mut out);
        self.social.step(now_ms, &feed.social, view, loaded, cam, &mut out);
        self.sea.step(feed.sea.clock.unwrap_or(now_ms), &feed.sea, &mut out);
        // seawireC: the harbourmaster's Wanted section's presses (seaBountyHost.js post, collect, prizes)
        self.sea.yard_press(now_ms, intents, &feed.sea, &mut out);
        // psea: the transport picker's Ship row (mountRig.js onMode, TRANSPORT_MODES.Ship: `onShip`)
        let ship_pick = |i: &Intent| matches!(i, Intent::Ui(a) if a.screen == "transport" && a.verb == "Mode" && a.args.first().is_some_and(|m| m == "Ship"));
        if let Some(px) = feed.sea.pixel.filter(|_| intents.iter().any(ship_pick)) {
            let feet = view.pose.eye.map(f64::from);
            self.sea.board_or_disembark(player, px, feet, f64::from(view.pose.yaw), &mut out);
        }
        self.out = out;
        &self.out
    }
}

impl CombatHosts {
    /// `--host combat`: the offline sample. The referee calls me a villain in the open zone's streets, so the watch hunts me.
    pub fn stage(&mut self, name: &str) {
        if name != "combat" {
            return;
        }
        let pvp = pvp::PvpFeed {
            wref: vec![serde_json::json!({ "k": "vil", "n": 9000 })],
            zone: true,
            watch: true,
            settled: true,
            outdoors: true,
            alive: true,
            feet: Some([0.0; 3]),
            ..pvp::PvpFeed::default()
        };
        self.sample = Some(Feed { pvp, ..Feed::default() });
    }
}

/// A scene point on the screen as a share of it (0..1 from the top left), None behind the eye.
pub fn project(cam: &Camera, p: [f64; 3]) -> Option<[f64; 2]> {
    let m = dfo_render::camera::multiply(&cam.proj(), &cam.view());
    let v = [p[0] as f32, p[1] as f32, p[2] as f32, 1.0];
    let c: Vec<f32> = (0..4).map(|r| (0..4).map(|k| m[k * 4 + r] * v[k]).sum()).collect();
    if c[3] <= 1e-6 {
        return None;
    }
    let (x, y) = (c[0] / c[3], c[1] / c[3]);
    Some([((x + 1.0) * 0.5) as f64, ((1.0 - y) * 0.5) as f64])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_ahead_projects_to_the_middle_and_one_behind_to_none() {
        let cam = Camera::new(16.0 / 9.0);
        let f = cam.forward();
        let ahead = [cam.eye[0] + f[0] * 5.0, cam.eye[1] + f[1] * 5.0, cam.eye[2] + f[2] * 5.0].map(|v| v as f64);
        let p = project(&cam, ahead).unwrap();
        assert!((p[0] - 0.5).abs() < 1e-3 && (p[1] - 0.5).abs() < 1e-3, "{p:?}");
        let behind = [cam.eye[0] - f[0] * 5.0, cam.eye[1], cam.eye[2] - f[2] * 5.0].map(|v| v as f64);
        assert!(project(&cam, behind).is_none());
    }

    #[test]
    fn an_empty_feed_steps_every_host_and_asks_nothing() {
        let mut h = CombatHosts::default();
        let out = h.step(0.0, 0.016, &WorldView::default(), None, None, &Camera::new(1.0), &[]);
        assert!(out.mid.is_empty(), "{:?}", out.mid);
    }

    #[test]
    fn the_sample_villain_is_hunted_by_the_watch() {
        let mut h = CombatHosts::default();
        h.stage("combat");
        let out = h.step(0.0, 0.016, &WorldView::default(), None, None, &Camera::new(1.0), &[]);
        assert!(!out.mid.is_empty(), "the watch's line shows");
        assert!(h.pvp.hunting());
    }

    #[test]
    fn the_pickers_ship_row_asks_to_board_for_a_captain_alone() {
        let pick = ask("transport", "Mode", vec!["Ship".into()]);
        let mut h = CombatHosts::default();
        h.feed.sea.pixel = Some((40.0, 210.0));
        let captain = Player { owned_ship: Some(1.0), ..Player::default() };
        let out = h.step(
            0.0,
            0.016,
            &WorldView::default(),
            Some(&captain),
            None,
            &Camera::new(1.0),
            std::slice::from_ref(&pick),
        );
        assert!(out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.screen == "ship" && a.verb == "board")));
        h.feed.sea.pixel = Some((40.0, 210.0));
        let out = h.step(0.0, 0.016, &WorldView::default(), Some(&Player::default()), None, &Camera::new(1.0), &[pick]);
        assert!(out.intents.is_empty(), "{:?}", out.intents);
    }
}
