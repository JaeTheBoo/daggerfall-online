//! A Remnant's blow judged on the struck player's own machine, ported from `src/net/superDungeon/sdStrike.js`: the
//! strikes it lands over a frame's span, and the burning brass a Gear Volley leaves.

use serde::Serialize;

use super::remnant::{
    behind_pillar, blow_shape, hand_swept, in_arena, pulse_pct_of, ring_passed, sd_blow_of, stomp_front_at, SdAtk,
    SD_ARENA_SLACK, SD_END_PCT, SD_RESET_PCT,
};

/// A landing first seen later than this is not judged (src/net/gate/gateStrike.js `STRIKE_LATE_MS`).
pub const SD_STRIKE_LATE_MS: f64 = 400.0;

/// One strike: which part of the blow, a share of the struck player's maximum health, a base, its element.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdHit {
    pub part: &'static str,
    pub pct: f64,
    pub base: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub el: Option<String>,
}
/// What of a blow has been judged, carried frame to frame: each part's flag and `ro` (outside the ring's front).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SdSeen {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ring: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ro: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beam: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
}
/// One blow's verdict: the strikes it lands, what is judged, and whether it is done.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdVerdict {
    pub hits: Vec<SdHit>,
    pub seen: SdSeen,
    pub done: bool,
}

/// One blow judged over the span `t0`..`t1` on me at (px, pz): `grounded` I stand on the ground this frame; `over` my
/// feet on or over a pillar's top.
#[allow(clippy::too_many_arguments)]
pub fn sd_blow_verdict(
    atk: Option<&SdAtk>,
    px: f64,
    pz: f64,
    t0: f64,
    t1: f64,
    grounded: bool,
    seen: &SdSeen,
    over: bool,
) -> SdVerdict {
    let mut out = seen.clone();
    let mut hits = Vec::new();
    let Some((atk, a)) = atk.and_then(|t| sd_blow_of(t.a).map(|a| (t, a))) else {
        return SdVerdict { hits, seen: out, done: true };
    };
    let s = blow_shape(atk).unwrap_or_else(|| a.clone());
    let el = s.el.clone();
    if t1 < atk.at {
        return SdVerdict { hits, seen: out, done: false };
    }
    let late = t1 - atk.at > SD_STRIKE_LATE_MS;
    let end = atk.at + s.active.max(0.0);
    let stale = t1 > end + SD_STRIKE_LATE_MS;
    let hit = |part, pct, base| SdHit { part, pct, base, el: el.clone() };
    let dist = dfo_motor::jsmath::hypot2(px - atk.x, pz - atk.z);
    match a.shape {
        "stomp" => {
            if out.disc != Some(true) {
                out.disc = Some(true);
                if !late && dist <= s.r.unwrap_or(f64::NAN) {
                    hits.push(hit("disc", a.pct, a.base));
                }
            }
            if out.ring != Some(true) && !stale && t0 <= end {
                let was = out.ro.unwrap_or_else(|| dist > stomp_front_at(atk, t0));
                out.ro = Some(dist > stomp_front_at(atk, t1));
                if ring_passed(atk, dist, t0, t1, Some(was)) {
                    out.ring = Some(true);
                    if grounded {
                        hits.push(hit("ring", a.ring_pct.unwrap_or(0.0), a.ring_base.unwrap_or(0.0)));
                    }
                }
            }
            SdVerdict { hits, seen: out, done: t1 > end }
        }
        "sweep" => {
            if out.beam != Some(true)
                && !stale
                && t0 <= end
                && hand_swept(atk, px, pz, t0.max(atk.at), t1)
                && (over || !behind_pillar(atk.x, atk.z, px, pz))
            {
                out.beam = Some(true);
                hits.push(hit("beam", a.pct, a.base));
            }
            let done = out.beam == Some(true) || t1 > end;
            SdVerdict { hits, seen: out, done }
        }
        "disc" => {
            if out.discs != Some(true) {
                out.discs = Some(true);
                let r = s.r.unwrap_or(f64::NAN);
                if !late && atk.targets().iter().any(|q| dfo_motor::jsmath::hypot2(px - q[0], pz - q[1]) <= r) {
                    hits.push(hit("discs", a.pct, a.base));
                }
            }
            SdVerdict { hits, seen: out, done: true }
        }
        _ => {
            let pct = match a.key {
                "pulse" => pulse_pct_of(Some(atk)),
                "reset" => SD_RESET_PCT,
                _ => SD_END_PCT,
            };
            if out.all != Some(true) {
                out.all = Some(true);
                if in_arena(px, pz, SD_ARENA_SLACK) {
                    hits.push(SdHit { part: "all", pct, base: a.base, el: None });
                }
            }
            SdVerdict { hits, seen: out, done: true }
        }
    }
}

/// A pool of burning brass: where, how wide, from when until when, what it takes, its element.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SdBrassPool {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub from: f64,
    pub until: f64,
    pub pct: f64,
    pub base: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub el: Option<String>,
}
/// The burning brass a Gear Volley leaves where it lands: a pool at each mark.
pub fn sd_volley_pools(atk: Option<&SdAtk>) -> Vec<SdBrassPool> {
    let Some(atk) = atk.filter(|t| t.a == 2.0) else { return Vec::new() };
    let Some(s) = blow_shape(atk) else { return Vec::new() };
    let Some(p) = s.pool else { return Vec::new() };
    atk.targets()
        .into_iter()
        .map(|q| SdBrassPool {
            x: q[0],
            z: q[1],
            r: p.r,
            from: atk.at,
            until: atk.at + p.ms,
            pct: p.pct,
            base: p.base,
            el: s.el.clone(),
        })
        .collect()
}
/// The pool I stand in at `now`, or None.
pub fn sd_pool_under(pools: &[SdBrassPool], px: f64, pz: f64, now: f64) -> Option<&SdBrassPool> {
    pools.iter().find(|p| now >= p.from && now < p.until && dfo_motor::jsmath::hypot2(px - p.x, pz - p.z) <= p.r)
}
