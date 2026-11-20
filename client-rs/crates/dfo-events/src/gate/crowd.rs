//! Who of a crowd of other players is drawn: `src/net/gate/gateCrowd.js`. `GateCrowd` is `createGateCrowd`; its
//! `cuts_peer` answers what the JS's module-level `crowdCutsPeer` reads off the page's one crowd.

use std::collections::HashSet;

use dfo_motor::jsmath;

/// The Other players card's choices: how many are drawn at once (0 everyone).
pub const GATE_CROWD_TIERS: [f64; 3] = [0.0, 12.0, 24.0];
pub const GATE_CROWD_DEFAULT: f64 = 0.0;
/// A player drawn keeps their place against one who is not until that one stands this much nearer (m).
pub const GATE_CROWD_HOLD_M: f64 = 4.0;

/// `gateCrowdMax`: the count a stored choice stands for.
pub fn gate_crowd_max(v: f64) -> f64 {
    if GATE_CROWD_TIERS.contains(&v) {
        v
    } else {
        GATE_CROWD_DEFAULT
    }
}

/// One peer: its id and where it stands, [x, y, z].
#[derive(Debug, Clone, PartialEq)]
pub struct Peer {
    pub id: String,
    pub at: [f64; 3],
}

/// `crowdDrawn`: the ids drawn, in the order they were drawn. `was` the ids drawn last frame.
pub fn crowd_drawn(
    peers: &[Peer],
    me: [f64; 3],
    max: f64,
    mate: &dyn Fn(&str) -> bool,
    was: Option<&HashSet<String>>,
    hold: f64,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if !(max > 0.0) || peers.len() as f64 <= max {
        for p in peers {
            if !out.contains(&p.id) {
                out.push(p.id.clone());
            }
        }
        return out;
    }
    let mut rest: Vec<(&str, f64)> = Vec::new();
    for p in peers {
        if mate(&p.id) {
            if !out.contains(&p.id) {
                out.push(p.id.clone());
            }
            continue;
        }
        let held = if was.is_some_and(|w| w.contains(&p.id)) { hold } else { 0.0 };
        rest.push((&p.id, jsmath::hypot2(p.at[0] - me[0], p.at[2] - me[2]) - held));
    }
    rest.sort_by(|a, b| {
        let d = a.1 - b.1;
        if d != 0.0 && !d.is_nan() {
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        } else {
            a.0.cmp(b.0)
        }
    });
    for (id, _) in rest {
        if out.len() as f64 >= max {
            break;
        }
        if !out.iter().any(|o| o == id) {
            out.push(id.to_string());
        }
    }
    out
}

/// `crowdKept`: the players the count never cuts - my party, the ones named, and every id of `lists`.
pub fn crowd_kept(party: &[String], ones: &[Option<String>], lists: &[&[String]]) -> HashSet<String> {
    let mut kept: HashSet<String> = party.iter().cloned().collect();
    kept.extend(ones.iter().flatten().cloned());
    for l in lists {
        kept.extend(l.iter().cloned());
    }
    kept
}

/// `createGateCrowd`: the host's crowd, its held places kept frame to frame.
#[derive(Debug, Clone, Default)]
pub struct GateCrowd {
    held: HashSet<String>,
    gone: HashSet<String>,
}
impl GateCrowd {
    pub fn new() -> Self {
        Self::default()
    }
    /// `cut`: the peers drawn this frame (all of them where the count does not cut, `on` false).
    pub fn cut<'a>(
        &mut self,
        peers: &'a [Peer],
        on: bool,
        me: [f64; 3],
        max: f64,
        mate: &dyn Fn(&str) -> bool,
    ) -> Vec<&'a Peer> {
        self.gone.clear();
        if !on {
            self.held.clear();
            return peers.iter().collect();
        }
        let now: HashSet<String> =
            crowd_drawn(peers, me, max, mate, Some(&self.held), GATE_CROWD_HOLD_M).into_iter().collect();
        self.held = now;
        if self.held.len() == peers.len() {
            return peers.iter().collect();
        }
        let mut drawn = Vec::new();
        for p in peers {
            if self.held.contains(&p.id) {
                drawn.push(p);
            } else {
                self.gone.insert(p.id.clone());
            }
        }
        drawn
    }
    /// `shows`: false only for a player the last cut left out by the count.
    pub fn shows(&self, id: &str) -> bool {
        !self.gone.contains(id)
    }
    /// `crowdCutsPeer`.
    pub fn cuts_peer(&self, id: &str) -> bool {
        self.gone.contains(id)
    }
    /// The ids drawn by the last cut.
    pub fn held(&self) -> &HashSet<String> {
        &self.held
    }
}

/// `crowdKinHidden`: is a foe record one of a cut player's own? `owner` its puppet's peer, `mine` whether it is on me,
/// `kin` whether it is a revenant, a band's follower or a companion.
pub fn crowd_kin_hidden(crowd: Option<&GateCrowd>, owner: Option<&str>, mine: bool, kin: bool) -> bool {
    match (crowd, owner) {
        (Some(c), Some(o)) => !mine && kin && c.cuts_peer(o),
        _ => false,
    }
}
