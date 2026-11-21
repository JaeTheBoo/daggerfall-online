//! The windows a press on a room's person opens online, and their presses that stay on the client's side
//! (src/scenes/worldModes.js openStaticNpc's arms): a merchant's popup (GNRC01I0, its service Sell or Banking), a
//! smith's (REPR01I0), a guild hall's (GILD00I0), the coven's door, and talk. The popup's Talk opens the talk, its
//! Sell and Repair the trade window over the pack, a teller's Banking the bank's door.
//!
//! Every outcome is the server's: a trade's Confirm, a hall's service and a talk's topics are left in the tick's
//! intents for the world, which names them when it has no route.

use dfo_intent::{Intent, Shop, ShopAsk, ShopKind, Talk, Trade, TradeAsk, TradeKind};
use dfo_net::intent::NetWorld;
use dfo_society::guild_service_flow::NpcRoute;
use serde_json::Value;

use crate::hosts::interior::people::Met;

// pkg-winrows-talk
/// The talk a person opens on: their greeting, then legacyHost.js topicRows' rows for a resident.
fn talk_of(m: &Met) -> Talk {
    Talk {
        lines: m.greeting.clone(),
        options: m.topics.iter().map(|(_, l)| l.clone()).collect(),
        resident: m.resident.as_ref().map(|r| r.to_string()),
        topics: m.topics.iter().map(|(t, _)| t.clone()).collect(),
    }
}
// pkg-winrows-talk

/// shopRows.js `of(buildingType)`: the Portal Stone's row at every shop (isShop), the Wardrobe's at a Clothing Store,
/// an Armorer and a Weaponsmith (appearances.js isWardrobeShop). Their presses are the realm's and the overlay's.
fn shop_rows(building_type: f64) -> (Option<String>, Option<String>) {
    let shards = dfo_events::gate::spoils::PORTAL_STONE_SHARDS;
    let portal =
        dfo_realm::realism::variants::is_shop(building_type).then(|| format!("Portal Stone ({shards} shards)"));
    let wardrobe = WARDROBE_SHOPS.contains(&building_type).then(|| "Wardrobe".to_string());
    (portal, wardrobe)
}

/// appearances.js WARDROBE_SHOPS: ClothingStore, Armorer, WeaponSmith.
const WARDROBE_SHOPS: [f64; 3] = [6.0, 2.0, 13.0];

/// A hall service's window on the page: Some(trade mode) for a counter's (the trade window's mode,
/// worldModes.js openTradeWindow), Some(None) for Teleport's own window, None for one another host opens.
fn hall_service_mode(kind: &str) -> Option<Option<TradeKind>> {
    Some(match kind {
        "Identify" => Some(TradeKind::Identify),
        "Repair" => Some(TradeKind::Repair),
        "SellMagicItems" => Some(TradeKind::SellMagic),
        "BuyPotions" | "BuyMagicItems" => Some(TradeKind::Buy),
        "Teleport" => None,
        _ => return None,
    })
}

/// worldModes.js openGuildService's hooks: `member` (showsJoinButton inverted, over the save's memberships), the
/// service's shortcut letter (serviceShortcutButton's default key), the Mages Guild's Identify priest's Reforge row,
/// the Holy Order's Cure Disease priest's Lift row, and Heal Curse under any Cure Disease.
// shortcut: lootRarity.js lootRarityOn is taken as on, as hosts/gather/haul.rs takes it.
fn hall_of(kind: &str, service: String, guild_group: i64, save: Option<&Value>) -> ShopKind {
    use dfo_society::guild_service_flow::{service_shortcut_button, shows_join_button};
    use dfo_society::guilds::{GUILD_GROUP_HOLY_ORDER, GUILD_GROUP_MAGES_GUILD};
    let (memberships, _, _) = held_of(save);
    let key = service_shortcut_button(kind)
        .and_then(|b| dfo_ui_panes::shortcuts::SHORTCUT_TEXT.iter().find(|(n, _)| *n == b))
        .and_then(|(_, k)| k.chars().next());
    ShopKind::Hall {
        member: !shows_join_button(&memberships, guild_group),
        service,
        key,
        reforge: guild_group == GUILD_GROUP_MAGES_GUILD && kind == "Identify",
        lift: guild_group == GUILD_GROUP_HOLY_ORDER && kind == "CureDisease",
        heal_curse: kind == "CureDisease",
    }
}

/// A Words reader with no runtime strings: each label reads its English.
struct English;
impl dfo_society::guild_words::Words for English {}

/// The person last pressed, whose popup's presses this answers.
#[derive(Default)]
pub struct Counter {
    met: Option<Met>,
    /// pkg-dungeon: the building services used since the last take (gsPlaceUses.js placeUsed), for the vitals host.
    pub places_used: Vec<f64>,
    /// pkg-dungeon: the picked character's save (driver.entity): its memberships, reputation and game minutes.
    pub held: Option<serde_json::Value>,
    /// The open hall's service kind (guildServices.js npcServiceKind), for its press.
    hall_kind: Option<&'static str>,
    /// The hall service's flow under way (guildServiceWindows.js), its question's id the prompt's.
    flow: Option<(u32, Flow)>,
    flows_asked: u32,
    /// The summoning's `q` as the quest machine answered it (online/coven.rs), for the Yes it was asked for.
    pub summon_q: Option<i64>,
    /// pkg-dungeon: the open tavern's drink rows (worldModes.js openTavern), the talk's options in order.
    tavern: Option<Vec<dfo_travel::tavern::MenuRow>>,
    /// pkg-dungeon: the character's survival record as the drinks write it (tavernMenu.js tavernDrink).
    survival: dfo_travel::survival::Survival,
}

impl Counter {
    /// A press on a person: their route's window, over whatever the last person opened.
    pub fn met(&mut self, world: &mut NetWorld, m: Met) {
        self.leave(world);
        let (portal, wardrobe) = shop_rows(m.building_type as f64);
        let shop = |kind| Some(Shop { kind, portal: portal.clone(), wardrobe: wardrobe.clone() });
        let (popup, talk) = match &m.route {
            NpcRoute::Merchant { service: "repair" } => (shop(ShopKind::Repair), false),
            NpcRoute::Merchant { service: "sell" } => (shop(ShopKind::Merchant { service: "Sell".into() }), false),
            NpcRoute::Merchant { service: "banking" } => {
                (shop(ShopKind::Merchant { service: "Banking".into() }), false)
            }
            NpcRoute::GuildService { .. } => {
                // pkg-dungeon: guildServiceFlow.js onPushEffects on entering the service window: a member's free heal
                // or recharge restores the pools and says the place used to the vitals host
                self.places_used
                    .extend(push_effects(world, m.npc_faction, self.held.as_ref()).into_iter().map(|c| c as f64));
                let kind = dfo_society::guild_services::npc_service_kind(m.npc_faction).unwrap_or("Training");
                self.hall_kind = Some(kind);
                let service = dfo_society::guild_service_flow::service_label(kind, &English);
                let guild_group = match m.route {
                    NpcRoute::GuildService { guild_group, .. } => guild_group,
                    _ => unreachable!(),
                };
                let hall = hall_of(kind, service, guild_group, self.held.as_ref());
                (shop(hall), false)
            }
            NpcRoute::WitchesCoven => {
                world.set_door(Some(crate::panels::PanelId::Coven.name().into()));
                (None, false)
            }
            // worldModes.js openStaticNpc `route.service === 'tavern' && openTavern(pn)`: the tavern's window at its
            // door (screens/mounted/doors.rs, src/ui/tavernWindow.js); its rooms and meals are the server's.
            NpcRoute::Merchant { service: "tavern" } => {
                world.set_door(Some(crate::screens::mounted::doors::TAVERN_DOOR.into()));
                // pkg-dungeon: tavernMenu.js's drink rows, the talk's options once Talk is pressed
                self.tavern = Some(tavern_rows(world.sky_minutes(), &m));
                (None, false)
            }
            NpcRoute::Merchant { .. } | NpcRoute::Talk { .. } => (None, true),
        };
        if let Some(p) = world.player_mut() {
            p.shop = popup;
            p.talk = talk.then(|| talk_of(&m));
        }
        self.met = Some(m);
    }

    /// The player left the room: every window a person opened closes.
    pub fn leave(&mut self, world: &mut NetWorld) {
        self.tavern = None;
        self.hall_kind = None;
        self.flow = None;
        if self.met.take().is_none() {
            return;
        }
        if let Some(p) = world.player_mut() {
            p.items.append(&mut p.trade.take().map(|t| t.remote).unwrap_or_default());
            (p.shop, p.talk) = (None, None);
        }
        world.set_door(None);
    }

    /// The door a hall's service opens on this client (SERVICE_DESTINATION's windows the client draws), or None for a
    /// service the server answers.
    fn hall_door(service: &str) -> Option<&'static str> {
        match dfo_society::guild_service_flow::service_destination(service)? {
            "guildServiceDaedraSummoning" => Some(crate::screens::mounted::DAEDRA_DOOR),
            "guildServiceSpellMaker" => Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR),
            _ => None,
        }
    }

    /// The tick's presses this answers taken out; the rest for the world.
    #[cfg(test)]
    pub fn answer(&mut self, world: &mut NetWorld, intents: &[Intent]) -> Vec<Intent> {
        self.answer_on(world, intents, None)
    }

    /// As [`Counter::answer`], with the character's save: a sale prices its basket and, confirmed, takes the pieces
    /// and pays on the save (worldModes.js commitTrade's Sell arm; the realm's checkpoint carries it, no act of its own).
    pub fn answer_on(&mut self, world: &mut NetWorld, intents: &[Intent], mut save: Option<&mut Value>) -> Vec<Intent> {
        let mut rest = Vec::new();
        for i in intents {
            if let Some(out) = self.flow_step(world, i, save.as_deref_mut()) {
                rest.extend(out);
                continue;
            }
            if let Some(act) = self.repair(world, i, save.as_deref_mut()) {
                rest.extend(act);
                continue;
            }
            if !self.take(world, i) && !sell(world, i, save.as_deref_mut()) {
                rest.push(i.clone());
            }
        }
        let skills = world_skills(world);
        let quality =
            self.met.as_ref().map_or(SHOP_QUALITY, |m| if m.quality > 0.0 { m.quality } else { SHOP_QUALITY });
        let priced = |m: &TradeKind| matches!(m, TradeKind::Sell | TradeKind::Repair | TradeKind::Identify);
        if let Some(t) = world.player_mut().and_then(|p| p.trade.as_mut()).filter(|t| priced(&t.mode)) {
            if let Some(save) = save.as_deref() {
                t.cost = trade_price(save, &t.remote, skills, &t.mode, quality);
            }
        }
        rest
    }

    fn take(&mut self, world: &mut NetWorld, i: &Intent) -> bool {
        if let (Intent::TalkPick(n), Some(rows)) = (i, &self.tavern) {
            let Some(row) = rows.get(usize::from(*n)).cloned() else { return true };
            let gold = world.player_mut().map_or(0, |p| p.gold);
            // tavernWindow.js onPick: the purse too light refuses (record 454) before anything is poured
            let line = if (gold as f64) < row.price {
                dfo_economy::trade_modes::SERVICE_POOR_TEXT
            } else {
                // court.js:deductGold on the page's purse, as the JS pays a drink: no realm act carries it.
                // CLIENT-DECIDES: the drink's price comes off the page's purse; the realm's record of the purse is
                // the server's, and the JS sends it nothing for a drink.
                if let Some(p) = world.player_mut() {
                    p.gold -= row.price.max(0.0) as i64;
                }
                self.drink(row.strength.unwrap_or(f64::NAN))
            };
            if let Some(t) = world.player_mut().and_then(|p| p.talk.as_mut()) {
                t.lines = vec![line.into()];
            }
            return true;
        }
        if matches!(i, Intent::Goodbye) {
            self.tavern = None;
        }
        let Some(m) = &self.met else { return false };
        let banking = m.route == NpcRoute::Merchant { service: "banking" };
        let hall_mode = self.hall_kind.and_then(hall_service_mode);
        let service = dfo_society::guild_services::npc_service_kind(m.npc_faction).unwrap_or("");
        let opened = talk_of(m);
        let Some(p) = world.player_mut() else { return false };
        let trade = |mode| Some(Trade { mode, ..Trade::default() });
        match i {
            Intent::Shop(ShopAsk::Exit) if p.shop.is_some() => p.shop = None,
            Intent::Shop(ShopAsk::Talk) if p.shop.is_some() => {
                p.shop = None;
                p.talk = Some(opened);
            }
            // guildServiceWindows.js's flows a hall's Service opens on the page: the counter's trade modes and the
            // Teleport window; the makers, the Roll and the summoning are their own hosts' (open_doors.rs, prof_rows.rs)
            Intent::Shop(ShopAsk::Service) if hall_mode.is_some() => {
                p.shop = None;
                match hall_mode {
                    Some(Some(mode)) => p.trade = trade(mode),
                    _ => world.set_door(Some(crate::panels::PanelId::Teleport.name().into())),
                }
            }
            // worldModes.js openGuildService's destinations: the hall's Summon is the daedra's window
            // (guildServiceDaedraSummoning), its Make Spells the spell maker (guildServiceSpellMaker)
            Intent::Shop(ShopAsk::Service)
                if matches!(p.shop.as_ref().map(|s| &s.kind), Some(ShopKind::Hall { .. }))
                    && Self::hall_door(service).is_some() =>
            {
                p.shop = None;
                world.set_door(Self::hall_door(service).map(str::to_string));
            }
            // pkg-worldhosts-passes: the coven's Talk (covenWindow.js onTalk: popupTalkToStaticNpc), its popup shut
            Intent::Ui(a) if a.screen == "coven" && a.verb == "talk" && m.route == NpcRoute::WitchesCoven => {
                world.set_door(None);
                if let Some(p) = world.player_mut() {
                    p.talk = Some(opened);
                }
            }
            // pkg-worldhosts-passes end
            Intent::Shop(ShopAsk::Service) if banking => {
                p.shop = None;
                // pkg-worldhosts-passes: Banking is the bank's ledger (DaggerfallBankingWindow); its Buy Ship and Buy
                // House open the purchase window
                world.set_door(Some(crate::panels::PanelId::BankLedger.name().into()));
            }
            Intent::Shop(ShopAsk::Service | ShopAsk::Sell)
                if matches!(p.shop.as_ref().map(|s| &s.kind), Some(ShopKind::Merchant { .. } | ShopKind::Repair)) =>
            {
                (p.shop, p.trade) = (None, trade(TradeKind::Sell));
            }
            Intent::Shop(ShopAsk::Repair) if p.shop.as_ref().is_some_and(|s| s.kind == ShopKind::Repair) => {
                (p.shop, p.trade) = (None, trade(TradeKind::Repair));
            }
            Intent::Goodbye if p.talk.is_some() => p.talk = None,
            // tavernWindow.js: Exit closes the tavern's window; Talk closes it and talks (DaggerfallTavernWindow
            // TalkButton_OnMouseClick). Room and Food are the realm's.
            Intent::Ui(u) if u.screen == "tavern" && u.verb == "exit" => world.set_door(None),
            Intent::Ui(u) if u.screen == "tavern" && u.verb == "talk" => {
                let options = self.tavern.iter().flatten().map(|r| r.text.clone()).collect();
                p.talk = Some(Talk { lines: opened.lines.clone(), options, ..Talk::default() });
                world.set_door(None);
            }
            // the basket is staged on the client's side; its price and the deal are the server's
            Intent::Trade(TradeAsk::Pick { item, remote }) if p.trade.is_some() => {
                let t = p.trade.as_mut().unwrap();
                let (from, to) = if *remote { (&mut t.remote, &mut p.items) } else { (&mut p.items, &mut t.remote) };
                if let Some(at) = from.iter().position(|x| x.id == *item) {
                    to.push(from.remove(at));
                }
            }
            Intent::Trade(TradeAsk::Clear) if p.trade.is_some() => {
                p.items.append(&mut p.trade.as_mut().unwrap().remote);
            }
            Intent::Trade(TradeAsk::Close) if p.trade.is_some() => {
                p.items.append(&mut p.trade.take().unwrap().remote);
            }
            _ => return false,
        }
        true
    }
}

// pkg-winrows-towntalk2
impl Counter {
    /// The person whose talk is open, unless it pours a tavern's drinks.
    pub fn talk_met(&self) -> Option<&Met> {
        self.met.as_ref().filter(|_| self.tavern.is_none())
    }
}
// pkg-winrows-towntalk2 end

impl Counter {
    /// pkg-dungeon: a drink poured (tavernWindow.js onPick): tavernDrink, then tavernRefresh's place used when it gives.
    /// CLIENT-DECIDES: the client writes the thirst and the drunk counter; the vitals host carries the pools.
    fn drink(&mut self, strength: f64) -> &'static str {
        let endurance = self.held.as_ref().and_then(|s| s.pointer("/stats/endurance")).and_then(|v| v.as_f64());
        let r = dfo_travel::tavern::tavern_drink(&mut self.survival, strength, endurance.unwrap_or(50.0), None);
        if r.fatigue.is_some_and(|f| f > 0.0) || r.magicka.is_some_and(|m| m > 0.0) {
            self.places_used.push(GS_VIT_PLACE_DRINK);
        }
        r.text
    }
}

/// gsPlaceUses.js GS_VIT_PLACES.drink.
const GS_VIT_PLACE_DRINK: f64 = 2.0;

/// pkg-dungeon: tavernMenu.js:tavernMenu's drink rows, priced online, keyed by the room's region, climate and quality
/// (worldModes.js:openTavern's regionIndex, climateIndex and quality). The calendar and the hour are the world's sky
/// (tavernWindow.js `worldNow`), not the character's own clock.
fn tavern_rows(sky: f64, m: &Met) -> Vec<dfo_travel::tavern::MenuRow> {
    let minutes = if sky.is_finite() { sky } else { 0.0 };
    let hour = (((minutes % 1440.0) + 1440.0) % 1440.0 / 60.0).trunc();
    let menu = dfo_travel::tavern::tavern_menu(m.climate, m.region, m.quality, hour, Some(minutes), true);
    menu.rows.into_iter().filter(|r| r.kind == dfo_travel::tavern::RowKind::Drink).collect()
}

/// pkg-dungeon: guildMemberships, factionRep and ownDate (guildActs.js:ownDate, from `lastGameMinutes`) of a save.
fn held_of(
    save: Option<&serde_json::Value>,
) -> (dfo_society::guilds::Memberships, dfo_sheet::faction::FactionRep, dfo_society::guild_rank::GameDate) {
    use dfo_society::guilds::Membership;
    let mut memberships = dfo_society::guilds::Memberships::new();
    let mut store = dfo_sheet::faction::FactionRep::default();
    let field = |k: &str| save.and_then(|s| s.get(k));
    for (k, m) in field("guildMemberships").and_then(|v| v.as_object()).into_iter().flatten() {
        let (Ok(group), Some(guild)) = (k.parse::<i64>(), m.get("guild").and_then(|g| g.as_str())) else { continue };
        let num = |f: &str| m.get(f).and_then(|v| v.as_f64());
        memberships.insert(
            group,
            Membership {
                guild: guild.to_string(),
                rank: num("rank").unwrap_or(0.0) as i64,
                last_rank_change: num("lastRankChange").unwrap_or(f64::NAN),
                probation: m.get("probation").and_then(|v| v.as_bool()).unwrap_or(false),
            },
        );
    }
    for (k, f) in field("factionRep").and_then(|r| r.get("dict")).and_then(|d| d.as_object()).into_iter().flatten() {
        let (Ok(id), Ok(f)) = (k.parse::<i64>(), serde_json::from_value(f.clone())) else { continue };
        store.dict.insert(id, f);
    }
    let minutes = field("lastGameMinutes").and_then(|v| v.as_f64()).filter(|m| m.is_finite()).unwrap_or(0.0);
    let d = dfo_travel::clock::date_from_classic_minutes(minutes.floor());
    (memberships, store, dfo_society::guild_rank::GameDate { year: d.year, month: d.month, day: d.day })
}

/// pkg-dungeon: `onPushEffects` over the page's pools for the guild of `faction`: the places it used.
// shortcut: the save as it was entered; a review's rank change rides the server's answer, not this copy.
fn push_effects(world: &mut NetWorld, faction: i64, save: Option<&serde_json::Value>) -> Vec<i64> {
    use dfo_society::guild_service_flow::{on_push_effects, Vitals};
    use dfo_society::guild_services::{free_healing, free_magicka_recharge};
    let Some(guild) = dfo_society::guilds::guild_of_faction(faction, false, None) else { return Vec::new() };
    let (mut memberships, store, date) = held_of(save);
    let m = dfo_society::guilds::membership_of(&memberships, &guild);
    let (heal, recharge) = (free_healing(&guild, m), free_magicka_recharge(&guild, m, false));
    let hud = dfo_intent::WorldSource::view(world).hud;
    let mut v = Vitals {
        health: f64::from(hud.health.0),
        max_health: f64::from(hud.health.1),
        magicka: f64::from(hud.magicka.0),
        max_magicka: f64::from(hud.magicka.1),
    };
    let mut ctx = dfo_society::guilds::ReviewCtx::default();
    let skill = |_: i64| 0.0;
    let out =
        on_push_effects(&mut v, &[], None, &skill, &guild, &mut memberships, &store, date, heal, recharge, &mut ctx);
    out.places_used
}

/// The haggle's two skills from the sheet: Mercantile and Personality (`calculateTradePrice`'s skills).
fn world_skills(world: &mut NetWorld) -> dfo_economy::trade_modes::Skills {
    let Some(p) = world.player_mut() else { return Default::default() };
    let mercantile = p.skills.iter().find(|s| s.name == "Mercantile").map_or(0.0, |s| s.value as f64);
    dfo_economy::trade_modes::Skills { mercantile, personality: p.stats[5].0 as f64 }
}

/// The counter's quality where the room's own is not known (shopStock.js's average shop).
const SHOP_QUALITY: f64 = 10.0;

/// The basket's price (shopStock.js tradeCost of the mode, then calculateTradePrice, online): a sale's selling, a
/// repair's buying.
fn trade_price(
    save: &Value,
    staged: &[dfo_intent::Item],
    skills: dfo_economy::trade_modes::Skills,
    mode: &TradeKind,
    quality: f64,
) -> i64 {
    use dfo_economy::trade_modes::{calculate_trade_price, CostOptions, Counter as Shop};
    let items: Vec<dfo_items::Item> =
        save_items(save, staged).into_iter().filter_map(|(_, v)| dfo_items::Item::from_value(v)).collect();
    if items.is_empty() {
        return 0;
    }
    let shop = Shop { rules: crate::itemart::rules(), online: true, condition_prices: false, wagon_wear_prices: false };
    let o = CostOptions {
        quality,
        price_adjustment: None,
        holiday: 0.0,
        guild: None,
        reduced_repair_cost: None,
        reduced_identify_cost: None,
        using_identify_spell: false,
        is_being_repaired: None,
    };
    let selling = *mode == TradeKind::Sell;
    let name = match mode {
        TradeKind::Sell => "Sell",
        TradeKind::Identify => "Identify",
        _ => "Repair",
    };
    let cost = shop.trade_cost(name, &items, &o).cost;
    // tradeActs.js serviceFloor: an identification's cost is its price; a sale and a repair haggle
    if *mode == TradeKind::Identify {
        return cost as i64;
    }
    calculate_trade_price(cost, quality, skills, selling, true) as i64
}

/// The save's records of the staged pieces, with their places in `items`.
fn save_items<'a>(save: &'a Value, staged: &[dfo_intent::Item]) -> Vec<(usize, &'a Value)> {
    let all = save["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let id_of = |i: usize, v: &Value| v.get("id").and_then(Value::as_f64).map_or(i as u64, |n| n as u64);
    all.iter().enumerate().filter(|(i, v)| staged.iter().any(|s| s.id == id_of(*i, v))).collect()
}

/// A sale confirmed: the staged pieces leave the save and the price joins its purse. Whether `i` was that.
fn sell(world: &mut NetWorld, i: &Intent, save: Option<&mut Value>) -> bool {
    let Intent::Trade(TradeAsk::Confirm) = i else { return false };
    let Some(save) = save else { return false };
    let Some(p) = world.player_mut() else { return false };
    let Some(t) = p.trade.as_mut().filter(|t| t.mode == TradeKind::Sell && !t.remote.is_empty()) else { return false };
    let gone: Vec<usize> = save_items(save, &t.remote).into_iter().map(|(n, _)| n).collect();
    let price = t.cost.max(0);
    if let Some(items) = save["items"].as_array_mut() {
        for n in gone.into_iter().rev() {
            items.remove(n);
        }
    }
    let gold = save["goldPieces"].as_f64().unwrap_or(0.0) + price as f64;
    save["goldPieces"] = serde_json::json!(gold);
    (t.remote, t.cost) = (Vec::new(), 0);
    p.gold = gold as i64;
    true
}

impl Counter {
    /// A repair confirmed (worldModes.js commitTrade's Repair arm; counterServiceAsk.js askService): the realm's
    /// `repair` act asked over the pieces' uids and the price (tradeActs.js serviceRule judges it), and the page's
    /// half laid on the save: the price off the purse, then InstantRepairs' repairWhole, or the smith's queue
    /// (repairService.js leaveForRepair, updateRepairTimes) with the pieces left at the counter. Answers the act's
    /// intent, or None when `i` was not that confirm.
    // CLIENT-DECIDES: the half is laid as the act is asked; the home's answer is the save's last word.
    fn repair(&mut self, world: &mut NetWorld, i: &Intent, save: Option<&mut Value>) -> Option<Vec<Intent>> {
        let Intent::Trade(TradeAsk::Confirm) = i else { return None };
        let save = save?;
        let now = world.sky_minutes();
        let p = world.player_mut()?;
        let t = p
            .trade
            .as_mut()
            .filter(|t| matches!(t.mode, TradeKind::Repair | TradeKind::Identify) && !t.remote.is_empty())?;
        let identify = t.mode == TradeKind::Identify;
        let price = t.cost.max(0);
        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
        if (gold as i64) < price {
            p.items.append(&mut t.remote);
            return Some(Vec::new());
        }
        let staged: Vec<usize> = save_items(save, &t.remote).into_iter().map(|(n, _)| n).collect();
        let uids: Vec<Value> = staged.iter().filter_map(|&n| save["items"][n].get("uid").cloned()).collect();
        save["goldPieces"] = serde_json::json!(gold - price as f64);
        let instant = identify
            || crate::store::Store::open(crate::store::config_dir().as_deref()).get("Controls/InstantRepairs", "True")
                == "True";
        if identify {
            if let Some(items) = save["items"].as_array_mut() {
                for &n in &staged {
                    items[n]["isIdentified"] = Value::Bool(true);
                }
            }
            p.items.append(&mut t.remote);
        } else if instant {
            if let Some(items) = save["items"].as_array_mut() {
                for &n in &staged {
                    let max = items[n]["maxCondition"].clone();
                    if max.is_number() {
                        items[n]["currentCondition"] = max;
                    }
                }
            }
            p.items.append(&mut t.remote);
        } else {
            let key = self.met.as_ref().and_then(|m| m.building_key).unwrap_or(0);
            leave_for_repair(save, &staged, now.floor(), key);
            t.remote.clear();
        }
        t.cost = 0;
        p.gold = (gold as i64) - price;
        let a = serde_json::json!({ "u": uids, "g": price });
        let ask = dfo_intent::UiAsk {
            screen: dfo_net::realm_acts::REALM_ACT_SCREEN.into(),
            verb: if identify { "identify" } else { "repair" }.into(),
            args: vec![a.to_string()],
        };
        Some(vec![Intent::Ui(ask)])
    }
}

/// repairService.js calculateItemRepairTime: a thousandth of a day per point of damage, a day at least.
fn repair_time(condition: f64, max: f64) -> f64 {
    ((max - condition) * MINUTES_PER_DAY / 1000.0).trunc().max(MINUTES_PER_DAY)
}
const MINUTES_PER_DAY: f64 = 1440.0;

/// repairService.js leaveForRepair and updateRepairTimes(commit) over this smith's jobs: the staged pieces leave the
/// pack for the save's `otherItems` with their ticket; the jobs not yet done at `building_key` share the queue, the
/// longest stretched by half the rest, and a job already left never shortens.
// shortcut: the ticket carries no mapId (stampLayout), so a ticket matches its smith by building key alone.
fn leave_for_repair(save: &mut Value, staged: &[usize], now: f64, building_key: i64) {
    let Some(items) = save["items"].as_array_mut() else { return };
    let mut left: Vec<Value> = Vec::new();
    for &n in staged.iter().rev() {
        left.push(items.remove(n));
    }
    let time_of = |it: &Value| {
        let c = it["currentCondition"].as_f64().unwrap_or(0.0);
        repair_time(c, it["maxCondition"].as_f64().unwrap_or(0.0))
    };
    for it in left.iter_mut() {
        it["repairData"] =
            serde_json::json!({ "buildingKey": building_key, "timeStarted": now, "repairTime": time_of(it) });
    }
    if !save["otherItems"].is_array() {
        save["otherItems"] = serde_json::json!([]);
    }
    let Some(other) = save["otherItems"].as_array_mut() else { return };
    let fresh = other.len();
    other.extend(left);
    // updateRepairTimes: isRepairFinished skips a job whose time has run
    let queue: Vec<usize> = (0..other.len())
        .filter(|&i| {
            let r = &other[i]["repairData"];
            i >= fresh
                || (r["buildingKey"].as_i64() == Some(building_key)
                    && r["timeStarted"].as_f64().unwrap_or(0.0) + r["repairTime"].as_f64().unwrap_or(0.0) > now)
        })
        .collect();
    let times: Vec<f64> = queue.iter().map(|&i| time_of(&other[i])).collect();
    let total: f64 = times.iter().sum();
    let longest = times.iter().copied().enumerate().fold(None, |b: Option<(usize, f64)>, (i, t)| match b {
        Some((_, bt)) if bt >= t => b,
        _ => Some((i, t)),
    });
    for (k, &i) in queue.iter().enumerate() {
        let mut time = times[k];
        if let Some((_, lt)) = longest.filter(|(li, _)| *li == k) {
            time = lt + ((total - lt) / 2.0).trunc();
        }
        let r = &mut other[i]["repairData"];
        let prev = if i < fresh { r["repairTime"].as_f64().unwrap_or(0.0) } else { 0.0 };
        r["repairTime"] = serde_json::json!(time.max(prev));
    }
}

/// A hall service's flow, where its boxes stand (guildServiceWindows.js buildTrainingFlow, buildDonationFlow,
/// buildCureDiseaseFlow).
#[derive(Clone, Debug, PartialEq)]
enum Flow {
    /// The trainer's offer at its price, Yes / No.
    TrainOffer { price: f64 },
    /// The skill picker over the hall's skills.
    TrainPick { skills: Vec<i64> },
    /// The donation's sum (DONATION_FIELD).
    Donate { divine: i64 },
    /// The healer's offer at its cost, Yes / No.
    CureOffer { cost: f64 },
    /// The coven's summoning of prince `d` at summoner `t`, Yes / No (summonAsk.js summonCalled).
    Summon { t: i64, d: usize },
    /// A last box: any answer closes it.
    Said,
}

/// The prompts' ids the flows ask under, clear of the server's own.
const FLOW_IDS: u32 = 0x4000_0000;

/// TEXT.RSC, read once for the flows' rows.
fn rsc() -> Option<&'static dfo_assets::text_rsc::TextRsc<'static>> {
    use std::sync::OnceLock;
    static RSC: OnceLock<Option<dfo_assets::text_rsc::TextRsc<'static>>> = OnceLock::new();
    RSC.get_or_init(|| {
        let a = dfo_assets::arena2_path()?;
        let bytes: &'static [u8] = Box::leak(dfo_scene::build::read_arena2(&a, "TEXT.RSC").ok()?.into_boxed_slice());
        dfo_assets::text_rsc::TextRsc::load(bytes, true).ok()
    })
    .as_ref()
}

/// `macroRows(rows, id, ctx)`: record `id`'s lines with the guild's macros filled.
fn record_rows(id: i64, m: &dfo_society::guild_service_actions::GuildMacros) -> Vec<String> {
    let lines = rsc().and_then(|r| r.plain_text(id as u32)).unwrap_or_default();
    lines
        .iter()
        .flat_map(|l| l.split('\n').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect::<Vec<_>>())
        .map(|l| dfo_society::guild_service_actions::expand_guild_macros(&l, m, None))
        .collect()
}

impl Counter {
    /// A step of the hall's flow: its Service press opens Training, Donate or CureDisease, and the prompt's answers
    /// walk it. Answers the intents it asks (a realm act), or None when `i` was not the flow's.
    fn flow_step(&mut self, world: &mut NetWorld, i: &Intent, save: Option<&mut Value>) -> Option<Vec<Intent>> {
        use dfo_society::guild_service_actions as gsa;
        let answer = match i {
            Intent::Shop(ShopAsk::Service) if self.flow.is_none() && save.is_some() => {
                let kind = self.hall_kind.filter(|k| matches!(*k, "Training" | "Donate" | "CureDisease"))?;
                return Some(self.flow_open(world, kind, save.as_deref()));
            }
            Intent::Ui(u) if u.screen == "coven" && u.verb == "summon" && self.flow.is_none() && save.is_some() => {
                let m = self.met.as_ref().filter(|m| m.route == NpcRoute::WitchesCoven)?;
                let t = m.npc_faction;
                return Some(self.summon_open(world, t, save.as_deref()));
            }
            Intent::Answer { id, yes } if self.flow.as_ref().is_some_and(|f| f.0 == *id) => Answer::Yes(*yes),
            Intent::Ui(u)
                if u.screen == "prompt"
                    && self.flow.as_ref().is_some_and(|f| u.args.first() == Some(&f.0.to_string())) =>
            {
                let arg = u.args.get(1).cloned().unwrap_or_default();
                match u.verb.as_str() {
                    "pick" => Answer::Pick(arg.parse().ok()?),
                    _ => Answer::Text(arg),
                }
            }
            _ => return None,
        };
        let (_, flow) = self.flow.take()?;
        let save = save?;
        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
        let macros = gsa::GuildMacros {
            gold: Some(gold.into()),
            player_name: save["name"].as_str().unwrap_or_default().to_string(),
            ..Default::default()
        };
        let guild = self.met.as_ref().and_then(|m| dfo_society::guilds::guild_of_faction(m.npc_faction, false, None));
        let mut acts = Vec::new();
        let next = match (flow, answer) {
            (Flow::TrainOffer { price }, Answer::Yes(true)) => {
                // ConfirmTraining (:76-89): the purse before the picker
                if gold < price {
                    Some((record_rows(gsa::NOT_ENOUGH_GOLD_ID, &macros), Flow::Said))
                } else {
                    let skills = guild.as_ref().map(|g| gsa::trainable_skills(g).to_vec()).unwrap_or_default();
                    let names = skills.iter().map(|k| skill_name(*k)).collect();
                    self.flow_ask(world, Vec::new(), Flow::TrainPick { skills }, names, None);
                    return Some(Vec::new());
                }
            }
            (Flow::TrainPick { skills }, Answer::Pick(n)) => {
                let k = *skills.get(n)?;
                let permanent = save["skills"][k.to_string()].as_f64().unwrap_or(0.0);
                if gsa::too_skilled_to_train(permanent) {
                    Some((record_rows(gsa::TRAINING_TOO_SKILLED_ID, &macros), Flow::Said))
                } else {
                    // trainAct.js trainThroughHome: the realm's `train` act { g: the hall, k, f }
                    let g = guild.as_ref().map(hall_key).unwrap_or_default();
                    acts.push(realm_act("train", serde_json::json!({ "g": g, "k": k, "f": 1 })));
                    Some((record_rows(gsa::TRAIN_SKILL_ID, &macros), Flow::Said))
                }
            }
            (Flow::Donate { divine }, Answer::Text(t)) => {
                // int.TryParse: a sum that is not digits closes the box; online a gift is one gold or more
                let amount = t.trim().parse::<u64>().ok().filter(|a| *a >= 1)? as f64;
                let m = gsa::GuildMacros { amount: Some(amount.into()), ..macros.clone() };
                if gold < amount {
                    Some((record_rows(gsa::TOO_GENEROUS_ID, &m), Flow::Said))
                } else {
                    // serviceAsk.js donateThroughHome: the realm's `donate` act { g, v: the divine }
                    acts.push(realm_act("donate", serde_json::json!({ "g": amount, "v": divine })));
                    Some((record_rows(gsa::DONATION_THANKS_ID, &m), Flow::Said))
                }
            }
            (Flow::Summon { t, d }, Answer::Yes(true)) => {
                use dfo_sysa::daedra_summoning as ds;
                // summonOnline: the purse checked at the summoner's price; the realm pays and rolls
                if gold < ds::summoning_cost(rep_of(save, t)) {
                    Some((vec![dfo_rulesd::systems::service_acts::SUMMON_POOR_TEXT.into()], Flow::Said))
                } else {
                    // the quests the page can make: Sheogorath's (2) unless he is the one named, and the prince's (1),
                    // as the quest machine offered them (online/coven.rs); with no machine, those the pack holds
                    let makes =
                        |q: &str| crate::world::sites::quest_pack().get_quest_source_lines(q, false, "").is_some();
                    let named = makes(ds::DAEDRA[d].quest);
                    let sheo = d != ds::SHEOGORATH_INDEX && makes(ds::DAEDRA[ds::SHEOGORATH_INDEX].quest);
                    let q = i64::from(named) | if sheo { 2 } else { 0 };
                    acts.push(realm_act("summon", serde_json::json!({ "t": t, "d": d, "q": q })));
                    None
                }
            }
            (Flow::CureOffer { cost }, Answer::Yes(true)) => match gsa::pay_for_cure(gold, cost) {
                gsa::CurePaid::NotEnoughGold { text_id } => Some((record_rows(text_id, &macros), Flow::Said)),
                gsa::CurePaid::Cured { cost } => {
                    // payForCure on the page's save (the checkpoint carries it, as a sale's)
                    cure_all(save, cost);
                    if let Some(p) = world.player_mut() {
                        p.gold = (gold - cost) as i64;
                    }
                    Some((vec![CURED_DISEASE.into()], Flow::Said))
                }
            },
            _ => None,
        };
        if let Some((rows, flow)) = next {
            self.flow_ask(world, rows, flow, Vec::new(), None);
        } else if let Some(p) = world.player_mut() {
            p.prompt = None;
        }
        Some(acts)
    }

    /// The flow's first box for hall service `kind`.
    fn flow_open(&mut self, world: &mut NetWorld, kind: &str, save: Option<&Value>) -> Vec<Intent> {
        use dfo_society::guild_service_actions as gsa;
        let Some(save) = save else { return Vec::new() };
        let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
        let mut macros = gsa::GuildMacros {
            gold: Some(gold.into()),
            player_name: save["name"].as_str().unwrap_or_default().to_string(),
            ..Default::default()
        };
        let m = self.met.clone();
        let faction = m.as_ref().map_or(0, |m| m.npc_faction);
        let guild = dfo_society::guilds::guild_of_faction(faction, false, None);
        let (memberships, _, _) = held_of(Some(save));
        let membership = guild.as_ref().and_then(|g| dfo_society::guilds::membership_of(&memberships, g));
        let now = world.sky_minutes();
        if let Some(p) = world.player_mut() {
            p.shop = None;
        }
        match kind {
            "Training" => {
                let level = save["level"].as_f64().unwrap_or(1.0);
                let last = save["timeOfLastSkillTraining"].as_f64();
                match gsa::training_offer(last, level, membership, now, 1.0) {
                    gsa::TrainingOffer::TooSoon { text_id } => {
                        self.flow_ask(world, record_rows(text_id, &macros), Flow::Said, Vec::new(), None)
                    }
                    gsa::TrainingOffer::Offer { text_id, price } => {
                        macros.amount = Some(price.into());
                        self.flow_ask(
                            world,
                            record_rows(text_id, &macros),
                            Flow::TrainOffer { price },
                            Vec::new(),
                            None,
                        )
                    }
                }
            }
            "Donate" => {
                // the divine's id is the building's own for a temple (guildServiceDonation's DIVINES[divine])
                let divine = match m.as_ref().map(|m| &m.route) {
                    Some(NpcRoute::GuildService { building_faction_id, .. }) => *building_faction_id,
                    _ => faction,
                };
                let field = Some((DONATE_HOW_MUCH.to_string(), gsa::DONATION_DEFAULT.to_string()));
                self.flow_ask(world, Vec::new(), Flow::Donate { divine }, Vec::new(), field);
            }
            _ => {
                let region = m.as_ref().map_or(0.0, |m| m.region.max(0.0));
                let quality =
                    m.as_ref().map_or(SHOP_QUALITY, |m| if m.quality > 0.0 { m.quality } else { SHOP_QUALITY });
                let ask = gsa::CureAsk {
                    diseases: curable_diseases(save),
                    becoming: save["timeToBecomeVampireOrWerebeast"].as_f64().is_some_and(|t| t > 0.0),
                    holiday_id: dfo_economy::trade_modes::holiday_id(now, region) as i64,
                    quality,
                    price_adjustment: save["regionPrices"][format!("{}", region as i64)].as_f64().unwrap_or(1000.0),
                    mercantile: skill_of(save, 2),
                    personality: save.pointer("/stats/personality").and_then(Value::as_f64).unwrap_or(50.0),
                    online: Some(true),
                };
                let Some(g) = guild.as_ref() else { return Vec::new() };
                match gsa::cure_disease_offer(g, membership, &ask, &Prices) {
                    gsa::CureOffer::FreeHoliday { .. } => {
                        if let Some(s) = self.held.as_mut() {
                            cure_all(s, 0.0);
                        }
                        self.flow_ask(world, vec![FREE_HOLIDAY_CURING.into()], Flow::Said, Vec::new(), None)
                    }
                    gsa::CureOffer::NoDisease { text_id } => {
                        self.flow_ask(world, record_rows(text_id, &macros), Flow::Said, Vec::new(), None)
                    }
                    gsa::CureOffer::Offer { cost, text_id, .. } => {
                        macros.amount = Some(cost.into());
                        self.flow_ask(world, record_rows(text_id, &macros), Flow::CureOffer { cost }, Vec::new(), None)
                    }
                }
            }
        }
        Vec::new()
    }

    /// The coven's Summon (covenWindow.js onSummon -> guildServiceDaedraSummoning): the prince of the realm's event
    /// day (summonAsk.js summonerPrince: Glenmoril's Hircine, else covenDraw off the public seed), asked Yes / No.
    fn summon_open(&mut self, world: &mut NetWorld, t: i64, save: Option<&Value>) -> Vec<Intent> {
        use dfo_sysa::daedra_summoning as ds;
        let Some(save) = save else { return Vec::new() };
        let minute = dfo_travel::clock::shared_classic_minutes(world.sky_clock().0).floor();
        let day = dfo_travel::clock::day_of_year_from_minutes(minute);
        let d = if t as f64 == ds::GLENMORIL_WITCHES {
            Some(ds::HIRCINE_INDEX)
        } else {
            let st = ds::CovenRoll {
                day: save.get("daedraSummonDay").and_then(Value::as_f64),
                index: save.get("daedraSummonIndex").and_then(Value::as_f64),
            };
            let st = dfo_rulesd::systems::service_acts::coven_draw(save.get("characterId"), day, st);
            st.index.map(|i| i as usize).filter(|i| *i < ds::DAEDRA.len())
        };
        if let Some(p) = world.player_mut() {
            p.door = None;
        }
        let Some(d) = d else { return Vec::new() };
        let macros = dfo_society::guild_service_actions::GuildMacros {
            player_name: save["name"].as_str().unwrap_or_default().to_string(),
            ..Default::default()
        };
        let name = ds::DAEDRA[d].name;
        let mut rows: Vec<String> = record_rows(ds::SUMMON_TEXT_ARE_YOU_SURE as i64, &macros)
            .into_iter()
            .map(|l| l.replace("%dae", name))
            .collect();
        if rows.is_empty() {
            rows.push(SUMMON_SURE.into());
        }
        self.flow_ask(world, rows, Flow::Summon { t, d }, Vec::new(), None);
        Vec::new()
    }

    /// The flow's next box, as the world's prompt.
    fn flow_ask(
        &mut self,
        world: &mut NetWorld,
        rows: Vec<String>,
        flow: Flow,
        pick: Vec<String>,
        field: Option<(String, String)>,
    ) {
        self.flows_asked += 1;
        let id = FLOW_IDS + self.flows_asked;
        let yes_no = matches!(flow, Flow::TrainOffer { .. } | Flow::CureOffer { .. } | Flow::Summon { .. });
        if let Some(p) = world.player_mut() {
            p.prompt = Some(dfo_intent::Prompt { id, rows, yes_no, pick, field });
        }
        self.flow = Some((id, flow));
    }
}

/// A prompt's answer as the flow reads it.
enum Answer {
    Yes(bool),
    Pick(usize),
    Text(String),
}

/// guildServiceWindows.js DONATE_HOW_MUCH: the donation field's label.
const DONATE_HOW_MUCH: &str = "Donate how much money : ";
/// guildServiceWindows.js FREE_HOLIDAY_CURING and CURED_DISEASE.
const FREE_HOLIDAY_CURING: &str = "You are cured free from cost due to today's holiday.";
const CURED_DISEASE: &str = "You are cured.";
/// summonAsk's box when record 481 is not read: its last sentence (the coven's question).
const SUMMON_SURE: &str = "Are you sure you wish to attempt this?";

/// factionRep.js getReputation over the save's `factionRep` dictionary: 0 for a faction not held.
fn rep_of(save: &Value, id: i64) -> f64 {
    save["factionRep"]["dict"][id.to_string()]["rep"].as_f64().unwrap_or(0.0)
}

impl Counter {
    /// The summoning's Yes / No box standing: its prompt id, the summoner and the prince.
    pub fn summon_pending(&self) -> Option<(u32, i64, usize)> {
        match self.flow.as_ref()? {
            (id, Flow::Summon { t, d }) => Some((*id, *t, *d)),
            _ => None,
        }
    }

    /// The witch met at a coven, by her faction: the coven's Quest offers on her faction's standing.
    pub fn coven_faction(&self, save: Option<&Value>) -> Option<(i64, f64)> {
        let m = self.met.as_ref().filter(|m| m.route == NpcRoute::WitchesCoven)?;
        Some((m.npc_faction, save.map_or(0.0, |s| rep_of(s, m.npc_faction))))
    }
}

/// A realm act as the driver asks it (realmActs.js doAct).
fn realm_act(k: &str, a: Value) -> Intent {
    Intent::Ui(dfo_intent::UiAsk {
        screen: dfo_net::realm_acts::REALM_ACT_SCREEN.into(),
        verb: k.into(),
        args: vec![a.to_string()],
    })
}

/// skillActs.js hallKeyOf: a temple's divine, else the guild's name.
fn hall_key(g: &dfo_society::guilds::GuildDef) -> String {
    g.divine().map_or_else(|| g.name.to_string(), str::to_string)
}

/// A skill's name by its DFSkills id.
fn skill_name(k: i64) -> String {
    usize::try_from(k)
        .ok()
        .and_then(|i| dfo_sheet::skills::SKILL_NAMES_EN.get(i))
        .map_or_else(|| k.to_string(), |s| s.to_string())
}

/// A skill's value on the save, by its DFSkills id.
fn skill_of(save: &Value, k: i64) -> f64 {
    save["skills"][k.to_string()].as_f64().unwrap_or(0.0)
}

/// diseases.js curableDiseaseCount: the live diseases, infections counted only when nothing else is.
fn curable_diseases(save: &Value) -> f64 {
    let all = save["activeEffects"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let live: Vec<&Value> = all.iter().filter(|a| a["kind"] == "disease" && a["ended"] != Value::Bool(true)).collect();
    let plain = live.iter().filter(|a| a["infection"] != Value::Bool(true)).count();
    (if plain > 0 { plain } else { live.len() }) as f64
}

/// payForCure / cureForFree on the save: the cost off the purse, every disease ended, the infection's clock cleared.
fn cure_all(save: &mut Value, cost: f64) {
    let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
    save["goldPieces"] = serde_json::json!(gold - cost);
    if let Some(all) = save["activeEffects"].as_array_mut() {
        for a in all.iter_mut().filter(|a| a["kind"] == "disease") {
            a["ended"] = Value::Bool(true);
        }
    }
    if let Some(o) = save.as_object_mut() {
        o.remove("timeToBecomeVampireOrWerebeast");
    }
}

/// shopStock.js's prices the cure reads.
struct Prices;
impl dfo_society::guild_service_actions::CurePricing for Prices {
    fn cost(&self, base: f64, quality: f64, price_adjustment: f64) -> f64 {
        let shop = dfo_economy::trade_modes::Counter {
            rules: crate::itemart::rules(),
            online: true,
            condition_prices: false,
            wagon_wear_prices: false,
        };
        shop.calculate_cost(base, quality, price_adjustment, -1.0)
    }
    fn trade_price(&self, cost: f64, quality: f64, mercantile: f64, personality: f64) -> f64 {
        let s = dfo_economy::trade_modes::Skills { mercantile, personality };
        dfo_economy::trade_modes::calculate_trade_price(cost, quality, s, false, true)
    }
    fn essential(&self, price: f64, online: Option<bool>) -> f64 {
        dfo_economy::trade_modes::essential_price(price, online.unwrap_or(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Item, Player, WorldSource};

    fn met(route: NpcRoute) -> Met {
        Met {
            route,
            greeting: vec!["Well met.".into()],
            npc_faction: 0,
            building_type: 0,
            quality: 0.0,
            region: -1.0,
            climate: 232.0,
            resident: None,
            topics: Vec::new(),
            building_key: None,
        }
    }

    fn world() -> NetWorld {
        let mut w = NetWorld::new();
        w.set_player(Some(Player { items: vec![Item { id: 7, ..Item::default() }], ..Player::default() }));
        w
    }

    #[test]
    fn a_tavern_keeper_opens_the_tavern_door_and_its_talk() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "tavern" }));
        assert_eq!(w.player().unwrap().door.as_deref(), Some("tavern"));
        let talk = Intent::Ui(dfo_intent::UiAsk { screen: "tavern".into(), verb: "talk".into(), args: vec![] });
        assert!(c.answer(&mut w, &[talk]).is_empty());
        assert!(w.player().unwrap().door.is_none() && w.player().unwrap().talk.is_some());
        let room = Intent::Ui(dfo_intent::UiAsk { screen: "tavern".into(), verb: "room".into(), args: vec![] });
        assert_eq!(c.answer(&mut w, &[room]).len(), 1, "the room is the server's");
    }

    #[test]
    fn a_tavern_keeper_pours_and_a_drink_is_a_place_used() {
        let mut w = world();
        w.player_mut().unwrap().gold = 1000;
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "tavern" }));
        let talk = Intent::Ui(dfo_intent::UiAsk { screen: "tavern".into(), verb: "talk".into(), args: vec![] });
        assert!(c.answer(&mut w, &[talk]).is_empty());
        let options = w.player_mut().unwrap().talk.clone().unwrap().options;
        assert!(!options.is_empty());
        assert!(c.answer(&mut w, &[Intent::TalkPick(0)]).is_empty());
        assert_eq!(c.places_used, vec![GS_VIT_PLACE_DRINK]);
        assert!(w.player_mut().unwrap().gold < 1000, "the drink is paid");
        w.player_mut().unwrap().gold = 0;
        c.answer(&mut w, &[Intent::TalkPick(0)]);
        assert_eq!(c.places_used.len(), 1, "no coin, no drink");
        assert!(c.answer(&mut w, &[Intent::Goodbye]).is_empty());
        assert!(c.tavern.is_none());
    }

    #[test]
    fn the_holiday_pours_free_as_the_js_menu_on_the_same_date() {
        // node: tavernMenu({ minutes, quality: 10, hour: 12, online: true }) at 0 (New Life), 144000 and 339840
        let m = Met { quality: 10.0, ..met(NpcRoute::Merchant { service: "tavern" }) };
        let prices = |sky: f64| tavern_rows(sky, &m).iter().map(|r| r.price).collect::<Vec<_>>();
        assert_eq!(prices(0.0), [1.0, 2.0, 2.0, 3.0, 4.0, 0.0, 0.0]);
        assert_eq!(prices(144_000.0), [1.0, 2.0, 2.0, 3.0, 4.0, 6.0, 7.0]);
        assert_eq!(prices(339_840.0), [1.0, 2.0, 2.0, 3.0, 4.0, 0.0, 0.0]);
    }

    #[test]
    fn a_save_gives_its_memberships_reputation_and_date() {
        let save = serde_json::json!({
            "guildMemberships": { "40": { "guild": "Mages Guild", "rank": 3, "lastRankChange": 12, "probation": false } },
            "factionRep": { "dict": { "40": { "id": 40, "rep": 25 } } },
            "lastGameMinutes": 1000.0,
        });
        let (m, rep, _) = held_of(Some(&save));
        assert_eq!(m[&40].rank, 3);
        assert_eq!(rep.dict[&40].rep, 25.0);
        assert!(held_of(None).0.is_empty());
    }

    #[test]
    fn a_shopkeepers_popup_opens_talk_and_the_sell_window_and_closes() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        let p = |w: &NetWorld| w.player().cloned().unwrap();
        assert_eq!(p(&w).shop.unwrap().kind, ShopKind::Merchant { service: "Sell".into() });
        assert!(c.answer(&mut w, &[Intent::Shop(ShopAsk::Talk)]).is_empty());
        assert_eq!(p(&w).talk.unwrap().lines, ["Well met."]);
        assert!(p(&w).shop.is_none());
        assert!(c.answer(&mut w, &[Intent::Goodbye]).is_empty());
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Service), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })]);
        let t = p(&w).trade.unwrap();
        assert_eq!((t.mode, t.remote.len(), p(&w).items.len()), (TradeKind::Sell, 1, 0));
        // the deal is the server's: Confirm stays in the intents
        assert_eq!(c.answer(&mut w, &[Intent::Trade(TradeAsk::Confirm)]).len(), 1);
        c.answer(&mut w, &[Intent::Trade(TradeAsk::Close)]);
        assert!(p(&w).trade.is_none() && p(&w).items.len() == 1);
    }

    #[test]
    fn a_teller_opens_the_bank_a_smith_repairs_a_hall_offers_its_service_and_leaving_closes_all() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "banking" }));
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Service)]);
        assert_eq!(w.player().unwrap().door.as_deref(), Some("bankledger")); // pkg-worldhosts-passes
        c.met(&mut w, met(NpcRoute::Merchant { service: "repair" }));
        assert_eq!(w.player().unwrap().door, None);
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Repair)]);
        assert_eq!(w.player().unwrap().trade.as_ref().unwrap().mode, TradeKind::Repair);
        c.met(&mut w, met(NpcRoute::GuildService { guild_group: 10, building_faction_id: 0 }));
        assert!(matches!(w.player().unwrap().shop.as_ref().unwrap().kind, ShopKind::Hall { .. }));
        // the hall's service is the server's
        assert_eq!(c.answer(&mut w, &[Intent::Shop(ShopAsk::Service)]).len(), 1);
        c.leave(&mut w);
        let p = w.player().unwrap();
        assert!(p.shop.is_none() && p.trade.is_none() && p.talk.is_none() && p.door.is_none());
    }

    #[test]
    fn a_halls_summon_and_make_spells_open_their_windows() {
        assert_eq!(Counter::hall_door("DaedraSummoning"), Some(crate::screens::mounted::DAEDRA_DOOR));
        assert_eq!(Counter::hall_door("MakeSpells"), Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR));
        assert_eq!(Counter::hall_door("Training"), None, "the server's");
    }

    #[test]
    fn a_sale_confirmed_pays_on_the_save_and_takes_the_piece() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 100, "items": [
            {"id": 7, "itemGroup": "Weapons", "templateIndex": 113, "value": 200, "currentCondition": 100, "maxCondition": 100},
            {"id": 8, "itemGroup": "Weapons", "templateIndex": 113}
        ]});
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        c.answer_on(
            &mut w,
            &[Intent::Shop(ShopAsk::Service), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })],
            Some(&mut save),
        );
        let cost = w.player().unwrap().trade.as_ref().unwrap().cost;
        assert!(cost > 0, "the basket is priced");
        assert!(c.answer_on(&mut w, &[Intent::Trade(TradeAsk::Confirm)], Some(&mut save)).is_empty());
        assert_eq!(save["goldPieces"].as_f64(), Some(100.0 + cost as f64));
        assert_eq!(save["items"].as_array().unwrap().len(), 1);
        assert_eq!(w.player().unwrap().gold, 100 + cost);
    }

    #[test]
    fn a_repair_confirmed_pays_and_mends_the_piece_whole() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 1000, "items": [
            {"id": 7, "uid": "p7", "itemGroup": "Weapons", "templateIndex": 113, "value": 200, "currentCondition": 10, "maxCondition": 100}
        ]});
        c.met(&mut w, met(NpcRoute::Merchant { service: "repair" }));
        c.answer_on(
            &mut w,
            &[Intent::Shop(ShopAsk::Repair), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })],
            Some(&mut save),
        );
        let cost = w.player().unwrap().trade.as_ref().unwrap().cost;
        assert!(cost > 0, "the repair is priced");
        let sent = c.answer_on(&mut w, &[Intent::Trade(TradeAsk::Confirm)], Some(&mut save));
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "repair" && u.args[0].contains("\"g\"")));
        assert_eq!(save["goldPieces"].as_f64(), Some(1000.0 - cost as f64));
        assert_eq!(save["items"][0]["currentCondition"].as_f64(), Some(100.0));
        assert!(w.player().unwrap().items.iter().any(|x| x.id == 7), "the piece is back in the pack");
    }

    #[test]
    fn a_shop_shows_its_portal_stone_row_and_a_smith_its_wardrobe() {
        assert_eq!(shop_rows(13.0), (Some("Portal Stone (5 shards)".into()), Some("Wardrobe".into())));
        assert_eq!(shop_rows(9.0).1, None);
        assert_eq!(shop_rows(3.0), (None, None));
    }

    #[test]
    fn a_temple_priest_offers_lift_and_heal_curse_and_a_mages_identify_the_reforge() {
        let ShopKind::Hall { reforge, lift, heal_curse, key, .. } =
            hall_of("CureDisease", "Cure Disease".into(), dfo_society::guilds::GUILD_GROUP_HOLY_ORDER, None)
        else {
            panic!("a hall")
        };
        assert!(!reforge && lift && heal_curse);
        assert!(key.is_some());
        let ShopKind::Hall { reforge, lift, .. } =
            hall_of("Identify", "Identify".into(), dfo_society::guilds::GUILD_GROUP_MAGES_GUILD, None)
        else {
            panic!("a hall")
        };
        assert!(reforge && !lift);
    }

    #[test]
    fn a_smiths_queue_takes_the_pieces_and_stretches_the_longest() {
        let mut save = serde_json::json!({"items": [
            {"id": 1, "currentCondition": 0, "maxCondition": 4000},
            {"id": 2, "currentCondition": 0, "maxCondition": 2000},
            {"id": 3}
        ]});
        save["otherItems"] = serde_json::json!([
            {"id": 9, "currentCondition": 0, "maxCondition": 1000,
             "repairData": {"buildingKey": 7, "timeStarted": 50, "repairTime": 1440}},
            {"id": 8, "currentCondition": 0, "maxCondition": 1000,
             "repairData": {"buildingKey": 6, "timeStarted": 50, "repairTime": 1440}}
        ]);
        leave_for_repair(&mut save, &[0, 1], 100.0, 7);
        assert_eq!(save["items"].as_array().unwrap().len(), 1);
        let other = save["otherItems"].as_array().unwrap();
        let time = |id: i64| other.iter().find(|v| v["id"] == id).unwrap()["repairData"]["repairTime"].as_f64();
        assert_eq!(other.iter().find(|v| v["id"] == 1).unwrap()["repairData"]["buildingKey"], 7);
        // this smith's job joins the queue; another smith's is left alone
        assert_eq!(time(1), Some(5760.0 + (1440.0 + 2880.0) / 2.0));
        assert_eq!(time(2), Some(2880.0));
        assert_eq!(time(9), Some(1440.0));
        assert_eq!(time(8), Some(1440.0));
    }

    #[test]
    fn a_halls_identify_opens_the_counter_and_asks_the_identify_act() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 1000, "items": [
            {"id": 7, "uid": "p7", "itemGroup": "Weapons", "templateIndex": 113, "value": 200, "isIdentified": false}
        ]});
        c.met(
            &mut w,
            met(NpcRoute::GuildService {
                guild_group: dfo_society::guilds::GUILD_GROUP_MAGES_GUILD,
                building_faction_id: 0,
            }),
        );
        c.hall_kind = Some("Identify");
        c.answer_on(
            &mut w,
            &[Intent::Shop(ShopAsk::Service), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })],
            Some(&mut save),
        );
        assert_eq!(w.player().unwrap().trade.as_ref().unwrap().mode, TradeKind::Identify);
        let sent = c.answer_on(&mut w, &[Intent::Trade(TradeAsk::Confirm)], Some(&mut save));
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "identify"));
        assert_eq!(save["items"][0]["isIdentified"], Value::Bool(true));
        assert_eq!(hall_service_mode("Teleport"), Some(None));
        assert_eq!(hall_service_mode("MakeSpells"), None);
    }

    #[test]
    fn a_trainer_offers_then_picks_a_skill_and_asks_the_train_act() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save =
            serde_json::json!({"goldPieces": 100000, "level": 1, "skills": {}, "timeOfLastSkillTraining": -1e12});
        let mages = dfo_society::guilds::guild_faction_id_of_group(dfo_society::guilds::GUILD_GROUP_MAGES_GUILD);
        let mut m = met(NpcRoute::GuildService {
            guild_group: dfo_society::guilds::GUILD_GROUP_MAGES_GUILD,
            building_faction_id: mages,
        });
        m.npc_faction = mages;
        c.met(&mut w, m);
        c.hall_kind = Some("Training");
        c.answer_on(&mut w, &[Intent::Shop(ShopAsk::Service)], Some(&mut save));
        let q = w.player().unwrap().prompt.clone().expect("the offer");
        assert!(q.yes_no, "{q:?} {}", w.sky_minutes());
        c.answer_on(&mut w, &[Intent::Answer { id: q.id, yes: true }], Some(&mut save));
        let q = w.player().unwrap().prompt.clone().expect("the picker");
        assert!(!q.pick.is_empty());
        let pick = dfo_intent::UiAsk {
            screen: "prompt".into(),
            verb: "pick".into(),
            args: vec![q.id.to_string(), "0".into()],
        };
        let sent = c.answer_on(&mut w, &[Intent::Ui(pick)], Some(&mut save));
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "train"));
    }

    #[test]
    fn a_gift_asks_the_donate_act_and_too_much_is_refused() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 500});
        c.met(
            &mut w,
            met(NpcRoute::GuildService {
                guild_group: dfo_society::guilds::GUILD_GROUP_HOLY_ORDER,
                building_faction_id: 21,
            }),
        );
        c.hall_kind = Some("Donate");
        c.answer_on(&mut w, &[Intent::Shop(ShopAsk::Service)], Some(&mut save));
        let q = w.player().unwrap().prompt.clone().expect("the field");
        assert!(q.field.is_some());
        let give = |n: &str, id: u32| {
            Intent::Ui(dfo_intent::UiAsk {
                screen: "prompt".into(),
                verb: "input".into(),
                args: vec![id.to_string(), n.into()],
            })
        };
        let sent = c.answer_on(&mut w, &[give("200", q.id)], Some(&mut save));
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "donate" && u.args[0].contains("\"v\":21")));
    }

    #[test]
    fn a_cure_paid_ends_the_disease() {
        let mut save = serde_json::json!({"goldPieces": 500, "activeEffects": [{"kind": "disease"}]});
        assert_eq!(curable_diseases(&save), 1.0);
        cure_all(&mut save, 100.0);
        assert_eq!(curable_diseases(&save), 0.0);
        assert_eq!(save["goldPieces"].as_f64(), Some(400.0));
    }
    #[test]
    fn the_covens_summon_asks_for_the_prince_of_the_day_then_the_summon_act() {
        let mut w = world();
        let mut c = Counter::default();
        let mut m = met(NpcRoute::WitchesCoven);
        m.npc_faction = 419;
        c.met(&mut w, m);
        let mut save = serde_json::json!({"goldPieces": 500_000, "characterId": "c1"});
        let ask = dfo_intent::UiAsk { screen: "coven".into(), verb: "summon".into(), args: vec![] };
        c.answer_on(&mut w, &[Intent::Ui(ask.clone())], Some(&mut save));
        let q = w.player().unwrap().prompt.clone().expect("the question");
        assert!(q.yes_no && !q.rows.is_empty());
        let sent = c.answer_on(&mut w, &[Intent::Answer { id: q.id, yes: true }], Some(&mut save));
        // Glenmoril's witches call Hircine (index 0)
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "summon" && u.args[0].contains("\"d\":0")));
        assert!(w.player().unwrap().prompt.is_none());
        // a purse short of the price is told so, and nothing is asked
        save["goldPieces"] = serde_json::json!(10);
        c.answer_on(&mut w, &[Intent::Ui(ask)], Some(&mut save));
        let q = w.player().unwrap().prompt.clone().unwrap();
        let sent = c.answer_on(&mut w, &[Intent::Answer { id: q.id, yes: true }], Some(&mut save));
        assert!(sent.is_empty());
        assert_eq!(
            w.player().unwrap().prompt.as_ref().unwrap().rows,
            vec!["You cannot afford the summoning.".to_string()]
        );
    }

    // pkg-worldhosts-passes
    #[test]
    fn the_covens_talk_opens_the_witchs_talk_and_shuts_the_popup() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::WitchesCoven));
        assert_eq!(w.player().unwrap().door.as_deref(), Some("coven"));
        let talk = dfo_intent::UiAsk { screen: "coven".into(), verb: "talk".into(), args: vec![] };
        assert!(c.answer(&mut w, &[Intent::Ui(talk)]).is_empty());
        assert!(w.player().unwrap().door.is_none() && w.player().unwrap().talk.is_some());
    }
    // pkg-worldhosts-passes end
}
