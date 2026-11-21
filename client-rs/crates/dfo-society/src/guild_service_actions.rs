//! What a guild service does when used (`src/systems/guild/guildServiceActions.js`, DFU's GuildServicePopupWindow):
//! the macros a guild's boxes read, training, a temple donation, and curing a disease. Offline the client decides each
//! of these (the gold paid, the skill gained, the standing a donation raises); where the server holds the guilds it
//! judges the act and these show what the window offers.

use crate::guild_services::{reduced_cure_cost, training_max, training_price, training_skills};
use crate::guild_words::Arg;
use crate::guilds::{GuildDef, Membership};
use dfo_sheet::advance::SKILL_ADVANCEMENT_MULTIPLIER;
use dfo_sheet::faction::FactionRep;
use serde_json::Value;

/// The values a guild box's `%` macros read (`expandGuildMacros`' options); `None` for one the caller does not know.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuildMacros {
    pub amount: Option<Arg>,
    pub gold: Option<Arg>,
    pub god: Option<String>,
    pub god_desc: Option<String>,
    pub guild_title: Option<String>,
    pub dungeon: Option<String>,
    pub room_hours: Option<Arg>,
    pub race: Option<String>,
    pub honorific: Option<String>,
    pub shop_name: Option<String>,
    pub faction_name: Option<String>,
    pub player_name: String,
    pub city_name: String,
}

/// The world's macro rows (`macroWorld()`'s handlers): a token's value, or `None` to leave it as written.
pub type MacroWorld<'r, 'w> = &'r mut (dyn FnMut(&str) -> Option<String> + 'w);

/// `firstName(name)`: up to the first space.
pub fn first_name(name: &str) -> &str {
    name.split(' ').next().unwrap_or("")
}

impl GuildMacros {
    fn value(&self, sym: &str) -> Option<Option<String>> {
        let known = |s: &str| (!s.is_empty()).then(|| s.to_string());
        let arg = |a: &Option<Arg>| a.as_ref().map(Arg::to_js_string);
        Some(match sym {
            "pcf" => known(&self.player_name).map(|n| first_name(&n).to_string()),
            "pcn" => known(&self.player_name),
            "cn" => known(&self.city_name),
            "oth" => Some(String::new()),
            "ra" => self.race.clone(),
            "hnr" => self.honorific.clone(),
            "a" => arg(&self.amount),
            "gii" => arg(&self.gold),
            "god" => self.god.clone(),
            "gdd" => self.god_desc.clone(),
            "pct" | "lev" => self.guild_title.clone(),
            "dng" => self.dungeon.clone(),
            "dwr" => arg(&self.room_hours),
            "cpn" => self.shop_name.clone(),
            "fon" | "kno" => self.faction_name.clone(),
            _ => return None,
        })
    }
}

/// `expandGuildMacros(text, ctx)`: each `%symbol` the map fills; the rest to the world where one is given, else as
/// written.
pub fn expand_guild_macros<'w>(text: &str, m: &GuildMacros, mut world: Option<MacroWorld<'_, 'w>>) -> String {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let len = after.find(|c: char| !word(c)).unwrap_or(after.len());
        if len == 0 {
            out.push('%');
            rest = after;
            continue;
        }
        let token = &rest[i..i + 1 + len];
        let sym = &after[..len];
        match m.value(sym).flatten() {
            Some(v) => out.push_str(&v),
            None => match world.as_mut().and_then(|f| f(token)) {
                Some(v) => out.push_str(&v),
                None => out.push_str(token),
            },
        }
        rest = &after[len..];
    }
    out.push_str(rest);
    out
}

/// `expandGuildRows(rows, ctx)`: a string row, or an object row's `text`, expanded; anything else as it is.
pub fn expand_guild_rows<'w>(rows: &[Value], m: &GuildMacros, mut world: Option<MacroWorld<'_, 'w>>) -> Vec<Value> {
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(match r {
            Value::String(s) => Value::String(expand_guild_macros(s, m, world.as_deref_mut())),
            Value::Object(o) => {
                let mut o = o.clone();
                let text = match o.get("text") {
                    None | Some(Value::Null) => String::new(),
                    Some(v) => dfo_sheet::jsval::value_to_js_string(v),
                };
                o.insert("text".into(), Value::String(expand_guild_macros(&text, m, world.as_deref_mut())));
                Value::Object(o)
            }
            other => other.clone(),
        });
    }
    out
}

/// TEXT.RSC messages and the training's terms.
pub const TRADE_MESSAGE_BASE_ID: i64 = 260;
pub const NOT_ENOUGH_GOLD_ID: i64 = 454;
pub const TRAINING_OFFER_ID: i64 = 8;
pub const TRAINING_TOO_SKILLED_ID: i64 = 4022;
pub const TRAINING_TOO_SOON_ID: i64 = 4023;
pub const TRAIN_SKILL_ID: i64 = 5221;
pub const TRAINING_COOLDOWN_MINUTES: f64 = 720.0;
pub const TRAINING_HOURS: f64 = 3.0;
/// `FATIGUE_LOSS.Default * 180`.
pub const TRAINING_FATIGUE_LOSS: f64 = 11.0 * 180.0;

/// `trainingTooSoon(entity, now)`: `last` is `timeOfLastSkillTraining` (none reads 0).
pub fn training_too_soon(last: Option<f64>, now_classic_minutes: f64) -> bool {
    now_classic_minutes - last.unwrap_or(0.0) < TRAINING_COOLDOWN_MINUTES
}

/// `tooSkilledToTrain(entity, guild, skill)`: `permanent` is the skill's permanent value.
pub fn too_skilled_to_train(permanent: f64) -> bool {
    permanent > training_max()
}

/// A lesson (`trainSkill`'s answer): the uses it adds, the time and fatigue it costs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
    pub skill: i64,
    pub tally: f64,
    pub advance_minutes: f64,
    pub fatigue_loss: f64,
    pub text_id: i64,
}

/// `trainSkill(entity, skill, now, rolls)`: `roll` in [0, 1). The caller sets `timeOfLastSkillTraining` to now.
pub fn train_skill(skill: i64, roll: f64) -> Lesson {
    let mult = usize::try_from(skill).ok().and_then(|i| SKILL_ADVANCEMENT_MULTIPLIER.get(i)).copied().unwrap_or(0.0);
    Lesson {
        skill,
        tally: (10.0 + (roll * 11.0).floor()) * mult,
        advance_minutes: TRAINING_HOURS * 60.0,
        fatigue_loss: TRAINING_FATIGUE_LOSS,
        text_id: TRAIN_SKILL_ID,
    }
}

/// `trainableSkills(guild)`.
pub fn trainable_skills(guild: &GuildDef) -> &'static [i64] {
    training_skills(guild).unwrap_or(&[])
}

fn factored(price: f64, f: f64) -> f64 {
    if f == 1.0 || !(price > 0.0) {
        price
    } else {
        dfo_sheet::js::max(1.0, dfo_sheet::js::round(price * f))
    }
}

/// `trainingPriceAt(membership, level, f)`.
pub fn training_price_at(m: Option<&Membership>, level: f64, f: f64) -> f64 {
    factored(training_price(m, level), f)
}

/// A trainer's answer (`trainingOffer`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrainingOffer {
    TooSoon { text_id: i64 },
    Offer { text_id: i64, price: f64 },
}

/// `trainingOffer(entity, guild, membership, now, priceFactor)`: `level` is `entity.level ?? 1`.
pub fn training_offer(
    last: Option<f64>,
    level: f64,
    m: Option<&Membership>,
    now_classic_minutes: f64,
    price_factor: f64,
) -> TrainingOffer {
    if training_too_soon(last, now_classic_minutes) {
        return TrainingOffer::TooSoon { text_id: TRAINING_TOO_SOON_ID };
    }
    TrainingOffer::Offer { text_id: TRAINING_OFFER_ID, price: training_price_at(m, level, price_factor) }
}

/// `canAffordTraining(entity, membership, priceFactor)`: `gold` is `totalGoldAmount(entity)`.
pub fn can_afford_training(gold: f64, m: Option<&Membership>, level: f64, price_factor: f64) -> bool {
    gold >= factored(training_price(m, level), price_factor)
}

/// The donation box's messages and terms.
pub const TOO_GENEROUS_ID: i64 = 702;
pub const DONATION_THANKS_ID: i64 = 703;
pub const DONATION_DEFAULT: &str = "1000";
pub const DONATION_MAX_CHARACTERS: usize = 8;

/// A donation's answer (`donate`). On `Thanks` the caller deducts `amount` from the purse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Donation {
    Invalid,
    TooGenerous { text_id: i64 },
    Thanks { text_id: i64, amount: f64, chance: f64, raised: bool },
}

/// `donate(entity, store, divineFactionId, amount, rolls)`: `gold` is the purse's total, `roll` in [0, 1).
pub fn donate(gold: f64, store: &mut FactionRep, divine_faction_id: i64, amount: f64, roll: f64) -> Donation {
    if !(amount.is_finite() && amount.fract() == 0.0) {
        return Donation::Invalid;
    }
    if gold < amount {
        return Donation::TooGenerous { text_id: TOO_GENEROUS_ID };
    }
    let (chance, raised) = donation_favour(store, divine_faction_id, amount, (roll * 100.0).floor());
    Donation::Thanks { text_id: DONATION_THANKS_ID, amount, chance, raised }
}

/// `donationFavour(store, id, amount, roll)`: the chance in 100 a gift raises the divine's standing by 1.
pub fn donation_favour(store: &mut FactionRep, divine_faction_id: i64, amount: f64, roll: f64) -> (f64, bool) {
    let rep = store.reputation(divine_faction_id).abs();
    let chance = (2.0 * amount / dfo_sheet::js::max(rep, 1.0)).trunc() + 1.0;
    let raised = roll < chance;
    if raised {
        store.change_reputation(divine_faction_id, 1.0, false);
    }
    (chance, raised)
}

/// The cure's terms.
pub const NO_DISEASE_ID: i64 = 30;
pub const CURE_BASE_COST_PER_DISEASE: f64 = 250.0;
/// The holidays a temple cures free on, and the one it cures at half price (`src/systems/holidays.js`).
pub const FREE_CURE_HOLIDAYS: [i64; 3] = [4, 13, 21];
pub const HALF_PRICE_CURE_HOLIDAY: i64 = 50;

/// The shop's price rules a cure reads (`src/systems/shopStock.js`), which another crate owns.
pub trait CurePricing {
    /// `calculateCost(base, quality, priceAdjustment)`.
    fn cost(&self, base: f64, quality: f64, price_adjustment: f64) -> f64;
    /// `calculateTradePrice(cost, quality, { mercantile, personality }, false)`.
    fn trade_price(&self, cost: f64, quality: f64, mercantile: f64, personality: f64) -> f64;
    /// `essentialPrice(price, { online })`.
    fn essential(&self, price: f64, online: Option<bool>) -> f64;
}

/// What a cure asks of the character and the temple.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CureAsk {
    /// `curableDiseaseCount(entity)`.
    pub diseases: f64,
    /// `becomingVampireOrWerebeast(entity)`: the infection counts as one more.
    pub becoming: bool,
    /// `getHolidayId(now, region)`.
    pub holiday_id: i64,
    pub quality: f64,
    pub price_adjustment: f64,
    /// `skillValue(entity, Mercantile)`.
    pub mercantile: f64,
    /// `liveStat(entity, 'personality')`, 50 for a character with none.
    pub personality: f64,
    pub online: Option<bool>,
}

/// A temple healer's answer (`cureDiseaseOffer`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CureOffer {
    FreeHoliday { holiday_id: i64, diseases: f64 },
    NoDisease { text_id: i64 },
    Offer { diseases: f64, cost: f64, holiday_id: i64, text_id: i64 },
}

/// `cureDiseaseOffer(entity, guild, membership, opts)`.
pub fn cure_disease_offer(
    guild: &GuildDef,
    m: Option<&Membership>,
    ask: &CureAsk,
    prices: &dyn CurePricing,
) -> CureOffer {
    let mut n = ask.diseases;
    if ask.becoming {
        n += 1.0;
    }
    if n > 0.0 && FREE_CURE_HOLIDAYS.contains(&ask.holiday_id) {
        return CureOffer::FreeHoliday { holiday_id: ask.holiday_id, diseases: n };
    }
    if n == 0.0 {
        return CureOffer::NoDisease { text_id: NO_DISEASE_ID };
    }
    let base = reduced_cure_cost(guild, m, CURE_BASE_COST_PER_DISEASE * n);
    let mut before = prices.cost(base, ask.quality, ask.price_adjustment);
    if ask.holiday_id == HALF_PRICE_CURE_HOLIDAY {
        before = (before / 2.0).trunc();
    }
    let haggled = prices.trade_price(before, ask.quality, ask.mercantile, ask.personality);
    let cost = prices.essential(haggled, ask.online);
    CureOffer::Offer {
        diseases: n,
        cost,
        holiday_id: ask.holiday_id,
        text_id: TRADE_MESSAGE_BASE_ID + cure_offer_message_offset(before, haggled),
    }
}

/// `cureOfferMessageOffset(costBeforeBargaining, cost)`: how the haggle went, as the trade messages tell it.
pub fn cure_offer_message_offset(before: f64, cost: f64) -> i64 {
    if (before / 2.0).floor() <= cost {
        if before - (before / 4.0).floor() <= cost {
            2
        } else {
            1
        }
    } else {
        0
    }
}

/// A cure's payment (`payForCure`): on `Cured` the caller deducts the cost, cures every disease (infections last)
/// and clears `timeToBecomeVampireOrWerebeast`. `cureForFree` is `Cured { cost: 0 }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CurePaid {
    NotEnoughGold { text_id: i64 },
    Cured { cost: f64 },
}

/// `payForCure(entity, cost)`: `gold` is the purse's total.
pub fn pay_for_cure(gold: f64, cost: f64) -> CurePaid {
    if gold < cost {
        CurePaid::NotEnoughGold { text_id: NOT_ENOUGH_GOLD_ID }
    } else {
        CurePaid::Cured { cost }
    }
}
