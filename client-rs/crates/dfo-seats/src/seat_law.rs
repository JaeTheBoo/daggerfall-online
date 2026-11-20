//! The seats' law as the client reads it (`src/net/townSeatLaw.js`): the registry's report, the Charter's and the
//! arrival's words, the map's marks, the seat week's clock, the Seat tab's lines, holding a seat (the Tithe, the shops'
//! factor, the Edicts, Standing), the Bounty's sites, the battles' week and words, crown politics and the Seasons.
//!
//! The service reckons every outcome (the Turning, the upkeep, the Rights, the Edicts' law - server-account/src/
//! seatTurning.js); its answers come as JSON, so a dressed seat, its holder, its battle, a guild and a Chronicle row are
//! read here as `serde_json::Value` in the service's own shapes:
//! - a seat `{ key, name, region, tier, pixel, domain?, charter?, holder?, battle?, charterSeat?, forts? }`;
//! - a holder `{ guild: { id, name, tag, heraldry? }, standing, was?, since, tithe, edict }`;
//! - a battle `{ kind, startsAt, endsAt, state, guild, against }` (seconds), or the board's `{ kind, startsAt (ms),
//!   moved, attackerGuild, defenderGuild }`.
//!
//! The rules the Turning alone runs (turningPlan, the witnesses' ignore list, conscription, the fealties' reckoning, the
//! schedule's placing, the Royal ladder's standings, the Season's titles) are the service's and are not here.

use dfo_assets::maps::{BAY_REGION_COUNT, REGION_NAMES};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

use crate::fort::{fort_work, market_hall_tithe_cap, REVOLT_REBELS};
use crate::js::{is_safe_int, locale, max, min, num_str, safe_int, to_number, upper_first};
use crate::kingdom::{heraldry_hex, is_free_land, kingdom_name, kingdom_of, kingdom_seat_name, march_of};

// ─── reading the service's JSON as the JS reads it ───

/// `v?.k`, a null read as absent (what `??` passes over).
fn at<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v?.get(k).filter(|x| !x.is_null())
}
/// `${v}` of a read field.
fn ts(v: Option<&Value>) -> String {
    dfo_items::js::template_string(v)
}
/// `Number(v)` of a read field (undefined NaN, null 0).
fn num(v: Option<&Value>) -> f64 {
    to_number(v)
}
/// `v === s`.
fn is(v: Option<&Value>, s: &str) -> bool {
    v.and_then(Value::as_str) == Some(s)
}
/// JS truthiness of a read field.
fn truthy(v: Option<&Value>) -> bool {
    dfo_items::js::truthy(v)
}

/// `SEAT_TIERS`.
pub const SEAT_TIERS: [&str; 2] = ["palace", "crown"];
/// `CROWN_SEAT_REGIONS`: the crown seats by their region's index, past the Bay too.
pub const CROWN_SEAT_REGIONS: [(i64, &str); 10] = [
    (17, "daggerfall"),
    (23, "wayrest"),
    (20, "sentinel"),
    (64, "skyrim"),
    (65, "morrowind"),
    (66, "summerset"),
    (67, "valenwood"),
    (68, "elsweyr"),
    (69, "blackmarsh"),
    (70, "cyrodiil"),
];
/// `CROWN_SEAT_REGIONS[region]`.
pub fn crown_of_region(region: i64) -> Option<&'static str> {
    CROWN_SEAT_REGIONS.iter().find(|(r, _)| *r == region).map(|(_, k)| *k)
}
/// `CROWN_SEAT_REGIONS[v]` of a read field (a whole number naming a crown's region).
fn crown_of(v: Option<&Value>) -> Option<&'static str> {
    let r = num(v);
    (r.fract() == 0.0).then(|| crown_of_region(r as i64)).flatten()
}

pub const SEAT_WITNESS_UNMATCHED_MAX: f64 = 3.0;
pub const SEAT_WITNESSES_AUDIT: f64 = 3.0;
pub const SEAT_WITNESS_IGNORED_S: f64 = 7.0 * 86400.0;
pub const SEAT_WITNESS_REPORTS_HOUR: f64 = 24.0;
pub const SEAT_REPORT_EVERY_S: f64 = 86400.0;
/// `SEATS_SWITCH`.
pub const SEATS_SWITCH: [&str; 3] = ["off", "dev", "on"];
/// `seatsSwitchOf`.
pub fn seats_switch_of(v: &Value) -> &'static str {
    SEATS_SWITCH.iter().find(|s| v.as_str() == Some(**s)).copied().unwrap_or("off")
}
/// `seatKeyOk`: a location's map id, unsigned.
pub fn seat_key_ok(k: f64) -> bool {
    is_safe_int(k) && (0.0..=4_294_967_295.0).contains(&k)
}
/// `seatRegionOk`: a region of REGION_NAMES (0..70).
pub fn seat_region_ok(r: f64) -> bool {
    is_safe_int(r) && r >= 0.0 && r < REGION_NAMES.len() as f64
}
/// `SEAT_PIXEL_SPAN`: the world's grid's half span.
pub const SEAT_PIXEL_SPAN: f64 = 8192.0;
fn pixel_ok(p: Option<&Value>) -> bool {
    p.and_then(Value::as_array)
        .is_some_and(|a| a.len() == 2 && a.iter().all(|v| safe_int(Some(v)).is_some_and(|x| x.abs() < SEAT_PIXEL_SPAN)))
}
fn location_name_ok(n: Option<&Value>) -> bool {
    n.and_then(Value::as_str).is_some_and(|s| {
        let len = crate::js::js_len(s);
        (1..=48).contains(&len) && s.bytes().all(|b| (0x20..=0x7e).contains(&b)) && s.trim() == s
    })
}
/// `seatReportOf`: a seat as a client reports it, canonical (`{ key, name, region, tier, pixel }`), or None. A crown
/// stands in its crown's region and bears its seat's name.
pub fn seat_report_of(raw: &Value) -> Option<Value> {
    let o = raw.as_object()?;
    let (key, name, region, tier, pixel) =
        (o.get("key"), o.get("name"), o.get("region"), o.get("tier"), o.get("pixel"));
    safe_int(key).filter(|k| seat_key_ok(*k))?;
    let r = safe_int(region).filter(|r| seat_region_ok(*r))?;
    let t = tier.and_then(Value::as_str).filter(|t| SEAT_TIERS.contains(t))?;
    if !location_name_ok(name) || !pixel_ok(pixel) {
        return None;
    }
    if t == "crown" && crown_of_region(r as i64).and_then(kingdom_seat_name) != name.and_then(Value::as_str) {
        return None;
    }
    let p = pixel?.as_array()?;
    Some(json!({ "key": key, "name": name, "region": region, "tier": t, "pixel": [p[0], p[1]] }))
}
/// `seatReportText`: the bytes three witnesses must agree on.
pub fn seat_report_text(seat: &Value) -> String {
    let px = |i: usize| seat.get("pixel").and_then(|p| p.get(i));
    let a = json!([seat.get("key"), seat.get("name"), seat.get("region"), seat.get("tier"), px(0), px(1)]);
    dfo_items::js::stringify(&a)
}
/// `parseSeatReport`: a report read back - `{ seat }`, the seat it names, or None.
pub fn parse_seat_report(text: &str) -> Option<Value> {
    let a: Value = serde_json::from_str(text).ok()?;
    let a = a.as_array().filter(|a| a.len() == 6)?;
    let seat =
        seat_report_of(&json!({ "key": a[0], "name": a[1], "region": a[2], "tier": a[3], "pixel": [a[4], a[5]] }))?;
    (seat_report_text(&seat) == text).then(|| json!({ "seat": seat }))
}

// ─── the Charter's and the arrival's words ───

/// `guildWords`: "the Silver Hand <SH>".
pub fn guild_words(g: &Value) -> String {
    let name = ts(g.get("name"));
    let n = if name.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("the ")) {
        format!("the {}", dfo_items::js::from_units(&dfo_items::js::units(&name)[4..]))
    } else {
        name
    };
    format!("{n} <{}>", ts(g.get("tag")))
}
fn guild_or_undefined(v: Option<&Value>) -> String {
    v.map_or_else(|| guild_words(&Value::Null), guild_words)
}
/// `charterName`: "the Charter of Anticlere", a crown's "the Crown Charter of Wayrest", a region's "the Charter of Koegria".
pub fn charter_name(seat: Option<&Value>) -> String {
    if is(at(seat, "tier"), "crown") {
        let k =
            crown_of(at(seat, "region")).and_then(kingdom_name).map_or_else(|| ts(at(seat, "name")), str::to_string);
        return format!("the Crown Charter of {k}");
    }
    let region = num(at(seat, "region"));
    let rname = (region.fract() == 0.0 && region >= 0.0).then(|| REGION_NAMES.get(region as usize)).flatten();
    if truthy(at(seat, "domain")) {
        if let Some(r) = rname.filter(|r| !r.is_empty()) {
            return format!("the Charter of {r}");
        }
    }
    format!("the Charter of {}", at(seat, "name").map_or_else(String::new, |n| ts(Some(n))))
}
/// `holdingWords`: a holding named in its Charter's words - the arrival's sentence, or (`boxed`) the map box's.
pub fn holding_words(seat: &Value, boxed: bool) -> String {
    let c = at(Some(seat), "charterSeat");
    let holder = at(at(c, "holder"), "guild");
    let town = ts(seat.get("name"));
    let charter = charter_name(c);
    match (boxed, holder) {
        (true, Some(h)) => format!("{town}, in {charter}: held by {}", guild_words(h)),
        (true, None) => format!("{town}, in {charter}: unheld"),
        (false, Some(h)) => format!("{town}, in {charter}, held by {}.", guild_words(h)),
        (false, None) => format!("{town}, in {charter}. Its Charter is unheld."),
    }
}
/// `holdingTabLine`: the Seat tab's line at a holding's board.
pub fn holding_tab_line(seat: &Value) -> String {
    let c = at(Some(seat), "charterSeat");
    format!(
        "{} is a holding of {}. Its Charter is won, held and besieged at {}, and everything given or earned here counts there.",
        ts(seat.get("name")),
        charter_name(c),
        at(c, "name").map_or_else(String::new, |n| ts(Some(n)))
    )
}
/// `siegeCalledClause`: " A siege is called for Wednesday at 20:00 UTC." for a placed siege not yet over, or ''.
pub fn siege_called_clause(battle: Option<&Value>, now_ms: f64) -> String {
    if !is(at(battle, "kind"), "siege") || is(at(battle, "state"), "void") {
        return String::new();
    }
    let Some(starts) = crate::js::finite(at(battle, "startsAt")) else { return String::new() };
    if crate::js::finite(at(battle, "endsAt")).is_some_and(|e| now_ms >= e * 1000.0) {
        return String::new();
    }
    format!(" A siege is called for {}.", battle_when_text(starts * 1000.0))
}
/// `seatArrivalLine`: the arrival's line - "Anticlere. Its Charter is unheld."; a held, a crown's, a holding's.
/// `holder` the holder's guild (the seat's own where None is passed for it: `holder_given` false).
pub fn seat_arrival_line(seat: &Value, holder: Option<&Value>, holder_given: bool, now_ms: f64) -> String {
    if at(Some(seat), "charterSeat").is_some() {
        return holding_words(seat, false);
    }
    let holder = if holder_given { holder.filter(|h| !h.is_null()) } else { at(at(Some(seat), "holder"), "guild") };
    let siege = siege_called_clause(seat.get("battle"), now_ms);
    let name = ts(seat.get("name"));
    if is(seat.get("tier"), "crown") {
        let k = crown_of(seat.get("region")).and_then(kingdom_name).map_or_else(|| name.clone(), str::to_string);
        return match holder {
            Some(h) if truthy(Some(h)) => {
                format!("{name}, capital of the Kingdom of {k}, held by {}.{siege}", guild_words(h))
            }
            _ => format!("{name}, capital of the Kingdom of {k}. Its Crown Charter is unheld.{siege}"),
        };
    }
    match holder {
        Some(h) if truthy(Some(h)) => format!("{name}, held by {}.{siege}", guild_words(h)),
        _ => format!("{name}. Its Charter is unheld.{siege}"),
    }
}
/// `seatInfoLine`: the map box's line - "The Charter of Anticlere: unheld".
pub fn seat_info_line(seat: &Value, holder: Option<&Value>) -> String {
    if at(Some(seat), "charterSeat").is_some() {
        return holding_words(seat, true);
    }
    let charter = upper_first(&charter_name(Some(seat)));
    match holder.filter(|h| truthy(Some(h))) {
        Some(h) => format!("{charter}: held by {}", guild_words(h)),
        None => format!("{charter}: unheld"),
    }
}

// ─── the map's marks and the banners ───

/// `SEAT_RING_UNHELD`: the unheld ring's stone grey.
pub const SEAT_RING_UNHELD: &str = "#8a8a8a";
/// `KINGDOM_BANNER_COLOURS`: each crown's metal as a heraldry colour.
pub const KINGDOM_BANNER_COLOURS: [(&str, &str); 10] = [
    ("daggerfall", "azure"),
    ("wayrest", "crimson"),
    ("sentinel", "gold"),
    ("skyrim", "argent"),
    ("morrowind", "sanguine"),
    ("summerset", "celeste"),
    ("valenwood", "teal"),
    ("elsweyr", "tenne"),
    ("blackmarsh", "umber"),
    ("cyrodiil", "purpure"),
];
fn banner_colour(k: &str) -> Option<&'static str> {
    KINGDOM_BANNER_COLOURS.iter().find(|(id, _)| *id == k).map(|(_, c)| *c)
}
/// `KINGDOM_METALS[k]`: a crown's metal's hex.
pub fn kingdom_metal(k: &str) -> Option<&'static str> {
    banner_colour(k).and_then(heraldry_hex)
}
/// `FREE_LAND_RING`: a free land's green.
pub const FREE_LAND_RING: &str = "#2f8f4e";
/// `SEAT_RING_SIEGE`: a siege week's burning edge.
pub const SEAT_RING_SIEGE: &str = "#d9532b";
/// `SEAT_BANNERS_MAX`.
pub const SEAT_BANNERS_MAX: f64 = 8.0;
fn hex_of(v: Option<&Value>) -> Option<&'static str> {
    v.and_then(Value::as_str).and_then(heraldry_hex)
}
/// `seatMapMark`: `{ ring, crown, second, fill, split, siege }` - how a seat is marked on the map.
pub fn seat_map_mark(seat: &Value) -> Value {
    let region = num(seat.get("region"));
    let ri = if region.fract() == 0.0 { region as i64 } else { i64::MIN };
    let crown = if is(seat.get("tier"), "crown") { crown_of(seat.get("region")).and_then(kingdom_metal) } else { None };
    let second = if let Some(m) = march_of(ri) {
        json!(m.iter().map(|k| kingdom_metal(k)).collect::<Vec<_>>())
    } else if is_free_land(ri) {
        json!([FREE_LAND_RING])
    } else {
        Value::Null
    };
    let base = at(Some(seat), "charterSeat").unwrap_or(seat);
    let h = at(at(at(Some(base), "holder"), "guild"), "heraldry");
    let fill = h.and_then(|h| hex_of(h.get("field")));
    let ring = if h.is_some() { hex_of(at(h, "border")).unwrap_or(SEAT_RING_UNHELD) } else { SEAT_RING_UNHELD };
    let b = at(Some(seat), "battle");
    let split = if !truthy(seat.get("holder")) && is(at(b, "kind"), "tourney") {
        json!([
            hex_of(at(at(at(b, "guild"), "heraldry"), "field")).unwrap_or(SEAT_RING_UNHELD),
            hex_of(at(at(at(b, "against"), "heraldry"), "field")).unwrap_or(SEAT_RING_UNHELD),
        ])
    } else {
        Value::Null
    };
    json!({ "ring": ring, "crown": crown, "second": second, "fill": fill, "split": split, "siege": is(at(b, "kind"), "siege") })
}
/// `seatPlainBanner`: an unheld seat's banner - the kingdom's metal, a March's two - or None for a Free Land.
pub fn seat_plain_banner(seat: &Value) -> Option<Value> {
    let region = num(seat.get("region"));
    let ri = if region.fract() == 0.0 { region as i64 } else { i64::MIN };
    if is_free_land(ri) {
        return None;
    }
    if let Some([a, b]) = march_of(ri) {
        return Some(json!({ "field": banner_colour(a), "border": banner_colour(b), "device": null }));
    }
    let k = kingdom_of(ri)?;
    Some(json!({ "field": banner_colour(k), "border": banner_colour(k), "device": null }))
}
/// `seatBannerOf`: a held seat's holder's heraldry, else the kingdom's plain banner.
pub fn seat_banner_of(seat: &Value) -> Option<Value> {
    at(at(at(Some(seat), "holder"), "guild"), "heraldry").cloned().or_else(|| seat_plain_banner(seat))
}

// ─── the seat week ───

const H: f64 = 3_600_000.0;
/// `src/net/wire.js` ONLINE_EPOCH_MS.
pub const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
pub const SEAT_WEEK_MS: f64 = 7.0 * 24.0 * H;
pub const SEAT_WEEK0_MS: f64 = ONLINE_EPOCH_MS + 6.0 * 24.0 * H + 18.0 * H;
pub const SEAT_RECKONING_MS: f64 = 2.0 * 24.0 * H;
/// `seatWeekOf`: the seat week holding `ms` (-1 before the first Turning).
pub fn seat_week_of(ms: f64) -> f64 {
    ((ms - SEAT_WEEK0_MS) / SEAT_WEEK_MS).floor()
}
/// `seatWeekStartMs`.
pub fn seat_week_start_ms(n: f64) -> f64 {
    SEAT_WEEK0_MS + n * SEAT_WEEK_MS
}
/// `seatPhaseOf`: 'muster', or 'reckoning' (the week's last 48 hours).
pub fn seat_phase_of(ms: f64) -> &'static str {
    if ms - seat_week_start_ms(seat_week_of(ms)) >= SEAT_WEEK_MS - SEAT_RECKONING_MS {
        "reckoning"
    } else {
        "muster"
    }
}

// ─── influence ───

pub const SEAT_PLEDGE_REGIONS_MAX: f64 = 5.0;
/// `seatMay`: pledge (Guildmaster, Officer), tribute (Guildmaster).
pub fn seat_may(rank: f64, power: &str) -> bool {
    match power {
        "pledge" => rank == 0.0 || rank == 1.0,
        "tribute" => rank == 0.0,
        _ => false,
    }
}
pub const WATCH_INFLUENCE: f64 = 1.0;
pub const WATCH_DAY_CAP: f64 = 60.0;
pub const GATE_INFLUENCE: f64 = 300.0;
pub const GATE_WEEK_CAP: f64 = 900.0;
pub const GATE_REGION_AGREE: f64 = 3.0;
pub const HOME_INFLUENCE_DAY: f64 = 25.0;
pub const HOMES_SEAT_MAX: f64 = 5.0;
pub const RENOWN_XP_PER_INFLUENCE: f64 = 20.0;
pub const RENOWN_WEEK_CAP: f64 = 400.0;
pub const WRIT_INFLUENCE_PER_MARK: f64 = 1.0;
pub const TRIBUTE_MARKS_PER_INFLUENCE: f64 = 10.0;
pub const TRIBUTE_SHARE_MAX: f64 = 0.2;
pub const HUNT_INFLUENCE: f64 = 25.0;
pub const HUNT_WEEK_CAP: f64 = 250.0;
pub const ACCOUNT_SEAT_WEEK_CAP: f64 = 2000.0;
pub const SEAT_MEMBER_WAIT_S: f64 = 7.0 * 86400.0;
pub const SEAT_LEGACY_SHARE: f64 = 0.1;
pub const SEAT_PLEDGES_HOUR: f64 = 30.0;
pub const SEAT_WATCH_CLAIM_MAX: f64 = 12.0;

// ─── the Seat tab's words ───

/// `seatSpanWords`: "2d 4h", "3h 20m", "12m".
pub fn seat_span_words(s: f64) -> String {
    let t = max(0.0, s.floor());
    let d = (t / 86400.0).floor();
    let h = ((t % 86400.0) / 3600.0).floor();
    let m = ((t % 3600.0) / 60.0).floor();
    if d > 0.0 {
        format!("{}d {}h", num_str(d), num_str(h))
    } else if h > 0.0 {
        format!("{}h {}m", num_str(h), num_str(m))
    } else {
        format!("{}m", num_str(m))
    }
}
/// `seatWeekLine`: the Muster until the Reckoning, then the Reckoning until the Turning.
pub fn seat_week_line(phase: &str, reckoning_at: f64, turning_at: f64, now_s: f64) -> String {
    if phase == "reckoning" {
        format!(
            "The Reckoning: pledges are locked. The Turning comes Sunday 18:00 UTC, in {}.",
            seat_span_words(turning_at - now_s)
        )
    } else {
        format!("The Muster: pledges close Friday 18:00 UTC, in {}.", seat_span_words(reckoning_at - now_s))
    }
}
/// `seatStandingLine`: "1. the Silver Hand <SH> - 8,393 influence".
pub fn seat_standing_line(s: &Value, i: usize) -> String {
    let shrine = num(s.get("shrine"));
    format!(
        "{}. {} - {} influence{}",
        i + 1,
        guild_or_undefined(s.get("guild")),
        locale(num(s.get("influence"))),
        if shrine > 0.0 { format!(" (its Shrine's {})", locale(shrine)) } else { String::new() }
    )
}
/// `seatNoStandingsLine`.
pub fn seat_no_standings_line(seat: &Value) -> String {
    format!("No guild has pledged to {} this week.", ts(seat.get("name")))
}
/// `seatMineLines`: the reader's own guild at this seat. `mine` the standings' `mine`; `name_of(key)` a seat's name.
pub fn seat_mine_lines(seat: &Value, mine: Option<&Value>, name_of: impl Fn(&Value) -> Option<String>) -> Vec<String> {
    let Some(mine) = mine.filter(|m| truthy(Some(m))) else { return vec!["Join a guild to fight for a seat.".into()] };
    let mut out = Vec::new();
    let empty = Vec::new();
    let pledges = mine.get("pledges").and_then(Value::as_array).unwrap_or(&empty);
    let region = seat.get("region");
    let here = pledges.iter().find(|p| dfo_items::js::strict_eq(p.get("region"), region));
    let same_key = |p: &Value| dfo_items::js::strict_eq(p.get("key"), seat.get("key"));
    let other = |p: &Value| p.get("key").and_then(&name_of).unwrap_or_else(|| "another seat".into());
    match here {
        None => out.push("Your guild has not pledged in this region this week.".into()),
        Some(h) if truthy(h.get("held")) && same_key(h) => {
            out.push("Your guild holds this Charter, and is pledged to it.".into())
        }
        Some(h) if truthy(h.get("held")) => {
            out.push(format!("Your guild holds {} in this region, and is pledged to it.", other(h)))
        }
        Some(h) if same_key(h) => out.push(format!("Your guild is pledged to {}.", ts(seat.get("name")))),
        Some(h) => out.push(format!("Your guild is pledged to {} in this region.", other(h))),
    }
    if !truthy(mine.get("seasoned")) {
        out.push("You count for your guild after 7 days in it.".into());
    } else if truthy(mine.get("bound")) && !dfo_items::js::strict_eq(mine.get("bound"), mine.get("guild")) {
        out.push("Your account fights for another guild this week.".into());
    } else if here.is_some_and(same_key) {
        out.push(format!(
            "Your influence here this week: {} of {}.",
            locale(num(mine.get("influence"))),
            locale(ACCOUNT_SEAT_WEEK_CAP)
        ));
    }
    out
}
/// `SEAT_PLEDGE_WORDS`: what the pledge buttons say.
pub fn seat_pledge_words(act: &str, seat: &Value) -> Option<String> {
    let name = ts(seat.get("name"));
    Some(match act {
        "pledge" => format!("Pledge to {name}"),
        "move" => format!("Move the pledge to {name}"),
        "drop" => "Take the pledge down".into(),
        "full" => format!("Your guild has pledged in {} regions this week.", num_str(SEAT_PLEDGE_REGIONS_MAX)),
        _ => return None,
    })
}
/// `seatTributeLine`: Tribute's room in silver.
pub fn seat_tribute_line(room: f64) -> String {
    if room > 0.0 {
        format!(
            "Tribute: up to {} silver more this week, 1 influence per {} silver (the silver is spent).",
            locale(room),
            num_str(TRIBUTE_MARKS_PER_INFLUENCE)
        )
    } else {
        "Tribute: no room left this week. It may be no more than a fifth of your guild's influence here.".into()
    }
}
/// `tributeRoom`: how much Tribute a guild's week at a seat can still take, in influence.
pub fn tribute_room(others: f64, tribute_so_far: f64) -> f64 {
    let amount = |x: f64| if x.is_finite() && x > 0.0 { x } else { 0.0 };
    let cap = (amount(others) * TRIBUTE_SHARE_MAX / (1.0 - TRIBUTE_SHARE_MAX) + 1e-9).floor();
    max(0.0, cap - amount(tribute_so_far))
}

// ─── the Turning's numbers the client shows ───

/// `CLAIM_THRESHOLD`: the influence to claim (palace, crown).
pub fn claim_threshold(tier: &str) -> Option<f64> {
    match tier {
        "palace" => Some(6000.0),
        "crown" => Some(30000.0),
        _ => None,
    }
}
/// `CLAIM_FEE`: a Charter's price in silver (palace, crown).
pub fn claim_fee(tier: &str) -> Option<f64> {
    match tier {
        "palace" => Some(8000.0),
        "crown" => Some(80000.0),
        _ => None,
    }
}
pub const CONTESTED_MARGIN: f64 = 0.1;
pub const STANDING_START: f64 = 50.0;
pub const STANDING_MAX: f64 = 100.0;
pub const STANDING_UNCHALLENGED: f64 = 5.0;
/// `standingModifier`: +0.5% a point above 50, -1% a point below.
pub fn standing_modifier(s: f64) -> f64 {
    if s >= STANDING_START {
        (s - STANDING_START) * 0.005
    } else {
        (s - STANDING_START) * 0.01
    }
}

// ─── the Chronicle ───

pub const SEAT_CHRONICLE_SHOWN: usize = 8;
/// `seatWeekName`: "week 12".
pub fn seat_week_name(n: Option<&Value>) -> String {
    format!("week {}", ts(n))
}
const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
/// `countWords`: a count in words, 0 to 99; past it, its digits.
pub fn count_words(n: f64) -> String {
    if !is_safe_int(n) || n < 0.0 {
        return num_str(n);
    }
    if n < 20.0 {
        return ONES[n as usize].into();
    }
    if n < 100.0 {
        let o = n as usize % 10;
        return format!("{}{}", TENS[n as usize / 10], if o > 0 { format!("-{}", ONES[o]) } else { String::new() });
    }
    locale(n)
}
/// `siegeMinutes`: a siege's length, whole minutes (at least one), or None.
pub fn siege_minutes(start_s: f64, end_s: f64) -> Option<f64> {
    (start_s.is_finite() && end_s.is_finite() && end_s >= start_s)
        .then(|| max(1.0, dfo_items::js::round((end_s - start_s) / 60.0)))
}
fn tier_words(t: Option<&Value>) -> &'static str {
    match t.map(|v| ts(Some(v))).as_deref() {
        Some("1") => "first",
        Some("2") => "second",
        Some("3") => "third",
        _ => "next",
    }
}
fn their_of(work: Option<&Value>) -> &'static str {
    let w = work.and_then(Value::as_str);
    if matches!(w, Some("walls") | Some("watchtowers")) || w.and_then(fort_work).is_none() {
        "their"
    } else {
        "its"
    }
}
fn work_name(work: Option<&Value>) -> &'static str {
    work.and_then(Value::as_str).and_then(fort_work).map_or("works", |w| w.name)
}
/// `src/net/marksLaw.js` marksText: "1,200 silver".
pub fn marks_text(n: f64) -> String {
    format!("{} silver", locale(n))
}
/// `chronicleLine`: a history row as prose (`row` `{ kind, week, data }`), or None for a kind with no words.
/// `zero` the week Season 0 began, or None.
pub fn chronicle_line(row: &Value, seat: &Value, zero: Option<f64>) -> Option<String> {
    let d = row.get("data").filter(|d| !d.is_null()).cloned().unwrap_or(json!({}));
    let dv = |k: &str| d.get(k);
    let gw = |k: &str| guild_or_undefined(dv(k));
    let c = charter_name(Some(seat));
    let week = at(Some(row), "week").map_or(0.0, |w| num(Some(w)));
    let when = chronicle_when(week, zero);
    let name = ts(seat.get("name"));
    let marks = |k: &str| marks_text(num(Some(dv(k).filter(|v| !v.is_null()).unwrap_or(&json!(0)))));
    Some(match row.get("kind").and_then(Value::as_str)? {
        "claim" => format!(
            "{when}, {} took {c} with {} influence.",
            gw("guild"),
            locale(num(Some(dv("total").filter(|v| !v.is_null()).unwrap_or(&json!(0)))))
        ),
        "contested" => format!("{when}, {c} was Contested between {} and {}. A Tourney decides it.", gw("a"), gw("b")),
        "right" => format!("{when}, {} won a Right of Siege against {} at {name}.", gw("guild"), gw("holder")),
        "held" => format!("{when}, {} held {name} unchallenged.", gw("guild")),
        "season-end" => format!(
            "At the end of {}, {} held {name}{}.",
            seat_season_name(num(dv("season"))).unwrap_or_else(|| "the Season".into()),
            gw("guild"),
            if truthy(dv("kept")) { ", as it had the whole Season through" } else { "" }
        ),
        "relinquish" => format!("{when}, {} gave up {c}.", gw("guild")),
        "strike" => {
            if truthy(dv("guild")) {
                let refund = num(dv("refund"));
                format!(
                    "{when}, {name} was struck from the registry, and {}'s Charter with it{}.",
                    gw("guild"),
                    if refund > 0.0 {
                        format!(" - its claim fee of {} refunded", marks_text(refund))
                    } else {
                        String::new()
                    }
                )
            } else {
                format!("{when}, {name} was struck from the registry.")
            }
        }
        "unregistered" => format!("{when}, {c} lapsed - {name} is no longer confirmed in the registry."),
        "neglect" => format!("{when}, {} could not pay the upkeep of {c}. {name} is in Neglect.", gw("guild")),
        "late" => format!("{when}, {} paid the upkeep it owed for {c}.", gw("guild")),
        "lapse" => format!("{when}, {c} lapsed - {} could not pay its upkeep two weeks running.", gw("guild")),
        "edict" => format!(
            "{when}, {} proclaimed {} at {name}.",
            gw("guild"),
            dv("edict").and_then(Value::as_str).and_then(edict_words).unwrap_or_else(|| "an Edict".into())
        ),
        "edict-unpaid" => format!(
            "{when}, {} could not pay for the {} it proclaimed at {name}.",
            gw("guild"),
            dv("edict").and_then(Value::as_str).and_then(edict).map_or("Edict", |e| e.name)
        ),
        "battle-moved" => format!(
            "{when}, the battle for {name} was moved to {}, so that no guild fights twice at once.",
            battle_when_text(num(Some(dv("at").filter(|v| !v.is_null()).unwrap_or(&json!(0)))) * 1000.0)
        ),
        "battle-void" => format!("{when}, no hour of the week could hold the battle for {name}; it is void."),
        "siege-taken" => match safe_int(dv("minutes")).filter(|m| *m > 0.0) {
            Some(m) => format!(
                "{when}, {} stormed the gates of {name} and took its Charter from {} after {} {}.",
                gw("guild"),
                gw("from"),
                count_words(m),
                if m == 1.0 { "minute" } else { "minutes" }
            ),
            None => format!("{when}, {} took {c} by siege from {}.", gw("guild"), gw("from")),
        },
        "siege-held" => {
            let throne = dv("throne").and_then(Value::as_f64);
            format!(
                "{when}, {} held {name} against the siege of {}{}.{}",
                gw("guild"),
                gw("against"),
                if throne == Some(1.0) { ", though its Throne was reached" } else { "" },
                if throne == Some(0.0) { " The Throne was never reached." } else { "" }
            )
        }
        "siege-forfeit" => {
            format!("{when}, {} never came to the siege of {name}; {} holds it by forfeit.", gw("against"), gw("guild"))
        }
        "siege-absent" => format!("{when}, neither side came to the siege of {name}; {} keeps it.", gw("guild")),
        "tourney-won" => format!("{when}, {} won the Tourney for {c}.", gw("guild")),
        "tourney-unheld" => {
            format!("{when}, the Tourney for {name} was fought, but neither guild could pay for {c}.")
        }
        "revolt" => {
            format!("{when}, {name}'s Standing under {} fell to nothing, and the town rose in revolt.", gw("guild"))
        }
        "revolt-down" => format!(
            "{when}, {name} rose against {}. The rebel captain fell at the palace door, and the Charter held.",
            gw("guild")
        ),
        "revolt-stood" => format!(
            "{when}, {name} rose against {}, and the rebel captain held the palace door. {c} lapsed.",
            gw("guild")
        ),
        "siege-void" => {
            if is(dv("battle"), "tourney") {
                format!("{when}, no result of the Tourney for {name} came; it is void, and {c} stays unheld.")
            } else if truthy(dv("carried")) {
                format!(
                    "{when}, no result of the siege of {name} came; it is void, {} keeps it for now, and {}'s Right of Siege carries to the next week.",
                    gw("holder"),
                    gw("guild")
                )
            } else {
                format!("{when}, no result of the siege of {name} came; it is void, and {} keeps it.", gw("holder"))
            }
        }
        "siege-voided" => {
            let what = if is(dv("battle"), "tourney") {
                format!("the Tourney for {name}")
            } else if is(dv("battle"), "revolt") {
                format!("the revolt at {name}")
            } else {
                format!("the siege of {name}")
            };
            format!(
                "{when}, {what} was voided by the Moderators{}.",
                if truthy(dv("restored")) { format!(", and {c} went back to {}", gw("holder")) } else { String::new() }
            )
        }
        "conscription" => format!(
            "{when}, the crown's Conscription brought {} {} of its kingdom's Tithe.",
            gw("guild"),
            marks("marks")
        ),
        "conscripted" => {
            format!("{when}, {} paid {} of its Tithe to {}'s Conscription.", gw("guild"), marks("marks"), gw("crown"))
        }
        "royal-champion" => format!(
            "{when}, {} won the Royal Tourney at {name} with {} - Champion of {}.",
            if truthy(dv("name")) { ts(dv("name")) } else { "a contender".into() },
            crate::js::plural(num(Some(dv("wins").filter(|v| !v.is_null()).unwrap_or(&json!(0)))), "bout", "bouts"),
            dv("kingdom").and_then(Value::as_str).and_then(kingdom_name).map_or_else(|| name.clone(), str::to_string)
        ),
        "royal-none" => format!("{when}, no bout of the Royal Tourney at {name} was won; its prize went home."),
        "fealty-sworn" => format!("{when}, {} swore fealty to {}.", gw("vassal"), gw("liege")),
        "fealty-broken" => {
            format!("{when}, {} broke the fealty between {} and {}.", gw("breaker"), gw("vassal"), gw("liege"))
        }
        "fealty-tribute" => format!("{when}, {} paid {} in fealty to {}.", gw("vassal"), marks("marks"), gw("liege")),
        "fealty-lapsed" => format!("{when}, the fealty between {} and {} lapsed.", gw("vassal"), gw("liege")),
        "fort-begun" => format!(
            "{when}, {} began raising {name}'s {} to {} {} tier.",
            gw("guild"),
            work_name(dv("work")),
            their_of(dv("work")),
            tier_words(dv("tier"))
        ),
        "walls-kept" => format!("{when}, a Fortifier's work kept {name}'s Walls standing as the seat was taken."),
        "fort-raised" => format!(
            "{when}, {name}'s {} stood at {} {} tier.",
            work_name(dv("work")),
            their_of(dv("work")),
            tier_words(dv("tier"))
        ),
        _ => return None,
    })
}
const WEEK_ORDINALS: [&str; 8] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
/// `chronicleWhen`: "In the third week of the Season of Hearthfire", else "In week 12".
pub fn chronicle_when(week: f64, zero: Option<f64>) -> String {
    if let Some(s) = season_of(week, zero) {
        let i = week - s.start;
        if i >= 0.0 && (i as usize) < WEEK_ORDINALS.len() {
            return format!(
                "In the {} week of {}",
                WEEK_ORDINALS[i as usize],
                seat_season_name(s.n).unwrap_or_default()
            );
        }
    }
    format!("In week {}", num_str(week))
}
pub const HALL_OF_RECORDS_ROWS: usize = 400;
/// `hallOfRecordsTitle`.
pub fn hall_of_records_title(seat: Option<&Value>) -> String {
    format!("The Hall of Records of {}", at(seat, "name").map_or_else(|| "the seat".into(), |n| ts(Some(n))))
}
pub const HALL_OF_RECORDS_EMPTY: &str =
    "No guild has held this seat yet. Its claims, sieges and holders are written here.";
/// `hallOfRecordsChapters`: a seat's Chronicle, one chapter a Season - `(heading, lines)`.
pub fn hall_of_records_chapters(rows: &[Value], seat: &Value, zero: Option<f64>) -> Vec<(Option<String>, Vec<String>)> {
    let mut out: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for r in rows {
        let Some(line) = chronicle_line(r, seat, zero) else { continue };
        let heading = season_of(num(r.get("week")), zero).and_then(|s| seat_season_name(s.n));
        match out.last_mut() {
            Some((h, lines)) if *h == heading => lines.push(line),
            _ => out.push((heading, vec![line])),
        }
    }
    out
}
/// `standingTrend`: the holder's Standing now less the `was` the read names, or None.
pub fn standing_trend(holder: Option<&Value>) -> Option<f64> {
    let now = num(at(holder, "standing"));
    let was = at(holder, "was").and_then(Value::as_f64).filter(|w| w.is_finite())?;
    now.is_finite().then_some(now - was)
}
/// `standingTrendWords`: ", up 7 since the last Turning"; '' for none.
pub fn standing_trend_words(trend: Option<f64>) -> String {
    let Some(t) = trend else { return String::new() };
    let w = if t > 0.0 {
        format!("up {}", num_str(t))
    } else if t < 0.0 {
        format!("down {}", num_str(0.0 - t))
    } else {
        "steady".into()
    };
    format!(", {w} since the last Turning")
}
/// `seatHolderLine`: "Held by the Silver Hand <SH> since week 3. Standing 55."
pub fn seat_holder_line(holder: Option<&Value>) -> String {
    match holder.filter(|h| truthy(Some(h))) {
        Some(h) => format!(
            "Held by {} since {}. Standing {}{}.",
            guild_or_undefined(h.get("guild")),
            seat_week_name(h.get("since")),
            ts(h.get("standing")),
            standing_trend_words(standing_trend(Some(h)))
        ),
        None => "No guild holds this Charter.".into(),
    }
}
/// `seatBattleLine`: this week's battle in words, or None.
pub fn seat_battle_line(battle: Option<&Value>) -> Option<String> {
    let b = battle.filter(|b| truthy(Some(b)))?;
    let (g, a) = (b.get("guild"), b.get("against"));
    Some(match b.get("kind").and_then(Value::as_str) {
        Some("revolt") => format!(
            "The town rises against {} this week. A Rebel Captain holds the palace door.",
            guild_or_undefined(a)
        ),
        Some("tourney") => format!(
            "{} and {} meet in a Tourney for the Charter this week.",
            upper_first(&guild_or_undefined(g)),
            guild_or_undefined(a)
        ),
        _ => format!(
            "{} has won a Right of Siege against {} this week.",
            upper_first(&guild_or_undefined(g)),
            guild_or_undefined(a)
        ),
    })
}
/// `seatTipOf`: a seat's card for a map's hover - its title (the town) and lines.
pub fn seat_tip_of(seat: Option<&Value>, now_ms: f64) -> Option<(String, Vec<String>)> {
    let seat = seat?;
    if !truthy(seat.get("name")) {
        return None;
    }
    let holder = at(Some(seat), "holder");
    let mut lines = vec![seat_info_line(seat, at(holder, "guild"))];
    if truthy(at(holder, "guild")) {
        lines.push(seat_holder_line(holder));
    }
    if let Some(rule) = seat_rule_line(seat, holder) {
        lines.push(rule);
    }
    if let Some(b) = seat_battle_line(at(Some(seat), "battle")) {
        lines.push(b);
    }
    let siege = siege_called_clause(seat.get("battle"), now_ms).trim().to_string();
    if !siege.is_empty() {
        lines.push(siege);
    }
    Some((ts(seat.get("name")), lines))
}
/// `SEAT_RELINQUISH_WORDS`.
pub const SEAT_RELINQUISH_ARM: &str = "Give up the Charter";
pub const SEAT_RELINQUISH_SURE: &str = "Press again to give up the Charter";
/// `seatClaimLine`: the threshold an unheld seat's claimant must pass, or the holder's defence.
pub fn seat_claim_line(seat: &Value, defence: Option<f64>) -> String {
    let tier = seat.get("tier").and_then(Value::as_str).unwrap_or("");
    let th = claim_threshold(tier).map_or_else(|| "undefined".into(), locale);
    match defence {
        None => format!(
            "To claim it at the Turning: {th} influence, and {} silver from the guild's treasury.",
            claim_fee(tier).map_or_else(|| "undefined".into(), locale)
        ),
        Some(d) => format!(
            "To win a Right of Siege: more than the holder's defense of {}, and at least {th} influence.",
            locale(d)
        ),
    }
}

// ─── titles and glyphs ───

/// `SEAT_CROWN_GLYPHS`.
pub const SEAT_CROWN_GLYPHS: [(&str, &str); 10] = [
    ("daggerfall", "crownDF"),
    ("wayrest", "crownWR"),
    ("sentinel", "crownSN"),
    ("skyrim", "crownSK"),
    ("morrowind", "crownMW"),
    ("summerset", "crownSU"),
    ("valenwood", "crownVW"),
    ("elsweyr", "crownEW"),
    ("blackmarsh", "crownBM"),
    ("cyrodiil", "crownCY"),
];
/// `seatGlyphsOf`: the glyphs a guild's Charters give every member (`holds` `[{ tier, region }]`), in order.
pub fn seat_glyphs_of(holds: &[Value]) -> Vec<&'static str> {
    let mut have: Vec<&str> = Vec::new();
    for h in holds {
        if is(h.get("tier"), "crown") {
            if let Some(g) = crown_of(h.get("region")).and_then(|k| SEAT_CROWN_GLYPHS.iter().find(|(id, _)| *id == k)) {
                have.push(g.1);
            }
        } else {
            have.push("tower");
        }
    }
    std::iter::once("tower").chain(SEAT_CROWN_GLYPHS.iter().map(|(_, g)| *g)).filter(|g| have.contains(g)).collect()
}
/// A seat as a title's place reads it: its name and region.
pub type TitlePlace = (String, f64);
/// `seatTitleText`: a seat title in words off its claim `ts` (`[seat key, Season]`); `place(key)` the client's seat.
pub fn seat_title_text(title: &str, ts_claim: &Value, place: impl Fn(&Value) -> Option<TitlePlace>) -> Option<String> {
    let a = ts_claim.as_array()?;
    let seat = a.first().and_then(&place);
    let kingdom = seat.as_ref().and_then(|(_, r)| {
        let ri = if r.fract() == 0.0 { *r as i64 } else { i64::MIN };
        crown_of_region(ri).or_else(|| kingdom_of(ri)).and_then(kingdom_name)
    });
    let season = a.get(1);
    let tail = safe_int(season).filter(|n| *n >= 1.0).map_or_else(String::new, |n| format!(", Season {}", num_str(n)));
    match title {
        "warden" => seat.map(|(n, _)| format!("Warden of {n}")),
        "protector" => kingdom.map(|k| format!("Protector of {k}")),
        "crowned" => Some(format!("Crowned in Season {}", ts(season))),
        "keeper" => seat.map(|(n, _)| format!("Keeper of {n}{tail}")),
        "champion" => kingdom.map(|k| format!("Champion of {k}{tail}")),
        _ => None,
    }
}

// ─── holding a seat ───

/// `TITHE_CAP`: palace 10%, crown 15%.
pub fn tithe_cap(tier: &str) -> Option<f64> {
    match tier {
        "palace" => Some(10.0),
        "crown" => Some(15.0),
        _ => None,
    }
}
/// `titheOk`.
pub fn tithe_ok(tier: &str, pct: f64) -> bool {
    is_safe_int(pct) && pct >= 0.0 && pct <= tithe_cap(tier).unwrap_or(-1.0)
}
/// `titheOf`: a Tithe's share of an amount, rounded down.
pub fn tithe_of(amount: f64, pct: f64) -> f64 {
    (max(0.0, amount) * max(0.0, pct) / 100.0).floor()
}
/// `bailiwickOf`: the seat a board in `region` belongs to - the region's nearest by map pixel (ties to the lower key);
/// a holding (`charter`) is its Charter's bailiwick. `pixel` None: the region's lowest key.
pub fn bailiwick_of(seats: &[Value], region: f64, pixel: Option<[f64; 2]>) -> Option<&Value> {
    let mut best: Option<&Value> = None;
    let mut best_d = f64::INFINITY;
    for s in seats {
        if num(s.get("region")) != region || s.get("charter").is_some_and(|c| !c.is_null()) {
            continue;
        }
        let d = match pixel {
            Some(p) => {
                let sp = |i: usize| num(s.get("pixel").and_then(|a| a.get(i)));
                (sp(0) - p[0]).powi(2) + (sp(1) - p[1]).powi(2)
            }
            None => 0.0,
        };
        if d < best_d || (d == best_d && best.is_some_and(|b| num(s.get("key")) < num(b.get("key")))) {
            best = Some(s);
            best_d = d;
        }
    }
    best
}
pub const MEMBER_DISCOUNT_PALACE: f64 = 0.1;
pub const MEMBER_DISCOUNT_CROWN: f64 = 0.15;
pub const STANDING_LOVED: f64 = 80.0;
pub const LOVED_DISCOUNT: f64 = 0.05;
pub const MARKET_DAY_DISCOUNT: f64 = 0.1;
/// `seatShopFactor`: what a seat town's shops ask this player, as a factor of their price.
pub fn seat_shop_factor(seat: Option<&Value>, guild_id: Option<&str>) -> f64 {
    let Some(h) = at(seat, "holder").filter(|h| truthy(Some(h))) else { return 1.0 };
    let member = guild_id.is_some() && at(at(Some(h), "guild"), "id").and_then(Value::as_str) == guild_id;
    let tier_off = match at(seat, "tier").and_then(Value::as_str) {
        Some("palace") => MEMBER_DISCOUNT_PALACE,
        Some("crown") => MEMBER_DISCOUNT_CROWN,
        _ => 0.0,
    };
    let loved = dfo_items::js::ge(h.get("standing"), Some(&json!(STANDING_LOVED)));
    let off = (if member { tier_off + if loved { LOVED_DISCOUNT } else { 0.0 } } else { 0.0 })
        + if is(h.get("edict"), "market-day") { MARKET_DAY_DISCOUNT } else { 0.0 };
    max(0.0, 1.0 - off)
}
/// `STANDING_UNREST`, `UNREST_BONUS`.
pub const STANDING_UNREST: f64 = 20.0;
pub const UNREST_BONUS: f64 = 0.25;
/// `seatInUnrest`: below 20.
pub fn seat_in_unrest(standing: Option<&Value>) -> bool {
    standing.is_some_and(|s| !s.is_null()) && dfo_items::js::lt(standing, Some(&json!(STANDING_UNREST)))
}

/// One Edict (`EDICTS[e]`): its name, its Standing row, its cost (palace, crown), whether it may repeat, a crown's alone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edict {
    pub id: &'static str,
    pub name: &'static str,
    pub standing: f64,
    pub cost_palace: Option<f64>,
    pub cost_crown: Option<f64>,
    pub repeat: bool,
    pub crown: bool,
}
const fn ed(id: &'static str, name: &'static str, standing: f64, p: Option<f64>, c: Option<f64>, crown: bool) -> Edict {
    Edict { id, name, standing, cost_palace: p, cost_crown: c, repeat: false, crown }
}
/// `EDICTS`.
pub const EDICTS: [Edict; 8] = [
    Edict { repeat: true, ..ed("market-day", "Market Day", 0.0, None, None, false) },
    ed("open-gates", "Open Gates", 3.0, None, None, false),
    ed("curfew", "Curfew", -2.0, None, None, false),
    ed("festival", "Festival", 10.0, Some(2500.0), Some(10000.0), false),
    ed("levy", "Levy", -2.0, None, None, false),
    ed("bounty", "Bounty", 0.0, None, None, false),
    ed("conscription", "Conscription", 0.0, None, None, true),
    ed("royal-tourney", "Royal Tourney", 0.0, None, Some(5000.0), true),
];
/// `EDICTS[e]`.
pub fn edict(e: &str) -> Option<&'static Edict> {
    EDICTS.iter().find(|x| x.id == e)
}
/// `edictOk`.
pub fn edict_ok(e: &str) -> bool {
    edict(e).is_some()
}
/// `edictWords`: "a Festival", "Market Day".
pub fn edict_words(e: &str) -> Option<String> {
    let x = edict(e)?;
    Some(if e == "market-day" || e == "open-gates" { x.name.to_string() } else { format!("a {}", x.name) })
}
/// `edictForTier`: a crown's Edicts at a crown seat alone.
pub fn edict_for_tier(e: &str, tier: &str) -> bool {
    edict(e).is_some_and(|x| !x.crown || tier == "crown")
}
/// `edictMayFollow`: none two weeks running but Market Day.
pub fn edict_may_follow(e: &str, last: Option<&str>) -> bool {
    edict(e).is_some_and(|x| Some(e) != last || x.repeat)
}
/// `src/net/tideLaw.js` TIDE_EFFECTS: a Plague's Festival double, a Royal Wedding's half.
pub const PLAGUE_FESTIVAL: f64 = 2.0;
pub const WEDDING_FESTIVAL: f64 = 0.5;
/// `edictCost`: what an Edict costs at a seat of `tier` in the coming week's `tide`.
pub fn edict_cost(e: &str, tier: &str, tide: &str) -> f64 {
    let base = edict(e).and_then(|x| match tier {
        "palace" => x.cost_palace,
        "crown" => x.cost_crown,
        _ => None,
    });
    let f = if e == "festival" {
        match tide {
            "plague" => PLAGUE_FESTIVAL,
            "wedding" => WEDDING_FESTIVAL,
            _ => 1.0,
        }
    } else {
        1.0
    };
    (base.unwrap_or(0.0) * f).floor()
}
pub const LEVY_SHARE: f64 = 0.1;
pub const BOUNTY_MARKS: f64 = 20.0;
pub const BOUNTY_CAMPS_DAY: f64 = 5.0;
/// `FESTIVE`: +5 to every attribute for a game day.
pub const FESTIVE_ATTRIBUTES: f64 = 5.0;
pub const FESTIVE_GAME_DAYS: f64 = 1.0;
/// `festivalRules`: a Festival rules at a seat this week.
pub fn festival_rules(seat: Option<&Value>) -> bool {
    is(at(at(seat, "holder"), "edict"), "festival")
}
pub const SEAT_EDICTS_HOUR: f64 = 5.0;
/// `SEAT_LEVER_RANKS`: the Guildmaster and the Officers.
pub const SEAT_LEVER_RANKS: [f64; 2] = [0.0, 1.0];
pub const SEAT_HALL_DECOR_CAP: f64 = 100.0;
pub const SEAT_HALL_CLEAR_M: f64 = 2.0;
/// `seatHallOf`: the palace seat is the hall of guild `guild_id`.
pub fn seat_hall_of(seat: Option<&Value>, guild_id: Option<&str>) -> bool {
    seat.is_some_and(|s| truthy(Some(s)))
        && guild_id.is_some_and(|g| !g.is_empty())
        && at(at(at(seat, "holder"), "guild"), "id").and_then(Value::as_str) == guild_id
}
/// `SEAT_HALL_TEXT`.
pub const SEAT_HALL_WHERE: &str = "The Charter Room";
pub const SEAT_HALL_CLEAR: &str =
    "Too close to someone of the court. Keep two meters from every person and every quest mark.";
pub const SEAT_HALL_ROOM: &str = "The Charter Room is the palace's largest room. Set the piece down there.";
/// `CURFEW`: the guards' levels at night and a crime's factor.
pub const CURFEW_GUARD_LEVELS: f64 = 5.0;
pub const CURFEW_CRIME_FACTOR: f64 = 2.0;
/// `EDICT_WORDS[e]`: what an Edict does, in the Seat tab's words.
pub fn edict_does(e: &str) -> Option<&'static str> {
    Some(match e {
        "market-day" => "The town's shops ask a tenth less of everyone.",
        "open-gates" => "Every home in the town stands open to all. Standing +3.",
        "curfew" => "The guards are stronger at night and every crime costs twice the reputation. Standing -2.",
        "festival" => "Music and banners; everyone in the town is Festive, +5 to every attribute for a day. Standing +10.",
        "levy" => "A tenth of what is gathered near the town goes to its stockpile. Standing -2.",
        "bounty" => "Camps near the town yield double, and the treasury pays 20 silver a camp cleared, from what is set aside.",
        "conscription" => "The kingdom's palace seats held by other guilds pay the crown 2% of their week's Tithe, a March's 1%. Standing -5 at every seat that pays.",
        "royal-tourney" => "A duel ladder all week at the castle's square, every blow refereed; the week's champion takes the prize and the title Champion of the kingdom for good.",
        _ => return None,
    })
}
/// `edictLine`: an Edict's line in the Seat tab, with its cost; a Bounty past the Bay pays for its dens.
pub fn edict_line(e: &str, tier: &str, tide: &str, seat: Option<&Value>) -> Option<String> {
    let x = edict(e)?;
    let cost = edict_cost(e, tier, tide);
    let words = if e == "bounty" && num(at(seat, "region")) >= BAY_REGION_COUNT as f64 {
        format!(
            "Outlaws' hideouts and lairs near the town: the treasury pays {} silver a den cleared, from what is set aside.",
            num_str(BOUNTY_MARKS)
        )
    } else {
        edict_does(e).unwrap_or_default().to_string()
    };
    Some(format!(
        "{}: {words}{}",
        x.name,
        if cost != 0.0 { format!(" Costs {} silver.", locale(cost)) } else { String::new() }
    ))
}
/// `seatTitheCap`: a held seat's Tithe cap, its Market Hall's point a tier.
pub fn seat_tithe_cap(seat: Option<&Value>) -> f64 {
    let base = at(seat, "tier").and_then(Value::as_str).and_then(tithe_cap).unwrap_or(0.0);
    market_hall_tithe_cap(base, num(Some(at(at(seat, "forts"), "market").unwrap_or(&json!(0)))))
}
/// `boardTithePct`: the Tithe a sale posted at a board pays - its bailiwick's holder's rate, never over its cap.
pub fn board_tithe_pct(seats: &[Value], region: f64, pixel: Option<[f64; 2]>) -> f64 {
    let seat = bailiwick_of(seats, region, pixel);
    let pct = num(Some(at(at(seat, "holder"), "tithe").unwrap_or(&json!(0))));
    if truthy(at(seat, "holder")) && pct > 0.0 {
        min(pct.trunc(), seat_tithe_cap(seat))
    } else {
        0.0
    }
}
/// `seatHoldingLines`: the holder's own lines on the Seat tab (`h` the standings' `holding`).
pub fn seat_holding_lines(seat: &Value, h: Option<&Value>) -> Vec<String> {
    let Some(h) = h.filter(|h| truthy(Some(h))) else { return Vec::new() };
    let next = h.get("next");
    let mut out = vec![if truthy(next) {
        format!(
            "Proclaimed for next week: {}.",
            next.and_then(Value::as_str).and_then(edict).map_or_else(|| ts(next), |e| e.name.to_string())
        )
    } else {
        "No Edict is proclaimed for next week.".into()
    }];
    if seat_in_unrest(h.get("standing")) {
        out.push(format!("Unrest: challengers earn a quarter more influence at {}.", ts(seat.get("name"))));
    }
    out.push(format!(
        "Upkeep at the Turning: {} silver from the treasury (the Tithe at most {}%).",
        locale(num(Some(at(Some(h), "upkeep").unwrap_or(&json!(0))))),
        num_str(seat_tithe_cap(Some(seat)))
    ));
    if dfo_items::js::gt(h.get("owed"), Some(&json!(0))) {
        out.push(format!(
            "Neglect: {} silver of upkeep is owed with it, or the Charter lapses.",
            locale(num(h.get("owed")))
        ));
    }
    out
}
fn edict_words_cap(e: &str) -> Option<String> {
    edict_words(e).map(|w| upper_first(&w))
}
/// `seatRuleLine`: "Tithe 6%. Market Day is proclaimed." - with Unrest; None for an unheld seat.
pub fn seat_rule_line(seat: &Value, holder: Option<&Value>) -> Option<String> {
    let h = holder.filter(|h| truthy(Some(h)))?;
    let e = h.get("edict").filter(|e| truthy(Some(e))).and_then(Value::as_str).and_then(edict_words_cap);
    let e = e.map_or_else(|| "No Edict rules this week.".to_string(), |w| format!("{w} is proclaimed."));
    Some(format!(
        "Tithe {}%. {e}{}",
        at(Some(h), "tithe").map_or_else(|| "0".into(), |t| ts(Some(t))),
        if seat_in_unrest(h.get("standing")) {
            format!(" {} is in Unrest.", ts(seat.get("name")))
        } else {
            String::new()
        }
    ))
}
/// `seatArrivalNews`: the arrival's news - Unrest, the Edict that rules - or None.
pub fn seat_arrival_news(seat: Option<&Value>) -> Option<String> {
    let h = at(seat, "holder").filter(|h| truthy(Some(h)))?;
    let mut parts = Vec::new();
    if seat_in_unrest(h.get("standing")) {
        parts.push("The town is in Unrest.".to_string());
    }
    if let Some(w) = h.get("edict").filter(|e| truthy(Some(e))).and_then(Value::as_str).and_then(edict_words_cap) {
        parts.push(format!("{w} is proclaimed."));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

// ─── the Bounty's sites ───

fn site_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(\d{1,3}),(\d{1,3}):(?:\d{1,10}(?:\.\d{1,3})?|hold)$").expect("site pattern"))
}
fn den_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(-?\d{1,4}),(-?\d{1,4}):(hideout|lair)$").expect("den pattern"))
}
/// `bountySitePixel`: a World of Daggerfall camp's id - its map pixel on the Bay - or None.
pub fn bounty_site_pixel(site: &str) -> Option<[f64; 2]> {
    let m = site_re().captures(site)?;
    let x: f64 = m[1].parse().ok()?;
    let y: f64 = m[2].parse().ok()?;
    (x < 1000.0 && y < 500.0).then_some([x, y])
}
/// `BOUNTY_DEN_KINDS`.
pub const BOUNTY_DEN_KINDS: [&str; 2] = ["hideout", "lair"];
/// `bountyDenId`: a den's id past the Bay (`"px,py:kind"`), or None.
pub fn bounty_den_id(kind: &str, px: f64, py: f64) -> Option<String> {
    (BOUNTY_DEN_KINDS.contains(&kind) && is_safe_int(px) && is_safe_int(py))
        .then(|| format!("{},{}:{kind}", num_str(px), num_str(py)))
}
/// `bountyDenPixel`: the map pixel a den's id names - past the Bay, canonical - or None.
pub fn bounty_den_pixel(site: &str) -> Option<[f64; 2]> {
    let m = den_re().captures(site)?;
    let x: f64 = m[1].parse().ok()?;
    let y: f64 = m[2].parse().ok()?;
    if bounty_den_id(&m[3], x, y).as_deref() != Some(site) || x.abs() >= SEAT_PIXEL_SPAN || y.abs() >= SEAT_PIXEL_SPAN {
        return None;
    }
    // BAY-OWN: a den's id names a pixel past the Bay; MAPS.BSA's own 1000 x 500 grid is the Bay's camps'
    if x >= 0.0 && y >= 0.0 && x < 1000.0 && y < 500.0 {
        None
    } else {
        Some([x, y])
    }
}
/// `bountyClaimPixel`: a camp's on the Bay, a den's past it.
pub fn bounty_claim_pixel(site: &str) -> Option<[f64; 2]> {
    bounty_site_pixel(site).or_else(|| bounty_den_pixel(site))
}

// ─── the battles' week ───

/// `SIEGE_WINDOW_DAYS`, `SIEGE_WINDOW_HOURS`, `SIEGE_WINDOW_DEFAULT`.
pub const SIEGE_WINDOW_DAYS: [&str; 4] = ["Wednesday", "Thursday", "Friday", "Saturday"];
pub const SIEGE_WINDOW_HOURS: [f64; 11] = [16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 0.0, 1.0, 2.0];
pub const SIEGE_WINDOW_DEFAULT: (f64, f64) = (0.0, 20.0);
/// `siegeWindowOk`.
pub fn siege_window_ok(day: f64, hour: f64) -> bool {
    is_safe_int(day)
        && day >= 0.0
        && day < SIEGE_WINDOW_DAYS.len() as f64
        && is_safe_int(hour)
        && SIEGE_WINDOW_HOURS.contains(&hour)
}
const WEDNESDAY_MS: f64 = 54.0 * H;
/// `siegeStartMs`: when a window opens in seat week `week` (a start before 16:00 is the night after).
pub fn siege_start_ms(week: f64, day: f64, hour: f64) -> f64 {
    seat_week_start_ms(week) + WEDNESDAY_MS + day * 24.0 * H + hour * H + if hour < 16.0 { 24.0 * H } else { 0.0 }
}
/// `CROWN_SIEGE_SLOT`: each crown's fixed slot, `(day, hour)`.
pub const CROWN_SIEGE_SLOT: [(&str, (f64, f64)); 10] = [
    ("daggerfall", (3.0, 20.0)),
    ("wayrest", (3.0, 21.0)),
    ("sentinel", (3.0, 22.0)),
    ("skyrim", (2.0, 17.0)),
    ("morrowind", (2.0, 18.0)),
    ("summerset", (2.0, 19.0)),
    ("valenwood", (2.0, 20.0)),
    ("elsweyr", (2.0, 21.0)),
    ("blackmarsh", (2.0, 22.0)),
    ("cyrodiil", (2.0, 23.0)),
];
/// `BATTLE_LENGTH_MS` by kind or tier.
pub fn battle_length_ms(kind: &str, tier: &str) -> f64 {
    match (kind, tier) {
        ("tourney", _) => 20.0 * 60_000.0,
        ("revolt", _) => 2.0 * 3600.0 * 1000.0,
        (_, "crown") => 45.0 * 60_000.0,
        _ => 30.0 * 60_000.0,
    }
}
pub const BATTLE_BLOCK_MS: f64 = 2.0 * H;
/// `battleSpanMs`: a crown siege's hour, else the two-hour window.
pub fn battle_span_ms(kind: &str, tier: &str) -> f64 {
    if kind == "siege" && tier == "crown" {
        H
    } else {
        BATTLE_BLOCK_MS
    }
}
/// `SIEGE_SIDE_MAX`, `SELLSWORDS_MAX` (palace, crown).
pub fn siege_side_max(tier: &str) -> Option<f64> {
    match tier {
        "palace" => Some(10.0),
        "crown" => Some(20.0),
        _ => None,
    }
}
pub fn sellswords_max(tier: &str) -> Option<f64> {
    match tier {
        "palace" => Some(2.0),
        "crown" => Some(4.0),
        _ => None,
    }
}
pub const SIGN_CLOSES_MS: f64 = 10.0 * 60_000.0;
/// `signOpen`: rosters close 10 minutes before the start.
pub fn sign_open(starts_at_ms: f64, now_ms: f64) -> bool {
    now_ms < starts_at_ms - SIGN_CLOSES_MS
}
pub const SELLSWORD_COOL_WEEKS: f64 = 4.0;
pub const SELLSWORD_FEE_MAX: f64 = 5000.0;
/// `sellswordFeeOk`.
pub fn sellsword_fee_ok(n: f64) -> bool {
    is_safe_int(n) && (0.0..=SELLSWORD_FEE_MAX).contains(&n)
}
/// `sideOf`: 'attack', 'defend' or None.
pub fn side_of(battle: Option<&Value>, guild: &Value) -> Option<&'static str> {
    if dfo_items::js::strict_eq(at(battle, "attacker"), Some(guild)) {
        Some("attack")
    } else if dfo_items::js::strict_eq(at(battle, "defender"), Some(guild)) {
        Some("defend")
    } else {
        None
    }
}
fn two(n: f64) -> String {
    format!("{:0>2}", num_str(n))
}
/// `battleWhenText`: "Wednesday at 20:00 UTC".
pub fn battle_when_text(ms: f64) -> String {
    if !ms.is_finite() || ms.abs() > 8.64e15 {
        return "undefined at NaN:NaN UTC".into();
    }
    let ms = ms.trunc();
    let day = (ms / 86_400_000.0).floor();
    let in_day = ms - day * 86_400_000.0;
    let wd = ((day + 4.0).rem_euclid(7.0)) as usize;
    let names = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    format!(
        "{} at {}:{} UTC",
        names[wd],
        two((in_day / 3_600_000.0).floor()),
        two(((in_day % 3_600_000.0) / 60_000.0).floor())
    )
}
/// `siegeWindowText`: "Wednesday 20:00 UTC", a start after midnight said as the night after.
pub fn siege_window_text(day: f64, hour: f64) -> Option<String> {
    siege_window_ok(day, hour).then(|| {
        format!(
            "{} {}:00 UTC{}",
            SIEGE_WINDOW_DAYS[day as usize],
            two(hour),
            if hour < 16.0 { " (the night after)" } else { "" }
        )
    })
}
/// `battleAnnouncement`: the Seat tab's battle line (`b` the board's `{ kind, startsAt (ms), moved, attackerGuild,
/// defenderGuild }`).
pub fn battle_announcement(b: Option<&Value>, seat_name: &str) -> Option<String> {
    let b = b.filter(|b| truthy(Some(b)))?;
    let when = battle_when_text(num(b.get("startsAt")));
    let moved = if truthy(b.get("moved")) { " (moved, so that no guild fights twice at once)" } else { "" };
    let (a, d) = (b.get("attackerGuild"), b.get("defenderGuild"));
    Some(match b.get("kind").and_then(Value::as_str) {
        Some("tourney") => format!(
            "{} and {} meet in a Tourney for {seat_name}. Battle is joined {when}{moved}.",
            upper_first(&guild_or_undefined(a)),
            guild_or_undefined(d)
        ),
        Some("revolt") => format!(
            "{seat_name} rises against {}: a Rebel Captain and {} rebels hold its palace door. The revolt begins {when}{moved}: fell the Captain within two hours, or the Charter lapses.",
            guild_or_undefined(d),
            count_words(REVOLT_REBELS)
        ),
        _ => format!(
            "{} has won the Right of Siege at {seat_name}. {} holds its Charter. Battle is joined {when}{moved}.",
            upper_first(&guild_or_undefined(a)),
            upper_first(&guild_or_undefined(d))
        ),
    })
}
/// `sideLine`: "Attackers: 7 of 10 signed (1 Sellsword)."
pub fn side_line(label: &str, n: f64, max_n: f64, swords: f64) -> String {
    let s = if swords != 0.0 && !swords.is_nan() {
        format!(" ({} Sellsword{})", num_str(swords), if swords == 1.0 { "" } else { "s" })
    } else {
        String::new()
    };
    format!("{label}: {} of {} signed{s}.", num_str(n), num_str(max_n))
}
/// `SIGN_WHY`: why the board will not sign a character.
pub fn sign_why(code: &str) -> Option<&'static str> {
    Some(match code {
        "battle-none" => "No battle is named here this week.",
        "battle-not-side" => "Your guild fights on neither side of this battle.",
        "sign-closed" => "The rosters closed ten minutes before the battle.",
        "sign-new-member" => "Only members of seven days at the Turning may sign.",
        "sign-unbound" => "Only members whose account counted for the guild in the week that won the Right may sign.",
        "sign-bound-elsewhere" => "Your account fights for another guild this week.",
        "side-full" => "This side is full.",
        "sellswords-full" => "This side has hired all the Sellswords it may.",
        "sellsword-member" => "A Sellsword may belong to neither guild.",
        "sellsword-cooling" => "This Sellsword fought for the other side in the last four weeks.",
        "sign-twice" => "You are signed already.",
        "window-reckoning" => "The window is locked from the Reckoning until the Turning, Sunday 18:00 UTC.",
        _ => return None,
    })
}
/// `passWindowEnds`: the room's window on a pass (s), `starts_at` the battle's start (s).
pub fn pass_window_ends(starts_at: f64, kind: &str, tier: &str) -> f64 {
    starts_at + battle_span_ms(kind, tier) / 1000.0
}
/// `passOpens`: the pass's door opens as the rosters close (s).
pub fn pass_opens(starts_at: f64) -> f64 {
    starts_at - SIGN_CLOSES_MS / 1000.0
}
/// `SIEGE_WHY`: why the service will not let a character into a battle, or take its Honours.
pub fn siege_why(code: &str) -> Option<&'static str> {
    Some(match code {
        "pass-early" => "The field opens ten minutes before the battle.",
        "pass-late" => "The battle's window has closed.",
        "field-bad" => "Your game could not load this town's battlefield.",
        "field-unsettled" => "Waiting for the other side's scouts to agree on the field. Try again in a moment.",
        "honours-character" => {
            "Honors go to the character who signed for this battle. Play that character to claim them."
        }
        "honours-twice" => "Your Honors from this battle are claimed already.",
        "battle-void" => "That battle is void, at its Turning or by the Moderators, and its result does not count.",
        "battle-settled" => "That battle's week is settled and can no longer be voided.",
        "heraldry-siege" => {
            "Your guild fights a battle for a seat this week. Its heraldry may change after the Turning."
        }
        _ => return None,
    })
}
/// `ROYAL_WHY`.
pub fn royal_why(code: &str) -> Option<&'static str> {
    Some(match code {
        "royal-none" => "No Royal Tourney is proclaimed here this week.",
        "royal-over" => "That week's Royal Tourney has its champion already.",
        "ring-unsettled" => "Waiting for another contender's scouts to agree on the ring. Try again in a moment.",
        _ => return None,
    })
}
/// `royalTourneyLines`: the Seat tab's Royal Tourney (`r` the standings' `royal`: `{ prize, ladder }`).
pub fn royal_tourney_lines(r: Option<&Value>) -> Vec<String> {
    let Some(r) = r.filter(|r| truthy(Some(r))) else { return Vec::new() };
    let mut out = vec![format!(
        "A Royal Tourney is proclaimed: a duel ladder all week at the castle's square, every blow refereed. The week's champion takes {} silver and the title for good.",
        locale(num(Some(at(Some(r), "prize").unwrap_or(&json!(0)))))
    )];
    let ladder = at(Some(r), "ladder").and_then(Value::as_array).cloned().unwrap_or_default();
    if ladder.is_empty() {
        out.push("No bout has been won yet.".into());
    }
    for (i, x) in ladder.iter().enumerate() {
        let name = if truthy(x.get("name")) { ts(x.get("name")) } else { "Someone".into() };
        out.push(format!("{}. {name} - {} won, {} lost", i + 1, ts(x.get("wins")), ts(x.get("losses"))));
    }
    out
}
/// `FEALTY_WHY`.
pub fn fealty_why(code: &str) -> Option<&'static str> {
    Some(match code {
        "fealty-unfit" => "Fealty is sworn by a guild holding a palace of a crown's kingdom (or a March it claims) to that crown's holder.",
        "fealty-none" => "There is no such offer of fealty.",
        "fealty-sworn" => "Your guild is sworn already.",
        "fealty-pledged" => "One of you is pledged against the other's seat this week.",
        "fealty-pledge" => "Your guild may not pledge against its liege's or its vassal's seat.",
        "pact-none" => "There is no such Pact.",
        "pact-signed" => "A Pact stands between your guilds already.",
        "pact-self" => "A guild makes no Pact with itself.",
        "pact-pledged" => "One of you is pledged against the other's seat this week.",
        "pact-pledge" => "Your guild may not pledge against a seat its Pact partner holds.",
        "guild-unknown" => "There is no guild by that tag.",
        _ => return None,
    })
}
/// `POLITICS_ACTS`: the politics' levers' words.
pub fn politics_act_words(act: &str) -> Option<&'static str> {
    Some(match act {
        "fealty-accept" => "Accept",
        "fealty-withdraw" | "pact-withdraw" => "Withdraw",
        "fealty-break" => "Break fealty",
        "pact-accept" => "Sign",
        "pact-break" => "Break the Pact",
        "fealty-decline" | "pact-decline" => "Decline",
        _ => return None,
    })
}
/// One row of a guild's crown politics on the Seat tab.
#[derive(Debug, Clone, PartialEq)]
pub struct PoliticsRow {
    pub text: String,
    /// The lever an Officer may pull on it (POLITICS_ACTS), or None.
    pub act: Option<&'static str>,
    /// An offer made to the guild: its Decline.
    pub alt: Option<&'static str>,
    /// The other guild's tag.
    pub tag: Value,
}
/// `politicsRows`: a guild's crown politics (the service's `politics`: `{ fealty, pacts }`) as the Seat tab says them.
pub fn politics_rows(p: Option<&Value>) -> Vec<PoliticsRow> {
    let mut rows = Vec::new();
    let list = |k: &str| at(p, k).and_then(Value::as_array).cloned().unwrap_or_default();
    let row = |text: String, act: Option<&'static str>, alt: Option<&'static str>, other: Option<&Value>| PoliticsRow {
        text,
        act,
        alt,
        tag: at(other, "tag").cloned().unwrap_or(Value::Null),
    };
    for f in list("fealty") {
        let as_vassal = truthy(f.get("asVassal"));
        let (liege, vassal) = (f.get("liege"), f.get("vassal"));
        let other = if as_vassal { liege } else { vassal };
        let (l, v) = (guild_or_undefined(liege), guild_or_undefined(vassal));
        rows.push(if is(f.get("state"), "sworn") {
            let t = if as_vassal {
                format!("Your guild is sworn to {l}.")
            } else {
                format!("{} is sworn to your guild.", upper_first(&v))
            };
            row(t, Some("fealty-break"), None, other)
        } else if is(f.get("state"), "breaking") {
            row(format!("The fealty between {v} and {l} ends at the Turning."), None, None, other)
        } else if truthy(f.get("mine")) {
            let t = if as_vassal {
                format!("Your guild offers to swear fealty to {l}.")
            } else {
                format!("Your guild offers to take {v} as its vassal.")
            };
            row(t, Some("fealty-withdraw"), None, other)
        } else {
            let t = if as_vassal {
                format!("{} offers to take your guild as its vassal.", upper_first(&l))
            } else {
                format!("{} offers to swear fealty to your guild.", upper_first(&v))
            };
            row(t, Some("fealty-accept"), Some("fealty-decline"), other)
        });
    }
    for c in list("pacts") {
        let with = c.get("with");
        let w = guild_or_undefined(with);
        rows.push(if is(c.get("state"), "signed") {
            row(
                format!(
                    "A Pact of non-aggression with {w}, until week {}. Breaking it early is announced to everyone.",
                    ts(c.get("until"))
                ),
                Some("pact-break"),
                None,
                with,
            )
        } else if truthy(c.get("mine")) {
            row(format!("Your guild offers {w} a Pact of non-aggression."), Some("pact-withdraw"), None, with)
        } else {
            row(
                format!(
                    "{} offers your guild a Pact of non-aggression, until week {}.",
                    upper_first(&w),
                    ts(c.get("until"))
                ),
                Some("pact-accept"),
                Some("pact-decline"),
                with,
            )
        });
    }
    rows
}
/// `pactBrokenText`: the red line the whole server reads when a Pact is broken early.
pub fn pact_broken_text(breaker: &Value, other: &Value) -> String {
    format!("{} has broken its Pact of non-aggression with {}.", upper_first(&guild_words(breaker)), guild_words(other))
}
pub const SEAT_RED_S: f64 = 24.0 * 3600.0;

// ─── the Seasons ───

pub const SEASON_WEEKS: f64 = 8.0;
pub const SEASON_ZERO_WEEKS: f64 = 4.0;
/// `SEASON_MONTHS`.
pub const SEASON_MONTHS: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];
/// A Season: its number, its first week and the next Season's first week.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Season {
    pub n: f64,
    pub start: f64,
    pub end: f64,
}
/// `seasonZeroOf`: the seat week Season 0 begins, off the service's `SEASON_ZERO_WEEK`, or None.
pub fn season_zero_of(v: &Value) -> Option<f64> {
    let s = match v {
        Value::Null => String::new(),
        x => dfo_items::js::value_to_string(x),
    };
    let t = dfo_items::js::trim(&s);
    (!t.is_empty() && t.len() <= 7 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse().unwrap_or(0.0))
}
/// `seasonOf`: the Season seat week `week` falls in, Season 0 beginning at `zero`, or None.
pub fn season_of(week: f64, zero: Option<f64>) -> Option<Season> {
    let zero = zero?;
    if !is_safe_int(week) || week < zero {
        return None;
    }
    if week < zero + SEASON_ZERO_WEEKS {
        return Some(Season { n: 0.0, start: zero, end: zero + SEASON_ZERO_WEEKS });
    }
    let n = 1.0 + ((week - zero - SEASON_ZERO_WEEKS) / SEASON_WEEKS).floor();
    let start = zero + SEASON_ZERO_WEEKS + (n - 1.0) * SEASON_WEEKS;
    Some(Season { n, start, end: start + SEASON_WEEKS })
}
fn roman(mut k: f64) -> String {
    const R: [(f64, &str); 13] = [
        (1000.0, "M"),
        (900.0, "CM"),
        (500.0, "D"),
        (400.0, "CD"),
        (100.0, "C"),
        (90.0, "XC"),
        (50.0, "L"),
        (40.0, "XL"),
        (10.0, "X"),
        (9.0, "IX"),
        (5.0, "V"),
        (4.0, "IV"),
        (1.0, "I"),
    ];
    let mut out = String::new();
    for (v, s) in R {
        while k >= v {
            out.push_str(s);
            k -= v;
        }
    }
    out
}
/// `seatSeasonName`: "Season 0", "the Season of Morning Star", "the Season of Morning Star II", or None.
pub fn seat_season_name(n: f64) -> Option<String> {
    if !is_safe_int(n) || n < 0.0 {
        return None;
    }
    if n == 0.0 {
        return Some("Season 0".into());
    }
    let months = SEASON_MONTHS.len() as f64;
    let round = ((n - 1.0) / months).floor() + 1.0;
    let month = SEASON_MONTHS[((n - 1.0) % months) as usize];
    Some(format!("the Season of {month}{}", if round > 1.0 { format!(" {}", roman(round)) } else { String::new() }))
}
/// `seasonLine`: "Week 3 of 8 of the Season of Morning Star." - or None for none counted.
pub fn season_line(week: f64, s: Option<&Season>) -> Option<String> {
    let s = s?;
    Some(format!(
        "Week {} of {} of {}.",
        num_str(week - s.start + 1.0),
        num_str(s.end - s.start),
        seat_season_name(s.n).unwrap_or_else(|| "null".into())
    ))
}
/// `pactUntil`: the first week of the next Season (an 8-week block with none counted).
pub fn pact_until(week: f64, zero: Option<f64>) -> f64 {
    season_of(week, zero).map_or_else(|| ((max(0.0, week) / SEASON_WEEKS).floor() + 1.0) * SEASON_WEEKS, |s| s.end)
}
