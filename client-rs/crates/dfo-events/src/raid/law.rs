//! A town's raid as every machine reads it: `src/net/raid/raidLaw.js`'s client half. The key's and the signature's
//! shapes, a raid's kind off its tuple, the day's generator and its roll of towns, the lanes past the Bay and their
//! parties, and the towns table's canon and hash. The relay's ledger (its words, kills, cleanse and slots) is the
//! relay's and is not here.

use crate::js::{is_integer, num_str, round, to_int32};

use super::util::{imul, mulberry_draw, sha256_hex};

pub const RAID_DAY_MINUTES: f64 = 1440.0;
pub const RAID_WINDOW_MINUTES: f64 = 120.0;
pub const RAID_START_LAST: f64 = 1320.0;
pub const RAID_TARGET_MIN: f64 = 15.0;
pub const RAID_TARGET_MAX: f64 = 25.0;
pub const RAID_TYPES: f64 = 3.0;
pub const RAID_SLACK_MINUTES: f64 = 2.0;
pub const RAID_WORD_KILLS_MAX: f64 = 999.0;
pub const RAID_KILL_MS: f64 = 1000.0;
pub const RAID_KILLS_BURST: f64 = 3.0;
pub const RAID_ACCOUNTS_MAX: f64 = 64.0;
pub const RAID_PRESENT_MS: f64 = 15000.0;
pub const RAID_WORD_MS: f64 = 5000.0;
pub const RAID_KEEP_MS: f64 = 600_000.0;
pub const RAID_TOP_MAX: usize = 3;
pub const RAID_DEFEND_KILLS_X: f64 = 3.0;
pub const RAID_DAY_SALT: i32 = 5;
pub const RAID_LANE_SALT: u32 = 0x85eb_ca6b;
const RAID_DAY_SEED: i32 = 0x4441_5953;
pub const RAID_REGIONS_MAX: f64 = 64.0;
pub const RAID_REGION_COUNT: i64 = 71;
pub const RAID_BAY_REGIONS: i64 = 62;
pub const RAID_LANES: i64 = 10;
pub const RAID_ZONE_LANE: i64 = 9;
pub const RAID_PIXEL_BOUND: f64 = 8192.0;
pub const RAID_TOWNS_BYTES_MAX: usize = 256 * 1024;
pub const RAID_TOWNS_CHUNK: usize = 12 * 1024;
pub const RAID_TOWNS_CHUNKS_MAX: usize = RAID_TOWNS_BYTES_MAX.div_ceil(RAID_TOWNS_CHUNK);

/// A raid's kinds, the hash's order.
pub const RAID_KIND_ORDER: [&str; 4] = ["classic", "waves", "defend", "escort"];
/// Each party's MobileTypes: the knights', the bandits', the orcs'.
pub const RAID_PARTY_KINDS: [&[i64]; 3] = [&[145], &[136, 138, 135, 139], &[7, 12, 24]];
/// Each lane's parties: the Bay's three, then each province's.
pub const RAID_LANE_PARTIES: [&[u8]; 10] =
    [&[0, 1, 2], &[0, 1, 2], &[1], &[1], &[0, 1], &[0, 1], &[1, 2], &[1], &[1], &[]];

/// Digits with no leading zero, at most `max` of them.
fn plain_digits(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
}

/// `RAID_KEY_RE`: `region:location:day` - a Bay region (0..61) with its MAPS.BSA location (0..9999), or a province's
/// region (62..70) with its town's own negative index (eight digits at most); the day seven digits at most.
pub fn raid_key_ok(key: &str) -> bool {
    let parts: Vec<&str> = key.split(':').collect();
    if parts.len() != 3 || !plain_digits(parts[0], 2) || !plain_digits(parts[2], 7) {
        return false;
    }
    let region: u32 = parts[0].parse().unwrap_or(99);
    match region {
        0..=61 => plain_digits(parts[1], 4),
        62..=70 => parts[1].strip_prefix('-').is_some_and(|d| plain_digits(d, 8) && d != "0"),
        _ => false,
    }
}

/// `raidDayOfKey`: a key's day, or None for no key.
pub fn raid_day_of_key(key: &str) -> Option<f64> {
    raid_key_ok(key).then(|| key.rsplit(':').next().and_then(|d| d.parse().ok()).unwrap_or(0.0))
}

/// `raidSig`: `st.tg.ty.px.py`.
pub fn raid_sig(st: f64, tg: f64, ty: f64, px: f64, py: f64) -> String {
    [st, tg, ty, px, py].map(num_str).join(".")
}

/// `RAID_SIG_RE`: `\d{1,11}.\d{1,2}.\d.-?\d{1,4}.-?\d{1,4}`.
pub fn raid_sig_ok(s: &str) -> bool {
    let p: Vec<&str> = s.split('.').collect();
    let digits =
        |s: &str, lo: usize, hi: usize| s.len() >= lo && s.len() <= hi && s.bytes().all(|b| b.is_ascii_digit());
    let signed = |s: &str| digits(s.strip_prefix('-').unwrap_or(s), 1, 4);
    p.len() == 5 && digits(p[0], 1, 11) && digits(p[1], 1, 2) && digits(p[2], 1, 1) && signed(p[3]) && signed(p[4])
}

/// `raidLedgerId`: `key|sig`.
pub fn raid_ledger_id(key: &str, st: f64, tg: f64, ty: f64, px: f64, py: f64) -> String {
    format!("{key}|{}", raid_sig(st, tg, ty, px, py))
}

/// The FNV-1a tuple hash a kind is read off: each part's text, then a separator.
fn tuple_hash(parts: &[String]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for p in parts {
        for u in p.encode_utf16() {
            h ^= u32::from(u);
            h = h.wrapping_mul(0x0100_0193);
        }
        h ^= 0x7c;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// `raidKindOfTuple`: a raid's kind off its key, start, target and party - every machine names the same.
pub fn raid_kind_of_tuple(key: &str, st: f64, tg: f64, ty: f64) -> &'static str {
    let parts = ["raid-kind".to_string(), key.to_string(), num_str(st), num_str(tg), num_str(ty)];
    RAID_KIND_ORDER[(tuple_hash(&parts) % 4) as usize]
}

/// `raidPartyKind`: is MobileType `t` one of party `ty`'s?
pub fn raid_party_kind(ty: f64, t: f64) -> bool {
    let i = ty as usize;
    ty >= 0.0 && ty.fract() == 0.0 && i < 3 && RAID_PARTY_KINDS[i].iter().any(|&k| k as f64 == t)
}

/// `raidDayRandom(day, lane)`: the day's generator, a lane its own.
#[derive(Clone, Debug)]
pub struct RaidDayRandom(u32);
impl RaidDayRandom {
    pub fn new(day: f64, lane: f64) -> Self {
        let a = to_int32(day * 7919.0)
            ^ RAID_DAY_SEED
            ^ imul(f64::from(RAID_DAY_SALT), f64::from(0x9e37_79b1u32))
            ^ imul(f64::from(to_int32(lane)), f64::from(RAID_LANE_SALT));
        RaidDayRandom(a as u32)
    }
    /// The next draw in [0, 1).
    pub fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        mulberry_draw(self.0)
    }
}

/// UnityEngine.Random.Range(int, int): min inclusive, max exclusive.
pub fn range_int(min: f64, max_exclusive: f64, random: &mut dyn FnMut() -> f64) -> f64 {
    if max_exclusive <= min {
        min
    } else {
        min + (random() * (max_exclusive - min)).floor()
    }
}

/// `raidsPerDay`: half a raid for each region the roll can pick.
pub fn raids_per_day(region_count: f64) -> f64 {
    round((f64::from(to_int32(region_count)).max(0.0) * 2.0) / 4.0)
}
/// `RAID_SLOTS_MAX`: the most raids a day rolls on a lane.
pub const RAID_SLOTS_MAX: f64 = 32.0;
/// `raidLaneCount`: a lane's day's count.
pub fn raid_lane_count(groups: f64) -> f64 {
    RAID_SLOTS_MAX.min(raids_per_day(groups))
}

/// `raidLaneOfRegion`: 0 the Bay, 1..9 a province, -1 none.
pub fn raid_lane_of_region(r: f64) -> i64 {
    if !is_integer(r) || r < 0.0 || r >= RAID_REGION_COUNT as f64 {
        return -1;
    }
    let n = r as i64;
    if n < RAID_BAY_REGIONS {
        0
    } else {
        n - (RAID_BAY_REGIONS - 1)
    }
}
/// `raidLaneOfKey`.
pub fn raid_lane_of_key(key: &str) -> i64 {
    if !raid_key_ok(key) {
        return -1;
    }
    raid_lane_of_region(key.split(':').next().and_then(|r| r.parse().ok()).unwrap_or(-1.0))
}
/// `raidLaneOpen`: a lane that stands raids (the open zone's stands none).
pub fn raid_lane_open(lane: f64) -> bool {
    is_integer(lane) && lane >= 0.0 && lane < RAID_LANES as f64 && lane != RAID_ZONE_LANE as f64
}
/// `raidLaneStands`: open, and on its province's turn (`src/net/frontLaw.js frontStands`).
pub fn raid_lane_stands(day: f64, lane: f64) -> bool {
    raid_lane_open(lane) && super::front::front_stands(day, lane)
}
/// `RAID_LANES_BEYOND`: the lanes past the Bay that stand raids.
pub fn raid_lanes_beyond() -> Vec<i64> {
    (1..RAID_LANES).filter(|&l| raid_lane_open(l as f64)).collect()
}
/// `raidLaneParties`: a lane's parties (the open zone's none).
pub fn raid_lane_parties(lane: f64) -> &'static [u8] {
    if is_integer(lane) && (0.0..10.0).contains(&lane) {
        RAID_LANE_PARTIES[lane as usize]
    } else {
        RAID_LANE_PARTIES[RAID_ZONE_LANE as usize]
    }
}

fn on_bay_map(px: f64, py: f64) -> bool {
    is_integer(px) && is_integer(py) && (0.0..1000.0).contains(&px) && (0.0..500.0).contains(&py)
}
fn world_pixel(v: f64) -> bool {
    is_integer(v) && v.abs() < RAID_PIXEL_BOUND
}
/// `raidSideOk`: a key's town on the side of the Bay's edge its lane says - the Bay's on its map, a province's off it.
pub fn raid_side_ok(key: &str, px: f64, py: f64) -> bool {
    let lane = raid_lane_of_key(key);
    if !raid_lane_open(lane as f64) {
        return false;
    }
    if lane == 0 {
        on_bay_map(px, py)
    } else {
        world_pixel(px) && world_pixel(py) && !on_bay_map(px, py)
    }
}

/// A town the roll may pick: its location index, its name and its map pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct RaidTown {
    pub index: f64,
    pub name: String,
    pub px: f64,
    pub py: f64,
}
/// A region's (or past the Bay an area's) towns.
#[derive(Clone, Debug, PartialEq)]
pub struct RaidTownGroup {
    pub region: f64,
    pub area: Option<f64>,
    pub towns: Vec<RaidTown>,
}
/// One raid as the day rolled it.
#[derive(Clone, Debug, PartialEq)]
pub struct RolledRaid {
    pub region: f64,
    pub area: Option<f64>,
    pub town: RaidTown,
    pub st: f64,
    pub ty: f64,
    pub tg: f64,
}

/// `rollRaidTowns`: `count` raids - a group evenly among those with a town left, a town in it struck off, its start,
/// its party (of `parties`) and its target, in that draw order.
pub fn roll_raid_towns(
    day: f64,
    regions: &[RaidTownGroup],
    count: f64,
    random: &mut dyn FnMut() -> f64,
    parties: &[u8],
) -> Vec<RolledRaid> {
    let mut lists: Vec<RaidTownGroup> = regions.to_vec();
    let mut out = Vec::new();
    let mut l = 0.0;
    while l < count && !lists.is_empty() {
        let i = range_int(0.0, lists.len() as f64, random) as usize;
        let j = range_int(0.0, lists[i].towns.len() as f64, random) as usize;
        let g = &mut lists[i];
        // a group with no towns names `undefined` in the JS; it never comes from a table, which lists only towns
        let Some(town) = (j < g.towns.len()).then(|| g.towns.remove(j)) else { break };
        let (region, area) = (g.region, g.area);
        if g.towns.is_empty() {
            lists.remove(i);
        }
        let st = day * RAID_DAY_MINUTES + range_int(0.0, RAID_START_LAST + 1.0, random);
        let pi = range_int(0.0, parties.len() as f64, random) as usize;
        let ty = parties.get(pi).map_or(f64::NAN, |&p| f64::from(p));
        let tg = range_int(RAID_TARGET_MIN, RAID_TARGET_MAX + 1.0, random);
        out.push(RolledRaid { region, area: area.filter(|a| is_integer(*a)), town, st, ty, tg });
        l += 1.0;
    }
    out
}

/// `raidTownsCanon`: the towns table as the relay hashes it - `[[region, [[index, px, py], ...]], ...]`.
pub fn raid_towns_canon(regions: &[RaidTownGroup]) -> String {
    let groups: Vec<String> = regions
        .iter()
        .map(|g| {
            let towns: Vec<String> =
                g.towns.iter().map(|t| format!("[{},{},{}]", num_str(t.index), num_str(t.px), num_str(t.py))).collect();
            format!("[{},[{}]]", num_str(g.region), towns.join(","))
        })
        .collect();
    format!("[{}]", groups.join(","))
}

/// `raidTownsHash`: the canon's SHA-256, hex.
pub fn raid_towns_hash(canon: &str) -> String {
    sha256_hex(canon)
}

/// `RAID_TOWNS_SHA_RE`.
pub fn raid_towns_sha_ok(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
