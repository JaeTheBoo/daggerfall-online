//! What the Hour's floor and ground view show of its blows (src/scenes/superDungeon/sdRemnantBlows.js
//! `sdTelegraphShapes`, `sdPoolShapes`; src/scenes/superDungeon/sdArenaRead.js `sdGroundModel`): the telegraph pass's
//! shapes for a blow in flight and for the burning brass, and the crosshair's warning over the brass or a blow to come.
//! They tell a fighter where a blow lands; the verdict (`sdBlowVerdict`, `sdPoolUnder`) is the server's.
//!
//! The shapes are the gate pass's own (`dfo_hosts::events::gate_telegraph::TelegraphShape`); the blows' table, wind-up,
//! ring and hand `dfo_events::super_dungeon::remnant`; the colours `dfo_hosts::halls::sd_arena_read`; the view's model
//! `dfo_ui_world::gate::ground_view_model`.

use dfo_events::super_dungeon::remnant::{
    atk_windup, blow_shape, hand_angle_at, sd_blow_of, stomp_ring_at, SdAtk, SD_BODY_REMNANT, SD_ECHO, SD_REM,
};
use dfo_events::super_dungeon::strike::SdBrassPool;
use dfo_hosts::events::gate_telegraph::{kind, pool, style, TelegraphShape, TELEGRAPH_FLASH_MS, TELEGRAPH_POINTS_MAX};
use dfo_hosts::halls::sd_arena_read::{sd_element_color, sd_ground_of, sd_jump_text, sd_tint, Peril, SD_POOL_COLOR};
use dfo_motor::jsmath::{cos, max, min, sin};
use dfo_ui_world::gate::{ground_view_model, GroundIn, GroundView};

/// The gate pass's line colours: its own, and Dagon's (src/render/gate/gateTelegraph.js TELEGRAPH_EDGE, TELEGRAPH_EDGE_DAGON).
pub const TELEGRAPH_EDGE: [f64; 3] = [1.0, 0.36, 0.05];
pub const TELEGRAPH_EDGE_DAGON: [f64; 3] = [1.0, 0.24, 0.28];

/// SD_BLOW_STYLE: a blow's grain (an unknown key: none, the weight's).
pub fn sd_blow_style(key: &str) -> u8 {
    match key {
        "hand" | "pulse" => style::SHOCK,
        "reset" | "end" => style::DAGON,
        _ => style::WEIGHT,
    }
}
/// SD_ELEMENT_STYLE: the brass's grain in an element, or None.
pub fn sd_element_style(el: &str) -> Option<u8> {
    Some(match el {
        "fire" => style::FIRE,
        "frost" => style::FROST,
        "shock" | "magic" => style::SHOCK,
        "poison" => style::POISON,
        _ => return None,
    })
}

fn clamp01(v: f64) -> f64 {
    max(0.0, min(1.0, v))
}
/// `shapeOf`: a shape with the fields its kind does not read set to nothing.
fn shape_of(kind: u8) -> TelegraphShape {
    TelegraphShape {
        kind,
        origin: [0.0, 0.0],
        yaw: 0.0,
        r: 0.0,
        half_arc: 0.0,
        body: SD_REM.0,
        end: [0.0, 0.0],
        half_w: 0.0,
        r0: 0.0,
        r1: 0.0,
        points: Vec::new(),
        n: 0.0,
        t: 1.0,
        flash: 0.0,
        alpha: 1.0,
        color: sd_tint("stomp", None),
        edge: TELEGRAPH_EDGE,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: style::WEIGHT,
        since: 0.0,
        span: 1.0,
        after: -1.0,
    }
}
fn num(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::NAN)
}

/// `sdTelegraphShapes`: what the floor shows of blow `atk` of body `b` in `phase` at `now` (the arena's frame) - its
/// wind-up's fill, then its landing's flash; the Stomp's disc and its ring, the Hand's half-circle and its beam, the
/// Volley's marks, the Hour's whole floor.
pub fn sd_telegraph_shapes(atk: Option<&SdAtk>, b: f64, phase: f64, now: f64) -> Vec<TelegraphShape> {
    let mut out = Vec::new();
    let Some(atk) = atk else { return out };
    let Some(a) = sd_blow_of(atk.a) else { return out };
    let s = blow_shape(atk).unwrap_or_else(|| a.clone());
    let w = atk_windup(Some(atk), a, phase, b);
    let (since, after, span) = (now - (atk.at - w), now - atk.at, max(s.active, 1.0));
    if since < 0.0 || after >= span + TELEGRAPH_FLASH_MS {
        return out;
    }
    let common = TelegraphShape {
        t: if w > 0.0 { clamp01(since / w) } else { 1.0 },
        flash: if after >= 0.0 { 1.0 } else { 0.0 },
        alpha: if after > span { clamp01(1.0 - (after - span) / TELEGRAPH_FLASH_MS) } else { 1.0 },
        color: sd_tint(a.key, s.el.as_deref()),
        style: sd_blow_style(a.key),
        edge: if a.key == "reset" || a.key == "end" { TELEGRAPH_EDGE_DAGON } else { TELEGRAPH_EDGE },
        since: max(0.0, since) / 1000.0,
        span: max(0.001, w / 1000.0),
        after: if after >= 0.0 { after / 1000.0 } else { -1.0 },
        body: if b == SD_BODY_REMNANT { SD_REM.0 } else { SD_ECHO.0 },
        ..shape_of(kind::ALL)
    };
    let origin = [atk.x, atk.z];
    let lane_to = |angle: f64| [atk.x + sin(angle) * num(a.len), atk.z + cos(angle) * num(a.len)];
    match a.shape {
        "stomp" => {
            if after < TELEGRAPH_FLASH_MS {
                let alpha = if after > 0.0 { clamp01(1.0 - after / TELEGRAPH_FLASH_MS) } else { 1.0 };
                out.push(TelegraphShape { kind: kind::DISC, origin, r: num(s.r), alpha, ..common.clone() });
            }
            if let Some(front) = stomp_ring_at(atk, now) {
                let half = num(a.width) / 2.0;
                out.push(TelegraphShape {
                    kind: kind::RING,
                    origin,
                    r0: max(0.0, front - half),
                    r1: front + half,
                    t: 1.0,
                    ..common
                });
            }
        }
        "sweep" => {
            let half_w = num(a.width) / 2.0;
            if after < 0.0 {
                let half_arc = num(s.arc) / 2.0;
                out.push(TelegraphShape {
                    kind: kind::CONE,
                    origin,
                    yaw: atk.yw,
                    r: num(a.len),
                    half_arc,
                    ..common.clone()
                });
                // the hand standing where its sweep begins (JS's Math.sin(null) is 0: a beam with no angle points north)
                let a0 = hand_angle_at(atk, atk.at).unwrap_or(0.0);
                out.push(TelegraphShape { kind: kind::LANE, origin, end: lane_to(a0), half_w, ..common });
            } else if let Some(angle) = hand_angle_at(atk, now) {
                out.push(TelegraphShape { kind: kind::LANE, origin, end: lane_to(angle), half_w, ..common });
            }
        }
        "disc" => {
            let points = atk.targets().into_iter().take(TELEGRAPH_POINTS_MAX).collect();
            out.push(TelegraphShape { kind: kind::DISCS, r: num(s.r), points, ..common });
        }
        "all" => out.push(common),
        _ => {}
    }
    out
}

/// `sdPoolShapes`: the burning brass live at `now`, one `discs` shape a TELEGRAPH_POINTS_MAX of pools, each coming up
/// over 150 ms from its landing and dying down over its last second, in its Ending's element.
pub fn sd_pool_shapes(pools: &[SdBrassPool], now: f64) -> Vec<TelegraphShape> {
    let live: Vec<&SdBrassPool> = pools.iter().filter(|p| now >= p.from && now < p.until).collect();
    live.chunks(TELEGRAPH_POINTS_MAX)
        .map(|g| {
            let alpha = g
                .iter()
                .map(|p| clamp01(min((now - p.from) / 150.0, (p.until - now) / 1000.0)))
                .fold(f64::NEG_INFINITY, max);
            let first = g.iter().map(|p| p.from).fold(f64::INFINITY, min);
            let el = g[0].el.as_deref();
            TelegraphShape {
                r: g[0].r,
                points: g.iter().map(|p| [p.x, p.z]).collect(),
                alpha,
                color: el.and_then(sd_element_color).unwrap_or(SD_POOL_COLOR),
                style: el.and_then(sd_element_style).unwrap_or(style::FIRE),
                pool: pool::GROUND,
                since: max(0.0, now - first) / 1000.0,
                ..shape_of(kind::DISCS)
            }
        })
        .collect()
}

/// `sdGroundModel`: the ground view in the Hour - the brass under my feet (`burning`, in element `el`), a blow still
/// to come on them (`peril`, `sd_peril_at`'s), the Stomp's ring in its own words. None when nothing shows.
pub fn sd_ground_model(burning: bool, el: Option<&str>, now: f64, peril: Option<&Peril>) -> Option<GroundView> {
    let (ground, color) = sd_ground_of(el);
    let m = ground_view_model(&GroundIn {
        inside: burning,
        ground: ground.to_string(),
        color: Some(color),
        now,
        peril: peril.map(|p| dfo_ui_world::gate::Peril {
            name: p.name.to_string(),
            order: None,
            t: p.t,
            now: p.now,
            color: Some(p.color),
            arrow: p.arrow,
        }),
        ..GroundIn::default()
    })?;
    match peril {
        Some(p) if p.jump => Some(GroundView { warn: Some(sd_jump_text(p.name)), ..m }),
        _ => Some(m),
    }
}
