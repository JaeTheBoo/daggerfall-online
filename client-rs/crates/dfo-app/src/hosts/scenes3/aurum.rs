//! An Aurum coffer in a dungeon (src/scenes/aurumCacheHost.js `standAurumCache`): stood beside one of the level's
//! treasure piles (the cache's hash picks it, so every client stands it in one place), open where this week's note
//! holds its id, its press asking the account service once, and the service's answer said. The rules are
//! dfo-scenerules `top::aurum_cache_host` (AurumCoffer, the foot and the yaw) and dfo-netrest `side::aurum_cache`.
//! The service claims and pays; nothing here decides.
//!
//! Seams: the dungeon context stands it (the dungeon list's host calls [`AurumHost::stand`] with its piles and
//! collider); the week's note on the device and the coffer's model or picture are not stood here.

use dfo_audio::clips::sound::GOLD_PIECES;
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_netrest::side::aurum_cache::aurum_cache_spot_of;
use dfo_scenerules::scenes::top::aurum_cache_host::{
    aurum_cache_foot, aurum_coffer_yaw, AurumCoffer, AurumCollider, AurumPile, AurumPress,
};
use serde_json::Value;

use super::{ask, HostOut};

#[derive(Debug, Default)]
pub struct AurumHost {
    pub coffer: Option<AurumCoffer>,
    /// The service said no coffer stands again this session (`cache-closed`).
    closed: bool,
}

impl AurumHost {
    /// `standAurumCache(ctx, loc, piles)`: `id` the dungeon's place key, `kept` this week's opened ids; online and
    /// signed in (not a guest). Answers whether it stood; its line goes to `out`.
    pub fn stand(
        &mut self,
        id: Option<String>,
        piles: &[AurumPile],
        collider: &mut dyn AurumCollider,
        kept: &[String],
        signed_in: bool,
        out: &mut HostOut,
    ) -> bool {
        self.coffer = None;
        let Some(id) = id.filter(|_| signed_in && !self.closed) else { return false };
        let Some(foot) = aurum_cache_foot(piles, aurum_cache_spot_of(&id), collider) else { return false };
        let at: Vec<[f64; 3]> = piles.iter().map(|p| p.pos).collect();
        let c = AurumCoffer::new(id, foot, kept, aurum_coffer_yaw(&at, foot));
        out.says.extend(c.stood_line());
        self.coffer = Some(c);
        true
    }

    /// The coffer's press (`press(key)`): the claim asked of the service once.
    pub fn press(&mut self, key: &str, out: &mut HostOut) -> bool {
        let Some(c) = self.coffer.as_mut() else { return false };
        match c.press(key) {
            AurumPress::NotMine => return false,
            AurumPress::Say(line) => out.says.push(line),
            AurumPress::Waiting => {}
            AurumPress::Ask => out.intents.push(ask("aurum", "claim", vec![c.id.clone()])),
        }
        true
    }

    /// The service's answer to the claim.
    pub fn answer(&mut self, r: &Value, out: &mut HostOut) {
        let Some(c) = self.coffer.as_mut() else { return };
        let refusal = |e: Option<&str>| dfo_net::account::account_refusal_text(e.unwrap_or("server")).to_owned();
        let a = c.answer(r, &refusal);
        out.says.extend(a.say.or(a.late_say));
        if a.chime {
            let pos = [c.foot[0], c.foot[1] + 0.3, c.foot[2]];
            let opts = Opts3d { max_distance: Some(16.0), ..Opts3d::default() };
            out.cues.push(Cue::Play3d { clip: Clip::Index(GOLD_PIECES as u32), pos, volume: 1.0, opts });
        }
        if a.keep {
            out.intents.push(ask("aurum", "kept", vec![c.id.clone()]));
        }
        self.closed |= a.closed;
        if a.take_away {
            self.coffer = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scenerules::scenes::top::aurum_cache_host::{Aabb, AURUM_CACHE_KEY};
    use serde_json::json;

    struct Open;
    impl AurumCollider for Open {
        fn other_boxes(&mut self) -> Vec<Aabb> {
            Vec::new()
        }
        fn raycast_hit(&mut self, from: [f64; 3], _dir: [f64; 3], max: f64) -> Option<(String, f64)> {
            // the floor under the pile, nothing else
            (from[1] > 0.0 && from[1] <= max).then(|| ("dungeon".to_owned(), from[1]))
        }
        fn raycast_mesh(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
            // a flat floor at y 0 and no walls
            if dir[1] < 0.0 && from[1] >= 0.0 && from[1] <= max {
                from[1]
            } else {
                f64::INFINITY
            }
        }
    }

    #[test]
    fn a_shut_coffer_is_claimed_once_and_its_find_said() {
        let mut h = AurumHost::default();
        let mut out = HostOut::default();
        let piles = [AurumPile { pos: [0.0, 0.0, 0.0], law_half: [0.3, 0.3], is_fixed: false }];
        assert!(h.stand(Some("d:1".into()), &piles, &mut Open, &[], true, &mut out));
        assert_eq!(out.says.len(), 1, "a shut coffer is announced");
        assert!(h.press(AURUM_CACHE_KEY, &mut out));
        assert!(h.press(AURUM_CACHE_KEY, &mut out));
        assert_eq!(out.intents.iter().filter(|i| **i == ask("aurum", "claim", vec!["d:1".into()])).count(), 1);
        h.answer(&json!({ "ok": true, "data": { "aurum": 5 } }), &mut out);
        assert!(h.coffer.as_ref().unwrap().open);
        assert_eq!(out.cues.len(), 1);
    }
}
