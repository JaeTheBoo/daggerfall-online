//! The banners and their season (`src/systems/arena/arenaLeague.js`): joining and quitting the Red and Blue Banners,
//! team points, the season's roll and the laurel, the Records page's bouts, and the seeded roster that climbs the ladder
//! beside the player.
//!
//! CLIENT-DECIDES: offline, the league is the save's - the client gives the banner its points for a ladder win
//! (`league_after_bout`) and the roster's season is played out on this screen from the season's seed.

use super::book::{book_restore, ArenaBook};
use super::fighters::{fighter_identity, NameDraw};
use super::js::{self, int_i};
use super::ladder::{arena_hash, mobile as m, SeededRng, BOUTS_PER_TIER, TIER_COUNT};
use super::text;
use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `ARENA_LEAGUE_VERSION`.
pub const ARENA_LEAGUE_VERSION: i64 = 1;
/// `BANNERS`.
pub const BANNERS: [&str; 2] = ["red", "blue"];
/// `TEAM_POINTS.bout`.
pub const POINTS_BOUT: i64 = 1;
/// `TEAM_POINTS.champion`.
pub const POINTS_CHAMPION: i64 = 3;
/// `TEAM_POINTS.grand`.
pub const POINTS_GRAND: i64 = 10;
/// `LAUREL_FAVOUR`.
pub const LAUREL_FAVOUR: f64 = 0.25;
/// `BOUTS_KEPT`.
pub const BOUTS_KEPT: usize = 20;
/// `SEASONS_KEPT`.
pub const SEASONS_KEPT: usize = 12;
/// `ROSTER_PER_BANNER`.
pub const ROSTER_PER_BANNER: i64 = 24;
/// `ROSTER_CLASSES`: the classes a banner recruits.
pub const ROSTER_CLASSES: [i64; 18] = [
    m::MAGE,
    m::SPELLSWORD,
    m::BATTLEMAGE,
    m::SORCERER,
    m::HEALER,
    m::NIGHTBLADE,
    m::BARD,
    m::BURGLAR,
    m::ROGUE,
    m::ACROBAT,
    m::THIEF,
    m::ASSASSIN,
    m::MONK,
    m::ARCHER,
    m::RANGER,
    m::BARBARIAN,
    m::WARRIOR,
    m::KNIGHT,
];
/// `DAYS_PER_YEAR`.
pub const DAYS_PER_YEAR: i64 = 360;
/// `MINUTES_PER_DAY`.
pub const MINUTES_PER_DAY: i64 = 1440;
const CLASSIC_EPOCH_IN_SECONDS: f64 = 12_566_016_000.0;

fn is_banner(v: Option<&Value>) -> Option<String> {
    js::str_of(v).filter(|b| *b == "red" || *b == "blue").map(Into::into)
}
fn int_or_null(v: Option<&Value>, lo: i64, hi: i64) -> Option<i64> {
    match v {
        None | Some(Value::Null) => None,
        Some(_) if !js::finite(v) => None,
        Some(_) => Some(int_i(v, lo, hi, lo)),
    }
}
fn gm_floor(gm: f64) -> f64 {
    0f64.max(if gm.is_nan() { 0.0 } else { gm.floor() })
}

/// A game date (`dateFromClassicMinutes`' fields the arena reads): the year, the month (0..11) and the day of the
/// month (0..29).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameDate {
    /// The year.
    pub year: i64,
    /// The month, from 0.
    pub month: i64,
    /// The day of the month, from 0.
    pub day: i64,
}
/// `dateFromClassicMinutes(minutes)`.
// shortcut: private copy of src/systems/gameDate.js:dateFromClassicMinutes (owned by module rules-sheet), dedupe at merge.
pub fn date_from_classic_minutes(minutes: f64) -> GameDate {
    let time = CLASSIC_EPOCH_IN_SECONDS + minutes * 60.0;
    let mut dayno = (time / 86400.0).floor();
    let year = (dayno / 360.0).floor();
    dayno -= year * 360.0;
    let month = (dayno / 30.0).floor();
    let day = dayno - month * 30.0;
    GameDate { year: year as i64, month: month as i64, day: day as i64 }
}
/// `seasonOf(gameMinutes)`: the season, the calendar's year.
pub fn season_of(game_minutes: f64) -> i64 {
    date_from_classic_minutes(gm_floor(game_minutes)).year
}
/// `seasonDayOf(gameMinutes)`: the day of its season, 1..360.
pub fn season_day_of(game_minutes: f64) -> i64 {
    let g = gm_floor(game_minutes);
    ((g % (360.0 * 1440.0)) / 1440.0).floor() as i64 + 1
}
/// `otherBanner(b)`.
pub fn other_banner(b: &str) -> &'static str {
    if b == "red" {
        "blue"
    } else {
        "red"
    }
}

/// A banner and a season (the laurel's, a banner left's).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BannerSeason {
    /// 'red' or 'blue'.
    pub banner: String,
    /// The season.
    pub season: i64,
}
/// Points by banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Points {
    /// The Red Banner's.
    pub red: i64,
    /// The Blue Banner's.
    pub blue: i64,
}
impl Points {
    /// A banner's.
    pub fn of(&self, b: &str) -> i64 {
        match b {
            "red" => self.red,
            "blue" => self.blue,
            _ => 0,
        }
    }
    fn add(&mut self, b: &str, n: i64) {
        match b {
            "red" => self.red += n,
            "blue" => self.blue += n,
            _ => {}
        }
    }
}
/// A closed season's row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct SeasonRow {
    pub season: i64,
    pub red: i64,
    pub blue: i64,
    pub winner: Option<String>,
    /// The banner the player wore at its close.
    pub mine: Option<String>,
    /// The points the player gave.
    pub gave: i64,
}
/// A ladder bout as the Records page keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct LeagueBout {
    pub at: i64,
    pub tier: i64,
    pub label: String,
    pub opp: String,
    pub won: bool,
    pub how: String,
    pub purse: i64,
    pub team: Option<String>,
    pub champion: bool,
    pub grand: bool,
    pub points: i64,
}
/// The league record (`newArenaLeague`'s shape).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct ArenaLeague {
    pub v: i64,
    pub since: Option<i64>,
    pub season: Option<i64>,
    pub team: Option<String>,
    pub joined_at: Option<i64>,
    pub left: Option<BannerSeason>,
    pub points: Points,
    pub laurel: Option<BannerSeason>,
    pub seasons: Vec<SeasonRow>,
    pub bouts: Vec<LeagueBout>,
    pub first_bout_at: Option<i64>,
    pub grand_at: Option<i64>,
    pub book: ArenaBook,
}
/// `newArenaLeague()`.
pub fn new_arena_league() -> ArenaLeague {
    ArenaLeague {
        v: ARENA_LEAGUE_VERSION,
        since: None,
        season: None,
        team: None,
        joined_at: None,
        left: None,
        points: Points::default(),
        laurel: None,
        seasons: Vec::new(),
        bouts: Vec::new(),
        first_bout_at: None,
        grand_at: None,
        book: ArenaBook::default(),
    }
}
fn banner_season(v: Option<&Value>) -> Option<BannerSeason> {
    let o = v.filter(|v| js::truthy(Some(v)))?;
    let banner = is_banner(o.get("banner"))?;
    js::finite(o.get("season")).then(|| BannerSeason { banner, season: int_i(o.get("season"), 0, 1_000_000, 0) })
}
/// `arenaLeagueRestore(raw)`: any shape back to a whole league record.
pub fn arena_league_restore(raw: &Value) -> ArenaLeague {
    let mut l = new_arena_league();
    let Some(o) = raw.as_object() else { return l };
    let big = 1_000_000_000;
    l.since = int_or_null(o.get("since"), 0, 1_000_000);
    l.season = int_or_null(o.get("season"), 0, 1_000_000);
    l.team = is_banner(o.get("team"));
    l.joined_at = int_or_null(o.get("joinedAt"), 0, 1_000_000_000_000);
    l.left = banner_season(o.get("left"));
    let p = o.get("points");
    l.points = Points {
        red: int_i(p.and_then(|p| p.get("red")), 0, big, 0),
        blue: int_i(p.and_then(|p| p.get("blue")), 0, big, 0),
    };
    l.laurel = banner_season(o.get("laurel"));
    let empty = Vec::new();
    l.seasons = o
        .get("seasons")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
        .iter()
        .take(SEASONS_KEPT)
        .filter(|s| js::truthy(Some(s)) && js::finite(s.get("season")))
        .map(|s| SeasonRow {
            season: int_i(s.get("season"), 0, 1_000_000, 0),
            red: int_i(s.get("red"), 0, big, 0),
            blue: int_i(s.get("blue"), 0, big, 0),
            winner: is_banner(s.get("winner")),
            mine: is_banner(s.get("mine")),
            gave: int_i(s.get("gave"), 0, big, 0),
        })
        .collect();
    l.bouts = o
        .get("bouts")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
        .iter()
        .take(BOUTS_KEPT)
        .filter(|b| b.is_object())
        .map(|b| LeagueBout {
            at: int_i(b.get("at"), 0, 1_000_000_000_000, 0),
            tier: int_i(b.get("tier"), 0, TIER_COUNT as i64 - 1, 0),
            label: js::str_max(b.get("label"), 80),
            opp: js::str_max(b.get("opp"), 120),
            won: b.get("won") == Some(&Value::Bool(true)),
            how: js::str_max(b.get("how"), 12),
            purse: int_i(b.get("purse"), 0, big, 0),
            team: is_banner(b.get("team")),
            champion: b.get("champion") == Some(&Value::Bool(true)),
            grand: b.get("grand") == Some(&Value::Bool(true)),
            points: int_i(b.get("points"), 0, 100, 0),
        })
        .collect();
    l.first_bout_at = int_or_null(o.get("firstBoutAt"), 0, 1_000_000_000_000);
    l.grand_at = int_or_null(o.get("grandAt"), 0, 1_000_000_000_000);
    l.book = book_restore(o.get("book").unwrap_or(&Value::Null));
    l
}
/// The league as a whole one restores (each field clamped).
pub fn whole(l: &ArenaLeague) -> ArenaLeague {
    arena_league_restore(&serde_json::to_value(l).unwrap_or(Value::Null))
}

// ── THE SEASON ROLLS ─────────────────────────────────────────────────────────────────────────────────────────

/// `seasonFinal(season, extra)`: the banners' points at the close of `season`, the player's added.
pub fn season_final(season: i64, extra: Points) -> Points {
    let t = roster_totals(season, DAYS_PER_YEAR);
    Points { red: t.red + extra.red, blue: t.blue + extra.blue }
}
fn winner_of(p: Points) -> Option<String> {
    if p.red > p.blue {
        Some("red".into())
    } else if p.blue > p.red {
        Some("blue".into())
    } else {
        None
    }
}
/// `rollLeague(raw, gameMinutes)`: the league rolled forward to the season `gameMinutes` falls in.
pub fn roll_league(raw: &ArenaLeague, game_minutes: f64) -> ArenaLeague {
    let now = season_of(game_minutes);
    if raw.season == Some(now) && raw.since.is_some() && raw.v == ARENA_LEAGUE_VERSION {
        return raw.clone();
    }
    let mut l = whole(raw);
    if l.since.is_none() {
        l.since = Some(l.season.unwrap_or(now));
    }
    let Some(from) = l.season else {
        l.season = Some(now);
        return l;
    };
    if from >= now {
        l.season = Some(now);
        return l;
    }
    let mut laurel = None;
    for s in from..now {
        let first = s == from;
        let fin = season_final(s, if first { l.points } else { Points::default() });
        let winner = winner_of(fin);
        let gave = if first { l.points.red + l.points.blue } else { 0 };
        l.seasons.insert(
            0,
            SeasonRow { season: s, red: fin.red, blue: fin.blue, winner: winner.clone(), mine: l.team.clone(), gave },
        );
        laurel = winner.map(|banner| BannerSeason { banner, season: s + 1 });
    }
    l.seasons.truncate(SEASONS_KEPT);
    l.laurel = laurel.filter(|x| x.season == now);
    l.points = Points::default();
    l.season = Some(now);
    l
}
/// `laurelWorn(L, gameMinutes)`: the player's banner won the season just closed.
pub fn laurel_worn(l: &ArenaLeague, game_minutes: f64) -> bool {
    let s = roll_league(l, game_minutes);
    match (&s.team, &s.laurel) {
        (Some(t), Some(la)) => Some(la.season) == s.season && &la.banner == t,
        _ => false,
    }
}
/// `laurelBanner(L, gameMinutes)`: the banner wearing the laurel this season, or `None`.
pub fn laurel_banner(l: &ArenaLeague, game_minutes: f64) -> Option<String> {
    let s = roll_league(l, game_minutes);
    s.laurel.filter(|la| Some(la.season) == s.season).map(|la| la.banner)
}

// ── JOINING AND QUITTING ─────────────────────────────────────────────────────────────────────────────────────

/// `joinRefusal(L, banner, gameMinutes)`: 'already', 'other', 'season', 'banner', or `None`.
pub fn join_refusal(l: &ArenaLeague, banner: &str, game_minutes: f64) -> Option<&'static str> {
    if banner != "red" && banner != "blue" {
        return Some("banner");
    }
    let s = roll_league(l, game_minutes);
    if s.team.as_deref() == Some(banner) {
        return Some("already");
    }
    if s.team.is_some() {
        return Some("other");
    }
    if let (Some(left), Some(season)) = (&s.left, s.season) {
        if left.banner != banner && left.season >= season {
            return Some("season");
        }
    }
    None
}
/// A join's or a quit's answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Joined {
    /// Done.
    pub ok: bool,
    /// The new record.
    pub league: ArenaLeague,
    /// Why not.
    pub reason: Option<&'static str>,
}
/// `joinBanner(L, banner, gameMinutes)`.
pub fn join_banner(l: &ArenaLeague, banner: &str, game_minutes: f64) -> Joined {
    let reason = join_refusal(l, banner, game_minutes);
    let mut s = whole(&roll_league(l, game_minutes));
    if reason.is_some() {
        return Joined { ok: false, league: s, reason };
    }
    s.team = Some(banner.into());
    s.joined_at = Some(gm_floor(game_minutes) as i64);
    s.left = None;
    Joined { ok: true, league: s, reason: None }
}
/// `quitBanner(L, gameMinutes)`.
pub fn quit_banner(l: &ArenaLeague, game_minutes: f64) -> Joined {
    let mut s = whole(&roll_league(l, game_minutes));
    let Some(team) = s.team.take() else { return Joined { ok: false, league: s, reason: Some("none") } };
    s.left = Some(BannerSeason { banner: team, season: s.season.unwrap_or_else(|| season_of(game_minutes)) });
    s.joined_at = None;
    Joined { ok: true, league: s, reason: None }
}

// ── A BOUT RECORDED ──────────────────────────────────────────────────────────────────────────────────────────

/// `boutPoints({ won, champion, grand, repeat })`.
pub fn bout_points(won: bool, champion: bool, grand: bool, repeat: bool) -> i64 {
    if !won || repeat {
        0
    } else if grand {
        POINTS_GRAND
    } else if champion {
        POINTS_CHAMPION
    } else {
        POINTS_BOUT
    }
}
/// A ladder bout's end, as `leagueAfterBout` takes it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[allow(missing_docs)]
pub struct AfterBout {
    pub game_minutes: f64,
    pub tier: f64,
    pub label: Option<String>,
    pub opp: Option<String>,
    pub won: bool,
    pub how: Option<String>,
    pub purse: f64,
    pub champion: bool,
    pub grand: bool,
    pub repeat: bool,
}
/// `leagueAfterBout(L, o)`: a ladder bout's end kept, its points given to the banner worn.
pub fn league_after_bout(l: &ArenaLeague, o: &AfterBout) -> ArenaLeague {
    // CLIENT-DECIDES: the banner's points for a ladder win offline.
    let gm = gm_floor(o.game_minutes);
    let mut s = whole(&roll_league(l, gm));
    let pts = if s.team.is_some() { bout_points(o.won, o.champion, o.grand, o.repeat) } else { 0 };
    if let Some(t) = s.team.clone() {
        if pts != 0 {
            s.points.add(&t, pts);
        }
    }
    let clamp_num = |v: f64, lo: f64, hi: f64| if v.is_finite() { lo.max(hi.min(v.trunc())) } else { lo };
    let sm = |v: &Option<String>, n: usize| v.as_deref().map(|x| js::slice16(x, 0, n)).unwrap_or_default();
    s.bouts.insert(
        0,
        LeagueBout {
            at: gm as i64,
            tier: clamp_num(o.tier, 0.0, TIER_COUNT as f64 - 1.0) as i64,
            label: sm(&o.label, 80),
            opp: sm(&o.opp, 120),
            won: o.won,
            how: sm(&o.how, 12),
            purse: clamp_num(o.purse, 0.0, 1e9) as i64,
            team: s.team.clone(),
            champion: o.champion,
            grand: o.grand,
            points: pts,
        },
    );
    s.bouts.truncate(BOUTS_KEPT);
    if s.first_bout_at.is_none() {
        s.first_bout_at = Some(gm as i64);
    }
    if o.won && o.grand && s.grand_at.is_none() {
        s.grand_at = Some(gm as i64);
    }
    s
}

// ── THE ROSTER ───────────────────────────────────────────────────────────────────────────────────────────────

const SKILL_TIERS: f64 = 10.0;
const SKILL_SLOPE: f64 = 1.3;
/// `rosterWinChance(talent, tier, champion)`: a roster fighter's chance against the next bout of `tier`.
pub fn roster_win_chance(talent: f64, tier: i64, champion: bool) -> f64 {
    let diff = tier as f64
        + if champion { 0.6 } else { 0.0 }
        + if champion && tier == TIER_COUNT as i64 - 1 { 0.4 } else { 0.0 };
    let p = 1.0 / (1.0 + jsmath::exp((diff - talent * SKILL_TIERS) * SKILL_SLOPE));
    0.04f64.max(0.96f64.min(p))
}

struct Entrant {
    id: String,
    seed: u32,
    banner: &'static str,
    mobile: i64,
    name: String,
    home: String,
    epithet: String,
    talent: f64,
    pace: f64,
    start: i64,
}
fn roster_entrant(season: i64, i: i64, draw: Option<&mut NameDraw>) -> Entrant {
    let seed = arena_hash(season as f64, (0x4c00 + i) as f64);
    let mut rng = SeededRng::new(seed);
    let banner = if i % 2 == 0 { "red" } else { "blue" };
    let mobile = ROSTER_CLASSES[(rng.next() * ROSTER_CLASSES.len() as f64).floor() as usize];
    let (name, home, epithet) = match draw {
        Some(d) => {
            let who = fighter_identity(f64::from(seed), i, mobile, d);
            (who.name, who.home, who.epithet)
        }
        None => Default::default(),
    };
    let talent = 0.2 + 0.8 * js::pow(rng.next(), 1.6);
    let pace = 0.05 + rng.next() * 0.09;
    let start = (rng.next() * 24.0).floor() as i64;
    Entrant { id: format!("s{season}:{i}"), seed, banner, mobile, name, home, epithet, talent, pace, start }
}
/// One roster fighter's season up to a day.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct Climb {
    pub tier: i64,
    pub won: i64,
    pub wins: i64,
    pub losses: i64,
    pub points: i64,
    pub champs: i64,
    pub grand_day: Option<i64>,
    pub grand: bool,
}
fn roster_climb(e: &Entrant, day: i64) -> Climb {
    let mut rng = SeededRng::new(arena_hash(f64::from(e.seed), 0x51 as f64));
    let (mut tier, mut won, mut wins, mut losses, mut points, mut champs) = (0, 0, 0, 0, 0, 0);
    let mut grand_day: Option<i64> = None;
    let n = if day < e.start { 0 } else { ((day - e.start) as f64 * e.pace).floor() as i64 + 1 };
    let mut k = 0;
    while k < n && grand_day.is_none() {
        let champion = won >= BOUTS_PER_TIER;
        if rng.next() < roster_win_chance(e.talent, tier, champion) {
            wins += 1;
            if !champion {
                won += 1;
                points += POINTS_BOUT;
                k += 1;
                continue;
            }
            champs += 1;
            if tier == TIER_COUNT as i64 - 1 {
                points += POINTS_GRAND;
                grand_day = Some(DAYS_PER_YEAR.min(e.start + (k as f64 / e.pace).ceil() as i64));
            } else {
                points += POINTS_CHAMPION;
                tier += 1;
                won = 0;
            }
        } else {
            losses += 1;
        }
        k += 1;
    }
    Climb { tier, won, wins, losses, points, champs, grand_day, grand: grand_day.is_some() }
}
/// A roster fighter on a day (`leagueRoster`'s row).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct RosterRow {
    pub id: String,
    pub banner: &'static str,
    pub name: String,
    pub home: String,
    pub epithet: String,
    pub mobile: i64,
    #[serde(flatten)]
    pub climb: Climb,
    pub title: Option<&'static str>,
    pub days: Option<i64>,
    pub season: i64,
}
fn roster(season: i64, day: f64, mut draw: Option<&mut NameDraw>) -> Vec<RosterRow> {
    let d = 0f64.max((DAYS_PER_YEAR as f64).min(day.floor()));
    let d = if d.is_nan() { 0 } else { d as i64 };
    (0..ROSTER_PER_BANNER * 2)
        .map(|i| {
            let e = roster_entrant(season, i, draw.as_deref_mut());
            let c = roster_climb(&e, d);
            let title = if c.grand {
                Some(text::TITLES[TIER_COUNT - 1])
            } else if c.champs > 0 {
                text::TITLES.get((c.champs - 1) as usize).copied()
            } else {
                None
            };
            RosterRow {
                id: e.id,
                banner: e.banner,
                name: e.name,
                home: e.home,
                epithet: e.epithet,
                mobile: e.mobile,
                days: c.grand_day.map(|g| g - e.start),
                climb: c,
                title,
                season,
            }
        })
        .collect()
}
/// `leagueRoster(season, day)`: the season's every fighter of both banners on its day (1..360).
pub fn league_roster(season: i64, day: f64, draw: &mut NameDraw) -> Vec<RosterRow> {
    roster(season, day, Some(draw))
}
/// `rosterTotals(season, day)`: the roster's points by banner.
pub fn roster_totals(season: i64, day: i64) -> Points {
    let mut t = Points::default();
    for f in roster(season, day as f64, None) {
        t.add(f.banner, f.climb.points);
    }
    t
}

/// `leagueStandings`' answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[allow(missing_docs)]
pub struct Standings {
    pub season: i64,
    pub day: i64,
    pub red: i64,
    pub blue: i64,
    pub leader: Option<String>,
    pub mine: Option<String>,
    pub given: i64,
    pub points: Points,
}
/// `leagueStandings(L, gameMinutes)`: the roster's points and the player's this season.
pub fn league_standings(l: &ArenaLeague, game_minutes: f64) -> Standings {
    let s = roll_league(l, game_minutes);
    let day = season_day_of(game_minutes);
    let season = s.season.unwrap_or(0);
    let t = roster_totals(season, day);
    let red = t.red + s.points.red;
    let blue = t.blue + s.points.blue;
    Standings {
        season,
        day,
        red,
        blue,
        leader: winner_of(Points { red, blue }),
        mine: s.team.clone(),
        given: s.team.as_deref().map_or(0, |t| s.points.of(t)),
        points: s.points,
    }
}

/// One of the roster's Grand Champions (`rosterGrandChampions`' row).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct GrandChampion {
    pub season: i64,
    pub name: String,
    pub home: String,
    pub banner: &'static str,
    pub days: Option<i64>,
    pub grand_day: Option<i64>,
}
/// `rosterGrandChampions(L, gameMinutes)`: every roster Grand Champion this save has seen, the newest season first.
pub fn roster_grand_champions(l: &ArenaLeague, game_minutes: f64, draw: &mut NameDraw) -> Vec<GrandChampion> {
    let s = roll_league(l, game_minutes);
    let now = s.season.unwrap_or(0);
    let from = s.since.or(s.season).unwrap_or(0);
    let mut out = Vec::new();
    let mut season = now;
    while season >= from && season > now - 40 {
        let day = if season == now { season_day_of(game_minutes) } else { DAYS_PER_YEAR };
        // only a Grand Champion is named (the rest of the roster's names are never read here)
        let mut g: Vec<RosterRow> = roster(season, day as f64, None).into_iter().filter(|f| f.climb.grand).collect();
        g.sort_by_key(|f| f.climb.grand_day);
        for f in g {
            let i: i64 = f.id.rsplit(':').next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let who = fighter_identity(f64::from(arena_hash(season as f64, (0x4c00 + i) as f64)), i, f.mobile, draw);
            out.push(GrandChampion {
                season,
                name: who.name,
                home: who.home,
                banner: f.banner,
                days: f.days,
                grand_day: f.climb.grand_day,
            });
        }
        season -= 1;
    }
    out
}
