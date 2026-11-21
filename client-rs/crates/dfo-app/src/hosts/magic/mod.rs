//! The magic list's scene hosts, stood in the app beside the fight host (hosts/combat/fight.rs), which keeps the
//! readied spell, the casting hands and the release's ask (`magic cast`). These read that ask and the game server's
//! word on it:
//!
//! - [`flight`]: the cast's missile and its impact flash as src/scenes/hostMagic.js draws them;
//! - [`cast`]: src/scenes/gsMagicHost.js's cast door, the release sent up where the game server counts the spell, and
//!   its refusal read for the HUD;
//! - [`aura`]: src/scenes/auraHost.js's gather of the auras and armory kits worn on mine and the peers' bodies.
//!
//! src/scenes/hostEnchant.js's display seams are the windows' (hosts/windows/enchant.rs). Nothing here lands a spell:
//! what a cast struck, cost and did is the server's.

pub mod aura;
pub mod cast;
pub mod flight;

use dfo_audio::cues::Cue;
use dfo_intent::{Intent, Place, Player, UiAsk, WorldView};
use dfo_net::gs_hosts::Mode;
use dfo_render::{Camera, SceneData};
use serde_json::Value;

use crate::hosts::combat::gs::GsHostsHere;

/// What the magic hosts read each frame beside the view.
#[derive(Clone, Debug, Default)]
pub struct MagicFeed {
    /// The spellbook's records as the online driver holds them (`rangeType`, `element`, `effects`, `index`); empty
    /// offline, where no cast goes up.
    pub book: Vec<Value>,
    /// The room's frame a cell's or a building's cast is told in (the online driver's); None in a dungeon.
    pub frame: Option<crate::online::CastFrame>,
    pub aura: aura::AuraFeed,
}

/// What a frame of the magic hosts asks of the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagicOut {
    pub mid: Vec<String>,
    pub intents: Vec<Intent>,
    pub cues: Vec<Cue>,
}

#[derive(Default)]
pub struct MagicHosts {
    pub feed: MagicFeed,
    pub cast: cast::CastDoor,
    pub flights: flight::Flights,
    pub aura: aura::AuraHost,
    pub out: MagicOut,
}

/// The world's mode as the game server's hosts read it.
pub fn mode_of(place: Option<&Place>) -> Mode {
    match place {
        Some(Place::Dungeon { .. }) => Mode::Dungeon,
        Some(Place::Interior { .. }) => Mode::Interior,
        Some(Place::Exterior { .. }) => Mode::Exterior,
        _ => Mode::Other,
    }
}

/// The book places of the releases the fight host asked for this frame (`magic cast <index>`).
pub fn releases(asked: &[Intent]) -> Vec<usize> {
    asked
        .iter()
        .filter_map(|i| match i {
            Intent::Ui(UiAsk { screen, verb, args }) if screen == "magic" && verb == "cast" => {
                args.first()?.parse().ok()
            }
            _ => None,
        })
        .collect()
}

impl MagicHosts {
    /// One frame at `now_ms`, `dt` s: each release asked flies from the camera's eye along its aim and goes up to the
    /// game server, the flights step against `scene`'s walls and the `ground`, what the server refused is said, and the
    /// wearers are gathered.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now_ms: f64,
        dt: f64,
        asked: &[Intent],
        view: &WorldView,
        player: Option<&Player>,
        scene: &SceneData,
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        cam: &Camera,
        gs: &mut GsHostsHere,
    ) -> &MagicOut {
        let mut out = MagicOut::default();
        let (eye, dir) = (cam.eye.map(f64::from), cam.forward().map(f64::from));
        self.flights.bake(&view.place, scene);
        let mode = mode_of(view.place.as_ref());
        for i in releases(asked) {
            if let Some(s) = player.and_then(|p| p.spells.get(i)) {
                self.flights.release(s.target, s.element, eye, dir);
            }
            self.cast.send(i, eye, dir, mode, self.feed.frame, &self.feed.book, gs);
        }
        self.flights.step(dt, ground);
        out.mid.extend(cast::told_lines(&gs.told.events));
        self.aura.step(now_ms / 1000.0, &self.feed.aura, eye, &mut out.intents);
        self.out = out;
        &self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::combat::ask;
    use dfo_intent::Spell;

    #[test]
    fn a_release_asked_flies_from_the_eye_and_offline_sends_nothing() {
        let mut h = MagicHosts::default();
        let mut gs = GsHostsHere::new(None, false);
        let spell = Spell { name: "Fireball".into(), target: 2, element: 0, ..Spell::default() };
        let player = Player { spells: vec![Spell::default(), spell], ..Player::default() };
        let asked = [ask("magic", "cast", vec!["1".into()]), ask("magic", "abort", vec![])];
        let cam = Camera::new(1.0);
        let out = h.step(
            0.0,
            0.016,
            &asked,
            &WorldView::default(),
            Some(&player),
            &SceneData::default(),
            &|_, _| None,
            &cam,
            &mut gs,
        );
        assert!(out.mid.is_empty() && out.intents.is_empty());
        assert_eq!(h.flights.missiles.len(), 1);
        assert_eq!(h.flights.missiles[0].element, 0);
    }

    #[test]
    fn releases_read_only_the_magic_cast_ask() {
        let asked = [ask("magic", "cast", vec!["4".into()]), ask("gs", "frame", vec!["1".into()]), Intent::Attack];
        assert_eq!(releases(&asked), [4]);
    }

    #[test]
    fn the_mode_follows_the_place() {
        assert_eq!(mode_of(None), Mode::Other);
        let p = Place::Exterior { px: 1, py: 1, region: String::new(), location: String::new() };
        assert_eq!(mode_of(Some(&p)), Mode::Exterior);
    }
}
