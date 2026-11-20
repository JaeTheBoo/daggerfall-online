//! Quest sharing (`conformance/questshare.fixture.mjs`) replayed through the Rust engine: a sender and a receiver
//! pass quest frames through the JS's scripted run, and each step's frame, receipt, refusal text and both machines'
//! saves must be the JS's.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::resource::Site;
use dfo_quest::share::{
    prepare_share_data, quest_frame, share_refusal_text, valid_quest_frame, MetaScope, QuestMeta,
    ReceiveCtx, ShareResult,
};
use dfo_quest::{Dice, Machine, QuestTables, World};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vendor_lines(name: &str) -> Option<Vec<String>> {
    let bytes = std::fs::read(root().join(format!("vendor/dfu-quests/Quests/{name}.txt"))).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(
        text.strip_prefix('\u{feff}')
            .unwrap_or(&text)
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect(),
    )
}

fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

#[derive(Clone, Default)]
struct Tape(Rc<RefCell<HashMap<String, VecDeque<f64>>>>);

impl Tape {
    fn of(seed: u32, rle: &Value) -> Tape {
        let mut next = mulberry32(seed);
        let tape = Tape::default();
        for e in rle.as_array().into_iter().flatten() {
            let (Some(site), Some(n)) = (e[0].as_str(), e[1].as_u64()) else {
                continue;
            };
            for _ in 0..n {
                let v = next();
                tape.0
                    .borrow_mut()
                    .entry(site.to_string())
                    .or_default()
                    .push_back(v);
            }
        }
        tape
    }
}

impl Dice for Tape {
    fn draw(&mut self, site: &str) -> f64 {
        self.0
            .borrow_mut()
            .get_mut(site)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }
}

/// The page both machines run on: one clock, the vendored quests, the minted items by uid and symbol, the
/// receiver's catalog rows, the questline the JS names, and the online switch.
struct Page {
    now: f64,
    items: Value,
    meta: Value,
    online: bool,
    share_ids: u32,
}

impl World for Page {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        vendor_lines(name)
    }
    fn mint_item(
        &mut self,
        uid: u64,
        symbol: &str,
        _: &dfo_quest::ItemMint,
        _: &mut dyn Dice,
    ) -> Option<dfo_quest::MintedItem> {
        let key = format!("{uid}:{}", dfo_quest::Symbol::new(symbol).name);
        Some(dfo_quest::MintedItem {
            name: None,
            parchment: false,
            data: Some(self.items.get(&key)?.clone()),
        })
    }
    fn is_online(&self) -> bool {
        self.online
    }
    fn build_tag(&self) -> String {
        "d9187c3049cb".into()
    }
    fn mint_share_id(&mut self) -> String {
        self.share_ids += 1;
        format!("share-{}", self.share_ids)
    }
    fn quest_meta(&self, name: &str) -> Option<QuestMeta> {
        let m = self.meta.get(name)?;
        Some(QuestMeta {
            scope: if m["scope"] == "guild" {
                MetaScope::Guild
            } else {
                MetaScope::Social
            },
            group: m["group"].as_i64().unwrap_or(0) as i32,
            one_time: m["quest"]["oneTime"].as_bool().unwrap_or(false),
            membership: m["quest"]["membership"]
                .as_str()
                .and_then(|s| s.chars().next())
                .unwrap_or('N'),
        })
    }
    fn questline_step(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("QLIF01")
    }
}

fn canonical(v: &Value) -> String {
    match v {
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            let fields: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", Value::String(k.clone()), canonical(&o[k])))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() && x.fract() == 0.0 && x.abs() < 1e21 => format!("{}", x as i64),
            _ => n.to_string(),
        },
        _ => v.to_string(),
    }
}

fn digest(v: &Value) -> String {
    let h = canonical(v)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("fnv:{h:016x}")
}

/// The fixture's `said`: every key, as the JS writes it.
fn said(r: &ShareResult) -> Value {
    json!({
        "ok": r.ok, "reason": r.reason, "quest": r.quest, "resync": r.resync, "held": r.held,
        "quiet": r.quiet, "guild": r.guild, "need": r.need,
    })
}

struct Sides {
    s: Machine,
    r: Machine,
    uid: u64,
}

impl Sides {
    /// One machine at a time, on the page's one uid count.
    fn on<R>(&mut self, side: &str, f: impl FnOnce(&mut Machine) -> R) -> R {
        let m = if side == "S" {
            &mut self.s
        } else {
            &mut self.r
        };
        m.set_uid_counter(self.uid);
        let out = f(m);
        self.uid = m.uid_counter();
        out
    }
}

fn named(m: &Machine, name: &str) -> Option<u64> {
    let q = m.quests();
    q.iter()
        .find(|q| q.name == name && !q.tombstoned)
        .or_else(|| q.iter().find(|q| q.name == name))
        .map(|q| q.uid)
}

#[test]
fn a_share_runs_in_step_with_the_js() {
    let path = root().join("client-rs/conformance/fixtures/questshare/run.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (run `node conformance/run-all.mjs` in client-rs first)",
            path.display()
        )
    });
    let fx: Value = serde_json::from_str(&text).expect("fixture JSON");
    let tables =
        QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables")).expect("quest tables");
    let tape = Tape::of(fx["seed"].as_u64().unwrap_or(0) as u32, &fx["draws"]);
    let maker = || {
        let t = tape.clone();
        Box::new(move |_: &str| Box::new(t.clone()) as Box<dyn Dice>)
            as dfo_quest::machine::DiceMaker
    };
    let mut page = Page {
        now: 0.0,
        items: fx["items"].clone(),
        meta: fx["meta"].clone(),
        online: false,
        share_ids: 0,
    };
    let mut sides = Sides {
        s: Machine::new(tables.clone(), maker()),
        r: Machine::new(tables, maker()),
        uid: 0,
    };
    let acct = |side: &str| fx["accts"][side].as_str().unwrap_or("").to_string();
    let other = |side: &str| if side == "S" { "R" } else { "S" };
    let trace = fx["trace"].as_array().cloned().unwrap_or_default();
    for (at, step) in fx["steps"].as_array().expect("steps").iter().enumerate() {
        let op = step[0].as_str().unwrap_or("");
        let side = step[1].as_str().unwrap_or("");
        let name = step[2].as_str().unwrap_or("");
        let sym = step[3].as_str().unwrap_or("");
        // (hub frame, sender's own refusal, result, refusal text)
        let mut got: (Option<Value>, Option<String>, Value, Value) =
            (None, None, Value::Null, Value::Null);
        let deliver = |sides: &mut Sides, page: &mut Page, from: &str, frame: Value| {
            let hub = json!({
                "t": "quest", "acct": acct(from), "name": if from == "S" { "Ann" } else { "Bo" },
                "quest": frame["quest"].clone(),
            });
            let f = valid_quest_frame(&hub).expect("the hub's frame reads");
            let ctx = ReceiveCtx {
                memberships: Vec::new(),
                from: Some(f.acct.clone()),
                online: Some(false),
            };
            let r = sides.on(other(from), |m| {
                m.receive_share(&f.quest_name, &f.data, &ctx, page)
            });
            let build = f.data.get("build").map(|b| b.as_str());
            let text = share_refusal_text(&r, build, &page.build_tag());
            (Some(hub), None, said(&r), json!(text))
        };
        match op {
            "start" => {
                let lines = vendor_lines(name).expect("a vendored quest");
                let uid = sides.on(side, |m| {
                    let mut q = m.parse(&lines, 0, &mut page, Box::new(tape.clone())).expect("it parses");
                    let mut lists = std::mem::take(&mut q.marker_lists);
                    let mut map_id = 1;
                    for r in &mut q.resources {
                        if let Some(p) = r.place_mut() {
                            let standin = json!({
                                "siteType": 2, "mapId": map_id, "buildingKey": 0, "magicNumberIndex": 0,
                                "questSpawnMarkers": [{ "targetResources": null }],
                                "questItemMarkers": [{ "targetResources": null }],
                                "selectedMarker": { "targetResources": null },
                            });
                            p.site = Site::from_save(&standin, &mut lists);
                            map_id += 1;
                        }
                    }
                    q.marker_lists = lists;
                    m.start(q, &mut page).expect("it starts")
                });
                got.2 = json!(uid);
            }
            "tick" => {
                for _ in 0..step[2].as_u64().unwrap_or(0) {
                    sides.on(side, |m| m.tick(&mut page));
                }
            }
            "advance" => page.now += step[1].as_f64().unwrap_or(0.0),
            "online" => page.online = step[1].as_bool().unwrap_or(false),
            "click" => sides.on(side, |m| {
                let uid = named(m, name).unwrap_or(u64::MAX);
                if let Some(r) = m.quest_mut(uid).and_then(|q| q.resource_mut(sym)) {
                    r.set_player_clicked();
                }
            }),
            "kill" => sides.on(side, |m| {
                let uid = named(m, name).unwrap_or(u64::MAX);
                let foe = |m: &mut Machine, f: &dyn Fn(&mut dfo_quest::resource::Foe)| {
                    if let Some(x) = m
                        .quest_mut(uid)
                        .and_then(|q| q.resource_mut(sym))
                        .and_then(|r| r.foe_mut())
                    {
                        f(x);
                    }
                };
                foe(m, &|x| x.injured = true);
                m.tick(&mut page);
                foe(m, &|x| x.kill_count += 1);
            }),
            "share" | "sync" | "reshare" | "skew" => {
                let prepared = sides.on(side, |m| {
                    let uid = named(m, name).unwrap_or(u64::MAX);
                    m.prepare_quest_share(uid, &mut page)
                });
                match prepared {
                    Err(reason) => got.2 = json!({ "ok": false, "reason": reason }),
                    Ok(p) => {
                        let extra: &[(&str, Value)] = if op == "sync" {
                            &[("sync", json!(1))]
                        } else {
                            &[]
                        };
                        let mut frame = quest_frame(&p, extra);
                        if op == "skew" {
                            let data = &mut frame["quest"]["data"];
                            data["build"] = json!("0ld0ld0ld0ld");
                            if let Some(t) = data["tasks"].as_array_mut() {
                                t.remove(0);
                            }
                        }
                        if op == "share" {
                            sides.on(side, |m| m.mark_quest_shared(name));
                        }
                        got = deliver(&mut sides, &mut page, side, frame);
                    }
                }
            }
            "raw" => {
                let sent = prepare_share_data(Some(json!({ "questName": name })), &page).err();
                let frame = json!({ "t": "quest", "quest": { "questName": name, "displayName": "", "data": { "questName": name } } });
                got = deliver(&mut sides, &mut page, side, frame);
                got.1 = sent.map(str::to_string);
            }
            "final" => {
                let data = sides.on(side, |m| m.next_finished_share().cloned());
                match prepare_share_data(data.clone(), &page) {
                    Ok(p) => {
                        let frame = quest_frame(&p, &[("sync", json!(1)), ("final", json!(1))]);
                        got = deliver(&mut sides, &mut page, side, frame);
                    }
                    Err(reason) => got.2 = json!({ "ok": false, "reason": reason }),
                }
                if let Some(d) = data {
                    sides.on(side, |m| m.settle_finished_share(&d));
                }
            }
            other => panic!("unknown step {other}"),
        }
        let want = &trace[at];
        let label = format!("step {at} {step}");
        assert_eq!(
            got.0.as_ref().map(digest),
            want["frame"].as_str().map(str::to_string),
            "{label}: frame {}",
            got.0.as_ref().map(canonical).unwrap_or_default()
        );
        assert_eq!(json!(got.1), want["sent"], "{label}: the sender's refusal");
        assert_eq!(
            canonical(&got.2),
            canonical(&want["result"]),
            "{label}: result"
        );
        assert_eq!(got.3, want["text"], "{label}: refusal text");
        for (side, m) in [("S", &sides.s), ("R", &sides.r)] {
            let save = m.save_data(&page);
            assert_eq!(
                digest(&save),
                want[side].as_str().unwrap_or(""),
                "{label}: {side} save {}",
                canonical(&save)
            );
        }
    }
}
