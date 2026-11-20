//! The King's Gambit panel's rules (`src/ui/gambitTableHud.js`): a unit's card, a tier's step, the recruit grid's
//! order, a piece's range on the cloth, the stake picks the purse and the night allow, what the information box shows,
//! and the board's own keys. The panel's model (`gambitHudModel`) is [`super::gambit_hud_model`], over the panel's
//! words ([`super::gambit_table_words`]); the painter is the drawing thread's.

use dfo_arena::card::sources::FOE_CARDS;
use dfo_arena::gambit::law::{
    distance, foes_in_range, has_line_of_sight, hazard_at, kg_roster, piece_at, piece_by_id, range_of, tile_at,
    warnings_arm_at, GambitHazard, GambitPiece, GambitState, KG_COLS, KG_ROWS, TILE_FLOOR,
};
use dfo_arena::gambit::patrons::GambitTier;
use dfo_arena::gambit::session::{stake_of, GAMBIT_STAKE_MULTS};

/// `unitCardId(id)`: the card a unit stands as, or None.
pub fn unit_card_id(id: i64) -> Option<&'static str> {
    FOE_CARDS.iter().find(|f| f.0 == id).map(|f| f.1)
}

/// `tierStep(key)`: a tier's place on its four-step mark, 1 for a key it does not know.
pub fn tier_step(key: &str) -> i64 {
    ["amateur", "seasoned", "veteran", "grandmaster"].iter().position(|k| *k == key).map_or(1, |i| i as i64 + 1)
}

/// `gridOrder()`: the roster's ids by cost, then by the name the player reads (UTF-16 order), then by id.
pub fn grid_order(name: &impl Fn(i64) -> String) -> Vec<i64> {
    let mut rows: Vec<(i64, i64, Vec<u16>)> =
        kg_roster().iter().map(|u| (u.cost, u.id, name(u.id).encode_utf16().collect())).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.cmp(&b.2)).then(a.1.cmp(&b.1)));
    rows.into_iter().map(|r| r.1).collect()
}

/// `rangeCells(st, p)`: the floor cells a piece's blow or shot reaches from where it stands - a ranged piece's past
/// the first step only along a sight line.
pub fn range_cells(st: &GambitState, p: &GambitPiece) -> Vec<[i64; 2]> {
    let reach = range_of(p);
    let mut out = Vec::new();
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let d = distance(p.col, p.row, c, r);
            if d < 1 || d > reach || tile_at(&st.tiles, c, r) != TILE_FLOOR {
                continue;
            }
            if p.ranged && d > 1 && !has_line_of_sight(&st.tiles, p.col, p.row, c, r) {
                continue;
            }
            out.push([c, r]);
        }
    }
    out
}

/// Why a stake pick is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StakeWhy {
    /// More gold than the purse holds (`stakePurse`).
    Purse,
    /// More than the regular has left to lose tonight (`stakeNight`).
    Night,
}

/// One stake pick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StakePick {
    pub m: f64,
    pub gold: f64,
    pub why: Option<StakeWhy>,
    /// The chosen pick, and lawful.
    pub chosen: bool,
}

/// `stakePicks(r, purse, chosen)`: each multiplier's gold, lawful or the reason it is not.
pub fn stake_picks(tier: &GambitTier, night_left: f64, purse: f64, chosen: Option<f64>) -> Vec<StakePick> {
    GAMBIT_STAKE_MULTS
        .iter()
        .map(|&m| {
            let gold = stake_of(tier, m);
            let why = if gold > purse {
                Some(StakeWhy::Purse)
            } else if gold > night_left {
                Some(StakeWhy::Night)
            } else {
                None
            };
            StakePick { m, gold, why, chosen: chosen == Some(m) && why.is_none() }
        })
        .collect()
}

/// A cell's hazard as the box words it: the tile, the hazard and the round its warnings arm.
#[derive(Debug, Clone, PartialEq)]
pub struct CellHazard {
    pub tile: i64,
    pub hazard: Option<GambitHazard>,
    pub arms_at: i64,
}

/// What the information box shows.
#[derive(Debug, Clone, PartialEq)]
pub enum InfoBox {
    /// A piece: its card (a unit's), its crown index (a king's), the foes it can strike now (ids), its cell's hazard.
    Piece { id: i64, card: Option<&'static str>, crown_side: Option<i64>, foes: Vec<i64>, hazard: Option<CellHazard> },
    /// An empty cell.
    Cell { col: i64, row: i64, words: CellHazard },
}

/// What a press or a hover asks the box for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoAsk {
    Piece(i64),
    Cell(i64, i64),
}

/// `infoBox(st, info, ...)` without its words: the piece or the cell the box shows, or None (a piece gone, a cell off
/// the board). A cell with a piece shows the piece.
pub fn info_box(st: &GambitState, info: InfoAsk) -> Option<InfoBox> {
    match info {
        InfoAsk::Piece(id) => {
            let pc = piece_by_id(&st.pieces, id)?;
            let hazard = hazard_at(&st.hazards, pc.col, pc.row).map(|h| CellHazard {
                tile: tile_at(&st.tiles, pc.col, pc.row),
                hazard: Some(h.clone()),
                arms_at: warnings_arm_at(st.round),
            });
            Some(InfoBox::Piece {
                id: pc.id,
                card: if pc.king { None } else { unit_card_id(pc.unit) },
                crown_side: pc.king.then_some(pc.side),
                foes: foes_in_range(st, pc).iter().map(|x| x.id).collect(),
                hazard,
            })
        }
        InfoAsk::Cell(c, r) => {
            if tile_at(&st.tiles, c, r) < 0 {
                return None;
            }
            if let Some(pc) = piece_at(&st.pieces, c, r) {
                return info_box(st, InfoAsk::Piece(pc.id));
            }
            let words = CellHazard {
                tile: tile_at(&st.tiles, c, r),
                hazard: hazard_at(&st.hazards, c, r).cloned(),
                arms_at: warnings_arm_at(st.round),
            };
            Some(InfoBox::Cell { col: c, row: r, words })
        }
    }
}

/// `GAMBIT_CURSOR_KEYS`: the arrows and the d-pad (src/ui/plus/plusPad.js DPAD_CODES) to the arrow each steps.
pub const GAMBIT_CURSOR_KEYS: [(&str, &str); 8] = [
    ("ArrowLeft", "ArrowLeft"),
    ("ArrowRight", "ArrowRight"),
    ("ArrowUp", "ArrowUp"),
    ("ArrowDown", "ArrowDown"),
    ("JoystickAxis6Button1", "ArrowLeft"),
    ("JoystickAxis6Button0", "ArrowRight"),
    ("JoystickAxis7Button0", "ArrowUp"),
    ("JoystickAxis7Button1", "ArrowDown"),
];
pub const GAMBIT_PRESS_KEYS: [&str; 4] = ["Enter", "NumpadEnter", "Space", "JoystickButton0"];
pub const GAMBIT_CANCEL_KEYS: [&str; 2] = ["Escape", "JoystickButton1"];

/// `gambitBoardKey(code)`: the arrow a code steps, 'press', 'cancel', or None.
pub fn gambit_board_key(code: &str) -> Option<&'static str> {
    if let Some(k) = GAMBIT_CURSOR_KEYS.iter().find(|k| k.0 == code) {
        return Some(k.1);
    }
    if GAMBIT_PRESS_KEYS.contains(&code) {
        return Some("press");
    }
    GAMBIT_CANCEL_KEYS.contains(&code).then_some("cancel")
}

/// `boardCursorStep(at, key)`: the cell an arrow moves the cursor to; the board's edges hold it.
pub fn board_cursor_step(at: [i64; 2], key: &str) -> [i64; 2] {
    let d = match key {
        "ArrowLeft" => [-1, 0],
        "ArrowRight" => [1, 0],
        "ArrowUp" => [0, -1],
        "ArrowDown" => [0, 1],
        _ => return at,
    };
    [(at[0] + d[0]).clamp(0, KG_COLS - 1), (at[1] + d[1]).clamp(0, KG_ROWS - 1)]
}
