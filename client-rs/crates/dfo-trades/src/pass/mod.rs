//! The Battle Pass's law (`src/net/battlePassLaw.js`): a season's calendar and stages, the Aurum a deed finds, the
//! stages' challenges, the free and premium tracks of panels, and the pass's card as the account read carries it.
//! The account service reads the same law and decides; the page shows. The page's client is [`client`], the season in
//! the world [`world`] and its words [`words`], the Resonant Maul's record [`maul`], and the season host's rule parts
//! [`host`].

pub mod client;
pub mod host;
pub mod maul;
pub mod words;
pub mod world;

use serde_json::{json, Value};

const DAY_MS: f64 = 86_400_000.0;

/// One of a season's three stages of twenty days.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub key: &'static str,
    pub from_ms: f64,
    pub to_ms: f64,
}
/// A season: its id, its sixty days, when its tracks start selling (never closing), its stages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Season {
    pub id: &'static str,
    pub from_ms: f64,
    pub to_ms: f64,
    pub tracks_from_ms: f64,
    pub stages: [Stage; 3],
}
/// 10 November 2026, UTC.
const S1_FROM: f64 = 1_794_268_800_000.0;
const fn stage(key: &'static str, from_ms: f64) -> Stage {
    Stage { key, from_ms, to_ms: from_ms + 20.0 * DAY_MS }
}
/// `PASS_SEASONS`: Season One's tracks sell from 1 November, before its world begins.
pub const PASS_SEASONS: [Season; 1] = [Season {
    id: "s1",
    from_ms: S1_FROM,
    to_ms: S1_FROM + 60.0 * DAY_MS,
    tracks_from_ms: 1_793_491_200_000.0,
    stages: [
        stage("tremor", S1_FROM),
        stage("halls", S1_FROM + 20.0 * DAY_MS),
        stage("heart", S1_FROM + 40.0 * DAY_MS),
    ],
}];
/// `passSeasonById(id)`.
pub fn pass_season_by_id(id: &str) -> Option<&'static Season> {
    PASS_SEASONS.iter().find(|s| s.id == id)
}
/// `passSeasonAt(nowMs)`: the season inside its sixty days.
pub fn pass_season_at(now_ms: f64) -> Option<&'static Season> {
    if !now_ms.is_finite() {
        return None;
    }
    PASS_SEASONS.iter().find(|s| now_ms >= s.from_ms && now_ms < s.to_ms)
}
/// `passSeasonShown(nowMs)`: running, else the next, else the last that ran.
pub fn pass_season_shown(now_ms: f64) -> Option<&'static Season> {
    pass_season_at(now_ms).or_else(|| PASS_SEASONS.iter().find(|s| s.from_ms > now_ms)).or(PASS_SEASONS.last())
}
/// `passStageAt(season, nowMs)`: -1 before it, the last stage's after it ends.
pub fn pass_stage_at(season: Option<&Season>, now_ms: f64) -> i64 {
    let Some(s) = season else { return -1 };
    if !now_ms.is_finite() || now_ms < s.from_ms {
        return -1;
    }
    let mut i = 0;
    while i + 1 < s.stages.len() && now_ms >= s.stages[i + 1].from_ms {
        i += 1;
    }
    i as i64
}
/// `passOpen(season, nowMs)`: inside its days.
pub fn pass_open(season: Option<&Season>, now_ms: f64) -> bool {
    season.is_some_and(|s| now_ms.is_finite() && now_ms >= s.from_ms && now_ms < s.to_ms)
}
/// `passTracksOpen(season, nowMs)`: from its `tracksFromMs`, for good.
pub fn pass_tracks_open(season: Option<&Season>, now_ms: f64) -> bool {
    season.is_some_and(|s| now_ms.is_finite() && now_ms >= s.tracks_from_ms)
}

/// `PASS_SOURCES`: the Aurum a deed finds, by its source.
pub const PASS_SOURCES: [(&str, f64); 14] = [
    ("foe", 1.0),
    ("undead", 1.0),
    ("daedra", 1.0),
    ("elite", 4.0),
    ("construct", 2.0),
    ("gather", 1.0),
    ("make", 1.0),
    ("loot", 1.0),
    ("tavern", 3.0),
    ("sea", 3.0),
    ("world", 8.0),
    ("endgame", 20.0),
    ("quest", 10.0),
    ("bounty", 10.0),
];
pub fn is_pass_source(s: &str) -> bool {
    PASS_SOURCES.iter().any(|r| r.0 == s)
}
/// The season's constructs: the Centurion Sphere, the Iron Golem and the Steam Centurion.
pub const PASS_CONSTRUCT_MOBILES: [f64; 3] = [289.0, 270.0, 290.0];
pub const PASS_DAY_ASKS: f64 = 2000.0;
pub const PASS_DAY_AURUM: f64 = 100.0;
/// When finds start paying: with Season One's tracks. They never stop.
pub const PASS_FINDS_FROM_MS: f64 = PASS_SEASONS[0].tracks_from_ms;
/// `passFindAurum(source, dayAurum)`: the source's Aurum under what is left of the day's bound.
pub fn pass_find_aurum(source: &str, day_aurum: f64) -> f64 {
    let Some(r) = PASS_SOURCES.iter().find(|r| r.0 == source) else { return 0.0 };
    let found = if day_aurum.is_nan() { 0.0 } else { day_aurum.max(0.0) };
    r.1.min((PASS_DAY_AURUM - found).max(0.0))
}

/// A stage's challenge: its sources' deeds counted while its stage runs, its Aurum paid once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Challenge {
    pub stage: i64,
    pub key: &'static str,
    pub sources: &'static [&'static str],
    pub n: f64,
    pub aurum: f64,
}
const FOES: &[&str] = &["foe", "undead", "daedra", "elite", "construct"];
const fn ch(stage: i64, key: &'static str, sources: &'static [&'static str], n: f64, aurum: f64) -> Challenge {
    Challenge { stage, key, sources, n, aurum }
}
pub const PASS_CHALLENGES: [Challenge; 15] = [
    ch(0, "tremor-foes", FOES, 100.0, 100.0),
    ch(0, "tremor-constructs", &["construct"], 25.0, 150.0),
    ch(0, "tremor-gather", &["gather"], 60.0, 60.0),
    ch(0, "tremor-tavern", &["tavern"], 3.0, 60.0),
    ch(0, "tremor-endgame", &["endgame"], 1.0, 100.0),
    ch(1, "halls-constructs", &["construct"], 60.0, 150.0),
    ch(1, "halls-elites", &["elite"], 10.0, 100.0),
    ch(1, "halls-make", &["make", "loot"], 30.0, 60.0),
    ch(1, "halls-world", &["world", "quest", "bounty"], 6.0, 100.0),
    ch(1, "halls-endgame", &["endgame"], 3.0, 150.0),
    ch(2, "heart-constructs", &["construct"], 100.0, 200.0),
    ch(2, "heart-foes", FOES, 300.0, 150.0),
    ch(2, "heart-sea", &["sea", "gather"], 40.0, 60.0),
    ch(2, "heart-world", &["world", "quest", "bounty"], 8.0, 100.0),
    ch(2, "heart-endgame", &["endgame"], 5.0, 200.0),
];
/// `passChallengeOf(key)`.
pub fn pass_challenge_of(key: &str) -> Option<&'static Challenge> {
    PASS_CHALLENGES.iter().find(|c| c.key == key)
}

/// A panel's item: its grant (`kind:key`) and its price in Aurum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassItem {
    pub grant: &'static str,
    pub aurum: f64,
}
/// A panel: open once its track has had `open` Aurum spent on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub open: f64,
    pub items: &'static [PassItem],
}
const fn it(grant: &'static str, aurum: f64) -> PassItem {
    PassItem { grant, aurum }
}
pub const PASS_TRACKS: [&str; 2] = ["free", "premium"];
const S1_FREE: [Panel; 3] = [
    Panel { open: 0.0, items: &[it("glyph:cog", 200.0), it("icon:aetherium", 300.0)] },
    Panel { open: 300.0, items: &[it("title:tremorborn", 400.0), it("portal:brass", 700.0)] },
    Panel { open: 1000.0, items: &[it("kill:tonal", 700.0)] },
];
const S1_PREMIUM: [Panel; 4] = [
    Panel {
        open: 0.0,
        items: &[it("glyph:tonalfork", 200.0), it("icon:lexicon", 300.0), it("aura:aetherium", 1000.0)],
    },
    Panel {
        open: 600.0,
        items: &[
            it("icon:gearheart", 400.0),
            it("glyph:gearcrown", 300.0),
            it("title:heartwaker", 600.0),
            it("aura:gildedcoil", 1200.0),
        ],
    },
    Panel { open: 2000.0, items: &[it("title:numidiumecho", 800.0), it("mount:automaton", 1600.0)] },
    // the capstone opens at what every item before it costs, so only once all are bought
    Panel { open: 6400.0, items: &[it("aura:aetherwings", 2000.0)] },
];
/// The Aurum that opens a season's premium track, once.
pub const PASS_PREMIUM_AURUM: [(&str, f64); 1] = [("s1", 1000.0)];
/// `passPanelsOf(season, track)`.
pub fn pass_panels_of(season: &str, track: &str) -> &'static [Panel] {
    match (season, track) {
        ("s1", "free") => &S1_FREE,
        ("s1", "premium") => &S1_PREMIUM,
        _ => &[],
    }
}
/// Where an item stands (`passItemOf`).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemAt {
    pub season: String,
    pub track: &'static str,
    pub panel: usize,
    pub open: f64,
    pub aurum: f64,
}
pub fn pass_item_of(season: &str, grant: &str) -> Option<ItemAt> {
    for track in PASS_TRACKS {
        for (p, panel) in pass_panels_of(season, track).iter().enumerate() {
            if let Some(x) = panel.items.iter().find(|x| x.grant == grant) {
                return Some(ItemAt { season: season.into(), track, panel: p, open: panel.open, aurum: x.aurum });
            }
        }
    }
    None
}
/// `passSpentOn(season, track, bought)`.
pub fn pass_spent_on(season: &str, track: &str, bought: &[String]) -> f64 {
    pass_panels_of(season, track)
        .iter()
        .flat_map(|p| p.items.iter())
        .fold(0.0, |a, x| a + if bought.iter().any(|b| b == x.grant) { x.aurum } else { 0.0 })
}
/// `passPanelOpen(season, track, p, bought)`.
pub fn pass_panel_open(season: &str, track: &str, p: f64, bought: &[String]) -> bool {
    let panels = pass_panels_of(season, track);
    p >= 0.0
        && p < panels.len() as f64
        && p.fract() == 0.0
        && pass_spent_on(season, track, bought) >= panels[p as usize].open
}
/// `passBuyBlock`: why an item cannot be bought (`item`, `soon`, `held`, `track`, `panel`), or none.
pub fn pass_buy_block(
    season: &str,
    grant: &str,
    premium: bool,
    bought: &[String],
    now_ms: f64,
) -> Option<&'static str> {
    let (Some(at), Some(s)) = (pass_item_of(season, grant), pass_season_by_id(season)) else {
        return Some("item");
    };
    if !pass_tracks_open(Some(s), now_ms) {
        return Some("soon");
    }
    if bought.iter().any(|b| b == grant) {
        return Some("held");
    }
    if at.track == "premium" && !premium {
        return Some("track");
    }
    if !pass_panel_open(season, at.track, at.panel as f64, bought) {
        return Some("panel");
    }
    None
}
/// `PASS_ALL_GRANTS`: every grant a track sells, in any season.
pub fn pass_all_grants() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for s in PASS_SEASONS {
        for t in PASS_TRACKS {
            for p in pass_panels_of(s.id, t) {
                for x in p.items {
                    if !out.contains(&x.grant) {
                        out.push(x.grant);
                    }
                }
            }
        }
    }
    out
}
/// `passItemsOf(v)`: the grants an account holds (its `pass_items`, space-separated), known ones once each.
pub fn pass_items_of(v: &str) -> Vec<String> {
    let all = pass_all_grants();
    let mut out: Vec<String> = Vec::new();
    for g in v.split(' ') {
        if all.contains(&g) && !out.iter().any(|o| o == g) {
            out.push(g.into());
        }
    }
    out
}
/// `passKeysOf(items, kind)`: the keys of one kind among the grants held.
pub fn pass_keys_of(items: &[String], kind: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for g in items {
        let (head, key) = match g.find(':') {
            Some(i) => (&g[..i], &g[i + 1..]),
            // JS: slice(0, -1) and slice(0)
            None => (g.char_indices().last().map_or("", |(i, _)| &g[..i]), g.as_str()),
        };
        if head == kind && !out.iter().any(|o| o == key) {
            out.push(key.into());
        }
    }
    out
}

/// `passCardOf(c)`: the pass's card as the account read carries it, checked on the way in; none for anything else.
/// Answered as the JS's object.
pub fn pass_card_of(c: &Value) -> Option<Value> {
    let season = c.get("season").and_then(Value::as_str).and_then(pass_season_by_id)?;
    let whole = |v: Option<&Value>, max: f64| {
        v.and_then(Value::as_f64)
            .filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x <= max && x.abs() <= 9_007_199_254_740_991.0)
            .unwrap_or(0.0)
    };
    let stage = c
        .get("stage")
        .and_then(Value::as_f64)
        .filter(|s| s.fract() == 0.0 && *s >= -1.0 && *s < season.stages.len() as f64)
        .unwrap_or(-1.0);
    let mut bought: Vec<&str> = Vec::new();
    for g in c.get("bought").and_then(Value::as_array).into_iter().flatten() {
        if let Some(g) = g.as_str() {
            if pass_item_of(season.id, g).is_some() && !bought.contains(&g) {
                bought.push(g);
            }
        }
    }
    let rows = c.get("challenges").and_then(Value::as_array).cloned().unwrap_or_default();
    let spent = match c.get("spent") {
        Some(s) if s.is_object() || s.is_array() => {
            json!({"free": whole(s.get("free"), 1e9), "premium": whole(s.get("premium"), 1e9)})
        }
        _ => Value::Null,
    };
    let challenges: Vec<Value> = PASS_CHALLENGES
        .iter()
        .map(|k| {
            let g = rows.iter().find(|x| x.get("key").and_then(Value::as_str) == Some(k.key));
            json!({"key": k.key, "n": whole(g.and_then(|g| g.get("n")), 1e6).min(k.n),
                "paid": g.and_then(|g| g.get("paid")) == Some(&Value::Bool(true))})
        })
        .collect();
    Some(json!({
        "season": season.id,
        "open": c.get("open") == Some(&Value::Bool(true)),
        "stage": stage,
        "tracks": {"free": true, "premium": c.get("tracks").and_then(|t| t.get("premium")) == Some(&Value::Bool(true))},
        "bought": bought,
        "today": whole(c.get("today"), PASS_DAY_AURUM),
        "dayMax": PASS_DAY_AURUM,
        "spent": spent,
        "challenges": challenges,
    }))
}
