//! The Imperial City's held sheet (src/ui/town/imperialSheet.js createImperialSheet, imperialCityPlan,
//! paintImperialCity): the slice the player stands in (src/scenes/exteriorAutomapToggle.js `imperialSlice`, the place's
//! `capital.s`) and the city's plan as display data for dfo-ui-world's [`ImperialSheet`].

use std::sync::OnceLock;

use dfo_scene::makers::imperial::polar;
use dfo_scene::makers::imperial_city::{
    bridge_line, causeway_lines, district_wall_lines, divines_at, imperial_arena_at, imperial_roads, m, RoadKind,
    IMPERIAL_SECTORS,
};
use dfo_scene::places::{Stand, CAPITALS};
use dfo_ui_world::canvas::Pt;
use dfo_ui_world::town::imperial::{ImperialPlan, ImperialSheet, Ink, PlanLabel};
use dfo_ui_world::town::sheet::{TownSheet, TownState};
use dfo_ui_world::town::SheetView;

/// exteriorAutomapToggle.js: `capitalViewOf(dfLoc) ? dfLoc.capital.s : null`, for the Imperial City only.
pub fn slice_of(stand: &Stand) -> Option<i32> {
    match stand {
        Stand::Capital { k, s } if CAPITALS.get(*k).is_some_and(|c| c.key == "imperial-city") => Some(*s as i32),
        _ => None,
    }
}

/// townSheet.js: `deps.imperial != null` makes the city's sheet round the slice; its first view (`findMe`, else the
/// whole city). None: not the Imperial City.
pub fn sheet_of(
    ic: &mut Option<ImperialSheet>,
    slice: Option<i32>,
    sheet: &TownSheet,
    paper: (f64, f64),
    town: &dyn TownState,
) -> Option<SheetView> {
    let city = ImperialSheet::new(slice?, sheet.clone(), plan().clone());
    let view = city.find_me(paper, None, town).unwrap_or_else(|| {
        let (w, h) = city.size();
        SheetView::centred_on(w / 2.0, h / 2.0, (paper.0 / w).min(paper.1 / h) * 0.9, paper)
    });
    *ic = Some(city);
    Some(view)
}

/// A circle of radius `r` about `c`, as a ring of points.
fn circle(c: [f64; 2], r: f64) -> Vec<Pt> {
    let n = 96;
    (0..=n).map(|i| polar(360.0 * i as f64 / n as f64, r)).map(|p| (c[0] + p[0], c[1] + p[1])).collect()
}

/// The band between radii `r0` and `r1` from bearing `b0` to `b1`, as one closed outline.
fn wedge(r0: f64, r1: f64, b0: f64, b1: f64) -> Vec<Pt> {
    let n = 48;
    let at = |i: usize, r: f64| {
        let p = polar(b0 + (b1 - b0) * i as f64 / n as f64, r);
        (p[0], p[1])
    };
    (0..=n).map(|i| at(i, r1)).chain((0..=n).rev().map(|i| at(i, r0))).collect()
}

/// A square of half-side `h` about `c`.
fn square(c: [f64; 2], h: f64) -> Vec<Pt> {
    let [x, z] = c;
    vec![(x - h, z - h), (x + h, z - h), (x + h, z + h), (x - h, z + h), (x - h, z - h)]
}

fn seg(l: [[f64; 2]; 2]) -> Vec<Pt> {
    vec![(l[0][0], l[0][1]), (l[1][0], l[1][1])]
}

/// imperialSheet.js imperialCityPlan + paintImperialCity, built once: the washes, roads, walls, landmarks and names.
// shortcut: the garden paths, fountains, tombs, piers, gates and the tower's shaft are not drawn, the temple stands
// unrotated, the palace name sits 200 m inside the way, and the prison's and outer grounds' district names are left out; port them from paintImperialCity
// when the sheet is compared with the JS.
pub fn plan() -> &'static ImperialPlan {
    static PLAN: OnceLock<ImperialPlan> = OnceLock::new();
    PLAN.get_or_init(|| {
        let o = [0.0, 0.0];
        let mut p = ImperialPlan::default();
        // Lake Rumare round City Isle, the Waterfront's quay out over it
        p.fills.push((Ink::Water, wedge(m::ISLE, m::LAKE, 0.0, 360.0)));
        p.fills.push((Ink::Water, wedge(m::ISLE, m::WATERFRONT_R1, m::WATERFRONT_B0, m::WATERFRONT_B1)));
        // the districts' washes: the palace's, the six sectors' by turns, the grounds outside the wall
        p.fills.push((Ink::Palace, circle(o, m::PALACE_WALL_R)));
        for (i, (_, b)) in IMPERIAL_SECTORS.iter().enumerate() {
            let ink = if i % 2 == 0 { Ink::DistrictA } else { Ink::DistrictB };
            p.fills.push((ink, wedge(m::PALACE_WALL_R, m::CITY_WALL_R, *b, b + 60.0)));
        }
        p.fills.push((Ink::Outer, wedge(m::CITY_WALL_R, m::ISLE, 0.0, 360.0)));
        // the landmarks
        p.fills.push((Ink::Stone, circle(imperial_arena_at(), 48.0)));
        p.fills.push((Ink::Stone, square(polar(m::TEMPLE_B, m::TEMPLE_R), m::TEMPLE_W / 2.0)));
        p.fills.push((Ink::Square, square(polar(m::MARKET_B, m::MARKET_R), m::MARKET_HALF)));
        p.fills.push((Ink::Water, circle(polar(m::POOL_B, m::POOL_R), m::POOL_R0)));
        p.fills.push((Ink::Square, circle(divines_at(), m::DIVINES_COURT)));
        p.fills.push((Ink::Square, circle(polar(m::STATUE_B, m::STATUE_R), m::STATUE_PLAZA / 2.0)));
        // the roads: the way and the rings, the avenues and radials, the causeways and the bridge
        for rd in imperial_roads() {
            let (pts, min) = match rd.kind {
                RoadKind::Ring | RoadKind::Way => (circle(o, rd.r), if rd.kind == RoadKind::Way { 1.6 } else { 1.0 }),
                _ => (seg([polar(rd.b, m::PALACE_WALL_R), polar(rd.b, m::CITY_WALL_R)]), 1.0),
            };
            p.lines.push((Ink::Road, rd.w, min, pts, 0.0));
        }
        for w in causeway_lines() {
            p.lines.push((Ink::Road, m::CAUSEWAY, 1.0, seg(w), 0.0));
        }
        p.lines.push((Ink::Wall, m::BRIDGE_W, 1.6, seg(bridge_line()), 0.0));
        // the walls: the city's, the palace's, the districts', the Prison's and the University's curtains
        p.lines.push((Ink::Wall, m::CITY_WALL_THICK, 2.0, circle(o, m::CITY_WALL_R), 0.0));
        p.lines.push((Ink::Wall, m::PALACE_WALL_THICK, 1.6, circle(o, m::PALACE_WALL_R), 0.0));
        for w in district_wall_lines() {
            p.lines.push((Ink::Wall, m::DISTRICT_WALL_THICK, 1.2, seg(w), 0.0));
        }
        p.lines.push((Ink::Wall, 6.0, 1.2, square(polar(m::PRISON_B, m::PRISON_R), m::PRISON_HALF), 0.0));
        p.lines.push((Ink::Wall, 6.0, 1.2, square(polar(m::UNI_B, m::UNI_R), m::UNI_HALF), 0.0));
        // the names
        const NAMES: [&str; 6] = [
            "Market District",
            "Arena District",
            "Arboretum",
            "Temple District",
            "Talos Plaza District",
            "Elven Gardens District",
        ];
        let label = |district: Option<&str>, landmark: Option<&str>, at: [f64; 2], size: f64, zoom: f64| PlanLabel {
            district: district.map(str::to_string),
            landmark: landmark.map(str::to_string),
            at: (at[0], at[1]),
            size,
            zoom,
        };
        for ((_, b), name) in IMPERIAL_SECTORS.iter().zip(NAMES) {
            let r = (m::RINGS[1] + m::RINGS[2]) / 2.0;
            p.labels.push(label(Some(name), None, polar(b + m::RADIALS[0], r), 15.0, 0.0));
        }
        p.labels.push(label(Some("Palace District"), None, polar(180.0, m::WAY_R0 - 200.0), 14.0, 0.0));
        let arena = imperial_arena_at();
        let marks: [(&str, [f64; 2], f64, f64); 9] = [
            ("way", polar(0.0, m::WAY_R1 + 110.0), 11.0, 0.12),
            ("arena", [arena[0], arena[1] - 170.0], 12.0, 0.0),
            ("temple", polar(m::TEMPLE_B, m::TEMPLE_R - 300.0), 12.0, 0.0),
            ("prison", polar(m::PRISON_B, m::PRISON_R), 12.0, 0.0),
            ("university", polar(m::UNI_B, m::UNI_R), 12.0, 0.0),
            ("quay", polar(180.0, m::WATERFRONT_R1 + 160.0), 11.0, 0.1),
            ("bridge", polar(m::BRIDGE_B - 2.2, (m::ISLE + m::LAKE) / 2.0), 12.0, 0.0),
            ("lake", polar(0.0, (m::ISLE + m::LAKE) / 2.0), 17.0, 0.0),
            ("isle", polar(315.0, (m::CITY_WALL_R + m::ISLE) / 2.0), 13.0, 0.0),
        ];
        for (k, at, size, zoom) in marks {
            p.labels.push(label(None, Some(k), at, size, zoom));
        }
        p
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_city_has_its_plan_and_its_slice() {
        let p = plan();
        assert!(p.fills.len() > 8 && p.lines.len() > 10 && p.labels.len() == 16);
        let k = CAPITALS.iter().position(|c| c.key == "imperial-city").unwrap();
        assert_eq!(slice_of(&Stand::Capital { k, s: 312 }), Some(312));
        assert_eq!(slice_of(&Stand::Country { kind: 0, template: 0 }), None);
    }
}
