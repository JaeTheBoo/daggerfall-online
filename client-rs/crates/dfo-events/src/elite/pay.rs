//! The Elite Breach's pay and start laws the client shows: `src/net/eliteGates/egPay.js` (marks, panoply odds, embers,
//! spoils seeds), `src/net/eliteGates/egStartLaw.js` (where a company may start, the Wager) and
//! `src/net/eliteGates/egMight.js` (the purse a signed might grows).

use crate::js::{is_safe_integer, to_int32, to_uint32, JsMath};

/// The Wager's marks paid.
pub const EG_PAY_MARKS: f64 = 20.0;
/// The panoply's pity.
pub const EG_PANOPLY_PITY: f64 = 10.0;
/// A Valkynaz Redoubt's panoply odds: one in so many.
pub const EG_PANOPLY_VALK_IN: f64 = 3.0;
/// A Valkynaz's key odds.
pub const EG_VALK_KEY_ODDS: f64 = 1.0 / 4.0;
/// The embers the sink takes.
pub const EG_SINK_EMBERS: f64 = 20.0;
/// A lord's arm: one in so many.
pub const EG_LORD_ARM_IN: f64 = 8.0;
/// The panoply's pieces.
pub const EG_PANOPLY_KEYS: [&str; 9] =
    ["warhelm", "right-pauldron", "left-pauldron", "cuirass", "gauntlets", "greaves", "boots", "shield", "saber"];

/// `EG_PANOPLY_IDS`: each piece's item id.
pub fn eg_panoply_ids() -> Vec<String> {
    EG_PANOPLY_KEYS.iter().map(|k| format!("panoply-{k}")).collect()
}

/// `egValkRedoubt`: a Valkynaz's Redoubt (every fifth).
pub fn eg_valk_redoubt(w: f64) -> bool {
    is_safe_integer(w) && w >= 5.0 && w % 5.0 == 0.0
}

/// `egSpoilsPasses`: a Valkynaz's Redoubt rolls its spoils twice.
pub fn eg_spoils_passes(w: f64) -> f64 {
    if eg_valk_redoubt(w) {
        2.0
    } else {
        1.0
    }
}

/// `egPanoplyIn`: the panoply's odds at a Redoubt, one in so many.
pub fn eg_panoply_in(w: f64) -> f64 {
    if eg_valk_redoubt(w) {
        EG_PANOPLY_VALK_IN
    } else {
        4f64.js_max(12.0 - (1.0f64.max(f64::from(to_int32(w))) / 2.0).floor())
    }
}

/// `egLegendaryShare`.
pub fn eg_legendary_share(w: f64) -> f64 {
    0.65f64.js_min(0.2 + 0.03 * (1.0f64.max(f64::from(to_int32(w))) - 1.0))
}

fn mix(x: u32) -> u32 {
    let x = (x ^ (x >> 16)).wrapping_mul(2_246_822_507);
    let x = (x ^ (x >> 13)).wrapping_mul(3_266_489_909);
    x ^ (x >> 16)
}

/// `egPassSeed`: a pass's own seed.
pub fn eg_pass_seed(seed: f64, pass: f64) -> u32 {
    if pass != 0.0 && !pass.is_nan() {
        mix(to_uint32(seed) ^ (to_int32(pass).wrapping_mul(-1_640_531_527_i32) as u32))
    } else {
        to_uint32(seed)
    }
}

/// `egPanoplyDraw`.
pub fn eg_panoply_draw(seed: f64, pass: f64) -> f64 {
    f64::from(mix(eg_pass_seed(seed, pass) ^ 2_051_060_197)) / 4_294_967_296.0
}

/// `egSpoilsSeed`: a run's spoils seed from its circle and the relay's nonce (16 hex digits, else zeros).
pub fn eg_spoils_seed(c: f64, nonce: Option<&str>) -> u32 {
    let n = nonce
        .filter(|n| n.len() == 16 && n.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        .unwrap_or("0000000000000000");
    let hi = u32::from_str_radix(&n[..8], 16).unwrap_or(0);
    let lo = u32::from_str_radix(&n[8..], 16).unwrap_or(0);
    mix(mix(to_uint32(c) ^ hi) ^ lo)
}

/// `egPanoplyHit`.
pub fn eg_panoply_hit(seed: f64, w: f64, pass: f64) -> bool {
    eg_panoply_draw(seed, pass) * eg_panoply_in(w) < 1.0
}

/// `egEmbersOf`: a Valkynaz's embers, and one more for the season's first.
pub fn eg_embers_of(w: f64, first_this_season: bool) -> f64 {
    (if eg_valk_redoubt(w) { 1.0 + (w / 10.0).floor() } else { 0.0 }) + if first_this_season { 1.0 } else { 0.0 }
}

/// The most decrees the Wager takes.
pub const EG_WAGER_MAX: usize = 3;
/// The deepest start.
pub const EG_START_DEEPEST: f64 = 999.0;
/// `EG_WAGER_FAMILY_OF`: each decree's family, by id.
pub const EG_WAGER_FAMILY_OF: [&str; 20] = [
    "blows", "blows", "blows", "blows", "legion", "legion", "legion", "legion", "legion", "ground", "ground", "ground",
    "ground", "covenant", "covenant", "lord", "lord", "lord", "lord", "ground",
];

/// `egStartsFrom`: the Redoubts a company may start after, deepest first, then 0 (the first hall): the season's taken
/// ones, else half the best.
pub fn eg_starts_from(season: &[f64], best: f64) -> Vec<f64> {
    let ok = |w: f64| is_safe_integer(w) && (1.0..=EG_START_DEEPEST).contains(&w);
    let mut taken: Vec<f64> = Vec::new();
    for &w in season.iter().filter(|w| ok(**w)) {
        if !taken.contains(&w) {
            taken.push(w);
        }
    }
    let best = if best.is_nan() { 0.0 } else { best };
    let mut deeper = if !taken.is_empty() {
        taken
    } else if ok((best / 2.0).floor()) {
        vec![(best / 2.0).floor()]
    } else {
        vec![]
    };
    deeper.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    deeper.push(0.0);
    deeper
}

/// `egMayStart`.
pub fn eg_may_start(starts: Option<&[f64]>, ew: f64) -> bool {
    ew == 0.0 || starts.is_some_and(|s| is_safe_integer(ew) && ew > 0.0 && s.contains(&ew))
}

/// `egWagerOf`: the Wager's decree ids sorted, one a family, three at most; `None` when it breaks the law.
pub fn eg_wager_of(ids: Option<&[f64]>) -> Option<Vec<f64>> {
    let Some(ids) = ids else { return Some(vec![]) };
    if ids.len() > EG_WAGER_MAX {
        return None;
    }
    let mut fams: Vec<&str> = Vec::new();
    for &id in ids {
        let fam = if is_safe_integer(id) && id >= 0.0 { EG_WAGER_FAMILY_OF.get(id as usize).copied() } else { None };
        let fam = fam.filter(|f| !fams.contains(f))?;
        fams.push(fam);
    }
    let mut out = ids.to_vec();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(out)
}

/// `egWagerTakes`: the Wager may take one more decree.
pub fn eg_wager_takes(wg: &[f64], id: f64) -> bool {
    let mut all = wg.to_vec();
    all.push(id);
    eg_wager_of(Some(&all)).is_some()
}

/// `mightOk`: a signed might within its bounds (100..1000).
pub fn might_ok(mg: f64) -> bool {
    is_safe_integer(mg) && (100.0..=1000.0).contains(&mg)
}

/// `egPurseX`: the factor a signed might grows a purse by (1 when none is signed).
pub fn eg_purse_x(mg: f64) -> f64 {
    if might_ok(mg) {
        mg / 100.0
    } else {
        1.0
    }
}
