//! The port's own sprites for the town mods' flats Daggerfall draws nothing like (`src/world/standInSprites.js`): food,
//! clutter and farm animals, small pictures at Daggerfall's own pixel, outlined and lit from the upper left, cut out
//! round the subject. Deterministic, no file.

use crate::makers::js::round;
use crate::makers::paint::Picture;

type Rgb = [u8; 3];

struct Sprite {
    w: i64,
    h: i64,
    data: Vec<u8>,
}

fn lit(c: Rgb, t: f64) -> Rgb {
    c.map(|v| {
        let v = v as f64;
        round(if t >= 0.0 { v + (255.0 - v) * t } else { v * (1.0 + t) }).clamp(0.0, 255.0) as u8
    })
}

impl Sprite {
    fn new(w: i64, h: i64) -> Self {
        Sprite { w, h, data: vec![0; (w * h * 4) as usize] }
    }
    fn inside(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    fn set(&mut self, x: f64, y: f64, c: Rgb) {
        let (x, y) = (round(x) as i64, round(y) as i64);
        if !self.inside(x, y) {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    fn opaque(&self, x: i64, y: i64) -> bool {
        self.inside(x, y) && self.data[((y * self.w + x) * 4 + 3) as usize] != 0
    }
    /// A filled ellipse, lit toward the upper left by `shade`.
    fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, c: Rgb, shade: f64) {
        let mut y = (cy - ry).floor();
        while y <= (cy + ry).ceil() {
            let mut x = (cx - rx).floor();
            while x <= (cx + rx).ceil() {
                let (u, v) = ((x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry);
                if u * u + v * v <= 1.0 {
                    self.set(x, y, lit(c, (-u - v) * 0.5 * shade));
                }
                x += 1.0;
            }
            y += 1.0;
        }
    }
    fn el(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, c: Rgb) {
        self.ellipse(cx, cy, rx, ry, c, 0.25);
    }
    /// A filled polygon (even-odd), flat colour.
    fn poly(&mut self, pts: &[[f64; 2]], c: Rgb) {
        let lo = pts.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min).floor();
        let hi = pts.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max).ceil();
        let mut y = lo;
        while y <= hi {
            for x in 0..self.w {
                let x = x as f64;
                let mut inside = false;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let ([xi, yi], [xj, yj]) = (pts[i], pts[j]);
                    if (yi > y + 0.5) != (yj > y + 0.5) && x + 0.5 < ((xj - xi) * (y + 0.5 - yi)) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                if inside {
                    self.set(x, y, c);
                }
            }
            y += 1.0;
        }
    }
    fn rect(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, c: Rgb) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x as f64, y as f64, c);
            }
        }
    }
    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Rgb) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1.0);
        let mut k = 0.0;
        while k <= n {
            self.set(x0 + ((x1 - x0) * k) / n, y0 + ((y1 - y0) * k) / n, c);
            k += 1.0;
        }
    }
    /// The game's outline: every opaque pixel with a clear neighbour darkened.
    fn outline(mut self, amount: f64) -> Picture {
        let mut edge = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                if self.opaque(x, y)
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| !self.opaque(x + a, y + b))
                {
                    edge.push(((y * self.w + x) * 4) as usize);
                }
            }
        }
        for i in edge {
            for k in 0..3 {
                self.data[i + k] = round(self.data[i + k] as f64 * (1.0 - amount)) as u8;
            }
        }
        Picture { width: self.w as u32, height: self.h as u32, rgba: self.data }
    }
}

mod k {
    pub type Rgb = [u8; 3];
    pub const CHEESE: Rgb = [222, 178, 62];
    pub const RIND: Rgb = [176, 120, 40];
    pub const HOLE: Rgb = [168, 120, 40];
    pub const CREAM: Rgb = [226, 214, 176];
    pub const BOWL: Rgb = [112, 74, 42];
    pub const RED: Rgb = [168, 28, 34];
    pub const STEM: Rgb = [70, 90, 36];
    pub const PEAR: Rgb = [176, 178, 64];
    pub const PLUM: Rgb = [94, 42, 96];
    pub const PEACH: Rgb = [226, 140, 92];
    pub const OLIVE: Rgb = [70, 86, 40];
    pub const GRAPE: Rgb = [86, 40, 92];
    pub const WHITE_GRAPE: Rgb = [170, 190, 92];
    pub const CABBAGE: Rgb = [96, 150, 70];
    pub const CABBAGE_DARK: Rgb = [58, 104, 48];
    pub const GLASS_GREEN: Rgb = [60, 120, 70];
    pub const GLASS_BROWN: Rgb = [118, 76, 36];
    pub const WOOD: Rgb = [140, 96, 54];
    pub const WOOD_DARK: Rgb = [92, 60, 32];
    pub const PLATTER: Rgb = [150, 150, 156];
    pub const ROAST: Rgb = [150, 82, 40];
    pub const GRAIN: Rgb = [206, 168, 84];
    pub const STRAW: Rgb = [214, 186, 102];
    pub const CANVAS: Rgb = [222, 210, 182];
    pub const BROWN_FUR: Rgb = [118, 80, 48];
    pub const WHITE: Rgb = [232, 228, 218];
    pub const FEATHER: Rgb = [140, 96, 56];
    pub const COMB: Rgb = [196, 34, 30];
    pub const BEAK: Rgb = [218, 168, 48];
    pub const DOVE: Rgb = [128, 132, 142];
    pub const WOOL: Rgb = [226, 222, 206];
    pub const FACE: Rgb = [64, 56, 52];
    pub const RAT: Rgb = [112, 92, 72];
    pub const BLACK_RAT: Rgb = [52, 50, 52];
    pub const TOY_RED: Rgb = [178, 52, 40];
    pub const TOY_BLUE: Rgb = [58, 88, 160];
    pub const TOY_YELLOW: Rgb = [216, 180, 60];
    pub const SKY: Rgb = [126, 160, 200];
    pub const HILL: Rgb = [90, 120, 70];
    pub const DARK: Rgb = [40, 34, 30];
}
use k::*;

fn cherries() -> Picture {
    let mut s = Sprite::new(8, 8);
    s.line(3., 0., 2., 4., STEM);
    s.line(4., 0., 5., 4., STEM);
    s.el(2., 5.5, 2., 2., RED);
    s.el(5.5, 5.5, 2., 2., RED);
    s.outline(0.45)
}
fn pear() -> Picture {
    let mut s = Sprite::new(8, 12);
    s.line(4., 0., 4., 2., STEM);
    s.el(4., 4., 2., 2.5, PEAR);
    s.el(4., 8., 3.5, 3.5, PEAR);
    s.outline(0.45)
}
fn plum() -> Picture {
    let mut s = Sprite::new(8, 8);
    s.line(4., 0., 4., 1., STEM);
    s.ellipse(4., 4.5, 3.5, 3.2, PLUM, 0.4);
    s.outline(0.45)
}
fn peach() -> Picture {
    let mut s = Sprite::new(9, 9);
    s.ellipse(4.5, 4.8, 4., 3.8, PEACH, 0.35);
    s.line(4., 1., 5., 4., lit(PEACH, -0.25));
    s.outline(0.45)
}
fn olives() -> Picture {
    let mut s = Sprite::new(12, 7);
    s.ellipse(6., 4.5, 6., 2.5, PLATTER, 0.2);
    for [x, y] in [[3., 3.], [5., 2.5], [7., 3.], [9., 3.2], [4.5, 4.], [6.5, 4.], [8., 4.2]] {
        s.ellipse(x, y, 1.1, 0.9, OLIVE, 0.3);
    }
    s.outline(0.35)
}
fn cheese_wheel(missing: bool) -> Picture {
    let mut s = Sprite::new(16, 10);
    s.ellipse(8., 6., 7.5, 3.5, RIND, 0.1);
    s.rect(1, 3, 15, 6, RIND);
    s.ellipse(8., 3.5, 7.5, 3., CHEESE, 0.2);
    if missing {
        s.poly(&[[8., 3.5], [11.5, 6.5], [11.5, 9.2], [8., 6.2]], lit(CHEESE, 0.18));
        s.poly(&[[8., 3.5], [15.5, 4.6], [15.5, 7.2], [8., 6.2]], lit(CHEESE, -0.08));
        s.line(8., 3.5, 8., 6.2, RIND);
    }
    s.outline(0.45)
}
fn cheese_slice(holes: bool) -> Picture {
    let mut s = Sprite::new(10, 7);
    s.poly(&[[0., 6.], [9.5, 6.], [9.5, 3.], [1., 1.]], CHEESE);
    s.line(0., 6., 9., 6., RIND);
    s.line(9., 3., 9., 6., RIND);
    if holes {
        for [x, y] in [[3., 4.], [6., 3.], [7., 5.]] {
            s.set(x, y, HOLE);
        }
    }
    s.outline(0.45)
}
fn soft_cheese() -> Picture {
    let mut s = Sprite::new(11, 7);
    s.el(5.5, 4., 5., 2.5, CREAM);
    s.rect(1, 4, 9, 5, lit(CREAM, -0.1));
    s.outline(0.45)
}
fn roast_platter() -> Picture {
    let mut s = Sprite::new(24, 11);
    s.el(12., 7.5, 11.5, 3., PLATTER);
    s.ellipse(12., 5., 7., 3.5, ROAST, 0.35);
    s.ellipse(18., 4.5, 2.6, 2.2, lit(ROAST, -0.1), 0.3);
    s.set(20., 4., RED);
    s.line(7., 7., 6., 9., lit(ROAST, -0.3));
    s.line(15., 7., 16., 9., lit(ROAST, -0.3));
    s.outline(0.35)
}
fn porridge() -> Picture {
    let mut s = Sprite::new(12, 8);
    s.ellipse(6., 5., 5.5, 3., BOWL, 0.2);
    s.rect(1, 3, 10, 5, BOWL);
    s.ellipse(6., 3., 5., 1.7, CREAM, 0.15);
    s.outline(0.45)
}
fn grapes(c: Rgb) -> Picture {
    let mut s = Sprite::new(9, 12);
    s.line(4., 0., 5., 2., STEM);
    for [x, y] in [
        [2.5, 3.5],
        [4.5, 3.],
        [6.5, 3.5],
        [3.5, 5.5],
        [5.5, 5.5],
        [2.8, 7.4],
        [4.6, 7.6],
        [6.2, 7.2],
        [4., 9.5],
        [5.4, 9.6],
    ] {
        s.ellipse(x, y, 1.3, 1.3, c, 0.45);
    }
    s.outline(0.35)
}
fn cabbage() -> Picture {
    let mut s = Sprite::new(12, 11);
    s.ellipse(6., 6., 5.5, 4.8, CABBAGE, 0.35);
    for k in [-3., 0., 3.] {
        s.line(6., 2., 6. + k, 10., CABBAGE_DARK);
    }
    s.outline(0.45)
}
fn broken_bottles() -> Picture {
    let mut s = Sprite::new(18, 6);
    s.poly(&[[0., 5.], [4., 3.], [6., 5.]], GLASS_GREEN);
    s.poly(&[[5., 5.], [8., 1.], [10., 5.]], GLASS_BROWN);
    s.poly(&[[11., 5.], [13., 3.], [17., 5.]], GLASS_GREEN);
    s.ellipse(14.5, 2., 1.2, 1., GLASS_GREEN, 0.5);
    s.set(7., 2., lit(GLASS_BROWN, 0.5));
    s.set(3., 4., lit(GLASS_GREEN, 0.5));
    s.outline(0.3)
}
fn rolling_pin() -> Picture {
    let mut s = Sprite::new(16, 4);
    s.rect(3, 1, 12, 2, WOOD);
    s.rect(0, 1, 2, 2, WOOD_DARK);
    s.rect(13, 1, 15, 2, WOOD_DARK);
    s.line(3., 1., 12., 1., lit(WOOD, 0.25));
    s.outline(0.45)
}
fn block_toy() -> Picture {
    let mut s = Sprite::new(11, 8);
    s.rect(0, 4, 3, 7, TOY_RED);
    s.rect(4, 4, 7, 7, TOY_BLUE);
    s.rect(2, 0, 5, 3, TOY_YELLOW);
    s.rect(8, 5, 10, 7, TOY_YELLOW);
    s.outline(0.35)
}
fn grain_pile() -> Picture {
    let mut s = Sprite::new(16, 7);
    s.ellipse(8., 6., 7.5, 5., GRAIN, 0.3);
    for k in 0..12 {
        s.set((2 + (k * 7) % 13) as f64, (3 + (k * 3) % 4) as f64, lit(GRAIN, 0.3));
    }
    s.outline(0.3)
}
fn wheat_bundle() -> Picture {
    let mut s = Sprite::new(11, 20);
    for k in -4..=4 {
        s.line(5.5, 19., 5.5 + k as f64 * 0.9, 4., STRAW);
    }
    for k in (-4..=4).step_by(2) {
        s.ellipse(5.5 + k as f64 * 0.95, 3., 1., 2.5, GRAIN, 0.3);
    }
    s.rect(3, 12, 8, 13, WOOD_DARK);
    s.outline(0.3)
}
fn firewood() -> Picture {
    let mut s = Sprite::new(20, 11);
    for [x, y] in [[3., 8.], [8., 8.], [13., 8.], [17., 8.], [5.5, 4.], [10.5, 4.], [15., 4.], [8., 1.2]] {
        s.ellipse(x, y, 2.6, 2.4, WOOD_DARK, 0.1);
        s.ellipse(x, y, 1.6, 1.4, WOOD, 0.2);
    }
    s.outline(0.45)
}
fn easel() -> Picture {
    let mut s = Sprite::new(22, 34);
    s.line(4., 33., 9., 2., WOOD_DARK);
    s.line(17., 33., 12., 2., WOOD_DARK);
    s.line(11., 33., 11., 20., WOOD_DARK);
    s.rect(2, 4, 19, 19, CANVAS);
    s.rect(4, 6, 17, 11, SKY);
    s.poly(&[[4., 17.], [4., 12.], [9., 9.], [13., 12.], [17., 10.], [17., 17.]], HILL);
    s.rect(1, 19, 20, 20, WOOD);
    s.outline(0.4)
}

#[derive(Clone, Copy, PartialEq)]
enum Pose {
    Stand,
    Peck,
    Look,
    Wing,
    Front,
    Rest,
}

fn chicken(body: Rgb, pose: Pose, rooster: bool) -> Picture {
    let mut s = Sprite::new(14, 14);
    let [hx, hy] = match pose {
        Pose::Peck => [3., 9.5],
        Pose::Look => [4.5, 3.2],
        _ => [3.2, 4.],
    };
    if rooster {
        for [x, y] in [[11., 2.], [12., 4.], [12.5, 6.]] {
            s.ellipse(x, y, 1.4, 2.6, lit(body, -0.35), 0.2);
        }
    }
    s.ellipse(8., 8., 5., 3.6, body, 0.3);
    s.ellipse(hx, hy, 2.1, 2., body, 0.3);
    s.line(hx + 1., hy + 1., 6., 7., body);
    s.set(hx - 2.4, hy + 0.3, BEAK);
    s.set(hx - 3., hy + 0.6, BEAK);
    s.set(hx - 0.6, hy - 0.4, DARK);
    s.set(hx, hy - 2., COMB);
    if rooster {
        s.set(hx + 1., hy - 2.2, COMB);
        s.set(hx - 1., hy - 2., COMB);
        s.set(hx - 1.3, hy + 1.8, COMB);
    }
    s.line(7., 11., 7., 13., BEAK);
    s.line(9., 11., 9., 13., BEAK);
    s.outline(0.4)
}
fn sheep(pose: Pose) -> Picture {
    if pose == Pose::Front {
        let mut s = Sprite::new(20, 22);
        s.el(10., 11., 8.5, 7., WOOL);
        s.ellipse(10., 9., 3.2, 4., FACE, 0.2);
        s.set(8.6, 8., WHITE);
        s.set(11.4, 8., WHITE);
        s.ellipse(5.6, 6.5, 1.8, 1., FACE, 0.1);
        s.ellipse(14.4, 6.5, 1.8, 1., FACE, 0.1);
        s.rect(6, 17, 7, 21, FACE);
        s.rect(13, 17, 14, 21, FACE);
        return s.outline(0.4);
    }
    if pose == Pose::Rest {
        let mut s = Sprite::new(28, 14);
        s.el(15., 8.5, 11.5, 5., WOOL);
        s.ellipse(4., 6.5, 3., 2.6, FACE, 0.2);
        s.set(3., 5.8, WHITE);
        s.rect(9, 12, 13, 13, FACE);
        return s.outline(0.4);
    }
    let mut s = Sprite::new(30, 22);
    s.el(16., 10., 11., 7., WOOL);
    s.ellipse(5., 8., 3.2, 3.8, FACE, 0.2);
    s.set(3.8, 7., WHITE);
    s.ellipse(6.8, 5.4, 1.8, 0.9, FACE, 0.1);
    for x in [9, 12, 20, 23] {
        s.rect(x, 15, x + 1, 21, FACE);
    }
    s.outline(0.4)
}
fn rat(fur: Rgb, sitting: bool) -> Picture {
    if sitting {
        let mut s = Sprite::new(10, 11);
        s.ellipse(5., 7., 3.2, 3.6, fur, 0.3);
        s.ellipse(4., 3., 2.2, 2., fur, 0.3);
        s.set(2.5, 2.5, DARK);
        s.set(3., 0.8, lit(fur, 0.2));
        s.set(5., 0.8, lit(fur, 0.2));
        s.line(8., 10., 9.5, 8., lit(fur, 0.15));
        return s.outline(0.4);
    }
    let mut s = Sprite::new(14, 6);
    s.ellipse(7., 3.2, 4.2, 2.4, fur, 0.3);
    s.ellipse(2.8, 3., 2., 1.6, fur, 0.3);
    s.set(1.8, 2.4, DARK);
    s.set(3.2, 1.2, lit(fur, 0.25));
    s.line(11., 3.5, 13.6, 5., lit(fur, 0.2));
    s.outline(0.4)
}
fn dove(pose: Pose) -> Picture {
    let mut s = Sprite::new(10, 8);
    let peck = pose == Pose::Peck;
    s.ellipse(5.5, 4.8, 3.6, 2.4, DOVE, 0.3);
    if peck {
        s.ellipse(2., 5.5, 1.6, 1.4, DOVE, 0.3);
    } else {
        s.ellipse(2.4, 2.6, 1.6, 1.5, DOVE, 0.3);
    }
    s.poly(&[[8., 4.], [10., 2.5], [10., 5.5]], lit(DOVE, -0.25));
    if pose == Pose::Wing {
        s.poly(&[[4., 4.], [7., 0.5], [8., 3.5]], lit(DOVE, 0.2));
    }
    s.set(if peck { 0.6 } else { 1. }, if peck { 6. } else { 2.8 }, BEAK);
    s.set(if peck { 2. } else { 2.2 }, if peck { 5. } else { 2.2 }, DARK);
    s.set(4., 4.2, [74, 120, 110]);
    s.line(5., 7., 5., 7.6, RED);
    s.line(6.4, 7., 6.4, 7.6, RED);
    s.outline(0.4)
}
fn monkey() -> Picture {
    let mut s = Sprite::new(14, 16);
    let face = [196, 156, 120];
    s.line(11., 14., 13., 8., BROWN_FUR);
    s.line(13., 8., 12., 5., BROWN_FUR);
    s.ellipse(7., 10.5, 4.2, 4.5, BROWN_FUR, 0.3);
    s.ellipse(7., 4.5, 3.4, 3.3, BROWN_FUR, 0.3);
    s.ellipse(7., 5.3, 2.2, 1.8, face, 0.2);
    s.set(6., 4.5, DARK);
    s.set(8., 4.5, DARK);
    s.ellipse(3.3, 4., 1.1, 1.3, face, 0.1);
    s.ellipse(10.7, 4., 1.1, 1.3, face, 0.1);
    s.outline(0.4)
}

/// Every sprite's name, in STAND_IN_SPRITES's order.
pub const STAND_IN_SPRITE_NAMES: [&str; 40] = [
    "cherries",
    "pear",
    "plum",
    "peach",
    "olives",
    "cheeseWheel",
    "cheeseWheelCut",
    "cheeseSlice",
    "cheeseSliceHoles",
    "softCheese",
    "roastPlatter",
    "porridge",
    "grapes",
    "whiteGrapes",
    "cabbage",
    "brokenBottles",
    "rollingPin",
    "blockToy",
    "grainPile",
    "wheatBundle",
    "firewood",
    "easel",
    "monkey",
    "brownRooster",
    "brownChickenPecking",
    "brownChicken",
    "brownChickenLooking",
    "whiteChickenLooking",
    "whiteChicken",
    "whiteChickenPecking",
    "whiteRooster",
    "sheep",
    "sheepFront",
    "sheepResting",
    "brownRat",
    "blackRat",
    "blackRatSitting",
    "dove",
    "dovePecking",
    "doveWing",
];

/// STAND_IN_SPRITES: a drawn sprite by name (what src/world/detStandIns.js's tables point at), or None.
pub fn stand_in_sprite(name: &str) -> Option<Picture> {
    Some(match name {
        "cherries" => cherries(),
        "pear" => pear(),
        "plum" => plum(),
        "peach" => peach(),
        "olives" => olives(),
        "cheeseWheel" => cheese_wheel(false),
        "cheeseWheelCut" => cheese_wheel(true),
        "cheeseSlice" => cheese_slice(false),
        "cheeseSliceHoles" => cheese_slice(true),
        "softCheese" => soft_cheese(),
        "roastPlatter" => roast_platter(),
        "porridge" => porridge(),
        "grapes" => grapes(GRAPE),
        "whiteGrapes" => grapes(WHITE_GRAPE),
        "cabbage" => cabbage(),
        "brokenBottles" => broken_bottles(),
        "rollingPin" => rolling_pin(),
        "blockToy" => block_toy(),
        "grainPile" => grain_pile(),
        "wheatBundle" => wheat_bundle(),
        "firewood" => firewood(),
        "easel" => easel(),
        "monkey" => monkey(),
        "brownRooster" => chicken(FEATHER, Pose::Stand, true),
        "brownChickenPecking" => chicken(FEATHER, Pose::Peck, false),
        "brownChicken" => chicken(FEATHER, Pose::Stand, false),
        "brownChickenLooking" => chicken(FEATHER, Pose::Look, false),
        "whiteChickenLooking" => chicken(WHITE, Pose::Look, false),
        "whiteChicken" => chicken(WHITE, Pose::Stand, false),
        "whiteChickenPecking" => chicken(WHITE, Pose::Peck, false),
        "whiteRooster" => chicken(WHITE, Pose::Stand, true),
        "sheep" => sheep(Pose::Stand),
        "sheepFront" => sheep(Pose::Front),
        "sheepResting" => sheep(Pose::Rest),
        "brownRat" => rat(RAT, false),
        "blackRat" => rat(BLACK_RAT, false),
        "blackRatSitting" => rat(BLACK_RAT, true),
        "dove" => dove(Pose::Stand),
        "dovePecking" => dove(Pose::Peck),
        "doveWing" => dove(Pose::Wing),
        _ => return None,
    })
}
