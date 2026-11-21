//! What a craft pays, said where it is earned (`src/ui/craftXpWords.js`): a station's XP line for a recipe, the
//! crafter's limit's and Master's lines, the rule line of the crafts above Journeyman, and the craft's word after the
//! service's answer. The service credits the XP; these lines say what it will credit. A recipe's facts that live in
//! `src/net/recipeLaw.js` (made wholly of counter goods, its first-make XP, whether that first pays) come from the host
//! as `RecipeFacts`; the XP law (`craftXp`, `scaleXp`, `creditedXp`) is dfo-magic's, dfo-powers' and dfo-trades'.

use dfo_magic::alchemy::craft_xp;
use dfo_powers::firmament::law::scale_xp;
use dfo_trades::professions::law::{credited_xp, profession_name, CRAFTS_ABOVE_JOURNEYMAN, JOURNEYMAN_RANK};
use serde_json::{json, Value};

use crate::js::t;

/// The crafter's limit over a track (`pay.limit`): its room left, the crafts that hold it, the rank it holds at.
#[derive(Clone, Debug, PartialEq)]
pub struct CraftLimit {
    pub room: f64,
    pub by: Vec<String>,
    pub rank: f64,
}

/// `CraftPay`: the limit (None where none is read) and the Firmament's percent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CraftPay {
    pub limit: Option<CraftLimit>,
    pub pct: f64,
}

/// A recipe's facts from src/net/recipeLaw.js: its tier, `counterMade(r)`, `firstCraftXp(r, true)` and `firstCraftPays(r)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecipeFacts {
    pub tier: f64,
    pub counter_made: bool,
    pub first_xp: f64,
    pub first_pays: bool,
}

/// `craftsList(by)`: track names joined as English lists them ("A and B", "A, B, and C").
pub fn crafts_list(by: &[String]) -> String {
    let names: Vec<&str> = by.iter().map(|p| profession_name(p)).filter(|n| !n.is_empty()).collect();
    match names.len() {
        0 => String::new(),
        1 => names[0].into(),
        2 => format!("{} and {}", names[0], names[1]),
        n => format!("{}, and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}

/// `paidXp(xp, pay)`: an act's XP with the Firmament's percent on it, under the limit's room.
pub fn paid_xp(xp: f64, pay: &CraftPay) -> f64 {
    credited_xp(scale_xp(xp, pay.pct), pay.limit.as_ref().map_or(f64::INFINITY, |l| l.room))
}

/// `capLine(profession, pay, most)`: the limit's (or Master's) line where the track cannot take `most`; '' otherwise.
pub fn cap_line(profession: &str, pay: &CraftPay, most: f64) -> String {
    let Some(limit) = pay.limit.as_ref().filter(|l| l.room < most) else { return String::new() };
    if !limit.by.is_empty() {
        return t(
            "prof.page.craft.xpLimit",
            "{room, plural, =0 {No {profession} experience} other {At most # {profession} experience}}: {crafts} are past Journeyman, so the crafter's limit holds {profession} at rank {rank}.",
            &json!({ "room": limit.room, "profession": profession, "crafts": crafts_list(&limit.by), "rank": limit.rank }),
        );
    }
    t(
        "prof.page.craft.xpTop",
        "{room, plural, =0 {No {profession} experience: {profession} is at Master} other {At most # {profession} experience: {profession} stops at Master}}.",
        &json!({ "room": limit.room, "profession": profession }),
    )
}

/// `limitRuleLine(past)`: the rule of the two crafts above Journeyman, with the character's own where both stand.
pub fn limit_rule_line(past: &[String]) -> String {
    t(
        "prof.page.limit.rule",
        "Only {max} crafts can rise past Journeyman{full, select, yes {. Yours are {crafts}, so your other crafts stop at rank {rank}} other {. Once {max} of yours pass rank {rank}, the others stop there}}. A craft never loses rank.",
        &json!({
            "max": CRAFTS_ABOVE_JOURNEYMAN,
            "full": if past.len() >= CRAFTS_ABOVE_JOURNEYMAN { "yes" } else { "no" },
            "crafts": crafts_list(past),
            "rank": JOURNEYMAN_RANK,
        }),
    )
}

/// `craftXpLine(r, rank, profession, pay, silver, owed)`: a station box's XP line for its picked recipe.
pub fn craft_xp_line(
    r: &RecipeFacts,
    rank: f64,
    profession: &str,
    pay: &CraftPay,
    silver: f64,
    owed: Option<bool>,
) -> String {
    let xp = scale_xp(craft_xp(r.tier, rank), pay.pct);
    let or = |cap: String, f: &dyn Fn() -> String| if cap.is_empty() { f() } else { cap };
    if owed == Some(false) {
        return or(cap_line(profession, pay, xp), &|| {
            t(
                "prof.page.craft.xpMade",
                "{xp} {profession} experience. You have made this before, so no first-time bonus.",
                &json!({ "xp": xp, "profession": profession }),
            )
        });
    }
    let walled = r.counter_made && silver > 0.0;
    let more = if walled { 0.0 } else { r.first_xp };
    let args = json!({ "xp": xp, "profession": profession, "more": more, "silver": silver });
    if !r.counter_made {
        return or(cap_line(profession, pay, xp + more), &|| {
            if owed == Some(true) {
                t(
                    "prof.page.craft.xpOwed",
                    "{xp} {profession} experience, plus a {more, number} first-time bonus.",
                    &args,
                )
            } else {
                t(
                    "prof.page.craft.xpFirst",
                    "{xp} {profession} experience, and {more, number} more the first time you make this piece at this grade.",
                    &args,
                )
            }
        });
    }
    or(cap_line(profession, pay, xp + more), &|| {
        if walled {
            t(
                "prof.page.craft.xpBought",
                "{xp} {profession} experience. Bolts of this cloth bought with silver and not yet used: {silver, number}. Until you have used that many, no piece of it earns a first-time bonus.",
                &args,
            )
        } else {
            t(
                "prof.page.craft.xpFirstOwn",
                "{xp} {profession} experience, and {more} more the first time you make this piece at this grade from cloth not bought with silver.",
                &args,
            )
        }
    })
}

/// `craftXpText(r, data, profession, limit)`: the craft's word after the service's answer (`data`: `master`, `xp`,
/// `first`, `firstPaid`); `r` None where the recipe is unknown.
pub fn craft_xp_text(r: Option<&RecipeFacts>, data: &Value, profession: &str, limit: Option<&CraftLimit>) -> String {
    if data.get("master") == Some(&Value::Bool(true)) {
        return t("prof.craft.master", "(a Master's work)", &json!({}));
    }
    let x = crate::js::to_number(data.get("xp"));
    let xp = if x.is_nan() { 0.0 } else { x };
    let args = json!({ "xp": xp, "profession": profession });
    if let Some(l) = limit.filter(|l| l.room == 0.0) {
        return if !l.by.is_empty() {
            t(
                "prof.craft.xpLimit",
                "(+{xp} {profession} experience. {crafts} are past Journeyman, so the crafter's limit holds {profession} at rank {rank})",
                &json!({ "xp": xp, "profession": profession, "crafts": crafts_list(&l.by), "rank": l.rank }),
            )
        } else {
            t("prof.craft.xpTop", "(+{xp} {profession} experience. {profession} is at Master)", &args)
        };
    }
    let Some(r) = r.filter(|_| data.get("first") == Some(&Value::Bool(true))) else {
        return t("prof.craft.xp", "(+{xp} {profession} experience)", &args);
    };
    let paid = data.get("firstPaid").and_then(Value::as_bool).unwrap_or(r.first_pays);
    if paid {
        t("prof.craft.xpFirst", "(+{xp} {profession} experience, with the first-time bonus)", &args)
    } else {
        t(
            "prof.craft.xpFirstBought",
            "(+{xp} {profession} experience. Cloth bought with silver earns no first-time bonus, so this piece's is still yours to earn)",
            &args,
        )
    }
}
