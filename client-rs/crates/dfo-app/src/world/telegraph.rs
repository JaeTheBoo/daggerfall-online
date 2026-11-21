//! The Gate's telegraphs on its court floors (src/render/gate/gateTelegraph.js): the shapes the gate host lays (dfo-hosts
//! gate_telegraph) drawn by dfo-render's pass over the courts, after the opaque world and before the flats.

use dfo_events::gate::brain::{COURTS, COURT_CENTRE, COURT_R};
use dfo_hosts::events::gate_telegraph::TelegraphShape;
use dfo_render::gate_telegraph::{TelegraphDraw, TelegraphFloor, TelegraphPass};
use dfo_render::{wgpu, Gpu};

/// The gate's floor as the relay would row it (net-feed-fields.md): the court frame's origin in the scene (the
/// arena's COURT_CENTRE) and the shapes on it now. The courts' centres and radius are gateBrain's COURTS and COURT_R.
#[derive(Clone, Debug, PartialEq)]
pub struct GateFloor {
    pub centre: [f64; 3],
    pub shapes: Vec<TelegraphShape>,
}

impl GateFloor {
    /// The floor in the Gate's arena, its frame at COURT_CENTRE (src/render/gate/gateTelegraph.js draw's default).
    pub fn arena(shapes: Vec<TelegraphShape>) -> GateFloor {
        GateFloor { centre: COURT_CENTRE, shapes }
    }
}

fn draw_of(s: &TelegraphShape) -> TelegraphDraw {
    let f = |v: f64| v as f32;
    let f2 = |v: [f64; 2]| v.map(f);
    let f3 = |v: [f64; 3]| v.map(f);
    TelegraphDraw {
        kind: s.kind,
        origin: f2(s.origin),
        yaw: f(s.yaw),
        r: f(s.r),
        half_arc: f(s.half_arc),
        body: f(s.body),
        end: f2(s.end),
        half_w: f(s.half_w),
        r0: f(s.r0),
        r1: f(s.r1),
        points: s.points.iter().map(|&p| f2(p)).collect(),
        n: f(s.n),
        t: f(s.t),
        flash: f(s.flash),
        alpha: f(s.alpha),
        color: f3(s.color),
        edge: f3(s.edge),
        run_s: f(s.run_s),
        pool: s.pool,
        court: s.court,
        style: s.style,
        since: f(s.since),
        span: f(s.span),
        after: f(s.after),
    }
}

/// Lay `floor`'s shapes in the pass (made on first use); answers how many draw.
pub fn set(
    pass: &mut Option<TelegraphPass>,
    gpu: &Gpu,
    format: wgpu::TextureFormat,
    frame_layout: &wgpu::BindGroupLayout,
    floor: &GateFloor,
    view_h: f32,
) -> usize {
    let pass = pass.get_or_insert_with(|| TelegraphPass::new(&gpu.device, format, frame_layout));
    let draws: Vec<TelegraphDraw> = floor.shapes.iter().map(draw_of).collect();
    let courts: Vec<[f32; 2]> = COURTS.iter().map(|c| c.map(|v| v as f32)).collect();
    let tf = TelegraphFloor { centre: floor.centre.map(|v| v as f32), courts: &courts, r: COURT_R as f32, ks: None };
    // shortcut: no walkways (src/net/gate/gateBrain.js walkwayOf) reach the app yet; their strips draw once the relay rows them.
    pass.set(&gpu.device, &draws, &tf, &[], view_h)
}

/// A Delve site's floor (src/scenes/delve/delvePieces.js siteFloor): its heart in the scene, its one court about the
/// heart of radius `r`, and its marks in that frame (dfo-hosts delve_pieces siteShapes).
#[derive(Clone, Debug, PartialEq)]
pub struct DelveFloor {
    pub centre: [f64; 3],
    pub r: f64,
    pub marks: Vec<dfo_hosts::halls::delve_pieces::Mark>,
}

/// delvePieces.js `put`: a mark as the gate's pass draws it, in the weight style from the blow pool.
fn mark_draw(m: &dfo_hosts::halls::delve_pieces::Mark) -> TelegraphDraw {
    use dfo_hosts::events::gate_telegraph::{pool, style};
    let c = m.color.map(|v| v as f32);
    TelegraphDraw {
        kind: m.kind as u8,
        origin: [m.x as f32, m.z as f32],
        yaw: 0.0,
        r: m.r as f32,
        half_arc: 0.0,
        body: 0.0,
        end: [0.0, 0.0],
        half_w: 0.0,
        r0: m.r0 as f32,
        r1: m.r as f32,
        points: Vec::new(),
        n: 0.0,
        t: m.fill as f32,
        flash: 0.0,
        alpha: m.alpha as f32,
        color: c,
        edge: c,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: style::WEIGHT,
        since: m.since as f32,
        span: dfo_hosts::halls::delve_pieces::MARK_SPAN_S as f32,
        after: -1.0,
    }
}

/// delvePieces.js `draw`: each near site's marks over its own floor, in one pass (made on first use); answers how
/// many quads draw.
pub fn set_delve(
    pass: &mut Option<TelegraphPass>,
    gpu: &Gpu,
    format: wgpu::TextureFormat,
    frame_layout: &wgpu::BindGroupLayout,
    floors: &[DelveFloor],
    view_h: f32,
) -> usize {
    let pass = pass.get_or_insert_with(|| TelegraphPass::new(&gpu.device, format, frame_layout));
    pass.set(&gpu.device, &[], &TelegraphFloor { centre: [0.0; 3], courts: &[], r: 0.0, ks: None }, &[], view_h);
    let courts = [[0.0f32, 0.0]];
    for f in floors {
        let draws: Vec<TelegraphDraw> = f.marks.iter().map(mark_draw).collect();
        let tf = TelegraphFloor { centre: f.centre.map(|v| v as f32), courts: &courts, r: f.r as f32, ks: None };
        pass.add(&gpu.device, &draws, &tf, &[], view_h);
    }
    pass.drawn
}

/// A foe's wound-up blow in the world (ai/foeBlows.js's live map), `held` a phase the stage pins in place of the
/// clock's (a sample's), None the clock's.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneBlow {
    pub blow: dfo_actors::ai::foe_blows::Blow,
    pub held: Option<dfo_actors::ai::foe_blows::Phase>,
}

/// drawableBlows' range about the player, metres.
const BLOW_RANGE: f64 = 40.0;

/// ai/foeBlows.js drawableBlows over `blows` at `now` s near `feet`: each live one's mark, with the fog's floor near
/// the player. The brain's board drops the stale and keeps the shards; a scene's list is already its live ones.
pub fn foe_marks(blows: &[SceneBlow], now: f64, feet: [f64; 3]) -> Vec<dfo_render::foe_telegraph::FoeMark> {
    use dfo_render::foe_telegraph::{BlowKind, FoeMark, BLOW_COLOR, TELL_NEAR_FLOOR, TELL_NEAR_M};
    let f = |v: f64| v as f32;
    blows
        .iter()
        .filter_map(|sb| {
            let b = &sb.blow;
            let phase = sb.held.or_else(|| dfo_actors::ai::foe_blows::blow_phase(b, now))?;
            let kind = BlowKind::of(&b.kind)?;
            let d = (b.origin[0] - feet[0]).hypot(b.origin[2] - feet[2]);
            if d > BLOW_RANGE {
                return None;
            }
            Some(FoeMark {
                origin: b.origin.map(f),
                yaw: f(b.yaw),
                kind,
                ahead: b.ahead.map(f),
                t: f(phase.t),
                flash: f(phase.flash),
                cut: phase.cut.map_or(0.0, f),
                shatter: phase.shatter.map_or(0.0, f),
                windup: f(b.land - b.start),
                slope: b.slope.map_or([0.0; 2], |s| s.map(f)),
                color: b.color.map_or(BLOW_COLOR, |c| c.map(f)),
                iron: b.guard == "iron",
                near_floor: if f(d) <= TELL_NEAR_M { TELL_NEAR_FLOOR } else { 0.0 },
                own: None,
            })
        })
        .collect()
}

/// combat/techniques.js TECH_COLOR / TECH_BAD_COLOR: the player's mark, and one it cannot reach.
const TECH_COLOR: [f32; 3] = [0.35, 0.78, 1.0];
const TECH_BAD_COLOR: [f32; 3] = [0.95, 0.32, 0.3];

/// What the player's technique is doing (combat/techniques.js `_s.act`), as far as its marks read it: a Volley's
/// shafts falling on `point` for `until` s, or a swing that strikes all round from `feet` out to `reach`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TechAct {
    Rain { point: [f64; 3], radius: f64, t: f64, until: f64 },
    Swing { feet: [f64; 3], reach: f64, t: f64 },
}

/// A held aim: the technique, its target, and the feet of the foes the target may name.
pub type HeldAim<'a> =
    (&'a dfo_combat::technique::roster::Technique, &'a dfo_combat::technique::aim::AimTarget, &'a [Option<[f64; 3]>]);

/// combat/techniques.js techniqueMarks: the player's marks at `now` s, `aim` the held aim (the technique and its
/// target, with the foes' feet the target may name) and `act` the running one.
pub fn technique_marks(
    now: f64,
    aim: Option<HeldAim>,
    act: Option<TechAct>,
) -> Vec<dfo_render::foe_telegraph::FoeMark> {
    use dfo_combat::technique::roster::{Aim, Mech};
    use dfo_render::foe_telegraph::{BlowKind, FoeMark, OwnSize};
    let f = |v: f64| v as f32;
    let mark = |kind: BlowKind, origin: [f64; 3], yaw: f64, own: OwnSize, t: f64, flash: f64, ok: bool| FoeMark {
        origin: origin.map(f),
        yaw: f(yaw),
        kind,
        ahead: None,
        t: f(t),
        flash: f(flash),
        cut: 0.0,
        shatter: 0.0,
        windup: 1.0,
        slope: [0.0; 2],
        color: if ok { TECH_COLOR } else { TECH_BAD_COLOR },
        iron: false,
        near_floor: 0.6,
        own: Some(own),
    };
    let mut out = Vec::new();
    let pulse = 0.55 + 0.25 * (now * 6.0).sin();
    if let Some((tech, g, feet)) = aim {
        if let Some(l) = g.lane {
            let at = [l.from[0], l.y, l.from[1]];
            let (kind, own) = if tech.mech == Mech::Pierce {
                (BlowKind::Aimed, OwnSize::of(BlowKind::Aimed, 0.0, f(l.half_w), f(l.len), 0.0))
            } else {
                (BlowKind::Lunge, OwnSize::of(BlowKind::Lunge, f(l.len), f(l.half_w), 0.0, 0.0))
            };
            out.push(mark(kind, at, l.yaw, own, pulse, 0.0, g.ok));
        }
        if let Some(p) = g.point.filter(|_| matches!(tech.mech, Mech::Rain | Mech::Leap)) {
            let r = f(tech.radius.unwrap_or(0.0));
            out.push(mark(BlowKind::Leap, p, 0.0, OwnSize::of(BlowKind::Leap, 0.0, 0.0, 0.0, r), pulse, 0.0, g.ok));
        }
        let foe_feet = g.foe.and_then(|i| feet.get(i).copied().flatten());
        if let Some(p) = foe_feet.filter(|_| tech.aim == Some(Aim::Foe)) {
            out.push(mark(BlowKind::Leap, p, 0.0, OwnSize::of(BlowKind::Leap, 0.0, 0.0, 0.0, 0.9), pulse, 0.0, g.ok));
        }
    }
    match act {
        Some(TechAct::Rain { point, radius, t, until }) => {
            let own = OwnSize::of(BlowKind::Leap, 0.0, 0.0, 0.0, f(radius));
            let flash = if t > until - 0.25 { 1.0 } else { 0.0 };
            out.push(mark(BlowKind::Leap, point, 0.0, own, (t / until).min(1.0), flash, true));
        }
        Some(TechAct::Swing { feet, reach, t }) if t < 0.6 => {
            let own = OwnSize::of(BlowKind::Leap, 0.0, 0.0, 0.0, f(reach));
            out.push(mark(BlowKind::Leap, feet, 0.0, own, (t / 0.6).min(1.0), 0.0, true));
        }
        _ => {}
    }
    out
}

/// techniqueMarks over the runner's state: its held aim (its technique by id) and its swing (a blow all round, its
/// clock), with `rain` a Volley falling.
pub fn runner_marks(
    now: f64,
    run: &dfo_rulesn::technique_run::TechRunner<dfo_combat::technique::aim::AimTarget>,
    foes: &[Option<[f64; 3]>],
    rain: Option<TechAct>,
) -> Vec<dfo_render::foe_telegraph::FoeMark> {
    use dfo_combat::technique::blow::BlowArc;
    let aim = run.aim.as_ref().and_then(|a| {
        let tech = dfo_combat::technique::roster::technique_by_id(&a.hand.id)?;
        Some((tech, &a.target, foes))
    });
    let swing = run.swing.as_ref().and_then(|s| {
        let b = &s.blow;
        let feet = b.feet.filter(|_| b.arc == BlowArc::All && b.lane.is_none())?;
        Some(TechAct::Swing { feet, reach: b.reach, t: s.t })
    });
    let mut out = technique_marks(now, aim, swing);
    out.extend(technique_marks(now, None, rain));
    out
}

#[cfg(test)]
mod foe_tests {
    use super::*;

    #[test]
    fn a_delve_mark_draws_as_delvepieces_puts_it() {
        use dfo_hosts::halls::delve_pieces::{Mark, MarkKind};
        let m = Mark {
            kind: MarkKind::Ring,
            x: 1.0,
            z: -2.0,
            r: 3.0,
            r0: 2.5,
            color: [0.2, 0.4, 0.6],
            alpha: 0.8,
            fill: 0.5,
            since: 7.0,
        };
        let d = mark_draw(&m);
        assert_eq!((d.kind, d.origin, d.r, d.r0, d.r1), (4, [1.0, -2.0], 3.0, 2.5, 3.0));
        assert_eq!((d.t, d.alpha, d.court, d.after), (0.5, 0.8, 0, -1.0));
        assert_eq!(d.edge, d.color);
        assert_eq!(d.style, dfo_hosts::events::gate_telegraph::style::WEIGHT);
    }

    #[test]
    fn a_wound_up_blow_near_the_player_is_a_mark() {
        let b = dfo_actors::ai::foe_blows::make_blow("sweep", [0.0, 0.0, 3.0], 0.0, 10.0, None, "iron", None).unwrap();
        let far = dfo_actors::ai::foe_blows::make_blow("slam", [100.0, 0.0, 0.0], 0.0, 10.0, None, "poise", None);
        let list = vec![SceneBlow { blow: b, held: None }, SceneBlow { blow: far.unwrap(), held: None }];
        let m = foe_marks(&list, 10.2, [0.0; 3]);
        assert_eq!(m.len(), 1, "the far one is past the range");
        assert!(m[0].iron && m[0].near_floor > 0.0 && m[0].t > 0.0 && m[0].flash == 0.0);
        assert!(foe_marks(&list, 30.0, [0.0; 3]).is_empty(), "gone after its flash");
    }

    #[test]
    fn a_falling_volley_and_a_round_swing_are_the_players_marks() {
        let rain = TechAct::Rain { point: [1.0, 0.0, 2.0], radius: 4.0, t: 1.9, until: 2.0 };
        let m = technique_marks(0.0, None, Some(rain));
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].flash, m[0].own.unwrap().p), (1.0, [4.0, 0.0]), "its last quarter second flashes");
        assert!(technique_marks(0.0, None, Some(TechAct::Swing { feet: [0.0; 3], reach: 2.5, t: 0.7 })).is_empty());
        assert!(technique_marks(0.0, None, None).is_empty());
    }

    #[test]
    fn the_runners_round_swing_is_a_ring_at_the_feet() {
        use dfo_combat::technique::blow::{Blow, BlowArc};
        let mut run = dfo_rulesn::technique_run::TechRunner::default();
        let blow = Blow {
            id: "whirl".into(),
            mult: 1.0,
            wounded: 0.0,
            to_hit: 0.0,
            reach: 3.0,
            arc: BlowArc::All,
            single: false,
            lane: None,
            target: None,
            feet: Some([1.0, 0.0, 1.0]),
            yaw: 0.0,
        };
        run.begin_swing(blow, true);
        run.run_swing(0.3, false, false, Some([2.0, 0.0, 2.0]), None);
        let m = runner_marks(0.0, &run, &[], None);
        assert_eq!((m.len(), m[0].origin, m[0].own.unwrap().p), (1, [2.0, 0.0, 2.0], [3.0, 0.0]));
        assert!((m[0].t - 0.5).abs() < 1e-6);
    }
}
