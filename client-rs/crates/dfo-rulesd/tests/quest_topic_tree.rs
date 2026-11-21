//! src/systems/topicTree.js held to the JS (`conformance/rulesd/quest_topic_tree.mjs`): the scripted scenarios step by
//! step - the four lists, the save, the flags and what the tree asked of the world.

mod common;

use std::collections::HashMap;

use dfo_rulesd::systems::topic_tree::*;
use serde_json::{json, Map, Value};

struct Host {
    quests: Map<String, Value>,
    active: Vec<u64>,
    env: Map<String, Value>,
    captions: HashMap<i32, String>,
    effects: Vec<Value>,
}

fn site(v: &Value) -> SiteView {
    SiteView {
        map_id: v["mapId"].as_i64().unwrap(),
        building_key: v["buildingKey"].as_i64().unwrap(),
        building_name: v["buildingName"].as_str().map(str::to_string),
        location_name: v["locationName"].as_str().unwrap().into(),
        region_name: v["regionName"].as_str().unwrap().into(),
    }
}

fn view(r: &Value) -> TopicResource {
    let name = r["name"].as_str().unwrap().to_string();
    let (view, shown) = match r["kind"].as_str().unwrap() {
        "place" => (ResourceView::Place(site(&r["site"])), String::new()),
        "item" => {
            let n = r["item"].as_str().map(str::to_string);
            (ResourceView::Item(n.clone()), n.unwrap_or_default())
        }
        "person" => {
            let p = &r["person"];
            let q = &p["questorData"];
            let pv = PersonView {
                is_questor: p["isQuestor"].as_bool().unwrap(),
                questor_building_key: q["buildingKey"].as_i64().unwrap(),
                questor_map_id: q["mapID"].as_i64().unwrap(),
                questor_context: q["context"].as_i64().unwrap() as i32,
                home_building_name: p["homeBuildingName"].as_str().unwrap().into(),
                assigned_place: p["assigned"].as_str().map(str::to_string),
                home_place: (!p["home"].is_null()).then(|| site(&p["home"])),
                home_region_index: p["homeRegionIndex"].as_i64().unwrap() as i32,
                home_region_name: p["homeRegionName"].as_str().unwrap().into(),
                display_name: p["displayName"].as_str().unwrap().into(),
            };
            let shown = pv.display_name.clone();
            (ResourceView::Person(pv), shown)
        }
        _ => (ResourceView::Other, String::new()),
    };
    TopicResource { name, view, shown_name: shown }
}

impl Host {
    fn quest(&self, id: u64) -> Option<&Value> {
        self.quests.get(&id.to_string())
    }
    fn e(&self, k: &str) -> &Value {
        &self.env[k]
    }
}

impl TopicHost for Host {
    fn quest_exists(&self, id: u64) -> bool {
        self.quest(id).is_some()
    }
    fn quest_shelved(&self, id: u64) -> bool {
        self.quest(id).is_some_and(|q| q["shelved"].as_bool() == Some(true))
    }
    fn resources(&self, id: u64) -> Vec<TopicResource> {
        self.quest(id).map(|q| q["resources"].as_array().unwrap().iter().map(view).collect()).unwrap_or_default()
    }
    fn active_quest_ids(&self) -> Vec<u64> {
        self.active.clone()
    }
    fn current_region_index(&self) -> i32 {
        self.e("regionIndex").as_i64().unwrap() as i32
    }
    fn current_region_name(&self) -> String {
        self.e("regionName").as_str().unwrap().into()
    }
    fn current_location_name(&self) -> String {
        self.e("locationName").as_str().unwrap().into()
    }
    fn current_map_id(&self) -> i64 {
        self.e("mapId").as_i64().unwrap()
    }
    fn is_player_inside(&self) -> bool {
        self.e("inside").as_bool().unwrap()
    }
    fn is_player_inside_castle(&self) -> bool {
        self.e("castle").as_bool().unwrap()
    }
    fn is_player_inside_building(&self) -> bool {
        self.e("insideBuilding").as_bool().unwrap()
    }
    fn current_building_key(&self) -> i64 {
        self.e("buildingKey").as_i64().unwrap()
    }
    fn building_list(&self) -> Vec<BuildingInfo> {
        self.e("buildings")
            .as_array()
            .unwrap()
            .iter()
            .map(|b| BuildingInfo {
                name: b["name"].as_str().unwrap().into(),
                building_type: b["buildingType"].as_i64().unwrap() as i32,
                building_key: b["buildingKey"].as_i64().unwrap(),
                yard: b["yard"].as_str().map(str::to_string),
            })
            .collect()
    }
    fn exterior_buildings(&self) -> Option<Vec<(i32, i32)>> {
        self.e("exterior")
            .as_array()
            .map(|a| a.iter().map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32)).collect())
    }
    fn faction_caption(&self, id: i32) -> String {
        self.captions[&id].clone()
    }
    fn talk_partner(&self) -> Option<TalkPartner> {
        let p = self.e("partner");
        (!p.is_null()).then(|| TalkPartner {
            is_static: p["isStatic"].as_bool().unwrap(),
            name_npc: p["nameNPC"].as_str().unwrap().into(),
            building_key: p["buildingKey"].as_i64().unwrap(),
        })
    }
    fn add_or_replace_quest_progress_rumor(&mut self, id: u64, m: &Value) {
        self.effects.push(json!(["rumor", id, m]));
    }
    fn undiscover_building(&mut self, k: i64, n: Option<&str>) {
        self.effects.push(json!(["undiscover", k, n]));
    }
    fn on_topic_lists_updated(&mut self) {
        self.effects.push(json!(["updated"]));
    }
}

fn err(e: String) -> Value {
    json!({ "error": e })
}

fn check_all(tree: &mut TopicTree, host: &Host) -> Value {
    let mut out = Vec::new();
    for which in 0..2 {
        let n = if which == 0 { tree.list_tell_me_about.len() } else { tree.list_person.len() };
        for i in 0..n {
            let mut it = if which == 0 { tree.list_tell_me_about[i].clone() } else { tree.list_person[i].clone() };
            if it.quest_id != 0 {
                out.push(json!(["know", it.key, tree.check_npc_can_know_about_tell_me_about_topic(&it, host)]));
            }
            let same = tree.check_npc_is_in_same_building_as_topic(&mut it, host);
            out.push(json!(["same", it.key, it.question_type, same]));
            if which == 0 {
                tree.list_tell_me_about[i] = it;
            } else {
                tree.list_person[i] = it;
            }
        }
    }
    for g in 0..tree.list_location.len() {
        let kids = tree.list_location[g].list_child_items.clone().unwrap_or_default();
        let mut done = Vec::new();
        for mut it in kids {
            let same = tree.check_npc_is_in_same_building_as_topic(&mut it, host);
            out.push(json!(["same", it.key, it.question_type, same]));
            done.push(it);
        }
        if tree.list_location[g].list_child_items.is_some() {
            tree.list_location[g].list_child_items = Some(done);
        }
    }
    Value::Array(out)
}

fn run(args: &[Value], captions: &HashMap<i32, String>) -> Value {
    let sc = &args[1];
    let mut host = Host {
        quests: sc["quests"].as_object().unwrap().clone(),
        active: sc["active"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect(),
        env: sc["env"].as_object().unwrap().clone(),
        captions: captions.clone(),
        effects: Vec::new(),
    };
    let mut tree = TopicTree::default();
    let mut last: HashMap<&str, String> = HashMap::new();
    let mut steps = Vec::new();
    for op in args[2].as_array().unwrap() {
        let op = op.as_array().unwrap();
        let a = &op[1..];
        let id = || a[0].as_u64().unwrap_or(0);
        let s = |i: usize| a[i].as_str().unwrap_or("").to_string();
        let answer = match op[0].as_str().unwrap() {
            "addForQuest" => {
                let q = host.quest(id()).cloned().unwrap();
                let rumor = q.get("rumor").cloned().filter(|v| !v.is_null());
                let rs: Vec<(TopicResource, Value, Value)> = q["resources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let g = |k: &str| r.get(k).cloned().unwrap_or(Value::Null);
                        (view(r), g("info"), g("rumors"))
                    })
                    .collect();
                tree.add_quest_topics_for_quest(id(), rumor.as_ref(), &rs, &mut host);
                Value::Null
            }
            "add" => {
                let t = a[2].as_i64().unwrap() as i32;
                tree.add_quest_topic_with_info_and_rumors(id(), &s(1), t, a[3].clone(), a[4].clone(), &mut host);
                Value::Null
            }
            "link" => {
                let t = a[3].as_i64().unwrap() as i32;
                tree.dialog_link_for_quest_info_resource(id(), &s(1), a[2].as_str(), t, &mut host);
                Value::Null
            }
            "dialog" => {
                tree.add_dialog_for_quest_info_resource(id(), a[1].as_str(), a[2].as_bool().unwrap(), &mut host);
                Value::Null
            }
            "remove" => {
                tree.remove_quest_info_topics_for_specific_quest(id());
                Value::Null
            }
            "force" => {
                tree.force_topic_lists_update(&mut host);
                Value::Null
            }
            "assemble" => {
                tree.assemble_topic_lists(a[0].as_bool().unwrap(), &mut host);
                Value::Null
            }
            "reset" => {
                tree.reset_npc_knowledge();
                Value::Null
            }
            "env" => {
                for (k, v) in a[0].as_object().unwrap() {
                    host.env.insert(k.clone(), v.clone());
                }
                Value::Null
            }
            "isBuilding" => serde_json::to_value(tree.is_building_quest_resource(
                a[0].as_i64().unwrap(),
                a[1].as_i64().unwrap(),
                &host,
            ))
            .unwrap(),
            "hint" => {
                let infos = &mut tree.dict_quest_info.iter_mut().find(|(q, _)| *q == id()).unwrap().1;
                infos.iter_mut().find(|(n, _)| *n == s(1)).unwrap().1.hint = a[2].as_i64().unwrap() as i32;
                Value::Null
            }
            "personKey" => match tree.get_person_resource(id(), &s(1), &host) {
                Ok(r) => match r.view {
                    ResourceView::Person(p) => {
                        tree.get_person_building_key(id(), &p, &host).map_or_else(err, |k| json!(k))
                    }
                    _ => Value::Null,
                },
                Err(e) => err(e),
            },
            "buildingType" => {
                tree.get_building_type_for_building_key(a[0].as_i64().unwrap(), &host).map_or_else(err, |t| json!(t))
            }
            "buildingName" => {
                tree.get_building_name_for_building_key(a[0].as_i64().unwrap(), &host).map_or_else(err, |t| json!(t))
            }
            "checks" => check_all(&mut tree, &host),
            "save" => tree.save_data(),
            "restore" => {
                tree.restore_save_data(&a[0], &host);
                Value::Null
            }
            other => panic!("unknown op {other}"),
        };
        let mut keep = |k: &'static str, v: Value| -> Value {
            let text = v.to_string();
            if last.get(k) == Some(&text) {
                return json!("=");
            }
            last.insert(k, text);
            v
        };
        let tell = keep("tell", serde_json::to_value(&tree.list_tell_me_about).unwrap());
        let location = keep("location", serde_json::to_value(&tree.list_location).unwrap());
        let person = keep("person", serde_json::to_value(&tree.list_person).unwrap());
        let thing = keep("thing", serde_json::to_value(&tree.list_thing).unwrap());
        let save = keep("save", tree.save_data());
        steps.push(json!({
            "answer": answer,
            "tell": tell,
            "location": location,
            "person": person,
            "thing": thing,
            "save": save,
            "flags": [tree.rebuild_topic_lists, tree.instant_tell_me_about, tree.instant_location, tree.instant_person, tree.instant_thing],
            "effects": std::mem::take(&mut host.effects),
        }));
    }
    Value::Array(steps)
}

#[test]
fn topic_tree_matches_the_js() {
    let all = common::cases("quest_topic_tree.json");
    let captions: HashMap<i32, String> = all.iter().find(|c| c[0] == "captions").unwrap()[2]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.parse().unwrap(), v.as_str().unwrap().to_string()))
        .collect();
    common::check("quest_topic_tree.json", 5, |name, args| match name {
        "captions" => json!(captions.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>()),
        "infoType" => {
            json!([info_type::PERSON, info_type::LOCATION, info_type::THING, info_type::NOT_SET, info_type::NOT_SET])
        }
        "run" => {
            let out = run(args, &captions);
            if let Ok(d) = std::env::var("QUEST_DUMP") {
                std::fs::write(format!("{d}/{}.json", args[0].as_str().unwrap()), out.to_string()).unwrap();
            }
            out
        }
        _ => panic!("unknown case {name}"),
    });
}
