//! Input laws of the map and book screens that need no game data: keys, clicks and the travel map's Find box over a
//! stub world.

use dfo_ui::book::{BookIntent, BookReader, EXIT, NEXT_PAGE, SCROLL_AMOUNT};
use dfo_ui::journal::{page_lines, JournalIntent, JournalMode, JournalState, JournalToken, QuestJournal, TokenKind};
use dfo_ui::spellbook::{rects as sb, SpellIntent, SpellRow, Spellbook, PANEL_X, PANEL_Y};
use dfo_ui::travelmap::{
    can_find_place, page_origin, region_dots, Filters, MapMark, Place, TravelIntent, TravelMap, TravelMapState,
    BOUNTY_DOT_RGB, BOUNTY_RING_R, IDENTIFY_FLASH_INTERVAL, REGION_W,
};

const DAGGERFALL: i32 = 17;

/// Region 17 everywhere, three places on one row.
struct World;

impl World {
    const PLACES: [(&'static str, (i32, i32), u32, bool); 3] = [
        ("Daggerfall", (100, 150), 0, true),
        ("Dagger Hill", (120, 150), 1, true),
        ("Lost Crypt", (130, 150), 4, false),
    ];
}

impl TravelMapState for World {
    fn politic(&self, _x: i32, _y: i32) -> i32 {
        DAGGERFALL + 128
    }
    fn place_at(&self, x: i32, y: i32) -> Option<Place> {
        World::PLACES.iter().enumerate().find(|(_, p)| p.1 == (x, y)).map(|(i, p)| Place {
            map_index: i,
            location_type: p.2,
            discovered: p.3,
            name: p.0.into(),
        })
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        Some((100, 150))
    }
    fn region_places(&self, _region: i32) -> Vec<(String, (i32, i32))> {
        World::PLACES.iter().map(|p| (p.0.to_string(), p.1)).collect()
    }
}

#[test]
fn travel_map_opens_finds_and_asks_to_travel() {
    let s = World;
    let mut t = TravelMap::new(Filters::default());
    assert_eq!(t.key(&s, "Enter", false), TravelIntent::None);
    assert_eq!(t.selected_region, DAGGERFALL, "Enter opens the player's region");

    assert_eq!(t.find(&s, "daggerfall"), TravelIntent::None);
    assert_eq!(t.location.as_ref().map(|p| p.map_index), Some(0));
    // the flash runs out, then the box asks; Y travels
    for _ in 0..20 {
        t.tick(IDENTIFY_FLASH_INTERVAL + 0.01);
    }
    assert_eq!(t.key(&s, "KeyY", false), TravelIntent::Travel { region: DAGGERFALL, map_index: 0 });

    // L lists the shown places, sorted ordinally, without the filtered dungeon
    t.filters.dungeons = true;
    assert_eq!(t.key(&s, "KeyL", false), TravelIntent::List(vec!["Dagger Hill".into(), "Daggerfall".into()]));
    // Escape closes the page, then the window
    assert_eq!(t.key(&s, "Escape", false), TravelIntent::None);
    assert!(!t.region_selected());
    assert_eq!(t.key(&s, "Escape", false), TravelIntent::Close);
}

#[test]
fn travel_map_dots_only_discovered_shown_places() {
    let colors: [[u8; 3]; 14] = std::array::from_fn(|i| [i as u8 + 1, 0, 0]);
    let origin = page_origin("FMAP0I17.IMG").unwrap();
    let (dots, _) = region_dots(&World, DAGGERFALL, origin, Filters::default(), &colors);
    let at = |x: i32, y: i32| {
        let o = (((y - origin.1) as usize) * REGION_W + (x - origin.0) as usize) * 4;
        dots.rgba[o..o + 4].to_vec()
    };
    assert_eq!(at(100, 150), vec![12, 0, 0, 255], "a city takes colour 11");
    assert_eq!(at(120, 150), vec![13, 0, 0, 255], "a hamlet takes colour 12");
    assert_eq!(at(130, 150), vec![0, 0, 0, 0], "an undiscovered dungeon has no dot");
    let towns_hidden = Filters { towns: true, ..Filters::default() };
    let (dots, _) = region_dots(&World, DAGGERFALL, origin, towns_hidden, &colors);
    assert!(dots.rgba.iter().all(|&b| b == 0), "the towns filter hides both towns");
}

/// The stub world with one held bounty at (110, 160).
struct Hunted;

impl TravelMapState for Hunted {
    fn politic(&self, x: i32, y: i32) -> i32 {
        World.politic(x, y)
    }
    fn place_at(&self, _x: i32, _y: i32) -> Option<Place> {
        None
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        None
    }
    fn region_places(&self, _region: i32) -> Vec<(String, (i32, i32))> {
        Vec::new()
    }
    fn marks(&self) -> Vec<MapMark> {
        vec![MapMark { cx: 110.5, cy: 160.5, r: BOUNTY_RING_R, rgb: BOUNTY_DOT_RGB }]
    }
}

#[test]
fn a_held_bounty_rings_its_pixel_on_the_region_page() {
    let colors = [[1, 1, 1]; 14];
    let origin = page_origin("FMAP0I17.IMG").unwrap();
    let (dots, _) = region_dots(&Hunted, DAGGERFALL, origin, Filters::default(), &colors);
    let at = |x: i32, y: i32| {
        let o = (((y - origin.1) as usize) * REGION_W + (x - origin.0) as usize) * 4;
        dots.rgba[o..o + 4].to_vec()
    };
    assert_eq!(at(110, 160), vec![12, 12, 12, 255], "the target pixel is filled");
    assert_eq!(at(111, 160), vec![12, 12, 12, 255], "its neighbours are the band");
    assert_eq!(at(113, 160), vec![0, 0, 0, 0], "past the circle nothing");
}

#[test]
fn quest_place_past_the_bay_is_never_on_the_classic_map() {
    let p = Place { map_index: 3, location_type: 0, discovered: true, name: "Mournhold".into() };
    assert!(can_find_place(false, Some(&p)));
    assert!(!can_find_place(true, Some(&p)), "a place past the Bay has no classic page");
    assert!(!can_find_place(false, Some(&Place { discovered: false, ..p })));
    assert!(!can_find_place(false, None));
}

struct Notes(Vec<Vec<JournalToken>>);

impl JournalState for Notes {
    fn entries(&self, _mode: JournalMode) -> Vec<Vec<JournalToken>> {
        self.0.clone()
    }
}

fn tok(kind: TokenKind, text: &str) -> JournalToken {
    JournalToken { kind, text: text.into() }
}

#[test]
fn journal_pages_steps_and_cycles() {
    let s = Notes(vec![
        vec![tok(TokenKind::Text, "one"), tok(TokenKind::Other, "hidden")],
        vec![tok(TokenKind::Highlight, "two a"), tok(TokenKind::Text, "two b")],
    ]);
    let (lines, map) = page_lines(&s.0, JournalMode::Notebook, 0);
    let texts: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["one", "", "two a", "two b", ""]);
    assert_eq!(map, [0, -1, 1, 1, -2], "the notebook's blanks map to -1, -2");
    let (_, map) = page_lines(&s.0, JournalMode::ActiveQuests, 0);
    assert_eq!(map, [0, 0, 1, 1, 1], "an active quest's blank is its own");

    let mut j = QuestJournal::new(JournalMode::ActiveQuests);
    assert_eq!(j.key(&s, "ArrowDown"), JournalIntent::PageTurn);
    assert_eq!(j.key(&s, "ArrowDown"), JournalIntent::PageTurn);
    assert_eq!(j.current, 1, "the arrows stop on the last entry");
    assert_eq!(j.key(&s, "Tab"), JournalIntent::PageChanged);
    assert_eq!((j.mode, j.current), (JournalMode::FinishedQuests, 0));
    // the dialog button cycles too; the title starts a note only on the notebook
    assert_eq!(j.click(&s, 40.0, 190.0, false), JournalIntent::PageChanged);
    assert_eq!(j.mode, JournalMode::Notebook);
    assert_eq!(j.click(&s, 100.0, 30.0, false), JournalIntent::EnterNote { at: 0 });
    assert_eq!(j.click(&s, 290.0, 190.0, false), JournalIntent::Close);
}

fn spells(n: usize) -> Vec<SpellRow> {
    (0..n).map(|i| SpellRow { name: format!("Spell {i}"), cost: i as i32, ..SpellRow::default() }).collect()
}

fn at(r: [f64; 4]) -> (f64, f64) {
    (PANEL_X + r[0] + 1.0, PANEL_Y + r[1] + 1.0)
}

#[test]
fn spellbook_selects_swaps_deletes_and_double_clicks() {
    let mut rows = spells(20);
    let mut b = Spellbook::new(false, &rows);
    assert_eq!(b.selected, Some(0));
    for _ in 0..16 {
        b.key(&rows, "ArrowDown", false);
    }
    assert_eq!((b.selected, b.scroll), (Some(16), 1), "the list follows the selection");
    assert_eq!(b.key(&rows, "KeyU", false), SpellIntent::Swap { i: 16, dir: -1 });
    assert_eq!(b.selected, Some(15));

    // delete asks first; a spell the book keeps answers a note instead
    b.key(&rows, "KeyL", false);
    assert_eq!(b.key(&rows, "KeyY", false), SpellIntent::Delete(15));
    rows[15].undeletable = Some("You cannot delete this spell.".into());
    b.key(&rows, "KeyL", false);
    assert_eq!(b.key(&rows, "KeyY", false), SpellIntent::None, "the note eats the key");

    // two clicks on a row within 0.3 s ready it
    let (x, y) = at(sb::LIST);
    assert_eq!(b.click(&rows, x, y, 10.0), SpellIntent::None);
    assert_eq!(b.selected, Some(b.scroll));
    assert_eq!(b.click(&rows, x, y, 10.2), SpellIntent::Use(b.scroll));
    let (x, y) = at(sb::EXIT);
    assert_eq!(b.click(&rows, x, y, 20.0), SpellIntent::Close);

    let mut buy = Spellbook::new(true, &rows);
    assert_eq!(buy.key(&rows, "KeyB", false), SpellIntent::Buy(0));
    buy.ask_trade(0, vec!["Buy it?".into()]);
    assert_eq!(buy.key(&rows, "KeyN", false), SpellIntent::Close, "a No on the trade box closes the shop");
}

#[test]
fn book_turns_pages_and_stops_at_the_ends() {
    let mut r = BookReader { lines: vec![], placed: vec![], max_height: 400.0, scroll: 0.0, current_page: 0 };
    assert_eq!(r.key("ArrowUp"), BookIntent::None, "no scrolling above the first page");
    let mut turns = 0;
    for _ in 0..40 {
        if r.click(NEXT_PAGE[0] + 1.0, NEXT_PAGE[1] + 1.0) == BookIntent::PageTurn {
            turns += 1;
        }
    }
    // 12 steps: one more would scroll the panel (159) more than 400 past the top
    assert_eq!(r.scroll, -12.0 * SCROLL_AMOUNT, "stops at the last panel-full");
    assert!(turns >= 1);
    assert_eq!(r.click(EXIT[0] + 1.0, EXIT[1] + 1.0), BookIntent::Close);
}

#[test]
fn automap_middle_press_on_a_hold_button_does_not_latch_the_left() {
    use dfo_ui::automap::{AutomapChrome, Phase, Side, Table};
    let mut c = AutomapChrome::new(Table::Dungeon);
    // Forward sits at (105, 171, 21, 19)
    c.pointer(Phase::Down, 110.0, 175.0, Side::Middle);
    c.pointer(Phase::Up, 110.0, 175.0, Side::Middle);
    assert!(c.pointer(Phase::Down, 110.0, 175.0, Side::Left).sound, "the left button still holds Forward");
    assert_eq!(c.tick(0.016).0, vec!["ActionMoveForward"]);
}
