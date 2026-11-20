//! The patrons, drawn (`src/systems/livingWorld/patrons.js`): the client's half of a sale the account service decides.
//! The service names a seed and a minute; here the seed is dealt to one of the town's households, who walks to the
//! trader's house at that minute (dayPlan's shop errand). Only the service sells.

use crate::lw_census::Resident;
use crate::lw_day_plan::DAY_MIN;
use crate::town_js::{text_order, u32_of};

/// A patron's minutes at the trader.
pub const PATRON_STAY_MIN: f64 = 25.0;
/// The hours a patron comes in.
pub const PATRON_OPEN_H: [f64; 2] = [9.0, 17.0];
/// A sale is walked this many living days after its own.
pub const PATRON_DELAY_DAYS: f64 = 2.0;
pub use crate::lw_day_plan::PATRON_BROWSE_SHARE;

/// `patronOf(seed, residents)`: the place in `residents` of the household a patron's seed names (never the watch, in
/// the order of their ids), or none.
pub fn patron_of(seed: f64, residents: &[Resident]) -> Option<usize> {
    let mut pool: Vec<usize> =
        (0..residents.len()).filter(|&i| residents[i].roll == 'h' && !residents[i].guard).collect();
    pool.sort_by(|a, b| text_order(&residents[*a].id, &residents[*b].id));
    if pool.is_empty() {
        return None;
    }
    pool.get(u32_of(seed) as usize % pool.len()).copied()
}

/// A sale told: the trader's house's building key, the sky minute of the sale, its seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub door: f64,
    pub t: f64,
    pub seed: f64,
}

/// A patron's visit on a day: who, to which house, from when and for how long.
#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    pub res_id: String,
    pub door: f64,
    pub from: f64,
    pub dur: f64,
}

/// `patronVisits(told, day, residents)`: the sales told `PATRON_DELAY_DAYS` before `day`, each dealt to its resident
/// at its place in the open hours.
pub fn patron_visits(told: &[Told], day: f64, residents: &[Resident]) -> Vec<Visit> {
    let shift = PATRON_DELAY_DAYS * DAY_MIN;
    let d0 = day * DAY_MIN + 4.0 * 60.0 - shift;
    let d1 = d0 + DAY_MIN;
    let open = PATRON_OPEN_H[0] * 60.0;
    let span = (PATRON_OPEN_H[1] - PATRON_OPEN_H[0]) * 60.0;
    let mut out = Vec::new();
    for v in told {
        if !(v.t >= d0 && v.t < d1) {
            continue;
        }
        let tod = v.t + shift - day * DAY_MIN;
        if let Some(i) = patron_of(v.seed, residents) {
            out.push(Visit {
                res_id: residents[i].id.clone(),
                door: v.door,
                from: day * DAY_MIN + open + (((tod - open) % span) + span) % span,
                dur: PATRON_STAY_MIN,
            });
        }
    }
    out
}

/// `patronWords(res, town)`: what the Vendor page says of a sale to a patron.
pub fn patron_words(name: Option<&str>, town: &str) -> String {
    let of = if town.is_empty() { String::new() } else { format!(" of {town}") };
    match name.filter(|n| !n.is_empty()) {
        Some(n) => format!("{n}{of}"),
        None => format!("a townsperson{of}"),
    }
}
