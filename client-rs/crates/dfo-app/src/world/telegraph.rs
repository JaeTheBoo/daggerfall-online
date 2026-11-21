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
            })
        })
        .collect()
}

#[cfg(test)]
mod foe_tests {
    use super::*;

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
}
