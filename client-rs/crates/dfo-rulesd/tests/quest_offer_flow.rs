//! src/systems/quest/offerFlow.js held to the JS (`conformance/rulesd/quest_offer_flow.mjs`).

mod common;
mod netkit;
mod quest_kit;

use dfo_rulesd::systems::quest::offer_flow::{prune_failures, GuildView, OfferFlow, OfferHost, Step};
use dfo_rulesd::systems::quest::quest_lists::{QuestData, QuestLists};
use serde_json::{json, Value};

use common::f;

const FATES: [&str; 11] =
    ["ok", "ok", "ok", "throw", "null", "nomsg", "noaccept", "norefuse", "nosource", "label", "local"];

fn fate_of(name: &str, seed: u32) -> &'static str {
    let mut h = seed;
    for c in name.encode_utf16() {
        h = (h ^ c as u32).wrapping_mul(2654435761).wrapping_add(7);
    }
    FATES[(h % FATES.len() as u32) as usize]
}

struct TQ {
    name: String,
    fate: &'static str,
    provider: bool,
}

struct Host<'a> {
    s: &'a Value,
    seed: u32,
    i: usize,
    log: Vec<String>,
}

impl OfferHost<TQ> for Host<'_> {
    fn inside_castle(&self) -> bool {
        self.s["castle"].as_bool().unwrap()
    }
    fn remove_npc_questor(&mut self, seed: i64) {
        self.log.push(format!("remove:{seed}"));
    }
    fn active_questor(&mut self, guild: bool) -> bool {
        let on = self.s["activeQuestor"].as_bool().unwrap();
        if on {
            self.log.push(format!("questor:{guild}"));
        }
        on
    }
    fn active_questor_quest(&self) -> Option<String> {
        self.s["activeQuest"].as_str().map(String::from)
    }
    fn reputation(&self, _: i32) -> i32 {
        f(&self.s["rep"]) as i32
    }
    fn player_level(&self) -> i32 {
        f(&self.s["level"]) as i32
    }
    fn guild_faction_id(&self, g: i32) -> i32 {
        f(&self.s["guildFaction"]) as i32 + g
    }
    fn guild_quest_list_box(&self) -> bool {
        self.s["listBox"].as_bool().unwrap()
    }
    fn online(&self) -> bool {
        self.s["online"].as_bool().unwrap()
    }
    fn roll(&mut self) -> f64 {
        self.i += 1;
        self.s["rolls"].get(self.i - 1).map_or(f64::NAN, f)
    }
    fn has_source(&self, name: &str) -> bool {
        fate_of(name, self.seed) != "nosource"
    }
    fn load(&mut self, row: &QuestData, faction: i32, partial: bool) -> Result<Option<TQ>, String> {
        self.log.push(format!("load:{}:{faction}:{partial}", row.name));
        match fate_of(&row.name, self.seed) {
            "nosource" => Err(format!("Quest file {} not found.", row.name)),
            "throw" => Err("compile".into()),
            "null" => Ok(None),
            fate => Ok(Some(TQ { name: row.name.clone(), fate, provider: false })),
        }
    }
    fn has_message(&self, q: &TQ, id: i32) -> bool {
        !matches!((q.fate, id), ("nomsg", 1000) | ("noaccept", 1002) | ("norefuse", 1001))
    }
    fn label(&self, q: &TQ) -> String {
        match q.fate {
            "local" => format!("L-{}", q.name),
            "label" => format!("The {}", q.name),
            _ => q.name.clone(),
        }
    }
    fn set_guild_provider(&mut self, q: &mut TQ) {
        q.provider = true;
    }
    fn start_quest(&mut self, q: &TQ) {
        self.log.push(format!("start:{}", q.name));
    }
    fn scrub(&mut self, q: &TQ) {
        self.log.push(format!("scrub:{}", q.name));
    }
}

fn step_out(s: &Step) -> Value {
    match s {
        Step::Close { reason, quest } => json!(["close", reason, quest]),
        Step::Offer => json!(["offer"]),
        Step::Fail => json!(["fail"]),
        Step::GettingQuests => json!(["gettingQuests"]),
        Step::PickQuest(e) => json!(["pickQuest", e]),
        Step::Accepted { popup } => json!(["accepted", popup]),
        Step::Refused { popup } => json!(["refused", popup]),
    }
}

fn lists() -> QuestLists {
    let read = |name: &str| -> Option<String> {
        let p = quest_kit::root().join(format!("vendor/dfu-quests/Tables/QuestList-{name}.txt"));
        let t = std::fs::read_to_string(p).ok()?;
        Some(t.strip_prefix('\u{feff}').unwrap_or(&t).to_string())
    };
    QuestLists::load(&read, &[], false)
}

fn run(s: &Value) -> Value {
    let mut ql = lists();
    let mut host = Host { s, seed: f(&s["fateSeed"]) as u32, i: 0, log: Vec::new() };
    let mut flow: OfferFlow<TQ> = OfferFlow::new();
    let mut steps = Vec::new();
    let i32_of = |k: &str| f(&s[k]) as i32;
    let res: Result<(), String> = (|| {
        let mut step = match s["door"].as_str().unwrap() {
            "social" => {
                let n = &s["npc"];
                let npc = (f(&n[0]) as i32, f(&n[1]) as i64, n[2].as_bool().unwrap());
                Some(flow.offer_social_quest(&mut host, &mut ql, npc, i32_of("social"), s["menu"].as_bool().unwrap()))
            }
            "named" => flow.offer_named_quest(&mut host, &ql, s["named"].as_str().unwrap(), i32_of("namedFaction"))?,
            "coven" => flow.offer_coven_quest(&mut host, &mut ql, i32_of("namedFaction"), i32_of("rep")),
            _ => {
                let g = &s["guild"];
                let guild = GuildView {
                    is_member: g["isMember"].as_bool().unwrap(),
                    rank: f(&g["rank"]) as i32,
                    deity: g["deity"].as_str().unwrap().into(),
                    reputation: f(&g["reputation"]) as i32,
                    satisfy_req_by_level: g["byLevel"].as_bool().unwrap(),
                };
                flow.offer_guild_quest(&mut host, &mut ql, i32_of("group"), guild, i32_of("building"))?
            }
        };
        steps.push(step.as_ref().map_or(Value::Null, step_out));
        if step == Some(Step::GettingQuests) {
            step = Some(flow.getting_quests_closed(&mut host)?);
            steps.push(step_out(step.as_ref().unwrap()));
            if let Some(Step::PickQuest(_)) = step {
                let pi = f(&s["pickIndex"]);
                step = flow.quest_picked(&mut host, if pi < 0.0 { 99 } else { pi as usize })?;
                steps.push(step.as_ref().map_or(Value::Null, step_out));
            }
        }
        if step == Some(Step::Offer) {
            if let Some(q) = flow.offered.as_ref().filter(|q| q.provider) {
                host.log.push(format!("provider:{}", q.name));
            }
            let a = flow.respond(&mut host, s["answer"].as_bool().unwrap());
            steps.push(step_out(&a));
        }
        Ok(())
    })();
    if let Err(e) = res {
        steps.push(json!(["throw", e]));
    }
    let log = host.log;
    json!([steps, log, flow.pool.map(|p| p.len())])
}

#[test]
fn offer_flow_matches_the_js() {
    common::check("quest_offer_flow.json", 600, |name, args| match name {
        "flow" => run(&args[0]),
        "fate" => json!(fate_of(netkit::st(args, 0), f(&args[1]) as u32)),
        "prune" => {
            let mut p: Vec<i64> = args[0].as_array().unwrap().iter().map(|v| f(v) as i64).collect();
            let fl: Vec<usize> = args[1].as_array().unwrap().iter().map(|v| f(v) as usize).collect();
            prune_failures(&mut p, &fl).unwrap();
            json!(p)
        }
        _ => panic!("unknown case {name}"),
    });
}
