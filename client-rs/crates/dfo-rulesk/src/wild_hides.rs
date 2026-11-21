//! The maps' law for players in and near the open zone (`src/scenes/world.js` `wildHidesPlayer`, the host's `wildHides`
//! that `src/scenes/regionChaseHost.js` and `src/scenes/travelViewMarks.js` ask of each mark): only my party and my
//! guild are seen there. The zone's mask and near band are dfo-arena's (`src/systems/wild/wildZone.js` `wildNear`), the
//! Veil's box `src/world/ethericSea.js` `inEther`. The closure lives inside world.js and is not exported, so it has no
//! JS fixture; its truth table is held by the unit tests below.

use dfo_arena::wild::ether::in_ether;
use dfo_arena::wild::mask::{wild_near, WildMask};

/// What the host reads for one mark.
#[derive(Clone, Copy, Debug, Default)]
pub struct WildHideAsk<'a> {
    /// The mark is of my party.
    pub party: bool,
    /// The mark's kin is `guild` (`travellerKin`).
    pub guild: bool,
    /// The world is an online session's.
    pub online: bool,
    /// I stand in the zone (`wildHere()`), or outdoors at a point of it or its near band.
    pub mine: bool,
    /// A map row's own pixel, when the mark is one.
    pub pixel: Option<(f64, f64)>,
    /// The Etheric Sea stands in this world.
    pub ether_sea: bool,
    /// The zone's mask, once loaded.
    pub mask: Option<&'a WildMask>,
    /// The player's world point lies in the zone or its near band (`wildAtWire(wire, true)`).
    pub wire_near: bool,
}

/// `wildHidesPlayer({ kin, wire, pixel, party })`: whether the map hides this player.
pub fn wild_hides_player(q: &WildHideAsk) -> bool {
    if q.party || q.guild || !q.online {
        return false;
    }
    if q.mine {
        return true;
    }
    if let Some((x, y)) = q.pixel {
        return (q.ether_sea && in_ether(x, y)) || wild_near(q.mask, x, y);
    }
    q.wire_near
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn party_guild_and_offline_are_seen() {
        let all = WildHideAsk { online: true, mine: true, wire_near: true, ..Default::default() };
        assert!(wild_hides_player(&all));
        assert!(!wild_hides_player(&WildHideAsk { party: true, ..all }));
        assert!(!wild_hides_player(&WildHideAsk { guild: true, ..all }));
        assert!(!wild_hides_player(&WildHideAsk { online: false, ..all }));
    }

    #[test]
    fn a_map_row_reads_its_pixel_not_the_wire() {
        let q = WildHideAsk { online: true, wire_near: true, pixel: Some((0.0, 0.0)), ..Default::default() };
        // no mask and no sea: a row far from all of it is seen, whatever the wire says
        assert!(!wild_hides_player(&q));
        assert!(wild_hides_player(&WildHideAsk { pixel: None, ..q }));
        assert!(!wild_hides_player(&WildHideAsk { pixel: None, wire_near: false, ..q }));
    }

    #[test]
    fn past_the_veil_hides_where_the_sea_stands() {
        let (x0, _, y0, _) = dfo_arena::wild::ether::ETHER_BOX;
        let q = WildHideAsk { online: true, pixel: Some((x0, y0)), ..Default::default() };
        assert!(!wild_hides_player(&q));
        assert!(wild_hides_player(&WildHideAsk { ether_sea: true, ..q }));
    }
}
