//! A guild's own powers table as the client reads it: src/net/guild/guildLaw.js `guildMay` over the guild view's
//! `powers` (the service sends the table guildPowersOf made; the defaults where it sends none), and the readers the
//! audit found reading it as none - src/scenes/seatHallHost.js `here` (a palace hall's keeper), src/ui/guild/guildShopPage.js
//! `guildWareWhy`'s "the guildmaster buys these" or "not your rank's", and src/ui/guild/guildLogoPage.js
//! `guildLogoNodes`' rank line and `may` (src/ui/socialPanel.js asks `guildMay(me, 'logo', v.powers)`).
//!
//! The words and rows themselves are ported in dfo-ui-cards `guild` (`guild_ware_why`, `ware_row`, `logo_view`); this
//! module turns the service's JSON into their facts. dfo-society `guild_law::guild_may` holds the default table; it
//! takes a typed table, so the JSON table's read (any row the service sends, as JS indexes it) is ported here.

use dfo_items::js::{to_number, truthy};
use dfo_society::guild_law::{guild_may, GUILD_POWERS};
use dfo_ui_cards::guild::{LogoFacts, ShopFacts, WareFacts};
use serde_json::Value;

/// `guildMay(rank, power, table)` with `table` the view's JSON (None: null or absent, the law's defaults): the row
/// `table[power]`, else GUILD_POWERS' own, else none; holds when it includes `rank` (SameValueZero: NaN never).
pub fn guild_may_in(rank: f64, power: &str, table: Option<&Value>) -> bool {
    let Some(table) = table.filter(|t| !t.is_null()) else {
        return rank.fract() == 0.0 && rank.abs() < 1e15 && guild_may(rank as i64, power, None);
    };
    match table.get(power).filter(|r| !r.is_null()) {
        Some(Value::Array(row)) => row.iter().any(|r| r.as_f64() == Some(rank)),
        // shortcut: a row that is neither an array nor null (a string, a number) reads as none; the service never sends one.
        Some(_) => false,
        None => {
            GUILD_POWERS.iter().find(|(p, _)| *p == power).is_some_and(|(_, r)| r.iter().any(|&x| x as f64 == rank))
        }
    }
}

/// `JSON.stringify(v?.powers?.[power] ?? [0]) === '[0]'`: only the guildmaster's rank holds `power` in the view.
pub fn master_only(view: Option<&Value>, power: &str) -> bool {
    match view.and_then(|v| v.get("powers")).and_then(|p| p.get(power)).filter(|r| !r.is_null()) {
        None => true,
        Some(Value::Array(row)) => matches!(row.as_slice(), [n] if n.as_f64() == Some(0.0)),
        Some(_) => false,
    }
}

/// A shop amount as `Number(x) < price` reads it: NaN never short, so it reads as the most.
fn amount(v: Option<&Value>) -> i64 {
    let n = to_number(v);
    if n.is_nan() {
        i64::MAX
    } else {
        n as i64
    }
}

/// The shop's read and the guild's view as `guildWareWhy` reads them (`shop` None: not read yet, so closed).
pub fn shop_facts(shop: Option<&Value>, view: Option<&Value>) -> ShopFacts {
    let s = |k: &str| shop.and_then(|s| s.get(k));
    ShopFacts {
        open: truthy(s("open")),
        marks: amount(s("marks")),
        guild_marks: amount(s("guildMarks")),
        buys_for_guild: truthy(s("buysForGuild")),
        master_only: master_only(view, "shop"),
    }
}

/// One ware as the service lists it: anything not the account's is the hall's.
pub fn ware_facts(w: &Value) -> WareFacts {
    let n = |k: &str| {
        let x = to_number(w.get(k));
        if x.is_finite() && x > 0.0 {
            x as u32
        } else {
            0
        }
    };
    WareFacts {
        key: w.get("key").and_then(Value::as_str).unwrap_or("").into(),
        kind: w.get("kind").and_then(Value::as_str).unwrap_or("").into(),
        for_hall: w.get("payer").and_then(Value::as_str) != Some("account"),
        price: to_number(w.get("price")) as i64,
        held: truthy(w.get("held")),
        owned: n("owned"),
        max: n("max"),
        placed: n("placed"),
    }
}

/// The logo card's facts off the guild's view: approved, under review, the reader's rank may send (`guildMay(v.rank,
/// 'logo', v.powers)`), and only the guildmaster's rank sends.
pub fn logo_facts(view: &Value) -> LogoFacts {
    LogoFacts {
        approved: truthy(view.get("logo")),
        under_review: truthy(view.get("logoReview")),
        may: guild_may_in(to_number(view.get("rank")), "logo", view.get("powers")),
        master_only: master_only(Some(view), "logo"),
    }
}

/// seatHallHost.js `here`'s keeper: a member of the palace's guild whose rank holds `decorate` in its guild's own table.
pub fn seat_keeper(member: bool, mine: Option<&Value>) -> bool {
    member && guild_may_in(to_number(mine.and_then(|m| m.get("rank"))), "decorate", mine.and_then(|m| m.get("powers")))
}
