//! The gathering hosts' service side online (src/scenes/gatherHost.js with src/net/profBook.js): the harvest a host
//! asks goes to `accountProf.harvest` as the book's `send` builds it, and the answer is run through the book's own
//! `harvest` (its door answering with the service's reply), so the book's taken nodes, Stores and tracks move as the
//! JS's do.

use dfo_trades::professions::book::{BookLaws, Need, ProfBook, ProfHost, RecipeView, StorageThrew};
use serde_json::{json, Value};

/// The harvest's wire body (profBook.js `send` for a harvest carried by no bag): the request with the character and
/// the id the service keys it by.
pub fn harvest_body(req: &Value, character: &str, rid: &str) -> Value {
    let f = |k: &str| req.get(k).cloned().unwrap_or(Value::Null);
    let mut body = json!({
        "character": character, "node": f("node"), "kind": f("kind"), "climate": f("climate"),
        "region": f("region"), "act": f("act"), "at": f("at"), "rid": rid,
    });
    if req.get("jungle") == Some(&Value::Bool(true)) {
        body["jungle"] = Value::Bool(true);
    }
    if let Some(foe) = req.get("foe") {
        body["foe"] = foe.clone();
    }
    if let Some(w) = req.get("watch").filter(|w| w.is_string()) {
        body["watch"] = w.clone();
    }
    body
}

/// A fresh draw in [0, 1) for the ids a body's stamp and a cast mint (the JS's crypto fill and `Math.random`).
pub fn dice() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

/// Harvests need no recipe law.
struct NoLaws;
impl BookLaws for NoLaws {
    fn recipe(&self, _id: &str) -> Option<RecipeView> {
        None
    }
    fn chain_plan(
        &self,
        _inputs: &[Need],
        _workable: &dyn Fn(&str) -> f64,
        _track: &dyn Fn(&str) -> Value,
        _room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>> {
        None
    }
}

/// The book's host for one answered harvest: its door answers with the reply already heard, under the id it was sent.
struct Answered<'a> {
    now: f64,
    character: Option<String>,
    account: Option<String>,
    rid: String,
    reply: &'a Value,
}
impl ProfHost for Answered<'_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn character(&self) -> Option<String> {
        self.character.clone()
    }
    fn account(&self) -> Option<String> {
        self.account.clone()
    }
    fn rid(&mut self) -> String {
        self.rid.clone()
    }
    fn sleep(&mut self, _ms: f64) {}
    fn random(&mut self) -> f64 {
        0.5
    }
    // shortcut: nothing is kept on this device, so a harvest the service did not answer is let go, not asked again
    // by the pump; keep them in the app's store when a reconnect should carry them.
    fn storage_get(&self, _key: &str) -> Result<Option<String>, StorageThrew> {
        Ok(None)
    }
    fn storage_set(&mut self, _key: &str, _text: &str) -> Result<(), StorageThrew> {
        Ok(())
    }
    fn door(&mut self, _method: &str, _args: Vec<Value>) -> Option<Value> {
        Some(self.reply.clone())
    }
    fn refusal_text(&self, error: Option<&str>) -> String {
        dfo_net::account::account_refusal_text(error.unwrap_or_default()).to_string()
    }
    fn laws(&self) -> &dyn BookLaws {
        &NoLaws
    }
}

/// The service's `reply` to harvest `req` sent as `rid`, kept by the book as its own harvest keeps it; what the
/// gathering host is told (`{ ok, data }` or the refusal).
pub fn heard_harvest(
    book: &mut ProfBook,
    who: (Option<String>, Option<String>),
    req: &Value,
    rid: &str,
    reply: &Value,
    now: f64,
) -> Value {
    let (account, character) = who;
    let mut h = Answered { now, character, account, rid: rid.to_string(), reply };
    book.harvest(&mut h, req)
}

/// A rejoin (the save entered again): a new book, as the JS page makes one each load (`createProfBook`), so the next
/// ground tick reads the state from the account service again and the harvests it kept stand taken. The asks in flight
/// keep their tickets, so a late answer still lands on its own ask.
pub fn rejoined(ground: &mut dfo_net::prof_ground::ProfGround, character: Option<String>) {
    ground.book = ProfBook::new(0.0);
    ground.character = character;
}

/// The Professions window's rows online (src/ui/professions/profPages.js and craftHall.js over the book the service
/// answered): each track's rank, bar and XP line, and the Stores' counts. A snapshot of the book, made each frame.
pub struct Hall {
    tracks: serde_json::Map<String, Value>,
    stores: serde_json::Map<String, Value>,
    /// The building the player stands in (its DFU type), whose stations are worked here.
    building: Option<i64>,
    /// What the service says the character made (crafts, works, brews), for the first-time standings.
    made: Option<[Vec<String>; 3]>,
    /// The pack's pieces the enchanting station may take apart: provenance, name, Essence.
    disenchantable: Vec<(String, String, f64)>,
    /// A work's act in the hand, and its station.
    act: Option<(String, dfo_ui_systems::professions::ActPanel)>,
}

impl Hall {
    pub fn of(book: &ProfBook) -> Hall {
        Hall {
            tracks: book.state.tracks.clone(),
            stores: book.state.stores.clone(),
            building: None,
            made: book.state.made.clone(),
            disenchantable: Vec::new(),
            act: None,
        }
    }

    /// The Hall over the pack `items` (profPages.js `disenchantableOf`), none a kept act holds (`pieceKept`).
    pub fn pack(self, items: &[Value], kept: &dyn Fn(&str) -> bool) -> Hall {
        let disenchanter = self
            .tracks
            .get("enchanting")
            .map(|t| dfo_trades::professions::law::specs_at(t).0)
            .is_some_and(|s| s.as_str() == Some(dfo_magic::alchemy::DISENCHANTER));
        Hall { disenchantable: disenchantable_of(items, disenchanter, kept), ..self }
    }

    /// The Hall with a work's act in the hand (prof_craft.rs `chisel_panel`).
    pub fn act(self, act: Option<(String, dfo_ui_systems::professions::ActPanel)>) -> Hall {
        Hall { act, ..self }
    }

    /// The Hall where the player stands in building `b` (prof_craft.rs `here`).
    pub fn at(self, building: Option<i64>) -> Hall {
        Hall { building, ..self }
    }

    /// A station's craft is worked here.
    fn works_here(&self, prof: &str) -> bool {
        !prof.is_empty() && super::prof_craft::here(&super::prof_craft::station_of(prof), self.building).is_some()
    }

    /// A station's own works are worked here (the forge's smelts, the alchemist's brews).
    fn works_at(&self, station: &str) -> bool {
        super::prof_craft::station_at(station).is_some_and(|st| super::prof_craft::here(&st, self.building).is_some())
    }

    /// profPages.js `workOf`: what a station may work of a material (book.js `storesWorkable`: own, bought, loose).
    fn held(&self, key: &str) -> i64 {
        let n = |k: &str| self.stores.get(key).and_then(|v| v.get(k)).and_then(Value::as_f64).unwrap_or(0.0);
        (n("own") + n("bought") + n(dfo_trades::professions::ground::LOOSE_ORIGIN).trunc()) as i64
    }

    /// profPages.js's work rows for a station: its works (`WORK_RECIPES` by station), and at the alchemy
    /// station DFU's potions (`POTION_RECIPES`), each with what the Stores make of it.
    fn works(&self, station: &str, here: bool) -> Vec<dfo_ui_systems::professions::WorkRow> {
        use dfo_trades::professions::works::{work_open, works};
        use dfo_ui_systems::professions::WorkRow;
        let name = |k: &str| crate::hosts::gather::haul::label(k, 1.0, false);
        let mut rows: Vec<WorkRow> = works()
            .all()
            .filter(|w| w.station == station)
            .map(|w| {
                let most = w.inputs.iter().map(|i| self.held(&i.key) / (i.n.max(1.0) as i64)).min().unwrap_or(0);
                let from: Vec<String> = w.inputs.iter().map(|i| format!("{} {}", i.n, name(&i.key))).collect();
                let prefix = w.id.split(':').next().unwrap_or("");
                let mut verb = prefix.to_string();
                if let Some(c) = verb.get_mut(0..1) {
                    c.make_ascii_uppercase();
                }
                let open = work_open(Some(w), self.rank_of(w.xp.unwrap_or("smithing")));
                WorkRow {
                    id: w.id.clone(),
                    line: format!("{} from {}", name(&w.out), from.join(", ")),
                    verb,
                    most,
                    enabled: here && open && most > 0,
                }
            })
            .collect();
        if station == "enchant" {
            rows.extend(self.disenchantable.iter().map(|(prov, name, essence)| WorkRow {
                id: format!("dis:{prov}"),
                line: format!("{name}: {} Arcane Essence", dfo_travel::js::num_str(*essence)),
                verb: "Disenchant".into(),
                most: 1,
                enabled: here,
            }));
        }
        if station == "alchemy" {
            let rank = self.rank_of("alchemy");
            rows.extend(dfo_magic::alchemy::potions().iter().map(|p| {
                // profPages.js: the cauldron `brewKeys` fills, and whether the Stores hold what `brewSpends` spends.
                let held = |k: &str| self.held(k) as f64;
                let keys = dfo_magic::alchemy::brew_keys(Some(p), &held);
                let spends = dfo_magic::alchemy::brew_spends(Some(p), &keys).unwrap_or_default();
                let most = i64::from(!spends.is_empty() && spends.iter().all(|(k, n)| held(k) >= f64::from(*n)));
                WorkRow {
                    id: format!("brew:{}", p.id),
                    line: format!("{} (rank {})", p.name, p.rank),
                    verb: "Brew".into(),
                    most: most.min(1),
                    enabled: here && rank >= p.rank && most > 0,
                }
            }));
        }
        rows
    }

    /// craftHall.js `firstStanding`: a track's first-time bonuses, None while the service has not said what was made.
    fn firsts(&self, track: &str) -> Option<dfo_ui_systems::professions::hall::Standing> {
        let keys = first_makes_of(track);
        if keys.is_empty() {
            return Some(Default::default());
        }
        let spent = first_makes_spent(self.made.as_ref()?, track);
        let share = FIRST_MAKE_SHARE
            .iter()
            .find(|(t, _)| *t == dfo_trades::professions::law::track_of(track))
            .map_or(0, |(_, n)| *n);
        // profBook.js `madeOf` keeps crafts, works and brews only, and the service's `made` sends no `closed`, so
        // `closedTo` is false here as in the JS.
        Some(dfo_ui_systems::professions::hall::Standing {
            all: keys.len() as i64,
            spent: spent as i64,
            share,
            closed: false,
        })
    }

    /// A track's row (`trackHeader`): `trackBar`, `xpLine` and `toNextWords` under the crafter's limit.
    fn row(&self, id: &str, gathering: bool) -> dfo_ui_systems::professions::ProfRow {
        use dfo_trades::professions::law::{craft_limit_of, profession_name, rank_name, xp_for_rank, PROF_RANK_MAX};
        use dfo_ui_systems::professions::hall::number;
        let t = self.tracks.get(id);
        let xp = t.and_then(|t| t.get("xp")).and_then(Value::as_f64).unwrap_or(0.0);
        let rank = t.and_then(|t| t.get("rank")).and_then(Value::as_f64).unwrap_or(0.0);
        let limit = craft_limit_of(self.tracks.values(), id);
        let held = !limit.by.is_empty() && rank >= limit.rank;
        let full = rank >= PROF_RANK_MAX || held;
        let (floor, next) = (xp_for_rank(rank), xp_for_rank(rank + 1.0));
        let bar = if full { 1.0 } else { (xp - floor).max(0.0) / (next - floor).max(1.0) };
        let n = |x: f64| number(x as i64);
        let mut xp_line = if rank >= PROF_RANK_MAX {
            format!("{} XP - Master", n(xp))
        } else if held {
            let cap = limit.cap.max(xp);
            format!("{} / {} XP - the crafter's limit holds it at rank {}", n(xp), n(cap), limit.rank)
        } else {
            format!("{} / {} XP", n(xp), n(next))
        };
        if !full {
            xp_line += &format!(" · {} XP to rank {}", n((next - xp).max(0.0)), rank + 1.0);
        }
        dfo_ui_systems::professions::ProfRow {
            id: id.into(),
            name: profession_name(id).into(),
            gathering,
            rank: rank as i64,
            rank_name: rank_name(rank).into(),
            bar,
            xp_line,
            firsts: if gathering {
                String::new()
            } else {
                dfo_ui_systems::professions::hall::firsts_line(self.firsts(id))
            },
        }
    }
}

impl Hall {
    /// profPages.js's specialisation cards (`SPEC_RANKS`): each rank's choices, the one chosen (`specsAt`, a written
    /// change standing at once), locked under the rank, and a paid change's gate (a change on its way, the week's lock).
    fn specs(&self, id: &str, rank: f64) -> Vec<dfo_ui_systems::professions::SpecRank> {
        use dfo_trades::professions::law as l;
        use dfo_ui_systems::professions::{SpecCard, SpecRank};
        let t = self.tracks.get(id).cloned().unwrap_or(Value::Null);
        let (s50, s100) = l::specs_at(&t);
        let now_s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        let lock = l::respec_lock_until(&t, now_s);
        let coming = t.get("respec_to").is_some_and(|v| v.as_str().is_some_and(|s| !s.is_empty()));
        let merged = !l::disciplines_of(l::track_of(id)).is_empty();
        l::SPEC_RANKS
            .iter()
            .map(|&r| {
                let r = f64::from(r);
                let chosen = if r == 50.0 { &s50 } else { &s100 };
                let cards = l::specialisations(l::track_of(id), r).unwrap_or_default();
                SpecRank {
                    rank: r as i64,
                    chosen: chosen.as_str().map(str::to_string),
                    locked: rank < r,
                    waits: coming || lock.is_some(),
                    lock_until: lock.map(day_of),
                    trial_until: l::spec_trial_until(&t, r, now_s).map(day_of),
                    cost: l::RESPEC_MARKS as i64,
                    days: l::RESPEC_DAYS as i64,
                    cards: cards
                        .iter()
                        .map(|c| SpecCard {
                            id: c.id.into(),
                            name: c.name.into(),
                            text: c.text.into(),
                            of: merged
                                .then(|| l::spec_discipline(c.id).map(l::discipline_name))
                                .flatten()
                                .map(str::to_string),
                            later: c.later.map(str::to_string),
                            coming: None,
                        })
                        .collect(),
                    ..Default::default()
                }
            })
            .collect()
    }
}

/// profPages.js STATION_TILES: a station's id, its tile's name, and the craft whose recipes (recipeLaw RECIPES) it makes.
const STATIONS: [(&str, &str, &str); 9] = [
    ("forge", "Forge", ""),
    ("anvil", "Anvil", "smithing"),
    ("workbench", "Workbench", "carpentry"),
    ("loom", "Loom", "outfitting"),
    ("mason", "Mason's bench", "masonry"),
    ("fire", "Fire", "cooking"),
    ("jeweller", "Jeweler's bench", "jewelcrafting"),
    ("alchemy", "Alchemy", ""),
    ("enchant", "Enchanting", ""),
];

/// alchemyLaw.js `piecePoints`: the enchantment points a recipe's piece carried (its template's, a jewel's own share).
pub fn piece_points(recipe: &str) -> f64 {
    let Some(r) = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(recipe))) else { return 0.0 };
    let t = r.get("templateIndex").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let base = crate::itemart::rules().book.by_index(t).and_then(|t| t.enchantment_points).unwrap_or(0.0);
    match dfo_magic::enchant::jewel_by_id(str_of(r, "id")).filter(|_| str_of(r, "kind") == "jewel") {
        Some(j) => dfo_magic::enchant::jewel_points(j, base, None),
        None => base,
    }
}

/// profPages.js `disenchantableOf`: the pack's crafted pieces (a provenance and a recipe), none the table refuses or
/// a lock holds and no kept act holds (`kept`), each with its points' Essence; a piece of none left out.
pub fn disenchantable_of(
    items: &[Value],
    disenchanter: bool,
    kept: &dyn Fn(&str) -> bool,
) -> Vec<(String, String, f64)> {
    let rules = crate::itemart::rules();
    items
        .iter()
        .filter_map(|v| {
            let prov = v.get("provenance").and_then(Value::as_str).filter(|p| !p.is_empty() && !kept(p))?;
            let recipe = v.get("recipe").and_then(Value::as_str)?;
            let it = dfo_items::Item(v.as_object()?.clone());
            if dfo_economy::trade_modes::trade_refusal(rules, Some(&it), &[]).is_some()
                || dfo_rulesc::systems::item::marks::is_locked(v)
            {
                return None;
            }
            let jewel = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(recipe)))
                .is_some_and(|r| str_of(r, "kind") == "jewel");
            let own = v.get("enchantmentPoints").and_then(Value::as_f64).filter(|p| p.fract() == 0.0);
            let points = match own {
                Some(p) if jewel => p,
                _ => piece_points(recipe),
            };
            (points > 0.0).then(|| {
                let name = rules.item_long_name(&it, Default::default());
                (prov.to_string(), name, dfo_magic::alchemy::essence_of(points, disenchanter))
            })
        })
        .collect()
}

/// recipeLaw.js `FIRST_MAKE_SHARE`: what one first-make pays on each crafting track.
pub const FIRST_MAKE_SHARE: [(&str, i64); 4] =
    [("smithing", 500), ("outfitting", 518), ("building", 1832), ("provisioning", 3171)];

/// recipeLaw.js `firstCraftKey`: a recipe's pattern at its tier.
fn first_craft_key(r: &Value) -> String {
    let tier = r.get("tier").and_then(Value::as_f64).unwrap_or(f64::NAN);
    format!("{}@{}", str_of(r, "product"), dfo_travel::js::num_str(tier))
}

/// recipeLaw.js `firstMakesOf`: a track's first-makes in the tables' order (the recipes, the works with an act that
/// pay, DFU's potions that pay), read once.
pub fn first_makes_of(track: &str) -> &'static [String] {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static ALL: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        use dfo_trades::professions::law::track_of;
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        let mut put = |t: &str, k: String| {
            let l = m.entry(track_of(t).to_string()).or_default();
            if !l.contains(&k) {
                l.push(k);
            }
        };
        for r in dfo_rulesd::net::recipe_law::recipes() {
            put(str_of(r, "profession"), first_craft_key(r));
        }
        let counter = dfo_trades::professions::materials::counter_only();
        for w in dfo_trades::professions::works::works().all() {
            let counter_made = !w.inputs.is_empty() && w.inputs.iter().all(|i| counter.contains(&i.key.as_str()));
            if w.act.is_some() && !counter_made {
                put(w.xp.unwrap_or("smithing"), w.id.clone());
            }
        }
        for p in dfo_magic::alchemy::potions() {
            if dfo_magic::alchemy::brew_first_pays(p) {
                put("alchemy", p.id.clone());
            }
        }
        m
    });
    all.get(dfo_trades::professions::law::track_of(track)).map_or(&[], Vec::as_slice)
}

/// recipeLaw.js `firstMakesSpent`: how many of a track's first-makes the made list has spent.
pub fn first_makes_spent(made: &[Vec<String>; 3], track: &str) -> usize {
    let mine = first_makes_of(track);
    let mut out: Vec<String> = Vec::new();
    for id in &made[0] {
        if let Some(r) = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(id))) {
            out.push(first_craft_key(r));
        }
    }
    out.extend(made[1].iter().chain(&made[2]).cloned());
    out.sort();
    out.dedup();
    out.iter().filter(|k| mine.contains(k)).count()
}

fn str_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

impl Hall {
    fn rank_of(&self, id: &str) -> f64 {
        self.tracks.get(id).and_then(|t| t.get("rank")).and_then(Value::as_f64).unwrap_or(0.0)
    }
    fn own(&self, key: &str) -> i64 {
        self.stores.get(key).and_then(|v| v.get("own")).and_then(Value::as_f64).unwrap_or(0.0) as i64
    }
    /// recipeOpen over the track's rank and its rank-100 choice.
    fn open(&self, r: &Value) -> bool {
        let prof = str_of(r, "profession");
        let rank = self.rank_of(prof);
        let s100 = dfo_trades::professions::law::specs_at(self.tracks.get(prof).unwrap_or(&Value::Null)).1;
        let later = r.get("later").is_some_and(|l| !l.is_null());
        let spec = r.get("spec").and_then(Value::as_str);
        !later
            && rank >= r.get("rank").and_then(Value::as_f64).unwrap_or(0.0)
            && spec.is_none_or(|s| s100.as_str() == Some(s))
    }
    /// Each input as the Stores hold it: its line, and whether it is short.
    fn inputs(&self, r: &Value) -> Vec<(String, bool)> {
        let list = r.get("inputs").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        list.iter()
            .map(|i| {
                let (key, n) = (str_of(i, "key"), i.get("n").and_then(Value::as_i64).unwrap_or(1));
                let have = self.own(key);
                (dfo_ui_systems::professions::hall::input_line(key, have, n), have < n)
            })
            .collect()
    }
}

/// A unix second as its day (YYYY-MM-DD, UTC), as the cards name a date.
fn day_of(s: f64) -> String {
    let days = (s / 86_400.0).floor() as i64;
    // civil from days (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

impl dfo_ui_systems::professions::ProfState for Hall {
    fn professions(&self) -> Vec<dfo_ui_systems::professions::ProfRow> {
        dfo_trades::professions::law::PROFESSIONS.iter().map(|p| self.row(p.id, p.kind == "gathering")).collect()
    }
    fn pane(&self, id: &str) -> dfo_ui_systems::professions::ProfPane {
        let row = self.row(id, dfo_trades::professions::law::is_gathering(id));
        let specs = self.specs(id, row.rank as f64);
        dfo_ui_systems::professions::ProfPane {
            crafting: !row.gathering,
            row,
            limit_rule: self.limit_rule(),
            firsts: self.firsts(id),
            specs,
            ..Default::default()
        }
    }
    fn crafts(&self) -> Vec<dfo_ui_systems::professions::ProfRow> {
        self.professions().into_iter().filter(|p| !p.gathering).collect()
    }
    fn limit_rule(&self) -> String {
        use dfo_trades::professions::law::{rank_of_xp, JOURNEYMAN_RANK, PROFESSIONS};
        let past: Vec<String> = PROFESSIONS
            .iter()
            .filter(|p| p.kind == "crafting")
            .filter(|p| {
                let xp = self.tracks.get(p.id).and_then(|t| t.get("xp")).and_then(Value::as_f64).unwrap_or(0.0);
                rank_of_xp(xp) > JOURNEYMAN_RANK
            })
            .map(|p| p.id.to_string())
            .collect();
        dfo_scenerules::ui::top::craft_xp_words::limit_rule_line(&past)
    }
    fn station_here(&self) -> bool {
        STATIONS.iter().any(|(id, _, p)| self.works_here(p) || self.works_at(id))
    }
    fn stations(&self) -> Vec<dfo_ui_systems::professions::StationView> {
        use dfo_rulesd::net::recipe_law::recipes;
        use dfo_ui_systems::professions::{RecipeRow, StationView};
        STATIONS
            .iter()
            .map(|(id, head, prof)| {
                let rows: Vec<&Value> =
                    recipes().iter().filter(|r| !prof.is_empty() && str_of(r, "profession") == *prof).collect();
                let mut families: Vec<(String, String)> = Vec::new();
                for r in &rows {
                    let f = str_of(r, "family");
                    if !families.iter().any(|(k, _)| k == f) {
                        let mut w = f.to_string();
                        if let Some(c) = w.get_mut(0..1) {
                            c.make_ascii_uppercase();
                        }
                        families.push((f.to_string(), w));
                    }
                }
                let recipes = rows
                    .iter()
                    .map(|r| RecipeRow {
                        id: str_of(r, "id").into(),
                        name: str_of(r, "name").into(),
                        family: str_of(r, "family").into(),
                        rank: r.get("rank").and_then(Value::as_i64).unwrap_or(0),
                        open: self.open(r),
                        can: self.open(r) && self.inputs(r).iter().all(|(_, short)| !short),
                        raw: false,
                        later: r.get("later").and_then(Value::as_str).map(str::to_string),
                        first: None,
                    })
                    .collect();
                let here = self.works_here(prof) || self.works_at(id);
                let notes =
                    if here { Vec::new() } else { vec![format!("Go to a {} to work here.", head.to_lowercase())] };
                StationView {
                    id: (*id).into(),
                    here,
                    head: format!("The {head}"),
                    notes,
                    works: self.works(id, here),
                    act: self.act.as_ref().filter(|(s, _)| s == id).map(|(_, a)| a.clone()),
                    families,
                    recipes,
                    ..Default::default()
                }
            })
            .collect()
    }
    fn recipe(&self, _station: &str, recipe: &str) -> Option<dfo_ui_systems::professions::RecipeDetail> {
        let r = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(recipe)))?;
        let inputs = self.inputs(r);
        let ready = self.works_here(str_of(r, "profession")) && self.open(r) && inputs.iter().all(|(_, short)| !short);
        Some(dfo_ui_systems::professions::RecipeDetail {
            name: str_of(r, "name").into(),
            rank: r.get("rank").and_then(Value::as_i64).unwrap_or(0),
            inputs,
            ready,
            most: i64::from(ready),
            ..Default::default()
        })
    }
    fn stores(&self) -> Vec<dfo_ui_systems::professions::hall::StoreEntry> {
        use dfo_trades::professions::materials::material;
        let int = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0) as i64;
        self.stores
            .iter()
            .map(|(k, v)| {
                let m = material(k);
                dfo_ui_systems::professions::hall::StoreEntry {
                    material: k.clone(),
                    // shortcut: the material's label needs the item rules (items.rs material_label); the key stands
                    // in until the window's rows carry the label.
                    name: k.clone(),
                    family: m.as_ref().map(|m| m.family.to_string()),
                    tier: m.as_ref().map_or(0, |m| m.tier as i64),
                    value: m.as_ref().map_or(0, |m| m.value as i64),
                    own: int(v, "own"),
                    bought: int(v, "bought"),
                    ..Default::default()
                }
            })
            .collect()
    }
    fn families(&self) -> Vec<(String, String)> {
        let f = dfo_trades::professions::materials::MATERIAL_FAMILIES;
        f.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect()
    }
    fn withdrawable(&self, _material: &str) -> bool {
        false
    }
    fn stores_empty(&self) -> String {
        "Your Stores are empty. What you gather online goes here. Press the use key at an herb patch, a tree, an ore vein, a boulder or a creature you killed, or in water with a net. You can also use the matching tool from your hotbar or a quick slot. Tools used from your pack gather nothing.".into()
    }
    fn gentle(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::prof_ground::ProfGround;

    #[test]
    fn a_harvest_answered_is_taken_in_the_book() {
        let req = json!({ "node": "herb:1:2:3:0", "kind": "herb", "climate": 1, "region": 2, "act": {}, "at": 5,
            "material": "x", "jungle": false });
        let body = harvest_body(&req, "c1", "r1");
        assert_eq!(body["character"], "c1");
        assert!(body.get("material").is_none() && body.get("jungle").is_none());
        let mut book = ProfBook::new(0.0);
        let reply = json!({ "ok": true, "data": { "qty": 1, "track": { "profession": "herbalism", "rank": 3 } } });
        let r = heard_harvest(&mut book, (None, Some("c1".into())), &req, "r1", &reply, 1000.0);
        assert_eq!(r["ok"], true);
        assert!(book.taken("herb:1:2:3:0", "herb"));
        // a refusal leaves the node standing
        let mut book = ProfBook::new(0.0);
        let r =
            heard_harvest(&mut book, (None, Some("c1".into())), &req, "r2", &json!({ "ok": false, "error": "x" }), 0.0);
        assert_eq!(r["ok"], false);
        assert!(!book.taken("herb:1:2:3:0", "herb"));
    }

    #[test]
    fn a_rejoin_reads_the_book_again_and_the_harvest_stands_taken() {
        let state = json!({ "ok": true, "data": { "character": "c1", "tracks": [], "taken": ["herb:1:2:3:0|herbs"] } });
        let mut g = ProfGround::default();
        g.character = Some("c1".into());
        let [a] = g.take_asks(1000.0).try_into().unwrap();
        g.heard(a.id, &state, 1000.0);
        assert!(g.book.taken("herb:1:2:3:0", "herbs"));
        assert!(g.take_asks(2000.0).is_empty(), "a fresh read is not asked again");
        rejoined(&mut g, Some("c1".into()));
        assert!(!g.book.taken("herb:1:2:3:0", "herbs"), "the book is the service's word, not this device's");
        let [a] = g.take_asks(3000.0).try_into().unwrap();
        assert!(a.ask.path.contains("prof"), "{}", a.ask.path);
        g.heard(a.id, &state, 3000.0);
        assert!(g.book.taken("herb:1:2:3:0", "herbs"), "the harvest the service kept stands taken again");
    }

    #[test]
    fn the_hall_shows_the_tracks_and_stores_the_service_answered() {
        use dfo_ui_systems::professions::ProfState;
        let mut book = ProfBook::new(0.0);
        book.state.tracks.insert("mining".into(), json!({ "profession": "mining", "xp": 1000, "rank": 10 }));
        book.state.stores.insert("ore:iron".into(), json!({ "material": "ore:iron", "own": 4, "bought": 1 }));
        let h = Hall::of(&book);
        let rows = h.professions();
        assert_eq!(rows.len(), 10);
        let m = &rows[0];
        assert_eq!((m.id.as_str(), m.rank, m.rank_name.as_str()), ("mining", 10, "Novice"));
        assert_eq!(m.xp_line, "1,000 / 1,210 XP · 210 XP to rank 11");
        assert_eq!(rows[1].xp_line, "0 / 10 XP · 10 XP to rank 1");
        let s = h.stores();
        assert_eq!((s[0].own, s[0].bought), (4, 1));
        assert!(h.limit_rule().starts_with("Only 2 crafts"));
    }

    #[test]
    fn each_station_lists_its_recipes_and_what_the_stores_hold_for_them() {
        use dfo_ui_systems::professions::ProfState;
        let mut book = ProfBook::new(0.0);
        book.state.stores.insert("ingot:iron".into(), json!({ "own": 3 }));
        book.state.stores.insert("metal:tin".into(), json!({ "own": 1 }));
        let h = Hall::of(&book);
        let st = h.stations();
        let anvil = st.iter().find(|s| s.id == "anvil").expect("the anvil");
        let dagger = anvil.recipes.iter().find(|r| r.id == "dagger:iron").expect("an iron dagger");
        assert!(dagger.open && dagger.can, "{dagger:?}");
        assert!(anvil.families.iter().any(|(k, w)| k == "weapons" && w == "Weapons"));
        let d = h.recipe("anvil", "dagger:iron").expect("its detail");
        assert_eq!(d.inputs.len(), 2);
        assert!(d.inputs.iter().all(|(_, short)| !short));
        assert!(st.iter().find(|s| s.id == "forge").is_some_and(|s| s.recipes.is_empty()));
    }

    #[test]
    fn the_pane_shows_each_ranks_specialisation_cards_and_the_one_chosen() {
        use dfo_ui_systems::professions::ProfState;
        let mut book = ProfBook::new(0.0);
        book.state
            .tracks
            .insert("mining".into(), json!({ "profession": "mining", "xp": 100000, "rank": 60, "spec50": "x" }));
        let p = Hall::of(&book).pane("mining");
        assert_eq!(p.specs.len(), 2);
        assert_eq!((p.specs[0].rank, p.specs[0].locked, p.specs[0].chosen.as_deref()), (50, false, Some("x")));
        assert!(p.specs[1].locked && !p.specs[0].cards.is_empty());
        assert_eq!(day_of(86_400.0 * 365.0), "1971-01-01");
    }
}

#[cfg(test)]
mod first_tests {
    use super::*;

    #[test]
    fn a_track_counts_its_first_makes_and_the_ones_spent() {
        let all = first_makes_of("smithing");
        assert!(!all.is_empty());
        assert!(first_makes_of("enchanting").is_empty());
        let r = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!("dagger:iron"))).expect("the dagger");
        assert!(all.contains(&first_craft_key(r)));
        let made = [vec!["dagger:iron".to_string()], Vec::new(), Vec::new()];
        assert_eq!(first_makes_spent(&made, "smithing"), 1);
        let mut book = ProfBook::new(0.0);
        book.state.made = Some(made);
        let st = Hall::of(&book).firsts("smithing").expect("the standing");
        assert_eq!((st.all, st.spent, st.share), (all.len() as i64, 1, 500));
        assert_eq!(Hall::of(&ProfBook::new(0.0)).firsts("smithing"), None);
    }

    #[test]
    fn the_masons_bench_lists_its_chisel_works_by_their_verbs() {
        let rows = Hall::of(&ProfBook::new(0.0)).works("mason", true);
        assert!(rows.iter().any(|w| w.id == "cut:stone" && w.verb == "Cut"), "{rows:?}");
        assert!(rows.iter().all(|w| !w.enabled), "nothing held, nothing made");
    }
}
