//! `src/net/peer/peerArrival.js`: a crowd met all at once is let onto the screen a few a frame, the nearest first.

use std::collections::HashSet;

use crate::js::jsmath::sq;
use crate::js::to_int32;

/// src/net/peer/peerArrival.js `ARRIVALS_A_FRAME`: the newcomers a frame lets onto the screen.
pub const ARRIVALS_A_FRAME: i32 = 8;

/// One peer of a frame's list: its id and where it stands in the scene (`at(peer)`), None with no place.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The peer's id.
    pub id: String,
    /// Its feet, [x, y, z], or None.
    pub at: Option<[f64; 3]>,
}

/// src/net/peer/peerArrival.js `createPeerArrival`: the door. `on` and `a_frame` are `PEER_ARRIVAL`'s switch and count.
#[derive(Clone, Debug)]
pub struct PeerArrival {
    here: HashSet<String>,
    /// `PEER_ARRIVAL.on`: the spreading's switch.
    pub on: bool,
    /// `PEER_ARRIVAL.aFrame`: the count a frame lets in.
    pub a_frame: f64,
}

impl Default for PeerArrival {
    fn default() -> Self {
        Self { here: HashSet::new(), on: true, a_frame: f64::from(ARRIVALS_A_FRAME) }
    }
}

/// A stable insertion sort that never panics on an inconsistent order (NaN distances compare equal, as JS's
/// comparator reads a NaN result as 0).
// shortcut: with NaN distances the order may differ from V8's TimSort; positions on the wire are finite.
pub(crate) fn stable_sort_by_key(v: &mut [(f64, usize)]) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v[j - 1].0 - v[j].0 > 0.0 {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
}

impl PeerArrival {
    /// A door with the default switch and count.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/peer/peerArrival.js `admit`: of the frame's `list`, those on the screen - every one let in before and the count of
    /// newcomers nearest `me` on the ground (a tie, or no place of mine, by the list's order). The ids left waiting
    /// are added to `gone`. Answers the ids drawn, in the list's order.
    pub fn admit(&mut self, list: &[Placed], me: Option<[f64; 3]>, gone: Option<&mut HashSet<String>>) -> Vec<String> {
        let all = || list.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
        if !self.on {
            self.here.clear();
            return all();
        }
        let mut late = Vec::new();
        let mut known = 0;
        for (i, p) in list.iter().enumerate() {
            if self.here.contains(&p.id) {
                known += 1;
            } else {
                late.push(i);
            }
        }
        if late.is_empty() && known == self.here.len() {
            return all();
        }
        let room = to_int32(self.a_frame).max(1) as usize;
        if late.len() <= room {
            let left = known != self.here.len();
            if left {
                self.here.clear();
                self.here.extend(list.iter().map(|p| p.id.clone()));
            } else {
                self.here.extend(late.iter().map(|&i| list[i].id.clone()));
            }
            return all();
        }
        let mut far: Vec<(f64, usize)> = late
            .iter()
            .map(|&i| {
                let d = match (me, list[i].at) {
                    (None, _) => 0.0,
                    (Some(m), Some(f)) => sq(f[0] - m[0]) + sq(f[2] - m[2]),
                    (Some(_), None) => f64::MAX,
                };
                (d, i)
            })
            .collect();
        stable_sort_by_key(&mut far);
        let now: HashSet<&str> = far.iter().take(room).map(|&(_, i)| list[i].id.as_str()).collect();
        let mut out = Vec::new();
        let mut gone = gone;
        for p in list {
            if self.here.contains(&p.id) || now.contains(p.id.as_str()) {
                out.push(p.id.clone());
            } else if let Some(g) = gone.as_deref_mut() {
                g.insert(p.id.clone());
            }
        }
        self.here = out.iter().cloned().collect();
        out
    }

    /// src/net/peer/peerArrival.js `size`: how many are on the screen by the last frame's word.
    pub fn size(&self) -> usize {
        self.here.len()
    }
}
