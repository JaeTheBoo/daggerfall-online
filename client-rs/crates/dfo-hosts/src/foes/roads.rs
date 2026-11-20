//! The living world's parties on the roads, as they are drawn (livingWorld/livingRoads.js): a party's map mark and its
//! label, the shared night camps and the lanes parties keep on a road. These are drawing laws: no party's timeline
//! moves. Where a party is, who walks in it, its team and its file span are dfo-society's (lw_trips, lw_wagons).

use std::collections::HashMap;

/// What a party's label reads off its trip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabelTrip<'a> {
    /// The leader's job (the trip's kind).
    pub kind: &'a str,
    /// How many walk in it.
    pub n: usize,
    /// The town it is bound for.
    pub to: Option<&'a str>,
    /// The company walking it.
    pub company: Option<&'a str>,
    pub robbed: bool,
    pub wild: bool,
    pub market: bool,
}

/// partyLabel: a party's mark's label, by what it is and where it is bound; beset, by what besets it. `home` names it
/// where it is bound nowhere.
pub fn party_label(t: &LabelTrip, home: &str, beset: &str) -> String {
    let to = t.to.unwrap_or("");
    let many = t.n > 1;
    let bound = match t.kind {
        "carter" => "Farmer",
        "hunter" => "Hunter",
        "patrol" => "Patrol",
        "noble" => "Procession",
        "minstrel" => "Minstrel",
        "merchant" => "Caravan",
        "pilgrim" if many => "Pilgrims",
        "pilgrim" => "Pilgrim",
        "courier" => "Courier",
        "adventurer" if many => "Adventurers",
        "adventurer" => "Adventurer",
        _ if many => "Travellers",
        _ => "Pedlar",
    };
    if let Some(c) = t.company {
        return match (beset.is_empty(), to.is_empty()) {
            (false, _) => format!("{c} beset by {beset}"),
            (true, false) => format!("{c}, to {to}"),
            (true, true) => c.to_string(),
        };
    }
    if !beset.is_empty() {
        return format!("{bound} beset by {beset}");
    }
    if t.robbed {
        return if to.is_empty() { format!("{bound} (robbed)") } else { format!("{bound} to {to} (robbed)") };
    }
    if t.wild {
        return format!("{bound} in the wild");
    }
    if t.market && !to.is_empty() {
        return format!("{bound} to {to}'s market");
    }
    match (to.is_empty(), home.is_empty()) {
        (false, _) => format!("{bound} to {to}"),
        (true, false) => format!("{bound} of {home}"),
        _ => bound.to_string(),
    }
}

/// The mark's kind word (the map's icon pick): a caravan for a merchant's party, a fight while it is beset.
pub fn party_mark_kind(merchant: bool, beset: bool) -> String {
    format!("{}{}", if merchant { "wayfarer caravan" } else { "wayfarer" }, if beset { " fight" } else { "" })
}

/// The picture the fallen lie as: the human corpse (MobileTypes row 128's), whatever their trade.
pub fn fallen_look() -> Option<dfo_render::TexKey> {
    crate::marks::corpse_texture(128)
}

/// Two camps of a night this near (native units, 60 m) are one camp, round the earlier party's fire.
pub const CAMP_SHARE_N: f64 = 2400.0;
/// A party walking with another one way keeps this much farther right (native, 3 m).
pub const ABREAST_N: f64 = 120.0;
/// Two files this near along the road (native, 2 m) walk abreast.
pub const ABREAST_GAP_N: f64 = 80.0;
/// Past the gap, a file eases back into one lane over this far along, and half of it across (native, 6 m).
pub const ABREAST_EASE_N: f64 = 240.0;
/// wagons.js LANE_N: a party walks this far right of the road's middle (native).
pub const LANE_N: f64 = 80.0;

/// A camped party, for the shared camps.
#[derive(Clone, Debug, PartialEq)]
pub struct Camped<'a> {
    pub id: &'a str,
    pub x: f64,
    pub z: f64,
    /// It is halted at its camp (a party not halted keeps the fire lit).
    pub halt: bool,
    /// The members standing (or the whole party).
    pub people: usize,
    /// Its team's wagons and pack horses (teamOf).
    pub teams: u32,
    /// campTurn of its trip.
    pub turn: f64,
}

/// One party's place in its shared camp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampSeat {
    pub x: f64,
    pub z: f64,
    /// Its first person's place in the camp's ring, and the ring's size.
    pub i0: usize,
    pub n: usize,
    /// It is the camp's first party (the fire is its).
    pub first: bool,
    pub lit: bool,
    /// Its first team's slot in the camp's park, the park's size, and the park's turn (the first party's).
    pub k0: u32,
    pub teams: u32,
    pub turn: f64,
}

/// campGroups: the night's camps within CAMP_SHARE_N of one another (chained) are one camp, at the earliest party's
/// (by trip id) place, its people one ring and its teams one park, in id order.
pub fn camp_groups(camped: &[Camped]) -> HashMap<String, CampSeat> {
    let mut list: Vec<&Camped> = camped.iter().collect();
    list.sort_by(|a, b| a.id.cmp(b.id));
    let mut out = HashMap::new();
    let mut done = vec![false; list.len()];
    for p in 0..list.len() {
        if done[p] {
            continue;
        }
        let mut group = vec![p];
        done[p] = true;
        let mut i = 0;
        while i < group.len() {
            let g = list[group[i]];
            for q in 0..list.len() {
                if !done[q] && (list[q].x - g.x).hypot(list[q].z - g.z) <= CAMP_SHARE_N {
                    group.push(q);
                    done[q] = true;
                }
            }
            i += 1;
        }
        let first = list[p];
        let n = group.iter().map(|&g| list[g].people).sum();
        let lit = group.iter().any(|&g| !list[g].halt);
        let teams = group.iter().map(|&g| list[g].teams).sum();
        let (mut i0, mut k0) = (0, 0);
        for (gi, &g) in group.iter().enumerate() {
            let e = list[g];
            let seat = CampSeat { x: first.x, z: first.z, i0, n, first: gi == 0, lit, k0, teams, turn: first.turn };
            out.insert(e.id.to_string(), seat);
            i0 += e.people;
            k0 += e.teams;
        }
    }
    out
}

/// A party walking on the road, for its lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Walking<'a> {
    pub id: &'a str,
    pub pace: f64,
    /// Its place on the road's middle (laneAt with no side) and the way it faces (turned about when going home).
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    /// fileSpan: how far its file runs ahead of its place and behind it (native).
    pub ahead: f64,
    pub behind: f64,
}

/// roadLanes: each walking party's side off the road's middle (native): LANE_N, and ABREAST_N more, eased, for the
/// party that steps out beside another walking its way (the faster; at one pace, the later trip).
pub fn road_lanes(walking: &[Walking]) -> HashMap<String, f64> {
    let dirs: Vec<(f64, f64)> = walking.iter().map(|w| (w.yaw.sin(), w.yaw.cos())).collect();
    let mut out = HashMap::new();
    for (ai, a) in walking.iter().enumerate() {
        let (afx, afz) = dirs[ai];
        let mut k: f64 = 0.0;
        for (bi, b) in walking.iter().enumerate() {
            if bi == ai {
                continue;
            }
            let steps = a.pace > b.pace || (a.pace == b.pace && a.id > b.id);
            if !steps {
                continue;
            }
            let (bfx, bfz) = dirs[bi];
            let same = afx * bfx + afz * bfz;
            if same <= 0.0 {
                continue;
            }
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let along = dx * afx + dz * afz;
            let across = (dx * afz - dz * afx).abs();
            let gap = (along - b.behind - a.ahead).max(-a.behind - (along + b.ahead));
            let w_along = ((ABREAST_GAP_N + ABREAST_EASE_N - gap) / ABREAST_EASE_N).clamp(0.0, 1.0);
            let w_across = ((ABREAST_GAP_N + ABREAST_EASE_N / 2.0 - across) / (ABREAST_EASE_N / 2.0)).clamp(0.0, 1.0);
            k = k.max(w_along * w_across * (same * 2.0).min(1.0));
        }
        out.insert(a.id.to_string(), LANE_N + ABREAST_N * k);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t<'a>(kind: &'a str, n: usize, to: Option<&'a str>) -> LabelTrip<'a> {
        LabelTrip { kind, n, to, ..Default::default() }
    }

    // Pinned from Node runs of livingRoads.js partyLabel.
    #[test]
    fn labels() {
        assert_eq!(party_label(&t("merchant", 2, Some("Daggerfall")), "", ""), "Caravan to Daggerfall");
        assert_eq!(party_label(&t("pilgrim", 2, None), "Wayrest", ""), "Pilgrims of Wayrest");
        assert_eq!(party_label(&t("pilgrim", 1, None), "", ""), "Pilgrim");
        assert_eq!(party_label(&t("adventurer", 1, Some("Sentinel")), "", "Orcs"), "Adventurer beset by Orcs");
        let robbed = LabelTrip { robbed: true, ..t("courier", 1, Some("Sentinel")) };
        assert_eq!(party_label(&robbed, "", ""), "Courier to Sentinel (robbed)");
        assert_eq!(party_label(&LabelTrip { robbed: true, ..t("pedlar", 1, None) }, "", ""), "Pedlar (robbed)");
        assert_eq!(party_label(&LabelTrip { wild: true, ..t("hunter", 1, None) }, "", ""), "Hunter in the wild");
        let market = LabelTrip { market: true, ..t("carter", 1, Some("Anticlere")) };
        assert_eq!(party_label(&market, "", ""), "Farmer to Anticlere's market");
        let co = LabelTrip { company: Some("The Gilded Hand"), ..t("noble", 3, Some("Shornhelm")) };
        assert_eq!(party_label(&co, "", ""), "The Gilded Hand, to Shornhelm");
        let co2 = LabelTrip { company: Some("The Gilded Hand"), ..t("noble", 1, None) };
        assert_eq!(party_label(&co2, "", "Bandits"), "The Gilded Hand beset by Bandits");
        assert_eq!(party_label(&t("minstrel", 2, None), "Wayrest", ""), "Minstrel of Wayrest");
        assert_eq!(party_label(&t("weaver", 2, None), "", ""), "Travellers");
        assert_eq!(party_label(&t("weaver", 1, None), "Ykalon", ""), "Pedlar of Ykalon");
        assert_eq!(party_mark_kind(true, true), "wayfarer caravan fight");
        assert_eq!(party_mark_kind(false, false), "wayfarer");
    }

    // Pinned from a Node run of campGroups (b chains c into a's camp; d camps alone).
    #[test]
    fn camps() {
        let c = |id, x, z, halt, people, teams, turn| Camped { id, x, z, halt, people, teams, turn };
        let g = camp_groups(&[
            c("b:1", 1000.0, 0.0, true, 3, 1, 0.38),
            c("a:1", 0.0, 0.0, true, 2, 1, 1.5),
            c("c:1", 3300.0, 0.0, false, 1, 0, 0.1),
            c("d:1", 9000.0, 9000.0, true, 2, 1, 4.78),
        ]);
        let s = |x, z, i0, n, first, lit, k0, teams, turn| CampSeat { x, z, i0, n, first, lit, k0, teams, turn };
        assert_eq!(g["a:1"], s(0.0, 0.0, 0, 6, true, true, 0, 2, 1.5));
        assert_eq!(g["b:1"], s(0.0, 0.0, 2, 6, false, true, 1, 2, 1.5));
        assert_eq!(g["c:1"], s(0.0, 0.0, 5, 6, false, true, 2, 2, 1.5));
        assert_eq!(g["d:1"], s(9000.0, 9000.0, 0, 2, true, false, 0, 1, 4.78));
    }

    // Pinned from a Node run of roadLanes on a straight way north (fileSpan of pilgrims: none ahead, 72 a member behind).
    #[test]
    fn lanes() {
        let w = |id, pace, z, yaw, behind| Walking { id, pace, x: 0.0, z, yaw, ahead: 0.0, behind };
        let pi = std::f64::consts::PI;
        let l = road_lanes(&[
            w("a", 1.0, 1000.0, 0.0, 72.0),
            w("b", 2.0, 1100.0, 0.0, 0.0),
            w("c", 2.0, 1000.0, pi, 0.0),
            w("d", 1.0, 1500.0, 0.0, 144.0),
        ]);
        assert_eq!((l["a"], l["c"], l["d"]), (80.0, 80.0, 80.0));
        assert!((l["b"] - 190.0).abs() < 1e-9, "{}", l["b"]);
    }
}
