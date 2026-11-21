use super::*;
use crate::places::Kind;

/// A host frame at `eye` with nothing loaded.
pub(crate) fn frame<'a>(
    view: &'a dfo_intent::WorldView,
    store: &'a crate::store::Store,
    eye: [f64; 3],
) -> HostFrame<'a> {
    HostFrame {
        dt: 0.05,
        wall_ms: 0.0,
        view,
        eye,
        fwd: [0.0, 0.0, 1.0],
        outside: false,
        loaded: None,
        sea: None,
        enhanced: false,
        own_sounds: false,
        paused: false,
        fog: [0.0; 3],
        store,
    }
}

fn bare(kind: Kind) -> Loaded {
    Loaded {
        textures: Vec::new(),
        scene: Default::default(),
        entry: Pose { eye: [1.0, 2.0, 3.0], yaw: 0.0, pitch: 0.0 },
        kind,
        ambient: [1.0; 3],
        lights: Vec::new(),
        sky_base: None,
        ground: None,
        town: None,
        door_meshes: Vec::new(),
        graves: Vec::new(),
        model_meshes: Vec::new(),
        people: Vec::new(),
        people_flats: Vec::new(),
    }
}

/// A door at `x`, its centre a metre up, facing -z.
fn door_at(x: f64) -> Door {
    let mut matrix = [0.0; 16];
    (0..4).for_each(|i| matrix[i * 5] = 1.0);
    matrix[12] = x;
    Door { matrix, centre: [0.0, 1.0, 0.0], normal: [0.0, 0.0, -1.0], size: [0.1, 2.0, 1.0] }
}

fn way(kind: DoorType) -> WayDoor {
    WayDoor {
        door: door_at(0.0),
        kind,
        block: "RESIAM01.RMB".into(),
        record: 2,
        cell: [1, 0],
        map_id: 7,
        tavern: false,
        building: None,
    }
}

fn street() -> Place {
    Place::Exterior { px: 1, py: 2, region: "R".into(), location: "L".into() }
}

#[test]
fn a_press_on_a_door_walks_in_and_another_walks_out() {
    let (street, room) = (street(), Place::Interior { block: "RESIAM01.RMB".into(), record: 2 });
    let mut h = InteriorHosts::new(None);
    assert_eq!(h.want(Some(street.clone())), Some(street.clone()));
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    h.doors = Some(vec![way(DoorType::Building)]);
    let keep = vec![Intent::Jump, Intent::Activate];
    // too far: said, and the press is the door's
    assert_eq!(h.take_door(keep.clone(), Some(&street), [0.0, 1.0, -10.0], [0.0, 0.0, 1.0]), vec![Intent::Jump]);
    assert!(h.pending.is_none());
    // looking away: the press goes on to the source
    assert_eq!(h.take_door(keep.clone(), Some(&street), [0.0, 1.0, -2.0], [0.0, 0.0, -1.0]), keep);
    assert_eq!(h.take_door(keep.clone(), Some(&street), [0.0, 1.0, -2.0], [0.0, 0.0, 1.0]), vec![Intent::Jump]);
    assert_eq!(h.want(Some(street.clone())), Some(room.clone()), "the step's place shows");
    let mut l = bare(Kind::Interior);
    h.arrive(Some(&room), &mut l);
    assert_eq!(l.entry.eye, [1.0, 2.0, 3.0], "no ARENA2: the room's own entry stands");
    let mut out = HostOut::default();
    h.step(&frame(&dfo_intent::WorldView::default(), &Default::default(), [0.0; 3]), &mut out);
    assert_eq!(out.says, vec![doors::TOO_FAR_TEXT.to_string(), NOTHING_OF_VALUE_TEXT.to_string()]);
    assert_eq!(h.want(Some(street.clone())), Some(room.clone()), "a source that names the street: the room stays");
    assert_eq!(h.want(Some(room.clone())), Some(room.clone()), "a source that took the entry: its own");
    // out through the room's door, onto the street the source named
    h.doors = Some(vec![way(DoorType::Building)]);
    assert!(h.take_door(vec![Intent::Activate], Some(&street), [0.0, 1.7, -1.0], [0.0, 0.0, 1.0]).is_empty());
    assert!(matches!(h.pending, Some(Step { how: Way::Street { at: Some(_), .. }, .. })));
    assert_eq!(h.want(Some(street.clone())), Some(street.clone()));
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    assert_eq!((h.want(Some(street.clone())), h.inside.as_ref()), (Some(street), None));
}

#[test]
fn a_source_that_moves_elsewhere_ends_the_room() {
    let (street, room) = (street(), Place::Interior { block: "RESIAM01.RMB".into(), record: 2 });
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    h.doors = Some(vec![way(DoorType::Building)]);
    h.take_door(vec![Intent::Activate], Some(&street), [0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    let far = Place::Exterior { px: 9, py: 9, region: String::new(), location: String::new() };
    assert_eq!(h.want(Some(far.clone())), Some(far.clone()), "a trip before the room showed");
    assert!(h.pending.is_none() && h.inside.is_none());
    h.take_door(vec![Intent::Activate], Some(&street), [0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    h.want(Some(street.clone()));
    h.arrive(Some(&room), &mut bare(Kind::Interior));
    assert_eq!(h.want(Some(far.clone())), Some(far));
    assert!(h.inside.is_none());
}

fn arena2() -> Option<PathBuf> {
    let a = dfo_assets::arena2_path();
    if a.is_none() {
        eprintln!("skipped: no ARENA2 (set ARENA2_PATH)");
    }
    a
}

/// From `eye`, the ray straight at door `d`'s centre.
fn at_door(eye: [f64; 3], d: &Door) -> [f32; 3] {
    let p = door_world_position(d);
    let v = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
    let l = dist2(p, eye).sqrt();
    v.map(|c| (c / l) as f32)
}

#[test]
fn a_town_door_leads_into_its_room_and_back_out_in_front_of_it() {
    let Some(a) = arena2() else { return };
    // BAY-OWN: the viewer's names alone, no world pixel.
    let street = Place::Exterior { px: i32::MAX, py: 0, region: "Daggerfall".into(), location: "Arkbridge".into() };
    let mut h = InteriorHosts::new(Some(a.clone()));
    // noon: the street's houses stand unlocked (building_is_unlocked's hours)
    h.world.minute = 720;
    let mut town = crate::places::load(&a, &street, false).unwrap();
    h.arrive(Some(&street), &mut town);
    let ways = h.doors_here();
    let w = ways.iter().find(|w| w.kind == DoorType::Building).expect("a building door with a room").clone();
    let (p, n) = (door_world_position(&w.door), door_world_normal(&w.door));
    let eye = [p[0] + n[0] * 2.0, p[1], p[2] + n[2] * 2.0];
    let ev = eye.map(|v| v as f32);
    assert!(h.take_door(vec![Intent::Activate], Some(&street), ev, at_door(eye, &w.door)).is_empty());
    // a greeting's box holds the step until it shuts
    (h.popup, h.held) = (None, false);
    let room = h.want(Some(street.clone())).unwrap();
    assert_eq!(room, Place::Interior { block: w.block.clone(), record: w.record });
    let mut inside = crate::places::load(&a, &room, false).unwrap();
    h.arrive(Some(&room), &mut inside);
    let landed = inside.entry.eye.map(f64::from);
    // the landing stands 0.75 m in front of one of the room's doors
    let exits = h.doors_here();
    let near = exits.iter().map(|x| dist2(door_world_position(&x.door), landed)).fold(f64::INFINITY, f64::min);
    assert!(near.sqrt() < 1.5, "landed {:.2} m from the room's nearest door", near.sqrt());
    // out through that door
    let out = exits.iter().min_by(|x, y| {
        dist2(door_world_position(&x.door), landed).total_cmp(&dist2(door_world_position(&y.door), landed))
    });
    let dir = at_door(landed, &out.unwrap().door);
    assert!(h.take_door(vec![Intent::Activate], Some(&street), inside.entry.eye, dir).is_empty());
    assert_eq!(h.want(Some(street.clone())), Some(street.clone()));
    let mut back = crate::places::load(&a, &street, false).unwrap();
    h.arrive(Some(&street), &mut back);
    let e = back.entry.eye.map(f64::from);
    let flat = ((e[0] - p[0]).powi(2) + (e[2] - p[2]).powi(2)).sqrt();
    assert!(flat < 2.5, "out {flat:.2} m from the door walked in by");
    assert!(h.inside.is_none());
}

#[test]
fn a_dungeons_exit_leads_out_in_front_of_its_entrance_and_the_entrance_back_in() {
    let Some(a) = arena2() else { return };
    // BAY-OWN: the viewer's names alone, no world pixel.
    let (region, location) = ("Daggerfall".to_string(), "Privateer's Hold".to_string());
    let street = Place::Exterior { px: i32::MAX, py: 0, region: region.clone(), location: location.clone() };
    let hold = doors::dungeon_place(&a, &street).expect("the hold's row has a dungeon");
    let mut h = InteriorHosts::new(Some(a.clone()));
    let mut inside = crate::places::load(&a, &hold, false).unwrap();
    h.arrive(Some(&hold), &mut inside);
    let exits = h.doors_here();
    let x = exits.first().expect("an exit door").door;
    let (p, n) = (door_world_position(&x), door_world_normal(&x));
    let eye = [p[0] + n[0] * 1.5, p[1], p[2] + n[2] * 1.5];
    assert!(h.take_door(vec![Intent::Activate], Some(&hold), eye.map(|v| v as f32), at_door(eye, &x)).is_empty());
    assert_eq!(h.want(Some(hold.clone())), Some(street.clone()));
    let mut out = crate::places::load(&a, &street, false).unwrap();
    let town_entry = out.entry.eye;
    h.arrive(Some(&street), &mut out);
    assert_ne!(out.entry.eye, town_entry, "landed at the entrance, not the town's middle");
    let gates: Vec<WayDoor> = h.doors_here().into_iter().filter(|w| w.kind == DoorType::DungeonEntrance).collect();
    let e = out.entry.eye.map(f64::from);
    let g = gates
        .iter()
        .min_by(|x, y| dist2(door_world_position(&x.door), e).total_cmp(&dist2(door_world_position(&y.door), e)));
    let g = g.expect("the entrance").door;
    assert!(dist2(door_world_position(&g), e).sqrt() < 2.5);
    // and in again through the entrance
    assert!(h.take_door(vec![Intent::Activate], Some(&street), out.entry.eye, at_door(e, &g)).is_empty());
    assert_eq!(h.want(Some(street.clone())), Some(hold));
}

#[test]
fn a_shut_house_refuses_the_press_and_an_online_swing_does_not_give() {
    let street = street();
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    // a house (18) at three in the morning: shut
    let shop = Building { building_type: 18.0, faction_id: 0.0, quality: 10.0, ..Default::default() };
    h.doors = Some(vec![WayDoor { building: Some(shop), ..way(DoorType::Building) }]);
    h.world = DoorWorld {
        minute: 180,
        level: 1.0,
        lockpick: 5.0,
        online: true,
        steal: false,
        served: false,
        presentation: 1,
        ..Default::default()
    };
    let (eye, fwd) = ([0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&street), eye, fwd), vec![]);
    assert!(h.pending.is_none());
    assert_eq!(h.take_door(vec![Intent::Attack], Some(&street), eye, fwd), vec![Intent::Attack], "the swing goes on");
    assert!(h.pending.is_none());
    let mut out = HostOut::default();
    h.step(&frame(&dfo_intent::WorldView::default(), &Default::default(), [0.0; 3]), &mut out);
    assert_eq!(out.says[0], dfo_sysa::building_locks::LOCKED_EXTERIOR_DOOR_TEXT);
    assert_eq!(out.says.len(), 2);
    assert_eq!(out.cues.len(), 1, "the bash sounds");
    // in Steal mode the shut door asks the lockpick, and the window's word that it opened walks in
    h.world.steal = true;
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&street), eye, fwd), vec![]);
    let (lock, key) = h.pick.take().expect("the lockpick asked");
    assert_eq!(lock, 5.0);
    assert!(key.starts_with("front:7:"), "{key}");
    let opened = crate::hosts::windows::ask("lockpick", "opened", &[&key, "frontDoor"]);
    assert_eq!(h.take_door(vec![opened.clone()], Some(&street), eye, fwd), vec![opened]);
    assert!(matches!(h.pending, Some(Step { how: Way::Room { .. }, .. })), "picked: in");
    h.pending = None;
    h.world.steal = false;
    // at noon it stands open: the press walks in, and a swing at an open door walks in too
    h.world.minute = 720;
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&street), eye, fwd), vec![]);
    assert!(matches!(h.pending, Some(Step { how: Way::Room { building: Some(_), .. }, .. })));
}

#[test]
fn a_rooms_action_door_swings_with_its_sound_and_its_people_stand() {
    let room = Place::Interior { block: "RESIAM01.RMB".into(), record: 2 };
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&room), &mut bare(Kind::Interior));
    h.doors = Some(Vec::new());
    let person = doors::RoomPerson {
        pos: [1.0, 0.0, 1.0],
        archive: 182,
        record: 0,
        faction_id: 0.0,
        position: 0,
        raw: [0; 3],
        flags: 0,
        quest_person: false,
    };
    let action = doors::ActionDoor { door: door_at(0.0), open_rotation: 512 };
    h.lay_room(&doors::Room {
        enter: None,
        marker_points: Vec::new(),
        flats: Vec::new(),
        doors: Vec::new(),
        markers: Vec::new(),
        treasure: Vec::new(),
        people: vec![person.clone()],
        action_doors: vec![action],
        shelves: Vec::new(),
    });
    let (eye, fwd) = ([0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    assert!(h.take_door(vec![Intent::Activate], Some(&room), eye, fwd).is_empty());
    assert!(h.action_doors[0].1, "open");
    assert_eq!(h.take_door(vec![Intent::Attack], Some(&room), eye, fwd), vec![Intent::Attack]);
    let mut out = HostOut::default();
    h.step(&frame(&dfo_intent::WorldView::default(), &Default::default(), [0.0; 3]), &mut out);
    let clips: Vec<_> = out
        .cues
        .iter()
        .map(|c| match c {
            dfo_audio::cues::Cue::Play3d { clip: dfo_audio::cues::Clip::Index(i), .. } => *i,
            _ => 0,
        })
        .collect();
    assert_eq!(clips, [94, 7]);
    assert_eq!(h.still_flats(), vec![(182, 0, [1.0, 0.0, 1.0])]);
    h.piles.0.push((
        "treasure:0".into(),
        [2.0, 0.0, 2.0],
        context::treasure_source(
            0,
            Building { building_type: 15.0, faction_id: 0.0, quality: 1.0, ..Default::default() },
            None,
        ),
    ));
    assert_eq!(h.still_flats()[1], (204, 0, [2.0, 0.0, 2.0]), "a pile wears the clothing archive's first record");
    assert_eq!(out.room_people, vec![person]);
    // the pile on the ray: its stock asked
    let ask = h.take_door(vec![Intent::Activate], Some(&room), [2.0, 0.5, 0.5], [0.0, 0.0, 1.0]);
    let Some(Intent::Ui(a)) = ask.first() else { panic!("{ask:?}") };
    assert_eq!((a.screen.as_str(), a.verb.as_str(), a.args[0].as_str()), ("stock", "open", "treasure:0"));
    assert_eq!(a.args[1], r#"{"k":"treasure","i":0,"bt":15}"#);
}

#[test]
fn a_wall_between_the_eye_and_the_door_stops_the_press() {
    let street = street();
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    h.doors = Some(vec![way(DoorType::Building)]);
    // a wall half a metre in front of the eye, across the ray
    h.walls = doors::Walls(vec![[[-5.0, -5.0, -1.5], [5.0, -5.0, -1.5], [0.0, 5.0, -1.5]]]);
    let (eye, fwd) = ([0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&street), eye, fwd), vec![Intent::Activate]);
    assert!(h.pending.is_none());
    h.walls = doors::Walls::default();
    assert!(h.take_door(vec![Intent::Activate], Some(&street), eye, fwd).is_empty());
}

#[test]
fn a_served_bash_asks_the_seat_and_its_answer_opens_the_door() {
    let street = street();
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    let house = Building { building_type: 18.0, faction_id: 0.0, quality: 10.0, ..Default::default() };
    h.doors = Some(vec![WayDoor { building: Some(house), ..way(DoorType::Building) }]);
    h.world = DoorWorld {
        minute: 180,
        level: 1.0,
        lockpick: 5.0,
        online: true,
        steal: false,
        served: true,
        presentation: 1,
        ..Default::default()
    };
    let (eye, fwd) = ([0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    assert_eq!(h.take_door(vec![Intent::Attack], Some(&street), eye, fwd), vec![Intent::Attack]);
    let f = h.bash_ask.take().expect("the seat is asked");
    assert_eq!(
        (f["t"].as_str(), f["k"].as_str(), f["q"].as_u64(), f["o"].as_u64(), f["lv"].as_i64()),
        (Some("deed"), Some("bs"), Some(1), Some(0), Some(5))
    );
    assert!(h.pending.is_none(), "the door waits on the seat");
    h.bash_answered(2, true, Some(&street), [0.0, 1.0, -2.0]);
    assert!(h.pending.is_none(), "another ask's answer");
    h.bash_answered(1, true, Some(&street), [0.0, 1.0, -2.0]);
    assert!(matches!(h.pending, Some(Step { how: Way::Room { .. }, .. })), "the door gave");
}

#[test]
fn a_greetings_box_holds_the_step_until_it_shuts() {
    let (street, room) = (street(), Place::Interior { block: "RESIAM01.RMB".into(), record: 2 });
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&street), &mut bare(Kind::Exterior));
    h.doors = Some(vec![way(DoorType::Building)]);
    h.take_door(vec![Intent::Activate], Some(&street), [0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    (h.popup, h.held) = (Some(vec!["Welcome.".into()]), true);
    assert_eq!(h.want(Some(street.clone())), Some(street.clone()), "held behind the box");
    assert!(!h.held(), "the box is not up yet");
    h.popup.take();
    assert!(h.held());
    h.release();
    assert_eq!(h.want(Some(street.clone())), Some(room));
}

#[test]
fn a_dungeons_room_identity_keys_its_pings_to_its_map_and_size() {
    let Some(a) = arena2() else { return };
    // BAY-OWN: the viewer's names alone, no world pixel.
    let street =
        Place::Exterior { px: i32::MAX, py: 0, region: "Daggerfall".into(), location: "Privateer's Hold".into() };
    let hold = doors::dungeon_place(&a, &street).expect("the hold's row has a dungeon");
    let id = doors::dungeon_identity(&a, &hold).expect("a Bay dungeon has an identity");
    assert_eq!(id["kind"], "dungeon");
    assert!(doors::dungeon_identity(&a, &street).is_none(), "a street is no dungeon");
    let room = doors::dungeon_room(&a, &street).unwrap();
    let ping = dfo_society::party_ping::ping_place(Some("dungeon"), Some(&id), None).expect("a dungeon ping place");
    assert_eq!(ping.space, "dungeon");
    // the ping's room is the relay room's map and size (`dungeon:m<id>.m` and `d:<id>.medium`)
    let map = room.trim_start_matches("dungeon:m").split('.').next().unwrap().to_string();
    assert!(ping.k.starts_with(&format!("d:{map}.")), "{} vs {room}", ping.k);
}

#[test]
fn a_palace_shelf_reads_the_hall_of_records_where_the_seats_keep_one() {
    let room = Place::Interior { block: "PALAAM01.RMB".into(), record: 0 };
    let mut h = InteriorHosts::new(None);
    h.arrive(Some(&room), &mut bare(Kind::Interior));
    h.doors = Some(Vec::new());
    h.lay_room(&doors::Room {
        enter: None,
        marker_points: Vec::new(),
        flats: Vec::new(),
        doors: Vec::new(),
        markers: Vec::new(),
        treasure: Vec::new(),
        people: Vec::new(),
        action_doors: Vec::new(),
        shelves: vec![door_at(0.0)],
    });
    let (eye, fwd) = ([0.0, 1.0, -2.0], [0.0, 0.0, 1.0]);
    let palace =
        context::Building { building_type: PALACE, faction_id: 0.0, quality: 0.0, ground: 0.0, town_blocks: 0.0 };
    // a house's shelf, or a palace's with no seat here, is geometry
    h.building = Some(context::Building { building_type: 17.0, ..palace });
    h.records_here = true;
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&room), eye, fwd), vec![Intent::Activate]);
    h.building = Some(palace);
    h.records_here = false;
    assert_eq!(h.take_door(vec![Intent::Activate], Some(&room), eye, fwd), vec![Intent::Activate]);
    assert!(!h.take_shelf());
    h.records_here = true;
    assert!(h.take_door(vec![Intent::Activate], Some(&room), eye, fwd).is_empty());
    assert!(h.take_shelf());
    assert!(!h.take_shelf(), "taken once");
}

#[test]
fn a_tavern_rooms_people_take_dressed_looks() {
    let Some(a) = arena2() else { return };
    let room = doors::room_of(&a, "TVRNAL01.RMB", 0).expect("the tavern room");
    let file = people::factions(&a).expect("FACTION.TXT");
    let b = bodies::Bodies::of(&room.people, &file, bodies::RoomKeys { region_race: 1, ..Default::default() });
    assert!(!room.people.is_empty() && b.looks.iter().any(Option::is_some), "{:?}", room.people);
}

#[test]
fn no_house_is_kept_from_the_street_or_a_closed_room() {
    let h = InteriorHosts::new(None);
    assert_eq!(h.book_house([0.0; 3], true, false), None);
    assert_eq!(h.book_house([0.0; 3], true, true), None);
}

#[test]
fn a_towns_street_people_leave_its_billboards_and_take_looks() {
    let Some(a) = arena2() else { return };
    let built = dfo_scene::build::load_block(&a, "WITCAA02.RMB").expect("a coven block");
    assert!(!built.people.is_empty() && !built.people_billboards.is_empty());
    let mut town = Loaded::from_built(built, Kind::Exterior);
    let flats: usize = town.scene.billboards.iter().map(|b| b.bases.len()).sum();
    town.people_back();
    let back: usize = town.scene.billboards.iter().map(|b| b.bases.len()).sum();
    assert!(back > flats && town.people.is_empty());
    let built = dfo_scene::build::load_block(&a, "WITCAA02.RMB").expect("a coven block");
    let people: Vec<_> = built.people.iter().map(|t| super::street_person(&t.person).0).collect();
    let file = people::factions(&a).expect("FACTION.TXT");
    let b = bodies::Bodies::of(&people, &file, bodies::RoomKeys { region_race: 1, ..Default::default() });
    assert_eq!(b.looks.len(), people.len());
}

#[test]
fn a_quest_person_stands_in_the_lane_with_the_quest_mark() {
    let mut h = InteriorHosts::new(None);
    h.factions = Some(Default::default());
    let i = h.stand_quest_person(182, 2, [1.0, 0.0, 1.0], 0.0, [10, 0, 10]);
    assert!(h.people[i].0.quest_person);
    assert_eq!(h.marks.people.len(), 1);
    h.free_quest_person(i);
    assert!(!h.people[i].1.is_active());
    let file = dfo_assets::faction::FactionFile::default();
    let keys = bodies::RoomKeys { region_race: 1, ..Default::default() };
    assert!(
        bodies::look_of(&h.people[i].0, &file, keys).is_some(),
        "a quest's person takes a body by the quest's word"
    );
}

#[test]
fn a_greeting_reads_the_players_standing_and_a_rolled_variant() {
    let save =
        serde_json::json!({ "factionRep": { "dict": { "40": { "id": 40, "rep": 35 } } }, "biographyReactionMod": 2 });
    let s = people::Standing::of(&save);
    let mut file = dfo_assets::faction::FactionFile::default();
    let mut f = dfo_assets::faction::Faction::default();
    (f.id, f.rep, f.sgroup) = (40, -50, 2);
    file.factions.push(f);
    assert_eq!(s.reaction(&file, 40), 37.0);
    assert_eq!(s.reaction(&file, 41), 0.0);
    let Some(a) = arena2() else { return };
    let (lo, hi) = (people::greeting(&a, 37.0, 0.0), people::greeting(&a, 37.0, 0.999));
    assert!(!lo.is_empty() && !hi.is_empty());
    assert_ne!(people::greeting(&a, -30.0, 0.0), lo, "a refusal under the refuse band");
}

#[test]
fn a_quest_person_whose_quest_is_gone_is_freed() {
    let mut h = InteriorHosts::new(None);
    h.factions = Some(Default::default());
    let street = Place::Exterior { px: 1, py: 1, region: String::new(), location: String::new() };
    let room = Place::Interior { block: "RESIAM01.RMB".into(), record: 2 };
    h.shown = Some(room.clone());
    h.inside = Some(Inside { street, place: room, door: door_at(0.0), siblings: Vec::new(), building: Some((7, 300)) });
    let person = h.stand_quest_person(182, 2, [0.0; 3], 0.0, [0; 3]);
    h.quest_stood.push(quest_mount::Stood { quest_uid: 9, symbol: "_npc_".into(), person });
    h.mount_quests(&[]);
    assert!(h.quest_stood.is_empty() && !h.people[person].1.is_active());
}
