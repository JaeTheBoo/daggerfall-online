//! The gathering host (src/scenes/gatherHost.js `createGatherHost`): the node the crosshair is on and its prompt, an act
//! started by a press, played a frame at a time on its kind's machine, its harvest asked of the service, and the
//! service's answer said (the haul cards, or the lines; a rank's rise and its banner). The yields, the rolls and the
//! counting are the service's: the act's report rides the harvest's ask, and nothing here decides what it brings.

use std::collections::HashMap;

use dfo_audio::made::Mulberry32;
use dfo_hosts::land::gather_host::{
    act_pointer, aim_at, aim_cone, need_line, stores_line, stores_where_line, Aimable, Goods, PlanWords, ACT_GONE_LINE,
    ACT_STOPPED_LINE, BANNER_RANKS, CHIP_S, KEPT_LINE, KEPT_SIGNED_OUT_LINE, LAPSED_LINE, NODE_REACH, OVER_SAID_MS,
};

use dfo_rulesf::systems::herb_act::{HerbAct, HerbInput, HerbKind, HerbReport};
use dfo_rulesf::systems::mine_act::MineAct;
use dfo_seats::fish::FishAct;
use dfo_sysa::chop_act::ChopAct;
use dfo_sysb::sw::trace_act::{Aim, TraceAct};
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
    ("gather", "src/scenes/gatherHost.js:fell / fallNow (a node's fall and its chunks: the stream stands what the book says)"),
    ("gather", "src/scenes/gatherHost.js:createGatherHost deps.choose / deps.plaque (the menu of a node's acts: the first ready act is pressed)"),
    ("gather", "src/net/marksBook.js:findLine (a find's line where no card stands: its card is said)"),
    ("gather", "src/systems/foraging/foragingInstall.js:wearForagingTool (the tool worn by one: the pack's, the world's)"),
    ("gather", "src/net/peer/peerGather.js:createGatherPose (the act's beats for the others: the pose's)"),
    ("gather", "src/systems/questlines/qlActs.js:noteAct (the quests' acts: the client quest machine reads no gather row yet)"),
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
    node: Node,
    started: Started,
}

/// A harvest asked and not yet answered: what its answer is said with.
struct Pending {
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
        Kind::Body => vec![hunt::plan(n, rows, pitch)],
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
        }
    }
}

impl GatherHost {
    /// An act is playing.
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
    fn find_target(f: &GatherFrame, rows: &dyn GatherRows) -> Option<(Node, f64)> {
        let nodes = rows.nodes();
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
                self.live = Some(Live { node: n, started: s });
            }
            Err(r) => out.toast(&r, false),
        }
    }

    /// `press`: E at the target - the act's own while one plays; else the first ready act, or what the node needs.
    /// True when the press was the host's.
    pub fn press(&mut self, rows: &dyn GatherRows, out: &mut GatherOut) -> bool {
        if self.live.is_some() {
            return true;
        }
        let Some((t, pitch)) = self.target.clone().filter(|_| rows.open()) else { return false };
        let plans = rows_for(&t, rows, Some(pitch));
        let Some(p) = plans.iter().find(|p| p.ready).or(plans.first()).cloned() else { return false };
        if p.ready {
            self.start(t, &p, rows, out);
            return true;
        }
        let words = PlanWords {
            ready: p.ready,
            rest: Some(&p.rest),
            verb: &p.verb,
            needs_rank: p.needs_rank,
            profession_name: profession_name(p.profession),
        };
        let line = need_line(Some(&words), || rows.rank(p.profession) as i64);
        if line.is_empty() {
            return false;
        }
        out.toast(&line, false);
        true
    }

    /// `finish`: the act's report asked of the service as a harvest; its answer is said when it comes.
    fn finish(&mut self, l: Live, out: &mut GatherOut, rows: &dyn GatherRows, now_ms: f64) {
        let Some(report) = l.started.act.report() else { return };
        let clean = report["clean"] == Value::Bool(true) || num(report.get("finds")) >= 3.0;
        let (n, s) = (l.node, l.started);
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
        self.pending.insert(
            n.key.clone(),
            Pending { kind: n.kind, profession: s.profession, before, note, climate: n.climate.unwrap_or(0.0) },
        );
        out.intents.push(ask(HARVEST, "harvest", &[&req.to_string()]));
    }

    /// `answered`: the service's answer to a harvest, said.
    fn answered(&mut self, h: &Harvested, rows: &dyn GatherRows, f: &GatherFrame, out: &mut GatherOut) {
        let r = &h.reply;
        if r.get("elsewhere").is_some_and(|e| e == &Value::Bool(true)) {
            return;
        }
        let a = self.pending.remove(&h.node);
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
            let cards: Vec<Card> = if f.live && rows.cards() {
                harvest_hauls(d, species.map(|s| s.item_name.as_str()), &note, cc)
            } else {
                Vec::new()
            };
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
            let dice = &mut self.dice;
            l.started.act.tick(f.dt, &i, &mut || dice.next_f64());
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
        self.target = if f.live { Self::find_target(f, rows) } else { None };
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
        if input.press {
            out.took = self.press(rows, &mut out);
        }
        out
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
        let (t, _) = GatherHost::find_target(&f, &rows).expect("the one seen");
        assert_eq!(t.key, aside.key, "the nearer the look is behind the wall");
        assert!(GatherHost::find_target(&f, &Walled(vec![ahead])).is_none());
    }
}
