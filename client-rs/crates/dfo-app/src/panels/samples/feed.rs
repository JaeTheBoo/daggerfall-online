//! The offline viewer's whole feed: every window's sample state and the HUD layers' sample models, as the window
//! crates' own examples fill them. A server-backed source fills the same [`Feed`] from its books.

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::woods::WoodsFile;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, UiImage};
use dfo_ui::travelmap::{pixel_color_index, Filters};
use dfo_ui::TexId;
use dfo_ui_social::chargen::{ChargenView, PickView, StatsView, Step};
use dfo_ui_social::names::{NamePoint, PvpBar};
use dfo_ui_systems::bounty::PaydayNotice;
use dfo_ui_systems::legacy::{legacy_model_options, Heir, Succession};
use dfo_ui_systems::revenant::{Fate, FateOption};
use dfo_ui_world::elitegates as eg;
use dfo_ui_world::heldmap::FindEntry;
use dfo_ui_world::ink::{boundary_segments, build_ink_model, link_segments, mark_kind, InkMark, InkSource};
use dfo_ui_world::inkplan::{Floor, Plan};
use dfo_ui_world::wild::marks::AlertPoint;
use dfo_ui_world::wild::zone::{Anchor, Legend, ZoneInk, ZonePlace};

use super::social_d;
use super::{collections, gate, held, naval, places, professions, progress, restgrim, social_a, social_b, social_c};
use crate::panels::feed::{DungeonSheet, Feed, WildFeed};
use crate::panels::{arena2_palette, arena2_read};

/// Every sample. `up` sends a picture to the GPU (the party's faces, the wardrobe's figure). Of the HUD's layers only
/// a plausible few stand, as a world turns them on: the party, the names over the peers and the chat's peek. A world
/// turns the others on (a ketch run, a starfall, a Super dungeon) in their own feed fields.
pub fn feed(up: &mut dyn FnMut(&UiImage) -> TexId) -> Feed {
    let figure = collections::figure();
    let fig = Art { tex: up(&figure), w: 24.0, h: 48.0 };
    let bay = bay();
    let mut f = Feed {
        chat: Some(Box::new(social_a::Log { open: true })),
        social: Some(Box::new(social_a::Hub)),
        mail: Some(Box::new(social_a::Box1)),
        party: Some(Box::new(social_a::Hud { faces: faces(up) })),
        companions: Some(Box::new(social_a::Retinue)),
        notice: Some(Box::new(social_b::Board { tab_guild: false })),
        market: Some(Box::new(social_c::Board)),
        seat: Some(Box::new(social_c::Wayrest)),
        broker: Some(Box::new(social_c::Stall)),
        stable: Some(Box::new(social_c::Yard)),
        family: Some(Box::new(social_c::House)),
        account: Some(Box::new(social_d::Flow(dfo_ui_social::account::Stage::Out))),
        save: Some(Box::new(social_d::Store)),
        credits: Some(Box::new(social_d::Langs)),
        chargen: Some(chargen()),
        names: names(),
        professions: Some(Box::new(professions::Book)),
        collections: Some(Box::new(collections::Coll)),
        wardrobe: Some(Box::new(collections::Wardrobe(fig))),
        reforge: Some(Box::new(collections::Forge)),
        decor: Some(Box::new(collections::Room)),
        rest: Some(Box::new(restgrim::Sample)),
        bounty: Some(Box::new(progress::Board)),
        payday: Some(payday()),
        questlines: Some(Box::new(progress::Journal)),
        revenants: Some(Box::new(progress::Rvn)),
        fate: Some(fate()),
        growth: Some(Box::new(progress::Grow)),
        legacy: Some((legacy_model_options(true, 0.2), true)),
        succession: Some(succession()),
        town: Some(Box::new(places::Town { buildings: places::town_buildings() })),
        plan: Some(plan()),
        popup: Some(Box::new(places::Trip)),
        pace: Some(Box::new(places::Pace)),
        chart: Some(Box::new(naval::Chart(naval::chart_word()))),
        wild: Some(wild()),
        junction: Some(crate::panels::feed::Junction {
            at: (-1205, -340),
            direction: 0b0000_0001,
            marked: 7,
            settings: Default::default(),
            roads: Box::new(places::Roads),
        }),
        wild_marks: vec![AlertPoint { x: 300.0, y: 200.0, distance: 30.0 }],
        plunder: Some(Box::new(naval::Prize)),
        yard: Some(Box::new(naval::Quay)),
        fleet: Some(Box::new(naval::Fleet)),
        eg_board: Some(Box::new(gate::Boards)),
        eg_start: Some(Box::new(gate::Start)),
        eg_panel: Some(eg_panel()),
        eg_recap: Some(eg_recap()),
        firmament: Some(Box::new(gate::Sky::new())),
        poi: Some(Box::new(places::Ed(dfo_ui_world::poi::editor::Selection::Poi("p1".into())))),
        library: Some(Box::new(places::Shelf(Vec::new()))),
        review: Some(Box::new(places::Queue(Vec::new()))),
        history: Some(Box::new(places::Hist(Vec::new()))),
        uv: Some(Box::new(places::Uv(Vec::new()))),
        ..Feed::default()
    };
    super::desk::fill(&mut f);
    // The potion maker's tiles: the first ingredients of TEXTURE.205 (the ingredients' archive), as the pack's are.
    if let (Some(a2), Some(pal), Some((v, _))) = (dfo_assets::arena2_path(), arena2_palette(), f.potion.as_mut()) {
        let cells = v.ingredients.iter_mut().chain(v.cauldron.iter_mut());
        for (record, cell) in cells.enumerate() {
            let pic = crate::screenart::icon_rgba(&a2, &pal, (205, record as u16 % 7, None));
            cell.icon = pic.ok().map(|p| Art { tex: up(&p), w: p.width as f64, h: p.height as f64 });
        }
    }
    if let Some((bay, regions)) = bay {
        (f.quests, f.tracked_quest, f.find_pixels) = quests(&bay.rows);
        f.ink = Some(bay.model.clone());
        f.region_names = regions;
        f.held = Some(Box::new(bay));
    }
    f
}

/// Two sample quests, the first followed, at Daggerfall and the next place found west of it, and their pixels.
type Quests = (Vec<dfo_ui_marks::quest::QuestView>, Option<String>, Vec<(dfo_ui_marks::quest::Find, (i64, i64))>);
fn quests(rows: &[dfo_ui_world::heldmap::FindEntry]) -> Quests {
    use dfo_ui_marks::quest::{Find, QuestView, Target};
    let Some(home) = rows.iter().find(|r| r.name == "Daggerfall") else { return Default::default() };
    let near = rows
        .iter()
        .filter(|r| r.pixel.0 < home.pixel.0 - 30)
        .min_by_key(|r| (r.pixel.0 - home.pixel.0).pow(2) + (r.pixel.1 - home.pixel.1).pow(2));
    let (mut views, mut pixels) = (Vec::new(), Vec::new());
    for (i, (r, title)) in [(home, "The Lost Amulet"), (near.unwrap_or(home), "A Debt Unpaid")].into_iter().enumerate()
    {
        let find = Find {
            region_index: 0,
            region_name: r.region_name.clone(),
            location_name: r.name.clone(),
            world_pixel: None,
        };
        pixels.push((find.clone(), (r.pixel.0 as i64, r.pixel.1 as i64)));
        let target = Target { location_name: Some(r.name.clone()), find: Some(find), ..Target::default() };
        views.push(QuestView { id: Some(format!("q{i}")), title: title.into(), target, ..QuestView::default() });
    }
    (views, Some("q0".into()), pixels)
}

/// Three faces from FACE##I0.CIF for the party HUD.
fn faces(up: &mut dyn FnMut(&UiImage) -> TexId) -> Vec<Art> {
    let Some(pal) = arena2_read("ART_PAL.COL").and_then(|b| DfPalette::from_file(&b, "ART_PAL.COL").ok()) else {
        return Vec::new();
    };
    let mut faces = Vec::new();
    for (name, rec) in [("FACE00I0.CIF", 3), ("FACE04I0.CIF", 1), ("FACE02I0.CIF", 5)] {
        let mut pics = Vec::new();
        let read = |n: &str| arena2_read(n);
        let Ok(arts) = load_cif_arts(&read, &pal, name, &mut |p| {
            pics.push(p.clone());
            TexId(0)
        }) else {
            continue;
        };
        if let Some(pic) = pics.get(rec.min(arts.len().saturating_sub(1))) {
            faces.push(Art { tex: up(pic), w: pic.width as f64, h: pic.height as f64 });
        }
    }
    faces
}

fn chargen() -> ChargenView {
    ChargenView {
        step: Step::Class,
        race_name: "Breton".into(),
        female: true,
        name: "Ysolde".into(),
        face: 3,
        stats: StatsView {
            values: [55, 61, 48, 70, 52, 45, 66, 50],
            rolled: [55, 58, 48, 70, 52, 45, 66, 50],
            cursor: 1,
            pool: 4,
            free_edit: false,
        },
        class_list: PickView {
            names: ["Mage", "Spellsword", "Battlemage", "Sorcerer", "Healer", "Nightblade", "Bard", "Custom"]
                .map(String::from)
                .to_vec(),
            scroll: 0,
            selected: 2,
        },
        ..ChargenView::default()
    }
}

fn names() -> Vec<NamePoint> {
    vec![
        NamePoint {
            id: "p1".into(),
            name: "Mack".into(),
            x: 260.0,
            y: 300.0,
            scale: 1.0,
            renown: Some(12),
            guild_tag: Some("HND".into()),
            title: Some("founder".into()),
            ..NamePoint::default()
        },
        NamePoint {
            id: "p3".into(),
            name: "Grimkell".into(),
            x: 700.0,
            y: 340.0,
            scale: 0.7,
            bar: Some(PvpBar { health: 15.0, shield: 60.0 }),
            skull: true,
            ..NamePoint::default()
        },
    ]
}

fn payday() -> PaydayNotice {
    PaydayNotice {
        title: "Bounty paid".into(),
        heading: "Wolves at the Fold".into(),
        story: "The reeve counts the pelts and nods. The fold is quiet again.".into(),
        by_mate: Some("Ysolda".into()),
        gold: 1200,
        item: "Steel Longsword".into(),
        tier: "Magic".into(),
        condition: "lightly worn".into(),
    }
}

fn fate() -> Fate {
    let opt = |id: &str, title: &str, label: &str, detail: &str, key: &str| FateOption {
        id: id.into(),
        title: title.into(),
        label: label.into(),
        detail: detail.into(),
        key: key.into(),
        confirm: format!("{title} Grushnak?"),
        verb: title.into(),
        disabled: false,
    };
    Fate {
        name: "Grushnak the Twice-Risen".into(),
        sub: "Rank III \u{b7} Orc Warlord".into(),
        speech: Some("Finish it, then. Or let me go.".into()),
        options: vec![
            opt("kill", "Execute", "Kill", "It dies for good. You take its trophy.", "K"),
            opt("spare", "Spare", "Spare", "It swears to you and fights at your side.", "S"),
        ],
        ..Default::default()
    }
}

fn succession() -> Succession {
    Succession {
        title: "Your line goes on".into(),
        lines: vec!["Sir Aldric has died.".into(), "Choose who carries the name now.".into()],
        choices: vec![Heir {
            key: "a".into(),
            name: "Maren".into(),
            sub: "Daughter, 19".into(),
            act: "Play as Maren".into(),
            confirm: Some("Yes - play as Maren".into()),
            ..Default::default()
        }],
        end: Some(("End the line".into(), "Click again to end the line".into())),
        ..Default::default()
    }
}

/// A revealed plan of three blocks in a row, eight cells to a block, on its first of two floors.
fn plan() -> DungeonSheet {
    let inside = |x: i32, y: i32| (1..23).contains(&x) && (1..7).contains(&y) || (9..15).contains(&x) && y < 16;
    let chains = link_segments(&boundary_segments(&inside, 24, 16));
    let plan = Plan { chains, open_chains: vec![], marks: vec![(4.5, 4.5)], entrance: Some((4.5, 4.5)), walked: None };
    let floors = (0..2).map(|i| Floor { index: i, label: format!("Floor {}", i + 1) }).collect();
    (plan, floors, 0, Some((12.0, 4.0, 1.2)))
}

fn wild() -> WildFeed {
    let mask = places::blob_mask();
    let rings = [places::contours(&mask, 2), places::contours(&mask, 3), places::contours(&mask, 4)];
    let edge = places::contours(&mask, 1);
    let ink = ZoneInk::new(&mask, rings, edge, false, vec![Anchor { x: -1700.0, y: -280.0, ring: 2 }]);
    let place = |x, y, name: &str, kind: &str| ZonePlace { x, y, name: name.into(), kind: kind.into() };
    WildFeed {
        mask,
        ink,
        places: vec![
            place(-1675.0, -272.0, "Imperial City", "city"),
            place(-1712.0, -300.0, "Chorrol", "city"),
            place(-1640.0, -250.0, "Fort Ash", "dungeon"),
        ],
        legend: Legend { ring: 3, laws: true, names: true, can_begin: true },
        words: Box::new(places::Words),
    }
}

fn eg_panel() -> eg::PanelModel {
    eg::PanelModel {
        cards: vec![eg::OfferCard {
            key: 1,
            name: "Ember Edge I".into(),
            line: "Blows burn for 3 seconds.".into(),
            accord: String::new(),
            completes: String::new(),
        }],
        n: 1,
        surplus: 1,
        asks: vec![eg::Ask {
            q: "ready".into(),
            title: "Ready to descend?".into(),
            line: String::new(),
            opts: vec!["Not yet".into(), "Ready".into()],
            left: 24_000.0,
            mine: Some(1),
            tally: vec![1, 2],
        }],
    }
}

fn eg_recap() -> eg::Recap {
    eg::Recap {
        title: "Hall 17 - Redoubt 3 - The Halls of the Dead".into(),
        time: eg::eg_count_text(2_460_000.0),
        why_text: "The company walked home.".into(),
        circles: vec!["Circle 1: + + + + *".into()],
        members: vec![eg::RecapMember {
            numeral: "I".into(),
            name: "Ann".into(),
            falls: 0,
            recall: "held".into(),
            left: "home".into(),
            share: Some("52%".into()),
            healed: Some(1200.0),
        }],
        vestiges: vec!["Ember Edge II".into()],
        capstones: vec![],
        accords: vec!["Cinder Pact".into()],
        opened: 3,
        board: eg::eg_board_line("descent", "few", 4),
    }
}

/// The Bay's sheet inked from MAPS, CLIMATE, POLITIC and WOODS, the player beside Daggerfall, and the regions' names.
pub(crate) fn bay() -> Option<(held::Bay, Vec<String>)> {
    let (mb, cb, pb, wb) =
        (arena2_read("MAPS.BSA")?, arena2_read("CLIMATE.PAK")?, arena2_read("POLITIC.PAK")?, arena2_read("WOODS.WLD")?);
    let maps = MapsFile::new(&mb, &cb, &pb).ok()?;
    let woods = WoodsFile::new(&wb).ok()?;
    // BAY-OWN: the Bay's own 1000x500 grid, read through MAPS and WOODS.
    let land = |x: i32, y: i32| maps.climate_index(x, y) != 223 && woods.height_map_value(x, y) as f64 * 8.0 > 27.2;
    let (mut marks, mut rows) = (Vec::new(), Vec::new());
    // pkg-winrows-mapyards: heldMap.js carriageAt, mapPlacesHost.js carriageTown (online Immersive Travel is loaded)
    let mut places = dfo_assets::arena2_path().map(|a| crate::map_places::MapPlaces::load(&a));
    // pkg-winrows-mapyards end
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        for (name, row) in reg.map_names.iter().zip(&reg.map_table) {
            let (px, py) = longitude_latitude_to_map_pixel(row.longitude as i32, row.latitude as i32);
            let Some(ci) = pixel_color_index(row.location_type, Filters::default()) else { continue };
            marks.push(InkMark {
                x: px as f64 + 0.5,
                y: py as f64 + 0.5,
                color_index: ci as u8,
                kind: mark_kind(ci as u8),
                name: name.clone(),
                port: false,
                carriage: places.as_mut().is_some_and(|m| m.carriage_town(true, f64::from(row.map_id))),
                hub: false,
                seat: false,
            });
            rows.push(FindEntry {
                name: name.clone(),
                region_name: maps.region_name(r as i32).to_string(),
                pixel: (px, py),
                past_bay: false,
                port: false,
                discovered: true,
            });
        }
    }
    let model = build_ink_model(InkSource {
        width: 1000,
        height: 500,
        is_land: &land,
        height_byte: &|x, y| woods.height_map_value(x, y),
        region_at: &|x, y| {
            let p = maps.politic_index(x, y);
            if p >= 128 {
                p - 128
            } else {
                -1
            }
        },
        region_count: 62,
        roads: vec![],
        tracks: vec![],
        marks,
    });
    let d = model.marks.iter().find(|m| m.name == "Daggerfall" && m.color_index == 11)?;
    let player = (d.x + 6.0, d.y + 3.0, 0.8);
    let regions = (0..62).map(|r| maps.region_name(r).to_string()).collect();
    Some((held::Bay { player, model, rows }, regions))
}
