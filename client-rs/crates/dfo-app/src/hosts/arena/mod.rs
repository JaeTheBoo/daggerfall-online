//! The arena's scene on this client (src/scenes/arena/arenaBouts.js, scenes/arena/arenaOnline.js goTo): the bout I
//! joined in the hall's book mirrored from its floor room's words, and its HUD's model.
// shortcut: the floor's scene (worldModes.js enterArenaFloor: the sand, the stands, the puppets and their blows) is
// not stood or drawn, and the relay's own fighters are billed by no name draw.

pub mod draw;
pub mod relay_bout;

use dfo_arena::arena::scenes::HudModel;
use dfo_arena::duel::arena_law::ArenaOut;
use relay_bout::{RelayAsk, RelayBout};
use serde_json::Value;

/// What a frame of the arena asks of the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaFrame {
    /// What the relay struck me for this frame (the pain cry's), and the health it set.
    pub struck: f64,
    pub my_health: Option<(f64, f64)>,
    /// The Herald's and the stands' cue names (arenaSound.js), with their volumes.
    pub cues: Vec<(String, f64)>,
}

#[derive(Default)]
pub struct ArenaHost {
    pub bout: Option<RelayBout>,
    /// The HUD's model now, None with no bout or one done.
    pub hud: Option<HudModel>,
    /// The stands' presses as last drawn.
    pub hit: Option<draw::StandsHit>,
}

impl ArenaHost {
    /// The stands' press `dir` (1 cheer, -1 boo), `send` asking the relay: the crowd's cue names, None refused.
    pub fn shout(&mut self, dir: i64, now: f64, send: &mut dyn FnMut(i64) -> bool) -> Option<Vec<(String, f64)>> {
        let cues = self.bout.as_mut()?.cheer(dir, now, send)?;
        Some(cues.into_iter().map(|c| (c.s, c.v)).collect())
    }

    /// One frame at `now`: `joined` the book's bout (its id and whether I fight), `words` the floor room's arena words,
    /// `me` my health and whole.
    pub fn step(
        &mut self,
        now: f64,
        joined: Option<(&str, bool)>,
        words: &[Value],
        me: Option<(f64, f64)>,
    ) -> ArenaFrame {
        let mut out = ArenaFrame::default();
        match joined {
            Some((o, _)) if self.bout.as_ref().is_some_and(|b| b.ask.o == o) => {}
            Some((o, _)) => self.bout = Some(RelayBout::start(RelayAsk { o: o.to_owned(), ..RelayAsk::default() })),
            None => self.bout = None,
        }
        let Some(b) = self.bout.as_mut() else {
            self.hud = None;
            return out;
        };
        let names = |_: i64, _: i64| None;
        for w in words {
            let Ok(w) = serde_json::from_value::<ArenaOut>(w.clone()) else { continue };
            let Some(h) = b.word(&w, now, me, &names) else { continue };
            out.struck += h.struck.unwrap_or(0.0);
            out.my_health = h.my_health.or(out.my_health);
            out.cues.extend(h.cues.into_iter().map(|c| (c.s, c.v)));
        }
        self.hud = b.hud(now, None);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bout_stands_while_the_book_holds_it_and_goes_with_it() {
        let mut h = ArenaHost::default();
        h.step(0.0, Some(("b1", true)), &[], None);
        assert_eq!(h.bout.as_ref().map(|b| b.ask.o.as_str()), Some("b1"));
        let hp = serde_json::json!({ "k": "hp", "h": [["p1", 50, 100]] });
        assert_eq!(h.step(1.0, Some(("b1", true)), &[hp], Some((40.0, 40.0))).struck, 0.0, "no state yet");
        h.step(2.0, None, &[], None);
        assert!(h.bout.is_none() && h.hud.is_none());
    }
}
