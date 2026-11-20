//! The professions pages' own words and laws, ported from `src/ui/professions/craftHall.js` (`firstsLine`,
//! `firstBadge`, `owedName`) and `src/ui/professions/profPages.js` (`storesRows`, `storesSplit`, `makeWord`, `craftHead`, `inputLine`).
//! The figures they say (XP, grades, counts) come from the professions' rules through the state; these only lay them
//! out as the JS does.

/// `{n, number}` in en-US: thousands with commas.
pub fn number(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A track's first-time bonuses, `firstStanding`'s answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Standing {
    pub all: i64,
    pub spent: i64,
    pub share: i64,
    pub closed: bool,
}

/// `firstsLine`: '' when unknown (`None`).
pub fn firsts_line(s: Option<Standing>) -> String {
    let Some(s) = s else { return String::new() };
    if s.all == 0 {
        return "No first-time bonuses".into();
    }
    if s.closed {
        return format!(
            "First-time bonuses: {} of {} made. This craft can rise no further, so they pay nothing.",
            number(s.spent),
            number(s.all)
        );
    }
    format!("First-time bonuses: {} of {} made (+{} XP each)", number(s.spent), number(s.all), number(s.share))
}

/// `firstBadge`: a card's mark for an owed (`Some(true)`), spent (`Some(false)`) or unknown first.
pub fn first_badge(owed: Option<bool>) -> &'static str {
    match owed {
        Some(true) => "First-time bonus",
        Some(false) => "Made before",
        None => "",
    }
}

/// `OWED_KINDS_MAX`.
pub const OWED_KINDS_MAX: usize = 4;
/// `OWED_SHOWN`: the owed firsts listed before "Show all".
pub const OWED_SHOWN: usize = 8;

/// One owed first-time bonus (`owedOpenFirsts`' row).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OwedFirst {
    pub name: String,
    pub tier: i64,
    pub kinds: Vec<String>,
}

/// `Intl.ListFormat(en, { type: 'disjunction' })`.
fn or_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
    }
}

/// `owedName`.
pub fn owed_name(f: &OwedFirst) -> String {
    if f.kinds.len() > OWED_KINDS_MAX {
        return format!("{}, grade {} (any of {} kinds)", f.name, f.tier, number(f.kinds.len() as i64));
    }
    let kinds = or_list(&f.kinds);
    if kinds.is_empty() {
        format!("{}, grade {}", f.name, f.tier)
    } else {
        format!("{}, grade {} ({kinds})", f.name, f.tier)
    }
}

/// `makeWord`: a recipe row's state.
pub fn make_word(can: bool, raw: bool) -> &'static str {
    if can {
        "can make now"
    } else if raw {
        "can make from raw"
    } else {
        "needs materials"
    }
}

/// `rankWord`.
pub fn rank_word(rank: i64) -> String {
    format!("rank {rank}")
}

/// `craftHead`: "Iron Longsword - rank 0".
pub fn craft_head(name: &str, rank: i64) -> String {
    format!("{name} - rank {rank}")
}

/// `inputLine`: "Iron Ingot 2 / 3 (2 stored)".
pub fn input_line(name: &str, have: i64, need: i64) -> String {
    format!("{name} {} / {need} ({have} stored)", have.min(need))
}

/// One material in the Stores with the figures `storesRows` reads off its law (`material(key)`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoreEntry {
    pub material: String,
    pub name: String,
    pub family: Option<String>,
    pub tier: i64,
    pub value: i64,
    pub own: i64,
    pub bought: i64,
    pub gold: i64,
    pub loose: i64,
    pub carried: i64,
    pub uncounted: i64,
}

impl StoreEntry {
    /// `own + bought + gold + loose`.
    pub fn total(&self) -> i64 {
        self.own + self.bought + self.gold + self.loose
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StoresSort {
    #[default]
    Tier,
    Name,
    Count,
}

impl StoresSort {
    pub const ALL: [StoresSort; 3] = [StoresSort::Tier, StoresSort::Name, StoresSort::Count];

    pub fn word(self) -> &'static str {
        match self {
            StoresSort::Tier => "Sort by grade",
            StoresSort::Name => "Sort by name",
            StoresSort::Count => "Sort by count",
        }
    }
}

/// `localeCompare` for the names the Stores hold: case folded first, then as written.
fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b))
}

/// `storesRows`: the held materials matching the family and the search, in the sort's order.
pub fn stores_rows<'a>(
    stores: &'a [StoreEntry],
    family: Option<&str>,
    query: &str,
    sort: StoresSort,
) -> Vec<&'a StoreEntry> {
    let q = query.trim().to_lowercase();
    let mut rows: Vec<&StoreEntry> = stores
        .iter()
        .filter(|r| r.total() + r.carried + r.uncounted > 0)
        .filter(|r| family.is_none() || r.family.as_deref() == family)
        .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
        .collect();
    rows.sort_by(|a, b| match sort {
        StoresSort::Name => by_name(&a.name, &b.name),
        StoresSort::Count => b.total().cmp(&a.total()).then_with(|| by_name(&a.name, &b.name)),
        StoresSort::Tier => a.tier.cmp(&b.tier).then_with(|| by_name(&a.name, &b.name)),
    });
    rows
}

/// `storesSplit`: where a material's count came from. `withdrawable` is the law's `withdrawable(material)`.
pub fn stores_split(r: &StoreEntry, withdrawable: bool) -> String {
    let own = || format!("{} own", r.own);
    let bought = || format!("{} bought", r.bought);
    if r.gold == 0 && r.loose == 0 {
        return if r.bought != 0 { format!("{} · {}", own(), bought()) } else { "own".into() };
    }
    let from_pack = || {
        if withdrawable {
            format!("{} from your pack", r.loose)
        } else {
            format!("{} made from pack goods", r.loose)
        }
    };
    [
        (r.own != 0).then(own),
        (r.bought != 0).then(bought),
        (r.gold != 0).then(|| format!("{} bought with gold", r.gold)),
        (r.loose != 0).then(from_pack),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(number(1234567), "1,234,567");
        assert_eq!(number(-1000), "-1,000");
        assert_eq!(number(999), "999");
        let s = Standing { all: 221, spent: 12, share: 500, closed: false };
        assert_eq!(firsts_line(Some(s)), "First-time bonuses: 12 of 221 made (+500 XP each)");
        assert_eq!(firsts_line(None), "");
        let f = OwedFirst { name: "Longsword".into(), tier: 6, kinds: vec!["A".into(), "B".into(), "C".into()] };
        assert_eq!(owed_name(&f), "Longsword, grade 6 (A, B, or C)");
        assert_eq!(input_line("Iron Ingot", 2, 3), "Iron Ingot 2 / 3 (2 stored)");
    }

    #[test]
    fn stores_filter_and_sort() {
        let e = |m: &str, tier, own| StoreEntry {
            material: m.into(),
            name: m.into(),
            family: Some(if tier > 1 { "ore".into() } else { "wood".into() }),
            tier,
            own,
            ..StoreEntry::default()
        };
        let all = [e("Iron", 2, 5), e("Ash", 1, 9), e("Copper", 2, 1), e("Gone", 3, 0)];
        let names = |v: Vec<&StoreEntry>| v.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(stores_rows(&all, None, "", StoresSort::Tier)), ["Ash", "Copper", "Iron"]);
        assert_eq!(names(stores_rows(&all, None, "", StoresSort::Count)), ["Ash", "Iron", "Copper"]);
        assert_eq!(names(stores_rows(&all, Some("ore"), " IR ", StoresSort::Name)), ["Iron"]);
    }
}
