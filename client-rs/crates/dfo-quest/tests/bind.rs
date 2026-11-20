//! A quest bound to a small world past the Iliac Bay (a town and its dungeons in Skyrim), without the game's files:
//! the questor's hall where the player stands, a local tavern, a remote dungeon near the player, a Person's home by
//! Person.cs's house fallback, and the machine's questions about what the quests hold.

use std::path::Path;

use dfo_quest::bind::{
    self, Faction, Inside, Location, NpcData, Places, Region, RegionRow, TownBuilding,
};
use dfo_quest::machine::IndividualSetup;
use dfo_quest::resource::Marker;
use dfo_quest::{Dice, Machine, QuestTables, World};

struct Half;

impl Dice for Half {
    fn draw(&mut self, _: &str) -> f64 {
        0.5
    }
}

const SKYRIM: i32 = 64;
const TOWN: i64 = 873_988_097;
const DUNGEON: i64 = 900_000_001;
const STORY_DUNGEON: i64 = 900_000_002;
const HALL: i64 = 0x0300;
const TAVERN: i64 = 0x01_0001;
const HOUSE: i64 = 0x01_0002;
const BARE_HOUSE: i64 = 0x01_0003;

struct Skyrim;

fn town() -> Location {
    Location {
        region: SKYRIM,
        map_id: TOWN,
        location_id: Some(1),
        region_name: "Skyrim".into(),
        name: "Solitude".into(),
        pixel: Some((1569.0, -430.0)),
        world_pixel: Some((1569.0, -430.0)),
        has_dungeon: false,
        buildings: 3,
        directory: vec![15, 17],
    }
}

impl Places for Skyrim {
    fn current_location(&self) -> Option<Location> {
        Some(town())
    }
    fn current_region_index(&self) -> i32 {
        SKYRIM
    }
    fn current_location_index(&self) -> i32 {
        0
    }
    fn player_pixel(&self) -> Option<(f64, f64)> {
        Some((1569.0, -430.0))
    }
    fn player_inside(&self) -> Inside {
        Inside::Building {
            key: HALL,
            building_type: 11,
            faction_id: 41,
            name: "The Fighters Guild".into(),
        }
    }
    fn nearby_quests(&self) -> bool {
        true
    }
    fn region(&self, r: i32) -> Option<Region> {
        let row = |map_id, location_type, dungeon_type, x, y| {
            Some(RegionRow {
                map_id,
                location_type,
                dungeon_type,
                pixel: Some((x, y)),
            })
        };
        (r == SKYRIM).then(|| Region {
            name: "Skyrim".into(),
            rows: vec![
                row(TOWN, 0, 255, 1569.0, -430.0),
                row(DUNGEON, 7, 3, 1570.0, -431.0),
                row(STORY_DUNGEON, 7, 3, 1569.0, -431.0),
            ],
        })
    }
    fn location(&self, r: i32, index: usize) -> Option<Location> {
        match (r, index) {
            (SKYRIM, 0) => Some(town()),
            (SKYRIM, 1) => Some(Location {
                map_id: DUNGEON,
                location_id: Some(2),
                name: "Bleak Cave".into(),
                pixel: Some((1570.0, -431.0)),
                world_pixel: Some((1570.0, -431.0)),
                has_dungeon: true,
                buildings: 0,
                directory: Vec::new(),
                ..town()
            }),
            _ => None,
        }
    }
    fn town_buildings(&self, map_id: i64) -> Vec<TownBuilding> {
        if map_id != TOWN {
            return Vec::new();
        }
        let b = |key, building_type, spawn, item| TownBuilding {
            key,
            building_type,
            faction_id: 0,
            name_seed: 5,
            spawn,
            item,
        };
        vec![
            b(TAVERN, 15, 1, 1),
            b(HOUSE, 17, 1, 0),
            b(BARE_HOUSE, 17, 0, 0),
        ]
    }
    fn building_markers(&self, _: i64, key: i64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        (vec![[key as f64, 0.0, 1.0]], Vec::new())
    }
    fn dungeon_markers(&self, map_id: i64) -> (Vec<Marker>, Vec<Marker>) {
        let m = Marker {
            marker_id: map_id,
            ..Marker::default()
        };
        (vec![m], Vec::new())
    }
    fn dungeon_barred(&self, map_id: i64) -> bool {
        map_id == STORY_DUNGEON
    }
    fn building_name(&self, _: i64, _: i64, _: i64, _: i64) -> String {
        "The Frozen Mug".into()
    }
    fn name_bank(&self, _: i32) -> i32 {
        2
    }
    fn residence_surname(&mut self, _: i32) -> String {
        "Stormcloak".into()
    }
    fn person_name(&mut self, _: i32, _: i32, seed: i64) -> String {
        format!("N{seed}")
    }
    fn faction(&self, id: i32) -> Option<Faction> {
        let f = |faction_type, name: &str| Faction {
            id,
            faction_type,
            name: name.into(),
            ..Faction::default()
        };
        match id {
            41 => Some(f(2, "The Fighters Guild")),
            242 => Some(f(2, "Nobles")),
            _ => None,
        }
    }
}

struct Bound(Skyrim);

impl World for Bound {
    fn places(&mut self) -> Option<&mut dyn Places> {
        Some(&mut self.0)
    }
}

const SCRIPT: &str = "Quest: BIND01
QRC:

QuestorOffer:  [1000]
Offer.

QBN:
Person _giver_ group Questor
Person _friend_ group Noble female local
Place _inn_ local tavern
Place _dung_ remote dungeon

--	start
	place npc _friend_ at _inn_
";

fn clicked() -> NpcData {
    NpcData {
        hash: 9,
        map_id: TOWN,
        name_seed: 77,
        building_key: HALL,
        faction_id: 41,
        gender: 1,
        layout: None,
        extra: Default::default(),
    }
}

#[test]
fn a_quest_binds_to_a_town_and_a_dungeon_past_the_bay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let tables = QuestTables::from_dir(&root.join("vendor/dfu-quests/Tables")).expect("tables");
    let mut machine = Machine::new(tables, Box::new(|_| Box::new(Half)));
    machine.set_last_npc_clicked(Some(clicked()));
    let mut world = Bound(Skyrim);
    let lines: Vec<String> = SCRIPT.lines().map(str::to_string).collect();
    let quest = machine
        .parse(&lines, 41, &mut world, Box::new(Half))
        .expect("parse");

    // the questor is the clicked NPC, its hall where the player stands
    let giver = quest
        .resource("giver")
        .and_then(|r| r.person())
        .expect("giver");
    assert!(giver.is_questor);
    assert_eq!(
        (giver.faction_id, giver.name_seed, giver.gender),
        (Some(41), 77, 1)
    );
    assert_eq!(giver.display_name, "N77");
    let hall = quest
        .resource("giver_home")
        .and_then(|r| r.place())
        .expect("hall");
    let hall_site = hall.site.as_ref().expect("hall site");
    assert_eq!(
        (hall_site.site_type, hall_site.building_key),
        (bind::SITE_BUILDING, HALL)
    );
    assert!(bind::is_player_here(hall_site, &Skyrim));

    // a noble's palace stands nowhere here: Person.cs's fallback, a house with a marker, named by its family
    let friend = quest
        .resource("friend")
        .and_then(|r| r.person())
        .expect("friend");
    assert_eq!(
        (friend.faction_id, friend.race, friend.gender),
        (Some(242), 3, 1)
    );
    assert_eq!(friend.display_name, "N500");
    let home = quest
        .resource("friend_home")
        .and_then(|r| r.place())
        .expect("home");
    let home_site = home.site.as_ref().expect("home site");
    assert_eq!(home_site.building_key, HOUSE);
    assert_eq!(
        home_site.building_name.as_deref(),
        Some("The Stormcloak Residence")
    );

    // the tavern, its marker read once it was chosen
    let inn = quest.resource("inn").and_then(|r| r.place()).expect("inn");
    let inn_site = inn.site.as_ref().expect("inn site");
    assert_eq!(inn_site.building_key, TAVERN);
    assert_eq!(inn_site.building_name.as_deref(), Some("The Frozen Mug"));
    assert_eq!(inn_site.spawn_markers[0].pos[0], TAVERN as f64);
    assert_eq!(inn_site.world_pixel, Some((1569.0, -430.0)));

    // the remote dungeon: the main story's is never drawn, the site keeps its pixel past the Bay
    let dung = quest
        .resource("dung")
        .and_then(|r| r.place())
        .expect("dungeon");
    let dung_site = dung.site.as_ref().expect("dungeon site");
    assert_eq!(
        (dung_site.site_type, dung_site.map_id),
        (bind::SITE_DUNGEON, DUNGEON)
    );
    assert_eq!(dung_site.world_pixel, Some((1570.0, -431.0)));
    assert_eq!(
        bind::place_macro(dung, 4, &Skyrim),
        Some(Some("Skyrim".to_string()))
    );
    assert_eq!(
        bind::person_macro(
            &quest,
            quest.resource("friend").expect("friend"),
            3,
            &Skyrim
        ),
        Some(Some("Solitude".to_string()))
    );

    // the machine's questions about the quests it holds
    let uid = machine.start(quest, &mut world).expect("start");
    machine.tick(&mut world);
    assert!(machine.is_active_quest_building(TOWN, HOUSE, 17, true));
    assert!(!machine.is_active_quest_building(TOWN, TAVERN, 15, true));
    assert!(machine.is_active_quest_building(TOWN, TAVERN, 15, false));
    let linked = machine.site_links(bind::SITE_BUILDING, TOWN, TAVERN, 0);
    assert_eq!(linked.len(), 1);
    assert_eq!((linked[0].0, linked[0].1.name.as_str()), (uid, "inn"));
    assert_eq!(machine.active_faction_persons(242).len(), 1);
    assert_eq!(
        machine.setup_individual_static_npc(242, false),
        IndividualSetup::NotIndividual
    );
    assert_eq!(
        machine.setup_individual_static_npc(242, true),
        IndividualSetup::Home(Some((uid, "friend".to_string())))
    );
    let (q, r) = machine.last_npc_clicked_questor_of().expect("the questor");
    assert_eq!((q, r.symbol.name.as_str()), (uid, "giver"));
    machine.set_last_npc_clicked(Some(clicked()));
    let giver = machine
        .quest(uid)
        .and_then(|q| q.resource("giver"))
        .expect("giver");
    assert!(giver.player_clicked);
}

#[test]
fn no_places_bound_leaves_the_quest_headless() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let tables = QuestTables::from_dir(&root.join("vendor/dfu-quests/Tables")).expect("tables");
    let mut machine = Machine::new(tables, Box::new(|_| Box::new(Half)));
    let lines: Vec<String> = SCRIPT.lines().map(str::to_string).collect();
    let quest = machine
        .parse(&lines, 0, &mut dfo_quest::Headless, Box::new(Half))
        .expect("parse");
    assert!(quest.resource("giver_home").is_none());
    assert!(quest
        .resource("inn")
        .and_then(|r| r.place())
        .is_some_and(|p| p.site.is_none()));
}
