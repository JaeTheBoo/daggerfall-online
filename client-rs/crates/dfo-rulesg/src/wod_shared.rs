//! World of Daggerfall's camps, shared by every client of a room (`// src/world/worldOfDaggerfall/wodShared.js`): a
//! marker's site id, the sprung list and site tags a foes frame carries, checked as a reader takes them, and who keeps
//! a marker two players both sprang.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

use dfo_js::num_str;

/// The most sites one frame may name, as tags or as the sprung list.
pub const WOD_SITES_MAX: usize = 64;
/// A reader's allowance for one owner's camp foes.
pub const WOD_CAMP_PUPPETS_MAX: usize = 16;
/// A reader's allowance for one owner's fallen-star foes, counted apart from its camps'.
pub const WOD_STAR_PUPPETS_MAX: usize = 45;
/// Two springs inside this window (ms) are a race, settled by id.
pub const WOD_CLAIM_WINDOW_MS: f64 = 5000.0;
/// The longest age a sprung list states (ms, a day).
pub const WOD_AGE_MAX: f64 = 86_400_000.0;

fn re(cell: &'static OnceLock<Regex>, src: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(src).expect("a fixed pattern"))
}

/// Whether a string is a site id (`WOD_SITE_RE`): `px,py:` then an object id (with its index), `hold`, a rite's day,
/// a fallen star's part or a Brass Fissure's part. `[0-9]` stands for the JS `\d`, which is ASCII alone.
pub fn wod_site_ok(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"^-?[0-9]{1,5},-?[0-9]{1,5}:(?:[0-9]{1,10}(?:\.[0-9]{1,3})?|hold|rite\.[0-9]{1,9}|star\.[0-9]{1,10}\.[0-2](?:\.[mc])?|brass\.[0-2]\.[0-9](?:\.h)?)$",
    )
    .is_match(s)
}

/// The site of a day's faithful at a breach in pixel (px, py) (`riteSiteId`).
pub fn rite_site_id(px: f64, py: f64, day: f64) -> String {
    format!("{},{}:rite.{}", num_str(px), num_str(py), num_str(day))
}

/// Whether a site is a breach's faithful, today's or an older save's (`isRiteSite`).
pub fn is_rite_site(site: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r":rite(?:\.[0-9]{1,9})?$").is_match(site)
}

fn part_of(part: &str) -> String {
    if part.is_empty() {
        String::new()
    } else {
        format!(".{part}")
    }
}

/// A fallen star's site (`starSiteId`): night `n`, star `k`, `part` "" for its waves, "m" its master, "c" its circle.
pub fn star_site_id(px: f64, py: f64, n: f64, k: f64, part: &str) -> String {
    format!("{},{}:star.{}.{}{}", num_str(px), num_str(py), num_str(n), num_str(k), part_of(part))
}

/// A Brass Fissure's site (`brassSiteId`): the season's stage, the fissure's number, `part` "h" for its Colossus.
pub fn brass_site_id(px: f64, py: f64, stage: f64, k: f64, part: &str) -> String {
    format!("{},{}:brass.{}.{}{}", num_str(px), num_str(py), num_str(stage), num_str(k), part_of(part))
}

/// Whether a site is a Brass Fissure's (`isBrassSite`).
pub fn is_brass_site(site: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r":brass\.[0-2]\.[0-9](?:\.h)?$").is_match(site)
}

/// Whether a site is a Heart Fissure's Colossus's (`isColossusSite`).
pub fn is_colossus_site(site: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r":brass\.[0-2]\.[0-9]\.h$").is_match(site)
}

/// Whether a site is a fallen star's (`isStarSite`).
pub fn is_star_site(site: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r":star\.[0-9]{1,10}\.[0-2](?:\.[mc])?$").is_match(site)
}

/// A marker's site (`wodSiteId`): `oid` its object id as written (or "hold"), `n` its index among the pixel's
/// markers of that object id; 0 is left unwritten.
pub fn wod_site_id(px: f64, py: f64, oid: &str, n: f64) -> String {
    let tail = if n > 0.0 { format!(".{}", num_str(n)) } else { String::new() };
    format!("{},{}:{oid}{tail}", num_str(px), num_str(py))
}

/// A frame's sprung list (`validSites`): the valid `[site, ageMs]` entries, each site once, the age held to
/// [0, WOD_AGE_MAX].
pub fn valid_sites(raw: &Value) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    let Some(list) = raw.as_array() else { return out };
    for e in list {
        if out.len() >= WOD_SITES_MAX {
            break;
        }
        let Some([s, age]) = e.as_array().and_then(|a| <&[Value; 2]>::try_from(a.as_slice()).ok()) else {
            continue;
        };
        let (Some(s), Some(age)) = (s.as_str(), age.as_f64().filter(|a| a.is_finite())) else { continue };
        if !wod_site_ok(s) || out.iter().any(|o| o.0 == s) {
            continue;
        }
        out.push((s.to_string(), dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(WOD_AGE_MAX, age))));
    }
    out
}

/// A frame's site tags (`validSiteTags`): the owner's record number to its site, in the order first heard (a later tag
/// of the same number replaces the site in place, as a JS Map's `set` does).
pub fn valid_site_tags(raw: &Value) -> Vec<(f64, String)> {
    let mut out: Vec<(f64, String)> = Vec::new();
    let Some(list) = raw.as_array() else { return out };
    for e in list {
        if out.len() >= WOD_SITES_MAX {
            break;
        }
        let Some([i, s]) = e.as_array().and_then(|a| <&[Value; 2]>::try_from(a.as_slice()).ok()) else {
            continue;
        };
        let Some(i) = i.as_f64().filter(|i| i.is_finite() && i.fract() == 0.0 && *i >= 0.0) else { continue };
        let Some(s) = s.as_str().filter(|s| wod_site_ok(s)) else { continue };
        match out.iter_mut().find(|o| o.0 == i) {
            Some(o) => o.1 = s.to_string(),
            None => out.push((i, s.to_string())),
        }
    }
    out
}

/// Whether MY copy of a marker yields to a peer's (`yieldsTo`): the first to spring it keeps it; inside the claim
/// window the smaller id. Never on an age not yet heard (NaN). Ids compare in UTF-16 order, as JS `<` does.
pub fn yields_to(mine: &str, theirs: &str, my_age: f64, their_age: f64) -> bool {
    if mine.is_empty() || theirs.is_empty() || mine == theirs {
        return false;
    }
    if !their_age.is_finite() || !my_age.is_finite() {
        return false;
    }
    if (my_age - their_age).abs() <= WOD_CLAIM_WINDOW_MS {
        return dfo_js::utf16_cmp(theirs, mine).is_lt();
    }
    their_age > my_age
}
