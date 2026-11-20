//! A small SVG renderer for the icons' still drawings: the subset `src/ui/profileIcons.js` lays out (paths with
//! M/L/H/V/C/S/Q/T/A/Z, circles, ellipses, rects, groups with translate/rotate/scale/matrix, linear and radial
//! gradients in bounding-box units, clip paths, `feGaussianBlur` filters, opacities, caps, joins and dashes), drawn
//! with tiny-skia.

use std::collections::HashMap;

use dfo_ui::image::UiImage;
use serde_json::Value;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

use crate::grimoire::dress::css_rgba;

/// One element: `[tag, attrs, kids]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub tag: String,
    pub attrs: HashMap<String, String>,
    pub kids: Vec<Node>,
}

impl Node {
    /// From the exported `[tag, {attrs}, [kids]]`.
    pub fn from_json(v: &Value) -> Option<Node> {
        let a = v.as_array()?;
        let tag = a.first()?.as_str()?.to_string();
        let attrs = a
            .get(1)
            .and_then(Value::as_object)
            .map(|o| {
                o.iter().map(|(k, v)| (k.clone(), v.as_str().map_or_else(|| v.to_string(), str::to_string))).collect()
            })
            .unwrap_or_default();
        let kids = a.get(2).and_then(Value::as_array).map(|k| k.iter().filter_map(Node::from_json).collect());
        Some(Node { tag, attrs, kids: kids.unwrap_or_default() })
    }

    fn get(&self, k: &str) -> Option<&str> {
        self.attrs.get(k).map(String::as_str)
    }

    fn num(&self, k: &str, def: f32) -> f32 {
        self.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(def)
    }
}

fn collect_ids<'a>(n: &'a Node, ids: &mut HashMap<String, &'a Node>) {
    if let Some(id) = n.get("id") {
        ids.insert(id.to_string(), n);
    }
    n.kids.iter().for_each(|k| collect_ids(k, ids));
}

fn url_id(v: &str) -> Option<&str> {
    v.trim().strip_prefix("url(#")?.strip_suffix(')')
}

/// Numbers in an attribute (`1.2-3e1,4` reads as 1.2, -30, 4).
fn numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() || c == b'-' || c == b'+' || c == b'.' {
            let start = i;
            i += 1;
            let mut dot = c == b'.';
            while i < b.len() {
                let d = b[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == b'.' && !dot {
                    dot = true;
                    i += 1;
                } else if (d == b'e' || d == b'E') && i + 1 < b.len() {
                    i += 1;
                    if b[i] == b'-' || b[i] == b'+' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            if let Ok(v) = s[start..i].parse() {
                out.push(v);
            }
        } else {
            i += 1;
        }
    }
    out
}

/// A `transform` attribute.
pub fn parse_transform(s: &str) -> Transform {
    let mut ts = Transform::identity();
    for part in s.split(')') {
        let Some((name, args)) = part.split_once('(') else { continue };
        let v = numbers(args);
        let t = match (name.trim().trim_start_matches(',').trim(), v.as_slice()) {
            ("translate", [x]) => Transform::from_translate(*x, 0.0),
            ("translate", [x, y, ..]) => Transform::from_translate(*x, *y),
            ("rotate", [a]) => Transform::from_rotate(*a),
            ("rotate", [a, cx, cy, ..]) => Transform::from_rotate_at(*a, *cx, *cy),
            ("scale", [s]) => Transform::from_scale(*s, *s),
            ("scale", [sx, sy, ..]) => Transform::from_scale(*sx, *sy),
            ("matrix", [a, b, c, d, e, f, ..]) => Transform::from_row(*a, *b, *c, *d, *e, *f),
            _ => continue,
        };
        ts = ts.pre_concat(t);
    }
    ts
}

/// The endpoint arc as cubics (the SVG implementation notes, F.6).
#[allow(clippy::too_many_arguments)]
fn arc_to(
    pb: &mut PathBuilder,
    x1: f32,
    y1: f32,
    rx: f32,
    ry: f32,
    phi: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    let (mut rx, mut ry) = (rx.abs() as f64, ry.abs() as f64);
    if rx == 0.0 || ry == 0.0 || (x1 == x2 && y1 == y2) {
        pb.line_to(x2, y2);
        return;
    }
    let (x1, y1, x2, y2) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);
    let (s, c) = (phi as f64).to_radians().sin_cos();
    let (dx, dy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
    let (x1p, y1p) = (c * dx + s * dy, -s * dx + c * dy);
    let lambda = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = (rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p).max(0.0);
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut k = (num / den).sqrt();
    if large == sweep {
        k = -k;
    }
    let (cxp, cyp) = (k * rx * y1p / ry, -k * ry * x1p / rx);
    let (cx, cy) = (c * cxp - s * cyp + (x1 + x2) / 2.0, s * cxp + c * cyp + (y1 + y2) / 2.0);
    let ang = |ux: f64, uy: f64, vx: f64, vy: f64| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let t1 = ang(1.0, 0.0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dt = ang((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
    if !sweep && dt > 0.0 {
        dt -= std::f64::consts::TAU;
    } else if sweep && dt < 0.0 {
        dt += std::f64::consts::TAU;
    }
    let n = (dt.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = dt / n as f64;
    let alpha = 4.0 / 3.0 * (step / 4.0).tan();
    let pt = |t: f64| {
        let (st, ct) = t.sin_cos();
        let (ex, ey) = (rx * ct, ry * st);
        ((c * ex - s * ey + cx), (s * ex + c * ey + cy), (-rx * st), (ry * ct))
    };
    let mut t = t1;
    for _ in 0..n {
        let (ax, ay, adx, ady) = pt(t);
        let (bx, by, bdx, bdy) = pt(t + step);
        let d1 = (c * adx - s * ady, s * adx + c * ady);
        let d2 = (c * bdx - s * bdy, s * bdx + c * bdy);
        pb.cubic_to(
            (ax + alpha * d1.0) as f32,
            (ay + alpha * d1.1) as f32,
            (bx - alpha * d2.0) as f32,
            (by - alpha * d2.1) as f32,
            bx as f32,
            by as f32,
        );
        t += step;
    }
}

/// A path's `d`.
pub fn parse_path(d: &str) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let (mut cx, mut cy, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32);
    let mut last_ctrl: Option<(f32, f32, char)> = None;
    let mut cmds: Vec<(char, Vec<f32>)> = Vec::new();
    let mut cur: Option<(char, String)> = None;
    for ch in d.chars() {
        if ch.is_ascii_alphabetic() && ch != 'e' && ch != 'E' {
            if let Some((c, a)) = cur.take() {
                cmds.push((c, numbers(&a)));
            }
            cur = Some((ch, String::new()));
        } else if let Some((_, a)) = cur.as_mut() {
            a.push(ch);
        }
    }
    if let Some((c, a)) = cur {
        cmds.push((c, numbers(&a)));
    }
    for (cmd, args) in cmds {
        let rel = cmd.is_ascii_lowercase();
        let up = cmd.to_ascii_uppercase();
        let arity = match up {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            'A' => 7,
            _ => 0,
        };
        if arity == 0 {
            pb.close();
            cx = sx;
            cy = sy;
            last_ctrl = None;
            continue;
        }
        for (i, a) in args.chunks_exact(arity).enumerate() {
            let (ox, oy) = if rel { (cx, cy) } else { (0.0, 0.0) };
            match up {
                'M' if i == 0 => {
                    cx = a[0] + ox;
                    cy = a[1] + oy;
                    pb.move_to(cx, cy);
                    sx = cx;
                    sy = cy;
                    last_ctrl = None;
                }
                'M' | 'L' => {
                    cx = a[0] + ox;
                    cy = a[1] + oy;
                    pb.line_to(cx, cy);
                    last_ctrl = None;
                }
                'H' => {
                    cx = a[0] + if rel { cx } else { 0.0 };
                    pb.line_to(cx, cy);
                    last_ctrl = None;
                }
                'V' => {
                    cy = a[0] + if rel { cy } else { 0.0 };
                    pb.line_to(cx, cy);
                    last_ctrl = None;
                }
                'C' | 'S' => {
                    let (x1, y1, rest) = if up == 'C' {
                        (a[0] + ox, a[1] + oy, &a[2..])
                    } else {
                        let (rx, ry) = match last_ctrl {
                            Some((px, py, 'C')) => (2.0 * cx - px, 2.0 * cy - py),
                            _ => (cx, cy),
                        };
                        (rx, ry, a)
                    };
                    let (x2, y2, x, y) = (rest[0] + ox, rest[1] + oy, rest[2] + ox, rest[3] + oy);
                    pb.cubic_to(x1, y1, x2, y2, x, y);
                    last_ctrl = Some((x2, y2, 'C'));
                    cx = x;
                    cy = y;
                }
                'Q' | 'T' => {
                    let (x1, y1, x, y) = if up == 'Q' {
                        (a[0] + ox, a[1] + oy, a[2] + ox, a[3] + oy)
                    } else {
                        let (rx, ry) = match last_ctrl {
                            Some((px, py, 'Q')) => (2.0 * cx - px, 2.0 * cy - py),
                            _ => (cx, cy),
                        };
                        (rx, ry, a[0] + ox, a[1] + oy)
                    };
                    pb.quad_to(x1, y1, x, y);
                    last_ctrl = Some((x1, y1, 'Q'));
                    cx = x;
                    cy = y;
                }
                'A' => {
                    let (x, y) = (a[5] + ox, a[6] + oy);
                    arc_to(&mut pb, cx, cy, a[0], a[1], a[2], a[3] != 0.0, a[4] != 0.0, x, y);
                    cx = x;
                    cy = y;
                    last_ctrl = None;
                }
                _ => {}
            }
        }
    }
    pb.finish()
}

fn geometry(n: &Node) -> Option<Path> {
    match n.tag.as_str() {
        "path" => parse_path(n.get("d")?),
        "circle" => PathBuilder::from_circle(n.num("cx", 0.0), n.num("cy", 0.0), n.num("r", 0.0)),
        "ellipse" => {
            let (cx, cy, rx, ry) = (n.num("cx", 0.0), n.num("cy", 0.0), n.num("rx", 0.0), n.num("ry", 0.0));
            PathBuilder::from_oval(Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0)?)
        }
        "rect" => {
            let (x, y, w, h) = (n.num("x", 0.0), n.num("y", 0.0), n.num("width", 0.0), n.num("height", 0.0));
            let rx = n.get("rx").or(n.get("ry")).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).min(w / 2.0);
            let ry = n.get("ry").or(n.get("rx")).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).min(h / 2.0);
            if rx <= 0.0 || ry <= 0.0 {
                return PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?).into();
            }
            let k = 0.552_284_8;
            let mut pb = PathBuilder::new();
            pb.move_to(x + rx, y);
            pb.line_to(x + w - rx, y);
            pb.cubic_to(x + w - rx + rx * k, y, x + w, y + ry - ry * k, x + w, y + ry);
            pb.line_to(x + w, y + h - ry);
            pb.cubic_to(x + w, y + h - ry + ry * k, x + w - rx + rx * k, y + h, x + w - rx, y + h);
            pb.line_to(x + rx, y + h);
            pb.cubic_to(x + rx - rx * k, y + h, x, y + h - ry + ry * k, x, y + h - ry);
            pb.line_to(x, y + ry);
            pb.cubic_to(x, y + ry - ry * k, x + rx - rx * k, y, x + rx, y);
            pb.close();
            pb.finish()
        }
        _ => None,
    }
}

/// The inherited paint attributes.
#[derive(Debug, Clone)]
struct Style {
    fill: String,
    stroke: String,
    stroke_width: f32,
    cap: LineCap,
    join: LineJoin,
    dash: Vec<f32>,
    fill_opacity: f32,
    stroke_opacity: f32,
    even_odd: bool,
}

impl Style {
    fn root() -> Style {
        Style {
            fill: "#000000".into(),
            stroke: "none".into(),
            stroke_width: 1.0,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            dash: Vec::new(),
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            even_odd: false,
        }
    }

    fn with(&self, n: &Node) -> Style {
        let mut s = self.clone();
        if let Some(v) = n.get("fill") {
            s.fill = v.into();
        }
        if let Some(v) = n.get("stroke") {
            s.stroke = v.into();
        }
        s.stroke_width = n.num("stroke-width", s.stroke_width);
        s.fill_opacity = n.num("fill-opacity", s.fill_opacity);
        s.stroke_opacity = n.num("stroke-opacity", s.stroke_opacity);
        match n.get("stroke-linecap") {
            Some("round") => s.cap = LineCap::Round,
            Some("square") => s.cap = LineCap::Square,
            Some("butt") => s.cap = LineCap::Butt,
            _ => {}
        }
        match n.get("stroke-linejoin") {
            Some("round") => s.join = LineJoin::Round,
            Some("bevel") => s.join = LineJoin::Bevel,
            Some("miter") => s.join = LineJoin::Miter,
            _ => {}
        }
        if let Some(v) = n.get("stroke-dasharray") {
            s.dash = if v.trim() == "none" { Vec::new() } else { numbers(v) };
        }
        if let Some(v) = n.get("fill-rule") {
            s.even_odd = v.trim() == "evenodd";
        }
        s
    }
}

/// A gradient attribute: a fraction, or a percentage.
fn frac(v: Option<&str>, def: f32) -> f32 {
    match v {
        Some(s) if s.trim().ends_with('%') => s.trim().trim_end_matches('%').parse::<f32>().map_or(def, |p| p / 100.0),
        Some(s) => s.trim().parse().unwrap_or(def),
        None => def,
    }
}

fn colour(v: &str, opacity: f32) -> Option<Color> {
    let [r, g, b, a] = css_rgba(v)?;
    Color::from_rgba(r as f32, g as f32, b as f32, (a as f32 * opacity).clamp(0.0, 1.0))
}

struct Renderer<'a> {
    ids: HashMap<String, &'a Node>,
    /// Device pixels per user unit, for the blur.
    scale: f32,
    w: u32,
    h: u32,
}

impl<'a> Renderer<'a> {
    fn shader(&self, paint: &str, opacity: f32, bbox: Rect) -> Option<Shader<'static>> {
        let Some(id) = url_id(paint) else { return colour(paint, opacity).map(Shader::SolidColor) };
        let g = self.ids.get(id)?;
        let stops: Vec<GradientStop> = g
            .kids
            .iter()
            .filter(|k| k.tag == "stop")
            .filter_map(|k| {
                let o = frac(k.get("offset"), 0.0).clamp(0.0, 1.0);
                let a = k.num("stop-opacity", 1.0) * opacity;
                Some(GradientStop::new(o, colour(k.get("stop-color").unwrap_or("#000"), a)?))
            })
            .collect();
        let user = g.get("gradientUnits") == Some("userSpaceOnUse");
        if !user && (bbox.width() <= 0.0 || bbox.height() <= 0.0) {
            return None;
        }
        let ts = if user {
            Transform::identity()
        } else {
            Transform::from_row(bbox.width(), 0.0, 0.0, bbox.height(), bbox.x(), bbox.y())
        };
        match g.tag.as_str() {
            "linearGradient" => {
                let p = |k: &str, d: f32| frac(g.get(k), d);
                LinearGradient::new(
                    Point::from_xy(p("x1", 0.0), p("y1", 0.0)),
                    Point::from_xy(p("x2", 1.0), p("y2", 0.0)),
                    stops,
                    SpreadMode::Pad,
                    ts,
                )
            }
            "radialGradient" => {
                let (cx, cy, r) = (frac(g.get("cx"), 0.5), frac(g.get("cy"), 0.5), frac(g.get("r"), 0.5));
                let (fx, fy) = (frac(g.get("fx"), cx), frac(g.get("fy"), cy));
                RadialGradient::new(Point::from_xy(fx, fy), Point::from_xy(cx, cy), r, stops, SpreadMode::Pad, ts)
            }
            _ => None,
        }
    }

    fn clip_mask(&self, id: &str, ts: Transform, parent: Option<&Mask>) -> Option<Mask> {
        let clip = self.ids.get(id)?;
        let mut mask = Mask::new(self.w, self.h)?;
        for k in &clip.kids {
            if let Some(p) = geometry(k) {
                let rule = if k.get("clip-rule") == Some("evenodd") { FillRule::EvenOdd } else { FillRule::Winding };
                let kts = ts.pre_concat(k.get("transform").map_or(Transform::identity(), parse_transform));
                mask.fill_path(&p, rule, true, kts);
            }
        }
        if let Some(pm) = parent {
            for (a, b) in mask.data_mut().iter_mut().zip(pm.data()) {
                *a = ((*a as u16 * *b as u16 + 127) / 255) as u8;
            }
        }
        Some(mask)
    }

    fn draw(&self, pix: &mut Pixmap, n: &Node, ts: Transform, style: &Style, mask: Option<&Mask>) {
        if matches!(n.tag.as_str(), "defs" | "clipPath" | "linearGradient" | "radialGradient" | "filter" | "stop") {
            return;
        }
        let ts = ts.pre_concat(n.get("transform").map_or(Transform::identity(), parse_transform));
        let style = style.with(n);
        let opacity = n.num("opacity", 1.0).clamp(0.0, 1.0);
        let own_mask = n.get("clip-path").and_then(url_id).and_then(|id| self.clip_mask(id, ts, mask));
        let mask = own_mask.as_ref().or(mask);
        let blur = n
            .get("filter")
            .and_then(url_id)
            .and_then(|id| self.ids.get(id))
            .and_then(|f| f.kids.iter().find(|k| k.tag == "feGaussianBlur").map(|k| k.num("stdDeviation", 0.0)));
        let group = n.tag == "g" || n.tag == "svg";
        if blur.is_some() || (group && opacity < 1.0) {
            let Some(mut layer) = Pixmap::new(self.w, self.h) else { return };
            if group {
                n.kids.iter().for_each(|k| self.draw(&mut layer, k, ts, &style, None));
            } else {
                self.shape(&mut layer, n, ts, &style, 1.0);
            }
            if let Some(sd) = blur {
                blur_pixmap(&mut layer, sd * self.scale);
            }
            let paint = PixmapPaint { opacity, ..PixmapPaint::default() };
            pix.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), mask);
            return;
        }
        if group {
            n.kids.iter().for_each(|k| self.draw(pix, k, ts, &style, mask));
        } else {
            self.shape_masked(pix, n, ts, &style, opacity, mask);
        }
    }

    fn shape(&self, pix: &mut Pixmap, n: &Node, ts: Transform, style: &Style, opacity: f32) {
        self.shape_masked(pix, n, ts, style, opacity, None);
    }

    fn shape_masked(&self, pix: &mut Pixmap, n: &Node, ts: Transform, s: &Style, opacity: f32, mask: Option<&Mask>) {
        let Some(path) = geometry(n) else { return };
        let bbox = path.bounds();
        if s.fill != "none" {
            if let Some(shader) = self.shader(&s.fill, s.fill_opacity * opacity, bbox) {
                let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                let rule = if s.even_odd { FillRule::EvenOdd } else { FillRule::Winding };
                pix.fill_path(&path, &paint, rule, ts, mask);
            }
        }
        if s.stroke != "none" && s.stroke_width > 0.0 {
            if let Some(shader) = self.shader(&s.stroke, s.stroke_opacity * opacity, bbox) {
                let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                let dash = (!s.dash.is_empty() && s.dash.iter().any(|d| *d > 0.0))
                    .then(|| {
                        let mut d = s.dash.clone();
                        if d.len() % 2 == 1 {
                            d.extend(s.dash.clone());
                        }
                        StrokeDash::new(d, 0.0)
                    })
                    .flatten();
                let stroke =
                    Stroke { width: s.stroke_width, line_cap: s.cap, line_join: s.join, dash, ..Stroke::default() };
                pix.stroke_path(&path, &paint, &stroke, ts, mask);
            }
        }
    }
}

/// A gaussian blur of premultiplied RGBA, `sigma` device pixels.
fn blur_pixmap(pix: &mut Pixmap, sigma: f32) {
    if sigma <= 0.0 {
        return;
    }
    let (w, h) = (pix.width() as i64, pix.height() as i64);
    let r = (sigma * 3.0).ceil() as i64;
    let mut k: Vec<f32> = (-r..=r).map(|i| (-((i * i) as f32) / (2.0 * sigma * sigma)).exp()).collect();
    let sum: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= sum);
    let src: Vec<f32> = pix.data().iter().map(|&v| v as f32).collect();
    let mut tmp = vec![0f32; src.len()];
    for y in 0..h {
        for x in 0..w {
            for ch in 0..4 {
                let mut a = 0.0;
                for i in -r..=r {
                    let xx = x + i;
                    if (0..w).contains(&xx) {
                        a += src[((y * w + xx) * 4 + ch) as usize] * k[(i + r) as usize];
                    }
                }
                tmp[((y * w + x) * 4 + ch) as usize] = a;
            }
        }
    }
    let data = pix.data_mut();
    for y in 0..h {
        for x in 0..w {
            for ch in 0..4 {
                let mut a = 0.0;
                for i in -r..=r {
                    let yy = y + i;
                    if (0..h).contains(&yy) {
                        a += tmp[((yy * w + x) * 4 + ch) as usize] * k[(i + r) as usize];
                    }
                }
                data[((y * w + x) * 4 + ch) as usize] = a.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    // premultiplied channels may not pass their alpha
    for p in data.chunks_exact_mut(4) {
        let a = p[3];
        for c in &mut p[..3] {
            *c = (*c).min(a);
        }
    }
}

/// Draws an `<svg viewBox="0 0 vw vh">` tree `size` pixels square, as straight-alpha RGBA.
pub fn render(svg: &Node, size: u32) -> Option<UiImage> {
    let vb = svg.get("viewBox").map(numbers).unwrap_or_else(|| vec![0.0, 0.0, 64.0, 64.0]);
    let (vx, vy, vw) = (*vb.first()?, *vb.get(1)?, *vb.get(2)?);
    let scale = size as f32 / vw;
    let mut ids = HashMap::new();
    collect_ids(svg, &mut ids);
    let r = Renderer { ids, scale, w: size, h: size };
    let mut pix = Pixmap::new(size, size)?;
    let ts = Transform::from_scale(scale, scale).pre_translate(-vx, -vy);
    let root = Style::root();
    for k in &svg.kids {
        r.draw(&mut pix, k, ts, &root, None);
    }
    let mut rgba = pix.take();
    for p in rgba.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(UiImage { width: size, height: size, rgba })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(v: Value) -> Node {
        Node::from_json(&v).unwrap()
    }

    #[test]
    fn paths_and_transforms_parse() {
        assert_eq!(numbers("1.2-3e1,4 .5.5"), vec![1.2, -30.0, 4.0, 0.5, 0.5]);
        let p = parse_path("M0 0 L10 0 l0 10 H0 Z m2 2 a3 3 0 1 0 6 0").unwrap();
        let b = p.bounds();
        assert!(b.left() <= 0.0 && b.right() >= 10.0 && b.bottom() >= 10.0);
        let t = parse_transform("translate(32 31.6) rotate(90)");
        let mut pt = [Point::from_xy(1.0, 0.0)];
        t.map_points(&mut pt);
        assert!((pt[0].x - 32.0).abs() < 1e-4 && (pt[0].y - 32.6).abs() < 1e-4);
    }

    #[test]
    fn a_red_disc_in_a_clip() {
        let svg = node(serde_json::json!(["svg", {"viewBox": "0 0 64 64"}, [
            ["defs", {}, [["clipPath", {"id": "c"}, [["circle", {"cx": 32, "cy": 32, "r": 16}, []]]]]],
            ["g", {"clip-path": "url(#c)"}, [["rect", {"x": 0, "y": 0, "width": 64, "height": 64, "fill": "#ff0000"}, []]]]
        ]]));
        let img = render(&svg, 64).unwrap();
        let px = |x: usize, y: usize| &img.rgba[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        assert_eq!(px(32, 32), &[255, 0, 0, 255]);
        assert_eq!(px(2, 2)[3], 0);
    }
}
