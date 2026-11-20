//! The arena online as law, the parts the client reads: the rooms, the season, the queue's pairing, the banners, the
//! ladder and its fighters, the referee's caps, and the words both ways. Ported from `src/net/arena/arenaLaw.js`.
//! The rating's arithmetic and a private session's clock are the servers' alone and not here.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js;

// ── the rooms ──

/// `ARENA_HALL`.
pub const ARENA_HALL: &str = "arena:hall";

/// `ARENA_BOUT_ID_RE`: a bout's id, 16 lower hex.
pub fn arena_bout_id_ok(s: &str) -> bool {
    js::lower_hex(s, 16)
}

/// `isArenaHall`.
pub fn is_arena_hall(key: &str) -> bool {
    key == ARENA_HALL
}

/// `isArenaBoutRoom`: `arena:b<16 hex>`.
pub fn is_arena_bout_room(key: &str) -> bool {
    key.strip_prefix("arena:b").is_some_and(arena_bout_id_ok)
}

/// `ARENA_EX_ROOM_RE`'s hour: `0` or up to nine digits with no leading zero.
fn ex_hour_digits(h: &str) -> bool {
    !h.is_empty() && h.len() <= 9 && h.bytes().all(|b| b.is_ascii_digit()) && (h == "0" || !h.starts_with('0'))
}

/// `isArenaExhibitionRoom`: `arena:x<hour>`.
pub fn is_arena_exhibition_room(key: &str) -> bool {
    key.strip_prefix("arena:x").is_some_and(ex_hour_digits)
}

/// `arenaExhibitionRoom`: the room of a game hour (whole, never below zero).
pub fn arena_exhibition_room(hour: f64) -> String {
    let h = if hour.is_nan() { 0.0 } else { hour.floor().max(0.0) };
    format!("arena:x{}", js::int_string(h))
}

/// `arenaExhibitionHourOf`: the hour out of an exhibition room's key.
pub fn arena_exhibition_hour_of(key: &str) -> Option<u32> {
    key.strip_prefix("arena:x").filter(|h| ex_hour_digits(h)).and_then(|h| h.parse().ok())
}

/// `ARENA_PRIVATE_CODE_ALPHABET`: no letter or digit read as another.
pub const ARENA_PRIVATE_CODE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// `ARENA_PRIVATE_CODE_LEN`.
pub const ARENA_PRIVATE_CODE_LEN: usize = 6;

/// `ARENA_PRIVATE_CODE_RE`.
pub fn arena_private_code_ok(s: &str) -> bool {
    s.len() == ARENA_PRIVATE_CODE_LEN && s.bytes().all(|b| ARENA_PRIVATE_CODE_ALPHABET.as_bytes().contains(&b))
}

/// `isArenaPrivateRoom`: `arena:p<code>`.
pub fn is_arena_private_room(key: &str) -> bool {
    key.strip_prefix("arena:p").is_some_and(arena_private_code_ok)
}

/// `arenaPrivateRoom`.
pub fn arena_private_room(code: &str) -> String {
    format!("arena:p{code}")
}

/// `arenaPrivateCodeOf`.
pub fn arena_private_code_of(key: &str) -> Option<&str> {
    key.strip_prefix("arena:p").filter(|c| arena_private_code_ok(c))
}

/// `privateCodeTyped`: upper-cased, its spaces and dashes gone, twelve characters at most - valid or not.
pub fn private_code_typed(s: &str) -> String {
    let up: String = s.to_uppercase().chars().filter(|c| !js::js_space(*c) && *c != '-').collect();
    js::utf16_prefix(&up, 12)
}

/// `arenaPrivateCode`: a fresh code off `bytes(n)` (the caller's CSPRNG) - a byte below 248 is a letter, the rest
/// thrown back, so no letter is likelier than another.
pub fn arena_private_code(mut bytes: impl FnMut(usize) -> Vec<u8>) -> String {
    let a = ARENA_PRIVATE_CODE_ALPHABET.as_bytes();
    let mut out = String::new();
    let mut tries = 0;
    while out.len() < ARENA_PRIVATE_CODE_LEN && tries < 64 {
        for b in bytes(ARENA_PRIVATE_CODE_LEN) {
            if (b as usize) < a.len() * 8 && out.len() < ARENA_PRIVATE_CODE_LEN {
                out.push(a[b as usize % a.len()] as char);
            }
        }
        tries += 1;
    }
    out
}

/// `isArenaFloorRoom`: a bout's, the hour's exhibition's or a private session's room.
pub fn is_arena_floor_room(key: &str) -> bool {
    is_arena_bout_room(key) || is_arena_exhibition_room(key) || is_arena_private_room(key)
}

/// `isArenaRoom`.
pub fn is_arena_room(key: &str) -> bool {
    is_arena_hall(key) || is_arena_floor_room(key)
}

/// `arenaBoutRoom`.
pub fn arena_bout_room(id: &str) -> String {
    format!("arena:b{id}")
}

/// `arenaBoutIdOf`.
pub fn arena_bout_id_of(key: &str) -> Option<&str> {
    if is_arena_bout_room(key) {
        key.get(7..)
    } else {
        None
    }
}

/// `arenaFloorRoomOf`: the room a floor's instance stands in, by the bout it was entered for.
pub fn arena_floor_room_of(o: &str) -> Option<String> {
    if arena_bout_id_ok(o) {
        return Some(arena_bout_room(o));
    }
    let k = format!("arena:{o}");
    (is_arena_exhibition_room(&k) || is_arena_private_room(&k)).then_some(k)
}

// ── the season ──

/// `ARENA_SEASON_EPOCH_S`: Monday 2026-09-28 00:00 UTC.
pub const ARENA_SEASON_EPOCH_S: f64 = 1_790_553_600.0;
/// `ARENA_SEASON_S`: eight weeks.
pub const ARENA_SEASON_S: f64 = 8.0 * 7.0 * 24.0 * 3600.0;
/// `ARENA_WEEK_S`.
pub const ARENA_WEEK_S: f64 = 7.0 * 24.0 * 3600.0;

fn whole_s(now_s: f64) -> f64 {
    if now_s.is_nan() {
        0.0
    } else {
        now_s.floor()
    }
}

/// `arenaSeasonOf`: the season holding `now_s` (1 the first).
pub fn arena_season_of(now_s: f64) -> f64 {
    js_max(1.0, ((whole_s(now_s) - ARENA_SEASON_EPOCH_S) / ARENA_SEASON_S).floor() + 1.0)
}

/// `arenaSeasonEndsS`: when a season ends, epoch seconds.
pub fn arena_season_ends_s(season: f64) -> f64 {
    ARENA_SEASON_EPOCH_S + js_max(1.0, season.floor()) * ARENA_SEASON_S
}

/// `arenaWeekOf`: the arena week holding `now_s` (0 the epoch's).
pub fn arena_week_of(now_s: f64) -> f64 {
    js_max(0.0, ((whole_s(now_s) - ARENA_SEASON_EPOCH_S) / ARENA_WEEK_S).floor())
}

/// `arenaSeasonDay`: a season's day, 1..56.
pub fn arena_season_day(now_s: f64) -> f64 {
    let d = (whole_s(now_s) - ARENA_SEASON_EPOCH_S) % ARENA_SEASON_S;
    (((d + ARENA_SEASON_S) % ARENA_SEASON_S) / 86400.0).floor() + 1.0
}

fn js_max(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::max(a, b)
}

// ── the rating's bounds (the arithmetic is the account service's) ──

/// `ARENA_ELO_START`.
pub const ARENA_ELO_START: i64 = 1000;
/// `ARENA_ELO_MIN`.
pub const ARENA_ELO_MIN: i64 = 100;
/// `ARENA_ELO_MAX`.
pub const ARENA_ELO_MAX: i64 = 4000;

// ── the queue ──

/// `MATCH_BAND_START`.
pub const MATCH_BAND_START: f64 = 100.0;
/// `MATCH_BAND_STEP`.
pub const MATCH_BAND_STEP: f64 = 100.0;
/// `MATCH_WIDEN_MS`.
pub const MATCH_WIDEN_MS: f64 = 10_000.0;
/// `MATCH_BAND_MAX`.
pub const MATCH_BAND_MAX: f64 = ARENA_ELO_MAX as f64;
/// `MATCH_ACCEPT_MS`: an offered bout waits this long for both.
pub const MATCH_ACCEPT_MS: f64 = 20_000.0;
/// `MATCH_QUEUE_MAX`.
pub const MATCH_QUEUE_MAX: i64 = 256;

/// `matchBand`: a fighter's band after `wait_ms` in the queue.
pub fn match_band(wait_ms: f64) -> f64 {
    let w = if wait_ms.is_nan() { 0.0 } else { wait_ms.max(0.0) };
    MATCH_BAND_MAX.min(MATCH_BAND_START + MATCH_BAND_STEP * (w / MATCH_WIDEN_MS).floor())
}

/// One fighter waiting in the queue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueEntry {
    /// The account.
    pub sub: String,
    /// Its rating.
    pub rating: f64,
    /// When it joined.
    pub at: f64,
    /// It seeks a casual bout.
    #[serde(default)]
    pub casual: bool,
}

/// `pairQueue`: the pairs the queue makes now - oldest first, each with the nearest rating both bands admit, never a
/// fighter twice, never a pair `apart` keeps apart, a casual seeker only with another. Indices into `queue`.
pub fn pair_queue(queue: &[QueueEntry], now: f64, apart: impl Fn(&str, &str) -> bool) -> Vec<(usize, usize)> {
    let mut list: Vec<usize> = (0..queue.len()).collect();
    dfo_js::sort_by(&mut list, |&x, &y| {
        let (x, y) = (&queue[x], &queue[y]);
        let d = x.at - y.at;
        if d != 0.0 && !d.is_nan() {
            d
        } else if dfo_js::utf16_cmp(&x.sub, &y.sub).is_lt() {
            -1.0
        } else {
            1.0
        }
    });
    let mut taken: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for &ai in &list {
        let a = &queue[ai];
        if taken.contains(&a.sub.as_str()) {
            continue;
        }
        let mut best: Option<usize> = None;
        let mut gap = f64::INFINITY;
        for &bi in &list {
            let b = &queue[bi];
            if bi == ai
                || b.sub == a.sub
                || taken.contains(&b.sub.as_str())
                || apart(&a.sub, &b.sub)
                || a.casual != b.casual
            {
                continue;
            }
            let d = (a.rating - b.rating).abs();
            if d > match_band(now - a.at).min(match_band(now - b.at)) {
                continue;
            }
            if d < gap || (d == gap && best.is_some_and(|x| b.at < queue[x].at)) {
                best = Some(bi);
                gap = d;
            }
        }
        let Some(bi) = best else { continue };
        taken.push(&a.sub);
        taken.push(&queue[bi].sub);
        out.push((ai, bi));
    }
    out
}

// ── the teams ──

/// `ARENA_BANNERS`.
pub const ARENA_BANNERS: [&str; 2] = ["red", "blue"];
/// `ARENA_EX_BANNERS`: the hour's exhibition's banners by side.
pub const ARENA_EX_BANNERS: [&str; 2] = ["red", "blue"];

/// `bannerClaim`: 'red' or 'blue', None for anything else (cosmetic: never a refusal).
pub fn banner_claim(b: Option<&Value>) -> Option<&'static str> {
    let s = b?.as_str()?;
    ARENA_BANNERS.iter().copied().find(|x| *x == s)
}

/// `ARENA_TEAM_POINTS`: a season's team points `(bout, champion, grand, pvp)`.
pub const ARENA_TEAM_POINTS: (i64, i64, i64, i64) = (1, 3, 10, 2);

// ── the ladder ──

/// `ARENA_TIERS`.
pub const ARENA_TIERS: i64 = 10;
/// `ARENA_TIER_BOUTS`: a tier's bouts before its champion.
pub const ARENA_TIER_BOUTS: i64 = 3;
/// `ARENA_FREE_TIER`: the Grand Melee's tier.
pub const ARENA_FREE_TIER: i64 = 9;
/// `ARENA_BEAST_TIER`.
pub const ARENA_BEAST_TIER: i64 = 5;

/// One opponent of a ladder bout: `(mobile, level)` - a monster's level None (its own).
pub type LadderFoe = (i64, Option<i64>);

/// `ARENA_LADDER_SPEC`: the ten tiers' bouts (three and the champion), each a list of opponents.
pub const ARENA_LADDER_SPEC: [[&[LadderFoe]; 4]; 10] = [
    [&[(138, Some(1))], &[(136, Some(2))], &[(143, Some(3))], &[(143, Some(3))]],
    [&[(144, Some(3))], &[(140, Some(4))], &[(141, Some(5))], &[(145, Some(5))]],
    [&[(129, Some(5))], &[(133, Some(6))], &[(142, Some(7))], &[(130, Some(7))]],
    [&[(145, Some(7))], &[(143, Some(8))], &[(132, Some(9))], &[(139, Some(9))]],
    [&[(130, Some(9))], &[(131, Some(10))], &[(144, Some(11))], &[(144, Some(11)), (144, Some(11))]],
    [&[(4, None)], &[(5, None)], &[(20, None)], &[(2, None)]],
    [&[(145, Some(13))], &[(129, Some(14))], &[(133, Some(15))], &[(24, None)]],
    [&[(139, Some(15))], &[(130, Some(16))], &[(140, Some(17))], &[(29, None)]],
    [
        &[(145, Some(17)), (132, Some(17))],
        &[(144, Some(18)), (128, Some(18))],
        &[(145, Some(19)), (128, Some(19))],
        &[(28, None)],
    ],
    [
        &[(145, Some(20)), (144, Some(20)), (132, Some(20))],
        &[(139, Some(21)), (130, Some(21)), (140, Some(21))],
        &[(28, None), (29, None), (24, None)],
        &[(36, None)],
    ],
];

/// `ARENA_BEASTS`: a monster's `[level, minHealth, maxHealth, minDamage, maxDamage]`.
pub fn arena_beast(mobile: i64) -> Option<[i64; 5]> {
    Some(match mobile {
        2 => [3, 12, 26, 1, 8],
        4 => [4, 13, 34, 1, 8],
        5 => [4, 13, 34, 1, 10],
        20 => [12, 18, 74, 15, 25],
        24 => [16, 20, 90, 5, 50],
        28 => [19, 28, 154, 20, 50],
        29 => [19, 27, 146, 15, 50],
        36 => [16, 25, 130, 5, 15],
        _ => return None,
    })
}

/// `CLASS_HP_BASE`.
pub const CLASS_HP_BASE: i64 = 10;
/// `CLASS_HP_PER_LEVEL`.
pub const CLASS_HP_PER_LEVEL: i64 = 8;
/// `ARENA_CLASS_SPEED`, m/s.
pub const ARENA_CLASS_SPEED: f64 = 5.0;
/// `ARENA_BEAST_SPEED`, m/s.
pub const ARENA_BEAST_SPEED: f64 = 6.0;
/// `ARENA_ELITE_HP_MULT`.
pub const ARENA_ELITE_HP_MULT: i64 = 5;
/// `ARENA_ELITE_DMG_MULT`.
pub const ARENA_ELITE_DMG_MULT: i64 = 3;

/// One AI fighter's body as the relay runs it (`arenaFoeStats`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoeStats {
    /// Its mobile.
    pub mobile: i64,
    /// Its level.
    pub level: i64,
    /// Its health.
    pub hp: i64,
    /// Its blow's least and most.
    pub dmg: [i64; 2],
    /// Its run, m/s.
    pub speed: f64,
    /// Its blows apart, ms.
    pub every: i64,
    /// Its wind-up, ms.
    pub windup: i64,
    /// Its reach, m.
    pub reach: f64,
    /// A beast.
    pub beast: bool,
    /// A tier's champion.
    pub elite: bool,
}

/// `arenaFoeStats`: one AI fighter's body; `elite` a tier champion's.
pub fn arena_foe_stats(mobile: i64, level: Option<i64>, elite: bool) -> FoeStats {
    let (hm, dm) = if elite { (ARENA_ELITE_HP_MULT, ARENA_ELITE_DMG_MULT) } else { (1, 1) };
    if let Some([lv, min_h, max_h, min_d, max_d]) = arena_beast(mobile) {
        return FoeStats {
            mobile,
            level: lv,
            hp: js::round((min_h + max_h) as f64 / 2.0) as i64 * hm,
            dmg: [min_d * dm, max_d * dm],
            speed: ARENA_BEAST_SPEED,
            every: 1300,
            windup: 350,
            reach: 2.4,
            beast: true,
            elite,
        };
    }
    let lv = level.unwrap_or(1).max(1);
    FoeStats {
        mobile,
        level: lv,
        hp: (CLASS_HP_BASE + CLASS_HP_PER_LEVEL * lv) * hm,
        dmg: [(1 + lv.div_euclid(4)) * dm, (6 + lv) * dm],
        speed: ARENA_CLASS_SPEED,
        every: 1500,
        windup: 450,
        reach: 2.3,
        beast: false,
        elite,
    }
}

/// One ladder bout (`arenaLadderBout`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LadderBout {
    /// Its tier.
    pub tier: i64,
    /// Its bout (3 the champion).
    pub bout: i64,
    /// The tier's champion.
    pub champion: bool,
    /// The Grand Champion.
    pub grand: bool,
    /// Every fighter for themselves.
    pub free: bool,
    /// Its opponents' bodies.
    pub foes: Vec<FoeStats>,
}

/// `arenaLadderBout`: bout `bout` (0..2, 3 the champion) of `tier` (0..9), or None.
pub fn arena_ladder_bout(tier: i64, bout: i64) -> Option<LadderBout> {
    let list = ARENA_LADDER_SPEC.get(usize::try_from(tier).ok()?)?.get(usize::try_from(bout).ok()?)?;
    let champion = bout == ARENA_TIER_BOUTS;
    Some(LadderBout {
        tier,
        bout,
        champion,
        grand: champion && tier == ARENA_TIERS - 1,
        free: tier == ARENA_FREE_TIER && bout < ARENA_TIER_BOUTS,
        foes: list.iter().map(|&(m, l)| arena_foe_stats(m, l, champion)).collect(),
    })
}

/// `ARENA_BLOW_SHAPES`: the telegraphed blows on the wire.
pub const ARENA_BLOW_SHAPES: [&str; 3] = ["lunge", "sweep", "slam"];
/// `LADDER_JUDGES_SHARE`.
pub const LADDER_JUDGES_SHARE: f64 = 0.5;

/// `ARENA_TICKET_RE`: a ladder attempt's ticket, 16 lower hex.
pub fn arena_ticket_ok(s: &str) -> bool {
    js::lower_hex(s, 16)
}

/// `ARENA_ATTEMPT_LIFE_S`.
pub const ARENA_ATTEMPT_LIFE_S: i64 = 600;

/// `ladderKey`: `tier * 4 + bout`.
pub fn ladder_key(tier: f64, bout: f64) -> f64 {
    tier * (ARENA_TIER_BOUTS + 1) as f64 + bout
}

/// The account's record on the ladder as the window reads it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LadderRecord {
    /// Bouts won.
    pub wins: i64,
    /// Bouts lost.
    pub losses: i64,
    /// Yields.
    pub yields: i64,
    /// Falls.
    pub falls: i64,
    /// Ring-outs.
    pub ringouts: i64,
    /// Purses (always 0 online).
    pub purses: i64,
    /// The streak.
    pub streak: i64,
    /// The best streak.
    pub best: i64,
}

/// The account's ladder in the save ladder's shape (`arenaLadderOf`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaLadder {
    /// The shape's version.
    pub v: i64,
    /// The tier it fights in.
    pub tier: i64,
    /// The bouts won in it.
    pub won: i64,
    /// The champions beaten, by tier.
    pub champs: Vec<bool>,
    /// The Grand Champion fallen.
    pub grand: bool,
    /// The record.
    pub record: LadderRecord,
}

/// `arenaLadderOf`: the account's ladder from the bouts it won (`(tier, bout)` each) and its record (`{ wins, ... }`)
/// - only the climb in order counts.
pub fn arena_ladder_of(won: &[(f64, f64)], record: &Value) -> ArenaLadder {
    let have: Vec<f64> = won.iter().map(|&(t, b)| ladder_key(t, b)).collect();
    let has = |k: i64| have.contains(&(k as f64));
    let total = ARENA_TIERS * (ARENA_TIER_BOUTS + 1);
    let mut k = 0;
    while k < total && has(k) {
        k += 1;
    }
    let grand = k >= total;
    let tier = if grand { ARENA_TIERS - 1 } else { k / (ARENA_TIER_BOUTS + 1) };
    let champs = (0..ARENA_TIERS)
        .map(|i| {
            let ck = i * (ARENA_TIER_BOUTS + 1) + ARENA_TIER_BOUTS;
            has(ck) && ck < k
        })
        .collect();
    let int = |f: &str| js::safe_int_of(record.get(f)).filter(|v| *v > 0).unwrap_or(0);
    ArenaLadder {
        v: 1,
        tier,
        won: if grand { ARENA_TIER_BOUTS } else { k % (ARENA_TIER_BOUTS + 1) },
        champs,
        grand,
        record: LadderRecord {
            wins: int("wins"),
            losses: int("losses"),
            yields: int("yields"),
            falls: int("falls"),
            ringouts: int("ringouts"),
            purses: 0,
            streak: int("streak"),
            best: int("best"),
        },
    }
}

// ── the referee ──

/// `ARENA_LV_MIN`.
pub const ARENA_LV_MIN: f64 = 1.0;
/// `ARENA_LV_MAX`.
pub const ARENA_LV_MAX: f64 = 60.0;

/// `arenaLv`: the Renown level a vitality reads, bounded.
pub fn arena_lv(lv: f64) -> f64 {
    ARENA_LV_MIN.max(ARENA_LV_MAX.min(if lv.is_finite() { lv.floor() } else { ARENA_LV_MIN }))
}

/// `PVE_HP_MIN`.
pub const PVE_HP_MIN: f64 = 10.0;
/// `PVE_HP_MAX`.
pub const PVE_HP_MAX: f64 = 2000.0;

/// `ladderVitalityAt`: a ladder fighter's vitality at a level, bounded.
pub fn ladder_vitality_at(level: f64) -> f64 {
    let l = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    PVE_HP_MIN.max(PVE_HP_MAX.min(25.0 + 30.0 * l.floor().max(1.0)))
}

/// `ARENA_CL_MIN`.
pub const ARENA_CL_MIN: i64 = 1;
/// `ARENA_CL_MAX`.
pub const ARENA_CL_MAX: i64 = 1000;
/// `LADDER_LV_MARGIN`.
pub const LADDER_LV_MARGIN: i64 = 5;

/// `ladderLevelCap`: a tier's highest opponent level plus the margin.
pub fn ladder_level_cap(tier: i64) -> i64 {
    let mut top = 1;
    if let Some(t) = usize::try_from(tier).ok().and_then(|t| ARENA_LADDER_SPEC.get(t)) {
        for b in t {
            for &(m, l) in *b {
                top = top.max(l.or_else(|| arena_beast(m).map(|x| x[0])).unwrap_or(1));
            }
        }
    }
    top + LADDER_LV_MARGIN
}

/// `ladderVitality`: a ladder fighter's vitality - the signed level `cl` (or the claimed `lv`), held to the tier's cap.
pub fn ladder_vitality(cl: Option<f64>, lv: f64, tier: i64) -> f64 {
    let level = match cl {
        Some(c) if js::is_safe_int(c) && (ARENA_CL_MIN as f64..=ARENA_CL_MAX as f64).contains(&c) => c,
        _ => arena_lv(lv),
    };
    ladder_vitality_at(level.min(ladder_level_cap(tier) as f64))
}

/// `ARENA_HIT_HZ_MAX`: blows a second.
pub const ARENA_HIT_HZ_MAX: i64 = 4;
/// `ARENA_HIT.Melee`.
pub const ARENA_HIT_MELEE: i64 = 0;
/// `ARENA_HIT.Shaft`.
pub const ARENA_HIT_SHAFT: i64 = 1;
/// `ARENA_HIT.Spell`.
pub const ARENA_HIT_SPELL: i64 = 2;
/// `ARENA_SPELL_MAX`: a cast's most.
pub const ARENA_SPELL_MAX: i64 = 60;
/// `ARENA_SPEED_MAX`, m/s.
pub const ARENA_SPEED_MAX: f64 = 12.5;

/// `ARENA_WEAPON_MAX`: DFU's weapon maximum by template.
pub fn arena_weapon_max(template: i64) -> Option<i64> {
    Some(match template {
        113 => 6,
        114..=116 => 8,
        117 => 10,
        118 | 119 => 12,
        120 | 121 => 16,
        122 => 18,
        123 => 21,
        124 => 12,
        125 => 14,
        126 => 18,
        127 => 12,
        128 => 16,
        129 => 17,
        130 => 19,
        _ => return None,
    })
}

/// `ARENA_MATERIAL_MOD`, by material 0..9.
pub const ARENA_MATERIAL_MOD: [i64; 10] = [-1, 0, 0, 1, 2, 3, 3, 4, 5, 6];
/// `ARENA_HAND_MAX`.
pub const ARENA_HAND_MAX: i64 = 41;
/// `ARENA_MOD_MAX`.
pub const ARENA_MOD_MAX: i64 = 20;
/// `ARENA_ARMS_TOP_MAX`.
pub const ARENA_ARMS_TOP_MAX: i64 = 32;

/// `arenaArmsOk`: a signed arms claim `[reach, bow]`, its reach when it is one.
pub fn arena_arms_ok(wa: &Value) -> Option<i64> {
    let a = wa.as_array().filter(|a| a.len() == 2)?;
    let reach = a[0].as_f64().filter(|r| js::is_int(*r) && (0.0..=ARENA_ARMS_TOP_MAX as f64).contains(r))?;
    (js::is_num(Some(&a[1]), 0.0) || js::is_num(Some(&a[1]), 1.0)).then_some(reach as i64)
}

/// `arenaBlowCap`: the most one blow may be - `r` its kind, `w` the weapon's template (-1 none), `m` its material,
/// `wa` the signed arms (Null for none).
pub fn arena_blow_cap(r: i64, w: i64, m: f64, wa: &Value) -> i64 {
    if r == ARENA_HIT_SPELL {
        return ARENA_SPELL_MAX;
    }
    let mat = if js::is_int(m) && m >= 0.0 && m < ARENA_MATERIAL_MOD.len() as f64 {
        ARENA_MATERIAL_MOD[m as usize]
    } else {
        0
    };
    let reach = match arena_weapon_max(w) {
        Some(wmax) => match arena_arms_ok(wa) {
            Some(top) => (wmax + mat).min(top),
            None => wmax + mat,
        },
        None => ARENA_HAND_MAX,
    };
    2 * (reach + ARENA_MOD_MAX)
}

// ── the floor and the bout room ──

/// `ARENA_FLOOR_CENTRE`: the floor's centre in the made level's frame.
pub const ARENA_FLOOR_CENTRE: [f64; 3] = [50.625, 0.245, 42.975];
/// `ARENA_RING_R`.
pub const ARENA_RING_R: f64 = 14.0;
/// `ARENA_PUPPET_OWNER`: the owner a relay-run fighter's puppet stands under.
pub const ARENA_PUPPET_OWNER: &str = "arena-relay";
/// `ARENA_SPECTATORS_MAX`.
pub const ARENA_SPECTATORS_MAX: i64 = 60;
/// `ARENA_GONE_MS`.
pub const ARENA_GONE_MS: f64 = 15_000.0;
/// `ARENA_CHEER_MS`: a cheer or a boo every this long.
pub const ARENA_CHEER_MS: f64 = 1500.0;
/// `ARENA_CHAMPION_MIN_BOUTS`.
pub const ARENA_CHAMPION_MIN_BOUTS: i64 = 10;
/// `ARENA_CHAMPION_MIN_FOES`.
pub const ARENA_CHAMPION_MIN_FOES: i64 = 5;
/// `ARENA_LIVE_MAX`.
pub const ARENA_LIVE_MAX: usize = 24;
/// `ARENA_HOW`: why a bout ended.
pub const ARENA_HOW: [&str; 5] = ["yield", "fall", "ringout", "judges", "forfeit"];
/// `ARENA_KINDS`.
pub const ARENA_KINDS: [&str; 3] = ["pvp", "pve", "ex"];
/// `ARENA_HOUR_MAX`.
pub const ARENA_HOUR_MAX: i64 = 999_999_999;
/// `ARENA_EX_KEEP_MS`.
pub const ARENA_EX_KEEP_MS: f64 = 2.0 * 3_600_000.0;
/// `ARENA_PRIVATE_MEMBERS_MAX`.
pub const ARENA_PRIVATE_MEMBERS_MAX: usize = ARENA_SPECTATORS_MAX as usize + 2;
/// `ARENA_PRIVATE_HIST_MAX`.
pub const ARENA_PRIVATE_HIST_MAX: usize = 20;

/// `ARENA_MEMBER_ID_RE`: `m1`..`m999`.
pub fn arena_member_id_ok(s: &str) -> bool {
    let Some(d) = s.strip_prefix('m') else { return false };
    (1..=3).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()) && !d.starts_with('0')
}

/// `ARENA_PS_ACTS`.
pub const ARENA_PS_ACTS: [&str; 8] = ["open", "join", "pick", "go", "void", "kick", "close", "lock"];

// ── the wire ──

fn int(v: Option<&Value>, lo: i64, hi: i64) -> Option<i64> {
    js::num_of(v).filter(|x| js::is_int(*x) && *x >= lo as f64 && *x <= hi as f64).map(|x| x as i64)
}

fn num(v: Option<&Value>, lim: f64) -> Option<f64> {
    js::num_of(v).filter(|x| x.is_finite() && x.abs() <= lim)
}

fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// `ARENA_FIGHTER_RE`: `p0`, `p1`, `a0`..`a3`.
pub fn arena_fighter_ok(s: &str) -> bool {
    matches!(s, "p0" | "p1" | "a0" | "a1" | "a2" | "a3")
}

fn ai_id_ok(s: &str) -> bool {
    matches!(s, "a0" | "a1" | "a2" | "a3")
}

fn fid(v: Option<&Value>) -> Option<String> {
    str_of(v).filter(|s| arena_fighter_ok(s)).map(str::to_string)
}

fn lower_word(s: &str, max: usize) -> bool {
    (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}

/// A private session's word (`ps`) as the client sends it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PsWord {
    /// Its act (ARENA_PS_ACTS).
    pub a: String,
    /// open/join: my banner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bn: Option<String>,
    /// pick: the Red's member id ('' none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<String>,
    /// pick: the Blue's member id ('' none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<String>,
    /// kick: the member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m: Option<String>,
    /// lock: 1 locked, 0 open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub l: Option<i64>,
}

/// A client's arena word (`validArenaIn`'s projection): the intents the client sends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum ArenaIn {
    /// Join the queue: my Renown level, my banner, a casual bout sought.
    #[serde(rename = "q")]
    Queue {
        /// My Renown level.
        #[serde(skip_serializing_if = "Option::is_none")]
        lv: Option<i64>,
        /// My banner.
        #[serde(skip_serializing_if = "Option::is_none")]
        b: Option<String>,
        /// 1: a casual bout.
        #[serde(skip_serializing_if = "Option::is_none")]
        u: Option<i64>,
    },
    /// Leave the queue.
    #[serde(rename = "x")]
    Leave,
    /// Ask the live bouts.
    #[serde(rename = "ls")]
    List,
    /// I yield.
    #[serde(rename = "yd")]
    Yield,
    /// I leave the bout.
    #[serde(rename = "out")]
    Out,
    /// Yes to an offer.
    #[serde(rename = "y")]
    Yes {
        /// The offer.
        o: String,
    },
    /// No to an offer.
    #[serde(rename = "n")]
    No {
        /// The offer.
        o: String,
    },
    /// Come to a bout: 'f' to fight, 's' to watch; a ladder bout's opener names its tier and bout.
    #[serde(rename = "in")]
    In {
        /// 'f' or 's'.
        r: String,
        /// The ladder tier.
        #[serde(skip_serializing_if = "Option::is_none")]
        tier: Option<i64>,
        /// The ladder bout.
        #[serde(skip_serializing_if = "Option::is_none")]
        bout: Option<i64>,
        /// My level.
        #[serde(skip_serializing_if = "Option::is_none")]
        lv: Option<i64>,
        /// My whole health (read by nothing now).
        #[serde(skip_serializing_if = "Option::is_none")]
        mh: Option<i64>,
        /// My banner.
        #[serde(skip_serializing_if = "Option::is_none")]
        b: Option<String>,
        /// A ladder attempt's ticket.
        #[serde(skip_serializing_if = "Option::is_none")]
        z: Option<String>,
    },
    /// A blow: whom, the damage, how (ARENA_HIT), the weapon's template and material, the blow's sequence.
    #[serde(rename = "hit")]
    Hit {
        /// The fighter struck.
        i: String,
        /// The damage.
        d: f64,
        /// How.
        r: i64,
        /// The weapon's template.
        #[serde(skip_serializing_if = "Option::is_none")]
        w: Option<i64>,
        /// Its material.
        #[serde(skip_serializing_if = "Option::is_none")]
        m: Option<i64>,
        /// The blow's sequence.
        #[serde(skip_serializing_if = "Option::is_none")]
        q: Option<i64>,
    },
    /// A spectator's cheer (1) or boo (-1).
    #[serde(rename = "ch")]
    Cheer {
        /// 1 or -1.
        c: i64,
    },
    /// A private session's word.
    #[serde(rename = "ps")]
    Session(PsWord),
}

/// `validArenaIn`: a client's arena word projected, or None for anything that is not one.
pub fn valid_arena_in(m: &Value) -> Option<ArenaIn> {
    let o = m.as_object()?;
    let k = str_of(o.get("k"))?;
    let banner = |key: &str| banner_claim(o.get(key)).map(str::to_string);
    Some(match k {
        "q" => {
            ArenaIn::Queue { lv: int(o.get("lv"), 1, 999), b: banner("b"), u: js::is_num(o.get("u"), 1.0).then_some(1) }
        }
        "x" => ArenaIn::Leave,
        "ls" => ArenaIn::List,
        "yd" => ArenaIn::Yield,
        "out" => ArenaIn::Out,
        "y" | "n" => {
            let id = str_of(o.get("o")).filter(|s| arena_bout_id_ok(s))?.to_string();
            if k == "y" {
                ArenaIn::Yes { o: id }
            } else {
                ArenaIn::No { o: id }
            }
        }
        "in" => {
            let r = str_of(o.get("r")).filter(|r| *r == "f" || *r == "s")?.to_string();
            let (mut tier, mut bout) = (None, None);
            if o.contains_key("tier") || o.contains_key("bout") {
                tier = Some(int(o.get("tier"), 0, ARENA_TIERS - 1)?);
                bout = Some(int(o.get("bout"), 0, ARENA_TIER_BOUTS)?);
            }
            let lv = if o.contains_key("lv") { Some(int(o.get("lv"), 1, 999)?) } else { None };
            let mh = if o.contains_key("mh") { Some(int(o.get("mh"), 1, 99999)?) } else { None };
            let z = if o.contains_key("z") {
                Some(str_of(o.get("z")).filter(|z| arena_ticket_ok(z))?.to_string())
            } else {
                None
            };
            ArenaIn::In { r, tier, bout, lv, mh, b: banner("b"), z }
        }
        "hit" => {
            let i = fid(o.get("i"))?;
            let d = num(o.get("d"), 10000.0).filter(|d| *d >= 0.0)?;
            let r = int(o.get("r"), 0, 2)?;
            let opt = |key: &str, lo: i64, hi: i64| -> Option<Option<i64>> {
                if o.contains_key(key) {
                    int(o.get(key), lo, hi).map(Some)
                } else {
                    Some(None)
                }
            };
            ArenaIn::Hit { i, d, r, w: opt("w", -1, 9999)?, m: opt("m", 0, 15)?, q: opt("q", 0, 0x7fff_ffff)? }
        }
        "ch" => {
            let c = if js::is_num(o.get("c"), 1.0) {
                1
            } else if js::is_num(o.get("c"), -1.0) {
                -1
            } else {
                return None;
            };
            ArenaIn::Cheer { c }
        }
        "ps" => {
            let a = str_of(o.get("a")).filter(|a| ARENA_PS_ACTS.contains(a))?;
            let mut w = PsWord { a: a.to_string(), ..PsWord::default() };
            let mid =
                |v: Option<&Value>| str_of(v).filter(|s| s.is_empty() || arena_member_id_ok(s)).map(str::to_string);
            match a {
                "open" | "join" => w.bn = banner("bn"),
                "pick" => {
                    if !o.contains_key("r") && !o.contains_key("b") {
                        return None;
                    }
                    if o.contains_key("r") {
                        w.r = Some(mid(o.get("r"))?);
                    }
                    if o.contains_key("b") {
                        w.b = Some(mid(o.get("b"))?);
                    }
                }
                "kick" => w.m = Some(str_of(o.get("m")).filter(|s| arena_member_id_ok(s))?.to_string()),
                "lock" => {
                    w.l = Some(if js::is_num(o.get("l"), 0.0) {
                        0
                    } else if js::is_num(o.get("l"), 1.0) {
                        1
                    } else {
                        return None;
                    })
                }
                _ => {}
            }
            ArenaIn::Session(w)
        }
        _ => return None,
    })
}

/// A fighter as the hall bills one (`billOk`): name, rating, title, banner, mark. An exhibition's fighter is billed by
/// its banner alone (no name).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bill {
    /// The name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
    /// The rating.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<i64>,
    /// The title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
    /// The banner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<String>,
    /// The mark.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub m: Option<i64>,
}

fn name_ok(s: &str) -> bool {
    (1..=40).contains(&js::utf16_len(s)) && !s.chars().any(|c| (c as u32) < 0x20 || c as u32 == 0x7f)
}

fn name_of(v: Option<&Value>) -> Option<String> {
    str_of(v).filter(|s| name_ok(s)).map(str::to_string)
}

fn present(v: Option<&Value>) -> bool {
    !matches!(v, None | Some(Value::Null))
}

fn bill_ok(v: Option<&Value>) -> Option<Bill> {
    let o = v?.as_object()?;
    let mut out = Bill { n: Some(name_of(o.get("n"))?), ..Bill::default() };
    if o.contains_key("r") {
        out.r = Some(int(o.get("r"), 0, ARENA_ELO_MAX)?);
    }
    if present(o.get("t")) {
        out.t = Some(str_of(o.get("t")).filter(|t| lower_word(t, 24))?.to_string());
    }
    if present(o.get("b")) {
        out.b = Some(banner_claim(o.get("b"))?.to_string());
    }
    if o.contains_key("m") {
        out.m = Some(int(o.get("m"), 0, 999)?);
    }
    Some(out)
}

/// A bout's fighter in a state word: `[id, name, side, hp, max, out, ai, mobile, temper x100, home, epithet]`.
pub type StFighter = (String, String, i64, i64, i64, String, i64, i64, i64, String, String);

fn st_fighter_ok(f: &Value) -> Option<StFighter> {
    let a = f.as_array().filter(|a| a.len() == 11)?;
    let id = fid(a.first())?;
    let n = name_of(a.get(1))?;
    let side = int(a.get(2), 0, 3)?;
    let hp = int(a.get(3), 0, 99999)?;
    let max = int(a.get(4), 1, 99999)?;
    let out = str_of(a.get(5)).filter(|o| o.is_empty() || ARENA_HOW.contains(o))?.to_string();
    let ai = if js::is_num(a.get(6), 0.0) {
        0
    } else if js::is_num(a.get(6), 1.0) {
        1
    } else {
        return None;
    };
    let mob = int(a.get(7), -1, 999)?;
    let tmp = int(a.get(8), 0, 100)?;
    let home = str_of(a.get(9)).filter(|s| js::utf16_len(s) <= 40)?.to_string();
    let ep = str_of(a.get(10)).filter(|s| js::utf16_len(s) <= 40)?.to_string();
    Some((id, n, side, hp, max, out, ai, mob, tmp, home, ep))
}

/// `EV_KINDS`: the law events the relay says.
const EV_KINDS: [&str; 21] = [
    "call",
    "crier",
    "walk",
    "count",
    "fight",
    "hit",
    "crit",
    "miss",
    "knockdown",
    "comeback",
    "stall",
    "flee",
    "yield",
    "fall",
    "ringout",
    "timeout",
    "end",
    "verdict",
    "heal",
    "done",
    "cheer",
];

/// One law event as the relay says it (src/systems/arena/arenaBout.js's events).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaEv {
    /// Its kind.
    pub k: String,
    /// When, on the relay's clock (on this screen's once mirrored).
    pub at: f64,
    /// The fighter it is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    /// The other fighter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<String>,
    /// A blow's damage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmg: Option<i64>,
    /// A count's number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<i64>,
    /// A result's side (Some(None): a draw).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<Option<i64>>,
    /// How it ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
}

fn ev_ok(e: &Value) -> Option<ArenaEv> {
    let o = e.as_object()?;
    let k = str_of(o.get("k")).filter(|k| EV_KINDS.contains(k))?.to_string();
    let at = num(o.get("at"), 1e15)?;
    let mut out = ArenaEv { k, at, a: None, b: None, dmg: None, n: None, side: None, how: None };
    if o.contains_key("a") {
        out.a = Some(fid(o.get("a"))?);
    }
    if o.contains_key("b") {
        out.b = Some(fid(o.get("b"))?);
    }
    if o.contains_key("dmg") {
        out.dmg = Some(int(o.get("dmg"), 0, 99999)?);
    }
    if o.contains_key("n") {
        out.n = Some(int(o.get("n"), -1, 3)?);
    }
    if o.contains_key("side") {
        out.side = Some(match o.get("side") {
            Some(Value::Null) => None,
            v => Some(int(v, 0, 3)?),
        });
    }
    if o.contains_key("how") {
        out.how = Some(str_of(o.get("how")).filter(|h| js::utf16_len(h) <= 12)?.to_string());
    }
    Some(out)
}

/// One bout on the list to watch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LiveBout {
    /// The bout's id.
    pub o: String,
    /// pvp, pve or ex.
    pub kind: String,
    /// An exhibition's hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<i64>,
    /// Side 0's bill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a: Option<Bill>,
    /// Side 1's bill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b: Option<Bill>,
    /// A ladder bout's tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<i64>,
    /// 1: a casual bout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<i64>,
    /// Spectators.
    pub sp: i64,
    /// When it began.
    pub at: f64,
}

/// A bout's result in a state word.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StRes {
    /// The winning side (None a draw).
    pub side: Option<i64>,
    /// How.
    pub how: String,
}

/// The whole bout (`st`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaSt {
    /// The bout's id.
    pub o: String,
    /// pvp, pve or ex.
    pub kind: String,
    /// Its phase (ARENA_ST_PHASES).
    pub ph: String,
    /// The phase's start, relay clock.
    pub pa: f64,
    /// The fight's start, relay clock.
    pub fa: Option<f64>,
    /// The fight's limit, ms.
    pub lim: f64,
    /// Its fighters.
    pub f: Vec<StFighter>,
    /// My fighter id, '' for none.
    pub me: String,
    /// Spectators.
    pub sp: i64,
    /// An exhibition's hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<i64>,
    /// 1: a casual pvp bout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<i64>,
    /// A ladder bout's tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<i64>,
    /// A ladder bout's bout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bout: Option<i64>,
    /// Its result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub res: Option<StRes>,
}

/// A private session as one member is told it (`pss`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArenaPss {
    /// Its code.
    pub c: String,
    /// Its host's name.
    pub hn: String,
    /// Its host's member id.
    pub hm: String,
    /// 1 when I host it.
    pub h: i64,
    /// My member id.
    pub me: String,
    /// Its members `[id, name, guest, here, title, banner]`.
    pub m: Vec<(String, String, i64, i64, String, String)>,
    /// The Red picked.
    pub r: String,
    /// The Blue picked.
    pub b: String,
    /// The bout standing, '' none.
    pub o: String,
    /// Its phase, '' none.
    pub ph: String,
    /// Its two fighters' member ids.
    pub f: Vec<String>,
    /// Recent results `[red, blue, winner, how]`.
    pub hist: Vec<(String, String, i64, String)>,
    /// 1 locked to newcomers.
    pub lo: i64,
}

/// A relay's arena word (`validArenaOut`'s projection): what the client parses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k")]
pub enum ArenaOut {
    /// Queued: how many wait, my band.
    #[serde(rename = "qd")]
    Queued {
        /// Waiting.
        n: i64,
        /// My band.
        band: i64,
    },
    /// Out of the queue, and why.
    #[serde(rename = "qx")]
    QueueOut {
        /// Why.
        m: String,
    },
    /// A refusal.
    #[serde(rename = "no")]
    No {
        /// Why.
        m: String,
    },
    /// An offer: its id, the opponent billed, its lapse on the relay's clock.
    #[serde(rename = "of")]
    Offer {
        /// The bout's id.
        o: String,
        /// The opponent.
        vs: Bill,
        /// Its lapse.
        until: f64,
        /// 1: casual.
        #[serde(skip_serializing_if = "Option::is_none")]
        u: Option<i64>,
    },
    /// The bout is on.
    #[serde(rename = "go")]
    Go {
        /// The bout's id.
        o: String,
        /// My side.
        side: i64,
        /// The opponent.
        vs: Bill,
        /// 1: casual.
        #[serde(skip_serializing_if = "Option::is_none")]
        u: Option<i64>,
    },
    /// The bouts to watch.
    #[serde(rename = "live")]
    Live {
        /// The list.
        l: Vec<LiveBout>,
    },
    /// The whole bout.
    #[serde(rename = "st")]
    St(ArenaSt),
    /// Law events.
    #[serde(rename = "ev")]
    Ev {
        /// The events.
        e: Vec<ArenaEv>,
    },
    /// The fighters' health `[id, hp, max]`.
    #[serde(rename = "hp")]
    Hp {
        /// The health.
        h: Vec<(String, i64, i64)>,
    },
    /// An AI fighter's walk.
    #[serde(rename = "mv")]
    Mv(Walk),
    /// An AI fighter's blow, landing at `x z`.
    #[serde(rename = "atk")]
    Atk {
        /// The fighter.
        i: String,
        /// When it lands.
        at: f64,
        /// Where it lands.
        x: f64,
        /// Where it lands.
        z: f64,
        /// Its target.
        tg: String,
        /// A telegraphed blow's shape.
        #[serde(skip_serializing_if = "Option::is_none")]
        s: Option<String>,
        /// Its facing.
        #[serde(skip_serializing_if = "Option::is_none")]
        yw: Option<f64>,
        /// Where it was wound up.
        #[serde(skip_serializing_if = "Option::is_none")]
        ox: Option<f64>,
        /// Where it was wound up.
        #[serde(skip_serializing_if = "Option::is_none")]
        oz: Option<f64>,
    },
    /// An AI fighter struck a player.
    #[serde(rename = "blow")]
    Blow {
        /// The fighter.
        i: String,
        /// The damage.
        d: i64,
        /// The player struck.
        to: String,
    },
    /// My receipt.
    #[serde(rename = "rc")]
    Receipt {
        /// The receipt.
        r: String,
    },
    /// The crowd's cheer or boo.
    #[serde(rename = "cr")]
    Crowd {
        /// 1 or -1.
        c: i64,
        /// How many.
        n: i64,
    },
    /// Spectators.
    #[serde(rename = "sp")]
    Spectators {
        /// How many.
        n: i64,
    },
    /// A private session.
    #[serde(rename = "pss")]
    Session(ArenaPss),
}

/// An AI fighter's walk (`mv`): from `x z` to `tx tz` at `v` m/s from `at`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walk {
    /// The fighter.
    pub i: String,
    /// From.
    pub x: f64,
    /// From.
    pub z: f64,
    /// To.
    pub tx: f64,
    /// To.
    pub tz: f64,
    /// Its speed.
    pub v: f64,
    /// When it set out, relay clock.
    pub at: f64,
}

/// `ARENA_ST_PHASES`.
pub const ARENA_ST_PHASES: [&str; 10] =
    ["wait", "call", "walk", "count", "fight", "end", "verdict", "heal", "done", "void"];

fn one_of(v: Option<&Value>, a: f64, b: f64) -> Option<i64> {
    if js::is_num(v, a) {
        Some(a as i64)
    } else if js::is_num(v, b) {
        Some(b as i64)
    } else {
        None
    }
}

/// `validArenaOut`: a relay's arena word projected, or None.
pub fn valid_arena_out(m: &Value) -> Option<ArenaOut> {
    let o = m.as_object()?;
    let k = str_of(o.get("k"))?;
    let u = || js::is_num(o.get("u"), 1.0).then_some(1);
    Some(match k {
        "qd" => {
            ArenaOut::Queued { n: int(o.get("n"), 0, MATCH_QUEUE_MAX)?, band: int(o.get("band"), 0, ARENA_ELO_MAX)? }
        }
        "qx" | "no" => {
            let msg = str_of(o.get("m")).filter(|s| js::utf16_len(s) <= 80)?.to_string();
            if k == "qx" {
                ArenaOut::QueueOut { m: msg }
            } else {
                ArenaOut::No { m: msg }
            }
        }
        "of" | "go" => {
            let id = str_of(o.get("o")).filter(|s| arena_bout_id_ok(s))?.to_string();
            let vs = bill_ok(o.get("vs"))?;
            if k == "of" {
                ArenaOut::Offer { o: id, vs, until: num(o.get("until"), 1e15)?, u: u() }
            } else {
                ArenaOut::Go { o: id, side: int(o.get("side"), 0, 1)?, vs, u: u() }
            }
        }
        "live" => {
            let l = o.get("l")?.as_array().filter(|l| l.len() <= ARENA_LIVE_MAX)?;
            let mut out = Vec::new();
            for b in l {
                let id = str_of(b.get("o")).filter(|s| arena_bout_id_ok(s))?;
                let kind = str_of(b.get("kind")).filter(|s| ARENA_KINDS.contains(s))?;
                let ex = kind == "ex";
                let h = if ex { Some(int(b.get("h"), 0, ARENA_HOUR_MAX)?) } else { None };
                let ex_bill = |v: Option<&Value>| {
                    banner_claim(v.and_then(|v| v.get("b"))).map(|b| Bill { b: Some(b.into()), ..Bill::default() })
                };
                let a = if ex { ex_bill(b.get("a")) } else { bill_ok(b.get("a")) };
                let z = if ex {
                    ex_bill(b.get("b"))
                } else if js::truthy(b.get("b")) {
                    bill_ok(b.get("b"))
                } else {
                    None
                };
                if !ex && (a.is_none() || (js::truthy(b.get("b")) && z.is_none())) {
                    return None;
                }
                let sp = int(b.get("sp"), 0, ARENA_SPECTATORS_MAX)?;
                let at = num(b.get("at"), 1e15)?;
                let tier = if b.get("tier").is_some() { Some(int(b.get("tier"), 0, ARENA_TIERS - 1)?) } else { None };
                out.push(LiveBout {
                    o: id.into(),
                    kind: kind.into(),
                    h,
                    a,
                    b: z,
                    tier,
                    u: js::is_num(b.get("u"), 1.0).then_some(1),
                    sp,
                    at,
                });
            }
            ArenaOut::Live { l: out }
        }
        "st" => {
            let id = str_of(o.get("o")).filter(|s| arena_bout_id_ok(s))?.to_string();
            let kind = str_of(o.get("kind")).filter(|s| ARENA_KINDS.contains(s))?.to_string();
            let h = if kind == "ex" { Some(int(o.get("h"), 0, ARENA_HOUR_MAX)?) } else { None };
            let ph = str_of(o.get("ph")).filter(|s| ARENA_ST_PHASES.contains(s))?.to_string();
            let pa = num(o.get("pa"), 1e15)?;
            let lim = num(o.get("lim"), 1e9)?;
            let fl = o.get("f")?.as_array().filter(|f| f.len() <= 4)?;
            let f = fl.iter().map(st_fighter_ok).collect::<Option<Vec<_>>>()?;
            let me = str_of(o.get("me")).filter(|s| s.is_empty() || arena_fighter_ok(s))?.to_string();
            let mut st = ArenaSt {
                o: id,
                u: (kind == "pvp" && js::is_num(o.get("u"), 1.0)).then_some(1),
                kind,
                ph,
                pa,
                fa: num(o.get("fa"), 1e15),
                lim,
                f,
                me,
                sp: int(o.get("sp"), 0, ARENA_SPECTATORS_MAX).unwrap_or(0),
                h,
                tier: None,
                bout: None,
                res: None,
            };
            if o.contains_key("tier") {
                st.tier = Some(int(o.get("tier"), 0, ARENA_TIERS - 1)?);
                st.bout = Some(int(o.get("bout"), 0, ARENA_TIER_BOUTS)?);
            }
            if present(o.get("res")) {
                let r = o.get("res")?;
                if !js::truthy(Some(r)) || !matches!(r, Value::Object(_) | Value::Array(_)) {
                    return None;
                }
                let side = match r.get("side") {
                    Some(Value::Null) => None,
                    v => Some(int(v, 0, 3)?),
                };
                let how = str_of(r.get("how")).filter(|h| js::utf16_len(h) <= 12)?.to_string();
                st.res = Some(StRes { side, how });
            }
            ArenaOut::St(st)
        }
        "ev" => {
            let e = o.get("e")?.as_array().filter(|e| e.len() <= 64)?;
            ArenaOut::Ev { e: e.iter().map(ev_ok).collect::<Option<Vec<_>>>()? }
        }
        "hp" => {
            let hl = o.get("h")?.as_array().filter(|h| h.len() <= 4)?;
            let mut h = Vec::new();
            for t in hl {
                let t = t.as_array().filter(|t| t.len() == 3)?;
                h.push((fid(t.first())?, int(t.get(1), 0, 99999)?, int(t.get(2), 1, 99999)?));
            }
            ArenaOut::Hp { h }
        }
        "mv" => {
            let i = str_of(o.get("i")).filter(|s| ai_id_ok(s))?.to_string();
            let p = |key: &str| num(o.get(key), 1e5);
            let (x, z, tx, tz) = (p("x")?, p("z")?, p("tx")?, p("tz")?);
            let v = num(o.get("v"), 50.0).filter(|v| *v >= 0.0)?;
            ArenaOut::Mv(Walk { i, x, z, tx, tz, v, at: num(o.get("at"), 1e15)? })
        }
        "atk" => {
            let i = str_of(o.get("i")).filter(|s| ai_id_ok(s))?.to_string();
            let at = num(o.get("at"), 1e15)?;
            let x = num(o.get("x"), 1e5)?;
            let z = num(o.get("z"), 1e5)?;
            let tg = fid(o.get("tg"))?;
            if o.contains_key("s") {
                let s = str_of(o.get("s")).filter(|s| ARENA_BLOW_SHAPES.contains(s))?.to_string();
                let yw = num(o.get("yw"), 10.0)?;
                let ox = num(o.get("ox"), 1e5)?;
                let oz = num(o.get("oz"), 1e5)?;
                ArenaOut::Atk { i, at, x, z, tg, s: Some(s), yw: Some(yw), ox: Some(ox), oz: Some(oz) }
            } else {
                ArenaOut::Atk { i, at, x, z, tg, s: None, yw: None, ox: None, oz: None }
            }
        }
        "blow" => ArenaOut::Blow {
            i: str_of(o.get("i")).filter(|s| ai_id_ok(s))?.to_string(),
            d: int(o.get("d"), 0, 9999)?,
            to: str_of(o.get("to")).filter(|s| *s == "p0" || *s == "p1")?.to_string(),
        },
        "rc" => ArenaOut::Receipt { r: str_of(o.get("r")).filter(|s| js::utf16_len(s) <= 640)?.to_string() },
        "cr" => ArenaOut::Crowd { c: one_of(o.get("c"), 1.0, -1.0)?, n: int(o.get("n"), 1, ARENA_SPECTATORS_MAX)? },
        "sp" => ArenaOut::Spectators { n: int(o.get("n"), 0, ARENA_SPECTATORS_MAX)? },
        "pss" => ArenaOut::Session(pss_ok(o)?),
        _ => return None,
    })
}

fn pss_ok(o: &serde_json::Map<String, Value>) -> Option<ArenaPss> {
    let mid = |v: Option<&Value>| str_of(v).filter(|s| s.is_empty() || arena_member_id_ok(s)).map(str::to_string);
    let c = str_of(o.get("c")).filter(|s| arena_private_code_ok(s))?.to_string();
    let hn = name_of(o.get("hn"))?;
    let h = one_of(o.get("h"), 0.0, 1.0)?;
    let (hm, me, r, b) = (mid(o.get("hm"))?, mid(o.get("me"))?, mid(o.get("r"))?, mid(o.get("b"))?);
    let ml = o.get("m")?.as_array().filter(|m| m.len() <= ARENA_PRIVATE_MEMBERS_MAX)?;
    let mut members = Vec::new();
    for x in ml {
        let x = x.as_array().filter(|x| x.len() == 6)?;
        let id = str_of(x.first()).filter(|s| arena_member_id_ok(s))?.to_string();
        let n = name_of(x.get(1))?;
        let g = one_of(x.get(2), 0.0, 1.0)?;
        let here = one_of(x.get(3), 0.0, 1.0)?;
        let t = str_of(x.get(4)).filter(|t| t.is_empty() || lower_word(t, 24))?.to_string();
        let bn = str_of(x.get(5)).filter(|b| b.is_empty() || ARENA_BANNERS.contains(b))?.to_string();
        members.push((id, n, g, here, t, bn));
    }
    let bo = str_of(o.get("o")).filter(|s| s.is_empty() || arena_bout_id_ok(s))?.to_string();
    let ph = str_of(o.get("ph")).filter(|s| s.is_empty() || ARENA_ST_PHASES.contains(s))?.to_string();
    let fl = o.get("f")?.as_array()?;
    let f: Vec<String> = match fl.len() {
        0 => Vec::new(),
        2 => fl
            .iter()
            .map(|v| str_of(Some(v)).filter(|s| arena_member_id_ok(s)).map(str::to_string))
            .collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    let hl = o.get("hist")?.as_array().filter(|h| h.len() <= ARENA_PRIVATE_HIST_MAX)?;
    let mut hist = Vec::new();
    for x in hl {
        let x = x.as_array().filter(|x| x.len() == 4)?;
        let how = str_of(x.get(3)).filter(|s| js::utf16_len(s) <= 12)?.to_string();
        hist.push((name_of(x.first())?, name_of(x.get(1))?, int(x.get(2), -1, 1)?, how));
    }
    let lo = one_of(o.get("lo"), 0.0, 1.0)?;
    Some(ArenaPss { c, hn, hm, h, me, m: members, r, b, o: bo, ph, f, hist, lo })
}

/// `ARENA_NO_TEXT`: the relay's refusals as the player reads them.
pub fn arena_no_text(m: &str) -> Option<&'static str> {
    Some(match m {
        "busy" => "You are already in a bout.",
        "full" => "The hall is full. Try again in a moment.",
        "declined" => "Your opponent declined the bout. Back in the queue.",
        "lapsed" => "The bout was not accepted in time.",
        "left" => "You left the queue.",
        "guest" => "Only registered accounts can fight rated bouts.",
        "pvp shut" => "Bouts between players are closed on this realm.",
        "no bout" => "That bout is over.",
        "seats full" => "The stands are full.",
        "not yours" => "That bout is not yours to fight.",
        "void" => "The bout is void. A fighter never came to the sand.",
        "no contest" => "The bout is void. Both fighters left the sand.",
        "host guest" => "Only a registered account can host a private session.",
        "taken" => "That code is already in use. Host again for a new one.",
        "no session" => "No private session has that code.",
        "removed" => "The host removed you from this session.",
        "session full" => "That private session is full.",
        "locked" => "That private session is locked to new players.",
        "host only" => "Only the session's host can do that.",
        "not member" => "Join the session first.",
        "not here" => "That fighter is not here.",
        "guest fighter" => "A guest can watch, but only a registered account can fight.",
        "same fighter" => "Red and Blue must be two different fighters.",
        "bout on" => "A bout is under way. End it first.",
        "no picks" => "Pick a Red and a Blue first.",
        "voided" => "The host ended the bout with no result.",
        "has result" => "That bout has its result and will end on its own.",
        "closed" => "The host closed the session.",
        "ended" => "The private session has ended.",
        _ => return None,
    })
}

/// Every key of [`arena_no_text`], in the JS table's order.
pub const ARENA_NO_KEYS: [&str; 29] = [
    "busy",
    "full",
    "declined",
    "lapsed",
    "left",
    "guest",
    "pvp shut",
    "no bout",
    "seats full",
    "not yours",
    "void",
    "no contest",
    "host guest",
    "taken",
    "no session",
    "removed",
    "session full",
    "locked",
    "host only",
    "not member",
    "not here",
    "guest fighter",
    "same fighter",
    "bout on",
    "no picks",
    "voided",
    "has result",
    "closed",
    "ended",
];
