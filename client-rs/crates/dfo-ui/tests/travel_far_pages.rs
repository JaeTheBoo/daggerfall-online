//! The travel map's pages past the Bay: a province's places paged, found and picked (TAMRIEL-WIDE).

use dfo_ui::travelmap::{
    far_texel, region_dots, FarPage, Filters, Place, TravelIntent, TravelMap, TravelMapState, IDENTIFY_FLASH_INTERVAL,
};

const MORROWIND: i32 = 65;
const PAGE: FarPage = FarPage { origin: (2000, -900), scale: 0.25 };

/// A player in Morrowind, past the Bay, with two places there.
struct Far;

impl Far {
    const PLACES: [(&'static str, (i32, i32)); 2] = [("Mournhold", (2400, -700)), ("Ebonheart", (2200, -600))];
}

impl TravelMapState for Far {
    fn politic(&self, _x: i32, _y: i32) -> i32 {
        0
    }
    fn place_at(&self, x: i32, y: i32) -> Option<Place> {
        let i = Far::PLACES.iter().position(|p| p.1 == (x, y))?;
        Some(Place { map_index: i, location_type: 0, discovered: true, name: Far::PLACES[i].0.into() })
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        Some((2210, -610))
    }
    fn region_places(&self, region: i32) -> Vec<(String, (i32, i32))> {
        if region != MORROWIND {
            return Vec::new();
        }
        Far::PLACES.iter().map(|p| (p.0.to_string(), p.1)).collect()
    }
    fn far_page(&self, region: i32) -> Option<FarPage> {
        (region == MORROWIND).then_some(PAGE)
    }
    fn far_region_at(&self, x: i32, _y: i32) -> i32 {
        if x > 1500 {
            MORROWIND
        } else {
            -1
        }
    }
    fn far_regions(&self) -> Vec<i32> {
        vec![MORROWIND]
    }
}

#[test]
fn a_province_past_the_bay_has_a_page() {
    let s = Far;
    let mut t = TravelMap::new(Filters::default());
    t.key(&s, "Enter", false);
    assert_eq!(t.selected_region, MORROWIND, "Enter opens the player's province");
    assert_eq!(t.page_name(), None, "a page past the Bay has no art");
    // both places dot the page, where far_texel puts them
    let (dots, _) = region_dots(&s, MORROWIND, PAGE.origin, Filters::default(), &[[9, 9, 9]; 14]);
    for (_, w) in Far::PLACES {
        let (x, y) = far_texel(PAGE, w).expect("on the page");
        assert_eq!(dots.rgba[(y * 320 + x) * 4 + 3], 255, "a dot at {w:?}");
    }
}

#[test]
fn a_place_past_the_bay_is_found_and_picked() {
    let s = Far;
    let mut t = TravelMap::new(Filters::default());
    t.key(&s, "Tab", false);
    assert_eq!(t.selected_region, MORROWIND, "Tab turns to the first page past the Bay");
    assert_eq!(t.find(&s, "mournhold"), TravelIntent::None);
    for _ in 0..20 {
        t.tick(IDENTIFY_FLASH_INTERVAL);
    }
    assert_eq!(t.key(&s, "KeyY", false), TravelIntent::Travel { region: MORROWIND, map_index: 0 });
    let mut t = TravelMap::new(Filters::default());
    t.key(&s, "Tab", false);
    assert_eq!(t.label(&s), "Morrowind");
    t.key(&s, "Tab", false);
    assert_eq!(t.selected_region, -1, "past the last page Tab closes it");
}
