//! A 2D canvas as the JS painters call it: every call recorded as an [`Op`] (so a painter's calls can be matched
//! against the JS's, call for call), and the list replayed into RGBA with tiny-skia. The recorder takes only the calls
//! the King's Gambit painters make; the replay is anti-aliased like a browser's, not bit for bit with any of them.

use serde_json::{json, Value};
use tiny_skia::{
    BlendMode, Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, StrokeDash,
    Transform,
};

/// One recorded call.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// A property set: `ctx.fillStyle = "#..."` (a string value).
    SetStr(&'static str, String),
    /// A property set: `ctx.lineWidth = 2` (a number).
    SetNum(&'static str, f64),
    /// A method with number arguments (none for `beginPath`, `fill`, `save` ..).
    Call(&'static str, Vec<f64>),
    /// `setLineDash([..])`.
    Dash(Vec<f64>),
}

impl Op {
    /// The JS recorder's shape: `["=fillStyle", v]`, `["fillRect", x, y, w, h]`, `["setLineDash", [a, b]]`.
    pub fn to_json(&self) -> Value {
        match self {
            Op::SetStr(k, v) => json!([format!("={k}"), v]),
            Op::SetNum(k, v) => json!([format!("={k}"), v]),
            Op::Call(k, a) => {
                let mut v = vec![json!(k)];
                v.extend(a.iter().map(|x| json!(x)));
                Value::Array(v)
            }
            Op::Dash(d) => json!(["setLineDash", d]),
        }
    }
}

/// A canvas 2D context that records what it is told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ctx {
    pub ops: Vec<Op>,
}

macro_rules! call {
    ($name:ident, $js:literal $(, $a:ident)*) => {
        pub fn $name(&mut self $(, $a: f64)*) {
            self.ops.push(Op::Call($js, vec![$($a),*]));
        }
    };
}

impl Ctx {
    pub fn new() -> Ctx {
        Ctx::default()
    }
    pub fn fill_style(&mut self, s: &str) {
        self.ops.push(Op::SetStr("fillStyle", s.to_string()));
    }
    pub fn stroke_style(&mut self, s: &str) {
        self.ops.push(Op::SetStr("strokeStyle", s.to_string()));
    }
    pub fn composite(&mut self, s: &str) {
        self.ops.push(Op::SetStr("globalCompositeOperation", s.to_string()));
    }
    pub fn line_width(&mut self, w: f64) {
        self.ops.push(Op::SetNum("lineWidth", w));
    }
    pub fn global_alpha(&mut self, a: f64) {
        self.ops.push(Op::SetNum("globalAlpha", a));
    }
    pub fn set_line_dash(&mut self, d: &[f64]) {
        self.ops.push(Op::Dash(d.to_vec()));
    }
    call!(fill_rect, "fillRect", x, y, w, h);
    call!(stroke_rect, "strokeRect", x, y, w, h);
    call!(clear_rect, "clearRect", x, y, w, h);
    call!(rect, "rect", x, y, w, h);
    call!(move_to, "moveTo", x, y);
    call!(line_to, "lineTo", x, y);
    call!(quad_to, "quadraticCurveTo", cx, cy, x, y);
    call!(arc, "arc", x, y, r, a0, a1);
    call!(translate, "translate", x, y);
    call!(rotate, "rotate", a);
    call!(begin_path, "beginPath");
    call!(close_path, "closePath");
    call!(fill, "fill");
    call!(stroke, "stroke");
    call!(save, "save");
    call!(restore, "restore");

    /// The calls as the JS recorder writes them.
    pub fn to_json(&self) -> Value {
        Value::Array(self.ops.iter().map(Op::to_json).collect())
    }

    /// The calls replayed on a clear `w` x `h` canvas: straight RGBA, top row first (getImageData's order).
    pub fn raster(&self, w: u32, h: u32) -> Vec<u8> {
        let Some(mut pix) = Pixmap::new(w.max(1), h.max(1)) else { return Vec::new() };
        replay(&self.ops, &mut pix);
        pix.pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect()
    }
}

/// A CSS colour as the painters write one: `#rrggbb` or `rgb(r,g,b)`; black for anything else.
pub fn css_rgb(s: &str) -> [u8; 3] {
    if let Some(h) = s.strip_prefix('#') {
        if h.len() == 6 {
            if let Ok(v) = u32::from_str_radix(h, 16) {
                return [(v >> 16) as u8, (v >> 8) as u8, v as u8];
            }
        }
    }
    if let Some(body) = s.strip_prefix("rgb(").and_then(|b| b.strip_suffix(')')) {
        let v: Vec<u8> = body.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).map(|x| x as u8).collect();
        if v.len() == 3 {
            return [v[0], v[1], v[2]];
        }
    }
    [0, 0, 0]
}

#[derive(Clone)]
struct State {
    fill: [u8; 3],
    stroke: [u8; 3],
    width: f64,
    alpha: f64,
    blend: BlendMode,
    dash: Vec<f64>,
    tf: Transform,
}

enum Seg {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Circle(f32, f32, f32),
    Rect(f32, f32, f32, f32),
    Close,
}

fn build(segs: &[Seg]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for s in segs {
        match *s {
            Seg::Move(x, y) => pb.move_to(x, y),
            Seg::Line(x, y) => pb.line_to(x, y),
            Seg::Quad(a, b, x, y) => pb.quad_to(a, b, x, y),
            Seg::Circle(x, y, r) => pb.push_circle(x, y, r),
            Seg::Rect(x, y, w, h) => {
                if let Some(r) = Rect::from_xywh(x, y, w, h) {
                    pb.push_rect(r)
                }
            }
            Seg::Close => pb.close(),
        }
    }
    pb.finish()
}

fn paint_of(rgb: [u8; 3], s: &State) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], (s.alpha.clamp(0.0, 1.0) * 255.0).round() as u8));
    p.blend_mode = s.blend;
    p.anti_alias = true;
    p
}

fn stroke_of(s: &State) -> Stroke {
    let mut st =
        Stroke { width: s.width as f32, line_cap: LineCap::Butt, line_join: LineJoin::Miter, ..Stroke::default() };
    if !s.dash.is_empty() {
        st.dash = StrokeDash::new(s.dash.iter().map(|&d| d as f32).collect(), 0.0);
    }
    st
}

fn replay(ops: &[Op], pix: &mut Pixmap) {
    let mut s = State {
        fill: [0, 0, 0],
        stroke: [0, 0, 0],
        width: 1.0,
        alpha: 1.0,
        blend: BlendMode::SourceOver,
        dash: Vec::new(),
        tf: Transform::identity(),
    };
    let mut stack: Vec<State> = Vec::new();
    let mut path: Vec<Seg> = Vec::new();
    for op in ops {
        match op {
            Op::SetStr("fillStyle", v) => s.fill = css_rgb(v),
            Op::SetStr("strokeStyle", v) => s.stroke = css_rgb(v),
            Op::SetStr("globalCompositeOperation", v) => {
                s.blend = if v == "source-atop" { BlendMode::SourceAtop } else { BlendMode::SourceOver }
            }
            Op::SetStr(..) => {}
            Op::SetNum("lineWidth", v) => s.width = *v,
            Op::SetNum("globalAlpha", v) => s.alpha = *v,
            Op::SetNum(..) => {}
            Op::Dash(d) => s.dash = d.clone(),
            Op::Call(k, a) => {
                let f = |i: usize| a[i] as f32;
                match *k {
                    "fillRect" | "clearRect" | "strokeRect" => {
                        let Some(r) = Rect::from_xywh(f(0), f(1), f(2), f(3)) else { continue };
                        let p = PathBuilder::from_rect(r);
                        if *k == "strokeRect" {
                            pix.stroke_path(&p, &paint_of(s.stroke, &s), &stroke_of(&s), s.tf, None);
                        } else if *k == "fillRect" {
                            pix.fill_path(&p, &paint_of(s.fill, &s), FillRule::Winding, s.tf, None);
                        } else {
                            let mut c = paint_of([0, 0, 0], &s);
                            c.blend_mode = BlendMode::Clear;
                            pix.fill_path(&p, &c, FillRule::Winding, s.tf, None);
                        }
                    }
                    "beginPath" => path.clear(),
                    "moveTo" => {
                        path.push(Seg::Move(f(0), f(1)));
                    }
                    "lineTo" => {
                        if path.is_empty() {
                            path.push(Seg::Move(f(0), f(1)));
                        } else {
                            path.push(Seg::Line(f(0), f(1)));
                        }
                    }
                    "quadraticCurveTo" => {
                        if path.is_empty() {
                            path.push(Seg::Move(f(0), f(1)));
                        }
                        path.push(Seg::Quad(f(0), f(1), f(2), f(3)));
                    }
                    "rect" => path.push(Seg::Rect(f(0), f(1), f(2), f(3))),
                    "closePath" => path.push(Seg::Close),
                    "arc" => {
                        let (x, y, r, a0, a1) = (a[0], a[1], a[2], a[3], a[4]);
                        if a1 - a0 >= std::f64::consts::TAU - 1e-9 {
                            path.push(Seg::Circle(x as f32, y as f32, r as f32));
                        } else {
                            // shortcut: a part arc is 32 chords; no painter here draws one yet.
                            for i in 0..=32 {
                                let t = a0 + (a1 - a0) * i as f64 / 32.0;
                                let p = ((x + t.cos() * r) as f32, (y + t.sin() * r) as f32);
                                path.push(if i == 0 && path.is_empty() {
                                    Seg::Move(p.0, p.1)
                                } else {
                                    Seg::Line(p.0, p.1)
                                });
                            }
                        }
                    }
                    "fill" => {
                        if let Some(p) = build(&path) {
                            pix.fill_path(&p, &paint_of(s.fill, &s), FillRule::Winding, s.tf, None);
                        }
                    }
                    "stroke" => {
                        if let Some(p) = build(&path) {
                            pix.stroke_path(&p, &paint_of(s.stroke, &s), &stroke_of(&s), s.tf, None);
                        }
                    }
                    "save" => stack.push(s.clone()),
                    "restore" => {
                        if let Some(t) = stack.pop() {
                            s = t;
                        }
                    }
                    "translate" => s.tf = s.tf.pre_translate(f(0), f(1)),
                    "rotate" => s.tf = s.tf.pre_concat(Transform::from_rotate(a[0].to_degrees() as f32)),
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_parse_both_ways() {
        assert_eq!(css_rgb("#e9e4d9"), [0xe9, 0xe4, 0xd9]);
        assert_eq!(css_rgb("rgb(69,74,77)"), [69, 74, 77]);
        assert_eq!(css_rgb("red"), [0, 0, 0]);
    }

    #[test]
    fn a_rect_lands_where_translated_and_a_clear_clears() {
        let mut c = Ctx::new();
        c.save();
        c.translate(4.0, 2.0);
        c.fill_style("#ff0000");
        c.fill_rect(0.0, 0.0, 2.0, 2.0);
        c.restore();
        c.fill_rect(0.0, 0.0, 1.0, 1.0);
        c.clear_rect(0.0, 0.0, 1.0, 1.0);
        let px = c.raster(8, 8);
        let at = |x: usize, y: usize| &px[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4];
        assert_eq!(at(5, 3), [255, 0, 0, 255]);
        assert_eq!(at(0, 0)[3], 0);
        assert_eq!(at(2, 2)[3], 0);
        assert_eq!(c.to_json()[0], json!(["save"]));
        assert_eq!(c.to_json()[2], json!(["=fillStyle", "#ff0000"]));
    }

    #[test]
    fn source_atop_keeps_the_shape() {
        let mut c = Ctx::new();
        c.fill_style("#000000");
        c.fill_rect(0.0, 0.0, 2.0, 4.0);
        c.composite("source-atop");
        c.fill_style("#ffffff");
        c.fill_rect(0.0, 0.0, 4.0, 4.0);
        let px = c.raster(4, 4);
        assert_eq!(&px[0..4], [255, 255, 255, 255]);
        assert_eq!(px[3 * 4 + 3], 0);
    }
}
