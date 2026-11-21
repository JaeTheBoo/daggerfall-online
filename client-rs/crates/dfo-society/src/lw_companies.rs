//! The companies (`src/systems/livingWorld/companies.js`): a town's adventurers in parties of their own. A company is
//! its places (the roster's slots), dealt in slot order: each place after the first the next of a role the company
//! lacks. Its name is drawn off its key; its head is the highest level walking; a temple town's region's own holy day
//! inside a pilgrim's cycle draws the town's pilgrims to it.

use crate::lw_census::{Resident, Roster};
use crate::lw_day_plan::DAY_MIN;
use crate::lw_seed::{lw_rng, lw_seed, pick_of, roll_int, text_seed};
use crate::town_tables::{day_of_year_from_minutes, holiday_kept_in, holiday_on};
use dfo_sheet::js::min;

/// A company's size (its first place's draw), and the most a town of `COMPANY_CITY_ADVENTURERS` keeps together.
pub const COMPANY_SIZE: [f64; 2] = [2.0, 4.0];
pub const COMPANY_CITY_MAX: f64 = 5.0;
pub const COMPANY_CITY_ADVENTURERS: usize = 5;
/// A company dives in this share of its cycles.
pub const COMPANY_DIVE_CHANCE: f64 = 0.75;
/// The three runs of the eighteen classes.
pub const ROLE_RUNS: [(&str, [i32; 2]); 3] = [("mage", [128, 133]), ("thief", [134, 139]), ("warrior", [140, 145])];
/// The order a company walks in.
pub const ROLE_ORDER: [&str; 3] = ["warrior", "thief", "mage"];
/// A pilgrim's cycle with a holy day in reach goes to it this often.
pub const HOLY_CHANCE: f64 = 0.8;
/// The words of a company's name.
pub const COMPANY_WORDS: [&str; 12] = [
    "Lantern",
    "Iron",
    "Silver",
    "Wandering",
    "Grey",
    "Oaken",
    "Last",
    "Free",
    "Crimson",
    "Northern",
    "Hollow",
    "Bright",
];
pub const COMPANY_BEASTS: [&str; 8] = ["Ravens", "Wolves", "Hawks", "Stags", "Foxes", "Owls", "Bears", "Hounds"];
const COMP: f64 = 0x636f6d70 as f64;
const HOLY: f64 = 0x686f6c79 as f64;

/// `roleOf(cls)`: a class's run.
pub fn role_of(cls: Option<i32>) -> Option<&'static str> {
    let c = cls?;
    ROLE_RUNS.iter().find(|(_, [lo, hi])| c >= *lo && c <= *hi).map(|(r, _)| *r)
}

fn rank(cls: Option<i32>) -> usize {
    role_of(cls).and_then(|r| ROLE_ORDER.iter().position(|o| *o == r)).unwrap_or(ROLE_ORDER.len())
}

/// `byRole(members)`: warriors, thieves, mages, each in the order given.
pub fn by_role(members: &[Resident]) -> Vec<Resident> {
    let mut out = members.to_vec();
    out.sort_by_key(|m| rank(m.cls));
    out
}

/// A company: its key, its places (the roster's own entries, the first leads its trip), its name, and whether it is
/// the divers' (the roster's fourth rank).
#[derive(Clone, Debug, PartialEq)]
pub struct Company {
    pub key: String,
    pub places: Vec<Resident>,
    pub name: String,
    pub wide: bool,
}

/// `companiesOf(roster)`: a town's companies; a town of one adventurer keeps none.
pub fn companies_of(roster: &Roster) -> Vec<Company> {
    let mut advs: Vec<&Resident> = roster.list.iter().filter(|r| r.job == "adventurer").collect();
    dfo_js::sort_by(&mut advs, |a, b| (crate::town_js::order(a.slot - b.slot)) as i8 as f64);
    let mut got = Vec::new();
    let first: Vec<Resident> = advs.iter().filter(|r| r.slot < roster.wide_from).map(|r| (*r).clone()).collect();
    let wide: Vec<Resident> = advs.iter().filter(|r| r.slot >= roster.wide_from).map(|r| (*r).clone()).collect();
    deal_companies(first, &mut got, false);
    deal_companies(wide, &mut got, true);
    got
}

fn deal_companies(advs: Vec<Resident>, got: &mut Vec<Company>, wide: bool) {
    let max = if advs.len() >= COMPANY_CITY_ADVENTURERS { COMPANY_CITY_MAX } else { COMPANY_SIZE[1] };
    let mut left = advs;
    while left.len() >= 2 {
        let first = left.remove(0);
        let mut rng = lw_rng(&[f64::from(first.town), first.slot, COMP]);
        let size = min(left.len() as f64 + 1.0, roll_int(&mut rng, COMPANY_SIZE[0], max)) as usize;
        let mut places = vec![first];
        for _ in 1..size {
            let have: Vec<Option<&str>> = places.iter().map(|p| role_of(p.cls)).collect();
            let i = left.iter().position(|r| !have.contains(&role_of(r.cls))).unwrap_or(0);
            places.push(left.remove(i));
        }
        let key = format!("C{}.{}", places[0].town, got.len());
        let name = company_name(&key, &places[0].name, "");
        got.push(Company { key, places, name, wide });
    }
}

/// `companyName(key, first, town)`: "The <word> Company", "<beasts> of <town>", or "<first>'s company".
pub fn company_name(key: &str, first: &str, town: &str) -> String {
    let mut rng = lw_rng(&[f64::from(text_seed(key)), COMP]);
    let r = rng.next_f64();
    let word = pick_of(&mut rng, &COMPANY_WORDS).copied().unwrap_or_default();
    let beasts = pick_of(&mut rng, &COMPANY_BEASTS).copied().unwrap_or_default();
    let name = first.split(' ').next().unwrap_or_default();
    if r < 1.0 / 3.0 && !name.is_empty() {
        return format!("{name}'s company");
    }
    if r < 2.0 / 3.0 && !town.is_empty() {
        return format!("{beasts} of {town}");
    }
    format!("The {word} Company")
}

/// `namedIn(c, town)`: a company with its town's name in it.
pub fn named_in(c: &Company, town: &str) -> Company {
    let first = c.places.first().map_or("", |p| p.name.as_str());
    Company { name: company_name(&c.key, first, town), ..c.clone() }
}

/// `companyOfPlace(res, roster)`: the company a place belongs to (an adventurer's), or none.
pub fn company_of_place(res: &Resident, roster: &Roster) -> Option<Company> {
    if res.job != "adventurer" {
        return None;
    }
    companies_of(roster).into_iter().find(|c| c.places.iter().any(|p| p.slot == res.slot))
}

/// `headOf(members)`: the highest level of the members walking, the first of them on a tie.
pub fn head_of(members: &[Resident]) -> Option<&Resident> {
    members.iter().fold(None, |a: Option<&Resident>, m| match a {
        Some(a) if !(m.level > a.level) => Some(a),
        _ => Some(m),
    })
}

/// A holy day a pilgrim's cycle reaches: the temple town's place in the list, the day and the holiday's id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HolyDay {
    pub town: usize,
    pub day: f64,
    pub id: f64,
}

/// `holyDayOf(temples, day0, days)`: the first day inside a cycle (its second to its last but one) one of the temple
/// towns (`regions`, each its region, none -1) keeps as its region's own holy day, the earlier town first.
pub fn holy_day_of(regions: &[Option<f64>], day0: f64, days: f64) -> Option<HolyDay> {
    let mut d = day0 + 1.0;
    while d < day0 + days - 1.0 {
        if let Some(row) = holiday_on(day_of_year_from_minutes(d * DAY_MIN + 12.0 * 60.0)) {
            if row.region != 255.0 {
                for (i, r) in regions.iter().enumerate() {
                    if holiday_kept_in(&row, r.unwrap_or(-1.0)) {
                        return Some(HolyDay { town: i, day: d, id: row.id });
                    }
                }
            }
        }
        d += 1.0;
    }
    None
}

/// `holyDepartMin(home, day)`: the minute a town's pilgrims set out of a morning for a holy day.
pub fn holy_depart_min(map_id: f64, day: f64) -> f64 {
    6.0 * 60.0 + f64::from(lw_seed(&[f64::from(crate::town_js::u32_of(map_id)), day, HOLY]) % 90)
}

/// `holyDraw(res, k)`: a pilgrim's own draw for the holy day.
pub fn holy_draw(res: &Resident, k: f64) -> bool {
    lw_rng(&[f64::from(res.town), res.slot, k, HOLY]).next_f64() < HOLY_CHANCE
}
