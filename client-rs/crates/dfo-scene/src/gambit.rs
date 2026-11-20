//! King's Gambit's board on the card table's felt (`src/world/gambitCloth.js`): where the board lies for the host in
//! their chair (a cell's centre, the cell under a point, its corners), the built board's sizes, the cell a ray presses,
//! the seated eye's lean over the board, and the yaw a side's cards lie at.

use crate::makers::js::{atan2, cos, hypot, sin};

/// The card table and the card (src/world/card/cardTableProp.js, src/world/card/cardMotion.js) and the board (src/net/kingsGambit.js), metres and cells.
const CARD_TABLE_W: f64 = 1.5;
const CARD_TABLE_D: f64 = 1.0;
const CARD_TABLE_RAIL: f64 = 0.04;
const CARD_W: f64 = 0.063;
const CARD_L: f64 = 0.088;
pub const KG_COLS: i32 = 15;
pub const KG_ROWS: i32 = 13;
pub const KG_TILE_WALL: u8 = 1;
pub const KG_TILE_PILLAR: u8 = 2;

/// The felt inside the rail: its long and its short side.
pub const GAMBIT_FELT_LONG: f64 = CARD_TABLE_W - 2.0 * CARD_TABLE_RAIL;
pub const GAMBIT_FELT_SHORT: f64 = CARD_TABLE_D - 2.0 * CARD_TABLE_RAIL;
/// The mat over the felt, and a piece's card over the mat: each its own plane so none flickers.
pub const GAMBIT_MAT_LIFT: f64 = 0.003;
pub const GAMBIT_CARD_LIFT: f64 = 0.0015;
/// A piece's card's width, a share of the cell.
pub const GAMBIT_CARD_SHARE: f64 = 0.64;
/// The built board: a wall's height, a pillar's height and radius (a share of the cell), the water's drop.
pub const GAMBIT_WALL_H: f64 = 0.024;
pub const GAMBIT_PILLAR_H: f64 = 0.042;
pub const GAMBIT_PILLAR_R: f64 = 0.34;
pub const GAMBIT_WATER_DROP: f64 = 0.0025;
/// The stand: a disc this share of a cell across and this high, the card's slot, the chosen piece's lift.
pub const GAMBIT_DISC_SHARE: f64 = 0.84;
pub const GAMBIT_DISC_H: f64 = 0.006;
pub const GAMBIT_SLOT_DEPTH: f64 = 0.003;
pub const GAMBIT_SELECT_LIFT: f64 = 0.01;
/// A standing card's foot over the mat: on its disc, in its slot.
pub const GAMBIT_CARD_FOOT: f64 = GAMBIT_DISC_H - GAMBIT_SLOT_DEPTH;
/// The lean's pitch down, and the share of the clear screen the board's box may fill.
pub const GAMBIT_LEAN_PITCH: f64 = (55.0 * std::f64::consts::PI) / 180.0;
pub const GAMBIT_LEAN_FILL: f64 = 0.94;

/// A standing card's height on a board of `cell`: the card's own 63:88 at GAMBIT_CARD_SHARE of the cell.
pub fn gambit_card_height(cell: f64) -> f64 {
    (GAMBIT_CARD_SHARE * cell * CARD_L) / CARD_W
}

/// The board on one table for one host (gambitPlaces).
#[derive(Clone, Debug, PartialEq)]
pub struct GambitPlaces {
    /// Whether the host sits at an end of the table.
    pub end: bool,
    pub cell: f64,
    /// The mat's height.
    pub top: f64,
    /// The columns' and the rows' unit directions on the ground (x, z).
    pub right: [f64; 2],
    pub to_host: [f64; 2],
    pub width: f64,
    pub depth: f64,
    /// The board's corners on the mat, the host's left foot first, round to the head.
    pub corners: [[f64; 3]; 4],
    cx: f64,
    cz: f64,
}

impl GambitPlaces {
    fn point(&self, u: f64, v: f64) -> [f64; 3] {
        [self.cx + self.right[0] * u + self.to_host[0] * v, self.top, self.cz + self.right[1] * u + self.to_host[1] * v]
    }
    /// A cell's centre on the mat.
    pub fn at(&self, c: i32, r: i32) -> [f64; 3] {
        self.at_f(c as f64, r as f64)
    }
    /// A point at fractional cell coordinates (the JS's `at` takes any number: a cell's edge, a piece mid-walk).
    pub fn at_f(&self, c: f64, r: f64) -> [f64; 3] {
        self.point((c - (KG_COLS - 1) as f64 / 2.0) * self.cell, (r - (KG_ROWS - 1) as f64 / 2.0) * self.cell)
    }
    /// The cell under a point of the table, or None off the board.
    pub fn cell_at(&self, p: [f64; 3]) -> Option<[i32; 2]> {
        let (ux, uz) = (p[0] - self.cx, p[2] - self.cz);
        let c = ((ux * self.right[0] + uz * self.right[1]) / self.cell + KG_COLS as f64 / 2.0).floor();
        let r = ((ux * self.to_host[0] + uz * self.to_host[1]) / self.cell + KG_ROWS as f64 / 2.0).floor();
        (c >= 0.0 && c < KG_COLS as f64 && r >= 0.0 && r < KG_ROWS as f64).then_some([c as i32, r as i32])
    }
}

/// gambitPlaces: the board on the table at `centre` (axis yaw `axis_yaw`) for the host at `host_feet`. `flip` lays it
/// for an online game's guest, who reads the board turned about its middle.
pub fn gambit_places(centre: [f64; 3], axis_yaw: f64, host_feet: [f64; 3], flip: bool) -> GambitPlaces {
    let along = [sin(axis_yaw), cos(axis_yaw)];
    let across = [cos(axis_yaw), -sin(axis_yaw)];
    let (dx, dz) = (host_feet[0] - centre[0], host_feet[2] - centre[2]);
    let da = dx * along[0] + dz * along[1];
    let dq = dx * across[0] + dz * across[1];
    let end = da.abs() > dq.abs();
    let sign = |v: f64| if v < 0.0 { -1.0 } else { 1.0 };
    let way = if flip { -1.0 } else { 1.0 };
    let to_host = if end {
        [along[0] * sign(da) * way, along[1] * sign(da) * way]
    } else {
        [across[0] * sign(dq) * way, across[1] * sign(dq) * way]
    };
    let right = [-to_host[1], to_host[0]];
    let cell = if end { GAMBIT_FELT_SHORT / KG_COLS as f64 } else { GAMBIT_FELT_SHORT / KG_ROWS as f64 };
    let (w, d) = (KG_COLS as f64 * cell, KG_ROWS as f64 * cell);
    let mut p = GambitPlaces {
        end,
        cell,
        top: centre[1] + GAMBIT_MAT_LIFT,
        right,
        to_host,
        width: w,
        depth: d,
        corners: [[0.0; 3]; 4],
        cx: centre[0],
        cz: centre[2],
    };
    p.corners = [
        p.point(-w / 2.0, d / 2.0),
        p.point(w / 2.0, d / 2.0),
        p.point(w / 2.0, -d / 2.0),
        p.point(-w / 2.0, -d / 2.0),
    ];
    p
}

/// A piece on the board: its id, column and row.
#[derive(Clone, Copy, Debug)]
pub struct GambitPiece {
    pub id: Option<u32>,
    pub col: i32,
    pub row: i32,
}

/// gambitPressCell: the cell a ray from `eye` along `dir` presses - the nearest of a standing card's face, a wall's or a
/// pillar's top, and the mat - or None off the board. `tiles` is row-major; `selected` the chosen piece's id.
pub fn gambit_press_cell(
    places: &GambitPlaces,
    tiles: &[u8],
    pieces: &[GambitPiece],
    eye: [f64; 3],
    dir: [f64; 3],
    selected: Option<u32>,
) -> Option<[i32; 2]> {
    let mut best: Option<(f64, [i32; 2])> = None;
    let mut take = |t: f64, cell: [i32; 2]| {
        if t > 0.0 && best.is_none_or(|(b, _)| t < b) {
            best = Some((t, cell));
        }
    };
    let plane_y = |y: f64| if dir[1].abs() > 1e-9 { (y - eye[1]) / dir[1] } else { -1.0 };
    let point_at = |t: f64| [eye[0] + dir[0] * t, eye[1] + dir[1] * t, eye[2] + dir[2] * t];
    let local = |p: [f64; 3], c: i32, r: i32| {
        let o = places.at(c, r);
        let (dx, dz) = (p[0] - o[0], p[2] - o[2]);
        [
            (dx * places.right[0] + dz * places.right[1]) / places.cell,
            (dx * places.to_host[0] + dz * places.to_host[1]) / places.cell,
        ]
    };
    let (h, half) = (gambit_card_height(places.cell), GAMBIT_CARD_SHARE / 2.0);
    for p in pieces {
        let (o, n) = (places.at(p.col, p.row), places.to_host);
        let den = dir[0] * n[0] + dir[2] * n[1];
        if den.abs() < 1e-9 {
            continue;
        }
        let t = ((o[0] - eye[0]) * n[0] + (o[2] - eye[2]) * n[1]) / den;
        let q = point_at(t);
        let [u, _] = local(q, p.col, p.row);
        let lift = if p.id.is_some() && p.id == selected { GAMBIT_SELECT_LIFT } else { 0.0 };
        let y = q[1] - (places.top + GAMBIT_CARD_FOOT + lift);
        if u.abs() <= half && y >= 0.0 && y <= h {
            take(t, [p.col, p.row]);
        }
    }
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let tile = tiles.get((r * KG_COLS + c) as usize).copied();
            let wall = tile == Some(KG_TILE_WALL);
            if !wall && tile != Some(KG_TILE_PILLAR) {
                continue;
            }
            let t = plane_y(places.top + if wall { GAMBIT_WALL_H } else { GAMBIT_PILLAR_H });
            if t <= 0.0 {
                continue;
            }
            let [u, v] = local(point_at(t), c, r);
            if if wall { u.abs() <= 0.5 && v.abs() <= 0.5 } else { hypot(&[u, v]) <= GAMBIT_PILLAR_R } {
                take(t, [c, r]);
            }
        }
    }
    let tm = plane_y(places.top);
    if tm > 0.0 {
        if let Some(cell) = places.cell_at(point_at(tm)) {
            take(tm, cell);
        }
    }
    best.map(|(_, c)| c)
}

/// The clear part of the screen, shares of the world's view, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearScreen {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}
const WHOLE: ClearScreen = ClearScreen { x0: 0.0, x1: 1.0, y0: 0.0, y1: 1.0 };

/// The lean's answer: the eye, its forward, and the board's projected box (x0, x1, y0, y1, the projection's units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GambitLean {
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    pub bx: [f64; 4],
}

/// gambitLean: the seated eye moved over the host's edge of the board and pitched down until the board's corners and
/// its head row's standing cards fill the clear screen, centred - fitted in 24 rounds. A clear screen with no extent
/// is the whole view.
pub fn gambit_lean(
    places: &GambitPlaces,
    aspect: f64,
    fov_y: f64,
    clear: Option<ClearScreen>,
    pitch: f64,
) -> GambitLean {
    let clear = clear.filter(|c| c.x1 - c.x0 > 0.0 && c.y1 - c.y0 > 0.0).unwrap_or(WHOLE);
    let f = [-places.to_host[0] * cos(pitch), -sin(pitch), -places.to_host[1] * cos(pitch)];
    let rt = [places.right[0], 0.0, places.right[1]];
    let up = [f[1] * rt[2] - f[2] * rt[1], f[2] * rt[0] - f[0] * rt[2], f[0] * rt[1] - f[1] * rt[0]];
    let ty = libm::tan(fov_y / 2.0);
    let tx = ty * aspect;
    let h = gambit_card_height(places.cell);
    let c = &places.corners;
    let pts = [c[0], c[1], c[2], c[3], [c[2][0], c[2][1] + h, c[2][2]], [c[3][0], c[3][1] + h, c[3][2]]];
    let centre = [(c[0][0] + c[2][0]) / 2.0, places.top, (c[0][2] + c[2][2]) / 2.0];
    let (cx0, cx1, cy0, cy1) = (clear.x0 * 2.0 - 1.0, clear.x1 * 2.0 - 1.0, 1.0 - clear.y1 * 2.0, 1.0 - clear.y0 * 2.0);
    let (mut dist, mut sx, mut sy) = (1.0f64, 0.0f64, 0.0f64);
    let eye_of = |dist: f64, sx: f64, sy: f64| -> [f64; 3] {
        std::array::from_fn(|i| centre[i] - f[i] * dist + rt[i] * sx + up[i] * sy)
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let bx = |e: [f64; 3]| {
        let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for p in &pts {
            let d = [p[0] - e[0], p[1] - e[1], p[2] - e[2]];
            let z = dot(d, f).max(1e-6);
            let (x, y) = (dot(d, rt) / (z * tx), dot(d, up) / (z * ty));
            b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)];
        }
        b
    };
    for _ in 0..24 {
        let b = bx(eye_of(dist, sx, sy));
        let k =
            ((b[1] - b[0]) / ((cx1 - cx0) * GAMBIT_LEAN_FILL)).max((b[3] - b[2]) / ((cy1 - cy0) * GAMBIT_LEAN_FILL));
        dist *= k.clamp(0.5, 2.0);
        let n = bx(eye_of(dist, sx, sy));
        sx -= (cx0 + cx1 - (n[0] + n[1])) / 2.0 * dist * tx;
        sy -= (cy0 + cy1 - (n[2] + n[3])) / 2.0 * dist * ty;
    }
    let eye = eye_of(dist, sx, sy);
    GambitLean { eye, fwd: f, bx: bx(eye) }
}

/// gambitCardYaw: the yaw a side's cards lie at, each side's top away from its owner (side 0 the host's).
pub fn gambit_card_yaw(places: &GambitPlaces, side: u32) -> f64 {
    atan2(places.to_host[0], places.to_host[1]) + if side == 0 { std::f64::consts::PI } else { 0.0 }
}
