//! The gathering host (src/scenes/gatherHost.js `createGatherHost`): the node the crosshair is on and its prompt, an act
//! started by a press, played a frame at a time on its kind's machine, its harvest asked of the service, and the
//! service's answer said (the haul cards, or the lines; a rank's rise and its banner). The yields, the rolls and the
//! counting are the service's: the act's report rides the harvest's ask, and nothing here decides what it brings.

use std::collections::HashMap;

use dfo_audio::gather::ActState;
use dfo_audio::made::Mulberry32;
use dfo_hosts::land::gather_host::{
    act_pointer, aim_at, aim_cone, need_line, stores_line, stores_where_line, Aimable, Goods, PlanWords, ACT_GONE_LINE,
    ACT_STOPPED_LINE, BANNER_RANKS, CHIP_S, KEPT_LINE, KEPT_SIGNED_OUT_LINE, LAPSED_LINE, NODE_REACH, OVER_SAID_MS,
};

use dfo_rulesf::systems::herb_act::{HerbAct, HerbInput, HerbKind, HerbReport};
use dfo_rulesf::systems::mine_act::{MineAct, Strike};
use dfo_rulesq::acts::ActHub;
use dfo_rulesq::fish_cast::FishCast;
use dfo_rulesq::gather_pose::GatherPose;
use dfo_rulesq::gather_press::{self, ActFall, Answer, FallEvent, NodeNow, PressAsk, Pressed, Row};
use dfo_seats::fish::FishAct;
use dfo_sysa::chop_act::{Chop, ChopAct};
use dfo_sysb::sw::trace_act::{Aim, TraceAct};
use dfo_trades::hunt::trophies::GatheredLog;
use dfo_trades::professions::law::{profession_name, rank_name};
use dfo_ui_systems::professions::hud::Prompt;
use serde_json::{json, Value};

use super::feed::{GatherRows, Harvested, Kind, Node};
use super::haul::{goods_where, harvest_hauls, label, num, Card};
use super::{fish, herb, hunt, mine, tree, GatherFrame, GatherInput, GatherOut};
use crate::hosts::windows::ask;
#[cfg(test)]
use dfo_intent::Intent;

/// The harvest's ask on the wire: `ask(HARVEST, "harvest", [request JSON])`, the body `accountProf.harvest` posts.
pub const HARVEST: &str = "accountProf";

/// `BAG_WORDS.where` and `BAG_WORDS.overWeight` (src/net/bagLaw.js).
pub const BAG_WHERE: &str =
    "Gathered goods go into your Materials Bag, then your pack. Every General Store sells the bag.";
pub const BAG_OVER_WEIGHT: &str =
    "Your pack is over its weight. Put materials in your Stores in any town, or carry them in a Materials Bag.";
/// The line said at a rank 50 or 100 crossed.
pub const SPEC_LINE: &str = "You can now choose a specialization on the Professions page (pause menu > Stats).";

pub const UNPORTED: &[(&str, &str)] = &[
    ("gather", "src/scenes/gatherHost.js:createGatherHost deps.lit (no plaque lights a row over the node)"),
    ("gather", "src/systems/questlines/qlActs.js:setActSink (GatherHost.acts hears the acts; no client quest machine is its sink yet)"),
];

/// A node's plan: what E does there and whether it may start (the kinds' `plan`'s shape).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Its id among a node's rows (`herbs`, `food`, `hide`, `search`), or the harvest's.
    pub id: &'static str,
    pub harvest: &'static str,
    pub verb: String,
    pub rest: String,
    pub ready: bool,
    /// A search the press hands on (the body's corpse, opened by the activation).
    pub loot: bool,
    pub needs_rank: Option<i64>,
    pub profession: &'static str,
}

/// An act's machine, one of the kinds'.
pub enum Act {
    Herb(HerbAct),
    Mine(MineAct),
    Chop(ChopAct),
    Trace(TraceAct),
    Fish(FishAct),
}

/// A frame's input to an act.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActInput {
    pub held: bool,
    pub attack: bool,
    /// The view, degrees (yaw, pitch).
    pub view: (f64, f64),
    /// The feet, metres (x, z).
    pub pos: (f64, f64),
    /// The crosshair on the node's face (`aimAt`), degrees.
    pub aim: Option<(f64, f64)>,
}

impl Act {
    /// The machine's name, as `actPointer` reads it.
    pub fn word(&self) -> &'static str {
        match self {
            Act::Herb(a) => match a.kind {
                HerbKind::Hand => "hand",
                HerbKind::Steady => "steady",
                HerbKind::Basket => "basket",
            },
            Act::Mine(_) => "mine",
            Act::Chop(_) => "chop",
            Act::Trace(_) => "trace",
            Act::Fish(_) => "fish",
        }
    }

    pub fn tick(&mut self, dt: f64, i: &ActInput, roll: &mut dyn FnMut() -> f64) {
        match self {
            Act::Herb(a) => a.tick(dt, HerbInput { held: i.held, attack: i.attack, view: i.view, pos: i.pos }, roll),
            Act::Mine(a) => a.tick(dt, i.attack, i.aim, roll),
            Act::Chop(a) => a.tick(dt, i.attack),
            Act::Trace(a) => a.tick(dt, i.held, i.aim.map(|(yaw, pitch)| Aim { yaw, pitch })),
            Act::Fish(a) => {
                a.tick(dt, i.held, i.attack);
            }
        }
    }

    pub fn done(&self) -> bool {
        match self {
            Act::Herb(a) => a.done,
            Act::Mine(a) => a.done,
            Act::Chop(a) => a.done,
            Act::Trace(a) => a.done,
            Act::Fish(a) => a.state.done,
        }
    }

    pub fn cancelled(&self) -> bool {
        match self {
            Act::Herb(a) => a.cancelled,
            Act::Mine(a) => a.cancelled,
            Act::Chop(a) => a.cancelled,
            Act::Trace(a) => a.cancelled,
            Act::Fish(a) => a.state.cancelled,
        }
    }

    pub fn cancel(&mut self) {
        match self {
            Act::Herb(a) => a.cancel(),
            Act::Mine(a) => a.cancel(),
            Act::Chop(a) => a.cancel(),
            Act::Trace(a) => a.cancel(),
            Act::Fish(a) => a.cancel(),
        }
    }

    pub fn progress(&self) -> f64 {
        match self {
            Act::Herb(a) => a.progress(),
            Act::Mine(a) => a.progress(),
            Act::Chop(a) => a.progress(),
            Act::Trace(a) => a.progress(),
            Act::Fish(a) => a.progress(),
        }
    }

    /// The act's report as the harvest carries it (the JS machines' `report()`), None unfinished.
    pub fn report(&self) -> Option<Value> {
        Some(match self {
            Act::Herb(a) => match a.report()? {
                HerbReport::Pick { clean, bruised } => json!({ "clean": clean, "bruised": bruised }),
                HerbReport::Finds(f) => json!({ "finds": f }),
            },
            Act::Mine(a) => a.report().map(|r| json!({ "strikes": r.strikes, "glints": r.glints, "clean": r.clean }))?,
            Act::Chop(a) => a.report().map(|r| json!({ "chops": r.chops, "cuts": r.cuts, "clean": r.clean }))?,
            Act::Trace(a) => a.report().map(|r| {
                json!({ "score": r.score, "clean": r.clean, "torn": r.torn, "seconds": r.seconds, "slips": r.slips })
            })?,
            Act::Fish(a) => {
                let r = a.report()?;
                let mut v = json!({ "clean": r.clean, "tugged": r.tugged, "slipped": r.slipped,
                    "why": r.why.map(|w| w.word()), "throwM": r.throw_m });
                if let Some(s) = r.school.filter(|s| *s <= 1) {
                    v["school"] = json!(s);
                }
                v
            }
        })
    }

    /// The act's state as the ear and the pose read it (gatherSounds.js actBeats' `st`); `gentle` the Gentle acts
    /// setting the act was started under.
    pub fn ear(&self, gentle: bool) -> ActState {
        let mut st = ActState {
            kind: self.word().into(),
            cancelled: self.cancelled(),
            done: self.done(),
            gentle,
            ..Default::default()
        };
        match self {
            Act::Herb(a) => (st.bruised, st.spot, st.hits) = (a.bruised, a.spot, a.hits.clone()),
            Act::Mine(a) => {
                st.strikes = a.strikes as i64;
                st.last = if a.last == Some(Strike::Glint) { "glint" } else { "plain" }.into();
            }
            Act::Chop(a) => {
                (st.chops, st.creaked) = (a.chops as i64, a.creaked);
                st.last = if a.last == Some(Chop::Clean) { "clean" } else { "plain" }.into();
            }
            Act::Trace(a) => {
                (st.tracing, st.reached, st.slips) = (a.tracing, a.reached as i64, a.slips as i64);
                st.points = Some(a.points.len());
            }
            Act::Fish(a) => {
                let s = &a.state;
                st.phase = s.phase.word().into();
                (st.throw_m, st.weight, st.band_at, st.band_w) = (s.throw_m, s.weight, s.band_at, s.band_w);
            }
        }
        st
    }
}

/// A started act's frame (a kind's `start`'s answer).
pub struct Started {
    pub act: Act,
    pub harvest: &'static str,
    pub profession: &'static str,
    /// The key the meter says to hold.
    pub label: String,
    /// The tool's Use holds the act (no key held).
    pub held_by_use: bool,
    /// The material the goods are, for the held count (`actMaterial`).
    pub material: Option<String>,
    /// The kind's own fields on the harvest (a body's foe, a cast's ground, a Motherlode's receipt).
    pub ask: Value,
}

/// The act playing.
struct Live {
    /// The act's own id (the pose hears a new act by it).
    id: u64,
    node: Node,
    started: Started,
}

/// A harvest asked and not yet answered: what its answer is said with.
struct Pending {
    /// The node's going (gatherHost.js `finish`'s end, `fallNow`, `fell`, `answered`).
    fall: ActFall,
    harvest: &'static str,
    kind: Kind,
    profession: &'static str,
    before: f64,
    note: String,
    climate: f64,
}

/// The kind a profession's answer is said by, where no act asked it (a kept harvest).
fn kind_of(profession: &str) -> Kind {
    match profession {
        "mining" => Kind::Mine,
        "logging" => Kind::Tree,
        "hunting" => Kind::Body,
        "fishing" => Kind::Haul,
        _ => Kind::Herb,
    }
}

/// The kind's `title`: what a rank's banner calls the gatherer.
fn title(k: Kind) -> &'static str {
    match k {
        Kind::Herb => "Herbalist",
        Kind::Mine => "Miner",
        Kind::Tree => "Woodcutter",
        Kind::Body => "Hunter",
        Kind::Haul => "Angler",
    }
}

/// The tool an act draws (the kinds' `start`'s `tool`: foragingToolIn of its template).
fn act_tool(profession: &str, harvest: &str) -> Option<i64> {
    use dfo_travel::forage_loot::ft;
    Some(match (profession, harvest) {
        ("logging", _) => ft::WOOD_AXE,
        ("mining", _) => ft::PICK_AXE,
        ("fishing", _) => ft::FISHING_NET,
        ("herbalism", "food") => ft::BASKET,
        ("herbalism", _) => ft::SICKLE,
        ("hunting", _) => dfo_trades::professions::law::SKINNING_KNIFE.template_index,
        _ => return None,
    })
}

/// `wearForagingTool(item, entity)`: the first unbroken tool of `template` in the save's pack lowered one condition
/// (LowerCondition(1)); a broken one leaves the pack. The break's line, or None.
pub fn wear_tool(save: &mut Value, template: i64) -> Option<String> {
    let items = save.get_mut("items")?.as_array_mut()?;
    let cond = |it: &Value| it.get("currentCondition").and_then(Value::as_f64);
    let i = items.iter().position(|it| {
        it.get("templateIndex").and_then(Value::as_i64) == Some(template) && cond(it).unwrap_or(1.0) > 0.0
    })?;
    let left = (cond(&items[i]).unwrap_or(1.0) - 1.0).max(0.0);
    items[i]["currentCondition"] = json!(left);
    if left > 0.0 {
        return None;
    }
    let name = items[i].get("name").and_then(Value::as_str).map(str::to_owned);
    items.remove(i);
    Some(dfo_travel::forage_loot::broke_message(template, name.as_deref()))
}

/// The kind's `cleanNote` for a clean act.
fn clean_note(k: Kind, harvest: &str) -> &'static str {
    match k {
        Kind::Herb if harvest == "food" => " (every find)",
        Kind::Herb => " (unbruised)",
        Kind::Mine => " (every strike on the glint)",
        Kind::Tree => " (every chop a Clean Cut)",
        Kind::Body => " (a clean pelt)",
        Kind::Haul => " (a full net)",
    }
}

/// The node's acts as the menu's rows (`rowsFor`).
pub fn rows_for(n: &Node, rows: &dyn GatherRows, pitch: Option<f64>) -> Vec<Plan> {
    match n.kind {
        Kind::Herb => herb::rows(n, rows),
        Kind::Mine => vec![mine::plan(n, rows)],
        Kind::Tree => vec![tree::plan(n, rows)],
        Kind::Body => hunt::rows(n, rows, pitch),
        Kind::Haul => vec![fish::plan(n, rows)],
    }
}

fn start_of(n: &Node, p: &Plan, rows: &dyn GatherRows, roll: &mut Mulberry32) -> Result<Started, String> {
    match n.kind {
        Kind::Herb => herb::start(n, p, rows, false),
        Kind::Mine => mine::start(n, p, rows, &mut || roll.next_f64()),
        Kind::Tree => tree::start(n, p, rows),
        Kind::Body => hunt::start(n, p, rows, false, &mut || roll.next_f64()),
        Kind::Haul => fish::start(n, p, rows, roll.next_f64() * 4_294_967_296.0),
    }
}

/// The gathering host's state.
pub struct GatherHost {
    live: Option<Live>,
    /// The node the crosshair is on, as last found, and its bearing under the eye (degrees).
    pub target: Option<(Node, f64)>,
    pending: HashMap<String, Pending>,
    /// The UTC day the nodes stand for.
    day: Option<f64>,
    stores_said: bool,
    over_said_at: f64,
    chip: Option<(String, f64)>,
    dice: Mulberry32,
    /// The net's answered hauls: the species logged and the trophies said, once a haul (fishHost.js `answered`).
    fish: FishCast,
    /// The acts' door to the quests (qlActs.js `noteAct`): a caught fish, a skinned body.
    pub acts: ActHub,
    /// The character's gathered log (gatheredLog.js): the species caught, the trophies.
    pub gathered: GatheredLog,
    /// The peers' gathering pose (peerGather.js `createGatherPose`) and the acts started, the pose's ids.
    pose: GatherPose,
    acts_started: u64,
    /// The Marks book's balance and day's counts as the harvests' finds and strikes told them (marksBook.js).
    marks: dfo_rulesp::marks_lines::MarksState,
    /// The Motherlodes as the strikes' answers told them (motherlodeBook.js heard / refused).
    pub lodes: mine::Lodes,
    /// The list open over a node (`deps.choose`): its key, the rows offered (ids) and their words.
    menu: Option<(String, Vec<String>, Vec<String>)>,
    /// The worked vein's crack as the last blow landed left it (veinCrack.js crackTo), and the chunks the blows shed,
    /// each burst by its node's key (gatherHost.js `shed`).
    crack: f64,
    bursts: Vec<(String, Vec<dfo_hosts::gather_blow::Chunk>)>,
}

impl Default for GatherHost {
    fn default() -> Self {
        GatherHost {
            live: None,
            target: None,
            pending: HashMap::new(),
            day: None,
            stores_said: false,
            over_said_at: f64::NEG_INFINITY,
            chip: None,
            dice: Mulberry32::new(0x6a7e_7e12),
            fish: FishCast::new(),
            acts: ActHub::new(),
            gathered: GatheredLog::default(),
            pose: GatherPose::new(),
            acts_started: 0,
            marks: dfo_rulesp::marks_lines::MarksState { balance: Value::Null, open: Value::Null, today: Value::Null },
            lodes: mine::Lodes::default(),
            menu: None,
            crack: 0.0,
            bursts: Vec::new(),
        }
    }
}

impl GatherHost {
    /// An act is playing.
    /// The vein or boulder a mining act works now and the share worked (veinCrack.js: the crack laid as blows land).
    pub fn struck(&self) -> Option<(&str, f64)> {
        let l = self.live.as_ref().filter(|l| matches!(l.started.act, Act::Mine(_)))?;
        Some((l.node.key.as_str(), self.crack))
    }

    /// The chunks in the air or lying, each burst by its node's key.
    pub fn bursts(&self) -> &[(String, Vec<dfo_hosts::gather_blow::Chunk>)] {
        &self.bursts
    }

    pub fn acting(&self) -> bool {
        self.live.is_some()
    }

    /// `cancel`: Escape ends the act, nothing lost and nothing said. True when there was one.
    pub fn cancel(&mut self) -> bool {
        let Some(mut l) = self.live.take() else { return false };
        l.started.act.cancel();
        true
    }

    /// `findTarget`: the node in the aim cone nearest the look.
    fn find_target(f: &GatherFrame, rows: &dyn GatherRows, lodes: &mine::Lodes) -> Option<(Node, f64)> {
        let nodes: Vec<Node> = rows.nodes().into_iter().filter(|n| lodes.stands(n)).collect();
        let aim: Vec<Aimable> = nodes
            .iter()
            .map(|n| Aimable {
                at: [n.at[0], n.at[1] + n.lift, n.at[2]],
                lift: n.lift,
                mark_h: n.mark_h,
                reach: n.reach.unwrap_or(NODE_REACH),
                loose: n.loose,
                yields: n.yields,
            })
            .collect();
        // the first seen through the place's collider, nearest the look first
        let first = aim_cone(f.eye, f.fwd, &aim).into_iter().find(|s| rows.clear(f.eye, s.at))?;
        nodes.into_iter().nth(first.index).map(|n| (n, first.pitch))
    }

    /// `start`: an act at the node, or its refusal said.
    fn start(&mut self, n: Node, p: &Plan, rows: &dyn GatherRows, out: &mut GatherOut) {
        match start_of(&n, p, rows, &mut self.dice) {
            Ok(s) => {
                self.chip = Some((s.profession.to_string(), CHIP_S));
                self.acts_started += 1;
                self.live = Some(Live { id: self.acts_started, node: n, started: s });
            }
            Err(r) => out.toast(&r, false),
        }
    }

    /// `press` (dfo-rulesq `gather_press::press`): E at the target - the act's own while one plays; else the row pressed
    /// (the first pressable), its act started, or what the node needs said. True when the press was the host's.
    pub fn press(&mut self, rows: &dyn GatherRows, out: &mut GatherOut) -> bool {
        let target = self.target.clone().filter(|_| rows.open());
        let plans = target.as_ref().map(|(t, pitch)| rows_for(t, rows, Some(*pitch))).unwrap_or_default();
        let list = row_list(&plans, rows);
        // the net's cast is pressed here (no activation hands it back), so it never passes on
        let ask =
            PressAsk { acting: self.live.is_some(), click: false, can: target.is_some(), yields: false, lit: None };
        // deps.choose: two or more ready rows open as a list, each picked by its number
        let mut labels = Vec::new();
        let o = gather_press::press(&ask, &list, &mut |l| {
            labels = l.to_vec();
            true
        });
        if let (Some(ids), Some((t, _))) = (o.offered.clone(), target.as_ref()) {
            self.menu = Some((t.key.clone(), ids, labels));
            return true;
        }
        if let (Some(Pressed::Start { id, .. }), Some((t, _))) = (&o.pressed, target) {
            if let Some(p) = plans.iter().find(|p| p.id == id) {
                self.start(t, p, rows, out);
            }
        }
        if !o.took && !o.passed_on.is_empty() {
            out.toast(&o.passed_on, false);
            return true;
        }
        o.took
    }

    /// The open list's pick (gather_press `pick`): the row read again for the node, its act started.
    fn pick(&mut self, i: usize, rows: &dyn GatherRows, out: &mut GatherOut) {
        let Some((key, ids, _)) = self.menu.take() else { return };
        let Some((t, pitch)) = self.target.clone().filter(|(t, _)| t.key == key) else { return };
        let plans = rows_for(&t, rows, Some(pitch));
        let mut passed = String::new();
        let picked = gather_press::pick(&ids, i, &row_list(&plans, rows), &mut passed);
        if let Some(Pressed::Start { id, .. }) = picked {
            if let Some(p) = plans.iter().find(|p| p.id == id) {
                self.start(t, p, rows, out);
            }
        } else if !passed.is_empty() {
            out.toast(&passed, false);
        }
    }
}

/// The node's plans as the press reads its rows.
fn row_list(plans: &[Plan], rows: &dyn GatherRows) -> Vec<Row> {
    plans
        .iter()
        .map(|p| {
            let words = PlanWords {
                ready: p.ready,
                rest: Some(&p.rest),
                verb: &p.verb,
                needs_rank: p.needs_rank,
                profession_name: profession_name(p.profession),
            };
            let need = if p.loot { String::new() } else { need_line(Some(&words), || rows.rank(p.profession) as i64) };
            Row {
                id: p.id.into(),
                verb: p.verb.clone(),
                rest: Some(p.rest.clone()),
                ready: p.ready,
                open: false,
                loot: p.loot,
                need,
            }
        })
        .collect()
}

impl GatherHost {
    /// `finish`: the act's report asked of the service as a harvest; its answer is said when it comes.
    fn finish(&mut self, l: Live, out: &mut GatherOut, rows: &dyn GatherRows, now_ms: f64) {
        let Some(report) = l.started.act.report() else { return };
        let clean = report["clean"] == Value::Bool(true) || num(report.get("finds")) >= 3.0;
        let (n, s) = (l.node, l.started);
        // FORAGE0 14.1: a completed act wears its tool by one
        out.wore = act_tool(s.profession, s.harvest);
        let note = match (n.kind, &s.act) {
            (Kind::Haul, Act::Fish(a)) => dfo_seats::fish::act_note(a.report().as_ref()).to_string(),
            (Kind::Body, Act::Trace(a)) => {
                let r = a.report().map(|r| dfo_trades::hunt::skin::TraceReport {
                    clean: r.clean,
                    torn: r.torn,
                    score: r.score,
                    seconds: r.seconds,
                });
                dfo_trades::hunt::skin::act_note(r.as_ref()).to_string()
            }
            _ if clean => clean_note(n.kind, s.harvest).to_string(),
            _ => String::new(),
        };
        let mut req = json!({
            "node": n.key, "kind": s.harvest, "climate": n.climate, "region": n.region, "act": report,
            "at": (now_ms / 1000.0).floor(),
        });
        if let Value::Object(extra) = &s.ask {
            for (k, v) in extra {
                req[k] = v.clone();
            }
        }
        if let Some(m) = &s.material {
            req["material"] = json!(m);
        }
        let before = rows.rank(s.profession);
        // the act's last blow has landed when it is done here, so the node goes at once where the book counts it
        let mut fall = ActFall::new(n.loose, false);
        let events = fall.finish(false, &Self::node_now(rows, &n.key, s.harvest));
        self.fallen(&events);
        let climate = n.climate.unwrap_or(0.0);
        let p = Pending { fall, harvest: s.harvest, kind: n.kind, profession: s.profession, before, note, climate };
        self.pending.insert(n.key.clone(), p);
        out.intents.push(ask(HARVEST, "harvest", &[&req.to_string()]));
    }

    /// The node as the going reads it: the book counts it gone; it stands on its pixel; it has a going sound.
    fn node_now(rows: &dyn GatherRows, key: &str, harvest: &str) -> NodeNow {
        NodeNow { gone: rows.taken(key, harvest) || rows.counting(key, harvest), stood: true, sound: false }
    }

    /// The node's going done: a blow taken back is the pose's. The fall, the place stood again and the refusal are
    /// the stream's, which stands every node from the book's word (world/stream/gather.rs).
    // shortcut: no going sound, hush or view kick - the app has no gathering ear or blow feel yet.
    fn fallen(&mut self, events: &[FallEvent]) {
        if events.contains(&FallEvent::Stop) {
            self.pose.stop();
        }
    }

    /// `answered`: the service's answer to a harvest, said.
    fn answered(&mut self, h: &Harvested, rows: &dyn GatherRows, f: &GatherFrame, out: &mut GatherOut) {
        let r = &h.reply;
        if r.get("elsewhere").is_some_and(|e| e == &Value::Bool(true)) {
            return;
        }
        let mut a = self.pending.remove(&h.node);
        if let Some(p) = a.as_mut() {
            let answer = match (r.get("ok") == Some(&Value::Bool(true)), r.get("kept") == Some(&Value::Bool(true))) {
                (true, _) => Answer::Ok,
                (_, true) => Answer::Kept,
                _ if r["error"].as_str() == Some("lapsed") => Answer::Lapsed,
                _ => Answer::Refused(r["error"].as_str().map(str::to_string)),
            };
            if let Some(e) = r["error"].as_str() {
                self.lodes.refused(&h.node, e);
            }
            let events = p.fall.answered(&answer, &Self::node_now(rows, &h.node, p.harvest));
            self.fallen(&events);
        }
        let cc = rows.cc_on();
        if r.get("ok") == Some(&Value::Bool(true)) {
            let d = r.get("data").unwrap_or(&Value::Null);
            let track = d.pointer("/track/profession").and_then(Value::as_str);
            let profession: &str = track.or(a.as_ref().map(|a| a.profession)).unwrap_or("herbalism");
            let k = a.as_ref().map_or_else(|| kind_of(profession), |a| a.kind);
            let note = a.as_ref().map(|a| a.note.clone()).unwrap_or_default();
            let before = h.before.or(a.as_ref().map(|a| a.before)).unwrap_or(0.0);
            let species = (k == Kind::Haul)
                .then(|| {
                    let climate = a.as_ref().map_or(0.0, |a| a.climate);
                    dfo_rulesg::haul_species::species_of_haul(d["node"].as_str()?, climate)
                })
                .flatten();
            if k == Kind::Haul {
                let climate = a.as_ref().map_or(0.0, |a| a.climate);
                let heard = self.fish.answered(
                    d["node"].as_str(),
                    dfo_trades::bounty::js::truthy(d.get("trophy")),
                    &|_, _| Some(climate),
                    f.wall_ms,
                );
                self.acts.note_act(heard.act, 1.0);
                if let Some((template, day)) = heard.gathered {
                    self.gathered.note("fish", template, day);
                }
                // shortcut: the trophy fish is not put in the save's pack (professionsHost.js trophy: createFishItem,
                // madeGiven). The home checkpoint here carries no proofs (proofTold's `made`), so the piece would go
                // unproved; add it once the checkpoint sends the harvest's `mw` with it.
            }
            let mut cards: Vec<Card> = if f.live && rows.cards() {
                harvest_hauls(d, species.map(|s| s.item_name.as_str()), &note, cc)
            } else {
                Vec::new()
            };
            // lootRarity.js lootRarityOn: the tiers coloured only while the setting is on
            if !rows.rarity_on() {
                cards.iter_mut().for_each(|c| c.entry.rarity = None);
            }
            let hauled = !cards.is_empty();
            let where_ = goods_where(d);
            if !hauled {
                let line = if k == Kind::Haul {
                    let g = dfo_seats::fish::HaulGoods {
                        qty: num(d.get("qty")),
                        gem: d["gem"].as_str().map(str::to_string),
                        extra: d["extra"].as_str().map(str::to_string),
                        extra_qty: num(d.get("extraQty")),
                    };
                    dfo_seats::fish::haul_line(
                        &g,
                        species.map(|s| s.item_name.as_str()),
                        |k, n| label(k, n, cc),
                        &where_,
                    )
                } else {
                    let g = Goods {
                        qty: num(d.get("qty")),
                        material: d["material"].as_str().unwrap_or_default(),
                        gem: d["gem"].as_str(),
                        extra: d["extra"].as_str(),
                        extra_qty: num(d.get("extraQty")),
                    };
                    let stored = dfo_trades::professions::ground::extra_stored(d);
                    stores_line(&g, |k, n| label(k, n, cc), &where_, stored)
                };
                out.toast(&line, true);
            }
            out.cards.extend(cards);
            let carry = d.get("carry") == Some(&Value::Bool(true));
            if !self.stores_said {
                self.stores_said = true;
                out.toast(&stores_where_line(Some(&rows.key_label("Professions")), carry, BAG_WHERE), false);
            }
            let name = profession_name(profession);
            if !hauled {
                out.toast(&format!("+{} {name} XP{note}", js(num(d.get("xp")))), false);
            }
            if hauled && carry && num(d.pointer("/put/left")) > 0.0 {
                let lost: Vec<(String, f64)> = match d.pointer("/put/lost").and_then(Value::as_array) {
                    Some(l) => {
                        l.iter().map(|x| (x["key"].as_str().unwrap_or_default().to_string(), num(x.get("n")))).collect()
                    }
                    None => vec![(d["material"].as_str().unwrap_or_default().into(), num(d.pointer("/put/left")))],
                };
                let refs: Vec<(&str, f64)> = lost.iter().map(|(k, n)| (k.as_str(), *n)).collect();
                let words = dfo_hosts::land::gather_host::left_words(&refs, |k, n| label(k, n, cc));
                out.toast(&format!("{words} left where gathered: no room in your bag or pack."), false);
            }
            if hauled && carry && num(d.pointer("/put/over")) > 0.0 && f.now_ms - self.over_said_at >= OVER_SAID_MS {
                self.over_said_at = f.now_ms;
                out.toast(BAG_OVER_WEIGHT, false);
            }
            // gatherHost.js SILVER-FINDS: a find's line where no card stands (the balance kept either way); a
            // Motherlode's `marks` is its strike (mineHost.js answered, marksBook.js strikeLine)
            let lode = dfo_trades::bounty::js::truthy(d.get("motherlode"));
            self.lodes.heard(d);
            if let Some(m) = d.get("marks").filter(|m| !m.is_null()) {
                let line = if lode { self.marks.strike_line(m, "lode") } else { self.marks.find_line(m, "gather") };
                if let Some(line) = line.filter(|l| !l.is_empty() && !hauled) {
                    out.toast(&line, false);
                }
            }
            let after = d.pointer("/track/rank").and_then(Value::as_f64).unwrap_or(before);
            if after > before {
                out.toast(&format!("{name} {} -> {}", js(before), js(after)), false);
                if let Some(at) = BANNER_RANKS.iter().rev().map(|b| f64::from(*b)).find(|b| before < *b && after >= *b)
                {
                    out.banner = Some(format!("{} {}", rank_name(at), title(k)));
                    if at == 50.0 || at == 100.0 {
                        out.toast(SPEC_LINE, false);
                    }
                }
            }
            self.chip = Some((profession.to_string(), CHIP_S));
            return;
        }
        if r.get("kept") == Some(&Value::Bool(true)) {
            let out_of = matches!(r["error"].as_str(), Some("auth" | "no-session"));
            out.toast(if out_of { KEPT_SIGNED_OUT_LINE } else { KEPT_LINE }, false);
            return;
        }
        if r["error"].as_str() == Some("lapsed") {
            out.toast(LAPSED_LINE, false);
            return;
        }
        out.toast(dfo_net::account::account_refusal_text(r["error"].as_str().unwrap_or_default()), false);
    }

    /// `tick`: one frame - the answers said, then the act played (or the target found and its prompt set).
    pub fn frame(&mut self, f: &GatherFrame, rows: &dyn GatherRows, input: &GatherInput) -> GatherOut {
        let mut out = GatherOut::default();
        for h in rows.harvested() {
            self.answered(&h, rows, f, &mut out);
        }
        if let Some((_, left)) = &mut self.chip {
            *left -= f.dt;
        }
        if self.chip.as_ref().is_some_and(|(_, l)| *l <= 0.0) {
            self.chip = None;
        }
        out.chip = self.chip.as_ref().map(|(p, _)| profession_name(p).to_string());
        for (_, b) in self.bursts.iter_mut() {
            b.retain_mut(|c| dfo_hosts::gather_blow::step_chunk(c, f.dt));
        }
        self.bursts.retain(|(_, b)| !b.is_empty());
        if self.live.is_none() {
            self.crack = 0.0;
        }
        let day = (f.wall_ms / 86_400_000.0).floor();
        let turned = self.day.is_some_and(|d| d != day);
        self.day = Some(day);
        if !rows.open() {
            if let Some(mut l) = self.live.take() {
                l.started.act.cancel();
            }
            self.target = None;
            return out;
        }
        // An act on a node that went from under it (yesterday's at the day's turn, a Motherlode sunk at its close).
        let sunk = self.live.as_ref().is_some_and(|l| {
            let lode_shut = l.node.closes_at_s.is_some_and(|c| f.wall_ms / 1000.0 >= c);
            let stale = turned && !matches!(l.node.kind, Kind::Body | Kind::Haul);
            lode_shut || stale
        });
        if sunk {
            self.cancel();
            out.toast(ACT_GONE_LINE, false);
        }
        if let Some(mut l) = self.live.take() {
            let pos = (f.feet[0], f.feet[2]);
            let i = ActInput {
                held: input.held || l.started.held_by_use,
                attack: input.attack,
                view: f.view,
                pos,
                aim: Some(aim_at(f.eye, [l.node.at[0], l.node.at[1] + l.node.lift, l.node.at[2]], f.view)),
            };
            let landed = |a: &Act| if let Act::Mine(m) = a { m.landed } else { 0.0 };
            let was = landed(&l.started.act);
            let dice = &mut self.dice;
            l.started.act.tick(f.dt, &i, &mut || dice.next_f64());
            // gatherHost.js blowLanded: a worked vein opens to its share every blow but the last, and sheds its chunks
            // out of the struck face toward the striker - the most where the blow broke it
            if let (true, Act::Mine(m)) = (landed(&l.started.act) > was, &l.started.act) {
                use dfo_hosts::gather_blow::{chunks_for, shed_chunks};
                if !m.done {
                    self.crack = m.progress();
                }
                let n = chunks_for(m.done, m.last == Some(dfo_rulesf::systems::mine_act::Strike::Glint));
                let at = [l.node.at[0], l.node.at[1] + l.node.lift, l.node.at[2]];
                let dice = &mut self.dice;
                let chunks = shed_chunks(at, f.eye, n, &mut || dice.next_f64(), l.node.at[1], None);
                self.bursts.push((l.node.key.clone(), chunks));
            }
            let st = l.started.act.ear(rows.gentle());
            self.pose.frame(Some((l.id, Some(&st))));
            out.pose = self.pose.fields(Some(&st));
            let reach = l.node.reach.unwrap_or(NODE_REACH) + 1.0;
            let away = (l.node.at[0] - f.eye[0]).hypot(l.node.at[2] - f.eye[2]) > reach;
            let gone = !rows.nodes().iter().any(|n| n.key == l.node.key);
            out.pointer = act_pointer(l.started.act.word(), rows.gentle());
            if l.started.act.cancelled() || away || gone || !f.live {
                l.started.act.cancel();
                out.toast(ACT_STOPPED_LINE, false);
                out.pointer = None;
            } else if l.started.act.done() {
                out.meter = Some((1.0, l.started.label.clone()));
                self.finish(l, &mut out, rows, f.wall_ms);
            } else {
                out.meter = Some((l.started.act.progress(), l.started.label.clone()));
                self.live = Some(l);
            }
            return out;
        }
        self.pose.frame(None);
        out.pose = self.pose.fields(None);
        self.target = if f.live { Self::find_target(f, rows, &self.lodes) } else { None };
        if let Some((t, pitch)) = &self.target {
            let plans = rows_for(t, rows, Some(*pitch));
            let ready: Vec<&Plan> = plans.iter().filter(|p| p.ready).collect();
            let key = rows.key_label("Interact");
            out.prompt = if ready.len() > 1 {
                let rest = ready.iter().map(|p| p.verb.as_str()).collect::<Vec<_>>().join(" / ");
                Some(Prompt { key, verb: "Choose".into(), rest, alt: String::new() })
            } else {
                ready.first().copied().or(plans.first()).map(|p| Prompt {
                    key,
                    verb: p.verb.clone(),
                    rest: p.rest.clone(),
                    alt: String::new(),
                })
            };
        }
        // the list goes with its node, or when let go; while open, E is its own
        if self.menu.as_ref().is_some_and(|(k, ..)| self.target.as_ref().is_none_or(|(t, _)| t.key != *k)) {
            self.menu = None;
        }
        match input.pick {
            Some(usize::MAX) => self.menu = None,
            Some(i) if self.menu.is_some() => self.pick(i, rows, &mut out),
            _ => {}
        }
        if let Some((_, _, labels)) = &self.menu {
            out.menu = labels.iter().enumerate().map(|(i, l)| format!("{} {l}", i + 1)).collect();
            out.took = input.press;
        } else if input.press {
            out.took = self.press(rows, &mut out);
        }
        out
    }

    /// The node's rows stand open as a list.
    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }
}

/// A number as the JS's template says it.
fn js(n: f64) -> String {
    dfo_travel::js::num_str(n)
}

#[cfg(test)]
mod tests {
    use super::super::herb::tests::patch;
    use super::*;
    use std::cell::RefCell;

    struct Rows {
        node: Node,
        said: RefCell<Vec<Harvested>>,
    }
    impl GatherRows for Rows {
        fn open(&self) -> bool {
            true
        }
        fn nodes(&self) -> Vec<Node> {
            vec![self.node.clone()]
        }
        fn harvested(&self) -> Vec<Harvested> {
            self.said.take()
        }
    }

    #[test]
    fn a_landed_blow_cracks_the_vein_and_sheds_chunks_that_fall_and_go() {
        struct Pick(Rows);
        impl GatherRows for Pick {
            fn open(&self) -> bool {
                true
            }
            fn nodes(&self) -> Vec<Node> {
                self.0.nodes()
            }
            fn tool(&self, _t: i64) -> bool {
                true
            }
        }
        let mut n = patch(1.0);
        (n.kind, n.what, n.key, n.at) = (Kind::Mine, Some("vein".into()), "mine:1:2:3:0".into(), [0.0, 0.0, 2.0]);
        n.material = Some("metal:iron".into());
        let rows = Pick(Rows { node: n, said: RefCell::new(Vec::new()) });
        let mut h = GatherHost::default();
        let f = GatherFrame { dt: 0.05, eye: [0.0, 0.3, 0.0], fwd: [0.0, 0.0, 1.0], live: true, ..Default::default() };
        h.frame(&f, &rows, &GatherInput { press: true, ..Default::default() });
        assert!(h.acting(), "the vein's act plays");
        for _ in 0..200 {
            h.frame(&f, &rows, &GatherInput { attack: true, ..Default::default() });
            if !h.bursts().is_empty() {
                break;
            }
        }
        assert!(!h.bursts().is_empty(), "a blow landed and shed its chunks");
        assert_eq!(h.bursts()[0].0, "mine:1:2:3:0");
        assert!(h.struck().is_none_or(|(k, share)| k == "mine:1:2:3:0" && share > 0.0));
        for _ in 0..200 {
            h.frame(&GatherFrame { live: false, ..f }, &rows, &GatherInput::default());
        }
        assert!(h.bursts().is_empty(), "the chunks lie, sink and go");
    }

    #[test]
    fn two_ready_rows_open_as_a_list_and_a_number_picks_one() {
        struct Both(Rows);
        impl GatherRows for Both {
            fn open(&self) -> bool {
                true
            }
            fn nodes(&self) -> Vec<Node> {
                self.0.nodes()
            }
            fn tool(&self, _t: i64) -> bool {
                true
            }
        }
        let mut n = patch(1.0);
        n.at = [0.0, 0.0, 2.0];
        let rows = Both(Rows { node: n, said: RefCell::new(Vec::new()) });
        let mut h = GatherHost::default();
        let f = GatherFrame { dt: 0.05, eye: [0.0, 0.3, 0.0], fwd: [0.0, 0.0, 1.0], live: true, ..Default::default() };
        let out = h.frame(&f, &rows, &GatherInput { press: true, ..Default::default() });
        assert!(out.took && h.menu_open() && !h.acting(), "the list opens, no act yet");
        let out = h.frame(&f, &rows, &GatherInput::default());
        assert_eq!(out.menu.len(), 2, "{:?}", out.menu);
        assert!(out.menu[0].starts_with("1 "));
        h.frame(&f, &rows, &GatherInput { pick: Some(usize::MAX), ..Default::default() });
        assert!(!h.menu_open(), "Escape lets it go");
        h.frame(&f, &rows, &GatherInput { press: true, ..Default::default() });
        h.frame(&f, &rows, &GatherInput { pick: Some(1), ..Default::default() });
        assert!(h.acting() && !h.menu_open(), "the second row's act plays");
    }

    #[test]
    fn a_press_plays_the_act_asks_the_harvest_and_says_the_answer() {
        let mut n = patch(1.0);
        n.at = [0.0, 0.0, 2.0];
        let rows = Rows { node: n, said: RefCell::new(Vec::new()) };
        let mut h = GatherHost::default();
        let f = GatherFrame { dt: 0.05, eye: [0.0, 0.3, 0.0], fwd: [0.0, 0.0, 1.0], live: true, ..Default::default() };
        let out = h.frame(&f, &rows, &GatherInput { press: true, ..Default::default() });
        assert!(out.took && h.acting(), "a ready patch starts its act");
        assert_eq!(out.prompt.map(|p| p.verb), Some("Pick the herb".to_string()));
        let held = GatherInput { held: true, ..Default::default() };
        let mut asked = Vec::new();
        for _ in 0..400 {
            asked = h.frame(&f, &rows, &held).intents;
            if !asked.is_empty() {
                break;
            }
        }
        let Some(Intent::Ui(a)) = asked.first() else { panic!("no harvest asked") };
        assert_eq!((a.screen.as_str(), a.verb.as_str()), (HARVEST, "harvest"));
        assert!(a.args[0].contains("\"node\":\"herb:1:2:3:0\""), "{}", a.args[0]);
        rows.said.borrow_mut().push(Harvested {
            node: "herb:1:2:3:0".into(),
            reply: json!({ "ok": true, "data": { "material": "metal:silver", "qty": 1, "xp": 15,
                "track": { "profession": "herbalism", "rank": 25 } } }),
            before: None,
        });
        let out = h.frame(&f, &rows, &GatherInput::default());
        let lines: Vec<&str> = out.toasts.iter().map(|(t, _)| t.as_str()).collect();
        assert!(lines.iter().any(|l| l.starts_with("+15 Herbalism XP")), "{lines:?}");
        assert!(lines.contains(&"Herbalism 0 -> 25"), "{lines:?}");
        assert_eq!(out.banner.as_deref(), Some("Apprentice Herbalist"));
    }

    #[test]
    fn a_completed_act_wears_its_tool_and_a_broken_one_leaves_the_pack() {
        use dfo_travel::forage_loot::ft;
        let mut save = json!({ "items": [
            { "templateIndex": ft::SICKLE, "currentCondition": 0 },
            { "templateIndex": ft::SICKLE, "currentCondition": 2, "name": "Sickle" } ] });
        assert_eq!(act_tool("herbalism", "herbs"), Some(ft::SICKLE));
        assert_eq!(act_tool("herbalism", "food"), Some(ft::BASKET));
        assert_eq!(wear_tool(&mut save, ft::SICKLE), None);
        assert_eq!(save["items"][1]["currentCondition"], json!(1.0));
        assert!(wear_tool(&mut save, ft::SICKLE).is_some_and(|l| l.contains("broke")));
        assert_eq!(save["items"].as_array().map(Vec::len), Some(1));
        assert_eq!(wear_tool(&mut save, ft::WOOD_AXE), None);
    }

    #[test]
    fn a_harvests_find_says_its_silver_and_keeps_the_balance() {
        let rows = Rows { node: patch(1.0), said: RefCell::new(Vec::new()) };
        let mut h = GatherHost::default();
        rows.said.borrow_mut().push(Harvested {
            node: "herb:1:2:3:0".into(),
            reply: json!({ "ok": true, "data": { "material": "metal:silver", "qty": 1, "xp": 5,
                "marks": { "struck": 3, "balance": 40, "today": { "found": 2, "max": 9 } },
                "track": { "profession": "herbalism", "rank": 1 } } }),
            before: None,
        });
        let out = h.frame(&GatherFrame::default(), &rows, &GatherInput::default());
        let want = dfo_netrest::side::marks_book::text_found(3.0, Some(40.0), "gather");
        assert!(out.toasts.iter().any(|(t, _)| *t == want), "{:?}", out.toasts);
        assert_eq!(h.marks.balance, json!(40.0));
        assert_eq!(h.marks.today["gathered"], json!(2.0));
    }

    #[test]
    fn an_answered_haul_is_a_catch_heard_each_time_and_logged_once() {
        use std::rc::Rc;
        let key = "haul:1200:300:20000:888888888888";
        let rows = Rows { node: patch(1.0), said: RefCell::new(Vec::new()) };
        let mut h = GatherHost::default();
        let heard = Rc::new(RefCell::new(Vec::new()));
        let into = heard.clone();
        h.acts.set_sink(Some(Box::new(move |k: &str, n: f64| {
            into.borrow_mut().push(k.to_string());
            n
        })));
        let reply = json!({ "ok": true, "data": { "node": key, "qty": 1, "xp": 5,
            "track": { "profession": "fishing", "rank": 1 } } });
        for _ in 0..2 {
            rows.said.borrow_mut().push(Harvested { node: key.into(), reply: reply.clone(), before: None });
            h.frame(&GatherFrame::default(), &rows, &GatherInput::default());
        }
        assert_eq!(*heard.borrow(), vec!["fish-caught", "fish-caught"]);
        let logged: i64 = h.gathered.fish.values().map(|g| g.n).sum();
        let species = dfo_rulesg::haul_species::species_of_haul(key, 0.0);
        assert_eq!(logged, i64::from(species.is_some()), "the species once a haul");
    }

    #[test]
    fn a_node_behind_the_collider_is_no_target_and_the_next_seen_is() {
        struct Walled(Vec<Node>);
        impl GatherRows for Walled {
            fn nodes(&self) -> Vec<Node> {
                self.0.clone()
            }
            // a wall stands across x = 0..1 between the eye and anything past z = 1
            fn clear(&self, _from: [f64; 3], to: [f64; 3]) -> bool {
                !(to[0] > -0.1 && to[2] > 1.0)
            }
        }
        let (mut ahead, mut aside) = (patch(1.0), patch(2.0));
        ahead.at = [0.0, 0.0, 2.0];
        aside.at = [-0.3, 0.0, 2.0];
        aside.key = "herb:1:2:3:1".into();
        let f = GatherFrame { eye: [0.0, 0.3, 0.0], fwd: [0.0, 0.0, 1.0], live: true, ..Default::default() };
        let rows = Walled(vec![ahead.clone(), aside.clone()]);
        let (t, _) = GatherHost::find_target(&f, &rows, &Default::default()).expect("the one seen");
        assert_eq!(t.key, aside.key, "the nearer the look is behind the wall");
        assert!(GatherHost::find_target(&f, &Walled(vec![ahead]), &Default::default()).is_none());
    }
}
