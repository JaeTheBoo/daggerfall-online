//! A sigil's and a set's words and card model (`src/systems/sigil/sigil.js` sigilLines, sigilView, sigilProgressText,
//! sigilRiseLine; `src/systems/sigil/sigilSets.js` wornSetPieces, setState, setCardView, setLines, setSigilLines,
//! setRiseLine; `src/systems/sigil/setReach.js` reachOfRanks). Display only: the blow, the drink and the rolls are the
//! game's. The stages and the sets' records - each tier's words already written at each of the five stages - come from
//! `data/sigils.json`, which the conformance fixture writes from the JS.

use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

use crate::equip::slot;
use crate::item::Item;
use crate::lawdata::LawData;
use crate::marks::valid_sigil;
use crate::rarity::field;
use crate::ItemRules;

/// The stages and the sets, as the conformance fixture writes them (`fixtures/sigils/sigils.json`).
pub const SIGILS_JSON: &str = include_str!("../data/sigils.json");

/// One of the five stages: the xp the sigil's own rank opens it at, the Renown that opens it in a hand, its name, and
/// the share of the power it wakes (per cent).
#[derive(Debug, PartialEq, Deserialize)]
pub struct Stage {
    pub xp: f64,
    pub renown: f64,
    pub name: String,
    pub share: f64,
}

/// A tier's numbers and words at one stage.
#[derive(Debug, PartialEq, Deserialize)]
pub struct TierWords {
    pub values: Vec<(String, f64)>,
    pub text: String,
    pub brief: String,
}

/// A set's tier: the pieces it wants, its key and name, and its words at each stage (Faint to Ascendant).
#[derive(Debug, PartialEq, Deserialize)]
pub struct Tier {
    pub at: usize,
    pub key: String,
    pub name: String,
    pub stages: Vec<TierWords>,
}

/// A set's record (`SIGIL_SETS`).
#[derive(Debug, PartialEq, Deserialize)]
pub struct SigilSet {
    pub id: String,
    pub name: String,
    pub prince: String,
    pub colour: String,
    pub aetheric: bool,
    /// The raiding party whose raids pay it.
    pub raid: Option<f64>,
    pub role: String,
    pub tiers: Vec<Tier>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SigilData {
    pub stages: Vec<Stage>,
    pub set_ids: Vec<String>,
    pub sets: Vec<SigilSet>,
}

impl SigilData {
    pub fn get() -> &'static SigilData {
        static DATA: OnceLock<SigilData> = OnceLock::new();
        DATA.get_or_init(|| {
            serde_json::from_str(SIGILS_JSON).unwrap_or_else(|e| panic!("data/sigils.json: {e}"))
        })
    }
}

fn stages() -> &'static [Stage] {
    &SigilData::get().stages
}
/// `SET_STAGE_MAX`: Ascendant.
const STAGE_MAX: usize = 4;
/// `CATCH_UP_MULT`: how much faster a piece behind its set's reach drinks.
pub const CATCH_UP_MULT: f64 = 3.0;
/// `SET_PLACES`: the nine places a set is worn, in a card's order.
pub const SET_PLACES: [&str; 9] = [
    "head",
    "right arm",
    "left arm",
    "chest",
    "hands",
    "legs",
    "feet",
    "shield",
    "weapon",
];
/// `SET_BODY_SLOTS`: the body pieces' equip slots, in `SET_PLACES` order.
const SET_BODY_SLOTS: [i32; 7] = [
    slot::HEAD,
    slot::RIGHT_ARM,
    slot::LEFT_ARM,
    slot::CHEST_ARMOR,
    slot::GLOVES,
    slot::LEGS_ARMOR,
    slot::FEET,
];

/// The session a sigil is read in: online or not, the Renown the page knows, a duel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SigilSession {
    pub online: bool,
    pub renown: Option<i64>,
    pub dueling: bool,
}

impl SigilSession {
    /// `sigilRenown()`: the Renown, known online only, a safe integer from 1.
    pub fn renown(&self) -> Option<i64> {
        self.renown
            .filter(|r| self.online && (1..=9_007_199_254_740_991).contains(r))
    }

    /// `setsSleep()`: why every set sleeps - offline, waiting for the Renown, a duel - or none.
    pub fn sleep(&self) -> Option<&'static str> {
        if !self.online {
            Some("offline")
        } else if self.renown().is_none() {
            Some("renown")
        } else if self.dueling {
            Some("duel")
        } else {
            None
        }
    }
}

/// `validPower(p)` on a valid sigil: a whole power inside the widest band.
fn has_blow(s: Option<&Value>) -> bool {
    let max = LawData::get()
        .sigil_bands
        .get("legendary")
        .map_or(f64::NAN, |b| b[1]);
    valid_sigil(s)
        && field(s, "power")
            .and_then(Value::as_f64)
            .is_some_and(|p| p.fract() == 0.0 && p >= 1.0 && p <= max)
}

/// `sigilSetId(s)`: the set a valid sigil names.
fn sigil_set_id(s: Option<&Value>) -> Option<&str> {
    if !valid_sigil(s) {
        return None;
    }
    field(s, "set").and_then(Value::as_str)
}

fn num(s: Option<&Value>, k: &str) -> f64 {
    field(s, k).and_then(Value::as_f64).unwrap_or(0.0)
}

/// `sigilRank(sigil)`: the sigil's own stage (0 to 4) by its xp; 0 for a malformed record.
pub fn sigil_rank(s: Option<&Value>) -> usize {
    if !valid_sigil(s) {
        return 0;
    }
    let xp = num(s, "xp");
    stages().iter().rposition(|st| xp >= st.xp).unwrap_or(0)
}

/// `renownSigilStage(renown)`: the stage a Renown opens, -1 for none.
pub fn renown_sigil_stage(renown: Option<i64>) -> i64 {
    match renown {
        Some(r) if r >= 1 => stages()
            .iter()
            .rposition(|st| r as f64 >= st.renown)
            .map_or(0, |i| i as i64),
        _ => -1,
    }
}

/// `sigilStageIn(sigil, renown)`: the lower of the sigil's rank and the Renown's stage, -1 dormant.
pub fn sigil_stage_in(s: Option<&Value>, renown: Option<i64>) -> i64 {
    if !valid_sigil(s) {
        return -1;
    }
    let cap = renown_sigil_stage(renown);
    if cap < 0 {
        -1
    } else {
        (sigil_rank(s) as i64).min(cap)
    }
}

/// `sigilPercent(sigil, renown)`: the per cent a sigil adds to a blow in a hand of this Renown.
pub fn sigil_percent(s: Option<&Value>, renown: Option<i64>) -> f64 {
    if !has_blow(s) {
        return 0.0;
    }
    match usize::try_from(sigil_stage_in(s, renown)) {
        Ok(st) => num(s, "power") * stages()[st].share / 100.0,
        Err(_) => 0.0,
    }
}

/// `n.toLocaleString('en-US')` of a whole number.
fn grouped(n: f64) -> String {
    let digits = crate::js::number_to_string(n.abs());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `pctText(p)`: whole, or to one place.
fn pct_text(p: f64) -> String {
    if p.fract() == 0.0 {
        crate::js::number_to_string(p)
    } else {
        crate::js::to_fixed(p, 1)
    }
}

/// `sigilLines(item)`: what a weapon's sigil gives in my hand now, how far it has grown and what holds it.
pub fn sigil_lines(item: &Item, session: &SigilSession) -> Vec<String> {
    let s = item.get("sigil");
    if !valid_sigil(s) {
        return Vec::new();
    }
    let st_list = stages();
    let rank = sigil_rank(s);
    let blow = has_blow(s);
    let power = crate::js::number_to_string(num(s, "power"));
    let Some(renown) = session.renown() else {
        let full = if blow {
            format!(": +{power}% at Ascendant")
        } else {
            String::new()
        };
        return vec![format!("Sigil (Dormant: works online only){full}")];
    };
    let st = sigil_stage_in(s, Some(renown)).max(0) as usize;
    let mut out = vec![if blow {
        format!(
            "Sigil ({}): +{}% damage, +{power}% at Ascendant",
            st_list[st].name,
            pct_text(sigil_percent(s, Some(renown)))
        )
    } else {
        format!("Sigil ({})", st_list[st].name)
    }];
    if rank > st {
        out.push(format!(
            "Limited to {} by your Renown ({} at Renown {})",
            st_list[st].name,
            st_list[st + 1].name,
            crate::js::number_to_string(st_list[st + 1].renown)
        ));
    } else if let Some(next) = st_list.get(rank + 1) {
        out.push(format!(
            "{}: {} / {} to {}",
            st_list[rank].name,
            grouped(num(s, "xp")),
            grouped(next.xp),
            next.name
        ));
    }
    let party = num(s, "party");
    if party > 1.0 {
        out.push(format!(
            "Won in a fight of {}",
            crate::js::number_to_string(party)
        ));
    }
    out
}

/// `sigilView(item)`: the model a card draws of a sigil.
#[derive(Debug, Clone, PartialEq)]
pub struct SigilView {
    /// The sigil's own growth (0 to 4).
    pub rank: usize,
    /// The stage my Renown lets it wake to, -1 dormant.
    pub stage: i64,
    pub dormant: bool,
    /// The Renown is the lower.
    pub held: bool,
    pub name: &'static str,
    pub pct: f64,
    pub full: Option<f64>,
    pub xp: f64,
    pub from: f64,
    pub to: Option<f64>,
    pub next: Option<&'static str>,
    /// The share of the way from its rank's xp to the next one's (1 at Ascendant).
    pub frac: f64,
    pub party: f64,
    /// The Renown that opens its next stage in my hand.
    pub unlock: Option<f64>,
    /// Each stage: grown into, and awake.
    pub stages: Vec<(bool, bool)>,
    pub blow: bool,
    pub set: Option<String>,
}

/// `sigilView(item)`, or `None` for a weapon without a sigil.
pub fn sigil_view(item: &Item, session: &SigilSession) -> Option<SigilView> {
    let s = item.get("sigil");
    if !valid_sigil(s) {
        return None;
    }
    let st_list = stages();
    let renown = session.renown();
    let rank = sigil_rank(s);
    let stage = sigil_stage_in(s, renown);
    let dormant = stage < 0;
    let next = st_list.get(rank + 1);
    let from = st_list[rank].xp;
    let held = !dormant && rank as i64 > stage;
    let xp = num(s, "xp");
    let blow = has_blow(s);
    Some(SigilView {
        rank,
        stage,
        dormant,
        held,
        name: if dormant {
            "Dormant"
        } else {
            st_list[stage as usize].name.as_str()
        },
        pct: sigil_percent(s, renown),
        full: blow.then(|| num(s, "power")),
        xp,
        from,
        to: next.map(|n| n.xp),
        next: next.map(|n| n.name.as_str()),
        frac: next.map_or(1.0, |n| ((xp - from) / (n.xp - from)).clamp(0.0, 1.0)),
        party: num(s, "party"),
        unlock: held.then(|| st_list[stage as usize + 1].renown),
        stages: (0..st_list.len())
            .map(|i| (i <= rank, !dormant && i as i64 <= stage))
            .collect(),
        blow,
        set: sigil_set_id(s).map(str::to_string),
    })
}

/// `sigilProgressText(v)`: "7,420 / 12,500 to Bright", or "Fully grown".
pub fn sigil_progress_text(v: Option<&SigilView>) -> String {
    match v {
        None => String::new(),
        Some(SigilView { to: None, .. }) => "Fully grown".into(),
        Some(v) => format!(
            "{} / {} to {}",
            grouped(v.xp),
            grouped(v.to.unwrap_or(0.0)),
            v.next.unwrap_or("")
        ),
    }
}

/// The Renown's hold on a rise line: " Your Renown limits it to X until Renown n." where it is lower.
fn renown_hold(rank: usize, session: &SigilSession) -> String {
    let cap = renown_sigil_stage(session.renown());
    if cap < 0 || cap >= rank as i64 {
        return String::new();
    }
    let st = stages();
    let cap = cap as usize;
    format!(
        " Your Renown limits it to {} until Renown {}.",
        st[cap].name,
        crate::js::number_to_string(st[cap + 1].renown)
    )
}

/// `sigilRiseLine(name, rank)`: what the page says when a sigil in my hand rises.
pub fn sigil_rise_line(name: &str, rank: usize, session: &SigilSession) -> Option<String> {
    let stage = stages().get(rank)?;
    Some(format!(
        "The sigil on your {name} brightens: {}.{}",
        stage.name,
        renown_hold(rank, session)
    ))
}

/// `setById(id)`.
pub fn set_by_id(id: &str) -> Option<&'static SigilSet> {
    SigilData::get().sets.iter().find(|s| s.id == id)
}

/// `setRiseLine(id, rank)`: what the page says when a set I wear rises.
pub fn set_rise_line(id: &str, rank: usize, session: &SigilSession) -> Option<String> {
    let set = set_by_id(id)?;
    let stage = stages().get(rank)?;
    let whose = if set.name.starts_with("The ") {
        set.name.clone()
    } else {
        format!("Your {}", set.name)
    };
    Some(format!(
        "{whose} brightens: {}.{}",
        stage.name,
        renown_hold(rank, session)
    ))
}

/// `reachOfRanks(ranks)`: the stage the second-best piece stands at, -1 for fewer than two.
pub fn reach_of_ranks(ranks: &[usize]) -> i64 {
    let mut sorted = ranks.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.get(1).map_or(-1, |r| *r as i64)
}

/// A tier as a set stands: its numbers and words at the set's stage (Faint's while it sleeps), and at Ascendant.
#[derive(Debug, Clone, PartialEq)]
pub struct TierState {
    pub at: usize,
    pub key: &'static str,
    pub name: &'static str,
    pub awake: bool,
    pub values: &'static [(String, f64)],
    pub text: &'static str,
    pub full: &'static str,
    pub brief: &'static str,
    pub recover: Option<f64>,
}

/// `setState(id, pieces, renown, awake)`: where a set stands on its worn pieces.
#[derive(Debug, Clone, PartialEq)]
pub struct SetState {
    pub set: &'static SigilSet,
    pub count: usize,
    pub stage: i64,
    /// The piece holding the stage back (its index in `pieces`).
    pub held_piece: Option<usize>,
    pub held_renown: bool,
    pub renown_next: Option<f64>,
    pub stage_name: &'static str,
    pub tiers: Vec<TierState>,
}

/// `setState(id, pieces, renown, awake)`.
pub fn set_state(id: &str, pieces: &[&Item], renown: Option<i64>, awake: bool) -> Option<SetState> {
    let set = set_by_id(id)?;
    let st_list = stages();
    let count = pieces.len();
    let cap = if awake {
        renown_sigil_stage(renown)
    } else {
        -1
    };
    let mut low: Option<usize> = None;
    let mut low_xp = f64::INFINITY;
    for (i, p) in pieces.iter().enumerate() {
        let x = crate::js::to_number(field(p.get("sigil"), "xp"));
        let x = if x.is_nan() { 0.0 } else { x };
        if x < low_xp {
            low_xp = x;
            low = Some(i);
        }
    }
    let low_rank = low.map_or(STAGE_MAX as i64 + 1, |i| {
        sigil_rank(pieces[i].get("sigil")) as i64
    });
    let stage = if cap < 0 || count == 0 {
        -1
    } else {
        low_rank.min(cap)
    };
    let (mut held_piece, mut held_renown) = (None, false);
    if stage >= 0 && stage < STAGE_MAX as i64 {
        held_piece = if low_rank <= cap { low } else { None };
        held_renown = cap <= low_rank;
    }
    let at = stage.max(0) as usize;
    Some(SetState {
        set,
        count,
        stage,
        held_piece,
        held_renown,
        renown_next: held_renown.then(|| st_list[stage as usize + 1].renown),
        stage_name: if stage < 0 {
            "Dormant"
        } else {
            st_list[stage as usize].name.as_str()
        },
        tiers: set
            .tiers
            .iter()
            .map(|t| {
                let w = &t.stages[at];
                TierState {
                    at: t.at,
                    key: &t.key,
                    name: &t.name,
                    awake: stage >= 0 && count >= t.at,
                    values: &w.values,
                    text: &w.text,
                    full: &t.stages[STAGE_MAX].text,
                    brief: &w.brief,
                    recover: w
                        .values
                        .iter()
                        .find(|(k, _)| k == "recover")
                        .map(|(_, v)| *v)
                        .filter(|v| v.is_finite()),
                }
            })
            .collect(),
    })
}

/// The faster drink a piece behind its set's reach gets: the stage it leads to.
#[derive(Debug, Clone, PartialEq)]
pub struct CatchUp {
    pub stage: usize,
    pub name: &'static str,
    pub mult: f64,
}

/// `setCardView(item, wearer)`: a set piece's set as its card draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct SetCard {
    pub state: SetState,
    /// The worn pieces' equip slots, in the order the set counts them.
    pub pieces: Vec<usize>,
    /// The nine places filled (`SET_PLACES` order).
    pub places: [bool; 9],
    /// This very piece is worn.
    pub worn: bool,
    /// The worn piece holding the stage back, by its equip slot.
    pub held_slot: Option<usize>,
    pub sleep: Option<&'static str>,
    pub catch_up: Option<CatchUp>,
}

/// `catchUpText(c, next)`: "3x XP to Radiant", or "3x XP" beside the stage it leads to.
pub fn catch_up_text(c: Option<&CatchUp>, next: Option<&str>) -> String {
    match c {
        None => String::new(),
        Some(c) if Some(c.name) == next => format!("{}x XP", crate::js::number_to_string(c.mult)),
        Some(c) => format!("{}x XP to {}", crate::js::number_to_string(c.mult), c.name),
    }
}

/// `setSleepText(sleep)`: why the sets sleep, in the page's words.
pub fn set_sleep_text(sleep: Option<&str>) -> Option<&'static str> {
    match sleep? {
        "offline" => Some("sets only work online"),
        "renown" => Some("waiting for your Renown"),
        "duel" => Some("sets don't work in duels"),
        _ => None,
    }
}

impl ItemRules {
    /// `setIdOf(item)`: the set an item is a piece of - its sigil names one and a set may be worn as it.
    pub fn set_id_of<'a>(&self, item: &'a Item) -> Option<&'a str> {
        self.set_piece_kind(item)?;
        sigil_set_id(item.get("sigil"))
    }

    fn slot_item(slots: &[Option<Item>], s: i32) -> Option<&Item> {
        usize::try_from(s)
            .ok()
            .and_then(|s| slots.get(s))
            .and_then(Option::as_ref)
    }

    /// `wornSetPieces(entity)`: per set, the equip slots of its worn pieces - the body pieces and the shield, and one
    /// weapon a set (the right hand's first) - in the registry's order.
    pub fn worn_set_pieces(&self, slots: &[Option<Item>]) -> Vec<(String, Vec<usize>)> {
        let mut out: Vec<(String, Vec<usize>)> = Vec::new();
        let mut add = |s: i32, it: &Item| {
            let Some(id) = self.set_id_of(it) else { return };
            let s = s as usize;
            match out.iter_mut().find(|(k, _)| k == id) {
                Some((_, v)) => v.push(s),
                None => out.push((id.to_string(), vec![s])),
            }
        };
        for s in SET_BODY_SLOTS {
            if let Some(it) =
                Self::slot_item(slots, s).filter(|it| self.set_piece_kind(it) == Some("armor"))
            {
                add(s, it);
            }
        }
        if let Some(it) = Self::slot_item(slots, slot::LEFT_HAND)
            .filter(|it| self.set_piece_kind(it) == Some("shield"))
        {
            add(slot::LEFT_HAND, it);
        }
        let mut weapon_of: Vec<&str> = Vec::new();
        for s in [slot::RIGHT_HAND, slot::LEFT_HAND] {
            let Some(it) =
                Self::slot_item(slots, s).filter(|it| self.set_piece_kind(it) == Some("weapon"))
            else {
                continue;
            };
            let Some(id) = self.set_id_of(it) else {
                continue;
            };
            if weapon_of.contains(&id) {
                continue;
            }
            weapon_of.push(id);
            add(s, it);
        }
        let ids = &SigilData::get().set_ids;
        let at = |id: &str| ids.iter().position(|x| x == id);
        out.sort_by_key(|(id, _)| at(id));
        out
    }

    /// `setPlacesWorn(entity, id)`: which of the nine places a set's pieces fill.
    pub fn set_places_worn(&self, slots: &[Option<Item>], id: &str) -> [bool; 9] {
        let mut out = [false; 9];
        let is = |it: Option<&Item>, kind: &str| {
            it.is_some_and(|it| {
                self.set_piece_kind(it) == Some(kind) && self.set_id_of(it) == Some(id)
            })
        };
        for (i, s) in SET_BODY_SLOTS.iter().enumerate() {
            out[i] = is(Self::slot_item(slots, *s), "armor");
        }
        let (left, right) = (
            Self::slot_item(slots, slot::LEFT_HAND),
            Self::slot_item(slots, slot::RIGHT_HAND),
        );
        out[7] = is(left, "shield");
        out[8] = is(right, "weapon") || is(left, "weapon");
        out
    }

    /// `setReachOf(entity, id)`: the highest stage a set has stood at - what it wears, or `recorded` (the save's).
    pub fn set_reach_of(&self, slots: &[Option<Item>], id: &str, recorded: i64) -> i64 {
        let ranks: Vec<usize> = self
            .worn_set_pieces(slots)
            .into_iter()
            .find(|(k, _)| k == id)
            .map(|(_, v)| {
                v.iter()
                    .filter_map(|s| slots[*s].as_ref())
                    .map(|p| sigil_rank(p.get("sigil")))
                    .collect()
            })
            .unwrap_or_default();
        recorded.max(reach_of_ranks(&ranks))
    }

    /// `setCardView(item, wearer)`: `item` is a worn piece when it is the very one in `slots`. `recorded` is the
    /// save's reach for the item's set (-1 for none). `None` for an item that is no set piece.
    pub fn set_card_view(
        &self,
        item: &Item,
        slots: &[Option<Item>],
        session: &SigilSession,
        recorded: i64,
    ) -> Option<SetCard> {
        let id = self.set_id_of(item)?;
        set_by_id(id)?;
        let pieces = self
            .worn_set_pieces(slots)
            .into_iter()
            .find(|(k, _)| k == id)
            .map(|(_, v)| v)
            .unwrap_or_default();
        let items: Vec<&Item> = pieces.iter().filter_map(|s| slots[*s].as_ref()).collect();
        let sleep = session.sleep();
        let state = set_state(id, &items, session.renown(), sleep.is_none())?;
        let held_slot = state.held_piece.map(|i| pieces[i]);
        let reach = if held_slot.is_some() {
            self.set_reach_of(slots, id, recorded)
        } else {
            -1
        };
        let catch_up = state
            .held_piece
            .filter(|i| (sigil_rank(items[*i].get("sigil")) as i64) < reach)
            .and_then(|_| {
                let st = stages().get(reach as usize)?;
                Some(CatchUp {
                    stage: reach as usize,
                    name: st.name.as_str(),
                    mult: CATCH_UP_MULT,
                })
            });
        Some(SetCard {
            places: self.set_places_worn(slots, id),
            worn: items.iter().any(|p| std::ptr::eq(*p, item)),
            pieces,
            held_slot,
            sleep,
            catch_up,
            state,
        })
    }

    /// `setLines(item, wearer)`: the set in words - its name and what is worn, then a line a tier.
    pub fn set_lines(
        &self,
        item: &Item,
        slots: &[Option<Item>],
        session: &SigilSession,
        recorded: i64,
    ) -> Vec<String> {
        let Some(v) = self.set_card_view(item, slots, session, recorded) else {
            return Vec::new();
        };
        let st = &v.state;
        let stage_name = if st.stage < 0 {
            String::new()
        } else {
            format!(", {}", st.stage_name)
        };
        let why = set_sleep_text(v.sleep).map_or(String::new(), |w| format!(" ({w})"));
        let catch_up = v.catch_up.as_ref().map_or(String::new(), |c| {
            format!(", {}", catch_up_text(Some(c), None))
        });
        let mut out = vec![format!(
            "{}: {} of {} worn{stage_name}{why}{catch_up}",
            st.set.name,
            st.count,
            SET_PLACES.len()
        )];
        for t in &st.tiers {
            let recover = t.recover.map_or(String::new(), |r| {
                format!(", every {}s", crate::js::number_to_string(r))
            });
            let tail = if t.awake {
                String::new()
            } else if st.count < t.at {
                format!(" ({} more)", t.at - st.count)
            } else {
                " (inactive)".into()
            };
            out.push(format!(
                "{} pieces - {}: {}{recover}{tail}",
                t.at, t.name, t.brief
            ));
        }
        out
    }

    /// `setSigilLines(item)`: a set's armour asleep in a duel says so; anything else, its sigil's lines.
    pub fn set_sigil_lines(&self, item: &Item, session: &SigilSession) -> Vec<String> {
        let lines = sigil_lines(item, session);
        if !lines.is_empty()
            && session.dueling
            && self.set_id_of(item).is_some()
            && !has_blow(item.get("sigil"))
        {
            return vec!["Sigil (inactive in a duel)".into()];
        }
        lines
    }
}
