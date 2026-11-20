//! The Sky-Ketch's law, ported from `src/net/ketch/ketchLaw.js`: when each station's ship keeps station, which voyage a
//! moment is in, a crew's room key, the stages and the relay's refusals. The room's door (`ketchAdmits`,
//! `ketchRoomHolds`, `ketchHolds`) is the relay's and is not here.

use serde::Serialize;

/// A voyage every ten hours, ms.
pub const KT_EVERY_MS: f64 = 10.0 * 3600.0 * 1000.0;
/// Voyage 0's arrival: 2026-10-25 00:00 UTC.
pub const KT_EPOCH_MS: f64 = 1_792_886_400_000.0;
/// Sighted this long before it arrives.
pub const KT_SIGHT_MS: f64 = 3600.0 * 1000.0;
/// Keeps station this long.
pub const KT_STATION_MS: f64 = 7.0 * 3600.0 * 1000.0;
/// The crews aboard have this long after it weighs anchor.
pub const KT_LAST_MS: f64 = 45.0 * 60.0 * 1000.0;
/// The most accounts one ship's crew holds.
pub const KT_CREW_MAX: f64 = 8.0;
/// The Boarding Watch's waves.
pub const KT_WATCH_WAVES: f64 = 5.0;
/// The voyage's hex digits in a room key.
pub const KT_VOYAGE_HEX: usize = 8;
/// The captain's digest's hex digits in a room key (`INSTANCE_OWNER_HEX`).
pub const KT_OWNER_HEX: usize = 16;
/// The voyage's phases, in order.
pub const KT_PHASES: [&str; 4] = ["away", "sighted", "docked", "departing"];
/// Each station's crown, by lane: none on lane 1 (High Rock past the Bay) or 9 (Cyrodiil).
pub const KT_STATION_CROWNS: [(u32, &str); 8] = [
    (0, "daggerfall"),
    (2, "sentinel"),
    (3, "skyrim"),
    (4, "morrowind"),
    (5, "summerset"),
    (6, "valenwood"),
    (7, "elsweyr"),
    (8, "blackmarsh"),
];
/// The lanes a Ketch keeps station on, ascending.
pub const KT_THEATRES: [f64; 8] = [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
/// The city each station keeps over, by lane (`kingdomSeatName` of its crown).
pub const KT_STATION_CITIES: [Option<&str>; 9] = [
    Some("Daggerfall"),
    None,
    Some("Sentinel"),
    Some("Solitude"),
    Some("Mournhold"),
    Some("Alinor"),
    Some("Falinesti"),
    Some("Torval"),
    Some("Helstrom"),
];
/// A theatre's voyage numbers start this far past the last's.
pub const KT_THEATRE_SPAN: f64 = 100_000_000.0;
/// Each station's voyage arrives this long after the station before it's.
pub const KT_THEATRE_STAGGER_MS: f64 = KT_EVERY_MS / 8.0;

/// The stages, in the order a crew takes them.
pub const KT_STAGES: [&str; 6] = ["watch", "gallery", "engine", "sailwalk", "bridge", "vault"];
/// A stage's number by its key.
pub fn kt_stage(key: &str) -> Option<f64> {
    KT_STAGES.iter().position(|s| *s == key).map(|i| i as f64)
}
/// The relay's refusals at the anchor-lift (`KT_TEXT.refuse`), in its English.
pub const KT_TEXT_REFUSE: [(&str, &str); 4] = [
    ("closed", "The anchor-lift is drawn up. The Ketch takes no crew while she weighs anchor."),
    ("gone", "The Ketch is gone."),
    ("crew", "The anchor-lift answers only to its captain's crew."),
    ("full", "The anchor-lift will not rise for nine."),
];

/// A lane's place in the round; a lane with no station takes the Bay's.
pub fn ketch_station_slot(theatre: f64) -> f64 {
    KT_THEATRES.iter().position(|t| *t == theatre).map_or(0.0, |i| i as f64)
}
/// The theatre a voyage's number names (`Number(n) || 0`, floored, never below 0).
pub fn ketch_theatre_of(n: f64) -> f64 {
    let n = if n.is_nan() { 0.0 } else { n };
    (n.floor().max(0.0) / KT_THEATRE_SPAN).floor()
}
/// Voyage `k` of `theatre`'s number.
pub fn ketch_voyage_number(k: f64, theatre: f64) -> f64 {
    k + theatre * KT_THEATRE_SPAN
}
/// Does a theatre keep a station?
pub fn ketch_station_ok(theatre: f64) -> bool {
    KT_THEATRES.contains(&theatre)
}

/// A voyage's number and times (relay ms), and its phase when read at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Voyage {
    pub n: f64,
    #[serde(rename = "sightAt")]
    pub sight_at: f64,
    pub at: f64,
    #[serde(rename = "departAt")]
    pub depart_at: f64,
    #[serde(rename = "endAt")]
    pub end_at: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<&'static str>,
}

/// Voyage `n`'s times, its lane's place in the round in them.
pub fn ketch_voyage_of(n: f64) -> Voyage {
    let m = if n.is_nan() { 0.0 } else { n.floor().max(0.0) };
    let th = (m / KT_THEATRE_SPAN).floor();
    let k = m - th * KT_THEATRE_SPAN;
    let at = KT_EPOCH_MS + ketch_station_slot(th) * KT_THEATRE_STAGGER_MS + k * KT_EVERY_MS;
    Voyage {
        n: m,
        sight_at: at - KT_SIGHT_MS,
        at,
        depart_at: at + KT_STATION_MS,
        end_at: at + KT_STATION_MS + KT_LAST_MS,
        phase: None,
    }
}

/// The voyage at `now` on `theatre`'s station: the one in hand, or between voyages the next one, phase 'away'.
pub fn ketch_voyage_at(now: f64, theatre: f64) -> Voyage {
    let base = ketch_voyage_number(0.0, theatre);
    let away = |v: Voyage| Voyage { phase: Some("away"), ..v };
    if !now.is_finite() {
        return away(ketch_voyage_of(base));
    }
    let n = ((now - ketch_station_slot(theatre) * KT_THEATRE_STAGGER_MS - (KT_EPOCH_MS - KT_SIGHT_MS)) / KT_EVERY_MS)
        .floor();
    if n < 0.0 {
        return away(ketch_voyage_of(base));
    }
    let v = ketch_voyage_of(base + n);
    if now >= v.end_at {
        return away(ketch_voyage_of(base + n + 1.0));
    }
    let phase = if now < v.at {
        "sighted"
    } else if now < v.depart_at {
        "docked"
    } else {
        "departing"
    };
    Voyage { phase: Some(phase), ..v }
}

/// May a crew board voyage `n` at `now`: its anchor-lift lowered, on a lane that keeps a station?
pub fn ketch_boards(n: f64, now: f64) -> bool {
    let v = ketch_voyage_of(n);
    ketch_station_ok(ketch_theatre_of(n)) && now >= v.at && now < v.depart_at
}

/// A crew's ship's room, `kt:<voyage, 8 hex>.<owner, 16 hex>`, or None for a voyage or owner that cannot be keyed.
pub fn ketch_room_key(n: f64, owner: &str) -> Option<String> {
    if !crate::js::is_safe_integer(n)
        || !(0.0..=4_294_967_295.0).contains(&n)
        || !super::kit::hex_of(owner, KT_OWNER_HEX)
    {
        return None;
    }
    Some(format!("kt:{:08x}.{owner}", n as u64))
}

/// A ship's room's parts, `(n, owner)`, or None for any other key.
pub fn ketch_room_of(key: &str) -> Option<(f64, String)> {
    let rest = key.strip_prefix("kt:")?;
    let (n, owner) = rest.split_once('.')?;
    if !super::kit::hex_of(n, KT_VOYAGE_HEX) || !super::kit::hex_of(owner, KT_OWNER_HEX) {
        return None;
    }
    Some((u64::from_str_radix(n, 16).ok()? as f64, owner.to_string()))
}

/// Is this key a ship's room?
pub fn is_ketch_room(key: &str) -> bool {
    ketch_room_of(key).is_some()
}
