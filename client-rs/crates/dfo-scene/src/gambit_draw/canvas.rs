//! A 2D canvas as the JS painters call it: every call recorded as an [`Op`] (so a painter's calls can be matched
//! against the JS's, call for call), and the list replayed into RGBA with tiny-skia. The recorder takes the calls the
//! King's Gambit painters and the card faces (crate::card_faces) make; the replay is anti-aliased like a browser's, not
//! bit for bit with any of them. Points are taken through the transform when they are added, as a canvas takes them,
//! so a path may run across save and restore (an oval traced under a scale).

use serde_json::{json, Value};
use tiny_skia::{
    BlendMode, Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Point, Rect, Stroke,
    StrokeDash, Transform,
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
    /// A method whose first argument is a string: `fill("evenodd")`, `fillText("A", x, y)`.
    CallStr(&'static str, String, Vec<f64>),
    /// A method whose last argument is a flag: `arc(x, y, r, a0, a1, true)`.
    CallFlag(&'static str, Vec<f64>, bool),
}

impl Op {
    /// The JS recorder's shape: `["=fillStyle", v]`, `["fillRect", x, y, w, h]`, `["setLineDash", [a, b]]`.
    pub fn to_json(&self) -> Value {
        let nums = |k: &str, a: &[f64]| {
            let mut v = vec![json!(k)];
            v.extend(a.iter().map(|x| json!(x)));
            v
        };
        match self {
            Op::SetStr(k, v) => json!([format!("={k}"), v]),
            Op::SetNum(k, v) => json!([format!("={k}"), v]),
            Op::Call(k, a) => Value::Array(nums(k, a)),
            Op::Dash(d) => json!(["setLineDash", d]),
            Op::CallStr(k, s, a) => {
                let mut v = vec![json!(k), json!(s)];
                v.extend(a.iter().map(|x| json!(x)));
                Value::Array(v)
            }
            Op::CallFlag(k, a, b) => {
                let mut v = nums(k, a);
                v.push(json!(b));
                Value::Array(v)
            }
        }
    }
}

/// How wide `text` is in `font` (a CSS font: `bold 12px Georgia, serif`), the canvas's measureText.
pub type Measure = fn(font: &str, text: &str) -> f64;

/// The px size a CSS font names (`bold 7.6px Georgia, serif` is 7.6); 10, the canvas's default, when none.
pub fn font_px(font: &str) -> f64 {
    let Some(i) = font.find("px") else { return 10.0 };
    let head = &font[..i];
    head.rsplit(' ').next().and_then(|t| t.parse().ok()).unwrap_or(10.0)
}

/// Half an em to a letter (a JS string's length, UTF-16 units): the deterministic measure the conformance fixtures
/// give the JS recorder, for a test's [`Ctx::with_measure`].
pub fn half_em(font: &str, text: &str) -> f64 {
    0.5 * font_px(font) * text.encode_utf16().count() as f64
}

/// A canvas 2D context that records what it is told.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub ops: Vec<Op>,
    font: String,
    measure: Measure,
}

/// Two contexts are equal when they were told the same (the measure is not compared).
impl PartialEq for Ctx {
    fn eq(&self, o: &Ctx) -> bool {
        self.ops == o.ops && self.font == o.font
    }
}

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx { ops: Vec::new(), font: "10px sans-serif".to_string(), measure: super::text::measure }
    }
}

macro_rules! call {
    ($name:ident, $js:literal $(, $a:ident)*) => {
        pub fn $name(&mut self $(, $a: f64)*) {
            self.ops.push(Op::Call($js, vec![$($a),*]));
        }
    };
}

macro_rules! set_str {
    ($name:ident, $js:literal) => {
        pub fn $name(&mut self, s: &str) {
            self.ops.push(Op::SetStr($js, s.to_string()));
        }
    };
}

impl Ctx {
    pub fn new() -> Ctx {
        Ctx::default()
    }
    /// A context whose measureText is `m`.
    pub fn with_measure(m: Measure) -> Ctx {
        Ctx { measure: m, ..Ctx::default() }
    }
    set_str!(fill_style, "fillStyle");
    set_str!(stroke_style, "strokeStyle");
    set_str!(composite, "globalCompositeOperation");
    set_str!(text_align, "textAlign");
    set_str!(text_baseline, "textBaseline");
    set_str!(line_cap, "lineCap");
    set_str!(line_join, "lineJoin");
    /// `ctx.font = s`; later measures read it.
    pub fn font(&mut self, s: &str) {
        self.font = s.to_string();
        self.ops.push(Op::SetStr("font", s.to_string()));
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
    /// `ellipse(x, y, rx, ry, rotation, a0, a1)`, the canvas's own argument list.
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, a0: f64, a1: f64) {
        self.ops.push(Op::Call("ellipse", vec![x, y, rx, ry, rot, a0, a1]));
    }
    call!(translate, "translate", x, y);
    call!(scale, "scale", x, y);
    call!(rotate, "rotate", a);
    call!(begin_path, "beginPath");
    call!(close_path, "closePath");
    call!(fill, "fill");
    call!(stroke, "stroke");
    call!(clip, "clip");
    call!(save, "save");
    call!(restore, "restore");
    /// `arc(x, y, r, a0, a1, anticlockwise)`: the flag written out, as a caller that passes it writes it.
    pub fn arc_dir(&mut self, x: f64, y: f64, r: f64, a0: f64, a1: f64, anticlockwise: bool) {
        self.ops.push(Op::CallFlag("arc", vec![x, y, r, a0, a1], anticlockwise));
    }
    /// `fill(rule)`: `nonzero` or `evenodd`.
    pub fn fill_rule(&mut self, rule: &str) {
        self.ops.push(Op::CallStr("fill", rule.to_string(), Vec::new()));
    }
    /// `fillText(text, x, y)`.
    pub fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        self.ops.push(Op::CallStr("fillText", text.to_string(), vec![x, y]));
    }
    /// `fillText(text, x, y, maxWidth)`.
    pub fn fill_text_max(&mut self, text: &str, x: f64, y: f64, max_w: f64) {
        self.ops.push(Op::CallStr("fillText", text.to_string(), vec![x, y, max_w]));
    }
    /// `measureText(text).width` at the font now set. Not a recorded call: the JS recorder hands it back unrecorded.
    pub fn measure_text(&self, text: &str) -> f64 {
        (self.measure)(&self.font, text)
    }

    /// The calls as the JS recorder writes them.
    pub fn to_json(&self) -> Value {
        Value::Array(self.ops.iter().map(Op::to_json).collect())
    }

    /// The calls replayed on a clear `w` x `h` canvas: straight RGBA, top row first (getImageData's order). Words are
    /// drawn in the vendored Liberation Serif (super::text).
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
    let (c, _) = css_rgba(s);
    c
}

/// A CSS colour and its alpha: `#rrggbb`, `rgb(r,g,b)` or `rgba(r,g,b,a)`; opaque black for anything else.
pub fn css_rgba(s: &str) -> ([u8; 3], f64) {
    if let Some(h) = s.strip_prefix('#') {
        if h.len() == 6 {
            if let Ok(v) = u32::from_str_radix(h, 16) {
                return ([(v >> 16) as u8, (v >> 8) as u8, v as u8], 1.0);
            }
        }
    }
    let body = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb(")).and_then(|b| b.strip_suffix(')'));
    if let Some(body) = body {
        let v: Vec<f64> = body.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).collect();
        if v.len() == 3 || v.len() == 4 {
            let a = v.get(3).copied().unwrap_or(1.0);
            return ([v[0] as u8, v[1] as u8, v[2] as u8], a);
        }
    }
    ([0, 0, 0], 1.0)
}

#[derive(Clone)]
struct State {
    fill: ([u8; 3], f64),
    stroke: ([u8; 3], f64),
    width: f64,
    alpha: f64,
    blend: BlendMode,
    dash: Vec<f64>,
    cap: LineCap,
    join: LineJoin,
    tf: Transform,
    clip: Option<Mask>,
    font: String,
    align: String,
    baseline: String,
}

/// The path being traced, in device pixels (each point through the transform of its moment).
#[derive(Default)]
struct Trace {
    pb: Option<PathBuilder>,
    open: bool,
    start: (f32, f32),
}

impl Trace {
    fn builder(&mut self) -> &mut PathBuilder {
        self.pb.get_or_insert_with(PathBuilder::new)
    }
    fn move_to(&mut self, p: (f32, f32)) {
        self.builder().move_to(p.0, p.1);
        self.open = true;
        self.start = p;
    }
    fn line_to(&mut self, p: (f32, f32)) {
        if self.open {
            self.builder().line_to(p.0, p.1);
        } else {
            self.move_to(p);
        }
    }
    fn close(&mut self) {
        if self.open {
            self.builder().close();
            let s = self.start;
            self.builder().move_to(s.0, s.1);
        }
    }
    fn finish(&self) -> Option<Path> {
        self.pb.clone()?.finish()
    }
}

fn map(tf: &Transform, x: f64, y: f64) -> (f32, f32) {
    let mut p = [Point::from_xy(x as f32, y as f32)];
    tf.map_points(&mut p);
    (p[0].x, p[0].y)
}

/// The sweep the canvas draws from `a0` to `a1`: clockwise in (0, 2pi], anticlockwise in [-2pi, 0).
fn sweep(a0: f64, a1: f64, ccw: bool) -> f64 {
    use std::f64::consts::TAU;
    if !ccw {
        if a1 - a0 >= TAU {
            return TAU;
        }
        let s = (a1 - a0).rem_euclid(TAU);
        if s == 0.0 && a1 != a0 {
            TAU
        } else {
            s
        }
    } else {
        if a0 - a1 >= TAU {
            return -TAU;
        }
        let s = (a0 - a1).rem_euclid(TAU);
        if s == 0.0 && a1 != a0 {
            -TAU
        } else {
            -s
        }
    }
}

/// An ellipse's arc as short chords, the transform taken at each point (a line from the pen to its start).
#[allow(clippy::too_many_arguments)]
fn trace_arc(t: &mut Trace, tf: &Transform, x: f64, y: f64, rx: f64, ry: f64, rot: f64, a0: f64, a1: f64, ccw: bool) {
    let sw = sweep(a0, a1, ccw);
    let n = ((sw.abs() / std::f64::consts::TAU) * 96.0).ceil().max(1.0) as usize;
    let (cr, sr) = (rot.cos(), rot.sin());
    for i in 0..=n {
        let a = a0 + sw * i as f64 / n as f64;
        let (ex, ey) = (a.cos() * rx, a.sin() * ry);
        let p = map(tf, x + ex * cr - ey * sr, y + ex * sr + ey * cr);
        t.line_to(p);
    }
}

fn paint_of((rgb, a): ([u8; 3], f64), s: &State) -> Paint<'static> {
    let mut p = Paint::default();
    let alpha = (s.alpha * a).clamp(0.0, 1.0);
    p.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], (alpha * 255.0).round() as u8));
    p.blend_mode = s.blend;
    p.anti_alias = true;
    p
}

fn stroke_of(s: &State) -> Stroke {
    let mut st = Stroke { width: s.width as f32, line_cap: s.cap, line_join: s.join, ..Stroke::default() };
    if !s.dash.is_empty() {
        st.dash = StrokeDash::new(s.dash.iter().map(|&d| d as f32).collect(), 0.0);
    }
    st
}

/// Stroke a device-space path in user space: back through the transform, then stroked under it (the pen's width
/// scales with the transform, as a canvas's does).
fn stroke_device(pix: &mut Pixmap, p: &Path, paint: &Paint, s: &State) {
    let Some(inv) = s.tf.invert() else { return };
    if let Some(user) = p.clone().transform(inv) {
        pix.stroke_path(&user, paint, &stroke_of(s), s.tf, s.clip.as_ref());
    }
}

fn replay(ops: &[Op], pix: &mut Pixmap) {
    let mut s = State {
        fill: ([0, 0, 0], 1.0),
        stroke: ([0, 0, 0], 1.0),
        width: 1.0,
        alpha: 1.0,
        blend: BlendMode::SourceOver,
        dash: Vec::new(),
        cap: LineCap::Butt,
        join: LineJoin::Miter,
        tf: Transform::identity(),
        clip: None,
        font: "10px sans-serif".to_string(),
        align: "start".to_string(),
        baseline: "alphabetic".to_string(),
    };
    let mut stack: Vec<State> = Vec::new();
    let mut path = Trace::default();
    let fill_path = |pix: &mut Pixmap, path: &Trace, s: &State, rule: FillRule| {
        if let Some(p) = path.finish() {
            pix.fill_path(&p, &paint_of(s.fill, s), rule, Transform::identity(), s.clip.as_ref());
        }
    };
    for op in ops {
        match op {
            Op::SetStr("fillStyle", v) => s.fill = css_rgba(v),
            Op::SetStr("strokeStyle", v) => s.stroke = css_rgba(v),
            Op::SetStr("globalCompositeOperation", v) => {
                s.blend = if v == "source-atop" { BlendMode::SourceAtop } else { BlendMode::SourceOver }
            }
            Op::SetStr("lineCap", v) => {
                s.cap = match v.as_str() {
                    "round" => LineCap::Round,
                    "square" => LineCap::Square,
                    _ => LineCap::Butt,
                }
            }
            Op::SetStr("lineJoin", v) => {
                s.join = match v.as_str() {
                    "round" => LineJoin::Round,
                    "bevel" => LineJoin::Bevel,
                    _ => LineJoin::Miter,
                }
            }
            Op::SetStr("font", v) => s.font = v.clone(),
            Op::SetStr("textAlign", v) => s.align = v.clone(),
            Op::SetStr("textBaseline", v) => s.baseline = v.clone(),
            Op::SetStr(..) => {}
            Op::SetNum("lineWidth", v) => s.width = *v,
            Op::SetNum("globalAlpha", v) => s.alpha = *v,
            Op::SetNum(..) => {}
            Op::Dash(d) => s.dash = d.clone(),
            Op::CallStr("fill", rule, _) => {
                let r = if rule == "evenodd" { FillRule::EvenOdd } else { FillRule::Winding };
                fill_path(pix, &path, &s, r);
            }
            Op::CallStr("fillText", text, a) if a.len() >= 2 => {
                if let Some(p) =
                    super::text::text_path(&s.font, text, a[0], a[1], &s.align, &s.baseline, a.get(2).copied())
                {
                    pix.fill_path(&p, &paint_of(s.fill, &s), FillRule::Winding, s.tf, s.clip.as_ref());
                }
            }
            Op::CallStr(..) => {}
            Op::CallFlag("arc", a, ccw) => trace_arc(&mut path, &s.tf, a[0], a[1], a[2], a[2], 0.0, a[3], a[4], *ccw),
            Op::CallFlag(..) => {}
            Op::Call(k, a) => {
                let f = |i: usize| a[i] as f32;
                match *k {
                    "fillRect" | "clearRect" | "strokeRect" => {
                        let Some(r) = Rect::from_xywh(f(0), f(1), f(2), f(3)) else { continue };
                        let p = PathBuilder::from_rect(r);
                        if *k == "strokeRect" {
                            pix.stroke_path(&p, &paint_of(s.stroke, &s), &stroke_of(&s), s.tf, s.clip.as_ref());
                        } else if *k == "fillRect" {
                            pix.fill_path(&p, &paint_of(s.fill, &s), FillRule::Winding, s.tf, s.clip.as_ref());
                        } else {
                            let mut c = paint_of(([0, 0, 0], 1.0), &s);
                            c.blend_mode = BlendMode::Clear;
                            pix.fill_path(&p, &c, FillRule::Winding, s.tf, s.clip.as_ref());
                        }
                    }
                    "beginPath" => path = Trace::default(),
                    "moveTo" => path.move_to(map(&s.tf, a[0], a[1])),
                    "lineTo" => path.line_to(map(&s.tf, a[0], a[1])),
                    "quadraticCurveTo" => {
                        let (c, p) = (map(&s.tf, a[0], a[1]), map(&s.tf, a[2], a[3]));
                        if !path.open {
                            path.move_to(c);
                        }
                        path.builder().quad_to(c.0, c.1, p.0, p.1);
                    }
                    "rect" => {
                        path.move_to(map(&s.tf, a[0], a[1]));
                        path.line_to(map(&s.tf, a[0] + a[2], a[1]));
                        path.line_to(map(&s.tf, a[0] + a[2], a[1] + a[3]));
                        path.line_to(map(&s.tf, a[0], a[1] + a[3]));
                        path.close();
                    }
                    "closePath" => path.close(),
                    "arc" => trace_arc(&mut path, &s.tf, a[0], a[1], a[2], a[2], 0.0, a[3], a[4], false),
                    "ellipse" => trace_arc(&mut path, &s.tf, a[0], a[1], a[2], a[3], a[4], a[5], a[6], false),
                    "fill" => fill_path(pix, &path, &s, FillRule::Winding),
                    "stroke" => {
                        if let Some(p) = path.finish() {
                            stroke_device(pix, &p, &paint_of(s.stroke, &s), &s);
                        }
                    }
                    "clip" => {
                        if let Some(p) = path.finish() {
                            match s.clip.as_mut() {
                                Some(m) => m.intersect_path(&p, FillRule::Winding, true, Transform::identity()),
                                None => {
                                    if let Some(mut m) = Mask::new(pix.width(), pix.height()) {
                                        m.fill_path(&p, FillRule::Winding, true, Transform::identity());
                                        s.clip = Some(m);
                                    }
                                }
                            }
                        }
                    }
                    "save" => stack.push(s.clone()),
                    "restore" => {
                        if let Some(t) = stack.pop() {
                            s = t;
                        }
                    }
                    "translate" => s.tf = s.tf.pre_translate(f(0), f(1)),
                    "scale" => s.tf = s.tf.pre_scale(f(0), f(1)),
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
