//! The high-definition pad glyphs (Enhanced Plus), ported from `src/ui/padGlyphsHD.js`: each button a vector drawing
//! on a 32x32 box (a dark stone body, a brass rim, the face buttons' letters in their usual colours), painted here
//! with tiny-skia into an RGBA picture at any size. The JS writes SVG for the browser to paint; the shapes, the
//! stroke font and the palette are the JS's.
//!
//! shortcut: the round body's faint top highlight (an SVG arc at 12% white) is not drawn; add an arc to the path
//! reader if it is missed.

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

/// The family whose face buttons to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadFamily {
    Xbox,
    Ps,
}

const BONE: u32 = 0xece3c8;
const RIM: u32 = 0xb08a4a;
const RIM_LO: u32 = 0x5c4526;

fn hex(c: u32, a: f32) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, (a * 255.0).round() as u8)
}

/// The stroke font on a 6x10 box: only the characters the prompts use.
fn strokes(ch: char) -> Option<&'static str> {
    Some(match ch {
        'A' => "M0 10 L3 0 L6 10 M1.1 6.6 H4.9",
        'B' => "M0 0 V10 H3.6 Q6 10 6 7.5 Q6 5 3.4 5 H0 M0 5 H3.1 Q5.5 5 5.5 2.5 Q5.5 0 3.1 0 H0",
        'X' => "M0 0 L6 10 M6 0 L0 10",
        'Y' => "M0 0 L3 5 L6 0 M3 5 V10",
        'L' => "M0 0 V10 H6",
        'R' => "M0 10 V0 H3.4 Q6 0 6 2.6 Q6 5.2 3.4 5.2 H0 M3 5.2 L6 10",
        'T' => "M0 0 H6 M3 0 V10",
        'S' => "M6 1.3 Q5 0 3 0 Q0 0 0 2.6 Q0 5 3 5 Q6 5 6 7.5 Q6 10 3 10 Q1 10 0 8.7",
        '1' => "M1.2 2 L3.6 0 V10 M1.2 10 H6",
        '2' => "M0 2.3 Q0.6 0 3 0 Q6 0 6 2.8 Q6 5 0 10 H6",
        '3' => "M0 1 Q1 0 3 0 Q6 0 6 2.5 Q6 5 3 5 Q6 5 6 7.5 Q6 10 3 10 Q1 10 0 9",
        _ => return None,
    })
}

/// Reads an SVG path's M, L, H, V, Q and Z commands (and their relative forms) into `pb`, each point mapped by `map`.
fn read_path(pb: &mut PathBuilder, d: &str, map: &dyn Fn(f32, f32) -> (f32, f32)) {
    let mut cmd = 'M';
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let mut nums: Vec<f32> = Vec::new();
    let flush = |pb: &mut PathBuilder, cmd: char, nums: &mut Vec<f32>, x: &mut f32, y: &mut f32| {
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (*x, *y) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            'M' | 'L' => {
                for (i, p) in nums.chunks(2).enumerate() {
                    if p.len() < 2 {
                        break;
                    }
                    let (nx, ny) = (ox + p[0], oy + p[1]);
                    let (px, py) = map(nx, ny);
                    if cmd.eq_ignore_ascii_case(&'M') && i == 0 {
                        pb.move_to(px, py);
                    } else {
                        pb.line_to(px, py);
                    }
                    (*x, *y) = (nx, ny);
                }
            }
            'H' => {
                for &n in nums.iter() {
                    *x = if rel { *x + n } else { n };
                    let (px, py) = map(*x, *y);
                    pb.line_to(px, py);
                }
            }
            'V' => {
                for &n in nums.iter() {
                    *y = if rel { *y + n } else { n };
                    let (px, py) = map(*x, *y);
                    pb.line_to(px, py);
                }
            }
            'Q' => {
                for p in nums.chunks(4) {
                    if p.len() < 4 {
                        break;
                    }
                    let (c, e) = (map(ox + p[0], oy + p[1]), map(ox + p[2], oy + p[3]));
                    pb.quad_to(c.0, c.1, e.0, e.1);
                    (*x, *y) = (ox + p[2], oy + p[3]);
                }
            }
            'Z' => pb.close(),
            _ => {}
        }
        nums.clear();
    };
    let mut tok = String::new();
    let push_tok = |tok: &mut String, nums: &mut Vec<f32>| {
        if let Ok(n) = tok.parse::<f32>() {
            nums.push(n);
        }
        tok.clear();
    };
    for c in d.chars() {
        if c.is_ascii_alphabetic() {
            push_tok(&mut tok, &mut nums);
            flush(pb, cmd, &mut nums, &mut x, &mut y);
            cmd = c;
            if c.eq_ignore_ascii_case(&'Z') {
                flush(pb, cmd, &mut nums, &mut x, &mut y);
            }
        } else if c == ' ' || c == ',' {
            push_tok(&mut tok, &mut nums);
        } else if c == '-' && !tok.is_empty() {
            push_tok(&mut tok, &mut nums);
            tok.push(c);
        } else {
            tok.push(c);
        }
    }
    push_tok(&mut tok, &mut nums);
    flush(pb, cmd, &mut nums, &mut x, &mut y);
}

struct Pen {
    pix: Pixmap,
    k: f32,
}

impl Pen {
    fn t(&self) -> Transform {
        Transform::from_scale(self.k, self.k)
    }
    fn path(d: &str) -> Option<tiny_skia::Path> {
        let mut pb = PathBuilder::new();
        read_path(&mut pb, d, &|x, y| (x, y));
        pb.finish()
    }
    fn fill_path(&mut self, path: &tiny_skia::Path, shader: Shader) {
        let paint = Paint { shader, anti_alias: true, ..Paint::default() };
        let t = self.t();
        self.pix.fill_path(path, &paint, FillRule::Winding, t, None);
    }
    fn stroke_path(&mut self, path: &tiny_skia::Path, color: Color, w: f32) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        let t = self.t();
        self.pix.stroke_path(path, &paint, &s, t, None);
    }
    fn solid(c: Color) -> Shader<'static> {
        Shader::SolidColor(c)
    }
    fn stone_radial() -> Shader<'static> {
        RadialGradient::new(
            Point::from_xy(16.0, 15.4 - 13.4 + 0.35 * 26.8),
            Point::from_xy(16.0, 2.0 + 0.35 * 26.8),
            0.7 * 26.8,
            vec![GradientStop::new(0.0, hex(0x3a352c, 1.0)), GradientStop::new(1.0, hex(0x0f0e0b, 1.0))],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(Shader::SolidColor(hex(0x24201a, 1.0)))
    }
    fn stone_linear(y0: f32, y1: f32) -> Shader<'static> {
        LinearGradient::new(
            Point::from_xy(0.0, y0),
            Point::from_xy(0.0, y1),
            vec![GradientStop::new(0.0, hex(0x3a352c, 1.0)), GradientStop::new(1.0, hex(0x12100d, 1.0))],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(Shader::SolidColor(hex(0x24201a, 1.0)))
    }
    fn circle(cx: f32, cy: f32, r: f32) -> Option<tiny_skia::Path> {
        PathBuilder::from_circle(cx, cy, r)
    }
    fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.line_to(x + w - r, y);
        pb.quad_to(x + w, y, x + w, y + r);
        pb.line_to(x + w, y + h - r);
        pb.quad_to(x + w, y + h, x + w - r, y + h);
        pb.line_to(x + r, y + h);
        pb.quad_to(x, y + h, x, y + h - r);
        pb.line_to(x, y + r);
        pb.quad_to(x, y, x + r, y);
        pb.close();
        pb.finish()
    }

    /// `lettering`: the letters of `word` centred on `(cx, cy)`, `h` tall, stroked.
    fn lettering(&mut self, word: &str, cx: f32, cy: f32, h: f32, color: u32, sw: f32) {
        let s = h / 10.0;
        let (adv, gap) = (6.0 * s, 2.4 * s);
        let n = word.chars().count() as f32;
        let w = n * adv + (n - 1.0) * gap;
        let mut x0 = cx - w / 2.0;
        let y0 = cy - h / 2.0;
        let mut pb = PathBuilder::new();
        for ch in word.chars() {
            if let Some(d) = strokes(ch) {
                let ox = x0;
                read_path(&mut pb, d, &|x, y| (ox + x * s, y0 + y * s));
            }
            x0 += adv + gap;
        }
        if let Some(p) = pb.finish() {
            self.stroke_path(&p, hex(color, 1.0), sw);
        }
    }

    fn round(&mut self, ring: u32) {
        if let Some(c) = Self::circle(16.0, 16.0, 14.2) {
            self.fill_path(&c, Self::solid(hex(0x000000, 0.45)));
        }
        if let Some(c) = Self::circle(16.0, 15.4, 13.4) {
            self.fill_path(&c, Self::stone_radial());
            self.stroke_path(&c, hex(ring, 1.0), 1.8);
        }
    }

    fn pill(&mut self) {
        if let Some(r) = Self::rrect(1.5, 8.6, 29.0, 16.0, 6.0) {
            self.fill_path(&r, Self::solid(hex(0x000000, 0.45)));
        }
        if let Some(r) = Self::rrect(1.5, 7.4, 29.0, 16.0, 6.0) {
            self.fill_path(&r, Self::stone_linear(7.4, 23.4));
            self.stroke_path(&r, hex(RIM, 1.0), 1.6);
        }
    }

    fn trigger(&mut self) {
        if let Some(p) = Self::path("M5 29 V14 Q5 5 16 5 Q27 5 27 14 V29 Z") {
            self.fill_path(&p, Self::solid(hex(0x000000, 0.45)));
        }
        if let Some(p) = Self::path("M5 27.5 V13 Q5 4 16 4 Q27 4 27 13 V27.5 Z") {
            self.fill_path(&p, Self::stone_linear(4.0, 27.5));
            self.stroke_path(&p, hex(RIM, 1.0), 1.6);
        }
    }

    fn stroke_d(&mut self, d: &str, color: u32, w: f32) {
        if let Some(p) = Self::path(d) {
            self.stroke_path(&p, hex(color, 1.0), w);
        }
    }

    fn face_xbox(&mut self, letter: &str) {
        let c = match letter {
            "A" => 0x7ad05a,
            "B" => 0xf0604a,
            "X" => 0x56a2f0,
            _ => 0xf4cf48,
        };
        self.round(c);
        self.lettering(letter, 16.0, 15.6, 11.0, c, 2.3);
    }

    fn face_ps(&mut self, sign: &str) {
        let c = match sign {
            "cross" => 0x8fb8f4,
            "circle" => 0xf07a7a,
            "square" => 0xee9ad8,
            _ => 0x62d6ae,
        };
        self.round(c);
        match sign {
            "cross" => self.stroke_d("M11 10.6 L21 20.6 M21 10.6 L11 20.6", c, 2.2),
            "circle" => {
                if let Some(p) = Self::circle(16.0, 15.6, 5.4) {
                    self.stroke_path(&p, hex(c, 1.0), 2.2);
                }
            }
            "square" => self.stroke_d("M11 10.6 H21 V20.6 H11 Z", c, 2.2),
            _ => self.stroke_d("M16 9.8 L21.8 20 H10.2 Z", c, 2.2),
        }
    }

    fn dpad(&mut self, dir: Option<&str>) {
        if let Some(p) = Self::path("M12.5 4.5 H19.5 V13.5 H28.5 V20.5 H19.5 V29.5 H12.5 V20.5 H3.5 V13.5 H12.5 Z") {
            self.fill_path(&p, Self::solid(hex(0x000000, 0.45)));
        }
        if let Some(p) = Self::path("M12.5 3.5 H19.5 V12.5 H28.5 V19.5 H19.5 V28.5 H12.5 V19.5 H3.5 V12.5 H12.5 Z") {
            self.fill_path(&p, Self::stone_linear(3.5, 28.5));
            self.stroke_path(&p, hex(RIM, 1.0), 1.5);
        }
        let arm = match dir {
            Some("up") => "M13 4 H19 V12 L16 15 L13 12 Z",
            Some("down") => "M13 28 H19 V20 L16 17 L13 20 Z",
            Some("left") => "M4 13 V19 H12 L15 16 L12 13 Z",
            Some("right") => "M28 13 V19 H20 L17 16 L20 13 Z",
            _ => return,
        };
        if let Some(p) = Self::path(arm) {
            self.fill_path(&p, Self::solid(hex(BONE, 1.0)));
        }
    }

    fn stick(&mut self, label: &str, click: bool) {
        self.round(RIM);
        if let Some(c) = Self::circle(16.0, 15.4, 8.4) {
            self.stroke_path(&c, hex(RIM_LO, 1.0), 1.4);
        }
        if click {
            if let Some(c) = Self::circle(16.0, 15.4, 7.2) {
                self.fill_path(&c, Self::solid(hex(RIM, 0.35)));
            }
        } else if let Some(p) =
            Self::path("M16 3.6 l-2 2.4 h4 z M16 27.2 l-2 -2.4 h4 z M4.2 15.4 l2.4 -2 v4 z M27.8 15.4 l-2.4 -2 v4 z")
        {
            self.fill_path(&p, Self::solid(hex(BONE, 0.8)));
        }
        let h = if label.chars().count() > 1 { 7.0 } else { 8.0 };
        self.lettering(label, 16.0, 15.6, h, BONE, 1.8);
    }
}

/// Every code this module draws (the Unity names the poller speaks, and the prompt-only pseudo codes).
pub const HD_GLYPH_CODES: [&str; 19] = [
    "JoystickButton0",
    "JoystickButton1",
    "JoystickButton2",
    "JoystickButton3",
    "JoystickButton4",
    "JoystickButton5",
    "JoystickButton6",
    "JoystickButton7",
    "JoystickButton8",
    "JoystickButton9",
    "JoystickAxis9Button0",
    "JoystickAxis10Button0",
    "JoystickAxis7Button0",
    "JoystickAxis7Button1",
    "JoystickAxis6Button1",
    "JoystickAxis6Button0",
    "Dpad",
    "StickL",
    "StickR",
];

/// `hdGlyphSvg`, painted: the glyph as `size` x `size` RGBA (premultiplied alpha undone), or `None` for a code it
/// does not draw.
pub fn hd_glyph_rgba(family: PadFamily, code: &str, size: u32) -> Option<Vec<u8>> {
    if !HD_GLYPH_CODES.contains(&code) {
        return None;
    }
    let mut pen = Pen { pix: Pixmap::new(size, size)?, k: size as f32 / 32.0 };
    let ps = family == PadFamily::Ps;
    match code {
        "JoystickButton0" if ps => pen.face_ps("cross"),
        "JoystickButton1" if ps => pen.face_ps("circle"),
        "JoystickButton2" if ps => pen.face_ps("square"),
        "JoystickButton3" if ps => pen.face_ps("triangle"),
        "JoystickButton0" => pen.face_xbox("A"),
        "JoystickButton1" => pen.face_xbox("B"),
        "JoystickButton2" => pen.face_xbox("X"),
        "JoystickButton3" => pen.face_xbox("Y"),
        "JoystickButton4" | "JoystickButton5" => {
            pen.pill();
            let l = match (code, ps) {
                ("JoystickButton4", true) => "L1",
                ("JoystickButton4", false) => "LB",
                (_, true) => "R1",
                _ => "RB",
            };
            pen.lettering(l, 16.0, 15.4, 8.2, BONE, 1.8);
        }
        "JoystickButton6" if ps => {
            pen.round(RIM);
            pen.stroke_d("M16 10.4 V17 M13.4 12.6 L16 10 L18.6 12.6 M11 15 V20 H21 V15", BONE, 1.6);
        }
        "JoystickButton6" => {
            pen.round(RIM);
            pen.stroke_d("M10 11 H18 V17 H10 Z", BONE, 1.6);
            if let Some(r) = Pen::rrect(14.0, 14.4, 8.0, 6.0, 1.0) {
                pen.fill_path(&r, Pen::stone_linear(14.4, 20.4));
                pen.stroke_path(&r, hex(BONE, 1.0), 1.6);
            }
        }
        "JoystickButton7" => {
            pen.round(RIM);
            pen.stroke_d("M10.5 12 H21.5 M10.5 15.4 H21.5 M10.5 18.8 H21.5", BONE, 1.8);
        }
        "JoystickButton8" => pen.stick(if ps { "L3" } else { "LS" }, true),
        "JoystickButton9" => pen.stick(if ps { "R3" } else { "RS" }, true),
        "JoystickAxis9Button0" | "JoystickAxis10Button0" => {
            pen.trigger();
            let l = match (code, ps) {
                ("JoystickAxis9Button0", true) => "L2",
                ("JoystickAxis9Button0", false) => "LT",
                (_, true) => "R2",
                _ => "RT",
            };
            pen.lettering(l, 16.0, 17.0, 8.2, BONE, 1.8);
        }
        "JoystickAxis7Button0" => pen.dpad(Some("up")),
        "JoystickAxis7Button1" => pen.dpad(Some("down")),
        "JoystickAxis6Button1" => pen.dpad(Some("left")),
        "JoystickAxis6Button0" => pen.dpad(Some("right")),
        "Dpad" => pen.dpad(None),
        "StickL" => pen.stick("L", false),
        _ => pen.stick("R", false),
    }
    Some(
        pen.pix
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect(),
    )
}

/// `hdGlyphName`: a short name for a code, for titles.
pub fn hd_glyph_name(family: PadFamily, code: &str) -> String {
    let ps = family == PadFamily::Ps;
    match code {
        "JoystickButton0" => {
            if ps {
                "Cross"
            } else {
                "A"
            }
        }
        "JoystickButton1" => {
            if ps {
                "Circle"
            } else {
                "B"
            }
        }
        "JoystickButton2" => {
            if ps {
                "Square"
            } else {
                "X"
            }
        }
        "JoystickButton3" => {
            if ps {
                "Triangle"
            } else {
                "Y"
            }
        }
        "JoystickButton4" => {
            if ps {
                "L1"
            } else {
                "LB"
            }
        }
        "JoystickButton5" => {
            if ps {
                "R1"
            } else {
                "RB"
            }
        }
        "JoystickButton6" => {
            if ps {
                "Create"
            } else {
                "View"
            }
        }
        "JoystickButton7" => {
            if ps {
                "Options"
            } else {
                "Menu"
            }
        }
        "JoystickButton8" => {
            if ps {
                "L3"
            } else {
                "Left stick click"
            }
        }
        "JoystickButton9" => {
            if ps {
                "R3"
            } else {
                "Right stick click"
            }
        }
        "JoystickAxis9Button0" => {
            if ps {
                "L2"
            } else {
                "LT"
            }
        }
        "JoystickAxis10Button0" => {
            if ps {
                "R2"
            } else {
                "RT"
            }
        }
        "JoystickAxis7Button0" => "D-pad up",
        "JoystickAxis7Button1" => "D-pad down",
        "JoystickAxis6Button1" => "D-pad left",
        "JoystickAxis6Button0" => "D-pad right",
        "Dpad" => "D-pad",
        "StickL" => "Left stick",
        "StickR" => "Right stick",
        other => return other.to_string(),
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_paints_and_the_rim_is_brass() {
        for code in HD_GLYPH_CODES {
            for fam in [PadFamily::Xbox, PadFamily::Ps] {
                let px = hd_glyph_rgba(fam, code, 32).unwrap();
                assert!(px.chunks(4).any(|p| p[3] > 200), "{code} drew nothing");
            }
        }
        assert!(hd_glyph_rgba(PadFamily::Xbox, "KeyA", 32).is_none());
        // the Menu button's rim at its top: brass
        let px = hd_glyph_rgba(PadFamily::Xbox, "JoystickButton7", 32).unwrap();
        let at = |x: usize, y: usize| &px[(y * 32 + x) * 4..(y * 32 + x) * 4 + 3];
        let rim = at(16, 2);
        assert!(rim[0] > 120 && rim[0] > rim[2], "{rim:?}");
        assert_eq!(hd_glyph_name(PadFamily::Ps, "JoystickButton6"), "Create");
    }
}
