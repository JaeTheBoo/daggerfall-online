//! The poses on the cloth (src/render/gambitTableDraw.js basisMatrix, standingMatrix, lyingMatrix, facingMatrix,
//! gambitPieceDraws): world/gambitMotion.js's picture of each piece laid as matrices for its card, its stand and its
//! health bar. The motion itself (the walk, the lunge, the fall, the throw) comes in as [`Pose`]s.

use super::{PieceKind, Remap, GAMBIT_BAR_GAP};
use crate::cards::motion::{ARC_HEIGHT, CARD_T, CARD_W};
use crate::gambit::{
    gambit_card_height, gambit_card_yaw, GambitPlaces, GAMBIT_CARD_FOOT, GAMBIT_CARD_SHARE, GAMBIT_MAT_LIFT,
    GAMBIT_SELECT_LIFT,
};
use crate::makers::js::{cos, hypot, sin, PI};

type V3 = [f64; 3];
/// world/gambitMotion.js gambitPileStep (dfo-worldrules cards.rs has it too; four lines are cheaper than that crate's
/// dependencies): the step from one card of `side`'s pile to the next, cells.
fn gambit_pile_step(end: bool, side: u32) -> [f64; 2] {
    match (end, side == 0) {
        (true, true) => [-0.22, 0.0],
        (true, false) => [0.22, 0.0],
        (false, true) => [0.0, -0.22],
        (false, false) => [0.0, 0.22],
    }
}

/// A column-major matrix as the JS's Float32Array.
pub type M4 = [f32; 16];

fn norm(v: V3) -> V3 {
    let m = hypot(&[v[0], v[1], v[2]]);
    let m = if m == 0.0 || m.is_nan() { 1.0 } else { m };
    [v[0] / m, v[1] / m, v[2] / m]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn smooth(k: f64) -> f64 {
    k * k * (3.0 - 2.0 * k)
}
/// A vector in the board's cells on the ground, metres.
fn on_board(p: &GambitPlaces, d: [f64; 2]) -> V3 {
    [(p.right[0] * d[0] + p.to_host[0] * d[1]) * p.cell, 0.0, (p.right[1] * d[0] + p.to_host[1] * d[1]) * p.cell]
}

/// basisMatrix: a matrix from its three axes (each scaled) and its place.
#[allow(clippy::too_many_arguments)]
pub fn basis_matrix(x: V3, y: V3, z: V3, t: V3, sx: f64, sy: f64, sz: f64) -> M4 {
    [
        x[0] * sx,
        x[1] * sx,
        x[2] * sx,
        0.0,
        y[0] * sy,
        y[1] * sy,
        y[2] * sy,
        0.0,
        z[0] * sz,
        z[1] * sz,
        z[2] * sz,
        0.0,
        t[0],
        t[1],
        t[2],
        1.0,
    ]
    .map(|v| v as f32)
}

/// standingMatrix: a card on its stand at `foot`, its face to its owner, its top along `up_axis`, scaled to the cell.
pub fn standing_matrix(places: &GambitPlaces, side: u32, foot: V3, up_axis: V3) -> M4 {
    let s = (GAMBIT_CARD_SHARE * places.cell) / CARD_W;
    let yaw = gambit_card_yaw(places, side);
    let across = [cos(yaw), 0.0, -sin(yaw)];
    let z = norm(up_axis);
    let d = dot(across, z);
    let x = norm([across[0] - z[0] * d, across[1] - z[1] * d, across[2] - z[2] * d]);
    let y = cross(z, x);
    let h = gambit_card_height(places.cell);
    basis_matrix(
        x,
        y,
        z,
        [foot[0] + (z[0] * h) / 2.0, foot[1] + (z[1] * h) / 2.0, foot[2] + (z[2] * h) / 2.0],
        s,
        1.0,
        s,
    )
}

/// lyingMatrix: a card face up at `pos`, its top away from its owner, turned `spin` more.
pub fn lying_matrix(places: &GambitPlaces, side: u32, pos: V3, spin: f64) -> M4 {
    let s = (GAMBIT_CARD_SHARE * places.cell) / CARD_W;
    let yaw = gambit_card_yaw(places, side) + spin;
    basis_matrix([cos(yaw), 0.0, -sin(yaw)], [0.0, 1.0, 0.0], [sin(yaw), 0.0, cos(yaw)], pos, s, 1.0, s)
}

/// facingMatrix: a face turned to `eye` about the vertical, its foot's middle at `at` (its left foot with `left`),
/// `w` wide and `h` tall.
pub fn facing_matrix(at: V3, eye: V3, w: f64, h: f64, left: bool) -> M4 {
    let to = norm([eye[0] - at[0], 0.0, eye[2] - at[2]]);
    let z = if hypot(&[to[0], to[2]]) > 1e-6 { to } else { [0.0, 0.0, 1.0] };
    let y = [0.0, 1.0, 0.0];
    let x = cross(y, z);
    let o = if left { at } else { [at[0] - (x[0] * w) / 2.0, at[1], at[2] - (x[2] * w) / 2.0] };
    basis_matrix(x, y, z, o, w, h, 1.0)
}

/// A card's slide to its owner's pile: the pile's first spot, this card's place in it, the slide's progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pile {
    pub at: [f64; 2],
    pub index: f64,
    pub k: f64,
}
/// A fall: away along `dir` (cells; none: back from its owner's eye), its progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub dir: [f64; 2],
    pub k: f64,
}
/// The muster's throw from `from` (cells), its progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thrown {
    pub from: [f64; 2],
    pub k: f64,
}

/// One piece's pose this frame (world/gambitMotion.js's, or a look's piece standing still).
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub id: i64,
    pub kind: PieceKind,
    /// Its cell, fractional while it walks.
    pub at: [f64; 2],
    pub shake: Option<[f64; 2]>,
    pub tip: Option<[f64; 2]>,
    pub hp: f64,
    pub max_hp: f64,
    pub flash: bool,
    pub glow: bool,
    pub pile: Option<Pile>,
    pub fall: Option<Fall>,
    pub thrown: Option<Thrown>,
}

/// A health bar: its foot's middle, its width (m) and the share of it filled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub at: V3,
    pub width: f64,
    pub share: f64,
}

/// One card's place this frame: its plate's matrix, its stand's foot (None while thrown, fallen flat or piled), its
/// bar (None off its stand) and its atlas.
#[derive(Clone, Debug, PartialEq)]
pub struct PieceDraw {
    pub piece: Pose,
    pub plate: M4,
    pub disc: Option<V3>,
    pub bar: Option<Bar>,
    pub remap: Option<Remap>,
}

/// gambitPieceDraws: every card's place this frame; `selected` the chosen piece's id (lifted off its stand).
pub fn gambit_piece_draws(places: &GambitPlaces, poses: &[Pose], selected: Option<i64>) -> Vec<PieceDraw> {
    let h = gambit_card_height(places.cell);
    let felt = places.top - GAMBIT_MAT_LIFT;
    poses
        .iter()
        .map(|p| {
            let side = p.kind.side;
            let base = places.at_f(p.at[0], p.at[1]);
            let shake = on_board(places, p.shake.unwrap_or([0.0, 0.0]));
            let lift = if Some(p.id) == selected { GAMBIT_SELECT_LIFT } else { 0.0 };
            let foot = [base[0] + shake[0], places.top + GAMBIT_CARD_FOOT + lift, base[2] + shake[2]];
            let mut disc = false;
            let mut bar = None;
            let remap = if p.flash {
                Some(Remap::Hurt)
            } else if p.glow {
                Some(Remap::Glow)
            } else {
                None
            };
            let plate = if let Some(pile) = p.pile {
                let step = gambit_pile_step(places.end, side);
                let spot = places.at_f(pile.at[0] + step[0] * pile.index, pile.at[1] + step[1] * pile.index);
                let rest_y = felt + CARD_T * (pile.index + 1.0);
                let k = smooth(pile.k);
                lying_matrix(
                    places,
                    side,
                    [
                        foot[0] + (spot[0] - foot[0]) * k,
                        foot[1] + (rest_y - foot[1]) * k,
                        foot[2] + (spot[2] - foot[2]) * k,
                    ],
                    0.0,
                )
            } else if let Some(fall) = p.fall {
                let back = [0.0, if side == 0 { -1.0 } else { 1.0 }];
                let away = if hypot(&[fall.dir[0], fall.dir[1]]) > 0.0 {
                    norm(on_board(places, fall.dir))
                } else {
                    norm(on_board(places, back))
                };
                let th = (smooth(fall.k) * PI) / 2.0;
                disc = true;
                standing_matrix(places, side, foot, [sin(th) * away[0], cos(th), sin(th) * away[2]])
            } else if let Some(t) = p.thrown {
                let from = places.at_f(t.from[0], t.from[1]);
                let k = smooth(t.k);
                let pos = [
                    from[0] + (foot[0] - from[0]) * k,
                    foot[1] + (from[1] - foot[1]) * (1.0 - k) + sin(PI * t.k) * ARC_HEIGHT,
                    from[2] + (foot[2] - from[2]) * k,
                ];
                let rise = 0f64.max((t.k - 0.7) / 0.3);
                if rise <= 0.0 {
                    lying_matrix(places, side, pos, (1.0 - t.k) * 0.6)
                } else {
                    let lying = norm(on_board(places, [0.0, if side == 0 { -1.0 } else { 1.0 }]));
                    let th = smooth(rise) * (PI / 2.0);
                    standing_matrix(places, side, pos, [lying[0] * cos(th), sin(th), lying[2] * cos(th)])
                }
            } else {
                let tip = on_board(places, p.tip.unwrap_or([0.0, 0.0]));
                disc = true;
                bar = Some(Bar {
                    at: [foot[0] + tip[0], foot[1] + h + GAMBIT_BAR_GAP, foot[2] + tip[2]],
                    width: GAMBIT_CARD_SHARE * places.cell,
                    share: (p.hp / p.max_hp.max(1.0)).clamp(0.0, 1.0),
                });
                standing_matrix(places, side, foot, [tip[0], h, tip[2]])
            };
            PieceDraw {
                piece: p.clone(),
                plate,
                disc: disc.then_some([base[0] + shake[0], places.top, base[2] + shake[2]]),
                bar,
                remap,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gambit::gambit_places;

    fn pose(id: i64) -> Pose {
        Pose {
            id,
            kind: PieceKind { side: 0, king: false, unit: 1 },
            at: [3.0, 4.0],
            shake: None,
            tip: None,
            hp: 5.0,
            max_hp: 10.0,
            flash: false,
            glow: false,
            pile: None,
            fall: None,
            thrown: None,
        }
    }

    #[test]
    fn standing_lifted_when_chosen_with_a_bar() {
        let p = gambit_places([0.0, 0.8, 0.0], 0.0, [0.0, 0.0, 2.0], false);
        let d = gambit_piece_draws(&p, &[pose(1), pose(2)], Some(2));
        assert_eq!(d[0].bar.map(|b| b.share), Some(0.5));
        assert!(d[1].plate[13] > d[0].plate[13], "the chosen card lifted");
        assert_eq!(d[0].disc.map(|x| x[1]), Some(p.top));
        let piled = Pose { pile: Some(Pile { at: [0.0, 0.0], index: 2.0, k: 1.0 }), flash: true, ..pose(3) };
        let d = gambit_piece_draws(&p, &[piled], None);
        assert!(d[0].disc.is_none() && d[0].bar.is_none());
        assert_eq!(d[0].remap, Some(Remap::Hurt));
        assert!((d[0].plate[13] as f64 - (p.top - GAMBIT_MAT_LIFT + 3.0 * CARD_T)).abs() < 1e-6);
    }

    #[test]
    fn facing_turns_to_the_eye() {
        let m = facing_matrix([0.0, 0.0, 0.0], [0.0, 0.0, 5.0], 2.0, 1.0, false);
        assert_eq!(&m[8..11], &[0.0, 0.0, 1.0]);
        assert_eq!(m[12], -1.0);
        let m = facing_matrix([0.0, 0.0, 0.0], [0.0, 3.0, 0.0], 2.0, 1.0, true);
        assert_eq!(&m[8..11], &[0.0, 0.0, 1.0], "an eye straight over: +Z");
    }
}
