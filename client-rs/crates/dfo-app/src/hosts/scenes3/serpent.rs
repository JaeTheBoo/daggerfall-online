//! The sea serpent's fight as this screen shows it (src/scenes/serpentHost.js `frame`, `bar`): the attack's sound as it
//! is begun and its spray and sound as it lands, the turn of the fight said once, and the boss bar's attack row. The
//! display rules are dfo-hosts `sea::serpent`; the fight (its body, blows, coil, venom and wrecks) is dfo-events'
//! serpent law and the relay's cell, whose word the online driver hands in as a [`SerpentWord`].
//!
//! CLIENT-DECIDES in the JS: the blows judged against my ship and feet, the coil's hold and the maelstrom's pull. Here
//! none is judged; the server's word decides them.
//! Not drawn (no pass here): the body, the telegraphs, the maelstrom, the venom and the glob (`drawFrame`).

use std::collections::BTreeMap;

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::serpent::brain::attack_by_id;
use dfo_hosts::sea::serpent::{bar_attack, begun_cue, landed_cue, phase_line, BarAttack, Spray};

use super::{HostFrame, HostOut};

/// The cell's word of the fight (net/serpent/serpentLink.js `state`), scene points already placed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SerpentWord {
    pub day: f64,
    pub boss: String,
    /// The fight's turn (1..) and its name.
    pub phase: u32,
    pub phase_name: String,
    /// The attack in flight: its table id, its own number, when it lands (the fight's clock, ms) and where (scene x, z).
    pub attack: Option<(f64, f64, f64, [f64; 2])>,
    /// The head (scene x, z) and the sea's top.
    pub head: [f64; 2],
    pub sea_y: f64,
    /// Whether the attack is laid on my ship (the shape's meet, the server's).
    pub aimed: bool,
}

#[derive(Default)]
pub struct SerpentHost {
    /// The online driver's word, None while no serpent swims.
    pub word: Option<SerpentWord>,
    /// Each attack's first sight (the fight's clock), by its number.
    seen: BTreeMap<u64, f64>,
    landed: Vec<u64>,
    said_phase: Option<(f64, u32)>,
    /// This frame's sprays on the sea (no pass draws them yet).
    pub sprays: Vec<(Spray, [f64; 3])>,
}

fn play(c: dfo_hosts::sea::serpent::Cue) -> Cue {
    Cue::Play3d { clip: Clip::Key(format!("serpent:{}", c.sound)), pos: c.at, volume: c.vol, opts: Opts3d::default() }
}

impl SerpentHost {
    /// `frame()` at the fight's clock (the shared clock).
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        self.sprays.clear();
        let Some(w) = &self.word else {
            self.seen.clear();
            self.landed.clear();
            return;
        };
        let t = f.wall_ms;
        if w.phase > 1 && self.said_phase != Some((w.day, w.phase)) {
            self.said_phase = Some((w.day, w.phase));
            out.says.push(phase_line(&w.boss, &w.phase_name));
        }
        let Some((id, n, at, target)) = w.attack else { return };
        let Some(a) = attack_by_id(id) else { return };
        let k = n as u64;
        if let std::collections::btree_map::Entry::Vacant(e) = self.seen.entry(k) {
            e.insert(t);
            out.cues.extend(begun_cue(a, w.head, target, w.sea_y).map(play));
        }
        if t >= at && !self.landed.contains(&k) {
            self.landed.push(k);
            let p = [target[0], w.sea_y, target[1]];
            let (spray, cue) = landed_cue(a, p);
            self.sprays.extend(spray.map(|s| (s, p)));
            out.cues.extend(cue.map(play));
        }
        // the fight's last attacks remembered, no more
        while self.seen.len() > 16 {
            self.seen.pop_first();
        }
        if self.landed.len() > 16 {
            self.landed.remove(0);
        }
    }

    /// `bar().atk`: the attack row of the boss bar at `t`.
    pub fn bar_attack(&self, t: f64) -> Option<BarAttack> {
        let w = self.word.as_ref()?;
        let (id, n, at, _) = w.attack?;
        bar_attack(attack_by_id(id)?, at, self.seen.get(&(n as u64)).copied(), t, w.aimed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn an_attack_sounds_once_begun_and_once_landed_and_a_turn_is_said_once() {
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        h.word = Some(SerpentWord {
            day: 3.0,
            boss: "Sethrakul".into(),
            phase: 2,
            phase_name: "Wrath".into(),
            attack: Some((breach as f64, 7.0, 5000.0, [10.0, 20.0])),
            head: [0.0, 0.0],
            sea_y: 1.0,
            aimed: true,
        });
        h.frame(&frame_at(1000.0), &mut out);
        h.frame(&frame_at(2000.0), &mut out);
        assert_eq!(out.says, vec![phase_line("Sethrakul", "Wrath")]);
        assert_eq!(out.cues.len(), 1, "the bubbles once");
        assert!(h.bar_attack(2000.0).is_some_and(|b| b.aimed && b.t > 0.0));
        h.frame(&frame_at(5000.0), &mut out);
        h.frame(&frame_at(5100.0), &mut out);
        assert_eq!(out.cues.len(), 2, "the breach's landing once");
    }
}
