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
