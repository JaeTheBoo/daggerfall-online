//! pkg-panels-acct: the account-side windows' rows online, read from the character's record (the entity the account
//! service and the relay hand over). Each state reads the record as the JS window's deps read it; a window whose rows
//! the record does not carry stays closed online (its sample shows only offline).

use dfo_economy::bank::{ship_model_id, ship_price};
use dfo_net::intent::NetWorld;
use dfo_sysa::appearances as ap;
use dfo_ui::hud::Art;
use dfo_ui::inventory::ItemCell;
use dfo_ui_desk::bank::{price_row, PurchaseRow};
use dfo_ui_desk::itemmaker::{EnchantRow, ItemMakerState, MakerLabels, MakerTab, TAB_PAGES};
use dfo_ui_systems::collections::{
    AccountStage, CollectionsState, Gathered, GatheredRow, LookGroup, LookRow, WardrobeEntry, WardrobeKind,
};
use dfo_ui_systems::growth::{GrowthState, LevelFacts, Section, SpecModel, SECTIONS};
use dfo_ui_systems::wardrobe::{LookOffer, WardrobeCard, WardrobePiece, WardrobeState};
use serde_json::Value;

use super::netfeed::PaneRows;
use super::Feed;

/// The account-side windows' rows into `feed`, from the record in `rows`. No record: the fields are left as they were
/// (closed online).
pub fn fill_acct(feed: &mut Feed, world: &mut NetWorld, rows: &PaneRows) {
    let Some(e) = rows.entity else { return };
    feed.wardrobe = Some(Box::new(Wardrobe::of(e)));
    feed.bank = Some((true, ship_rows()));
    feed.item_maker = Some(Box::new(Maker::of(e, &world.acct.maker)));
    feed.stable = Some(Box::new(Stable(
        dfo_net::ui::inbound_acct::stable_owned(e),
        world.acct.hcc,
        e.clone(),
        world.acct.stable_said.clone(),
    )));
    feed.questlines = Some(Box::new(QlOffers::of(e, &world.acct.ql_pending)));
    let sworn = world.acct.sworn_stars.take();
    let pick = feed.sky_pick.borrow().clone();
    let book = revenant_book(e, rows.own_minutes, crate::store::config_dir().as_deref(), sworn, pick.as_deref());
    // revenantStarsWindow.js: the sworn revenant's sky (its Accept written to the book above, setSwornStars);
    // captainTreeWindow.js: the captain's, its Accept read over the ledger's tree (setTree).
    // shortcut: the captain's tree is kept by this client only (no realm checkpoint carries modData.Captain); upgrade
    // when the client puts its save.
    feed.rvn_skies = sky::RvnSky::all(&book.list).into_iter().map(|(id, s)| (id, Box::new(s) as _)).collect();
    if let Some(c) = sky::captain_of(e, world.acct.captain_tree.as_deref()) {
        feed.captain = Some(c);
    }
    // pkg-dungeon-windows: sigil.js renownOpens(REVENANT_MIN_RENOWN): online, held until the Renown is known and past it
    let renown = world.acct.firmament.as_ref().map(|f| f.renown);
    let book =
        RevenantBook { held: !renown.is_some_and(|r| r >= dfo_tail::revenant::record::REVENANT_MIN_RENOWN), ..book };
    feed.revenants = Some(Box::new(book));
    // pkg-dungeon-windows: the Arena window's board from the save (arenaGate.js board), on the team page its doors name
    let gm = rows.own_minutes.or_else(|| e.get("classicMinutes").and_then(Value::as_f64)).unwrap_or(0.0);
    let page = feed.arena.as_ref().map_or("team", |d| dfo_ui_panes::arena::PAGES[d.page]);
    // arenaOnline.js model(): the hall and the board wanted while the window stands open
    let wall = world.wall_ms();
    if world.acct.shown_panel() == Some(super::PanelId::Arena.name()) {
        world.arena.want(wall);
    }
    let online = Some(world.arena.model(false, wall, world.sky_clock().0 / 1000.0));
    // arenaOnline.js climb(): the account's, once its board is in, and whether a ladder bout is left
    let climb = world.arena.board.as_ref().map(|b| {
        use dfo_arena::arena::ladder::{arena_ladder_restore, next_ladder_bout};
        next_ladder_bout(&arena_ladder_restore(b.pointer("/me/ladder").unwrap_or(&Value::Null))).is_some()
    });
    let gate = super::arena_gate::GateIn { at_gate: feed.at_arena_gate, health_share: 0.0, climb };
    let mut door = super::arena::door_of(e, gm, world.sky_clock().0 / 1000.0, page, online, gate);
    door.answer = world.arena.answer().clone();
    feed.arena = Some(Box::new(door));
    let scry = scry_rows(world);
    let at = scry.as_ref().map(|(rows, at)| (&rows[..], *at));
    // the places scried this session stand in the save's discovery store until the realm keeps them
    let scried = (!world.acct.scried.is_empty()).then(|| with_scried(e, &world.acct.scried));
    let rec = scried.as_ref().unwrap_or(e);
    let model = dfo_net::ui::inbound_acct::reforge_model_at(rec, at);
    if let Some(i) = world.acct.scry_asked.take() {
        scry_pressed(world, &model, i, at);
    }
    let told = world.acct.forge_told.as_ref().map(|(n, ask, no)| (*n, forge_words(ask, &model, no.as_deref())));
    let told = told.map(|(n, (ok, t))| (n, ok, t));
    feed.reforge = Some(Box::new(Reforge(model, told)));
    // the account answers dfo-net keeps (inbound_acct::AcctBook): each window opens at once and reads its answer once
    // it lands (asked on opening, AcctBook::shown)
    if let Some((m, b, home)) = rows.home {
        let key = home.get("buildingKey").cloned().unwrap_or_else(|| b.into());
        world.acct.house = Some((m.into(), key));
    }
    let wall = world.sky_clock().0;
    // firmamentBook.js respec: the wallet's region (world.js `_questRegionIndex`), kept from the last place outdoors
    if let Some(r) = region_here(world) {
        world.acct.firm_region = Some(r);
    }
    world.acct.firm_tick(wall);
    feed.growth = Some(Box::new(Growth::of(e, world.acct.firmament.as_ref())));
    let acct = &world.acct;
    let mut looks = Looks::of(e);
    looks.wardrobe = acct.wardrobe.clone();
    looks.wall = wall;
    feed.collections = Some(Box::new(looks));
    feed.decor = Some(Box::new(Decor::of(acct.decor.as_ref(), acct.rooms.as_ref())));
    let fctx = family::ctx_of(world);
    family::take_press(world, e, rows.own_minutes, &fctx);
    family::take_heir(world, e, rows.own_minutes);
    if let Some(sc) = family::succession(world, e, &fctx) {
        feed.succession = Some(sc);
    }
    let acct = &world.acct;
    feed.family = Some(Box::new(Family::of(acct.lineages.as_deref(), e, fctx)));
    let sky = world.sky_minutes(); // pkg-panels-open
    let acct = &world.acct; // pkg-panels-open
    feed.wyrd = Some(Box::new(Wyrd { f: acct.festival.clone(), w: acct.wardrobe.clone(), wall, sky })); // pkg-panels-open
    if let Some(f) = &acct.firmament {
        let mut firm = Firm::of(f, acct.firm_pending.as_ref());
        firm.said = acct.firm_said.clone();
        firm.mentor = dfo_sysa::arcane_powers::mentor_power_scale(e);
        feed.firmament = Some(Box::new(firm));
    }
}

/// src/ui/holdingsPages.js `stableProviderFor(...).stable` over the record: what the pack owns, the switch, and
/// horseCart.js `stableView` over the save's Horse Cart and Cargo record.
// shortcut: no distances (no pair stands in this client's world), the transport read as on foot, and wagonKind as a
// plain wagon (stableWagonName's default). Upgrade when the world hosts the horse-cart runtime.
struct Stable((bool, bool), bool, Value, Option<(String, bool)>);

impl dfo_ui_social::holdings::HoldingsState for Stable {
    fn stable(&self) -> dfo_ui_social::holdings::StableModel {
        use dfo_trades::horse::law::{normalize_save_data, HCC_VENDOR};
        let (has_horse, has_cart) = self.0;
        let view = self.1.then(|| {
            let s = normalize_save_data(self.2.pointer(&format!("/modData/{HCC_VENDOR}")), 1.0).unwrap_or_default();
            let out = s.mode == 2
                || s.mode == 3
                || s.horse_mode == 1
                || s.horse_mode == 4
                || (has_cart && s.mode == 1 && !s.wagon_stabled)
                || (has_horse && s.horse_mode == 2 && !s.horse_stabled);
            dfo_ui_social::holdings::StableView {
                persistence: true,
                has_horse,
                has_cart,
                transport: dfo_ui_social::holdings::Transport::Foot,
                horse_mode: s.horse_mode.clamp(0, 255) as u8,
                wagon_mode: s.mode.clamp(0, 255) as u8,
                horse_at: None,
                wagon_at: None,
                horse_stabled: s.horse_stabled,
                wagon_stabled: s.wagon_stabled,
                horse_name: s.horse_name,
                out,
                kg: 0.0,
                limit: 0.0,
            }
        });
        dfo_ui_social::holdings::StableModel {
            hcc: self.1,
            has_horse,
            has_cart,
            view,
            wagon_name: "Your wagon".into(),
            wagon_kind: None,
        }
    }
    fn horse_care(&self) -> Vec<dfo_ui_social::holdings::CareLine> {
        let line =
            |t: &str, b: &str| dfo_ui_social::holdings::CareLine { text: t.into(), button: Some((b.into(), true)) };
        if !self.0 .0 {
            return Vec::new();
        }
        vec![line("Oats from your pack.", "Feed"), line("An apple from your pack.", "Treat")]
    }
    fn wagon_care(&self) -> Vec<dfo_ui_social::holdings::CareLine> {
        if !self.0 .1 {
            return Vec::new();
        }
        vec![dfo_ui_social::holdings::CareLine {
            text: "A repair kit from your pack.".into(),
            button: Some(("Mend".into(), true)),
        }]
    }
    fn said(&self) -> Option<(String, bool)> {
        self.3.clone()
    }
}

/// src/ui/item/itemMakerWindow.js over the record: the pack through `itemMakerFilter` (inbound_acct), the gold label.
// shortcut: no icons (the item art is the inventory screen's, not the feed's), and the picks' rows are named by their
// effect alone. Upgrade when the feed carries the item art.
struct Maker {
    tabs: [Vec<u32>; 4],
    gold: f64,
    sel: Option<u32>,
    picks: Vec<(String, u8)>,
    /// The picks as settings, the piece a weapon, the name typed, and whether the piece keeps its name.
    lists: [Vec<dfo_rulesd::systems::enchant_catalogue::Settings>; 2],
    weapon: bool,
    name: String,
    keeps_name: bool,
}

impl Maker {
    fn of(e: &Value, m: &dfo_net::ui::inbound_acct::MakerSel) -> Self {
        use dfo_net::ui::inbound_acct as ia;
        let tab = |t: &str| ia::pack_items(e).filter(|i| ia::item_maker_filter(i, t)).map(ia::stack_count).collect();
        use dfo_rulesd::systems::enchant_catalogue::enchantment_settings;
        let piece = m.piece(e);
        let mut lists: [Vec<_>; 2] = [Vec::new(), Vec::new()];
        for (k, p, l) in &m.picks {
            if let Some(st) = enchantment_settings(k, Some(*p as f64), serde_json::json!(0)) {
                lists[usize::from(*l == 1)].push(st);
            }
        }
        Maker {
            tabs: [tab("WeaponsAndArmor"), tab("MagicItems"), tab("ClothingAndMisc"), tab("Ingredients")],
            gold: dfo_net::ui::inbound_acct::total_gold(e),
            sel: piece.map(ia::stack_count),
            picks: m.picks.iter().map(|(k, _, l)| (k.clone(), *l)).collect(),
            lists,
            weapon: piece.and_then(|p| p.get("group")).and_then(Value::as_str) == Some("Weapons"),
            name: m.name.clone(),
            keeps_name: piece.is_some_and(ia::maker_keeps_name),
        }
    }
}

impl Maker {
    fn rows(&self, list: u8) -> Vec<EnchantRow> {
        let rows = self.picks.iter().filter(|p| p.1 == list);
        rows.map(|(k, _)| EnchantRow { name: k.clone(), has_params: false, secondary: None, forced: false }).collect()
    }
}

impl ItemMakerState for Maker {
    fn items(&self, tab: MakerTab) -> Vec<ItemCell> {
        let i = TAB_PAGES.iter().position(|t| *t == tab).unwrap_or(0);
        self.tabs[i].iter().map(|&stack| ItemCell { icon: None, background: None, stack }).collect()
    }
    fn selected(&self) -> Option<ItemCell> {
        self.sel.map(|stack| ItemCell { icon: None, background: None, stack })
    }
    fn powers(&self) -> Vec<EnchantRow> {
        self.rows(0)
    }
    fn side_effects(&self) -> Vec<EnchantRow> {
        self.rows(1)
    }
    fn labels(&self) -> MakerLabels {
        let item_name = if self.sel.is_some() { self.name.clone() } else { String::new() };
        MakerLabels {
            available_gold: (self.gold.max(0.0).trunc() as i64).to_string(),
            item_name,
            ..MakerLabels::default()
        }
    }
    fn primary_list(&self, powers: bool) -> Result<Vec<(String, String)>, String> {
        use dfo_rulesd::systems::enchant_catalogue::primary_picker_list;
        let (p, s) = (&self.lists[0], &self.lists[1]);
        if let Some(no) = dfo_magic::enchant::open_picker_decision(powers, self.sel.is_some(), p.len(), s.len()) {
            return Err(no.into());
        }
        let l = self.picker_lists();
        let kinds = primary_picker_list(powers, self.weapon, &l, &|_| Vec::new());
        Ok(kinds.into_iter().map(|k| (k.to_string(), dfo_loot::rarity::show::default_enchantment_name(k))).collect())
    }
    fn secondary(&self, powers: bool, kind: &str) -> Option<(bool, Vec<(f64, String)>)> {
        use dfo_rulesd::systems::enchant_catalogue::{primary_pick, Primary};
        Some(match primary_pick(kind, &self.picker_lists(), powers, &[])? {
            Primary::Add(st) => (true, vec![(st?.param, String::new())]),
            Primary::Choose(o) => (false, o.into_iter().map(|c| (c.param, c.label)).collect()),
        })
    }
    fn rename_seed(&self) -> Result<String, String> {
        if self.keeps_name {
            return Err("A Gilded piece keeps its own name.".into());
        }
        Ok(self.name.clone())
    }
}

impl Maker {
    // shortcut: no soul list (the pack's filled traps are not read, so SoulBound lists every soul) and the secondary
    // rows are named by their param, not enchantmentParams' skill, soul and spell names. Upgrade when those names are
    // ported.
    fn picker_lists(&self) -> dfo_rulesd::systems::enchant_catalogue::Lists<'_> {
        dfo_rulesd::systems::enchant_catalogue::Lists { powers: &self.lists[0], sides: &self.lists[1], souls: None }
    }
}

/// src/ui/bankPurchaseWindow.js `rows` over SHIP_LIST (PopulatePriceList's ships arm): each ship type at its flat price.
// shortcut: the ships arm only; the houses arm needs the region's houses on the market (`hooks.houses`, read from
// ARENA2 blocks). Upgrade when the bank window hands its region's houses over.
pub fn ship_rows() -> Vec<PurchaseRow> {
    [0.0, 1.0]
        .iter()
        .map(|&s| PurchaseRow {
            text: price_row("Price : %s gold", &(ship_price(s) as i64).to_string()),
            model: Some(ship_model_id(s) as u32),
        })
        .collect()
}

/// src/systems/equip.js `equipTableOf` as the wire carries it: each item in the pack names its slot (`equipSlot`).
fn equip_table(e: &Value) -> Vec<Value> {
    let mut t = vec![Value::Null; 27];
    for it in e.get("items").and_then(Value::as_array).into_iter().flatten() {
        if let Some(s) = it.get("equipSlot").and_then(Value::as_i64).filter(|s| (0..27).contains(s)) {
            t[s as usize] = it.clone();
        }
    }
    t
}

fn name_of(it: &Value) -> String {
    it.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

/// src/ui/wardrobe/wardrobeWindow.js `draw` and `card` over the record.
struct Wardrobe {
    e: Value,
    gold: f64,
    pieces: Vec<(usize, &'static str, Value)>,
}

impl Wardrobe {
    fn of(e: &Value) -> Self {
        let table = equip_table(e);
        let pieces = ap::wardrobe_pieces(&table).into_iter().map(|(s, k)| (s, k, table[s].clone())).collect();
        Wardrobe { e: e.clone(), gold: dfo_net::ui::inbound_acct::total_gold(e), pieces }
    }
}

impl WardrobeState for Wardrobe {
    fn gold(&self) -> i64 {
        self.gold.max(0.0).trunc() as i64
    }
    fn pieces(&self) -> Vec<WardrobePiece> {
        let rules = crate::itemart::rules();
        self.pieces
            .iter()
            .map(|(slot, _, it)| {
                let line = ap::look_line(rules, it);
                WardrobePiece {
                    name: name_of(it),
                    slot: ap::slot_name(*slot as i64),
                    look_now: (!line.is_empty()).then(|| line.trim_start_matches("Looks like ").to_string()),
                }
            })
            .collect()
    }
    fn card(&self, piece: usize) -> WardrobeCard {
        let rules = crate::itemart::rules();
        let Some((_, kind, it)) = self.pieces.get(piece) else { return WardrobeCard::default() };
        let group = ap::look_groups(&self.e).into_iter().find(|g| g.kind == *kind);
        let worn = ap::appearance_of(it);
        let who = ap::Wearer { worn: true, gold: self.gold };
        let looks = ap::looks_for_piece(&self.e, it)
            .into_iter()
            .map(|l| {
                let on = worn == Some(l);
                let why = if on { None } else { ap::wear_refusal(rules, &self.e, who, it, Some(&l.to_field())) };
                LookOffer {
                    name: ap::look_name(rules, l),
                    fee: ap::wardrobe_fee(rules, l) as i64,
                    on,
                    why: why.map(str::to_string),
                }
            })
            .collect();
        WardrobeCard {
            kind_count: group.map(|g| (ap::kind_name(kind), g.held as i64, g.total as i64)),
            wears_other: worn.is_some(),
            looks,
        }
    }
    // shortcut: no figure online (the preview rig is the JS's three.js body). Upgrade when the paperdoll draws a
    // piece in a look.
    fn preview(&self, _: usize, _: Option<Option<usize>>) -> Option<(Art, String)> {
        None
    }
}

/// src/ui/collectionsPage.js over the record (`lookGroups`) and the account's wardrobe (the wardrobe kinds, through
/// wardrobeCatalogue.js's WARDROBE, wardrobeAvail and wardrobeHeld).
/// The gathered parts are netfeed_acct_gathered.rs (gatheredPart.js over the save and the wardrobe).
struct Looks {
    groups: Vec<LookGroup>,
    save: Value,
    /// The account's wardrobe as dfo-net last heard it (inbound_acct::AcctBook `wardrobe`), and the relay's clock.
    wardrobe: Option<Value>,
    wall: f64,
}

impl Looks {
    fn of(e: &Value) -> Self {
        let rules = crate::itemart::rules();
        let worn: Vec<&'static ap::Look> = equip_table(e).iter().filter_map(ap::appearance_of).collect();
        let groups = ap::look_groups(e)
            .into_iter()
            .map(|g| LookGroup {
                kind: ap::kind_name(g.kind),
                held: g.held as i64,
                total: g.total as i64,
                looks: g
                    .looks
                    .iter()
                    .map(|(l, held)| LookRow {
                        key: l.code(),
                        name: ap::look_name(rules, l),
                        held: *held,
                        worn: worn.contains(l),
                        every_mint_makes: false,
                        fee: ap::wardrobe_fee(rules, l) as i64,
                    })
                    .collect(),
            })
            .collect();
        Looks { groups, save: e.clone(), wardrobe: None, wall: 0.0 }
    }
}

impl CollectionsState for Looks {
    fn account(&self) -> AccountStage {
        AccountStage::In { busy: false, said: None }
    }
    fn entries(&self, kind: WardrobeKind) -> Vec<WardrobeEntry> {
        // shortcut: unread (no readAccount answer yet), the page lists nothing rather than every entry as not held
        let Some(w) = &self.wardrobe else { return Vec::new() };
        wardrobe_entries(kind, w, self.wall)
    }
    fn festival_until(&self) -> String {
        festival_until_text(self.wall)
    }
    fn look_groups(&self) -> Vec<LookGroup> {
        self.groups.clone()
    }
    fn gathered(&self, part: Gathered) -> Vec<GatheredRow> {
        gathered::gathered(part, &self.save, self.wardrobe.as_ref())
    }
}

#[path = "netfeed_acct_gathered.rs"]
mod gathered;

#[path = "netfeed_acct_family.rs"]
mod family;

#[path = "netfeed_acct_sky.rs"]
mod sky;

#[path = "netfeed_acct_ladders.rs"]
mod ladders;

#[path = "netfeed_acct_wardrobe.rs"]
mod catalogue;

/// wardrobeCatalogue.js `HELD_LIST`: the wardrobe's list holding each kind.
fn held_list(kind: &str) -> &'static str {
    match kind {
        "title" => "titles",
        "aura" => "auras",
        "armory" => "armoryHeld",
        "icon" => "icons",
        _ => "glyphs",
    }
}

fn catalogue_entry(kind: &str, key: &str) -> Option<&'static catalogue::Entry> {
    catalogue::ENTRIES.iter().find(|e| e.kind == kind && e.key == key)
}

/// wardrobeCatalogue.js `wardrobeHeld(kind, key, wardrobe)`: a character's own is never the account's; a `via` entry
/// follows its title.
fn wardrobe_held(kind: &str, key: &str, w: &Value) -> bool {
    let e = catalogue_entry(kind, key);
    if e.is_some_and(|e| e.scope == Some("character")) {
        return false;
    }
    if let Some(via) = e.and_then(|e| e.via) {
        return wardrobe_held(kind, via, w);
    }
    w.get(held_list(kind)).and_then(Value::as_array).is_some_and(|l| l.iter().any(|k| k.as_str() == Some(key)))
}

/// wardrobeCatalogue.js `wardrobeWorn(kind, key, wardrobe)`.
// shortcut: an armory piece is worn when the kit (`armory`) names it in any slot (armoryKitPieces/armoryPieceOf's slot
// is not read). Upgrade when armoryLaw.js is ported.
fn wardrobe_worn(kind: &str, key: &str, w: &Value) -> bool {
    if catalogue_entry(kind, key).is_some_and(|e| e.via.is_some()) || !wardrobe_held(kind, key, w) {
        return false;
    }
    match kind {
        "glyph" => {
            !w.get("glyphsOff").and_then(Value::as_array).is_some_and(|l| l.iter().any(|k| k.as_str() == Some(key)))
        }
        "armory" => {
            w.get("armory").and_then(Value::as_object).is_some_and(|o| o.values().any(|v| v.as_str() == Some(key)))
        }
        _ => w.get(kind).and_then(Value::as_str) == Some(key),
    }
}

/// battlePassLaw.js PASS_SEASONS: each season's `tracksFromMs` (Season One's tracks from 1 November 2026, UTC).
const PASS_TRACKS_FROM: &[(&str, f64)] = &[("s1", 1_793_491_200_000.0)];

/// wardrobeCatalogue.js `wardrobeAvail(e, nowMs)`: a seasonal entry against the festival's dates, a pass item against
/// its season's first day.
// shortcut: no shop card is read (the `store` entries keep the catalogue's word, as the JS does with none read).
fn wardrobe_avail(e: &catalogue::Entry, now_ms: f64) -> &'static str {
    match e.avail {
        "pass" => match PASS_TRACKS_FROM.iter().find(|(id, _)| Some(*id) == e.season) {
            None => "retired",
            Some((_, from)) if now_ms >= *from => "pass",
            Some(_) => "dormant",
        },
        "seasonal" if dfo_trades::festival::festival_at(now_ms).is_some() => "seasonal",
        "seasonal" => "offseason",
        a => a,
    }
}

/// wardrobeCatalogue.js `festivalUntilText(nowMs)`: the open festival's last day ("7 November"), or "".
fn festival_until_text(now_ms: f64) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let Some(f) = dfo_trades::festival::festival_at(now_ms) else { return String::new() };
    let days = ((f.to_ms - 1.0) / 86_400_000.0).floor() as i64;
    // civil from days (Howard Hinnant's), UTC
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{d} {}", MONTHS[(m - 1) as usize])
}

/// wardrobeCatalogue.js `wardrobeEntries(kind)` read against the account's wardrobe at `now_ms`.
fn wardrobe_entries(kind: WardrobeKind, w: &Value, now_ms: f64) -> Vec<WardrobeEntry> {
    let kind_of = |k: &str| WardrobeKind::ALL.into_iter().find(|x| x.id() == k);
    catalogue::ENTRIES
        .iter()
        .filter(|e| e.kind == kind.id())
        .map(|e| WardrobeEntry {
            key: e.key.into(),
            name: e.name.into(),
            src: e.src.into(),
            avail: wardrobe_avail(e, now_ms).into(),
            note: e.note.map(str::to_string),
            held: wardrobe_held(e.kind, e.key, w),
            worn: wardrobe_worn(e.kind, e.key, w),
            known: e.scope != Some("character"),
            counted: e.via.is_none() && e.scope != Some("character"),
            via: e.via.map(|v| catalogue_entry(e.kind, v).map_or(v, |x| x.name).to_string()),
            look: e.look.map(str::to_string),
            how: e.how.into(),
            with: e
                .with
                .iter()
                .filter_map(|kk| {
                    let (k, key) = kk.split_once(':')?;
                    Some((kind_of(k)?, key.to_string(), catalogue_entry(k, key).map_or(key, |x| x.name).to_string()))
                })
                .collect(),
        })
        .collect()
}

/// src/ui/growth/growthTab.js `growthSections`, `growthDue` and `levelPage` over the record; the Specs page's
/// families from systems/arcanePaths.js and martialPaths.js (`pathOf`, `pathChoices`, `pathPossible`, and the martial
/// three), and the Firmament's due count from the kept Firmament record (firmamentBook `state`, `pointsLeft`).
/// specGuide.js `specGuideModel`: each family's skills and each path's pair as `skillStand`, its passive (pathWords /
/// martialWords) and its signature (the spell and its rider, the technique and its text), and the skill swap
/// (systems/skillSwap.js swapOutChoices, swapInChoices, swapTradeChoices, skillSwapRefusal).
/// specGuide.js `pathState` whole (chosen, open, ready, reach, closed, slots, never) and the list's order, the martial
/// signature's `techniqueLines`, `resetModel`'s refusal and the swap's warnings (lockTurn, shortfall, slotsLeft).
/// The arcane signature's lines are `spellLines` (enhancedSpellbook.js spellFrame/effectWords); the Reset's gold is
/// `resetGold` (the purse and, online, the Empire's account).
/// realmGoldLaw.js `REALM_EMPIRE_ACCOUNT`: the bank account a realm save's gold moves in.
const REALM_EMPIRE_ACCOUNT: usize = 17;

/// specGuide.js `spellLines(pathId)`: the signature spell in the spellbook's words (spellFrame's target and element,
/// then each effect's effectWords).
fn spell_lines(path: &str) -> Vec<String> {
    use dfo_rulesf::systems::spell::spell_effects::{classic_effect_settings, effect_by_key};
    const TARGETS: [&str; 5] =
        ["Caster only", "By touch", "Single target at range", "Area around caster", "Area at range"];
    const ELEMENTS: [&str; 5] = ["Fire based", "Cold based", "Poison based", "Shock based", "Magic based"];
    let Some(sp) = dfo_sysb::sw::signature_spells::signature_spell(path) else { return Vec::new() };
    let pick = |k: &str, t: &[&'static str]| sp.get(k).and_then(Value::as_u64).and_then(|i| t.get(i as usize).copied());
    let head: Vec<&str> = [pick("rangeType", &TARGETS), pick("element", &ELEMENTS)].into_iter().flatten().collect();
    let mut out = Vec::new();
    if !head.is_empty() {
        out.push(head.join(" - "));
    }
    let num = |v: f64| if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") };
    for e in sp.get("effects").and_then(Value::as_array).into_iter().flatten() {
        let ty = e.get("type").and_then(Value::as_f64).unwrap_or(-1.0);
        if ty < 0.0 {
            continue; // an empty slot of the maker's three
        }
        let sub = e.get("subType").and_then(Value::as_f64).unwrap_or(0.0) as i64 & 0xff;
        let key = format!("{},{sub}", ty as i64);
        let Some(t) = effect_by_key(&key) else {
            out.push(format!("<effect not found> {key}."));
            continue;
        };
        let st = classic_effect_settings(Some(e));
        let mut parts = Vec::new();
        if t.duration {
            parts.push(format!("Duration: {} + {} per {} level(s)", num(st[0]), num(st[1]), num(st[2])));
        }
        if t.chance {
            parts.push(format!("Chance: {} + {} per {} level(s)", num(st[3]), num(st[4]), num(st[5])));
        }
        if t.magnitude {
            parts.push(format!(
                "Magnitude: {} - {} + {} - {} per {} level(s)",
                num(st[6]),
                num(st[7]),
                num(st[8]),
                num(st[9]),
                num(st[10])
            ));
        }
        let name = [t.group.as_str(), t.subgroup.as_str()].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>();
        let name = name.join(" ");
        out.push(if parts.is_empty() { format!("{name}.") } else { format!("{name}. {}.", parts.join(". ")) });
    }
    out
}

struct Growth {
    sheet: dfo_sheet::Character,
    gold: f64,
    level: u32,
    owed: bool,
    specs: SpecModel,
    firm_due: u32,
}

impl Growth {
    fn of(e: &Value, firm: Option<&dfo_net::ui::inbound_acct::Firmament>) -> Self {
        use dfo_rulesf::systems::arcane_paths as ap;
        use dfo_sysa::martial_paths as mp;
        use dfo_ui_systems::growth::{Family, FamilyModel, PathState, SpecPath};
        let level = e.get("level").and_then(Value::as_f64).unwrap_or(1.0).max(1.0) as u32;
        let m = mp::MartialEntity::of(e);
        let arc = e.get("arcanePath").and_then(Value::as_str);
        let master_on = dfo_sheet::master::master_skills_active(&m.sheet);
        // arcanePaths.js pathChoices / martialPaths.js martialChoices: the paths open now
        let a_open: Vec<String> = ap::path_choices(&m.sheet, arc).iter().map(|p| p.0.to_string()).collect();
        let m_open: Vec<String> = mp::martial_choices(&m).iter().map(|p| p.id.to_string()).collect();
        // specGuide.js pathState
        let sheet = &m.sheet;
        let free = |pair: &[usize], open: &[String], id: &str| {
            use dfo_ui_systems::growth::SkillState as S;
            if open.iter().any(|o| o == id) {
                return PathState::Open;
            }
            let st: Vec<S> = pair.iter().map(|&s| skill_stand(sheet, e, s).state).collect();
            if st.contains(&S::Misc) {
                PathState::Never
            } else if st.contains(&S::Full) || dfo_sheet::master::masterable_count(sheet, pair) < 2 {
                PathState::Slots
            } else if master_on && st.iter().all(|s| matches!(s, S::Mastered | S::Ready)) {
                PathState::Ready
            } else {
                PathState::Reach
            }
        };
        let state = |held: Option<&str>, open: &[String], pair: &[usize], id: &str| match held {
            Some(h) if h == id => PathState::Chosen,
            Some(_) => match free(pair, &[], id) {
                s @ (PathState::Never | PathState::Slots) => s,
                _ => PathState::Closed,
            },
            None => free(pair, open, id),
        };
        let a_held = ap::path_of(arc).map(|p| p.0.to_string());
        let stand = |id: usize| skill_stand(&m.sheet, e, id);
        let a_paths: Vec<SpecPath> = dfo_magic::power::paths()
            .iter()
            .map(|p| {
                let w = ap::path_words(&p.0);
                SpecPath {
                    id: p.0.clone(),
                    name: w.map_or_else(|| p.0.clone(), |w| w.name.to_string()),
                    pair_text: ap::path_schools_text(p),
                    pair: p.1.iter().map(|&s| stand(s)).collect(),
                    state: state(a_held.as_deref(), &a_open, &p.1, &p.0),
                    passive: w.map(|w| (w.passive_name.to_string(), w.passive.to_string())).unwrap_or_default(),
                    signature: w
                        .map(|w| dfo_ui_systems::growth::Signature {
                            spell: true,
                            name: w.spell.into(),
                            text: w.rider.into(),
                            lines: spell_lines(&p.0),
                        })
                        .unwrap_or_default(),
                }
            })
            .collect();
        let m_held = mp::martial_path_of(&m).map(|p| p.id.to_string());
        let m_paths: Vec<SpecPath> = mp::MARTIAL_PATHS
            .iter()
            .map(|p| {
                let w = p.words();
                SpecPath {
                    id: p.id.into(),
                    pair_text: mp::martial_skills_text(p),
                    pair: p.skills.iter().map(|&s| stand(s)).collect(),
                    state: state(m_held.as_deref(), &m_open, &p.skills, p.id),
                    passive: (w.passive_name.clone(), w.passive.clone()),
                    signature: dfo_ui_systems::growth::Signature {
                        spell: false,
                        name: w.technique.clone(),
                        text: format!("{} {}", w.technique_text, w.rider),
                        lines: technique_lines(p),
                    },
                    name: w.name,
                }
            })
            .collect();
        let name_of = |paths: &Vec<SpecPath>, h: &Option<String>| {
            h.as_ref().and_then(|h| paths.iter().find(|p| &p.id == h)).map(|p| (p.id.clone(), p.name.clone()))
        };
        // specGuide.js resetModel's refusal: no other path could open (afterReset over the record with none held),
        // else specResetRefusal over the purse
        let gold = dfo_net::ui::inbound_acct::total_gold(e);
        // specReset.js resetAccount: online the Empire's account (realmGoldLaw.js accountOfSave)
        let account_gold =
            e.pointer(&format!("/bankAccounts/{REALM_EMPIRE_ACCOUNT}/accountGold")).and_then(Value::as_f64);
        let reset = |fam: dfo_sysb::sw::spec_reset::Family,
                     held: &Option<String>,
                     others: bool,
                     word: &str,
                     paths: &[SpecPath]| {
            let h = held.as_ref()?;
            if !others {
                let name = paths.iter().find(|p| &p.id == h).map_or(h.as_str(), |p| p.name.as_str());
                return Some(format!(
                    "No other {word} path can open for you, so a reset would only let you choose {name} again."
                ));
            }
            let have = dfo_sysb::sw::spec_reset::reset_gold(gold, account_gold);
            dfo_sysb::sw::spec_reset::spec_reset_refusal(Some(fam), true, have, true)
        };
        let reach = |s: PathState| matches!(s, PathState::Open | PathState::Ready | PathState::Reach);
        let a_bare: Vec<String> = ap::path_choices(&m.sheet, None).iter().map(|p| p.0.to_string()).collect();
        let a_others =
            dfo_magic::power::paths().iter().any(|p| Some(&p.0) != a_held.as_ref() && reach(free(&p.1, &a_bare, &p.0)));
        let m_bare: Vec<String> = {
            let mut b = mp::MartialEntity::of(e);
            b.martial_path = None;
            mp::martial_choices(&b).iter().map(|p| p.id.to_string()).collect()
        };
        let m_others =
            mp::MARTIAL_PATHS.iter().any(|p| Some(p.id) != m_held.as_deref() && reach(free(&p.skills, &m_bare, p.id)));
        let a_reset = reset(dfo_sysb::sw::spec_reset::Family::Arcane, &a_held, a_others, "arcane", &a_paths);
        let m_reset = reset(dfo_sysb::sw::spec_reset::Family::Martial, &m_held, m_others, "martial", &m_paths);
        let a_paths = spec_order(a_paths);
        let m_paths = spec_order(m_paths);
        let arcane = FamilyModel {
            reset_refusal: a_reset,
            id: Family::Arcane,
            held: name_of(&a_paths, &a_held),
            possible: ap::path_possible(&m.sheet),
            class_possible: true,
            skills: dfo_sheet::skills::MAGIC_SKILLS.iter().map(|&s| stand(s)).collect(),
            open: a_open.len() as u32,
            paths: a_paths,
            ..FamilyModel::default()
        };
        let martial = FamilyModel {
            reset_refusal: m_reset,
            id: Family::Martial,
            held: name_of(&m_paths, &m_held),
            possible: mp::martial_possible(&m),
            class_possible: true,
            skills: mp::MARTIAL_SKILLS.iter().map(|&s| stand(s)).collect(),
            open: m_open.len() as u32,
            paths: m_paths,
            ..FamilyModel::default()
        };
        // growthDue: a choice per family with a path to choose; FIRM-STARS: the stars and craft not yet placed
        let firm_due = firm.map_or(0, |f| {
            let left = dfo_powers::firmament::law::points_left(&f.tree.keys, f.stars, f.craft);
            (left.stars.max(0.0) as u32) + (left.craft.max(0.0) as u32)
        });
        use dfo_sysb::sw::skill_swap as sw;
        let swap_out = sw::swap_out_choices(&m.sheet)
            .iter()
            .filter_map(|j| j.number())
            .map(|n| (n as u32, skill_name(n as usize)))
            .collect();
        let swap_in = sw::swap_in_choices(&m.sheet).into_iter().map(|n| (n as u32, skill_name(n))).collect();
        Growth {
            gold: dfo_net::ui::inbound_acct::total_gold(e),
            level,
            owed: e.get("readyToLevelUp").is_some_and(|v| v.as_bool().unwrap_or(v.as_f64().is_some_and(|n| n != 0.0))),
            specs: SpecModel { master_on, families: vec![arcane, martial], swap_out, swap_in, ..SpecModel::default() },
            firm_due,
            sheet: m.sheet,
        }
    }
}

impl GrowthState for Growth {
    fn sections(&self) -> Vec<Section> {
        // no captain's sky handed over online (growthSections drops Captain)
        SECTIONS.iter().copied().filter(|s| *s != Section::Captain).collect()
    }
    fn due(&self, s: Section) -> u32 {
        match s {
            Section::Level => u32::from(self.owed),
            Section::Specs => self.specs.families.iter().map(|f| u32::from(f.open > 0)).sum(),
            Section::Firmament => self.firm_due,
            _ => 0,
        }
    }
    fn level(&self) -> LevelFacts {
        let cap = dfo_sheet::level::LEVEL_CAP as u32;
        LevelFacts {
            level: self.level,
            owed: self.owed,
            at_cap: self.level >= cap,
            level_cap: cap,
            ..LevelFacts::default()
        }
    }
    fn firmament_online(&self) -> bool {
        true
    }
    fn spec_model(&self) -> SpecModel {
        self.specs.clone()
    }
    // specGuide.js swap.in / swap.trade: the outsiders, then another group's class skills
    fn swap_ins(&self, out: u32) -> Vec<(u32, String)> {
        use dfo_sysb::sw::skill_swap as sw;
        let mut v: Vec<(u32, String)> = self.specs.swap_in.clone();
        v.extend(
            sw::swap_trade_choices(&self.sheet, out as usize)
                .iter()
                .filter_map(|j| j.number())
                .map(|n| (n as u32, skill_name(n as usize))),
        );
        v
    }
    // specGuide.js swap.refusal: skillSwapRefusal over the purse; slotsLeft's warning
    fn swap_pick(&self, out: u32, inn: u32) -> dfo_ui_systems::growth::SwapPick {
        use dfo_sysb::sw::skill_swap as sw;
        dfo_ui_systems::growth::SwapPick {
            refusal: sw::skill_swap_refusal(&self.sheet, out as usize, inn as usize, self.gold),
            warns: swap_warns(&self.sheet, out as usize, inn as usize),
        }
    }
}

/// specGuide.js's list order: SPEC_STATES, then the nearest (the points its pair still owes 100), then the law's.
fn spec_order(mut paths: Vec<dfo_ui_systems::growth::SpecPath>) -> Vec<dfo_ui_systems::growth::SpecPath> {
    let owed = |p: &dfo_ui_systems::growth::SpecPath| -> i32 {
        p.pair.iter().map(|s| if s.mastered { 0 } else { (100 - s.value).max(0) }).sum()
    };
    // a stable sort keeps the law's order last
    paths.sort_by_key(|p| (p.state as u8, owed(p)));
    paths
}

/// specGuide.js `techniqueLines(path)`: each of the path's weapons' form, its cooldown and its fatigue.
fn technique_lines(p: &dfo_sysa::martial_paths::Path) -> Vec<String> {
    p.forms()
        .into_iter()
        .filter_map(|(family, id)| {
            let f = dfo_sysa::martial_paths::signature_by_id(id)?;
            let weapon = match family {
                "longBlade" => "Long blade",
                "shortBlade" => "Short blade",
                "axe" => "Axe",
                "blunt" => "Blunt weapon",
                "archery" => "Bow",
                "handToHand" => "Bare hands",
                other => other,
            };
            let n = |k: &str| f.get(k).map(|v| v.to_string()).unwrap_or_default();
            Some(format!("{weapon}: {}-second cooldown, {} fatigue.", n("cooldown"), n("fatigue")))
        })
        .collect()
}

/// specGuide.js drawSpecGuide's swap warnings: the class sum's shortfall (swapShortfall, none on Oblivion's bar), the
/// mastery slots spent on either side (slotsLeft), and the 95 lock it starts or ends (lockTurn, Master Skills off).
fn swap_warns(sheet: &dfo_sheet::Character, out: usize, inn: usize) -> Vec<String> {
    use dfo_sheet::master as ms;
    let word = |g: Option<ms::CareerGroup>| g.map(|g| format!("{g:?}").to_lowercase()).unwrap_or_default();
    let (group, other) = (ms::career_group_of(sheet, out), ms::career_group_of(sheet, inn));
    let (o, i) = (skill_name(out), skill_name(inn));
    let mut w = Vec::new();
    let short = if dfo_sheet::level::uses_virtue_leveling(sheet) {
        0.0
    } else {
        dfo_sysb::sw::skill_swap::swap_shortfall(sheet, out, inn).ceil()
    };
    if short > 0.0 {
        let pts = if short == 1.0 { "1 point".to_string() } else { format!("{short} points") };
        w.push(format!("Your level stays, but your class skills then earn nothing toward your next level until they make up {pts}."));
    }
    if group.is_some_and(|g| ms::mastery_slots(sheet, g).left == 0) {
        w.push(format!("Your {} mastery slots are spent, so {i} could never be mastered.", word(group)));
    }
    if other.is_some_and(|g| ms::mastery_slots(sheet, g).left == 0) {
        w.push(format!("Your {} mastery slots are spent, so {o} could never be mastered.", word(other)));
    }
    if !ms::master_skills_active(sheet) {
        let before = dfo_sheet::advance::already_mastered_a_skill(sheet);
        let swapped = dfo_sheet::Character {
            career: dfo_sysb::sw::skill_swap::swapped_career(sheet, out, inn).0,
            ..sheet.clone()
        };
        let after = dfo_sheet::advance::already_mastered_a_skill(&swapped);
        let from_primary = other == Some(ms::CareerGroup::Primary);
        let (li, lo) = if from_primary { (&o, &i) } else { (&i, &o) };
        match (before == after, after) {
            (true, _) => {}
            (false, Some(true)) => {
                w.push(format!("With Master Skills off, {li} at 100 as a primary skill holds your other skills at 95."))
            }
            (false, _) => w.push(format!(
                "With Master Skills off, your other skills are no longer held at 95 once {lo} leaves your primary skills."
            )),
        }
    }
    w
}

fn skill_name(id: usize) -> String {
    dfo_sheet::skills::SKILL_NAMES_EN.get(id).map_or_else(String::new, |s| s.to_string())
}

/// specGuide.js `skillStand(entity, id)`: the value the game reads (masterCappedSkill), its group, and its state.
fn skill_stand(sheet: &dfo_sheet::Character, e: &Value, id: usize) -> dfo_ui_systems::growth::SkillStand {
    use dfo_sheet::master as ms;
    use dfo_ui_systems::growth::SkillState;
    let raw = e.pointer(&format!("/skills/{id}")).and_then(Value::as_f64).unwrap_or(0.0);
    let value = ms::master_capped_skill(sheet, raw, Some(id)).round().max(0.0) as i32;
    let group = ms::career_group_of(sheet, id);
    let mastered = ms::is_mastered_skill(sheet, id);
    let state = match group {
        _ if mastered => SkillState::Mastered,
        None => SkillState::Misc,
        Some(g) if ms::mastery_slots(sheet, g).left == 0 => SkillState::Full,
        Some(_) if value >= 100 => SkillState::Ready,
        Some(_) => SkillState::Climb,
    };
    dfo_ui_systems::growth::SkillStand {
        name: skill_name(id),
        value,
        group: group.map(|g| format!("{g:?}").to_lowercase()),
        mastered,
        state,
    }
}

/// src/ui/questlines/qlJournal.js's rewards waiting, from the save's quest envelope (src/scenes/quest/questBridge.js
/// `snapshot().questlines`, systems/questlines/qlLayer.js `snapshot().offers`): each offer and its pieces.
/// The lines from the save's runner snapshot (inbound_acct ql_line_rows), each step's quest read off the save's machine;
/// the stamped quests' objectives, choices and outcome (inbound_acct ql_quest_rows: qlLayer.js rowOf).
/// The guilds' ladders from the quest pack's lists (netfeed_acct_ladders: questBridge.js ladderRows).
// shortcut: a piece's stat and affix lines (pieceStatWords, affixLine) are not read. Upgrade when items carry them.
struct QlOffers(Vec<dfo_ui_systems::questlines::Offer>, Vec<dfo_ui_systems::questlines::QlEntry>);

impl QlOffers {
    fn of(e: &Value, pending: &[dfo_quest::questlines::layer::Claim]) -> Self {
        let offers = e.pointer("/quest/questlines/offers").and_then(Value::as_array);
        let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        QlOffers(
            offers
                .into_iter()
                .flatten()
                .filter(|o| o.get("pieces").and_then(Value::as_array).is_some_and(|p| !p.is_empty()))
                .map(|o| dfo_ui_systems::questlines::Offer {
                    id: o.get("id").map(|v| v.to_string()).unwrap_or_default(),
                    title: s(o, "title"),
                    pieces: o["pieces"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|p| dfo_ui_systems::questlines::Piece {
                            name: p.pointer("/item/name").and_then(Value::as_str).unwrap_or_default().into(),
                            named: p.get("named").and_then(Value::as_bool).unwrap_or(false),
                            tier: s(p, "tier"),
                            kind: s(p, "kind"),
                            stat: piece_stat_words(p.get("item")),
                            lines: piece_affix_lines(p.get("item")),
                        })
                        .collect(),
                })
                .collect(),
            ql_quests(e)
                .into_iter()
                .chain(dfo_net::ui::inbound_acct::ql_line_rows(e, pending).iter().map(ql_line))
                .chain(ladders::ladder_entries(e))
                .collect(),
        )
    }
}

impl dfo_ui_systems::questlines::QlJournalState for QlOffers {
    fn entries(&self) -> Vec<dfo_ui_systems::questlines::QlEntry> {
        let mut v: Vec<_> = self.0.iter().cloned().map(dfo_ui_systems::questlines::QlEntry::Offer).collect();
        v.extend(self.1.iter().cloned());
        v
    }
}

/// The questLog rows of the stamped quests (qlObjectivesBlock's `ql`).
fn ql_quests(e: &Value) -> Vec<dfo_ui_systems::questlines::QlEntry> {
    use dfo_ui_systems::questlines::{Objective, QlEntry, QlQuest};
    dfo_net::ui::inbound_acct::ql_quest_rows(e)
        .into_iter()
        .map(|r| QlEntry::Quest {
            title: r.title,
            ql: QlQuest {
                objectives: r
                    .objectives
                    .into_iter()
                    .map(|(text, state, optional, any)| Objective { text, state, optional, any })
                    .collect(),
                choices: r.choices,
                outcome: r.outcome,
                gear: r.gear,
                tier: r.tier as i32,
            },
        })
        .collect()
}

/// qlJournal.js `qlLineDetail`'s row: qlLineRunner.js `rows()` (inbound_acct ql_line_rows) as the journal's QlLine.
fn ql_line(r: &dfo_net::ui::inbound_acct::LineRow) -> dfo_ui_systems::questlines::QlEntry {
    use dfo_ui_systems::questlines::{QlEntry, QlLine, Step};
    let text = |v: &Option<Value>| v.as_ref().and_then(Value::as_str).map(str::to_string);
    QlEntry::Line {
        title: r.title.into(),
        line: QlLine {
            lead: r.lead.into(),
            giver: r.giver.into(),
            state: r.state.into(),
            opens: r.opens.clone(),
            post: r.post.map(str::to_string),
            steps: r
                .steps
                .iter()
                .map(|s| Step {
                    title: s.title.into(),
                    state: s.state.into(),
                    witnessed: s.witnessed,
                    seen: s.seen,
                    unseen: s.unseen,
                    outcome: text(&s.outcome),
                    refused: s.refused.as_deref().map(|r| dfo_net::account::account_refusal_text(r).to_string()), // qlJournal.js: accountRefusalText
                })
                .collect(),
            outcome: text(&r.outcome),
            honour: r.honour.map(str::to_string),
        },
    }
}

/// src/ui/decorPanel.js over the kept `/v1/homes/decor` and `/v1/homes/rooms` answers: the room's placed pieces
/// (`decorPlacedSub`) and the rooms to rent.
// shortcut: the catalogue, the pack's pieces, the room's own furniture and the painter are decorHost.js's (the decor
// law and the room's blocks), not read; the sides answer only a placed piece's facts. Upgrade when decorHost is ported.
struct Decor {
    placed: Vec<Value>,
    rooms: Option<Vec<Value>>,
}

impl Decor {
    fn of(decor: Option<&Value>, rooms: Option<&Value>) -> Self {
        let list = |v: Option<&Value>, k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_array).cloned();
        Decor { placed: list(decor, "pieces").unwrap_or_default(), rooms: list(rooms, "rooms") }
    }
}

/// decorPanel.js `decorPlacedSub({ piece, holds })`.
fn decor_placed_sub(piece: &Value) -> String {
    let on = |k: &str| piece.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
    let first = if on("item") {
        "yours, back to your pack when taken down".to_string()
    } else {
        format!("placed for {} gold", piece.get("paid").and_then(Value::as_f64).unwrap_or(0.0))
    };
    let holds = piece.get("items").and_then(Value::as_array).is_some_and(|l| !l.is_empty());
    let station = piece.get("station").and_then(Value::as_str).map(|s| format!("{s} station"));
    [
        Some(first),
        on("storage").then(|| if holds { "holds things (not empty)" } else { "holds things" }.to_string()),
        on("light").then(|| "gives light".to_string()),
        station,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" - ")
}

impl dfo_ui_systems::decor::DecorState for Decor {
    fn tabs(&self) -> dfo_ui_systems::decor::DecorTabs {
        dfo_ui_systems::decor::DecorTabs {
            placed: self.placed.len(),
            rent: self.rooms.as_ref().map(Vec::len),
            ..Default::default()
        }
    }
    fn rows(&self, mode: dfo_ui_systems::decor::DecorMode) -> Vec<dfo_ui_systems::decor::DecorRow> {
        use dfo_ui_systems::decor::{DecorMode, DecorRow};
        let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        match mode {
            DecorMode::Room => self
                .placed
                .iter()
                .map(|p| DecorRow {
                    name: Some(s(p, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| s(p, "key")),
                    sub: decor_placed_sub(p),
                    ..DecorRow::default()
                })
                .collect(),
            // decorPanel.js rentRow: the room's name, its offer's price a day
            DecorMode::Rent => self
                .rooms
                .iter()
                .flatten()
                .map(|r| {
                    let price = r.pointer("/offer/price").and_then(Value::as_f64);
                    DecorRow {
                        name: Some(s(r, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| {
                            format!("Room {}", r.get("id").map(|v| v.to_string()).unwrap_or_default())
                        }),
                        price: Some(price.map_or("-".into(), |p| format!("{p} a day"))),
                        ..DecorRow::default()
                    }
                })
                .collect(),
            _ => Vec::new(),
        }
    }
    fn side(&self, mode: dfo_ui_systems::decor::DecorMode, row: usize) -> Option<dfo_ui_systems::decor::DecorSide> {
        use dfo_ui_systems::decor::{decor_station_words, DecorMode, DecorSide};
        let p = self.placed.get(row).filter(|_| mode == DecorMode::Room)?;
        let on = |k: &str| p.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
        let station = p.get("station").and_then(Value::as_str).unwrap_or("alchemy");
        Some(DecorSide::Placed {
            light: on("light"),
            storage: on("storage"),
            own_item: on("item"),
            holds: p.get("items").and_then(Value::as_array).is_some_and(|l| !l.is_empty()),
            use_label: "Who may use: Me".into(),
            station: decor_station_words(&format!("{station} station"), 0, on("station"), false, false),
        })
    }
}

/// src/ui/familyPages.js over the kept `/v1/realm/lineages` answer: the family tree (systems/legacy/tree.js
/// `layoutTree`, dfo-tail's port) and each person's card name.
// CLIENT-DECIDES: the line shown is the one whose record names the played character (`people[].character`), else
// the first the account holds.
/// The Hall (familyPages.js `drawHallPage`) lists every line the account holds.
/// The cards, Play as, the mantle, the House page and the guide are netfeed_acct_family.rs (legacyHost.js's provider).
struct Family(Option<Value>, bool, Vec<Value>, family::Ctx);

impl Family {
    fn of(lines: Option<&[Value]>, e: &Value, ctx: family::Ctx) -> Self {
        let me = e.get("id").and_then(Value::as_str);
        let all = lines.unwrap_or_default();
        let mine = family::mine(all, me).and_then(|i| all[i].get("record")).cloned();
        let recs = all.iter().filter_map(|l| l.get("record")).cloned().collect();
        Family(mine, lines.is_some(), recs, ctx)
    }
    /// legacyHost.js `inFight()` beside the card's own refusal.
    fn fought(&self, a: Option<dfo_ui_social::family::CardAct>) -> Option<dfo_ui_social::family::CardAct> {
        a.map(|mut a| {
            if a.why.is_none() && self.3.in_fight {
                a.why = Some(family::FIGHT.into());
            }
            a
        })
    }
    fn person(&self, id: i64) -> Option<&Value> {
        let ps = self.0.as_ref()?.get("people")?.as_array()?;
        ps.iter().find(|p| p.get("id").and_then(Value::as_i64) == Some(id))
    }
}

impl dfo_ui_social::family::FamilyState for Family {
    fn tree(&self) -> Result<dfo_ui_social::family::Tree, dfo_ui_social::family::NoFamily> {
        use dfo_ui_social::family::{NoFamily, Plate, Tree};
        // noFamilyLine: online, a character the realm's lines hold no house for has none (`prov.online()`); before the
        // lines are read, the founding line
        let Some(f) = &self.0 else { return Err(if self.1 { NoFamily::Online } else { NoFamily::NotYet }) };
        let current = f.get("currentId").and_then(Value::as_i64).unwrap_or(-1);
        let l = dfo_tail::legacy::tree::layout_tree(f);
        let id = |v: &Value| v.as_i64().unwrap_or(-1);
        let ids = |v: &Value| v.as_array().into_iter().flatten().map(id).collect::<Vec<_>>();
        let arr = |k: &str| l.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        Ok(Tree {
            plates: arr("nodes")
                .iter()
                .map(|n| {
                    let pid = id(&n["id"]);
                    let p = self.person(pid);
                    Plate {
                        id: pid,
                        x: n["x"].as_f64().unwrap_or(0.0),
                        y: n["y"].as_f64().unwrap_or(0.0),
                        given: p.and_then(|p| p["given"].as_str()).unwrap_or("?").into(),
                        dead: p.is_some_and(|p| p.get("died").is_some_and(|d| !d.is_null())),
                        played: pid == current,
                    }
                })
                .collect(),
            couples: arr("couples").iter().map(|c| (id(&c["a"]), id(&c["b"]))).collect(),
            families: arr("families").iter().map(|f| (ids(&f["parents"]), ids(&f["children"]))).collect(),
            current,
        })
    }
    fn card(&self, id: i64) -> Vec<String> {
        match (&self.0, self.person(id)) {
            (Some(f), Some(p)) => family::card_lines(f, p),
            _ => Vec::new(),
        }
    }
    fn play(&self, id: i64) -> Option<dfo_ui_social::family::CardAct> {
        self.fought(family::play_act(self.0.as_ref()?, self.person(id)?))
    }
    fn mantle(&self, id: i64) -> Option<dfo_ui_social::family::CardAct> {
        self.fought(family::mantle_act(self.0.as_ref()?, self.person(id)?))
    }
    fn house(&self) -> Option<dfo_ui_social::family::HouseView> {
        let f = self.0.as_ref()?;
        let mut h = family::house_view(f);
        h.seat_here = family::seat_here(f, &self.3).map(|t| t["loc"].as_str().unwrap_or_default().to_string());
        // legacyHost.js inWorld: Family In World off hides the family, said so.
        // shortcut: livingWorld reads as on (the client keeps no uiPrefs; online is the enhanced lane, whose
        // default is on). Upgrade when the client keeps the player's prefs.
        if self.3.settings.get("familyInWorld") != Some(&Value::Bool(true)) {
            h.world_note =
                "Your family is hidden because \"Family In World\" is off in Project Legacy's settings.".into();
        }
        Some(h)
    }
    fn hall(&self) -> Vec<dfo_ui_social::family::HallRow> {
        self.2.iter().map(|f| hall_row(f, self.0.as_ref().and_then(|m| m.get("id")))).collect()
    }
    fn guide(&self) -> Vec<(String, String)> {
        let toll = self.3.settings.get("tollShare").and_then(Value::as_f64).unwrap_or(0.06);
        family::family_guide(self.0.as_ref().map(family::model_of), toll)
    }
}

/// familyPages.js `drawHallPage`'s row: `houseTitle` (yours marked), the model, generations (the blood's), remembered
/// and fallen (`fallenOfHouse`), then how it ended (on the provider's `date`) or who carries it (`currentOf`).
fn hall_row(f: &Value, playing: Option<&Value>) -> dfo_ui_social::family::HallRow {
    use dfo_ui_social::family::{hall_line, HallRow, Model};
    let people: Vec<&Value> = f.get("people").and_then(Value::as_array).into_iter().flatten().collect();
    let member = |p: &Value| p.get("kind").and_then(Value::as_str).unwrap_or("member") == "member";
    let gens = 1 + people
        .iter()
        .filter(|p| member(p))
        .map(|p| p.get("gen").and_then(Value::as_i64).unwrap_or(0))
        .max()
        .unwrap_or(0);
    let fallen = people
        .iter()
        .filter(|p| {
            p.get("died").is_some_and(|d| !d.is_null()) && p.get("kind").and_then(Value::as_str) == Some("member")
        })
        .count();
    let model =
        if f.get("model").and_then(Value::as_str) == Some("enduring") { Model::Enduring } else { Model::Bloodline };
    let word = dfo_tail::legacy::leaf::house_word(f.get("surname"));
    let title = if word.is_empty() { "The House".to_string() } else { format!("The House of {word}") };
    let yours = playing.is_some() && f.get("id") == playing;
    let end = if let Some(at) = f.get("ended").filter(|e| !e.is_null()) {
        at.as_f64().map_or("The line ended.".to_string(), |m| format!("The line ended on {}.", family::date_text(m)))
    } else {
        dfo_tail::legacy::family::current_of(f)
            .map(|h| format!("Carried by {}.", dfo_tail::legacy::family::person_name(h)))
            .unwrap_or_default()
    };
    HallRow {
        title: if yours { format!("{title} (yours)") } else { title },
        line: hall_line(model, gens.max(1) as u32, people.len() as u32, fallen as u32),
        end,
    }
}

/// src/ui/wyrdWindow.js over the festival as dfo-net last heard it (festivalClient.js `festivalState`,
/// `festivalFindsToday`, `festivalShut`) at the relay's clock `wall`.
// shortcut: the cards' lines are empty; upgrade when wareItem's long names reach the feed.
struct Wyrd {
    f: dfo_net::ui::inbound_acct::Festival,
    /// The account's wardrobe (festivalClient.js adoptWardrobe's source, readAccount).
    w: Option<Value>,
    wall: f64,
    /// The sky's minutes (world.js skyMinutes). // pkg-panels-open
    sky: f64,
}

impl dfo_ui_desk::wyrd::WyrdState for Wyrd {
    fn held(&self) -> dfo_ui_desk::wyrd::Held {
        dfo_ui_desk::wyrd::Held {
            cakes: self.f.cakes,
            wares: self.f.wares.clone(),
            given: self.f.given,
            taken: self.f.taken,
        }
    }
    /// festivalClient.js `festivalWardrobe()` (adoptWardrobe over readAccount's wardrobe).
    fn worn(&self) -> dfo_ui_desk::wyrd::Worn {
        let Some(w) = &self.w else { return dfo_ui_desk::wyrd::Worn::default() };
        let one = |k: &str| w.get(k).and_then(Value::as_str).map(str::to_string);
        dfo_ui_desk::wyrd::Worn {
            title: one("title"),
            aura: one("aura"),
            icon: one("icon"),
            titles: w
                .get("titles")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|t| t.as_str().map(str::to_string))
                .collect(),
        }
    }
    fn shut(&self) -> Option<String> {
        // festivalShut: outside its days, or the service said shut
        (!dfo_trades::festival::festival_open(self.wall) || self.f.open == Some(false)).then(|| "closed".into())
    }
    fn last_day(&self) -> String {
        dfo_trades::festival::words::last_day_text(dfo_trades::festival::festival_next(self.wall))
    }
    fn night(&self) -> bool {
        // witchesHost.js night: deadWalk(dayOfYearFromMinutes(floor(skyMinutes())), nowMs()) // pkg-panels-open
        dfo_trades::festival::dead_walk(dfo_magic::prices::day_of_year_from_minutes(self.sky.floor()), self.wall)
    }
    fn today(&self) -> Option<dfo_ui_desk::wyrd::Today> {
        let day = dfo_trades::festival::rest::utc_day(self.wall / 1000.0);
        let found = self.f.today.map(|t| if self.f.today_day == Some(day) { t } else { 0 });
        let max = dfo_trades::festival::FIND_CAKES_PER_DAY as i64;
        Some(dfo_ui_desk::wyrd::Today {
            found,
            max,
            full: self.f.full_day == Some(day) || found.unwrap_or(0) >= max,
            reset: String::new(),
        })
    }
    fn name(&self, kind: &str, key: &str) -> String {
        let named = match kind {
            "title" => dfo_ui_social::badge::TITLES.iter().find(|t| t.key == key).map(|t| t.text),
            "aura" => dfo_ui_social::badge::aura(key).map(|a| a.0),
            _ => dfo_ui_social::profile_icons::icon_text(key),
        };
        named.unwrap_or(key).into()
    }
    fn card_lines(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}

/// src/ui/firmamentWindow.js's model over the character's Firmament record (firmamentBook.js `state`): the sky
/// (dfo-powers' FIRM_NODES/FIRM_EDGES), the tree held, pathTo and refundTakes, the purses (pointsLeft).
/// The window's edits are kept by dfo-net (AcctBook::press, `firm_pending`); the summary is `summaryOf` (treeStats,
/// overCap, statDef's ring).
/// FIRM-STATUS (firmamentLive.js `firmamentStatus` over the committed tree, online) and Share's `buildCode`.
// The mentor's share is the player's `_mentor.powerScale` (mentorMode.js mentorPowerScale).
// shortcut: the search reads the sky's names and nothing else. The status knows no duel (sigil.js sigilDueling): the
// client runs no duel (the relay's `duel` frames have no reader). A pasted code is not loaded (the code is shown on the
// side panel; CLIENT-DECIDES: no clipboard). Upgrade when the client runs duels.
struct Firm {
    nodes: Vec<dfo_ui_world::firmament::FirmNode>,
    edges: Vec<dfo_ui_world::firmament::FirmEdge>,
    f: dfo_net::ui::inbound_acct::Firmament,
    /// The committed tree (`f.tree` is the pending one the window shows).
    committed: dfo_powers::firmament::Tree,
    said: Option<(String, bool)>,
    /// The combat stars' share while mentoring (1: not mentoring).
    mentor: f64,
}

impl Firm {
    fn of(f: &dfo_net::ui::inbound_acct::Firmament, pending: Option<&dfo_powers::firmament::Tree>) -> Self {
        use dfo_powers::firmament::tree::{sky, Kind, Ring};
        use dfo_ui_world::firmament::{FirmEdge, FirmNode, NodeKind};
        let nodes = sky()
            .nodes
            .iter()
            .map(|n| FirmNode {
                key: n.key.clone(),
                x: n.x,
                y: n.y,
                kind: match n.kind {
                    Kind::Start => NodeKind::Start,
                    Kind::Road => NodeKind::Road,
                    Kind::Small => NodeKind::Small,
                    Kind::Notable => NodeKind::Notable,
                    Kind::Keystone => NodeKind::Keystone,
                },
                life: n.ring == Ring::Life,
                name: n.name.into(),
            })
            .collect();
        let edges = sky()
            .edges
            .iter()
            .map(|e| FirmEdge { a: e.a.clone(), b: e.b.clone(), arc: e.arc.map(|a| (a.cx, a.cy, a.r)) })
            .collect();
        let mut shown = f.clone();
        if let Some(p) = pending {
            shown.tree = p.clone();
        }
        Firm { nodes, edges, f: shown, committed: f.tree.clone(), said: None, mentor: 1.0 }
    }
}

impl dfo_ui_world::firmament::FirmamentState for Firm {
    fn status(&self) -> Option<(String, bool)> {
        // firmamentStatus: read (a record answered), no birthsign accepted yet, mentoring (MENTOR2), else active
        Some(match self.committed.start {
            None => ("Your stars are off until you choose a birthsign and press Accept.".into(), false),
            Some(_) if self.mentor > 0.0 && self.mentor < 1.0 => {
                (dfo_sysa::mentor_text::firmament_mentoring_text(Some(self.mentor)), false)
            }
            Some(_) => ("Your accepted stars are active.".into(), true),
        })
    }
    fn build_code(&self) -> Option<String> {
        dfo_powers::firmament::law::build_code(&self.f.tree)
    }
    fn said(&self) -> Option<(String, bool)> {
        self.said.clone()
    }
    fn nodes(&self) -> &[dfo_ui_world::firmament::FirmNode] {
        &self.nodes
    }
    fn edges(&self) -> &[dfo_ui_world::firmament::FirmEdge] {
        &self.edges
    }
    fn held(&self, key: &str) -> bool {
        self.f.tree.start.as_deref() == Some(key) || self.f.tree.keys.iter().any(|k| k == key)
    }
    fn choosing_sign(&self) -> bool {
        self.f.tree.start.is_none()
    }
    fn sign_key(&self) -> Option<String> {
        self.f.tree.start.clone()
    }
    fn path_to(&self, key: &str) -> Vec<String> {
        dfo_powers::firmament::law::path_to(&self.f.tree, key)
    }
    fn refund_takes(&self, key: &str) -> Vec<String> {
        dfo_powers::firmament::law::refund_takes(&self.f.tree, key)
    }
    fn purse(&self) -> (i64, i64, i64, i64) {
        let left = dfo_powers::firmament::law::points_left(&self.f.tree.keys, self.f.stars, self.f.craft);
        (left.stars as i64, self.f.stars as i64, left.craft as i64, self.f.craft as i64)
    }
    fn changes(&self) -> usize {
        // the pending changes: stars added, stars removed, a new birthsign
        let (a, b) = (&self.f.tree, &self.committed);
        a.keys.iter().filter(|k| !b.keys.contains(k)).count()
            + b.keys.iter().filter(|k| !a.keys.contains(k)).count()
            + usize::from(a.start != b.start)
    }
    fn can_respec(&self) -> bool {
        // firmamentBook.js canRespec: a sky with something in it (the record's, not the window's)
        self.committed.start.is_some()
    }
    fn summary(
        &self,
    ) -> (String, String, Vec<dfo_ui_world::firmament::StatLine>, Vec<dfo_ui_world::firmament::StatLine>) {
        let sign = self
            .f
            .tree
            .start
            .as_deref()
            .and_then(|s| s.split('.').next())
            .and_then(dfo_powers::firmament::tree::sign_by_id);
        // firmamentWindow.js summaryOf: the capped sums by key, each in its ring, a channel over its budget marked
        use dfo_powers::firmament::law;
        use dfo_powers::firmament::tree::Ring;
        let held = law::tree_stats(&self.f.tree).stats;
        let over: Vec<String> = law::over_cap(&law::tree_parts(&self.f.tree).0).into_iter().map(|o| o.key).collect();
        let mut keys: Vec<(String, f64)> = held.iter().map(|(k, v)| (k.to_string(), v)).collect();
        keys.sort_by(|a, b| a.0.cmp(&b.0));
        let lines = |ring: Ring| {
            keys.iter()
                .filter(|(k, _)| law::stat_def(k).is_some_and(|d| d.kind == ring))
                .map(|(k, v)| dfo_ui_world::firmament::StatLine {
                    text: law::stat_words(k, *v),
                    neg: if k.ends_with("Taken") { *v > 0.0 } else { *v < 0.0 },
                    capped: over.contains(k),
                })
                .collect::<Vec<_>>()
        };
        (
            sign.map_or(String::new(), |s| s.name.into()),
            sign.map_or(String::new(), |s| s.lore.into()),
            lines(Ring::Combat),
            lines(Ring::Life),
        )
    }
    /// firmamentWindow.js `showTip`: the name (a small star by its ring), the kind and its sign, the stat lines, a
    /// keystone's line or a sign's lore, and what a press would do or why it cannot (`refusalOf`).
    fn tip(&self, key: &str) -> dfo_ui_world::firmament::Tip {
        use dfo_powers::firmament::{law, tree};
        use dfo_ui_world::firmament::{kind_words, StatLine, Tip};
        let Some(n) = self.nodes.iter().find(|n| n.key == key) else { return Tip::default() };
        let Some(d) = tree::firm_node(key) else { return Tip::default() };
        let start = d.kind == tree::Kind::Start;
        let life = d.ring == tree::Ring::Life;
        let name = match (d.kind, life) {
            (tree::Kind::Small, true) => "Minor craft star".to_string(),
            (tree::Kind::Small, false) => "Minor star".to_string(),
            _ => n.name.clone(),
        };
        let sign = tree::sign_by_id(d.sector);
        let mut kind = kind_words(n, key == "sp.start");
        if let (Some(sg), false) = (sign, start) {
            kind = format!("{kind} \u{b7} {}", sg.name);
        }
        let lines = d
            .stats
            .0
            .iter()
            .map(|(k, v)| {
                // statLines: a `...Taken` channel is a cost when it grows
                let neg = if k.ends_with("Taken") { *v > 0.0 } else { *v < 0.0 };
                StatLine { text: law::stat_words(k, *v), neg, capped: false }
            })
            .collect();
        let text = match (d.text, start) {
            (Some(t), _) => t.to_string(),
            (None, true) => sign.map_or("", |s| s.lore).to_string(),
            _ => String::new(),
        };
        let pending = &self.f.tree;
        let (stars, craft) = (self.f.stars, self.f.craft);
        let held = pending.start.as_deref() == Some(key) || pending.keys.iter().any(|k| k == key);
        let (foot, refused) = if held {
            if start {
                ("Your birthsign. Right-click to reset all stars and choose again.".to_string(), false)
            } else {
                let takes = law::refund_takes(pending, key);
                let paid = takes.iter().filter(|k| self.committed.keys.contains(k)).count() as f64;
                let silver =
                    if self.committed.start.is_some() { law::refund_silver(paid, Some(self.f.renown)) } else { 0.0 };
                let mut foot = match takes.len() {
                    0 | 1 => "Right-click to remove.".to_string(),
                    2 => "Right-click to remove it and the star that depends on it.".to_string(),
                    t => format!("Right-click to remove it and the {} stars that depend on it.", t - 1),
                };
                if silver > 0.0 {
                    foot += &format!(" Costs {silver} silver.");
                }
                (foot, false)
            }
        } else if let Some(why) = refusal_of(pending, key, stars, craft) {
            (why.words(), true)
        } else if start {
            ("Click to choose this birthsign.".to_string(), false)
        } else {
            let c = law::firm_cost_of(&law::path_to(pending, key));
            let pl = |n: f64, one: &str, many: &str| if n == 1.0 { one.to_string() } else { many.to_string() };
            let foot = if c.life == 0.0 {
                format!("Click to learn. Cost: {} {}.", c.combat, pl(c.combat, "Star", "Stars"))
            } else if c.combat == 0.0 {
                format!("Click to learn. Cost: {} {}, Craft points first.", c.life, pl(c.life, "point", "points"))
            } else {
                format!(
                    "Click to learn. Cost: {} {}, plus {} {} for craft stars, Craft points first.",
                    c.combat,
                    pl(c.combat, "Star", "Stars"),
                    c.life,
                    pl(c.life, "point", "points")
                )
            };
            (foot, false)
        };
        Tip { name, kind, lines, text, foot, refused }
    }
    fn matches(&self, query: &str) -> Vec<String> {
        let q = query.to_lowercase();
        if q.chars().count() < 2 {
            return Vec::new();
        }
        self.nodes.iter().filter(|n| n.name.to_lowercase().contains(&q)).map(|n| n.key.clone()).collect()
    }
}

thread_local! {
    /// MAPS.BSA, CLIMATE.PAK and POLITIC.PAK, read once (None: no ARENA2 here).
    static SCRY_MAPS: std::cell::RefCell<Option<Option<[Vec<u8>; 3]>>> = const { std::cell::RefCell::new(None) };
}

/// world.js `scryWhere`: the region the player stands in, its map table as lootScry.js `scryRows` reads it, and the
/// player's map pixel. None away from a map pixel or without the game's data.
fn scry_rows(world: &NetWorld) -> Option<(Vec<dfo_loot::scry::ScryRow>, (f64, f64))> {
    use dfo_intent::{Place, WorldSource};
    let (px, py) = match world.view().place.clone()? {
        Place::Exterior { px, py, .. } | Place::Dungeon { px, py, .. } => (px, py),
        _ => return None,
    };
    SCRY_MAPS.with(|m| {
        let mut m = m.borrow_mut();
        let bytes = m.get_or_insert_with(|| crate::places::maps_bytes(&dfo_assets::arena2_path()?).ok());
        let [a, b, c] = bytes.as_ref()?;
        let maps = dfo_assets::maps::MapsFile::new(a, b, c).ok()?;
        // BAY-OWN: MAPS.BSA's region table is the Bay's own data (scryWhere reads it the same way)
        let reg = maps.region(maps.region_index_at(px, py).max(0) as usize).ok()?;
        let rows = reg
            .map_table
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let (x, y) =
                    dfo_loot::scry::longitude_latitude_to_map_pixel(f64::from(row.longitude), f64::from(row.latitude));
                dfo_loot::scry::ScryRow {
                    map_id: f64::from(row.map_id),
                    discovered: row.discovered,
                    dungeon_type: f64::from(row.dungeon_type),
                    name: reg.map_names.get(i).cloned().unwrap_or_default(),
                    region_name: reg.name.clone(),
                    x,
                    y,
                }
            })
            .collect();
        Some((rows, (f64::from(px), f64::from(py))))
    })
}

/// src/ui/reforgeWindow.js `mountReforgeWindow` over inbound_acct's `reforge_model`: the Reforge's rows and the
/// picked piece's card, the Salvage's rows with SALVAGE EVERY MAGIC, the Imbue's rows.
/// renderCodex/renderImprint/renderScry and renderSockets' card (Set, Unset asked first, Extract).
// shortcut: see inbound_acct::reforge_model (Scry knows no map rows). The Codex reads the Gilded, the Legendaries and
// the Aetheric sets (codex_list).
struct Reforge(dfo_net::ui::inbound_acct::ReforgeModel, Option<(u64, bool, String)>);

/// The save with the places scried this session in its discovery store (`discovery.locations`, `discoveryKeyOf`).
fn with_scried(e: &Value, scried: &[(f64, String, String)]) -> Value {
    let mut e = e.clone();
    for (id, region, name) in scried {
        let key = dfo_rulesc::systems::discovery::discovery_key_of(*id);
        e["discovery"]["locations"][format!("{key}")] =
            serde_json::json!({ "regionName": region, "locationName": name });
    }
    e
}

/// reforgeWindow.js renderScry's press: lootScry.js `scryPlace` (the nearest hidden haunt of the family, put on the
/// map by discoverLocation), told to the window (`SCRIED`, else the refusal).
// shortcut: actKinds.js names no scry act, so the price is not taken and the place is marked on this client's map
// only (the player's discovered list and the window's store); upgrade when the realm takes a scry act.
fn scry_pressed(
    world: &mut NetWorld,
    m: &dfo_net::ui::inbound_acct::ReforgeModel,
    i: usize,
    at: Option<(&[dfo_loot::scry::ScryRow], (f64, f64))>,
) {
    use dfo_net::ui::inbound_acct::ForgeAsk;
    let Some(r) = m.scry.get(i) else { return };
    let scried = &world.acct.scried;
    let known = |id: f64| scried.iter().any(|s| s.0 == id);
    let place = at.filter(|_| r.why.is_none()).and_then(|(rows, at)| {
        dfo_loot::scry::nearest_hidden(rows, r.family, at, &known)
            .map(|p| (p.map_id, p.region_name.clone(), p.name.clone()))
    });
    let act = match &place {
        Some((_, _, name)) => serde_json::json!({ "f": r.words, "name": name }),
        None => serde_json::json!({ "why": r.why.unwrap_or("nowhere") }),
    };
    if let Some(p) = place {
        let key = dfo_rulesc::systems::discovery::discovery_key_of(p.0) as u32;
        if let Some(pl) = world.player_mut() {
            pl.discovered.get_or_insert_with(Vec::new).push(key);
        }
        world.acct.scried.push(p);
    }
    world.acct.forge_heard(ForgeAsk { kind: "scry", act, before: m.clone() }, None);
}

/// The words reforgeWindow.js `say`s once a press is answered: craftPresses' `after` on a yes (REFORGED, HONED,
/// SALVAGED, IMBUED, LIFTED, GEM_SET, GEM_SHATTERED, GEM_EXTRACTED, IMPRINTED, SCRIED), else the realm's words.
fn forge_words(
    ask: &dfo_net::ui::inbound_acct::ForgeAsk,
    now: &dfo_net::ui::inbound_acct::ReforgeModel,
    refused: Option<&str>,
) -> (bool, String) {
    use dfo_ui_systems::reforge::{done, reforge_refusal};
    if let Some(why) = refused {
        // wordsOf: words a player can read; a code reads as the realm's line (codeText)
        let words = why.len() <= 200 && why.trim().contains(' ');
        let text = match why {
            _ if words => why.to_string(),
            "timeout" => "The realm has not answered yet.".into(),
            "offline" | "busy" | "unkept" => "The realm did not answer. Try again in a moment.".into(),
            _ => "The Reforge will not take that.".into(),
        };
        return (false, text);
    }
    let m = &ask.before;
    let a = &ask.act;
    let u = a["u"].as_str().unwrap_or("");
    let x = a["x"].as_u64().map(|x| x as usize);
    let by = |rows: &[dfo_net::ui::inbound_acct::ForgeRow]| rows.iter().find(|r| r.uid == u).cloned();
    let name = |rows: &[dfo_net::ui::inbound_acct::ForgeRow]| by(rows).map(|r| r.name).unwrap_or_default();
    let line = |rows: &[dfo_net::ui::inbound_acct::ForgeRow]| {
        let l = x.and_then(|x| by(rows)?.lines.get(x).map(|l| l.0.clone()));
        l.unwrap_or_default()
    };
    let gem = |r: Option<dfo_net::ui::inbound_acct::ForgeRow>| {
        r.and_then(|r| r.gems.into_iter().find(|g| Some(g.at) == x)).map(|g| (g.gem, g.extract)).unwrap_or_default()
    };
    let text = match ask.kind {
        "reforge" => done::reforged(&name(&m.reforge), &line(&now.reforge)),
        "hone" => done::honed(&name(&m.reforge), &line(&now.reforge)),
        "imbue" => {
            let r = by(&m.imbue);
            let to = if r.as_ref().and_then(|r| r.to) == Some("rare") { "Rare" } else { "Magic" };
            done::imbued(&r.map(|r| r.name).unwrap_or_default(), to)
        }
        "curseLift" => done::lifted(&name(&m.lift)),
        "salvage" => {
            let us: Vec<&str> = a["u"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let rows: Vec<_> = m.salvage.iter().filter(|r| us.contains(&r.uid.as_str())).collect();
            let shards = rows.iter().map(|r| r.shards).sum::<f64>() as i64;
            match rows.as_slice() {
                [one] => done::salvaged(&one.name, shards),
                _ => done::salvaged_every(rows.len() as i64, shards),
            }
        }
        "gemSet" => {
            let r = by(&m.sockets);
            let g = a["g"].as_str().unwrap_or("");
            let words = r.as_ref().and_then(|r| {
                let c = r.choice_ids.iter().position(|id| id == g)?;
                r.choices.get(c).map(|c| c.0.clone())
            });
            done::gem_set(&r.map(|r| r.name).unwrap_or_default(), &words.unwrap_or_default())
        }
        "gemUnset" => done::gem_shattered(&name(&m.sockets), &gem(by(&m.sockets)).0),
        "gemExtract" => {
            let (g, price) = gem(by(&m.sockets));
            done::gem_extracted(&name(&m.sockets), &g, price as i64)
        }
        "imprint" => {
            let r = m.imprint.iter().find(|r| r.uid == u);
            let id = a["x"].as_str().unwrap_or("");
            let choice = r.and_then(|r| r.choices.get(r.choice_ids.iter().position(|c| c == id)?).map(|c| c.0.clone()));
            // the choice reads "<power> (of <record>) - <brief>"
            let choice = choice.unwrap_or_default();
            let head = choice.split(" - ").next().unwrap_or("");
            let (power, rec) = head.split_once(" (of ").unwrap_or((head, ""));
            done::imprinted(&r.map(|r| r.name.clone()).unwrap_or_default(), rec.trim_end_matches(')'), power)
        }
        "scry" => match a["name"].as_str() {
            Some(n) => done::scried(n, a["f"].as_str().unwrap_or("")),
            None => {
                let why = a["why"].as_str().unwrap_or("nowhere");
                return (false, reforge_refusal(why).to_string());
            }
        },
        _ => return (true, String::new()),
    };
    (true, text)
}

fn price_of(p: Option<(f64, f64)>) -> Option<dfo_ui_systems::reforge::Price> {
    p.map(|(s, g)| dfo_ui_systems::reforge::Price { shards: s as i64, gold: g as i64 })
}

impl dfo_ui_systems::reforge::ReforgeState for Reforge {
    fn told(&self) -> Option<(u64, bool, String)> {
        self.1.clone()
    }
    fn scry_kin(&self, codex_row: usize) -> Option<usize> {
        let kin = self.0.codex.get(codex_row)?.kin.as_deref()?;
        self.0.scry.iter().position(|r| r.family == kin)
    }
    fn purse(&self) -> dfo_ui_systems::reforge::Price {
        dfo_ui_systems::reforge::Price { shards: self.0.shards as i64, gold: self.0.gold.max(0.0).trunc() as i64 }
    }
    fn offers(&self, page: dfo_ui_systems::reforge::ReforgePage) -> Vec<dfo_ui_systems::reforge::Offer> {
        use dfo_ui_systems::reforge::{ask, reforge_price_text, shards_text, Offer, Press, ReforgePage};
        match page {
            ReforgePage::Reforge => self
                .0
                .reforge
                .iter()
                .map(|r| Offer {
                    name: r.name.clone(),
                    sub: r.tier.clone(),
                    price: reforge_price_text(price_of(r.price)),
                    press: None,
                })
                .collect(),
            ReforgePage::Salvage => self
                .0
                .salvage
                .iter()
                .map(|r| Offer {
                    name: r.name.clone(),
                    sub: r.tier.clone(),
                    price: if r.shards > 0.0 { shards_text(r.shards as i64) } else { "No shards".into() },
                    press: Some(Press {
                        verb: "Salvage".into(),
                        why: r.why.map(str::to_string),
                        price: None,
                        ask: Some((ask::break_it(&r.name, r.shards as i64), "Break it".into())),
                    }),
                })
                .collect(),
            // renderLift: the curse beside the tier, the price in gold (none for what no temple lifts)
            ReforgePage::Lift => self
                .0
                .lift
                .iter()
                .map(|r| {
                    let gold = r.price.map_or(0, |p| p.1 as i64);
                    Offer {
                        name: r.name.clone(),
                        sub: format!("{} · {}", r.tier, r.note),
                        price: if r.why == Some("damned") { "-".into() } else { format!("{gold} gold") },
                        press: Some(Press {
                            verb: "Lift".into(),
                            why: r.why.map(str::to_string),
                            price: price_of(r.price),
                            ask: None,
                        }),
                    }
                })
                .collect(),
            ReforgePage::Codex => self
                .0
                .codex
                .iter()
                .map(|r| match r.kind {
                    // the list's heads (the count line, each part's) and a set's pieces
                    "head" => Offer { name: r.group.clone(), ..Offer::default() },
                    "set" => Offer { sub: r.group.clone(), ..Offer::default() },
                    _ => Offer {
                        name: r.name.clone().unwrap_or_else(|| "Unfound".into()),
                        sub: match r.day {
                            Some(d) => format!("{} · found on day {d}", r.group),
                            None => format!("{} · {}", r.group, r.hint),
                        },
                        ..Offer::default()
                    },
                })
                .collect(),
            ReforgePage::Imprint => self
                .0
                .imprint
                .iter()
                .map(|r| Offer {
                    name: r.name.clone(),
                    sub: if r.now.is_empty() { r.tier.clone() } else { "Imprinted".into() },
                    price: reforge_price_text(Some(IMPRINT_PRICE)),
                    press: None,
                })
                .collect(),
            ReforgePage::Scry => self
                .0
                .scry
                .iter()
                .map(|r| Offer {
                    name: r.words.clone(),
                    sub: r.places.clone(),
                    price: reforge_price_text(Some(SCRY_PRICE)),
                    press: Some(Press {
                        verb: "Scry".into(),
                        why: r.why.map(str::to_string),
                        price: Some(SCRY_PRICE),
                        ask: None,
                    }),
                })
                .collect(),
            // renderSockets' list; the card holds Set, Unset and Extract
            ReforgePage::Sockets => self
                .0
                .sockets
                .iter()
                .map(|r| Offer { name: r.name.clone(), sub: format!("{} · {}", r.tier, r.note), ..Offer::default() })
                .collect(),
            ReforgePage::Imbue => self
                .0
                .imbue
                .iter()
                .map(|r| {
                    let to = if r.to == Some("rare") { "Rare" } else { "Magic" };
                    let tier = if r.tier.is_empty() { "Common" } else { &r.tier };
                    Offer {
                        name: r.name.clone(),
                        sub: format!("{tier} to {to}"),
                        price: reforge_price_text(price_of(r.price)),
                        press: Some(Press {
                            verb: "Imbue".into(),
                            why: r.why.map(str::to_string),
                            price: price_of(r.price),
                            ask: Some((ask::imbue(&r.name, to), "Imbue it".into())),
                        }),
                    }
                })
                .collect(),
        }
    }
    fn card(
        &self,
        page: dfo_ui_systems::reforge::ReforgePage,
        i: usize,
    ) -> Option<dfo_ui_systems::reforge::ReforgeCard> {
        use dfo_ui_systems::reforge::{hone_note, reforge_note, reforge_refusal, Press, ReforgeCard, ReforgePage};
        match page {
            ReforgePage::Sockets => return self.0.sockets.get(i).map(socket_card),
            ReforgePage::Imprint => return self.0.imprint.get(i).map(imprint_card),
            ReforgePage::Codex => {
                return self.0.codex.get(i).filter(|r| r.kind == "legendary" || r.kind == "gilded").map(codex_card)
            }
            _ => {}
        }
        let r = self.0.reforge.get(i).filter(|_| page == ReforgePage::Reforge)?;
        if !r.identified {
            return Some(ReforgeCard {
                title: r.name.clone(),
                lines: vec![(r.tier.clone(), None), ("Unidentified".into(), None)],
                notes: vec![reforge_refusal("unknown").into()],
            });
        }
        let press = |verb: &str, why: Option<&'static str>, p| Press {
            verb: verb.into(),
            why: why.map(str::to_string),
            price: price_of(p),
            ask: None,
        };
        let mut lines = vec![(r.tier.clone(), None)];
        let mut reforges = false;
        let mut hones = false;
        for (text, re, ho) in &r.lines {
            // the window holds one press a line: the Reforge's where the line takes one, else the Hone's
            reforges |= re.is_some();
            hones |= ho.is_some();
            let p = re.map(|w| press("Reforge", w, r.price)).or_else(|| ho.map(|w| press("Hone", w, r.hone)));
            lines.push((text.clone(), p));
        }
        let mut notes = Vec::new();
        if let (Some(p), true) = (price_of(r.price), reforges) {
            notes.push(reforge_note(p));
        }
        if let (Some(p), true) = (price_of(r.hone), hones) {
            notes.push(hone_note(p));
        }
        Some(ReforgeCard { title: r.name.clone(), lines, notes })
    }
    fn every_magic(&self) -> Option<(i64, i64)> {
        self.0.every_magic.map(|(n, s)| (n as i64, s as i64))
    }
}

const IMPRINT_PRICE: dfo_ui_systems::reforge::Price = dfo_ui_systems::reforge::Price {
    shards: dfo_loot::imprint::IMPRINT_PRICE_SHARDS as i64,
    gold: dfo_loot::imprint::IMPRINT_PRICE_GOLD as i64,
};
const SCRY_PRICE: dfo_ui_systems::reforge::Price = dfo_ui_systems::reforge::Price {
    shards: dfo_loot::scry::SCRY_PRICE_SHARDS as i64,
    gold: dfo_loot::scry::SCRY_PRICE_GOLD as i64,
};

/// reforgeWindow.js renderSockets' card: each set gem with Extract (its grade's gold) and Unset (asked first, it
/// shatters), then the empty sockets and the pack's gems with Set, and SOCKETS_NOTE.
fn socket_card(r: &dfo_net::ui::inbound_acct::ForgeRow) -> dfo_ui_systems::reforge::ReforgeCard {
    use dfo_ui_systems::reforge::{ask, Press, ReforgeCard, GEMS_NONE, SOCKETS_NOTE};
    let mut lines = vec![(r.tier.clone(), None)];
    for g in &r.gems {
        let gold = g.extract as i64;
        lines.push((
            g.line.clone(),
            Some(Press {
                verb: format!("Extract · {gold} gold"),
                why: g.extract_why.map(str::to_string),
                price: Some(dfo_ui_systems::reforge::Price { shards: 0, gold }),
                ask: None,
            }),
        ));
        lines.push((
            format!("Unset the {}", g.gem),
            Some(Press {
                verb: "Unset".into(),
                why: g.unset_why.map(str::to_string),
                price: None,
                ask: Some((ask::unset(&g.gem), "Shatter it".into())),
            }),
        ));
    }
    if r.empty > 0 {
        let said = if r.empty == 1 { "Socket: empty".to_string() } else { format!("Sockets: {} empty", r.empty) };
        lines.push((said, None));
        if r.choices.is_empty() {
            lines.push((GEMS_NONE.into(), None));
        }
        for (text, why) in &r.choices {
            let p = Press { verb: "Set".into(), why: why.map(str::to_string), price: None, ask: None };
            lines.push((text.clone(), Some(p)));
        }
    }
    ReforgeCard { title: r.name.clone(), lines, notes: vec![SOCKETS_NOTE.into()] }
}

/// reforgeWindow.js renderImprint's card: the imprint held (IMPRINT_ONCE), else the tier and each choice's Imprint.
fn imprint_card(r: &dfo_net::ui::inbound_acct::ImprintRow) -> dfo_ui_systems::reforge::ReforgeCard {
    use dfo_ui_systems::reforge::{reforge_price_text, Press, ReforgeCard, IMPRINT_NONE, IMPRINT_ONCE};
    if !r.now.is_empty() {
        return ReforgeCard {
            title: r.name.clone(),
            lines: vec![(r.now.clone(), None)],
            notes: vec![IMPRINT_ONCE.into()],
        };
    }
    let mut lines = vec![(r.tier.clone(), None)];
    if r.choices.is_empty() {
        lines.push((IMPRINT_NONE.into(), None));
    }
    for (text, why) in &r.choices {
        let p = Press { verb: "Imprint".into(), why: why.map(str::to_string), price: Some(IMPRINT_PRICE), ask: None };
        lines.push((text.clone(), Some(p)));
    }
    let note = format!("An imprint costs {}. {IMPRINT_ONCE}", reforge_price_text(Some(IMPRINT_PRICE)));
    ReforgeCard { title: r.name.clone(), lines, notes: vec![note] }
}

/// reforgeWindow.js renderCodex's card: the record's label and group, a found one's lines and its day, the hint.
fn codex_card(r: &dfo_net::ui::inbound_acct::CodexRow) -> dfo_ui_systems::reforge::ReforgeCard {
    use dfo_ui_systems::reforge::SCRY_FOR_KIN;
    let label = if r.kind == "gilded" { "Gilded" } else { "Legendary" };
    let mut lines = vec![(format!("{label} · {}", r.group), None)];
    match r.day {
        Some(d) => {
            lines.extend(r.lines.iter().map(|l| (l.clone(), None)));
            lines.push((format!("First found on day {d}"), None));
        }
        None => lines.push(("Not yet found".into(), None)),
    }
    // renderCodex: an unfound Legendary's family, to the scryers' page
    if r.kin.is_some() {
        let p = dfo_ui_systems::reforge::Press { verb: SCRY_FOR_KIN.into(), ..Default::default() };
        lines.push((SCRY_FOR_KIN.into(), Some(p)));
    }
    let title = r.name.clone().unwrap_or_else(|| "Unfound".into());
    dfo_ui_systems::reforge::ReforgeCard { title, lines, notes: vec![r.hint.clone()] }
}

/// The client's revenant book: src/systems/revenant/revenant.js's app-storage mirror (`dagger.revenant.<characterId>`,
/// `{ v: 1, list, lastDay }`), kept as `<config dir>/revenant/<characterId>.json`.
// CLIENT-DECIDES: one JSON file a character under the client's config folder stands for the JS's localStorage key; the
// save's own slot (`modData.Revenant`) is merged with it (mergeRevenants: the higher revision of each id) when the page
// is fed, and the merged book is written back, so a revenant the save forgot is still remembered (ensureMirror).
fn revenant_path(dir: &std::path::Path, character: &str) -> Option<std::path::PathBuf> {
    // the id is the save's own (characterId.js mintCharacterId); anything that could leave the folder is refused
    let ok = !character.is_empty() && character.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    ok.then(|| dir.join("revenant").join(format!("{character}.json")))
}

/// The book merged now (the save's list and the mirror's), written back when it moved.
fn revenant_book(
    e: &Value,
    own_minutes: Option<f64>,
    dir: Option<&std::path::Path>,
    sworn: Option<Vec<String>>,
    pick: Option<&str>,
) -> RevenantBook {
    use dfo_tail::revenant::record::{merge_revenants, sanitize_day};
    let slot = e.pointer("/modData/Revenant");
    let saved = slot.and_then(|s| s.get("list")).and_then(Value::as_array).cloned().unwrap_or_default();
    let path = dir.zip(e.get("characterId").and_then(Value::as_str)).and_then(|(d, c)| revenant_path(d, c));
    let mirror: Option<Value> =
        path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok());
    let kept = mirror.as_ref().and_then(|m| m.get("list")).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut list = merge_revenants(&saved, &kept, &|v| v.clone());
    if let Some(ids) = sworn {
        set_sworn_stars(&mut list, &ids, pick);
    }
    let day = |v: Option<&Value>| sanitize_day(v.and_then(|v| v.get("lastDay")));
    let last_day = match (day(slot), day(mirror.as_ref())) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let book = serde_json::json!({ "v": 1, "list": list, "lastDay": last_day });
    if let Some(p) = path.filter(|_| mirror.as_ref() != Some(&book)) {
        // a book that cannot be written is the save's alone (the JS's "storage full or gone")
        let _ = p.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&p, book.to_string());
    }
    let now = own_minutes.or_else(|| e.get("classicMinutes").and_then(Value::as_f64)).unwrap_or(0.0);
    RevenantBook { list, now, held: false, tactics: super::revenant_rows::tactics_on() }
}

/// revenantCompanions.js `setSwornStars(id, ids)` on the sworn revenant whose sky is open (`pick`): its stars as
/// `rvnHeldStars(ids, points)`, unless `swornStarsRefusal` (no companion) says no; `rev` one on so the book's copy wins
/// the merge (revenantCompanionUpdate).
// shortcut: the health rescale (rvnStatScale) and the standing body's strength are not applied; upgrade when the sworn
// body is the client's.
fn set_sworn_stars(list: &mut [Value], ids: &[String], pick: Option<&str>) {
    use dfo_ui_desk::sky::SkyState;
    let is = |r: &Value| {
        r.get("sworn") == Some(&Value::Bool(true))
            && pick.is_none_or(|p| r.get("id").and_then(Value::as_str) == Some(p))
    };
    let Some(r) = list.iter_mut().find(|r| is(r)) else { return };
    let sky = sky::RvnSky::of(r.clone());
    let set = sky.held(ids, sky.points());
    let Some(c) = r.get_mut("companion").and_then(Value::as_object_mut) else { return };
    c.insert("stars".into(), serde_json::json!(set));
    let rev = r.get("rev").and_then(Value::as_f64).unwrap_or(0.0);
    r["rev"] = serde_json::json!(rev + 1.0);
}

/// src/ui/revenant/revenantPage.js `drawRevenantsPage` over the book (revenant.js `revenantsFor`), each card's words
/// read off its record (revenant_rows). `held` is revenantHeld: online, Renown under the gate (or not yet known).
struct RevenantBook {
    list: Vec<Value>,
    now: f64,
    held: bool,
    tactics: bool,
}

impl dfo_ui_systems::revenant::RevenantsState for RevenantBook {
    fn revenants(&self) -> Vec<dfo_ui_systems::revenant::Revenant> {
        self.list
            .iter()
            .filter(|r| r.get("gone") != Some(&Value::Bool(true)))
            .map(|r| super::revenant_rows::card_of(r, self.now, self.held, self.tactics))
            .collect()
    }
    fn now(&self) -> f64 {
        self.now
    }
    fn held(&self) -> bool {
        self.held
    }
    fn on(&self) -> bool {
        true
    }
}

/// qlJournal.js `pieceStatWords`: a piece's damage or armor, its armor family, its hands and its weight, in one line;
/// '' for a piece with no template.
fn piece_stat_words(item: Option<&Value>) -> String {
    let Some(it) = item.filter(|v| v.get("templateIndex").is_some_and(|t| t.as_i64().is_some())) else {
        return String::new();
    };
    let Some(it) = dfo_items::Item::from_value(it) else { return String::new() };
    let rules = crate::itemart::rules();
    let hands = rules.item_hands_line(&it, false).map(|_| {
        if rules.item_hands(&it, false) == dfo_items::equip::Hands::Both {
            "Two-handed"
        } else {
            "One-handed"
        }
    });
    let family = match rules.item_armor_type_line(&it) {
        Some("Leather") => Some("Leather armor"),
        Some("Chain") => Some("Chain armor"),
        Some("Plate") => Some("Plate armor"),
        _ => None,
    };
    [
        rules.item_damage_line(&it).map(|d| format!("Damage {d}")),
        rules.item_armour_line(&it).map(|a| format!("Armor {a}")),
        family.map(str::to_string),
        hands.map(str::to_string),
        Some(format!("{} kg", rules.weight_string(&it))),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" \u{b7} ")
}

/// qlJournal.js `qlOfferDetail`'s lines: lootRarity.js `affixLine` for each of the piece's affixes, the empty left out.
fn piece_affix_lines(item: Option<&Value>) -> Vec<String> {
    let Some(v) = item else { return Vec::new() };
    let n = v.get("affixes").and_then(Value::as_array).map_or(0, Vec::len);
    let Some(it) = dfo_items::Item::from_value(v) else { return Vec::new() };
    let ladder = dfo_loot::rarity::Ladder::new(crate::itemart::rules());
    (0..n).map(|j| ladder.affix_line(&it, j)).filter(|l| !l.is_empty()).collect()
}

/// The region index of the place stood in, by the server's region name (REGION_NAMES, the world's regions 0..70);
/// none indoors.
fn region_here(world: &dfo_net::intent::NetWorld) -> Option<i64> {
    use dfo_intent::{Place, WorldSource};
    let v = world.view();
    let name = match v.place.as_ref()? {
        Place::Exterior { region, .. } | Place::Dungeon { region, .. } => region,
        _ => return None,
    };
    dfo_assets::maps::REGION_NAMES.iter().position(|n| n == name).map(|i| i as i64)
}

/// firmamentWindow.js `refusalOf`: why a star cannot be learned, or none.
fn refusal_of(
    tree: &dfo_powers::firmament::Tree,
    key: &str,
    stars: f64,
    craft: f64,
) -> Option<dfo_ui_world::firmament::Refusal> {
    use dfo_powers::firmament::{law, tree::firm_node, tree::Kind};
    use dfo_ui_world::firmament::Refusal;
    let Some(n) = firm_node(key) else { return Some(Refusal::Unknown) };
    let Some(start) = tree.start.as_deref() else {
        return (n.kind != Kind::Start).then_some(Refusal::SignFirst);
    };
    if n.kind == Kind::Start {
        return (key != start).then_some(Refusal::OtherSign);
    }
    if tree.keys.iter().any(|k| k == key) {
        return None;
    }
    let path = law::path_to(tree, key);
    if path.is_empty() {
        return Some(Refusal::NoPath);
    }
    let want: Vec<&str> = tree.keys.iter().map(String::as_str).chain(path.iter().map(String::as_str)).collect();
    if law::fits(&want, stars, craft) {
        return None;
    }
    let (c, left) = (law::firm_cost_of(&path), law::points_left(&tree.keys, stars, craft));
    Some(if c.combat > left.stars {
        Refusal::Stars { need: c.combat as i64, have: left.stars.max(0.0) as i64 }
    } else {
        Refusal::Points { need: (c.combat + c.life) as i64, have: (left.stars.max(0.0) + left.craft) as i64 }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_star_says_why_not() {
        use dfo_ui_world::firmament::Refusal;
        let empty = dfo_powers::firmament::Tree::default();
        assert_eq!(super::refusal_of(&empty, "nope", 0.0, 0.0), Some(Refusal::Unknown));
        let other = dfo_powers::firmament::tree::sky().nodes.iter().find(|n| n.key != "sp.start").unwrap();
        if other.kind != dfo_powers::firmament::tree::Kind::Start {
            assert_eq!(super::refusal_of(&empty, &other.key, 0.0, 0.0), Some(Refusal::SignFirst));
        }
        assert_eq!(super::refusal_of(&empty, "sp.start", 0.0, 0.0), None);
    }

    #[test]
    fn a_piece_says_what_it_is() {
        use serde_json::json;
        assert_eq!(super::piece_stat_words(Some(&json!({ "name": "x" }))), "");
        let w =
            super::piece_stat_words(Some(&json!({ "itemGroup": "Weapons", "templateIndex": 113, "stackCount": 1 })));
        assert!(w.ends_with(" kg"), "{w}");
        assert!(super::piece_affix_lines(Some(&json!({ "affixes": [] }))).is_empty());
    }

    use super::*;

    #[test]
    fn a_signature_spell_reads_in_the_spellbook_words() {
        let id = &dfo_magic::power::paths()[0].0;
        let lines = spell_lines(id);
        assert!(lines.len() >= 2, "{lines:?}");
        assert!(lines[1..].iter().all(|l| l.ends_with('.')), "{lines:?}");
    }

    #[test]
    fn a_forge_answer_is_told_once_worded() {
        use dfo_net::ui::inbound_acct::{ForgeAsk, ForgeRow, ReforgeModel};
        let row = ForgeRow { uid: "p1".into(), name: "Iron Sword".into(), shards: 3.0, ..ForgeRow::default() };
        let m = ReforgeModel { salvage: vec![row], ..ReforgeModel::default() };
        let ask = ForgeAsk { kind: "salvage", act: serde_json::json!({ "u": ["p1"] }), before: m.clone() };
        assert_eq!(forge_words(&ask, &m, None), (true, "Salvaged: Iron Sword, for 3 Welkynd Shards.".into()));
        assert!(!forge_words(&ask, &m, Some("busy")).0);
        let mut w = NetWorld::default();
        w.acct.forge_heard(ask, Some("You hold too little gold.".into()));
        let e = serde_json::json!({ "items": [] });
        let mut f = Feed::default();
        fill_acct(&mut f, &mut w, &PaneRows { entity: Some(&e), online: true, ..PaneRows::default() });
        assert_eq!(f.reforge.as_deref().unwrap().told(), Some((1, false, "You hold too little gold.".into())));
    }

    #[test]
    fn the_record_fills_the_account_windows() {
        let e = serde_json::json!({ "level": 7, "readyToLevelUp": true, "goldPieces": 300, "items": [] });
        let rows = PaneRows { entity: Some(&e), online: true, ..PaneRows::default() };
        let mut f = Feed::default();
        fill_acct(&mut f, &mut NetWorld::default(), &rows);
        let g = f.growth.as_deref().unwrap();
        assert_eq!((g.level().level, g.due(Section::Level)), (7, 1));
        assert!(f.wardrobe.as_deref().unwrap().pieces().is_empty());
        let (ships, rows) = f.bank.unwrap();
        assert!(ships && rows.len() == 2 && rows[0].text == "Price : 100000 gold");
    }

    #[test]
    fn growth_stands_each_skill_and_says_each_paths_passive() {
        let e = serde_json::json!({
            "level": 9, "goldPieces": 0, "skills": { "22": 100, "23": 40 },
            "career": { "primarySkills": [22], "majorSkills": [23], "minorSkills": [] },
        });
        let g = Growth::of(&e, None);
        let arcane = &g.specs.families[0];
        assert_eq!(arcane.skills.len(), 6);
        let destr = arcane.skills.iter().find(|s| s.value == 100).expect("a skill at 100");
        assert_eq!(destr.state, dfo_ui_systems::growth::SkillState::Ready);
        assert!(arcane.paths.iter().all(|p| !p.passive.0.is_empty() && !p.signature.name.is_empty()));
        assert!(g.specs.families[1].paths.iter().all(|p| p.pair.len() == 2 && !p.signature.spell));
        assert!(!g.specs.swap_out.is_empty() && !g.specs.swap_in.is_empty());
        use dfo_ui_systems::growth::GrowthState;
        let out = g.specs.swap_out[0].0;
        assert!(g.swap_pick(out, g.specs.swap_in[0].0).refusal.is_some(), "no gold for the swap");
    }

    #[test]
    fn the_skys_accept_writes_the_sworn_stars_one_revision_on() {
        let mut list = vec![serde_json::json!({ "id": "a", "sworn": true, "rev": 1, "companion": {} })];
        set_sworn_stars(&mut list, &["oath".to_string()], None);
        assert_eq!(list[0]["rev"], serde_json::json!(2.0));
        assert!(list[0].pointer("/companion/stars").and_then(Value::as_array).is_some_and(|a| !a.is_empty()));
    }

    #[test]
    fn the_hall_names_each_house_and_its_carrier() {
        let f = serde_json::json!({ "id": "f1", "surname": "Ashby", "model": "enduring", "currentId": 2, "people": [
            { "id": 1, "gen": 0, "given": "Old", "surname": "Ashby", "died": { "at": 1 }, "kind": "member" },
            { "id": 2, "gen": 1, "given": "Young", "surname": "Ashby" },
        ]});
        let r = hall_row(&f, Some(&serde_json::json!("f1")));
        assert!(r.title.ends_with("(yours)") && r.title.starts_with("The House of"));
        assert!(r.line.contains("2 generations, 2 remembered, 1 fallen"), "{}", r.line);
        assert!(r.end.starts_with("Carried by Young"), "{}", r.end);
    }

    /// wardrobeCatalogue.js `questlineOf` words a questline title's how live from its line (qlLines.js); the
    /// generator bakes those words, so each must still name its line's title.
    #[test]
    fn each_questline_title_says_its_line() {
        for (title, line) in catalogue::QUESTLINE_OF {
            let l = dfo_quest::questlines::lines::line_by_id(line).expect("a line");
            let e = catalogue::ENTRIES.iter().find(|e| e.kind == "title" && e.key == *title).expect("a title");
            assert!(e.how.contains(l.title), "{title}: {}", e.how);
        }
    }

    #[test]
    fn the_wardrobe_catalogue_reads_held_and_worn() {
        let w = serde_json::json!({ "titles": ["spirewalker"], "title": "spirewalker" });
        let titles = wardrobe_entries(WardrobeKind::Title, &w, 0.0);
        let s = titles.iter().find(|e| e.key == "spirewalker").unwrap();
        assert!(s.held && s.worn && s.src == "spire");
        assert!(titles.iter().filter(|e| e.key != "spirewalker").all(|e| !e.worn));
        assert!(!wardrobe_entries(WardrobeKind::Glyph, &w, 0.0).is_empty());
    }

    #[test]
    fn the_revenant_book_keeps_what_the_save_forgot() {
        use dfo_ui_systems::revenant::RevenantsState;
        let dir = std::env::temp_dir().join(format!("dfo-acct-rvn-{}", std::process::id()));
        let r = |id: &str, rev: i64| serde_json::json!({ "id": id, "rev": rev, "mobileType": 7, "given": "Grushnak", "epithet": "the Butcher", "rank": 2 });
        let save =
            serde_json::json!({ "characterId": "c1", "modData": { "Revenant": { "v": 1, "list": [r("a", 1)] } } });
        assert_eq!(revenant_book(&save, Some(5.0), Some(&dir), None, None).revenants().len(), 1);
        let later =
            serde_json::json!({ "characterId": "c1", "modData": { "Revenant": { "v": 1, "list": [r("b", 1)] } } });
        let book = revenant_book(&later, None, Some(&dir), None, None);
        assert_eq!(book.revenants().len(), 2, "the mirror keeps a");
        assert!(revenant_path(&dir, "../x").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
