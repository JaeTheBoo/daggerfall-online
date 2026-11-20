//! src/systems/quest/questRepair.js held to the JS (`conformance/rulesd/quest_repair.mjs`).

mod common;
mod quest_kit;

use dfo_quest::quest::SiteLink;
use dfo_quest::resource::{Marker, ResourceKind, Site};
use dfo_quest::{Quest, Symbol};
use dfo_rulesd::systems::quest::quest_repair::*;
use serde_json::{json, Value};

use common::f;

fn marker(q: &mut Quest, m: &Value) -> Marker {
    let targets = m["targets"].as_array().map(|t| {
        q.marker_lists.push(t.iter().map(|n| Symbol::new(n.as_str().unwrap())).collect());
        q.marker_lists.len() - 1
    });
    Marker {
        targets,
        dungeon_x: f(&m["dx"]) as i32,
        dungeon_z: f(&m["dz"]) as i32,
        marker_id: f(&m["id"]) as i64,
        ..Marker::default()
    }
}

fn markers(q: &mut Quest, v: &Value) -> Vec<Marker> {
    v.as_array().map(|a| a.iter().map(|m| marker(q, m)).collect()).unwrap_or_default()
}

fn opt_sym(v: &Value) -> Option<Symbol> {
    v.as_str().map(Symbol::new)
}

fn build(recipe: &Value) -> Vec<Quest> {
    let mut quests = Vec::new();
    for qr in recipe["quests"].as_array().unwrap() {
        let mut q = quest_kit::parse(qr["name"].as_str().unwrap()).unwrap();
        q.uid = f(&qr["uid"]) as u64;
        q.complete = qr["complete"].as_bool().unwrap();
        q.tombstoned = qr["tombstoned"].as_bool().unwrap();
        if qr["shelved"].as_bool().unwrap() {
            q.shelved_at = Some(50);
        }
        q.smaller_dungeons_state = f(&qr["state"]) as i32;
        for t in &mut q.tasks {
            for a in &mut t.actions {
                a.is_complete = false;
            }
        }
        for d in qr["done"].as_array().unwrap() {
            let a = &mut q.tasks[f(&d[0]) as usize].actions[f(&d[1]) as usize];
            assert_eq!(a.kind.type_name(), d[2].as_str().unwrap(), "the action lists differ");
            a.is_complete = true;
        }
        for i in 0..q.resources.len() {
            let name = q.resources[i].symbol.name.clone();
            let v = qr["res"][&name].clone();
            if let Some(p) = qr["places"].get(&name).cloned() {
                let selected = marker(&mut q, &p["selected"]);
                let spawn_markers = markers(&mut q, &p["spawns"]);
                let item_markers = markers(&mut q, &p["items"]);
                if let ResourceKind::Place(pl) = &mut q.resources[i].kind {
                    pl.site = Some(Site {
                        site_type: f(&p["type"]) as i32,
                        map_id: f(&p["map"]) as i64,
                        region_index: f(&p["region"]) as i32,
                        region_name: p["regionName"].as_str().unwrap().into(),
                        location_name: p["location"].as_str().unwrap().into(),
                        selected,
                        spawn_markers,
                        item_markers,
                        ..Site::default()
                    });
                }
                continue;
            }
            let b = |k: &str| v[k].as_bool().unwrap_or(false);
            let hidden = b("hidden");
            match &mut q.resources[i].kind {
                ResourceKind::Person(p) => {
                    p.destroyed = b("destroyed");
                    p.is_individual = b("individual");
                    p.individual_at_home = b("atHome");
                    p.is_questor = b("questor");
                    p.assigned_place = opt_sym(&v["assigned"]);
                    p.home_place = opt_sym(&v["home"]);
                }
                ResourceKind::Item(it) => {
                    it.made_permanent = b("permanent");
                    it.player_dropped = b("dropped");
                }
                ResourceKind::Foe(fo) => {
                    fo.kill_count = f(&v["kills"]) as i32;
                    fo.spawn_count = f(&v["spawns"]) as i32;
                }
                _ => {}
            }
            q.resources[i].hidden = hidden;
            if let Some(foe) = v["givenTo"].as_str() {
                let fi = q.resource_index(foe).unwrap();
                if let ResourceKind::Foe(fo) = &mut q.resources[fi].kind {
                    fo.item_queue.push(Symbol::new(&name));
                }
            }
        }
        quests.push(q);
    }
    for (seq, l) in recipe["links"].as_array().unwrap().iter().enumerate() {
        let uid = f(&l[0]) as u64;
        let q = quests.iter_mut().find(|q| q.uid == uid).unwrap();
        link(q, l[1].as_str().unwrap(), seq as u64);
    }
    quests
}

fn link(q: &mut Quest, place: &str, seq: u64) {
    let sd = q.resource(place).and_then(|r| r.place()).and_then(|p| p.site.clone()).unwrap();
    q.site_links.push(SiteLink { place: Symbol::new(place), site: Some((sd.site_type, sd.map_id, 0, 0)), seq });
}

struct Host<'r> {
    recipe: &'r Value,
    log: Vec<Value>,
    seq: u64,
    built: String,
}

impl Host<'_> {
    fn read(&self, loc: &str) -> Option<DungeonRead> {
        let r = &self.recipe["reads"][loc];
        if r.as_str() == Some("unread") {
            return None;
        }
        let ms = |v: &Value| -> Option<Vec<Marker>> {
            v.as_array().map(|a| {
                a.iter()
                    .map(|m| Marker {
                        dungeon_x: f(&m["dx"]) as i32,
                        dungeon_z: f(&m["dz"]) as i32,
                        marker_id: f(&m["id"]) as i64,
                        ..Marker::default()
                    })
                    .collect()
            })
        };
        let markers = (r["markers"].as_str() != Some("throw"))
            .then(|| DungeonMarkers { spawn: ms(&r["markers"]["spawn"]), item: ms(&r["markers"]["item"]) });
        Some(DungeonRead::Built { distinct: r["distinct"].as_bool().unwrap(), markers })
    }
}

impl RepairHost for Host<'_> {
    fn assign(&mut self, q: &mut Quest, place: &str, target: &str, marker: i32, pref: i32) -> bool {
        self.log.push(json!(["assign", q.uid, place, target, marker, pref, false]));
        let sym = q.resource(target).unwrap().symbol.clone();
        let pi = q.resource_index(place).unwrap();
        let has = q.resources[pi]
            .place()
            .and_then(|p| p.site.as_ref())
            .is_some_and(|s| !s.spawn_markers.is_empty() || !s.item_markers.is_empty());
        if !has {
            return false;
        }
        let handle = q.resources[pi].place().and_then(|p| p.site.as_ref()).and_then(|s| s.selected.targets);
        let h = match handle {
            Some(h) => h,
            None => {
                q.marker_lists.push(Vec::new());
                let h = q.marker_lists.len() - 1;
                if let Some(s) = q.resources[pi].place_mut().and_then(|p| p.site.as_mut()) {
                    s.selected.targets = Some(h);
                }
                h
            }
        };
        q.marker_lists[h].push(sym);
        true
    }
    fn create_site_link(&mut self, q: &mut Quest, place: &str) {
        self.log.push(json!(["link", q.uid, place]));
        self.seq += 1;
        link(q, place, 1000 + self.seq);
    }
    fn discover_location(&mut self, region: &str, location: &str) -> Result<bool, Threw> {
        self.log.push(json!(["discover", region, location]));
        match &self.recipe["discover"][location] {
            Value::Bool(b) => Ok(*b),
            _ => Err(Threw),
        }
    }
    fn has_quest_topics(&self, q: &Quest) -> bool {
        self.recipe["topics"].as_array().unwrap().iter().any(|u| f(u) as u64 == q.uid)
    }
    fn add_quest_topics(&mut self, q: &Quest) {
        self.log.push(json!(["topics", q.uid]));
    }
    fn carries_quest_item(&self, q: &Quest, item: &str) -> bool {
        self.recipe["carried"].as_array().unwrap().iter().any(|c| f(&c[0]) as u64 == q.uid && c[1] == item)
    }
    fn mount_current_site(&mut self) -> Result<bool, Threw> {
        self.log.push(json!(["mount"]));
        match self.recipe["mount"].as_str().unwrap() {
            "throw" => Err(Threw),
            m => Ok(m == "elsewhere"),
        }
    }
    fn dungeon_read(&mut self, _q: &Quest, site: &Site) -> DungeonRead {
        self.read(&site.location_name).unwrap_or(DungeonRead::Unread)
    }
    fn built_markers(&mut self, _q: &Quest, _site: &Site) -> Option<DungeonMarkers> {
        match self.read(&self.built.clone())? {
            DungeonRead::Built { markers, .. } => markers,
            DungeonRead::Unread => None,
        }
    }
}

fn read_markers(q: &Quest, ms: &[Marker]) -> Value {
    Value::Array(
        ms.iter()
            .map(|m| {
                let t = m
                    .targets
                    .and_then(|h| q.marker_lists.get(h))
                    .map(|l| json!(l.iter().map(|s| s.name.clone()).collect::<Vec<_>>()))
                    .unwrap_or(Value::Null);
                json!([t, m.dungeon_x, m.dungeon_z, m.marker_id])
            })
            .collect(),
    )
}

fn state(quests: &[Quest]) -> Value {
    Value::Array(
        quests
            .iter()
            .map(|q| {
                let places: Vec<Value> = q
                    .resources
                    .iter()
                    .filter_map(|r| r.place().map(|p| (r, p)))
                    .map(|(r, p)| {
                        let sd = p.site.as_ref().unwrap();
                        json!([
                            r.symbol.name,
                            read_markers(q, std::slice::from_ref(&sd.selected)),
                            read_markers(q, &sd.spawn_markers),
                            read_markers(q, &sd.item_markers)
                        ])
                    })
                    .collect();
                let assigned: Vec<Value> = q
                    .resources
                    .iter()
                    .filter_map(|r| r.person())
                    .map(|p| p.assigned_place.as_ref().map_or(Value::Null, |s| json!(s.name)))
                    .collect();
                let links: Vec<&str> = q.site_links.iter().map(|l| l.place.name.as_str()).collect();
                json!({ "state": q.smaller_dungeons_state, "places": places, "assigned": assigned, "links": links })
            })
            .collect(),
    )
}

fn linked(links: &[SiteLink]) -> impl Fn(i64) -> bool + '_ {
    move |map| links.iter().any(|l| l.site.is_some_and(|(t, m, _, _)| t == 2 && m == map))
}

#[test]
fn quest_repair_matches_js() {
    common::check("quest_repair.json", 200, run);
}

#[test]
fn quest_relays_match_js() {
    common::check("quest_repair_relays.json", 100, run);
}

fn run(name: &str, args: &[Value]) -> Value {
    {
        if name == "text" {
            let r = &args[0];
            if r.is_null() {
                return json!(quest_repair_text(&RepairReport::default()));
            }
            let u = |k: &str| f(&r[k]) as usize;
            let report = RepairReport {
                quests: u("quests"),
                people: u("people"),
                items: u("items"),
                foes: u("foes"),
                relinked: u("relinked"),
                revealed: u("revealed"),
                topics: u("topics"),
                failed: u("failed"),
                elsewhere: r["elsewhere"].as_bool().unwrap(),
            };
            return json!(quest_repair_text(&report));
        }
        let recipe = &args[0];
        let mut quests = build(recipe);
        let mut host = Host { recipe, log: Vec::new(), seq: 0, built: String::new() };
        let mut out = match name {
            "repair" => {
                let (r, text) = repair_active_quests(quests.iter_mut(), &mut host);
                json!({ "report": {
                    "quests": r.quests, "people": r.people, "items": r.items, "foes": r.foes,
                    "relinked": r.relinked, "revealed": r.revealed, "topics": r.topics, "failed": r.failed,
                    "elsewhere": r.elsewhere, "text": text,
                } })
            }
            "relayOnline" => json!({ "moved": relay_quest_online(&mut quests[0], &mut host) }),
            "relayOnlineAll" => json!({ "count": relay_online_dungeons(quests.iter_mut(), &mut host) }),
            "relayMoved" => {
                let online = args[1].as_bool().unwrap();
                // the links as the pass begins: a re-lay makes none
                let snapshot: Vec<SiteLink> = quests.iter().flat_map(|q| q.site_links.clone()).collect();
                let is_linked = linked(&snapshot);
                json!({ "count": relay_moved_layouts(quests.iter_mut(), &mut host, online, &is_linked) })
            }
            "relayBuilt" => {
                host.built = args[1].as_str().unwrap().into();
                json!({ "count": relay_built_dungeon(quests.iter_mut(), f(&args[2]) as i64, &mut host) })
            }
            _ => panic!("unknown case {name}"),
        };
        out["log"] = Value::Array(host.log);
        out["state"] = state(&quests);
        out
    }
}
