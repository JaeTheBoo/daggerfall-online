//! The Imperial City's plan as the held town map inks it (src/ui/town/imperialSheet.js `imperialCityPlan`,
//! `paintImperialCity`): every wash, road, wall, landmark and gate in the city's metres, read off dfo-scene's
//! imperial_city law, as dfo-ui-world's [`ImperialPlan`] (filled shapes, then lines, then labels).
//!
//! Departures: the canvas's arcs are polygons of [`ARC_STEPS`] a turn; the lake's even-odd fill is its ring with the
//! isle cut out as one keyhole shape; the temple's rotated box is laid along its bearing.

use dfo_scene::makers::imperial_city::{
    self as ic, imperial_arena_at, imperial_district_at, imperial_roads, District, RoadKind, IMPERIAL_SECTORS,
};
use dfo_ui_world::town::imperial::{ImperialPlan, Ink, PlanLabel};

type Pt = (f64, f64);

/// Points a full turn of an arc.
const ARC_STEPS: usize = 144;

/// imperialCity.js IMPERIAL's measures the plan reads that dfo-scene's `m` does not hold.
const PALACE_R0: f64 = 312.0;
const PALACE_R1: f64 = 352.0;
const PALACE_TERRACE: f64 = 16.0;
const TOWER_PLINTH_R: f64 = 160.0;
const TOWER_SHAFT_R0: f64 = 72.0;
const GARDENS_EVERY: f64 = 30.0;
const GARDENS_PATH: f64 = 14.0;
const GARDENS_WALKS: [f64; 2] = [900.0, 1500.0];
const GARDENS_WALK: f64 = 8.0;
const FOUNTAIN_R: f64 = 9.0;
const FOUNTAIN_ROUND: f64 = 6.0;
const TOMBS_R: f64 = 2080.0;
const TOMBS_N: usize = 24;
const TOMBS_W: f64 = 26.0;
const PALACE_WALL_GATE: f64 = 16.0;
const CITY_WALL_GATE: f64 = 24.0;
const CITY_WALL_GATES: [f64; 9] = [30.0, 45.0, 90.0, 135.0, 150.0, 195.0, 210.0, 270.0, 330.0];
const DISTRICT_WALL_GATE: f64 = 16.0;
const PIER_W: f64 = 10.0;
/// The zoom from which the gardens and the district walls' gates are inked (`view.scale >= 0.12`).
const DETAIL_ZOOM: f64 = 0.12;

/// `polar`: a bearing (degrees, clockwise from north) and a distance to the city's metres (north is -z).
fn polar(b: f64, r: f64) -> Pt {
    let a = b.to_radians();
    (r * a.sin(), -r * a.cos())
}

fn arc(r: f64, b0: f64, b1: f64) -> Vec<Pt> {
    let n = ((ARC_STEPS as f64 * (b1 - b0).abs() / 360.0).ceil() as usize).max(2);
    (0..=n).map(|i| polar(b0 + (b1 - b0) * i as f64 / n as f64, r)).collect()
}

fn ring(r: f64) -> Vec<Pt> {
    arc(r, 0.0, 360.0)
}

fn wedge(r0: f64, r1: f64, b0: f64, b1: f64) -> Vec<Pt> {
    let mut p = arc(r1, b0, b1);
    p.extend(arc(r0, b1, b0));
    p
}

/// An annulus as one shape: the outer ring, a seam in, the inner ring the other way, the seam out.
fn annulus(r0: f64, r1: f64) -> Vec<Pt> {
    let mut p = arc(r1, 0.0, 360.0);
    p.extend(arc(r0, 360.0, 0.0));
    p
}

fn square((x, z): Pt, half: f64) -> Vec<Pt> {
    vec![(x - half, z - half), (x + half, z - half), (x + half, z + half), (x - half, z + half), (x - half, z - half)]
}

fn disc(at: Pt, r: f64) -> Vec<Pt> {
    (0..=32)
        .map(|i| {
            let a = i as f64 / 32.0 * std::f64::consts::TAU;
            (at.0 + r * a.cos(), at.1 + r * a.sin())
        })
        .collect()
}

/// `IC_DISTRICT_TEXT`'s keys: a district's plan name.
fn district_name(d: District) -> &'static str {
    match d {
        District::Market => "Market District",
        District::Arena => "Arena District",
        District::Arboretum => "Arboretum",
        District::Temple => "Temple District",
        District::Talos => "Talos Plaza District",
        District::Elven => "Elven Gardens District",
        District::Palace => "Palace District",
        District::Prison => "Prison District",
        District::University => "Arcane University",
        District::Waterfront => "Waterfront District",
        District::CityIsle => "City Isle",
        #[allow(unreachable_patterns)]
        _ => "",
    }
}

/// `imperialCityPlan` drawn as `paintImperialCity` inks it.
pub fn imperial_city_plan() -> ImperialPlan {
    use ic::m::*;
    let mut fills: Vec<(Ink, Vec<Pt>)> = Vec::new();
    let mut lines: Vec<(Ink, f64, f64, Vec<Pt>, f64)> = Vec::new();
    // Lake Rumare round City Isle, the Waterfront's quay out over it
    fills.push((Ink::Water, annulus(ISLE, LAKE)));
    fills.push((Ink::Water, wedge(ISLE, WATERFRONT_R1, WATERFRONT_B0, WATERFRONT_B1)));
    // the districts' washes: the palace's, the six sectors' by turns, the grounds outside the wall
    fills.push((Ink::Palace, ring(PALACE_WALL_R)));
    for (i, (_, b)) in IMPERIAL_SECTORS.iter().enumerate() {
        let ink = if i % 2 == 0 { Ink::DistrictA } else { Ink::DistrictB };
        fills.push((ink, wedge(PALACE_WALL_R, CITY_WALL_R, *b, b + 60.0)));
    }
    fills.push((Ink::Outer, wedge(CITY_WALL_R, WATERFRONT_R1, WATERFRONT_B0, WATERFRONT_B1)));
    let (prison, university) = (polar(PRISON_B, PRISON_R), polar(UNI_B, UNI_R));
    fills.push((Ink::Outer, square(prison, PRISON_HALF)));
    fills.push((Ink::Outer, square(university, UNI_HALF)));
    // the roads: Green Emperor Way and the rings, the avenues and radials
    for rd in imperial_roads() {
        let min = if rd.kind == RoadKind::Way { 1.6 } else { 1.0 };
        let pts = match rd.kind {
            RoadKind::Ring | RoadKind::Way => ring(rd.r),
            _ => vec![polar(rd.b, PALACE_WALL_R), polar(rd.b, CITY_WALL_R)],
        };
        lines.push((Ink::Road, rd.w, min, pts, 0.0));
    }
    for [a, b] in ic::causeway_lines() {
        lines.push((Ink::Road, CAUSEWAY, 1.0, vec![(a[0], a[1]), (b[0], b[1])], 0.0));
    }
    let [ba, bb] = ic::bridge_line();
    lines.push((Ink::Wall, BRIDGE_W, 1.6, vec![(ba[0], ba[1]), (bb[0], bb[1])], 0.0));
    for i in 0..21 {
        let b = 160.0 + i as f64 * 2.0;
        lines.push((Ink::Stone, PIER_W, 0.8, vec![polar(b, WATERFRONT_R1), polar(b, PIER_TO)], 0.0));
    }
    // the palace round the tower
    fills.push((Ink::Stone, annulus(PALACE_R0, PALACE_R1)));
    // the palace gardens: their ring walks, their paths out to the Way, their fountains, the emperors' tombs
    for w in GARDENS_WALKS {
        lines.push((Ink::Street, GARDENS_WALK, 0.8, ring(w), DETAIL_ZOOM));
    }
    let paths: Vec<f64> = (0..(360.0 / GARDENS_EVERY) as usize).map(|k| k as f64 * GARDENS_EVERY).collect();
    for b in &paths {
        let pts = vec![polar(*b, PALACE_R1 + PALACE_TERRACE), polar(*b, WAY_R0)];
        lines.push((Ink::Street, GARDENS_PATH, 0.8, pts, DETAIL_ZOOM));
    }
    for w in GARDENS_WALKS {
        for b in &paths {
            // a fountain: a dot of its paved round's width
            let at = polar(*b, w);
            let r = FOUNTAIN_R + FOUNTAIN_ROUND;
            lines.push((Ink::Water, 2.0 * r, 3.0, vec![at, (at.0 + 0.01, at.1)], DETAIL_ZOOM));
        }
    }
    for i in 0..TOMBS_N {
        let at = polar(22.5 + i as f64 * (360.0 / TOMBS_N as f64), TOMBS_R);
        lines.push((Ink::Stone, TOMBS_W, 2.0, vec![at, (at.0 + 0.01, at.1)], DETAIL_ZOOM));
    }
    // the tower on its plinth
    fills.push((Ink::Plinth, ring(TOWER_PLINTH_R)));
    lines.push((Ink::Gilt, 0.0, 1.4, ring(TOWER_PLINTH_R), 0.0));
    fills.push((Ink::Tower, ring(TOWER_SHAFT_R0)));
    lines.push((Ink::Gilt, 0.0, 1.4, ring(TOWER_SHAFT_R0), 0.0));
    // the landmarks: the arena, the temple, the market, the pool, the Divines' court, Talos's plaza
    let arena = imperial_arena_at();
    let arena = (arena[0], arena[1]);
    fills.push((Ink::Stone, disc(arena, 48.0)));
    lines.push((Ink::Wall, 0.0, 1.0, disc(arena, 48.0), 0.0));
    let temple = polar(TEMPLE_B, TEMPLE_R);
    let (along, across) = (polar(TEMPLE_B, 1.0), polar(TEMPLE_B + 90.0, 1.0));
    let corner = |u: f64, v: f64| (temple.0 + along.0 * u + across.0 * v, temple.1 + along.1 * u + across.1 * v);
    let (hl, hw) = (TEMPLE_L / 2.0, TEMPLE_W / 2.0);
    let temple_box = vec![corner(-hl, -hw), corner(hl, -hw), corner(hl, hw), corner(-hl, hw), corner(-hl, -hw)];
    fills.push((Ink::Stone, temple_box.clone()));
    lines.push((Ink::Wall, 0.0, 1.0, temple_box, 0.0));
    fills.push((Ink::Square, square(polar(MARKET_B, MARKET_R), MARKET_HALF)));
    fills.push((Ink::Water, disc(polar(POOL_B, POOL_R), POOL_R0)));
    fills.push((Ink::Square, disc(polar(DIVINES_B, DIVINES_R), DIVINES_COURT)));
    fills.push((Ink::Square, disc(polar(STATUE_B, STATUE_R), STATUE_PLAZA / 2.0)));
    // the walls: the city's, the palace's, the districts', the Prison's and the University's curtains
    lines.push((Ink::Wall, CITY_WALL_THICK, 2.0, ring(CITY_WALL_R), 0.0));
    lines.push((Ink::Wall, PALACE_WALL_THICK, 1.6, ring(PALACE_WALL_R), 0.0));
    for [a, b] in ic::district_wall_lines() {
        lines.push((Ink::Wall, DISTRICT_WALL_THICK, 1.2, vec![(a[0], a[1]), (b[0], b[1])], 0.0));
    }
    lines.push((Ink::Wall, 6.0, 1.2, square(prison, PRISON_HALF), 0.0));
    lines.push((Ink::Wall, 6.0, 1.2, square(university, UNI_HALF), 0.0));
    // the gates, parchment in the wall's ink
    let mut gate = |at: Pt, w: f64, from: f64| {
        fills.push((Ink::Gate, square(at, w / 2.0)));
        lines.push((Ink::Wall, 0.0, 1.0, square(at, w / 2.0), from));
    };
    for b in CITY_WALL_GATES {
        gate(polar(b, CITY_WALL_R), CITY_WALL_GATE, 0.0);
    }
    for (_, b) in IMPERIAL_SECTORS {
        gate(polar(b + 30.0, PALACE_WALL_R), PALACE_WALL_GATE, 0.0);
    }
    for g in ic::district_wall_gates() {
        gate((g[0], g[1]), DISTRICT_WALL_GATE, DETAIL_ZOOM);
    }
    ImperialPlan { fills, lines, labels: labels() }
}

/// `imperialCityPlan().labels`.
fn labels() -> Vec<PlanLabel> {
    use ic::m::*;
    let d = |name: &str, at: Pt, size: f64, zoom: f64| PlanLabel {
        district: Some(name.to_string()),
        landmark: None,
        at,
        size,
        zoom,
    };
    let l = |key: &str, at: Pt, size: f64, zoom: f64| PlanLabel {
        district: None,
        landmark: Some(key.to_string()),
        at,
        size,
        zoom,
    };
    let mut out: Vec<PlanLabel> = IMPERIAL_SECTORS
        .iter()
        .map(|(name, b)| d(district_name(*name), polar(b + RADIALS[0], (RINGS[1] + RINGS[2]) / 2.0), 15.0, 0.0))
        .collect();
    out.push(d("Palace District", polar(180.0, (PALACE_R1 + WAY_R0) / 2.0), 14.0, 0.0));
    let prison = polar(PRISON_B, PRISON_R);
    if let Some(at) = imperial_district_at(prison.0, prison.1) {
        out.push(d(district_name(at), polar(PRISON_B, PRISON_R + PRISON_HALF + 260.0), 12.0, 0.1));
    }
    let isle = polar(180.0, (CITY_WALL_R + ISLE) / 2.0);
    if let Some(at) = imperial_district_at(isle.0, isle.1) {
        out.push(d(district_name(at), isle, 13.0, 0.0));
    }
    let arena = imperial_arena_at();
    out.extend([
        l("tower", (0.0, -GARDENS_WALKS[0]), 14.0, 0.0),
        l("way", polar(0.0, WAY_R1 + 110.0), 11.0, 0.12),
        l("arena", (arena[0], arena[1] - 170.0), 12.0, 0.0),
        l("temple", polar(TEMPLE_B, TEMPLE_R - 300.0), 12.0, 0.0),
        l("prison", prison, 12.0, 0.0),
        l("university", polar(UNI_B, UNI_R), 12.0, 0.0),
        l("quay", polar(180.0, WATERFRONT_R1 + 160.0), 11.0, 0.1),
        l("bridge", polar(BRIDGE_B - 2.2, (ISLE + LAKE) / 2.0), 12.0, 0.0),
        l("lake", polar(0.0, (ISLE + LAKE) / 2.0), 17.0, 0.0),
        l("isle", polar(315.0, (CITY_WALL_R + ISLE) / 2.0), 13.0, 0.0),
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_holds_the_city() {
        let p = imperial_city_plan();
        // the lake, the quay, the palace, six districts, the grounds and the two compounds come first
        assert!(matches!(p.fills[0].0, Ink::Water));
        assert_eq!(p.fills.iter().filter(|f| matches!(f.0, Ink::DistrictA | Ink::DistrictB)).count(), 6);
        // the city wall's ring stands 6900 m out
        let wall = p.lines.iter().find(|l| matches!(l.0, Ink::Wall) && l.1 == ic::m::CITY_WALL_THICK).unwrap();
        let (x, z) = wall.3[0];
        assert!((x.hypot(z) - ic::m::CITY_WALL_R).abs() < 1e-6);
        // the six sectors' names, the palace's, two more districts and ten landmarks
        assert_eq!(p.labels.len(), 6 + 1 + 2 + 10);
        assert_eq!(p.labels[0].district.as_deref(), Some("Market District"));
        // north is up the sheet: a bearing of 0 is -z
        assert!(polar(0.0, 10.0).1 < 0.0);
    }
}
