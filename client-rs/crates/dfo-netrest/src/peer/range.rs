//! `src/net/peer/peerRange.js`: which players a screen draws - those within the chosen range on the ground, kept a
//! little past it once drawn, and every party mate wherever they stand.

use std::collections::HashSet;

use super::arrival::{PeerArrival, Placed};
use crate::js::jsmath::sq;

/// src/net/peer/peerRange.js `PEER_RANGE_TIERS`: the Other players card's choices in metres (0: everyone the relay sends).
pub const PEER_RANGE_TIERS: [f64; 4] = [150.0, 300.0, 600.0, 0.0];
/// src/net/peer/peerRange.js `PEER_RANGE_DEFAULT`.
pub const PEER_RANGE_DEFAULT: f64 = 300.0;
/// src/net/peer/peerRange.js `PEER_RANGE_HOLD`: a drawn player is kept until this many times the range away.
pub const PEER_RANGE_HOLD: f64 = 1.1;

/// src/net/peer/peerRange.js `peerRangeOf`: the range a stored choice stands for - one of the tiers, else the default. `v` is
/// None for anything that is not a number (`includes` is strict).
pub fn peer_range_of(v: Option<f64>) -> f64 {
    v.filter(|x| PEER_RANGE_TIERS.contains(x)).unwrap_or(PEER_RANGE_DEFAULT)
}

/// src/net/peer/peerRange.js `rangeDrawn`: the ids within `range` of `me` on the ground (one in `was` within `range * hold`),
/// and every one `mate` answers for. No range or no `me` draws every one; a peer with no place is drawn only as a mate.
pub fn range_drawn(
    peers: &[Placed],
    me: Option<[f64; 3]>,
    range: f64,
    mate: &dyn Fn(&str) -> bool,
    was: Option<&HashSet<String>>,
    hold: f64,
) -> HashSet<String> {
    let mut out = HashSet::new();
    let Some(me) = me.filter(|_| range > 0.0) else {
        out.extend(peers.iter().map(|p| p.id.clone()));
        return out;
    };
    let near = range * range;
    let kept = range * hold * range * hold;
    for p in peers {
        if let Some(f) = p.at {
            let d = sq(f[0] - me[0]) + sq(f[2] - me[2]);
            if d <= if was.is_some_and(|w| w.contains(&p.id)) { kept } else { near } {
                out.insert(p.id.clone());
                continue;
            }
        }
        if mate(&p.id) {
            out.insert(p.id.clone());
        }
    }
    out
}

/// src/net/peer/peerRange.js `createPeerRange`: the host's range, with the arrival door behind it.
#[derive(Clone, Debug, Default)]
pub struct PeerRange {
    held: HashSet<String>,
    gone: HashSet<String>,
    live: bool,
    /// The newcomers' door the cut passes its peers through.
    pub arrival: PeerArrival,
}

impl PeerRange {
    /// A range that has cut nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/peer/peerRange.js `cut`: the ids drawn this frame, in the list's order. Off (`on` false: the travel view), with no
    /// range or no place of mine, every peer (through the door) and the held set forgotten.
    pub fn cut(
        &mut self,
        peers: &[Placed],
        on: bool,
        me: Option<[f64; 3]>,
        range: f64,
        mate: &dyn Fn(&str) -> bool,
    ) -> Vec<String> {
        self.gone.clear();
        self.live = on && range > 0.0 && me.is_some();
        if !self.live {
            self.held.clear();
            return self.arrival.admit(peers, me, Some(&mut self.gone));
        }
        self.held = range_drawn(peers, me, range, mate, Some(&self.held), PEER_RANGE_HOLD);
        if self.held.len() == peers.len() {
            return self.arrival.admit(peers, me, Some(&mut self.gone));
        }
        let mut drawn = Vec::new();
        for p in peers {
            if self.held.contains(&p.id) {
                drawn.push(p.clone());
            } else {
                self.gone.insert(p.id.clone());
            }
        }
        self.arrival.admit(&drawn, me, Some(&mut self.gone))
    }

    /// src/net/peer/peerRange.js `shows`: false only for a player the last cut left out (for distance, or waiting at the door).
    pub fn shows(&self, id: &str) -> bool {
        !self.gone.contains(id)
    }

    /// src/net/peer/peerRange.js `held`: the ids drawn by the last live cut.
    pub fn held(&self) -> &HashSet<String> {
        &self.held
    }

    /// src/net/peer/peerRange.js `live`: whether the last cut was live.
    pub fn live(&self) -> bool {
        self.live
    }
}
