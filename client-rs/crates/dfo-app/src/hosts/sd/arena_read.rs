//! The arena read's beats (src/scenes/superDungeon/sdArenaRead.js createSdBeats): the fight's turns - its wake, the
//! Dragon Break, the Last Moment, the Hour's last minute, its fall - each said once as it happens. The JS lays each on
//! the Hour's title card (src/ui/superDungeon/sdTitleCard.js); this client has no such card yet, so the card's words go
//! over the middle of the screen as the voice's turn.
//!
//! The ground view (world.js: sdPerilAt over my feet, then dfo-rulesl `sd_shapes::sd_ground_model`) is [`ground_view`],
//! held for a ground view this client does not draw yet.

use dfo_events::super_dungeon::fight::SdFightState;
use dfo_events::super_dungeon::remnant::SD_PILLAR_OVER_Y;
use dfo_events::super_dungeon::strike::{sd_pool_under, SdBrassPool};
use dfo_hosts::halls::sd_arena_read::{sd_peril_at, Beat, SdBeats};
use dfo_rulesl::sd_shapes::sd_ground_model;
use dfo_ui_world::gate::GroundView;

/// The beats' memory and the last card said.
#[derive(Default)]
pub struct ArenaRead {
    beats: SdBeats,
    said: Option<(&'static str, u64)>,
}

/// A card's words as one line: its title, then its words under it.
pub fn beat_line(b: &Beat) -> String {
    let main = format!("{} - {}", b.text.kicker, b.text.main);
    if b.text.sub.is_empty() {
        main
    } else {
        format!("{main}. {}", b.text.sub)
    }
}

/// world.js's arena read: a blow still to land on my feet (`at`, the arena's x, y over the floor, z; None while dead)
/// and the burning brass under them, in its element.
pub fn ground_view(
    s: &SdFightState,
    t: f64,
    at: Option<[f64; 3]>,
    yaw: f64,
    pools: &[SdBrassPool],
) -> Option<GroundView> {
    let peril = at.and_then(|[x, y, z]| sd_peril_at(Some(s), t, x, z, Some(yaw), y >= SD_PILLAR_OVER_Y));
    let pool = at.and_then(|[x, _, z]| sd_pool_under(pools, x, z, t));
    sd_ground_model(pool.is_some(), pool.and_then(|p| p.el.as_deref()), t, peril.as_ref())
}

impl ArenaRead {
    /// One frame at `t` of the fight `s`: the card that turned up this frame, as a line.
    pub fn frame(&mut self, s: &SdFightState, t: f64) -> Option<String> {
        let b = self.beats.frame(Some(s), t)?;
        let key = (b.kind, b.at.to_bits());
        (self.said != Some(key)).then(|| {
            self.said = Some(key);
            beat_line(b)
        })
    }

    pub fn leave(&mut self) {
        self.beats.leave();
        self.said = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::sd_fight_empty;

    #[test]
    fn a_wake_is_said_once_as_it_happens() {
        let mut r = ArenaRead::default();
        let mut s = sd_fight_empty();
        s.fi = 1.0;
        s.op = 1000.0;
        assert_eq!(r.frame(&s, 0.0), None, "first seen: taken as it stands");
        let line = r.frame(&s, 1100.0).expect("its wake");
        assert!(line.starts_with("The Shattered Hour - The Brass Remnant"), "{line}");
        assert_eq!(r.frame(&s, 1200.0), None, "said once");
    }

    #[test]
    fn the_brass_under_my_feet_shows_on_the_ground_view() {
        let s = sd_fight_empty();
        let pool = SdBrassPool { x: 0.0, z: 0.0, r: 2.0, from: 0.0, until: 5000.0, pct: 0.1, base: 1.0, el: None };
        assert!(ground_view(&s, 100.0, Some([0.5, 0.0, 0.5]), 0.0, std::slice::from_ref(&pool)).is_some());
        assert!(ground_view(&s, 100.0, None, 0.0, &[pool]).is_none(), "dead: nothing shows");
    }
}
