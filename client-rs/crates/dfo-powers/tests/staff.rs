//! Holds the staff tools' pure rules to the JS: conformance/fixtures/powers/staff.json, written by
//! conformance/powers/staff.mjs.

mod common;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_powers::staff::{
    boss_pilot::{pilot_target, BossPilot, PilotFoe, PilotPeer},
    commands::{self, StaffCommand},
    follow, glow,
    glow::{GlowCommand, HeldItem},
    hook,
    moderation::{self, ModCommand, MuteAnswer, MutedNotices, Peer, Target},
    places::{self, MapRow, StaffMaps, WorldPlace},
    private_report as pr, report_law as law, restart, teleport as tp,
};

fn to(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|x| s(x).to_string()).collect()).unwrap_or_default()
}

fn staff_cmd(c: Option<StaffCommand>) -> Value {
    use StaffCommand as C;
    match c {
        None => Value::Null,
        Some(C::TpPlace(place)) => json!({ "cmd": "tp", "place": place }),
        Some(C::TpPixel { px, py }) => json!({ "cmd": "tp", "px": px, "py": py }),
        Some(C::TpPlayer(player)) => json!({ "cmd": "tp", "player": player }),
        Some(C::Tpa(player)) => json!({ "cmd": "tpa", "player": player }),
        Some(C::God(on)) => json!({ "cmd": "god", "on": on }),
        Some(C::Fly(on)) => json!({ "cmd": "fly", "on": on }),
        Some(C::Heal) => json!({ "cmd": "heal" }),
        Some(C::Pos) => json!({ "cmd": "pos" }),
        Some(C::Staff) => json!({ "cmd": "staff" }),
        Some(C::RelayList) => json!({ "cmd": "relay" }),
        Some(C::Relay { k, v }) => json!({ "cmd": "relay", "k": k, "v": v }),
        Some(C::Error(e)) => json!({ "error": e }),
    }
}

/// The fixture's fake maps.
struct Maps {
    tables: Vec<(i32, Vec<MapRow>)>,
    world: Vec<(i32, Vec<WorldPlace>)>,
}
impl StaffMaps for Maps {
    fn region_rows(&self, region: i32) -> Option<Vec<MapRow>> {
        Some(self.tables.iter().find(|(r, _)| *r == region).map(|(_, t)| t.clone()).unwrap_or_default())
    }
    fn base_location_count(&self, region: i32) -> Option<usize> {
        Some(if region % 2 != 0 { 6 } else { 99 })
    }
    fn region_name(&self, region: i32) -> Option<String> {
        Some(if region % 7 == 3 { String::new() } else { format!("Region {region} {}", "n".repeat(region as usize)) })
    }
    fn region_index_at(&self, x: i32, y: i32) -> Option<f64> {
        Some(if x < 0 { -1.0 } else { f64::from((x + y) % 75) })
    }
    fn places_in_theatre(&self, theatre: i32) -> Vec<WorldPlace> {
        self.world.iter().find(|(t, _)| *t == theatre).map(|(_, p)| p.clone()).unwrap_or_default()
    }
}
fn maps() -> Maps {
    let all = cases("staff.json");
    let d = &all.iter().find(|c| c[0] == "placesData").unwrap()[2];
    let tables = d["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            let rows = t[1].as_array().unwrap().iter().map(|r| MapRow {
                name: s(&r["name"]).into(),
                longitude: f(&r["longitude"]) as i32,
                latitude: f(&r["latitude"]) as i32,
                location_type: f(&r["locationType"]),
            });
            (f(&t[0]) as i32, rows.collect())
        })
        .collect();
    let world = d["world"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            let rows = t[1].as_array().unwrap().iter().map(|p| WorldPlace {
                name: s(&p["name"]).into(),
                place_type: f(&p["type"]),
                location: p["location"].as_f64(),
                px: f(&p["px"]),
                py: f(&p["py"]),
            });
            (f(&t[0]) as i32, rows.collect())
        })
        .collect();
    Maps { tables, world }
}

fn held(v: &Value) -> Option<HeldItem> {
    v.as_object().map(|o| HeldItem {
        name: o.get("name").and_then(Value::as_str).map(str::to_string),
        short_name: o.get("shortName").and_then(Value::as_str).map(str::to_string),
        group: o.get("group").and_then(Value::as_str).unwrap_or("").into(),
        glow_set: None,
    })
}

fn pilot_steps(steps: &[Value]) -> Value {
    let mut p = BossPilot::default();
    let mut out = Vec::new();
    let mut brain = dfo_powers::staff::boss_pilot::PilotBrain { blow_at: Some(5.0), ..Default::default() };
    let peers_of = |v: &Value| -> Vec<PilotPeer> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|c| PilotPeer {
                health: f(&c["health"]),
                feet: c["feet"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]),
            })
            .collect()
    };
    let p3 = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2])];
    for st in steps {
        let a = st.as_array().unwrap();
        match s(&a[0]) {
            "start" => out.push(json!(p.start(s(&a[1]), f(&a[2])))),
            "stop" => {
                p.stop();
                out.push(Value::Null)
            }
            "yaw" => {
                p.set_yaw(f(&a[1]));
                out.push(Value::Null)
            }
            "press" => out.push(json!(p.press(f(&a[1]), f(&a[2])))),
            "lost" => out.push(json!(p.lost(a[1].as_bool()))),
            "target" => out.push(json!(pilot_target(p3(&a[2]), f(&a[6]), &peers_of(&a[3])))),
            op => {
                let o = &a[1];
                let mut foe = PilotFoe {
                    puppet: o["puppet"] == true,
                    dead: o["dead"] == true,
                    raid_key: o["raidKey"].as_str().map(str::to_string),
                    staff_boss: o["staffBoss"] == true,
                    ai: brain.clone(),
                };
                let peers = peers_of(&a[3]);
                let r = if op == "steer" {
                    to(p.steer(&mut foe, p3(&a[2]), &peers, f(&a[4]))
                        .map(|h| json!({ "swing": h.swing, "cast": h.cast })))
                } else {
                    json!(p.holds(&mut foe, s(&a[5]) == "cast", f(&a[4])))
                };
                brain = foe.ai;
                out.push(json!({ "r": r, "brain": {
                    "feet": brain.feet, "moving": brain.moving, "yaw": brain.yaw, "target": brain.target,
                    "_blowSwing": brain.blow_swing, "_blowAt": brain.blow_at,
                }}));
                brain.target = None;
            }
        }
        out.push(json!(p.key()));
    }
    Value::Array(out)
}

#[test]
fn staff_rules_match_the_js() {
    let maps = maps();
    let refusals = cases("staff.json").iter().find(|c| c[0] == "refusals").unwrap()[2].clone();
    check("staff.json", 1000, |name, a| match name {
        "relayCfgKeys" => json!(commands::RELAY_CFG_KEYS),
        "helpLines" => {
            let mut l: Vec<&str> = commands::STAFF_HELP_LINES.to_vec();
            l.push(glow::GLOW_HELP_LINE);
            json!(l)
        }
        "isStaff" => json!(commands::is_staff(&strs(&a[0]))),
        "quietTeleportAllowed" => json!(tp::quiet_teleport_allowed(&strs(&a[0]))),
        "staffPullAllowed" => json!(tp::staff_pull_allowed(&strs(&a[0]))),
        "parseStaffCommand" => staff_cmd(commands::parse_staff_command(s(&a[0]), a[1] == true, a[2] == true)),
        "findPlace" => json!(commands::find_place(&strs(&a[0]), s(&a[1]))),
        "findPlayer" => json!(commands::find_player(&strs(&a[0]), s(&a[1]))),
        "parseGlowCommand" => match glow::parse_glow_command(s(&a[0])) {
            None => Value::Null,
            Some(GlowCommand::Set(w)) => json!({ "cmd": "glow", "word": w }),
            Some(GlowCommand::Error(e)) => json!({ "error": e }),
        },
        "runGlowCommand" => {
            let (mut r, mut l) = (held(&a[0]), held(&a[1]));
            if let Some(r) = r.as_mut() {
                r.glow_set = Some("edge2".into());
            }
            let (line, changed) = glow::run_glow_command([r.as_mut(), l.as_mut()], a[2].as_str());
            json!({ "line": line, "changed": changed,
                "right": r.and_then(|x| x.glow_set), "left": l.and_then(|x| x.glow_set) })
        }
        "restart" => {
            let x = f(&a[0]);
            json!({ "ok": restart::restart_seconds_ok(x), "text": x.is_finite().then(|| restart::restart_soon_text(x)) })
        }
        "parseModCommand" => match moderation::parse_mod_command(s(&a[0])) {
            None => Value::Null,
            Some(ModCommand::Mute { name, minutes }) => json!({ "op": "mute", "name": name, "minutes": minutes }),
            Some(ModCommand::Unmute { name }) => json!({ "op": "unmute", "name": name }),
            Some(ModCommand::Error(e)) => json!({ "error": e }),
        },
        "resolveTarget" => {
            let peers: Vec<Peer> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| Peer { name: s(&p["name"]).into(), sub: p["sub"].as_str().map(str::to_string) })
                .collect();
            match moderation::resolve_target(&peers, s(&a[1])) {
                Ok(t) => json!({ "sub": t.sub, "name": t.name }),
                Err(e) => json!({ "error": e }),
            }
        }
        "mutedText" => json!(moderation::muted_text(f(&a[0]), f(&a[1]))),
        "mutedNotices" => {
            let mut n = MutedNotices::default();
            json!(a[0].as_array().unwrap().iter().map(|st| n.say(f(&st[0]), f(&st[1]))).collect::<Vec<_>>())
        }
        "refusals" => a[0].as_array().map(|_| refusals.clone()).unwrap(),
        "muteNamed" => {
            let r = &a[0];
            let answer = MuteAnswer {
                ok: r["ok"] == true,
                error: r["error"].as_str().map(str::to_string),
                order: r.pointer("/data/order").and_then(Value::as_str).map(str::to_string),
                name: r.pointer("/data/name").and_then(Value::as_str).map(str::to_string),
            };
            let who = Target { sub: "acct-bob-1".into(), name: "Bob".into() };
            json!(moderation::mute_named_line(&who, f(&a[1]), &answer, f(&a[2]) as usize, |w| s(&refusals[w])
                .to_string()))
        }
        "reportWordsOf" => match law::report_words_of(&a[0], &a[1], &a[2]) {
            Ok(w) => to(w),
            Err(e) => json!({ "error": e }),
        },
        "reportContextOf" => to(law::report_context_of(&a[0])),
        "reportHead" => to(law::report_head(&a[0])),
        "reportInboxHead" => to(law::report_inbox_head(&a[0])),
        "reportWhole" => to(law::report_whole(&a[0])),
        "reportIds" => json!({ "id": law::report_id_ok(s(&a[0])), "rid": law::report_rid_ok(s(&a[0])) }),
        "mintReportRid" => {
            let b: Vec<u8> = a[0].as_array().unwrap().iter().map(|x| f(x) as u8).collect();
            json!(pr::mint_report_rid(&b.try_into().unwrap()))
        }
        "reportStateText" => json!(pr::report_state_text(s(&a[0]))),
        "reportKindText" => json!(pr::report_kind_text(s(&a[0]))),
        "reportContext" => to(pr::report_context(s(&a[0]), s(&a[1]), a[2] == true)),
        "relaySupport" => {
            let v = a[0].as_str().unwrap_or("null");
            json!({ "follow": follow::follow_supported(v), "tp": tp::staff_teleport_supported(v),
                "pull": tp::staff_pull_supported(v), "abyss": tp::staff_abyss_world_supported(v) })
        }
        "whereNoteDue" => json!(follow::where_note_due(f(&a[0]), f(&a[1]), a[2] == true)),
        "noteRoom" => to(follow::note_room(&a[0])),
        "noteWhere" => json!(follow::note_where(&a[0])),
        "validFollowSay" => to(follow::valid_follow_say(&a[0])),
        "placesData" => cases("staff.json").iter().find(|c| c[0] == "placesData").unwrap()[2].clone(),
        "placeKind" => json!(places::place_kind(f(&a[0]))),
        "staffPlaces" => with_tag(to(places::staff_places(Some(&maps), f(&a[0]))), "places"),
        "staffPlacesNoMaps" => {
            // the JS keeps the registry apart from the maps; the host here hands both, so a page with a registry and
            // no maps is the maps' places with no tables and no names
            struct Registry<'a>(&'a Maps);
            impl StaffMaps for Registry<'_> {
                fn region_rows(&self, _: i32) -> Option<Vec<MapRow>> {
                    None
                }
                fn base_location_count(&self, _: i32) -> Option<usize> {
                    None
                }
                fn region_name(&self, _: i32) -> Option<String> {
                    None
                }
                fn region_index_at(&self, _: i32, _: i32) -> Option<f64> {
                    None
                }
                fn places_in_theatre(&self, t: i32) -> Vec<WorldPlace> {
                    self.0.places_in_theatre(t)
                }
            }
            with_tag(to(places::staff_places(Some(&Registry(&maps)), f(&a[0]))), "places")
        }
        "staffHere" => {
            let (x, y) = (f(&a[0]), f(&a[1]));
            let px = (x.fract() == 0.0).then_some((x as i32, y as i32));
            with_tag(to(places::staff_here(Some(&maps), px)), "here")
        }
        "staffHereNone" => with_tag(to(places::staff_here(None, Some((1, 1)))), "here"),
        "notePlace" => to(tp::note_place(&a[0])),
        "staffTpLine" => {
            let who = tp::TpWho {
                name: s(&a[0]["name"]).into(),
                via: a[0]["via"].as_str().map(str::to_string),
                fb: a[0]["fb"].as_str().map(str::to_string),
            };
            json!(tp::staff_tp_line(&who))
        }
        "staffDestinationKey" => json!(tp::staff_destination_key(&a[0])),
        "staffTpErrorText" => json!(tp::staff_tp_error_text(s(&a[0]))),
        "staffPullLines" => json!([tp::staff_pull_line(s(&a[0])), tp::STAFF_PULLED_LINE]),
        "validTags" => to(hook::valid_tags(&a[0])),
        "pilot" => pilot_steps(a[0].as_array().unwrap()),
        other => panic!("no Rust rule for {other}"),
    });
}

/// An answer with the door's `dfoStaff` word on it, as the JS writes it.
fn with_tag(mut v: Value, word: &str) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.insert("dfoStaff".into(), json!(word));
    }
    v
}

#[test]
fn a_boss_target_past_the_bay_reads_the_same_numbers() {
    // the pilot reads scene metres, which are the same past the Bay; the place picker keys provinces by region 62+
    let peers = [PilotPeer { health: 5.0, feet: Some([1.0, 0.0, 3.0]) }];
    assert_eq!(pilot_target([0.0, 0.0, 0.0], 0.0, &peers), Some(0));
    assert!(places::region_of(70.0).is_some());
}
