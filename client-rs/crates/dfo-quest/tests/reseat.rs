//! The re-seat paths over a small world of their own: a town past the Iliac Bay whose layout changes under a bound
//! quest; a record the session holds back; a shared copy's seat drawn on the share's die; and Start's stamps.

use dfo_quest::bind::{Location, Places, Region, TownBuilding};
use dfo_quest::resource::Site;
use dfo_quest::{Dice, Machine, QuestTables, World};
use serde_json::json;

struct Zero;
impl Dice for Zero {
    fn draw(&mut self, _: &str) -> f64 {
        0.0
    }
}

/// A town in region 62 (past the Bay) whose layout and taverns the test changes.
struct Town {
    layout: Option<String>,
    held: bool,
    taverns: Vec<i64>,
}

const MAP: i64 = 9_100_007;
const TAVERN: i64 = 15;

fn far_town() -> Location {
    Location {
        region: 62,
        map_id: MAP,
        location_id: Some(77),
        region_name: "Far Region".into(),
        name: "Far Town".into(),
        pixel: Some((1200.0, 40.0)),
        world_pixel: Some((1200.0, 40.0)),
        buildings: 3,
        directory: vec![TAVERN],
        ..Location::default()
    }
}

impl Places for Town {
    fn current_location(&self) -> Option<Location> {
        Some(far_town())
    }
    fn current_region_index(&self) -> i32 {
        62
    }
    fn region(&self, region: i32) -> Option<Region> {
        (region == 62).then(|| Region {
            name: "Far Region".into(),
            rows: Vec::new(),
        })
    }
    fn location(&self, region: i32, index: usize) -> Option<Location> {
        (region == 62 && index == 0).then(far_town)
    }
    fn town_buildings(&self, map_id: i64) -> Vec<TownBuilding> {
        if map_id != MAP {
            return Vec::new();
        }
        self.taverns
            .iter()
            .map(|&key| TownBuilding {
                key,
                building_type: TAVERN,
                name_seed: key,
                spawn: 1,
                item: 1,
                ..TownBuilding::default()
            })
            .collect()
    }
    fn building_markers(&self, _: i64, key: i64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        (vec![[key as f64, 0.0, 0.0]], vec![[0.0, key as f64, 0.0]])
    }
    fn building_name(&self, _: i64, seed: i64, _: i64, _: i64) -> String {
        format!("The Inn {seed}")
    }
    fn layout_stamp(&self, _: i64) -> Option<String> {
        self.layout.clone()
    }
    fn record_stands(&self, _: i64, layout: Option<&str>) -> bool {
        layout == self.layout.as_deref()
    }
    fn record_held_back(&self, _: i64, _: Option<&str>) -> bool {
        self.held
    }
    fn site_town(&self, region: i32, name: &str) -> Option<Location> {
        (region == 62 && name == "Far Town").then(far_town)
    }
}

/// A world with no places bound: Start's stamps alone.
struct Bare {
    dungeons: i32,
    online: bool,
}

impl World for Bare {
    fn smaller_dungeons_state(&self) -> i32 {
        self.dungeons
    }
    fn is_online(&self) -> bool {
        self.online
    }
}

struct Host {
    town: Town,
    dungeons: i32,
    online: bool,
    took: Vec<u64>,
}

impl World for Host {
    fn places(&mut self) -> Option<&mut dyn Places> {
        Some(&mut self.town)
    }
    fn smaller_dungeons_state(&self) -> i32 {
        self.dungeons
    }
    fn is_online(&self) -> bool {
        self.online
    }
    fn quest_took(&mut self, uid: u64) {
        self.took.push(uid);
    }
}

const SCRIPT: &str = "Quest: RESEAT01\nQRC:\nQuestorOffer:  [1000]\n<ce>Offer.\n\nQBN:\nItem _note_ letter\nPlace _inn_ local tavern\n\
Clock _t_ 10.00:00\n\n--\tQuest start-up:\n\tstart timer _t_\n\tplace item _note_ at _inn_\n\n_t_ task:\n\tend quest\n";

fn tables() -> QuestTables {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dfu-quests/Tables");
    QuestTables::from_dir(&root).expect("quest tables")
}

fn host(taverns: Vec<i64>) -> Host {
    Host {
        town: Town {
            layout: Some("a".into()),
            held: false,
            taverns,
        },
        dungeons: 2,
        online: false,
        took: Vec::new(),
    }
}

fn bound(world: &mut Host) -> (Machine, u64) {
    let mut m = Machine::new(tables(), Box::new(|_| Box::new(Zero)));
    let lines: Vec<String> = SCRIPT.lines().map(str::to_string).collect();
    let q = m
        .parse(&lines, 0, world, Box::new(Zero))
        .expect("it parses");
    let uid = m.start(q, world).expect("it starts");
    (m, uid)
}

fn inn(m: &Machine, uid: u64) -> Site {
    m.quest(uid)
        .and_then(|q| q.resource("inn"))
        .and_then(|r| r.place())
        .and_then(|p| p.site.clone())
        .expect("a site")
}

#[test]
fn a_site_past_the_bay_follows_its_town_into_a_new_layout() {
    let mut world = host(vec![3]);
    let (mut m, uid) = bound(&mut world);
    assert_eq!(
        world.took,
        vec![uid],
        "Start tells the home it took the quest"
    );
    let was = inn(&m, uid);
    assert_eq!((was.building_key, was.layout.as_deref()), (3, Some("a")));
    // the town stands in another layout, its tavern under another key
    m.tick(&mut world); // the placing action links the inn
    world.town.layout = Some("b".into());
    world.town.taverns = vec![8];
    assert_eq!(m.reseat_moved_sites(&mut world), 1);
    let now = inn(&m, uid);
    assert_eq!((now.building_key, now.layout.as_deref()), (8, Some("b")));
    assert_eq!(now.region_index, 62);
    assert_eq!(
        now.world_pixel,
        Some((1200.0, 40.0)),
        "past the Bay the site keeps its own pixel"
    );
    let link = m
        .quest(uid)
        .and_then(|q| q.site_links.iter().find(|l| l.place.name == "inn"))
        .and_then(|l| l.site);
    assert_eq!(link, Some((3, MAP, 8, 0)), "its site link follows");
    assert_eq!(
        m.reseat_moved_sites(&mut world),
        0,
        "a record that stands stays"
    );
}

#[test]
fn a_held_back_record_sleeps_and_wakes() {
    let mut world = host(vec![3]);
    let (mut m, uid) = bound(&mut world);
    world.town.layout = Some("b".into());
    world.town.held = true;
    m.reseat_moved_sites(&mut world);
    assert_eq!(
        inn(&m, uid).building_key,
        0,
        "unseated while its pin is held back"
    );
    world.town.held = false;
    world.town.layout = Some("a".into());
    m.reseat_moved_sites(&mut world);
    assert_eq!(
        inn(&m, uid).building_key,
        3,
        "seated again where its record stands"
    );
}

#[test]
fn a_shared_copy_lands_where_the_share_says() {
    // two members' copies of one share, each re-seated over a town of five taverns: one die, one building
    let mut picks = Vec::new();
    for _ in 0..2 {
        let mut world = host(vec![3]);
        let (mut m, uid) = bound(&mut world);
        if let Some(q) = m.quest_mut(uid) {
            q.share_id = Some("share-7".into());
        }
        m.mark_quest_shared("RESEAT01");
        world.town.layout = Some("b".into());
        world.town.taverns = vec![11, 12, 13, 14, 15];
        m.reseat_moved_sites(&mut world);
        picks.push(inn(&m, uid).building_key);
    }
    let roll =
        dfo_quest::share::seeded_first(dfo_quest::share::string_hash("share-7|reseat|inn|0"));
    assert_eq!(picks[0], picks[1]);
    assert_eq!(picks[0], 11 + (roll * 5.0).floor() as i64);
}

#[test]
fn start_adopts_a_linked_dungeon_size_offline_only() {
    let script = "Quest: DUNG0001\nQRC:\nQuestorOffer:  [1000]\n<ce>Offer.\n\nQBN:\nItem _n_ letter\nPlace _d_ remote dungeon\n\n--\tQuest start-up:\n\tplace item _n_ at _d_\n";
    let lines: Vec<String> = script.lines().map(str::to_string).collect();
    let start = |m: &mut Machine, world: &mut Bare| {
        let mut q = m
            .parse(&lines, 0, world, Box::new(Zero))
            .expect("it parses");
        let mut lists = std::mem::take(&mut q.marker_lists);
        let site = json!({ "siteType": 2, "mapId": 4242, "buildingKey": 0, "magicNumberIndex": 0,
            "questSpawnMarkers": [{ "targetResources": null }], "questItemMarkers": [{ "targetResources": null }], "selectedMarker": { "targetResources": null } });
        if let Some(p) = q.resources.iter_mut().find_map(|r| r.place_mut()) {
            p.site = Site::from_save(&site, &mut lists);
        }
        q.marker_lists = lists;
        let uid = m.start(q, world).expect("it starts");
        m.quest(uid).map(|q| q.smaller_dungeons_state)
    };
    for (online, want) in [(false, Some(3)), (true, Some(1))] {
        let mut world = Bare {
            dungeons: 3,
            online,
        };
        let mut m = Machine::new(tables(), Box::new(|_| Box::new(Zero)));
        assert_eq!(start(&mut m, &mut world), Some(3));
        m.tick(&mut world); // the placing action links the dungeon
        world.dungeons = 1;
        assert_eq!(start(&mut m, &mut world), want, "online {online}");
    }
}

#[test]
fn a_quest_waiting_on_an_npc_listens_to_its_faction_until_it_ends() {
    let script = "Quest: LISTEN01\nQRC:\nQuestorOffer:  [1000]\n<ce>Offer.\n\nQBN:\n\n--\tQuest start-up:\n\n\
_wait_ task:\n\twhen Lady_Brisienna is available\n\tend quest\n";
    let lines: Vec<String> = script.lines().map(str::to_string).collect();
    let mut world = Bare {
        dungeons: 0,
        online: false,
    };
    let mut m = Machine::new(tables(), Box::new(|_| Box::new(Zero)));
    let q = m
        .parse(&lines, 0, &mut world, Box::new(Zero))
        .expect("it parses");
    let uid = m.start(q, &mut world).expect("it starts");
    m.tick(&mut world);
    assert!(
        m.has_faction_listener(352),
        "the wait listens to the NPC's faction"
    );
    m.tombstone_quest_ended(uid, true, &mut world);
    assert!(
        !m.has_faction_listener(352),
        "an ended quest stops listening"
    );
}
