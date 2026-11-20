//! The game server's feature hosts held to the JS: every scenario `conformance/net.gshosts.mjs` recorded off the real
//! createGs*Host (fixtures/net/gshosts.json) is replayed step by step on the Rust host, with the same fake world:
//! every frame sent, every call the JS made on the game's fakes (as the Rust host's events) and the state must match.

use dfo_net::gs_hosts::foes::{Companion, FoesEvent, FoesHost, HitRoute};
use dfo_net::gs_hosts::led::{LedEvent, LedFoe, LedHost, LedPump, LedWorld};
use dfo_net::gs_hosts::loot::LootHost;
use dfo_net::gs_hosts::magic::{
    self, Cast, CastCtx, FoeView, Item, MagicEvent, MagicHost, Spell, Token,
};
use dfo_net::gs_hosts::vitals::{door_claims, DoorSeen, Vitals, VitalsCtx, VitalsHost};
use dfo_net::gs_hosts::wear::{WearEvent, WearHost, WearNow};
use dfo_net::gs_hosts::{Mode, RoomAt};
use dfo_wire::gs::down::read_down;
use dfo_wire::gs::other::{GS_VIT_ITEMS, GS_VIT_PLACES};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net/gshosts.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

/// Numbers compared as JS numbers: 3 and 3.0 are one.
fn num(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

fn eq(got: Value, want: &Value, what: &str) {
    assert_eq!(num(&got), num(want), "{what}");
}

/// A socket that takes frames while open.
struct Sock {
    open: bool,
    sent: Vec<String>,
}
impl Sock {
    fn new() -> Self {
        Self {
            open: true,
            sent: Vec::new(),
        }
    }
    fn send(&mut self) -> impl FnMut(&Value) -> bool + '_ {
        |f| {
            if self.open {
                self.sent.push(dfo_net::js::stringify(f));
            }
            self.open
        }
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn xyz(v: &Value) -> [f64; 3] {
    let a = v.as_array().expect("a point");
    [f(&a[0]), f(&a[1]), f(&a[2])]
}
fn mode_of(m: &str) -> Mode {
    match m {
        "dungeon" => Mode::Dungeon,
        "interior" => Mode::Interior,
        "exterior" => Mode::Exterior,
        _ => Mode::Other,
    }
}
fn records(sc: &Value) -> &Vec<Value> {
    sc["records"].as_array().expect("records")
}

#[test]
fn constants_match_the_js() {
    let c = &fixture()["constants"];
    assert_eq!(
        c["GS_FOES_MS"].as_u64(),
        Some(u64::from(dfo_net::gs_hosts::foes::GS_FOES_MS))
    );
    assert_eq!(
        c["GS_FOE_OWNER"].as_str(),
        Some(dfo_net::gs_hosts::foes::GS_FOE_OWNER)
    );
    assert_eq!(
        c["WEAR_LOOK_MS"].as_f64(),
        Some(dfo_net::gs_hosts::wear::WEAR_LOOK_MS)
    );
    assert_eq!(
        c["SERVED_COSTS_KEPT"].as_u64(),
        Some(magic::SERVED_COSTS_KEPT as u64)
    );
    assert_eq!(
        c["LED_REPORT_MS"].as_f64(),
        Some(dfo_net::gs_hosts::led::LED_REPORT_MS)
    );
    assert_eq!(
        c["LED_ASK_AGAIN_MS"].as_f64(),
        Some(dfo_net::gs_hosts::led::LED_ASK_AGAIN_MS)
    );
    assert_eq!(
        c["LED_ASK_LOST_MS"].as_f64(),
        Some(dfo_net::gs_hosts::led::LED_ASK_LOST_MS)
    );
    assert_eq!(
        c["GS_LED_MAX"].as_u64(),
        Some(dfo_wire::gs::GS_LED_MAX as u64)
    );
}

// ---------------------------------------------------------------- vitals

fn seen_of(v: &Value) -> DoorSeen {
    DoorSeen {
        evade: v["evade"].as_str().map(str::to_string),
        kept: v["kept"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|k| (k[0].as_str().unwrap_or_default().to_string(), f(&k[1])))
            .collect(),
        shield: v["shield"].as_f64().unwrap_or(0.0),
        save: v["save"].as_str().map(str::to_string),
        mercy: v["mercy"] == json!(true),
    }
}

fn pools(v: &Value) -> Vitals {
    Vitals {
        health: f(&v["h"]),
        max_health: f(&v["hm"]),
        magicka: f(&v["m"]),
        max_magicka: f(&v["mm"]),
        fatigue: f(&v["f"]),
        max_fatigue: f(&v["fm"]),
    }
}
fn pools_json(v: &Vitals) -> Value {
    let n = |x: f64| if x.is_nan() { Value::Null } else { json!(x) };
    json!({"h": n(v.health), "hm": n(v.max_health), "m": n(v.magicka), "mm": n(v.max_magicka), "f": n(v.fatigue), "fm": n(v.max_fatigue)})
}

#[test]
fn vitals_match_the_js() {
    let fx = fixture();
    for c in fx["vitals"]["claims"].as_array().unwrap() {
        let got = door_claims(f(&c["w"]), &seen_of(&c["seen"]));
        eq(json!(got), &c["claims"], &format!("doorClaims {c}"));
    }
    for sc in fx["vitals"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = VitalsHost::new();
        let mut sock = Sock::new();
        let (mut live, mut mode, mut cv) = (true, Mode::Dungeon, 0u32);
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            let at = f(&step["at"]);
            sock.sent.clear();
            let mut vit = pools(&rec["before"]);
            let mut events = Vec::new();
            match step["op"].as_str().unwrap() {
                "welcome" => host.welcome(step["counted"] == json!(true)),
                "live" => live = step["live"] == json!(true),
                "mode" => mode = mode_of(step["mode"].as_str().unwrap()),
                "cv" => cv = step["cv"].as_u64().unwrap() as u32,
                "set" => vit = pools(&rec["state"]["pools"]),
                "pump" => {
                    let ctx = VitalsCtx {
                        live,
                        mode,
                        cast_seen: cv,
                    };
                    events.push(json!(host.pump(at, &ctx, &vit, &mut sock.send())));
                }
                "tick" => {
                    if host.timer_at().is_some_and(|t| t <= at) {
                        let ctx = VitalsCtx {
                            live,
                            mode,
                            cast_seen: cv,
                        };
                        host.fire_timer(at, &ctx, &vit, &mut sock.send());
                    }
                }
                "harm" => {
                    if let Some((w, _seed)) = host.saw_open(&step["frame"]) {
                        host.saw_close(w, &[]);
                    }
                    events.push(json!(true));
                }
                "vit" => events.push(json!(host.apply(&step["frame"], &mut vit).is_some())),
                "item" => {
                    let t = f(&step["template"]);
                    if GS_VIT_ITEMS.contains(&t) {
                        host.item_used(
                            t,
                            &VitalsCtx {
                                live,
                                mode,
                                cast_seen: cv,
                            },
                        );
                    }
                }
                "place" => {
                    let c = f(&step["code"]);
                    if GS_VIT_PLACES.contains(&c) {
                        host.place_used(
                            c,
                            &VitalsCtx {
                                live,
                                mode,
                                cast_seen: cv,
                            },
                        );
                    }
                }
                "sock" => sock.open = step["open"] == json!(true),
                "stop" => host.stop(),
                op => panic!("vitals: {op}"),
            }
            let what = format!("{name}: step {i} {step}");
            eq(json!(sock.sent), &rec["sent"], &format!("{what}: sent"));
            eq(json!(events), &rec["events"], &format!("{what}: answers"));
            eq(
                json!({"on": host.on(), "timerAt": host.timer_at(), "pools": pools_json(&vit)}),
                &rec["state"],
                &format!("{what}: state"),
            );
        }
    }
}

// ---------------------------------------------------------------- foes

#[test]
fn foes_match_the_js() {
    use dfo_net::gs_hosts::foes::{
        ally_blow, ally_of, corpse_spell, encounter_blow, hit_of, layout_blow,
    };
    let fx = fixture();
    for b in fx["foes"]["blows"].as_array().unwrap() {
        let v = &b["b"];
        let what = format!("blow {v}");
        assert_eq!(layout_blow(v), b["layout"] == json!(true), "{what}: layout");
        assert_eq!(
            encounter_blow(v),
            b["encounter"] == json!(true),
            "{what}: encounter"
        );
        assert_eq!(ally_blow(v), b["ally"] == json!(true), "{what}: ally");
        assert_eq!(
            corpse_spell(v),
            b["corpse"] == json!(true),
            "{what}: corpse"
        );
        if v.get("i")
            .and_then(Value::as_f64)
            .is_some_and(|i| i.fract() == 0.0)
        {
            eq(
                hit_of(v).unwrap_or(Value::Null),
                &b["hit"],
                &format!("{what}: hit"),
            );
        }
        if v.is_object() {
            let c = Companion {
                dead: false,
                feet: Some([1.005, 0.0, -2.4449]),
                mobile_type: Some(260.0),
            };
            eq(
                ally_of(v, Some(&c)).unwrap_or(Value::Null),
                &b["allyOf"],
                &format!("{what}: ally frame"),
            );
        }
    }
    for sc in fx["foes"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = FoesHost::new();
        let mut sock = Sock::new();
        let mut mode = Mode::Dungeon;
        let mut unquiet = [true; 3];
        let mut companion = Companion {
            dead: false,
            feet: Some([1.234, 2.5, -3.456]),
            mobile_type: Some(260.0),
        };
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            sock.sent.clear();
            let mut calls: Vec<Value> = Vec::new();
            let mut out = Value::Null;
            let dungeon = mode == Mode::Dungeon;
            let land = |e: FoesEvent, calls: &mut Vec<Value>, unquiet: &mut [bool; 3]| match e {
                FoesEvent::AuthorityOff => calls.push(json!(["authority", false])),
                FoesEvent::OwnFoe(i) => unquiet[i] = false,
                FoesEvent::Apply(d) => calls.push(json!(["applyDungeonFoes", "gs", d])),
                FoesEvent::Harm(h) => calls.push(json!(["servedFoeBlow", h["i"]])),
                FoesEvent::Calm { .. } | FoesEvent::Blow(_) => {}
            };
            let route = |r: HitRoute, kind: &str, data: &Value, calls: &mut Vec<Value>| match r {
                HitRoute::Relay => {
                    calls.push(json!([kind, data]));
                    json!("relay")
                }
                HitRoute::Taken(b) => json!(b),
            };
            match step["op"].as_str().unwrap() {
                "welcome" => {
                    if let Some(e) = host.welcome(step["on"] == json!(true)) {
                        land(e, &mut calls, &mut unquiet);
                    }
                }
                "mode" => mode = mode_of(step["mode"].as_str().unwrap()),
                "apply" => {
                    let evs = host.apply(&step["data"], dungeon, Some(2.0));
                    out = json!(!evs.is_empty());
                    for e in evs {
                        land(e, &mut calls, &mut unquiet);
                    }
                }
                "calm" => {
                    let read = read_down(&step["frame"]) == Some(true);
                    assert_eq!(json!(read), rec["out"][1], "{name}: step {i}: calm read");
                    assert_eq!(
                        host.calm(&step["frame"], dungeon).is_some(),
                        read && host.live() && dungeon,
                        "{name}: step {i}: calm"
                    );
                    out = rec["out"].clone();
                }
                "harm" => {
                    out = json!(host.harm(&step["frame"], dungeon).is_some_and(|e| {
                        land(e, &mut calls, &mut unquiet);
                        true
                    }));
                }
                "blow" => out = json!(host.blow(&step["frame"], dungeon).is_some()),
                "hit" => {
                    let data = &step["data"];
                    let c = (data["ac"] == json!(4)).then_some(&companion);
                    out = route(
                        host.route_hit(data, dungeon, c, &mut sock.send()),
                        "relayHit",
                        data,
                        &mut calls,
                    );
                }
                "act" => {
                    let data = &step["data"];
                    out = route(
                        host.route_act(data, dungeon, &mut sock.send()),
                        "relayAct",
                        data,
                        &mut calls,
                    );
                }
                "dead" => companion.dead = step["dead"] == json!(true),
                "stop" => host.stop(),
                op => panic!("foes: {op}"),
            }
            let what = format!("{name}: step {i} {step}");
            eq(json!(sock.sent), &rec["sent"], &format!("{what}: sent"));
            eq(json!(calls), &rec["calls"], &format!("{what}: calls"));
            eq(out, &rec["out"], &format!("{what}: out"));
            eq(
                json!({"live": host.live(), "unquiet": unquiet}),
                &rec["state"],
                &format!("{what}: state"),
            );
        }
    }
}

// ---------------------------------------------------------------- loot

#[test]
fn loot_matches_the_js() {
    let fx = fixture();
    for sc in fx["loot"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = LootHost::new();
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            let mut calls = Vec::new();
            let mut out = Value::Null;
            match step["op"].as_str().unwrap() {
                "welcome" => host.welcome(step.get("key"), step["lb"] == json!(true)),
                "apply" => {
                    let (read, ev) = host.apply(&step["frame"], &dfo_wire::gs::room::TrustItems);
                    if let Some(dfo_net::gs_hosts::loot::LootEvent::Words { k, l }) = ev {
                        calls.push(json!(["gs", {"k": k, "l": l}]));
                    }
                    out = json!(read);
                }
                "askWent" => {
                    if let Some(lane) = host.lane_mut() {
                        lane.ask_went(
                            step["canon"].as_str().unwrap(),
                            f(&step["g"]),
                            f(&step["at"]),
                        );
                    }
                }
                "stop" => host.stop(),
                op => panic!("loot: {op}"),
            }
            let state = host.lane().map(|lane| {
                let due: Vec<bool> = step["due"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|d| lane.ask_due(d[0].as_str().unwrap(), f(&d[1]), f(&d[2])))
                    .collect();
                let refused: Vec<Option<&str>> = step["refused"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|id| lane.refused_text(id.as_str().unwrap()))
                    .collect();
                json!({
                    "key": lane.key, "served": lane.served,
                    "bonus": lane.bonus.iter().map(|(k, r)| json!([k, {"g": r.g, "pieces": r.pieces, "h": r.h}])).collect::<Vec<_>>(),
                    "uids": lane.uids.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
                    "whys": lane.whys.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
                    "fresh": lane.fresh.iter().collect::<Vec<_>>(),
                    "bases": lane.bases.iter().map(|(k, b)| json!([k, {"g": b.g, "h": b.h, "items": b.items, "full": b.full}])).collect::<Vec<_>>(),
                    "asked": lane.asked.iter().map(|(k, (g, at, n))| json!([k, {"g": g, "at": at, "n": n}])).collect::<Vec<_>>(),
                    "due": due, "refused": refused,
                })
            });
            let what = format!("{name}: step {i} {step}");
            eq(json!(calls), &rec["calls"], &format!("{what}: calls"));
            eq(out, &rec["out"], &format!("{what}: out"));
            eq(json!(state), &rec["state"], &format!("{what}: state"));
        }
    }
}

// ---------------------------------------------------------------- wear

fn worn_of(state: &Value) -> (Vec<(String, u32)>, Vec<u32>) {
    let worn = state["worn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p[0].as_str().unwrap().to_string(),
                p[1].as_u64().unwrap() as u32,
            )
        })
        .collect();
    let keep = state["keep"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_u64().unwrap() as u32)
        .collect();
    (worn, keep)
}

#[test]
fn wear_matches_the_js() {
    let fx = fixture();
    for sc in fx["wear"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = WearHost::new();
        let mut sock = Sock::new();
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            sock.sent.clear();
            let mut said: Vec<&str> = Vec::new();
            let now = worn_of(&rec["state"]);
            match step["op"].as_str().unwrap() {
                "welcome" => host.welcome(),
                "pump" => {
                    let look = || now.clone();
                    host.pump(
                        &WearNow {
                            now: f(&step["at"]),
                            look: &look,
                        },
                        &mut sock.send(),
                    );
                }
                "unequip" => host.equip_changed(),
                "worn" => {
                    if let Some(WearEvent::Refused(line)) =
                        host.worn(&step["frame"], |_| now.clone())
                    {
                        said.push(line);
                    }
                }
                "kit" => host.kit(&step["frame"]),
                "sock" => sock.open = step["open"] == json!(true),
                "stop" => host.stop(),
                op => panic!("wear: {op}"),
            }
            let what = format!("{name}: step {i} {step}");
            eq(json!(sock.sent), &rec["sent"], &format!("{what}: sent"));
            eq(json!(said), &rec["said"], &format!("{what}: said"));
        }
        // the kits the server told, as the last frames left them: the app dresses each peer in them
        assert_eq!(host.kits().len(), 0, "{name}: the stop let the kits go");
    }
}

#[test]
fn a_kit_is_kept_by_its_id() {
    let mut host = WearHost::new();
    let row = json!({"templateIndex": 3, "group": "Armor", "equipSlot": 2, "material": 1});
    host.kit(&json!({"t": "kit", "k": [["peer-aa-1", [row]], ["peer-bb-2", []]]}));
    host.kit(&json!({"t": "kit", "k": [["peer-aa-1", null], ["x", []]]}));
    assert_eq!(
        host.kits().len(),
        2,
        "a frame its reader refuses changes nothing"
    );
    host.kit(&json!({"t": "kit", "k": [["peer-bb-2", null], ["peer-aa-1", [row, row]]]}));
    assert_eq!(host.kits().keys().collect::<Vec<_>>(), vec!["peer-aa-1"]);
}

// ---------------------------------------------------------------- magic

#[test]
fn magic_matches_the_js() {
    let fx = fixture();
    let book: Vec<Value> = fx["magic"]["book"].as_array().unwrap().clone();
    let gift: Vec<bool> = fx["magic"]["gift"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g == &json!(true))
        .collect();
    let items: Vec<Item> = fx["magic"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| Item {
            uid: i["uid"].as_str().map(str::to_string),
            place: i["place"].as_u64().map(|p| p as usize),
        })
        .collect();
    let to = |p: [f64; 3]| [p[0] / 2.0, p[1], p[2] / 2.0];
    let (at, world) = (RoomAt::At([10.0, 0.0, 10.0]), RoomAt::To(&to));
    for sc in fx["magic"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = MagicHost::new();
        let mut sock = Sock::new();
        let (mut live, mut mode) = (true, Mode::Dungeon);
        let (mut health, mut magicka) = (50.0, 40.0);
        let mut tokens: Vec<(String, Token)> = Vec::new();
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            sock.sent.clear();
            let mut calls = Vec::new();
            let mut said: Option<&str> = None;
            let mut out = Value::Null;
            let frame = match mode {
                Mode::Interior => Some(&at),
                Mode::Exterior => Some(&world),
                _ => None,
            };
            let ctx = CastCtx {
                live,
                mode,
                frame,
                book: &book,
            };
            let sp = step["spell"].as_u64().map(|s| s as usize);
            let spell = sp.map(|s| Spell {
                value: &book[s],
                at: Some(s),
                gift_only: gift[s],
            });
            let token_of = |tokens: &mut Vec<(String, Token)>, t: &Value| -> Option<usize> {
                let id = t.as_str()?;
                if let Some(at) = tokens.iter().position(|(k, _)| k == id) {
                    return Some(at);
                }
                let cost = (id != "free").then_some(7.0);
                tokens.push((
                    id.to_string(),
                    Token {
                        id: tokens.len() as u64,
                        cost,
                        served: None,
                    },
                ));
                Some(tokens.len() - 1)
            };
            let foe_gs = |foe: &Value| {
                (foe["held"] == json!(true))
                    .then(|| foe["_gs"].as_i64())
                    .flatten()
            };
            match step["op"].as_str().unwrap() {
                "live" => live = step["live"] == json!(true),
                "mode" => mode = mode_of(step["mode"].as_str().unwrap()),
                "set" => {
                    health = step["set"]["health"].as_f64().unwrap_or(health);
                    magicka = step["set"]["magicka"].as_f64().unwrap_or(magicka);
                }
                "cast" => {
                    let cast = Cast {
                        spell: spell.unwrap(),
                        eye: xyz(&step["eye"]),
                        dir: xyz(&step["dir"]),
                        free: step["free"] == json!(true),
                        elsewhere: step["elsewhere"] == json!(true),
                        item: step["item"].as_u64().map(|k| items[k as usize].clone()),
                    };
                    let t = token_of(&mut tokens, &step["token"]);
                    let token = t.map(|t| &mut tokens[t].1);
                    out = json!(host.cast(&cast, token, &ctx, &mut sock.send()));
                }
                "gift" => {
                    let t = token_of(&mut tokens, &step["token"]).unwrap();
                    let ids: Vec<String> = step["ids"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|s| s.as_str().unwrap().into())
                        .collect();
                    out = json!(host.gift(&tokens[t].1, &ids, &ctx, &mut sock.send()));
                }
                "land" => {
                    let t = token_of(&mut tokens, &step["token"]);
                    let token = t.map(|t| tokens[t].1.clone());
                    out = json!(host.land(
                        &spell.unwrap(),
                        foe_gs(&step["foe"]),
                        token.as_ref(),
                        &ctx,
                        &mut sock.send()
                    ));
                }
                "raise" => {
                    out = json!(host.raise(
                        &spell.unwrap(),
                        xyz(&step["eye"]),
                        xyz(&step["dir"]),
                        &ctx,
                        &mut sock.send()
                    ))
                }
                "ally" => {
                    let id = step["id"].as_str().unwrap();
                    out = json!(host.ally(
                        &spell.unwrap(),
                        xyz(&step["eye"]),
                        xyz(&step["dir"]),
                        id,
                        &ctx,
                        &mut sock.send()
                    ));
                }
                "holds" => {
                    let foe = &step["foe"];
                    let view = FoeView {
                        companion: !foe["companion"].is_null(),
                        owned_by_other: !foe["_ownFrom"].is_null(),
                        puppet: foe["puppet"] == json!(true),
                        led_held: (foe["held"] == json!(true)).then(|| foe["_gs"].as_i64()),
                    };
                    out = json!(host.holds(&ctx, Some(&view), spell.as_ref()));
                }
                "verdict" => {
                    let (read, ev) = host.verdict(&step["frame"], &mut magicka, 60.0);
                    if ev == Some(MagicEvent::Refused) {
                        said = Some(magic::SPELL_REFUSED_TEXT);
                    }
                    out = json!(read);
                }
                "gain" => {
                    if let Some(MagicEvent::Gain { h, f, m, .. }) =
                        host.gain(&step["frame"], health)
                    {
                        calls.push(json!(["restore", h, f, m]));
                    }
                }
                "rounds" => {
                    let ev = host.rounds(&step["frame"], live);
                    out = json!(ev.is_some());
                    if let Some(MagicEvent::Rounds(r)) = ev {
                        calls.push(json!(["round", r]));
                    }
                }
                "landing" => {
                    // the page names no spell record here (node holds no SPELLS.STD), and the book holds no key 5
                    out = json!(match magic::landing(&step["frame"]) {
                        None => "undefined",
                        Some(magic::Landing::Own { bk, bh, .. }) => {
                            let named = book
                                .get(bk as usize)
                                .is_some_and(|s| dfo_wire::gs::pure::spell_key(s) == bh)
                                || book.iter().any(|s| dfo_wire::gs::pure::spell_key(s) == bh);
                            if named {
                                "function"
                            } else {
                                "null"
                            }
                        }
                        Some(_) => "null",
                    });
                }
                "welcome" => {
                    host.welcome();
                }
                op => panic!("magic: {op}"),
            }
            host.flush(&ctx, &mut sock.send());
            let what = format!("{name}: step {i} {step}");
            eq(json!(sock.sent), &rec["sent"], &format!("{what}: sent"));
            eq(json!(calls), &rec["calls"], &format!("{what}: calls"));
            eq(json!(said), &rec["said"], &format!("{what}: said"));
            eq(out, &rec["out"], &format!("{what}: out"));
            let served: Vec<Value> = tokens.iter().map(|(_, t)| json!(t.served)).collect();
            let want: Vec<Value> = rec["state"]["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["served"].clone())
                .collect();
            eq(json!(served), &json!(want), &format!("{what}: tokens"));
            eq(
                json!({"seen": host.seen(), "magicka": magicka}),
                &json!({"seen": rec["state"]["seen"], "magicka": rec["state"]["magicka"]}),
                &format!("{what}: state"),
            );
        }
    }
}

// ---------------------------------------------------------------- led

/// The fixture's pool: the JS foes as the step before left them (`foes`), and as this step left them (`next`). A door
/// the host plays at once (a fall, a body's list, a puppet found) turns that foe to how the step left it.
struct Pool {
    foes: RefCell<Vec<Value>>,
    next: Vec<Value>,
    waited: std::collections::HashSet<u64>,
    calls: Vec<Value>,
}

impl Pool {
    fn new() -> Self {
        Self {
            foes: RefCell::new(Vec::new()),
            next: Vec::new(),
            waited: Default::default(),
            calls: Vec::new(),
        }
    }
    fn snap(&self, key: u64) -> Option<Value> {
        let foes = self.foes.borrow();
        foes.iter()
            .find(|f| f["seq"].as_u64() == Some(key))
            .cloned()
    }
    /// The foe as this step left it.
    fn turn(&mut self, key: u64) {
        let Some(after) = self.next.iter().find(|f| f["seq"].as_u64() == Some(key)) else {
            return;
        };
        for f in self.foes.borrow_mut().iter_mut() {
            if f["seq"].as_u64() == Some(key) {
                *f = after.clone();
            }
        }
    }
}

fn map(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

impl LedWorld for Pool {
    fn pools(&self) -> Vec<u32> {
        vec![0]
    }
    fn list(&self, _pool: u32) -> Vec<u64> {
        self.foes
            .borrow()
            .iter()
            .filter(|f| f["out"] != json!(true))
            .map(|f| f["seq"].as_u64().unwrap())
            .collect()
    }
    fn foe(&self, key: u64) -> Option<LedFoe> {
        let s = self.snap(key)?;
        let t = |k: &str| s[k] == json!(true);
        Some(LedFoe {
            number: s["number"].as_i64().unwrap(),
            mobile: f(&s["mobile"]),
            feet: xyz(&s["feet"]),
            yaw: s["yaw"].as_f64(),
            dead: t("dead"),
            puppet: t("puppet"),
            kind: t("kind"),
            female: t("female"),
            peaceful: t("peaceful"),
            wild: t("wild"),
            grant: map(&s["grant"]),
            marks: map(&s["marks"]),
            terms: map(&s["terms"]),
            event: map(&s["event"]),
            carry: t("carry"),
            corpse_at: (!s["corpseAt"].is_null()).then(|| xyz(&s["corpseAt"])),
            corpse: t("corpse"),
            body_held: t("bodyHeld"),
            body_refused: t("bodyRefused"),
            body_unset: t("bodyUnset"),
            rev_id: (!s["revId"].is_null()).then(|| s["revId"].clone()),
            named: s["named"].as_object().cloned(),
            health: f(&s["health"]),
            stands: s["stands"].as_i64().unwrap_or(0) as i32,
            yielded: t("yielded"),
            rank: s["rank"].as_i64().unwrap_or(0) as i32,
        })
    }
    fn puppet_of(&mut self, _pool: u32, owner: &str, n: f64, _dead: bool) -> Option<u64> {
        let key = self
            .foes
            .borrow()
            .iter()
            .find(|f| {
                f["puppet"] == json!(true)
                    && f["owner"].as_str() == Some(owner)
                    && f["n"].as_f64() == Some(n)
            })
            .and_then(|f| f["seq"].as_u64())?;
        self.turn(key);
        Some(key)
    }
    fn ask_waits(&mut self, key: u64) -> bool {
        let Some(s) = self.snap(key) else {
            return false;
        };
        if s["awaits"] == json!(true) && self.waited.insert(key) {
            return true;
        }
        s["owed"] == json!(true)
    }
    fn fall(&mut self, key: u64, damage: f64, whole: bool) {
        self.calls.push(json!(["fall", key, damage, whole]));
        self.turn(key);
    }
    fn fell(&mut self, key: u64) {
        self.turn(key);
    }
}

#[test]
fn led_matches_the_js() {
    let fx = fixture();
    let double = |p: [f64; 3]| [p[0] * 2.0, p[1], p[2] * 2.0];
    let (at, world) = (RoomAt::At([10.0, 0.0, 10.0]), RoomAt::To(&double));
    for sc in fx["led"]["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = LedHost::new();
        let mut sock = Sock::new();
        let mut mode = Mode::Interior;
        let (mut clock, mut told, mut me) = (1000.0, true, [10.0, 0.0, 10.0]);
        let mut pool = Pool::new();
        let mut after: Vec<Value> = Vec::new();
        for (i, rec) in records(sc).iter().enumerate() {
            let step = &rec["step"];
            clock = step["at"].as_f64().unwrap_or(clock);
            sock.sent.clear();
            *pool.foes.borrow_mut() = after.clone();
            if let Some(foes) = rec["foes"].as_array() {
                after = foes.clone();
            }
            pool.next = after.clone();
            pool.calls.clear();
            let mut calls: Vec<Value> = Vec::new();
            let mut out = Value::Null;
            let frame = if mode == Mode::Exterior { &world } else { &at };
            let pump = LedPump {
                now: clock,
                mode,
                frame: Some(frame),
                body: Some(me),
                body_told: told,
            };
            let note = |e: LedEvent, calls: &mut Vec<Value>| match e {
                LedEvent::Sync {
                    key,
                    record,
                    by_other,
                    mine,
                } => calls.push(json!(["sync", key, record, by_other, mine])),
                LedEvent::Blow {
                    key, land: Some(d), ..
                } => calls.push(json!(["land", key, d])),
                LedEvent::Harm { key, frame } => calls.push(json!(["blow", key, frame["i"]])),
                _ => {}
            };
            let seq = step["seq"].as_u64().unwrap_or(0);
            let mut evs = Vec::new();
            match step["op"].as_str().unwrap() {
                "welcome" => {
                    host.welcome(step["on"] == json!(true), step["room"].as_str());
                }
                "mode" => mode = mode_of(step["mode"].as_str().unwrap()),
                "add" | "set" | "entity" | "stood-as" => {}
                "sock" => sock.open = step["open"] == json!(true),
                "body" => {
                    told = step["told"] == json!(true);
                    if !step["me"].is_null() {
                        me = xyz(&step["me"]);
                    }
                }
                "pump" => {
                    let n;
                    (n, evs) = host.pump(&pump, &mut pool, &mut sock.send());
                    out = json!(n);
                }
                "stand" => out = json!(host.stand(seq, 0, &pump, &mut pool, &mut sock.send())),
                "stood" => {
                    out = json!(host.stood(&step["frame"], clock, &pool, &mut sock.send()).0)
                }
                "foes" => {
                    let read;
                    (read, evs) = host.foes(
                        &step["data"],
                        mode,
                        Some("peer-me-1"),
                        &mut pool,
                        &mut sock.send(),
                    );
                    out = json!(read);
                }
                "rest" => out = host.rest(&step["data"], mode),
                "blow" => {
                    out =
                        json!(host
                            .blow(&step["frame"], mode, &pool)
                            .is_some_and(|(e, stands)| {
                                evs.push(e);
                                stands
                            }));
                }
                "harm" => {
                    out = json!(host.harm(&step["frame"], mode, &pool).is_some_and(|e| {
                        evs.push(e);
                        true
                    }));
                }
                "swing" => out = json!(host.swing(seq, &mut sock.send())),
                "sent" => out = json!(host.hit(seq, &mut sock.send())),
                "stop" => {
                    host.stop();
                }
                op => panic!("led: {op}"),
            }
            calls.append(&mut pool.calls);
            for e in evs {
                note(e, &mut calls);
            }
            let held: Vec<Value> = after
                .iter()
                .map(|f| {
                    let key = f["seq"].as_u64().unwrap();
                    let (gs, ask, own) = host.kept_of(key);
                    json!([
                        key,
                        gs.unwrap_or(json!("~undefined")),
                        ask,
                        own,
                        host.held(key)
                    ])
                })
                .collect();
            let what = format!("{name}: step {i} {step}");
            eq(json!(sock.sent), &rec["sent"], &format!("{what}: sent"));
            eq(json!(calls), &rec["calls"], &format!("{what}: calls"));
            eq(out, &rec["out"], &format!("{what}: out"));
            eq(
                json!({"live": host.live(), "held": held}),
                &rec["state"],
                &format!("{what}: state"),
            );
        }
    }
}

#[test]
fn a_router_lands_each_frame_where_the_shadow_host_does() {
    use dfo_net::gs::GsEvent;
    use dfo_net::gs_hosts::{GsHosts, HostEvent, RouteCtx};
    struct Game {
        vit: Vitals,
        pool: Pool,
        events: Vec<HostEvent>,
        seeds: Vec<Option<u32>>,
    }
    impl dfo_net::gs_hosts::Game for Game {
        fn event(&mut self, e: HostEvent) -> bool {
            self.events.push(e);
            true
        }
        fn open_door(&mut self, seed: Option<u32>) {
            self.seeds.push(seed);
        }
        fn close_door(&mut self) -> Vec<DoorSeen> {
            vec![DoorSeen {
                kept: vec![("lootPowers".into(), 2.0)],
                ..DoorSeen::default()
            }]
        }
        fn vitals(&mut self) -> &mut Vitals {
            &mut self.vit
        }
        fn led(&mut self) -> &mut dyn LedWorld {
            &mut self.pool
        }
        fn lay_worn(
            &mut self,
            _: &dfo_net::gs_hosts::wear::Worn,
        ) -> (dfo_net::gs_hosts::wear::Worn, Vec<u32>) {
            (Vec::new(), Vec::new())
        }
    }
    let vit = Vitals {
        health: 10.0,
        max_health: 10.0,
        magicka: 5.0,
        max_magicka: 5.0,
        fatigue: 1.0,
        max_fatigue: 2.0,
    };
    let mut game = Game {
        vit,
        pool: Pool::new(),
        events: Vec::new(),
        seeds: Vec::new(),
    };
    let mut hosts = GsHosts::new();
    let mut sock = Sock::new();
    let ctx = RouteCtx {
        mode: Mode::Dungeon,
        now: 0.0,
        room: Some("dungeon:m1"),
        self_id: Some("peer-me-1"),
        layout_foes: Some(4.0),
    };
    let welcome = json!({"t": "welcome", "foes": true, "vt": 1, "loot": "dungeon:m1", "lb": 1});
    hosts.route(
        &GsEvent::Welcome(welcome),
        &ctx,
        &mut game,
        &mut sock.send(),
    );
    assert!(hosts.foes.live() && hosts.vitals.on() && hosts.loot.live() && hosts.led.live());
    assert_eq!(
        sock.sent.len(),
        1,
        "the welcome's report goes at once: {:?}",
        sock.sent
    );
    let harm = json!({"t": "harm", "i": 2, "dmg": 3, "w": 5, "ev": 77});
    let ctx = RouteCtx { now: 1000.0, ..ctx };
    hosts.route(
        &GsEvent::Frame(harm.clone()),
        &ctx,
        &mut game,
        &mut sock.send(),
    );
    assert_eq!(game.seeds, vec![Some(77)]);
    assert!(game
        .events
        .contains(&HostEvent::Foes(FoesEvent::Harm(harm))));
    assert!(
        sock.sent[1].contains("\"w\":5") && sock.sent[1].contains("\"g\":[[5,1,2]]"),
        "{:?}",
        sock.sent
    );
    hosts.route(&GsEvent::Stopped, &ctx, &mut game, &mut sock.send());
    assert!(!hosts.foes.live() && !hosts.vitals.on() && !hosts.loot.live() && !hosts.led.live());
}
