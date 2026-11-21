//! A craft pressed in the Professions window, online (src/scenes/professionsHost.js `craft` over src/net/profBook.js
//! `craft`): the station the player stands at (worldModes.js forgeHere, workbenchHere, loomHere, masonHere,
//! jewellerHere), the book's craft run with its door calling the account service (its chain's works first, the
//! shortfall put in, then the craft), the pieces minted into the pack on the answer and the fee paid, and the line the
//! JS says: the chain refined or where it stopped, what was made, and its experience.
//!
//! The book's door is synchronous, so a craft runs on its own thread, the book handed to it and back.
//! shortcut: while a craft runs the gathering ground reads a fresh book; the craft's book replaces it on the answer.
//! shortcut: a home's or a hall's station (its decor) and a caravan's are not read; a shop's alone stands here.

use std::thread::JoinHandle;

use dfo_intent::{Intent, Place};
use dfo_net::account_io::Account;
use dfo_net::intent::NetWorld;
use dfo_trades::professions::book::{BookLaws, CraftOpts, Need, ProfBook, ProfHost, RecipeView, StorageThrew};
use serde_json::{json, Value};

use super::driver::Driver;

/// DFU BuildingTypes the stations stand in.
const ARMORER: i64 = 2;
const CLOTHING_STORE: i64 = 6;
const FURNITURE_STORE: i64 = 7;
const GEM_STORE: i64 = 8;
const GENERAL_STORE: i64 = 9;
const PAWN_SHOP: i64 = 12;
const WEAPON_SMITH: i64 = 13;
const ALCHEMIST: i64 = 0;
const GUILD_HALL: i64 = 11;
/// A guild hall whose faction is the Mages Guild's (worldModes.js `alchemyHere`, `enchantHere`), told apart from the
/// other guilds' halls; no DFU building type is negative.
pub const MAGES_HALL: i64 = -GUILD_HALL;

/// world.js craftStation: a craft's station by its recipe's profession - its building, article, keeper, noun, the
/// kept word, and the track its experience is said under.
pub struct Station {
    pub a: &'static str,
    pub who: &'static str,
    pub noun: &'static str,
    pub kept: &'static str,
    pub xp: &'static str,
    pub fee: f64,
    builds: &'static [i64],
}

pub fn station_of(profession: &str) -> Station {
    use dfo_trades::professions::law as l;
    let kept = |w: &'static str| w;
    match profession {
        "carpentry" => Station { a: "a workbench", who: "furnisher", noun: "workbench", kept: kept("The workbench creaked, but the realm has not answered yet. Your work is kept and will be made when it does."), xp: "Building", fee: l::WORKBENCH_FEE, builds: &[FURNITURE_STORE] },
        "outfitting" => Station { a: "a loom", who: "tailor", noun: "loom", kept: kept("The loom clacked, but the realm has not answered yet. Your work is kept and will be made when it does."), xp: "Outfitting", fee: l::LOOM_FEE, builds: &[CLOTHING_STORE] },
        "masonry" => Station { a: "a mason's bench", who: "mason", noun: "mason's bench", kept: kept("The chisel rang, but the realm has not answered yet. Your work is kept and will be made when it does."), xp: "Masonry", fee: l::MASON_FEE, builds: &[GENERAL_STORE] },
        "jewelcrafting" => Station { a: "a jeweller's bench", who: "jeweller", noun: "jeweller's bench", kept: kept("The bench's wheel turned, but the realm has not answered yet. Your work is kept and will be made when it does."), xp: "Jewelcrafting", fee: l::JEWEL_FEE, builds: &[PAWN_SHOP, GEM_STORE] },
        "cooking" => Station { a: "a fire", who: "cook", noun: "fire", kept: kept("The pan hissed, but the realm has not answered yet. Your work is kept and will be made when it does."), xp: "Cooking", fee: 0.0, builds: &[] },
        "alchemy" => Station { a: "an alchemy station", who: "alchemist", noun: "station", kept: dfo_rulesd::systems::smith_items::CRAFT_KEPT_TEXT, xp: "Alchemy", fee: l::ALCHEMY_FEE, builds: &[ALCHEMIST, MAGES_HALL] },
        "enchanting" => Station { a: "an enchanting station", who: "enchanter", noun: "station", kept: dfo_rulesd::systems::smith_items::CRAFT_KEPT_TEXT, xp: "Enchanting", fee: l::ENCHANT_FEE, builds: &[MAGES_HALL] },
        _ => Station { a: "an anvil", who: "smith", noun: "anvil", kept: dfo_rulesd::systems::smith_items::CRAFT_KEPT_TEXT, xp: "Smithing", fee: l::FORGE_FEE, builds: &[WEAPON_SMITH, ARMORER] },
    }
}

/// A work's station by its id in the Professions window (`WORK_RECIPES`' `station`): the forge is the smith's.
pub fn station_at(id: &str) -> Option<Station> {
    let prof = match id {
        "forge" | "anvil" => "smithing",
        "workbench" => "carpentry",
        "loom" => "outfitting",
        "mason" => "masonry",
        "jeweller" => "jewelcrafting",
        "alchemy" => "alchemy",
        "enchant" => "enchanting",
        _ => return None,
    };
    Some(station_of(prof))
}

/// The building type of the room the player stands in, off its RMB record.
pub fn building_here(place: Option<&Place>) -> Option<i64> {
    use std::sync::Mutex;
    static LAST: Mutex<Option<(String, u32, Option<i64>)>> = Mutex::new(None);
    let Some(Place::Interior { block, record }) = place else { return None };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((b, r, t)) = last.as_ref().filter(|(b, r, _)| b == block && r == record) {
        let _ = (b, r);
        return *t;
    }
    let a2 = dfo_assets::arena2_path()?;
    let t = crate::hosts::interior::people::room_people(&a2, block, *record).ok().map(|r| {
        if r.building_type == GUILD_HALL && is_mages_guild(&a2, r.building_faction) {
            MAGES_HALL
        } else {
            r.building_type
        }
    });
    *last = Some((block.clone(), *record, t));
    t
}

/// guilds.js `guildGroupOfFaction(dict, id) === GUILD_GROUPS.MagesGuild` over FACTION.TXT, read once.
fn is_mages_guild(a2: &std::path::Path, faction: i64) -> bool {
    use dfo_society::guilds::{FACTION_TYPE_GOD, GUILD_GROUP_MAGES_GUILD, GUILD_GROUP_NONE, MERCHANTS_FACTION_ID};
    use std::sync::OnceLock;
    static DICT: OnceLock<Option<dfo_assets::faction::FactionFile>> = OnceLock::new();
    let Some(dict) = DICT.get_or_init(|| crate::hosts::interior::people::factions(a2).ok()) else { return false };
    if faction == 0 || faction == MERCHANTS_FACTION_ID {
        return false;
    }
    let by_id = |id: i64| dict.factions.iter().find(|f| f.id == id);
    let Some(f) = by_id(faction) else { return false };
    let group = match f.children.as_ref().and_then(|c| c.first()).and_then(|c| by_id(*c)) {
        Some(child) if f.kind == FACTION_TYPE_GOD && f.ggroup == GUILD_GROUP_NONE => child.ggroup,
        _ => f.ggroup,
    };
    group == GUILD_GROUP_MAGES_GUILD
}

/// `st.here()`: the station stands here (its fee), or not.
// shortcut: a fire (cookFireHere: a campfire, a hearth, a brazier) is not found; a dish is refused as away.
pub fn here(st: &Station, building: Option<i64>) -> Option<f64> {
    building.filter(|b| st.builds.contains(b)).map(|_| st.fee)
}

/// The recipe law the book asks (recipeLaw.js, chainLaw.js).
pub struct Laws;

fn need_of(i: &Value) -> Need {
    Need {
        key: i.get("key").and_then(Value::as_str).unwrap_or("").into(),
        n: i.get("n").and_then(Value::as_f64).unwrap_or(1.0),
    }
}

impl BookLaws for Laws {
    fn recipe(&self, id: &str) -> Option<RecipeView> {
        use dfo_rulesd::net::recipe_law::{recipe_by_id, takes_quality};
        let r = recipe_by_id(Some(&json!(id)))?;
        let s = |k: &str| r.get(k).and_then(Value::as_str).map(str::to_string);
        let inputs: Vec<Need> =
            r.get("inputs").and_then(Value::as_array).map(|l| l.iter().map(need_of).collect()).unwrap_or_default();
        let counter = dfo_trades::professions::materials::counter_only();
        let gem = s("gem");
        Some(RecipeView {
            profession: s("profession"),
            rank: r.get("rank").and_then(Value::as_f64).unwrap_or(0.0),
            later: r.get("later").is_some_and(|l| !l.is_null() && l != &Value::Bool(false)),
            spec: s("spec"),
            takes_heartwood: takes_quality(r) && inputs.iter().any(|i| i.key.starts_with("plank:")),
            takes_cracked: s("kind").as_deref() == Some("jewel")
                && gem.as_deref().and_then(dfo_trades::professions::materials::gem_grade_of_key) == Some("plain"),
            counter_made: !inputs.is_empty() && inputs.iter().all(|i| counter.iter().any(|c| *c == i.key)),
            temperable: dfo_rulesd::net::temper_law::temperable_recipe(Some(r)),
            inputs,
            family: s("family"),
            kind: s("kind"),
            product: s("product"),
            gem,
        })
    }
    fn chain_plan(
        &self,
        inputs: &[Need],
        workable: &dyn Fn(&str) -> f64,
        track: &dyn Fn(&str) -> Value,
        room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>> {
        let ins: Vec<Value> = inputs.iter().map(|i| json!({ "key": i.key, "n": i.n })).collect();
        let tr = |p: &str| Some(track(p)).filter(|v| !v.is_null());
        let plan = dfo_rulesc::net::chain_law::chain_plan(&ins, workable, &tr, room);
        plan.ok.then(|| plan.works.into_iter().map(|w| (w.id, w.count)).collect())
    }
}

/// The book's host on the craft's thread: its door calls the service and waits for the answer.
struct Live {
    account: Account,
    secret: Option<String>,
    rt: tokio::runtime::Handle,
    character: Option<String>,
    who: Option<String>,
    fee: f64,
    minted: Vec<Value>,
    /// The fee goes through the home (stationFeeHost.js `viaHome`), at this station (`workStation`).
    home: bool,
    station: String,
    /// The home's acts asked of the page's thread, each with where its answer goes.
    asks: std::sync::mpsc::Sender<HomeAsk>,
    /// Lines said on the thread (a refunded fee).
    said: Vec<String>,
}

/// A realm act a craft's thread asks of the home: its kind, its arguments, and where its answer goes.
type HomeAsk = (String, Value, std::sync::mpsc::Sender<Value>);

/// stationFeeHost.js `workId`: 16 hex digits.
fn work_id() -> String {
    super::driver::fresh(16).to_lowercase()
}

impl Live {
    /// realmActs.js `doAct` over the page's home, waited for.
    fn home_act(&self, k: &str, a: Value) -> Value {
        let (tx, rx) = std::sync::mpsc::channel();
        if self.asks.send((k.to_string(), a, tx)).is_err() {
            return json!({ "ok": false, "error": "offline" });
        }
        rx.recv_timeout(std::time::Duration::from_secs(30))
            .unwrap_or_else(|_| json!({ "ok": false, "error": "timeout" }))
    }
}

/// The home's answer to a station fee as the book's payer gives it: the voucher, or the refusal's words.
fn voucher_of(r: &Value) -> Value {
    match r.get("v").and_then(Value::as_str) {
        Some(v) if r.get("ok") == Some(&Value::Bool(true)) => json!({ "ok": true, "st": { "v": v } }),
        _ => {
            let text = r.get("text").and_then(Value::as_str).filter(|t| !t.is_empty());
            json!({ "ok": false, "text": text.unwrap_or(crate::hosts::windows::station_fee::StationFees::REFUSED) })
        }
    }
}

/// stationLaw.js `workStation('craft', ...)`: a craft's station by its profession.
pub fn craft_station(profession: &str) -> &'static str {
    match profession {
        "smithing" => "forge",
        "carpentry" => "workbench",
        "outfitting" => "loom",
        "masonry" => "mason",
        "jewelcrafting" => "jewel",
        _ => "",
    }
}

fn wall_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

impl ProfHost for Live {
    fn now(&self) -> f64 {
        wall_ms()
    }
    fn character(&self) -> Option<String> {
        self.character.clone()
    }
    fn account(&self) -> Option<String> {
        self.who.clone()
    }
    fn rid(&mut self) -> String {
        super::driver::fresh(16)
    }
    fn sleep(&mut self, ms: f64) {
        std::thread::sleep(std::time::Duration::from_millis(ms.clamp(0.0, 10_000.0) as u64));
    }
    fn random(&mut self) -> f64 {
        super::prof::dice()
    }
    // shortcut: no kept act is written on this device; a craft the service never answered is not asked again
    fn storage_get(&self, _key: &str) -> Result<Option<String>, StorageThrew> {
        Ok(None)
    }
    fn storage_set(&mut self, _key: &str, _text: &str) -> Result<(), StorageThrew> {
        Ok(())
    }
    fn door(&mut self, method: &str, args: Vec<Value>) -> Option<Value> {
        let ask = dfo_net::account_routes::ask_by_name(&format!("accountProf.{method}"), &args)?.ok()?;
        let (account, secret) = (self.account.clone(), self.secret.clone());
        Some(
            self.rt.block_on(async move { account.call(secret.as_deref(), &ask.path, ask.body.as_ref(), false).await }),
        )
    }
    fn refusal_text(&self, error: Option<&str>) -> String {
        dfo_net::account::account_refusal_text(error.unwrap_or_default()).to_string()
    }
    fn laws(&self) -> &dyn BookLaws {
        &Laws
    }
    /// stationFeeHost.js `press(f, fee).pay`: through the home a voucher for the station's fee, else nothing to pay.
    fn pay(&mut self, tag: &str) -> Value {
        let f = match tag.strip_prefix("at:") {
            Some(w) => dfo_trades::professions::works::smelt_recipe(w).map_or("forge", |r| r.station).to_string(),
            None => self.station.clone(),
        };
        if !self.home || !dfo_netrest::laws::station::station_ok(Some(&f)) {
            return json!({ "ok": true, "st": null });
        }
        // shortcut: a free station in the player's own room (`freeRoom`) is not found; a shop's station has a fee.
        voucher_of(&self.home_act("stationFee", json!({ "w": work_id(), "f": f })))
    }
    fn has_pay_at(&self, _work: &str) -> bool {
        true
    }
    /// stationFeeHost.js `refund`: the voucher's fee asked back on the service's signed refusal.
    fn station_refund(&mut self, v: &str, rs: &str) {
        let w = v.split('.').next().unwrap_or("");
        let r = self.home_act("stationRefund", json!({ "w": w, "sig": rs }));
        if r.get("ok") == Some(&Value::Bool(true)) {
            self.said.push(crate::hosts::windows::station_fee::StationFees::REFUNDED.into());
        }
    }
    fn mint_craft(&mut self, data: &Value, kept: &Value) {
        let mut d = data.clone();
        d["_fee"] = kept.get("fee").cloned().unwrap_or(json!(self.fee));
        self.minted.push(d);
    }
}

type Done = (ProfBook, Value, Vec<Value>, Vec<String>);

/// What a press set going: a recipe's craft, a station's work, or a brew.
enum Job {
    Craft(String),
    Work(String, &'static str),
    Brew,
    /// The piece's provenance and its name.
    Disenchant(String, String, Option<Reserved>),
}

/// A realm character's piece out of the pack while its disenchant is asked (realmGoldAct's `reserve`): the piece and
/// where it stood.
pub struct Reserved(Value, usize);

/// realmSaves.js `REALM_ACT_TRIES`, `REALM_ACT_RETRY_MS`, `REALM_ACT_TRANSIENT`.
const REALM_ACT_TRIES: usize = 4;
const REALM_ACT_RETRY_MS: u64 = 1_000;
const REALM_ACT_TRANSIENT: [&str; 3] = ["offline", "server", "rate"];

/// realmSaves.js `realmGoldAct`'s transaction: the act asked where the record stands, again on a transient word, a
/// record one on after a lost answer taken as this act landed.
fn realm_act(at: &(String, String, f64), mut call: impl FnMut(&Value) -> Value) -> Value {
    let unanswered = json!({ "ok": false, "error": "offline", "unknown": true });
    let place = json!({ "id": at.0, "lease": at.1, "seq": at.2 });
    for i in 0..REALM_ACT_TRIES {
        let mut r = call(&place);
        if r.get("ok") == Some(&Value::Bool(true)) {
            let seq = r.pointer("/data/realm/seq").and_then(Value::as_f64).unwrap_or(at.2);
            r["seq"] = json!(seq);
            return r;
        }
        let error = r.get("error").and_then(Value::as_str).unwrap_or("");
        if error == "seq" {
            let one_on = r.get("seq").and_then(Value::as_f64) == Some(at.2 + 1.0);
            return if i > 0 && one_on { json!({ "ok": true, "landed": true, "seq": at.2 + 1.0 }) } else { unanswered };
        }
        if !REALM_ACT_TRANSIENT.contains(&error) {
            return r;
        }
        std::thread::sleep(std::time::Duration::from_millis(REALM_ACT_RETRY_MS * (i as u64 + 1)));
    }
    unanswered
}

type Rng = Box<dyn FnMut() -> f64 + Send>;

/// The mason's chisel on a work (profPages.js `_mason.act`): the station, the work and its count, and the act's
/// clock.
pub struct Chisel {
    station: String,
    work: String,
    n: f64,
    act: dfo_sysa::chisel_act::ChiselAct<Rng>,
    last: std::time::Instant,
}

/// A craft under way, what it was and the fee it was pressed with; and a chisel in the hand.
#[derive(Default)]
pub struct Crafts {
    /// The thread, its job, the fee, and whether the home took the fee.
    running: Option<(JoinHandle<Done>, Job, f64, bool)>,
    /// The home's acts the thread asks, sent on by the page each frame.
    asks: Option<std::sync::mpsc::Receiver<HomeAsk>>,
    chisel: Option<Chisel>,
    /// The relay's clock this frame, for a realm act's checkpoints.
    now: f64,
}

fn arg<'a>(args: &'a [String], k: &str) -> Option<&'a str> {
    let pre = format!("{k}=");
    args.iter().find_map(|a| a.strip_prefix(&pre))
}

impl Crafts {
    /// The frame's intents: a Craft press taken here (the rest handed on), and a craft's answer when it is in.
    pub fn take(&mut self, d: &mut Driver, w: &mut NetWorld, intents: &[Intent], now: f64) -> Vec<Intent> {
        self.now = now;
        if let Some(rx) = &self.asks {
            while let Ok((k, a, reply)) = rx.try_recv() {
                d.home_act_for(&k, a, reply);
            }
        }
        self.answered(d, w);
        let mut rest = Vec::new();
        for i in intents {
            match i {
                Intent::Ui(a) if a.screen == "professions" && matches!(a.verb.as_str(), "Craft" | "Quick") => {
                    let recipe = arg(&a.args, "recipe").unwrap_or_default().to_string();
                    if let Some(line) = self.press(d, w, &recipe) {
                        d.said.push(line);
                    }
                }
                Intent::Ui(a) if a.screen == "professions" && a.verb == "ActAim" => {
                    let line = arg(&a.args, "line").and_then(|n| n.parse::<f64>().ok()).unwrap_or(-1.0);
                    self.strike(d, w, line);
                }
                Intent::Ui(a) if a.screen == "professions" && a.verb == "SetDown" && self.chisel.is_some() => {
                    // the act set down: nothing spent
                    self.chisel = None;
                }
                Intent::Ui(a) if a.screen == "professions" && a.verb == "Work" => {
                    let station = arg(&a.args, "station").unwrap_or_default().to_string();
                    let work = arg(&a.args, "work").unwrap_or_default().to_string();
                    let n = arg(&a.args, "n").and_then(|n| n.parse::<f64>().ok()).unwrap_or(1.0).max(1.0);
                    if let Some(line) = self.work(d, w, &station, &work, n) {
                        d.said.push(line);
                    }
                }
                _ => rest.push(i.clone()),
            }
        }
        rest
    }

    /// `craft(recipe)`: refused in the station's words, or run on its thread.
    /// The chisel's panel for the station's page while it is in the hand (paintChisel: the marked line lit, the line
    /// the chisel is set on).
    pub fn chisel_panel(&mut self) -> Option<(String, dfo_ui_systems::professions::ActPanel)> {
        use dfo_sysa::chisel_act::LINES;
        let c = self.chisel.as_mut()?;
        let now = std::time::Instant::now();
        c.act.tick(now.duration_since(c.last).as_secs_f64().min(0.1));
        c.last = now;
        let a = &c.act;
        let n = LINES as f64;
        let need = a.need as usize;
        let strikes = (0..need).map(|i| a.strikes.get(i).copied()).collect();
        let bar = dfo_ui_systems::professions::ActBar {
            band: [a.mark.max(0) as f64 / n, 1.0 / n],
            mark: (a.at as f64 + 0.5) / n,
            in_band: a.on_mark(),
            strikes,
        };
        let aims = (0..LINES).map(|i| if i == a.at { format!("[{}]", i + 1) } else { (i + 1).to_string() }).collect();
        Some((
            c.station.clone(),
            dfo_ui_systems::professions::ActPanel {
                how: "Strike the marked line: press its number to set the chisel there and strike.".into(),
                bar: Some(bar),
                press: None,
                slips: None,
                set_down: "Set the chisel down".into(),
                aims,
            },
        ))
    }

    /// chiselKey's digit: the chisel set on `line` and struck; on the last strike the work is asked, clean or not.
    fn strike(&mut self, d: &mut Driver, w: &mut NetWorld, line: f64) {
        let Some(c) = self.chisel.as_mut() else { return };
        let now = std::time::Instant::now();
        c.act.tick(now.duration_since(c.last).as_secs_f64().min(0.1));
        c.last = now;
        c.act.aim(line);
        // shortcut: the press lands on the frame that hears it (pressLead 0); the page's own key time is not carried.
        if c.act.strike(0.0).is_none() || !c.act.done {
            return;
        }
        let Some(c) = self.chisel.take() else { return };
        let clean = c.act.report().clean;
        if let Some(line) = self.run_work(d, w, &c.station, &c.work, c.n, clean) {
            d.said.push(line);
        }
    }

    fn press(&mut self, d: &mut Driver, w: &mut NetWorld, recipe: &str) -> Option<String> {
        let rec = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(recipe)))?;
        let st = station_of(rec.get("profession").and_then(Value::as_str).unwrap_or(""));
        let Some(fee) = here(&st, building_here(dfo_intent::WorldSource::view(&*w).place.as_ref())) else {
            return Some(super::super::hosts::gather::professions::not_at_text(st.a));
        };
        let gold = d.entity.as_ref().and_then(|e| e["goldPieces"].as_f64()).unwrap_or(0.0);
        if fee > 0.0 && gold < fee {
            return Some(super::super::hosts::gather::professions::fee_text(st.who, fee, st.noun));
        }
        if self.running.is_some() {
            return Some(dfo_net::account::account_refusal_text("prof-busy").into());
        }
        let name = d.entity.as_ref().and_then(|e| e["name"].as_str()).map_or(Value::Null, |n| json!(n));
        let prof = rec.get("profession").and_then(Value::as_str).unwrap_or("smithing");
        let mut opts = CraftOpts { name, ..CraftOpts::default() };
        let id = recipe.to_string();
        self.spawn(d, w, Job::Craft(recipe.to_string()), fee, craft_station(prof), move |book, h, home| {
            // through the home, the fee is the home's
            opts.fee = json!(if home { 0.0 } else { fee });
            opts.pay = home;
            book.craft(h, &id, &opts)
        });
        None
    }

    /// The book handed to a thread with its live host, and the job kept until its answer.
    /// Whether a press's fee goes through the home now (stationFeeHost.js `viaHome`).
    fn via_home(d: &Driver, w: &NetWorld) -> bool {
        d.through_home() && w.prof.book.state.stations
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(
        &mut self,
        d: &Driver,
        w: &mut NetWorld,
        job: Job,
        fee: f64,
        station: &str,
        run: impl FnOnce(&mut ProfBook, &mut dyn ProfHost, bool) -> Value + Send + 'static,
    ) {
        let (account, secret, rt) = d.craft_parts();
        let home = Self::via_home(d, w);
        let (tx, rx) = std::sync::mpsc::channel();
        self.asks = Some(rx);
        let mut h = Live {
            account,
            secret,
            rt,
            character: w.prof.character.clone(),
            who: w.prof.account.clone(),
            fee,
            minted: Vec::new(),
            home,
            station: station.to_string(),
            asks: tx,
            said: Vec::new(),
        };
        let mut book = std::mem::replace(&mut w.prof.book, ProfBook::new(0.0));
        let j = std::thread::spawn(move || {
            let r = run(&mut book, &mut h, home);
            (book, r, h.minted, h.said)
        });
        self.running = Some((j, job, fee, home));
    }

    /// professionsHost.js `smelt` and `brew`: a station's work pressed `n` times, or a potion brewed, refused in the
    /// station's words or run on its thread.
    fn work(&mut self, d: &mut Driver, w: &mut NetWorld, station: &str, work: &str, n: f64) -> Option<String> {
        let rec = dfo_trades::professions::works::smelt_recipe(work);
        if let Some(rec) = rec.filter(|r| r.act == Some("chisel")) {
            if let Some(no) = self.refusal(d, w, station) {
                return Some(no);
            }
            let save = d.entity.as_ref();
            let stat = |k: &str| save.and_then(|e| e["stats"][k].as_f64()).unwrap_or(50.0);
            // shortcut: the base attributes stand for liveStat's (an effect's fortify is not added).
            let band = dfo_trades::professions::law::act_band(((stat("strength") + stat("endurance")) / 2.0).trunc());
            let rank = w.prof.book.state.tracks.get("masonry").and_then(|t| t["rank"].as_f64()).unwrap_or(0.0);
            let mark = if rank >= dfo_trades::professions::law::PROF_RANK_MAX {
                dfo_sysa::chisel_act::MASTER_MARK_S
            } else {
                dfo_sysa::chisel_act::MARK_S
            };
            // shortcut: the Gentle acts pref is not read online; the chisel is always drawn.
            let rng: Rng = Box::new(super::prof::dice);
            self.chisel = Some(Chisel {
                station: station.into(),
                work: rec.id.clone(),
                n,
                act: dfo_sysa::chisel_act::ChiselAct::new(dfo_sysa::chisel_act::STRIKES, mark * band, false, rng),
                last: std::time::Instant::now(),
            });
            return None;
        }
        self.run_work(d, w, station, work, n, false)
    }

    /// The station's refusal of a press here: away, the purse short, or busy.
    fn refusal(&self, d: &Driver, w: &NetWorld, station: &str) -> Option<String> {
        use super::super::hosts::gather::professions::{fee_text, not_at_text};
        let Some(st) = station_at(station) else { return Some(String::new()) };
        let Some(fee) = here(&st, building_here(dfo_intent::WorldSource::view(w).place.as_ref())) else {
            return Some(not_at_text(st.a));
        };
        let gold = d.entity.as_ref().and_then(|e| e["goldPieces"].as_f64()).unwrap_or(0.0);
        if fee > 0.0 && gold < fee {
            return Some(fee_text(st.who, fee, st.noun));
        }
        self.running.is_some().then(|| dfo_net::account::account_refusal_text("prof-busy").into())
    }

    fn run_work(
        &mut self,
        d: &mut Driver,
        w: &mut NetWorld,
        station: &str,
        work: &str,
        n: f64,
        clean: bool,
    ) -> Option<String> {
        use super::super::hosts::gather::professions::{fee_text, not_at_text};
        let st = station_at(station)?;
        let Some(fee) = here(&st, building_here(dfo_intent::WorldSource::view(&*w).place.as_ref())) else {
            return Some(not_at_text(st.a));
        };
        let gold = d.entity.as_ref().and_then(|e| e["goldPieces"].as_f64()).unwrap_or(0.0);
        if fee > 0.0 && gold < fee {
            if station == "enchant" {
                return Some(format!(
                    "The enchanter asks {} gold to take a piece apart.",
                    dfo_travel::js::num_str(fee)
                ));
            }
            return Some(fee_text(st.who, fee, st.noun));
        }
        if self.running.is_some() {
            return Some(dfo_net::account::account_refusal_text("prof-busy").into());
        }
        if let Some(prov) = work.strip_prefix("dis:") {
            let items = d.entity.as_ref().and_then(|e| e["items"].as_array().cloned()).unwrap_or_default();
            let name = items
                .iter()
                .find(|x| x["provenance"].as_str() == Some(prov))
                .and_then(|v| Some(dfo_items::Item(v.as_object()?.clone())))
                .map_or("the piece".into(), |it| crate::itemart::rules().item_long_name(&it, Default::default()));
            let p = json!(prov);
            let Some(at) = w.acct.realm.clone() else {
                self.spawn(
                    d,
                    w,
                    Job::Disenchant(prov.to_string(), name, None),
                    fee,
                    "enchant",
                    move |book, h, home| book.disenchant(h, &p, &Value::Null, home),
                );
                return None;
            };
            // realmGoldAct: the save checkpointed, the piece out of the pack inside the hold as the service is asked
            // (the JS takes it on the first asking, which follows at once), back on a refusal.
            d.checkpoint(self.now);
            let reserved = d.entity_mut().and_then(|save| {
                let l = save["items"].as_array_mut()?;
                let i = l.iter().position(|x| x["provenance"].as_str() == Some(prov))?;
                Some(Reserved(l.remove(i), i))
            });
            if reserved.is_none() {
                return Some(crate::hosts::windows::station_fee::work_refusal_text(
                    &json!({ "error": "prof-piece-gone" }),
                ));
            }
            self.spawn(
                d,
                w,
                Job::Disenchant(prov.to_string(), name, reserved),
                fee,
                "enchant",
                move |book, h, home| {
                    let r = realm_act(&at, |place| book.disenchant(h, &p, place, home));
                    if r.get("landed") == Some(&Value::Bool(true)) {
                        // the act landed with its answer lost: the state read again, so the Essence and the XP show now
                        book.refresh(h, true);
                    }
                    r
                },
            );
            return None;
        }
        if let Some(potion) = work.strip_prefix("brew:") {
            let p = dfo_magic::alchemy::potion_by_id(potion)?;
            // profPages.js: the cauldron `brewKeys` fills over what the station may work (`workOf`).
            let book = &w.prof.book;
            let keys: Vec<Value> = dfo_magic::alchemy::brew_keys(Some(p), &|k| book.stores_workable(k))
                .into_iter()
                .map(|k| json!(k))
                .collect();
            let (id, keys) = (p.id.clone(), Value::Array(keys));
            self.spawn(d, w, Job::Brew, fee, "alchemy", move |book, h, home| {
                book.brew(h, &id, &keys, &json!(if home { 0.0 } else { fee }), &Value::Null, home)
            });
            return None;
        }
        let rec = dfo_trades::professions::works::smelt_recipe(work)?;
        let id = json!(rec.id);
        self.spawn(d, w, Job::Work(rec.id.clone(), st.who), fee, rec.station, move |book, h, home| {
            book.smelt(h, &id, n, clean, false, home.then_some("pay"))
        });
        None
    }

    /// The craft's answer: its book back, its pieces into the pack and the fee off the purse, and its line said.
    fn answered(&mut self, d: &mut Driver, w: &mut NetWorld) {
        if !self.running.as_ref().is_some_and(|(j, ..)| j.is_finished()) {
            return;
        }
        let Some((j, job, fee, home)) = self.running.take() else { return };
        let Ok((book, r, minted, said)) = j.join() else { return };
        w.prof.book = book;
        d.said.extend(said);
        // through the home the voucher paid the fee; the purse is not touched here
        let charge = if home { 0.0 } else { fee };
        let recipe = match job {
            Job::Craft(recipe) => recipe,
            Job::Work(id, who) => {
                let ok = r.get("ok") == Some(&Value::Bool(true));
                if ok && charge > 0.0 {
                    if let Some(save) = d.entity_mut() {
                        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
                        save["goldPieces"] = json!(gold - charge.min(gold));
                    }
                }
                d.said.push(work_line(&id, &r, fee, who));
                return;
            }
            Job::Disenchant(_, name, Some(Reserved(piece, at))) => {
                let ok = r.get("ok") == Some(&Value::Bool(true));
                let unknown = r.get("unknown") == Some(&Value::Bool(true));
                let gone = r.get("error").and_then(Value::as_str) == Some("prof-no-piece")
                    && r.get("why").and_then(Value::as_str) == Some("disenchanted");
                if let (true, Some(seq), Some(realm)) =
                    (ok, r.get("seq").and_then(Value::as_f64), w.acct.realm.as_mut())
                {
                    realm.2 = seq;
                }
                // a refusal gives the hold back; a piece the service took already stays out, its fee paid
                let out = ok || gone || unknown;
                if let Some(save) = d.entity_mut() {
                    if !out {
                        if let Some(l) = save["items"].as_array_mut() {
                            l.insert(at.min(l.len()), piece);
                        }
                    } else if charge > 0.0 && !unknown {
                        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
                        save["goldPieces"] = json!(gold - charge.min(gold));
                    }
                }
                if !unknown {
                    d.checkpoint(self.now);
                }
                let paid = if out && !unknown { fee } else { 0.0 };
                d.said.push(disenchant_line(&name, &r, paid, out && !unknown));
                return;
            }
            Job::Disenchant(prov, name, None) => {
                let ok = r.get("ok") == Some(&Value::Bool(true));
                let gone = r.get("error").and_then(Value::as_str) == Some("prof-no-piece")
                    && r.get("why").and_then(Value::as_str) == Some("disenchanted");
                let mut out = false;
                if let Some(save) = d.entity_mut().filter(|_| ok || gone) {
                    if let Some(l) = save["items"].as_array_mut() {
                        if let Some(at) = l.iter().position(|x| x["provenance"].as_str() == Some(prov.as_str())) {
                            l.remove(at);
                            out = true;
                        }
                    }
                    let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
                    if out && charge > 0.0 {
                        save["goldPieces"] = json!(gold - charge.min(gold));
                    }
                }
                d.said.push(disenchant_line(&name, &r, if out { fee } else { 0.0 }, out));
                return;
            }
            Job::Brew => {
                let mut pieces = Vec::new();
                if let Some(save) = d.entity_mut() {
                    for m in &minted {
                        let paid = m["_fee"].as_f64().unwrap_or(0.0);
                        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
                        save["goldPieces"] = json!(gold - paid.max(0.0).min(gold));
                        pieces.extend(crate::panels::trade_rules::names::brew_pieces(m));
                    }
                    if !save["items"].is_array() {
                        save["items"] = json!([]);
                    }
                    if let Some(l) = save["items"].as_array_mut() {
                        l.extend(pieces.iter().map(|it| Value::Object(it.0.clone())));
                    }
                }
                d.said.push(brew_line(&r, fee));
                return;
            }
        };
        let mut pieces = Vec::new();
        if let Some(save) = d.entity_mut() {
            for m in &minted {
                let paid = m["_fee"].as_f64().unwrap_or(0.0);
                if paid > 0.0 {
                    let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
                    save["goldPieces"] = json!(gold - paid.min(gold));
                }
                for it in crate::panels::trade_rules::names::mint_pieces(m) {
                    let to = if it.0.get("group").and_then(Value::as_str) == Some("Furniture") {
                        "furnishings"
                    } else {
                        "items"
                    };
                    if !save[to].is_array() {
                        save[to] = json!([]);
                    }
                    if let Some(l) = save[to].as_array_mut() {
                        l.push(serde_json::to_value(&it).unwrap_or(Value::Null));
                    }
                    pieces.push(it);
                }
            }
        }
        d.said.push(craft_line(&w.prof.book, &recipe, &r, &pieces, fee));
    }
}

/// professionsHost.js craft's answer in words: the chain refined (or where it stopped), what was made, its experience
/// and the fee paid; a refusal the service's word (a kept craft its station's).
pub fn craft_line(book: &ProfBook, recipe: &str, r: &Value, pieces: &[dfo_items::Item], fee: f64) -> String {
    use dfo_rulesc::net::chain_law::{chain_stop_text, refined_text};
    let rec = dfo_rulesd::net::recipe_law::recipe_by_id(Some(&json!(recipe)));
    let prof = rec.and_then(|x| x.get("profession")).and_then(Value::as_str).unwrap_or("smithing");
    let st = station_of(prof);
    let name = |k: &str| crate::hosts::gather::haul::label(k, 1.0, false);
    let tracks = book.state.tracks.clone();
    let track = move |p: &str| tracks.get(p).cloned();
    let ok = r.get("ok") == Some(&Value::Bool(true));
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    let mut chain = vec![refined_text(r.get("refined"), &name, &track)];
    if !ok {
        chain.push(chain_stop_text(s("stopped"), s("material"), &name));
    }
    let chain = chain.into_iter().filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
    let pre = |c: &str| if c.is_empty() { String::new() } else { format!(" {c}") };
    if !ok {
        if r.get("kept").is_some_and(|k| k != &Value::Null && k != &Value::Bool(false)) {
            return format!("{}{}", st.kept, pre(&chain));
        }
        let moved = r.get("moved").and_then(Value::as_f64).unwrap_or(0.0);
        let moved = if moved > 0.0 {
            format!(" {moved} of the materials went into your Stores first. Your next try uses them from there.")
        } else {
            String::new()
        };
        return format!("{}{moved}{}", crate::hosts::windows::station_fee::work_refusal_text(r), pre(&chain));
    }
    let data = r.get("data").cloned().unwrap_or(Value::Null);
    let rules = crate::itemart::rules();
    let made = if rec.and_then(|x| x.get("kind")).and_then(Value::as_str) == Some("siege") {
        let n = data.get("count").and_then(Value::as_f64).filter(|n| *n > 0.0).unwrap_or(1.0);
        dfo_rulesd::systems::smith_items::stored_text(
            rec.and_then(|x| x.get("name")).and_then(Value::as_str).unwrap_or(""),
            n,
        )
    } else {
        dfo_rulesd::systems::smith_items::crafted_text(pieces, &|it| rules.item_long_name(it, Default::default()))
    };
    let facts = rec.map(|x| dfo_scenerules::ui::top::craft_xp_words::RecipeFacts {
        tier: x.get("tier").and_then(Value::as_f64).unwrap_or(0.0),
        counter_made: Laws.recipe(recipe).is_some_and(|v| v.counter_made),
        first_xp: 0.0,
        first_pays: !Laws.recipe(recipe).is_some_and(|v| v.counter_made),
    });
    let limit = {
        let l = dfo_trades::professions::law::craft_limit_of(book.state.tracks.values(), prof);
        dfo_scenerules::ui::top::craft_xp_words::CraftLimit {
            room: l.room,
            by: l.by.iter().map(|x| x.to_string()).collect(),
            rank: l.rank,
        }
    };
    let xp = dfo_scenerules::ui::top::craft_xp_words::craft_xp_text(facts.as_ref(), &data, st.xp, Some(&limit));
    let paid = if fee > 0.0 && r.get("elsewhere") != Some(&Value::Bool(true)) {
        format!(", and paid the {} {} gold", st.who, dfo_travel::js::num_str(fee))
    } else {
        String::new()
    };
    let lead = if chain.is_empty() { String::new() } else { format!("{chain} ") };
    format!("{lead}{made} {xp}{paid}.")
}

/// professionsHost.js smelt's answer in words: the verb, what it made, its experience and the fee paid.
pub fn work_line(id: &str, r: &Value, fee: f64, who: &str) -> String {
    if r.get("ok") != Some(&Value::Bool(true)) {
        return crate::hosts::windows::station_fee::work_refusal_text(r);
    }
    let data = r.get("data").cloned().unwrap_or(Value::Null);
    let num = |k: &str| data.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let made = match num("own") + num("bought") + num("loose") {
        0.0 => num("count"),
        n => n,
    };
    let rec = dfo_trades::professions::works::smelt_recipe(id);
    let out = rec.map_or(id, |w| w.out.as_str());
    let verb = match id.split(':').next().unwrap_or("") {
        "saw" => "Sawed",
        "burn" => "Burnt",
        "cure" => "Cured",
        "weave" => "Wove",
        "cut" => "Cut",
        "mix" => "Mixed",
        _ if rec.is_some_and(|w| w.station == "alchemy") => "Transmuted into",
        _ => "Smelted",
    };
    let xp = num("xp");
    let how: Vec<&str> = [
        (data.get("clean") == Some(&Value::Bool(true))).then_some("a clean chisel"),
        (data.get("first") == Some(&Value::Bool(true))).then_some("your first"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let xp = if xp > 0.0 {
        let word = dfo_trades::professions::law::profession_name(rec.and_then(|w| w.xp).unwrap_or("smithing"));
        let how = if how.is_empty() { String::new() } else { format!(", {}", how.join(", ")) };
        format!(" (+{} {word} experience{how})", dfo_travel::js::num_str(xp))
    } else {
        String::new()
    };
    let paid =
        if fee > 0.0 { format!(", and paid the {who} {} gold", dfo_travel::js::num_str(fee)) } else { String::new() };
    let label = crate::hosts::gather::haul::label(out, made, false);
    format!("{verb} {} {label}{xp}{paid}.", dfo_travel::js::num_str(made))
}

/// professionsHost.js disenchant's answer in words: what the piece came apart into, its experience and the fee;
/// a piece the service took already says so, its fee paid with it.
pub fn disenchant_line(name: &str, r: &Value, fee: f64, out: bool) -> String {
    let n = |x: f64| dfo_travel::js::num_str(x);
    if r.get("ok") != Some(&Value::Bool(true)) {
        if out && r.get("why").and_then(Value::as_str) == Some("disenchanted") {
            let paid = if fee > 0.0 { format!("; you paid the enchanter {} gold", n(fee)) } else { String::new() };
            return format!(
                "{name} was already disenchanted. Its Essence is in your Stores, and it leaves your pack{paid}."
            );
        }
        return crate::hosts::windows::station_fee::work_refusal_text(r);
    }
    let data = r.get("data").cloned().unwrap_or(Value::Null);
    let got = match (data.get("essence").and_then(Value::as_f64), data.get("xp").and_then(Value::as_f64)) {
        (Some(e), xp) if e.fract() == 0.0 => {
            format!("{} Arcane Essence (+{} Enchanting experience)", n(e), n(xp.unwrap_or(0.0)))
        }
        _ => "Arcane Essence".into(),
    };
    let paid = if fee > 0.0 { format!(", and paid the enchanter {} gold", n(fee)) } else { String::new() };
    format!("{name} comes apart into {got}{paid}.")
}

/// professionsHost.js brew's answer in words: what was brewed, its Alchemy experience and the alchemist's fee.
pub fn brew_line(r: &Value, fee: f64) -> String {
    if r.get("ok") != Some(&Value::Bool(true)) {
        if r.get("kept").is_some_and(|k| k != &Value::Null && k != &Value::Bool(false)) {
            return dfo_rulesd::systems::smith_items::CRAFT_KEPT_TEXT.into();
        }
        if r.get("error").and_then(Value::as_str) == Some("prof-busy") {
            return "Your hands are busy with another craft.".into();
        }
        return crate::hosts::windows::station_fee::work_refusal_text(r);
    }
    let data = r.get("data").cloned().unwrap_or(Value::Null);
    let xp = dfo_travel::js::num_str(data.get("xp").and_then(Value::as_f64).unwrap_or(0.0));
    let paid = if fee > 0.0 && r.get("elsewhere") != Some(&Value::Bool(true)) {
        format!(", and paid the alchemist {} gold", dfo_travel::js::num_str(fee))
    } else {
        String::new()
    };
    format!("{} (+{xp} Alchemy experience){paid}.", dfo_sysa::alchemy_items::brewed_text(&data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_craft_is_worked_at_its_shop_and_says_what_it_made() {
        let st = station_of("smithing");
        assert_eq!(here(&st, Some(WEAPON_SMITH)), Some(dfo_trades::professions::law::FORGE_FEE));
        assert_eq!(here(&st, Some(CLOTHING_STORE)), None);
        assert_eq!(here(&station_of("outfitting"), Some(CLOTHING_STORE)), Some(dfo_trades::professions::law::LOOM_FEE));
        let v = Laws.recipe("dagger:iron").expect("the law reads the dagger");
        assert_eq!((v.profession.as_deref(), v.inputs.len()), (Some("smithing"), 2));
        let book = ProfBook::new(0.0);
        let r = json!({ "ok": true, "data": { "xp": 12, "pieces": [] } });
        assert_eq!(
            craft_line(&book, "dagger:iron", &r, &[], 50.0),
            "You made nothing. (+12 Smithing experience), and paid the smith 50 gold."
        );
        let no = json!({ "ok": false, "error": "materials-short", "moved": 2 });
        assert!(
            craft_line(&book, "dagger:iron", &no, &[], 0.0).contains("2 of the materials went into your Stores first")
        );
    }

    #[test]
    fn a_work_and_a_brew_say_what_they_made_and_the_fee() {
        let st = station_at("alchemy").expect("the alchemy station");
        assert_eq!(here(&st, Some(ALCHEMIST)), Some(dfo_trades::professions::law::ALCHEMY_FEE));
        assert_eq!(here(&st, Some(GUILD_HALL)), None, "a hall of another guild brews nothing");
        assert!(here(&st, Some(MAGES_HALL)).is_some());
        let id = dfo_trades::professions::works::works().smelt[0].id.clone();
        let r = json!({ "ok": true, "data": { "own": 2, "xp": 4 } });
        let line = work_line(&id, &r, 10.0, "smith");
        assert!(line.starts_with("Smelted 2 "), "{line}");
        assert!(line.ends_with("(+4 Smithing experience), and paid the smith 10 gold."), "{line}");
        let p = &dfo_magic::alchemy::potions()[0];
        let b = json!({ "ok": true, "data": { "potion": p.id, "count": 1, "xp": 7 } });
        assert!(brew_line(&b, 25.0).ends_with("(+7 Alchemy experience), and paid the alchemist 25 gold."));
    }

    #[test]
    fn a_disenchant_says_what_the_piece_came_apart_into() {
        assert_eq!(here(&station_at("enchant").expect("the station"), Some(MAGES_HALL)), Some(50.0));
        let r = json!({ "ok": true, "data": { "essence": 2, "xp": 10 } });
        assert_eq!(
            disenchant_line("Iron Dagger", &r, 50.0, true),
            "Iron Dagger comes apart into 2 Arcane Essence (+10 Enchanting experience), and paid the enchanter 50 gold."
        );
        let gone = json!({ "ok": false, "error": "prof-no-piece", "why": "disenchanted" });
        assert!(disenchant_line("Iron Dagger", &gone, 50.0, true).starts_with("Iron Dagger was already disenchanted."));
    }

    #[test]
    fn the_chisel_in_the_hand_shows_its_lines_and_strikes() {
        let rng: Rng = Box::new(|| 0.0);
        let mut c = Crafts::default();
        c.chisel = Some(Chisel {
            station: "mason".into(),
            work: "cut:stone".into(),
            n: 1.0,
            act: dfo_sysa::chisel_act::ChiselAct::new(4.0, 1.2, false, rng),
            last: std::time::Instant::now(),
        });
        let (st, p) = c.chisel_panel().expect("the panel");
        assert_eq!(st, "mason");
        assert_eq!(p.aims.len(), 5);
        assert_eq!(p.aims[2], "[3]", "the chisel starts on the middle line");
        assert_eq!(p.bar.expect("its bar").strikes, vec![None; 4]);
    }

    #[test]
    fn a_realm_act_is_asked_where_the_record_stands_and_a_lost_answer_one_on_is_landed() {
        let at = ("r1".to_string(), "l1".to_string(), 7.0);
        let r = realm_act(&at, |p| {
            assert_eq!(p["seq"], json!(7.0));
            json!({ "ok": true, "data": { "realm": { "seq": 8 } } })
        });
        assert_eq!(r["seq"], json!(8.0));
        let refused = realm_act(&at, |_| json!({ "ok": false, "error": "prof-no-piece" }));
        assert_eq!(refused["error"], "prof-no-piece");
        let first_seq = realm_act(&at, |_| json!({ "ok": false, "error": "seq", "seq": 8 }));
        assert_eq!(first_seq["unknown"], true, "on its first asking a move is not this act's");
    }

    #[test]
    fn a_fee_through_the_home_is_its_voucher_or_its_refusal() {
        assert_eq!(voucher_of(&json!({ "ok": true, "v": "abc.1" })), json!({ "ok": true, "st": { "v": "abc.1" } }));
        assert_eq!(voucher_of(&json!({ "ok": false, "text": "Too poor." }))["text"], "Too poor.");
        assert_eq!(
            voucher_of(&json!({ "ok": false, "error": "offline" }))["text"],
            crate::hosts::windows::station_fee::StationFees::REFUSED
        );
        assert_eq!(
            (craft_station("smithing"), craft_station("jewelcrafting"), craft_station("cooking")),
            ("forge", "jewel", "")
        );
    }
}
