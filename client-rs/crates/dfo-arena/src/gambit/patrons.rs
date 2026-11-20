//! The innkeeper's play at a regular's chair (`src/systems/gambit/gambitPatrons.js`): a regular's tier by its seed, its
//! army at the deal, and its choice each action (AiAction), every score at float32 as the mod keeps it.

use super::law::{
    auto_fill, cell_index, draw_below, foes_in_range, gambit_act, hazard_at, hazard_damage, new_gambit_with,
    next_double, path_map, reachable, target_in_range, Checked, GambitCmd, GambitEvent, GambitPiece, GambitState,
    RandError, Step, KG_POINT_BUDGET, KG_POTIONS_PER_SIDE, KG_UNREACHABLE,
};
use dfo_motor::jsmath::fround as f32;

/// A tier (`GAMBIT_TIERS`' rows): its key, least stake, points fielded, potions and share of blunders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GambitTier {
    /// The key.
    pub key: &'static str,
    /// The least stake a regular of it sits down for.
    pub stake: i64,
    /// The points the regular fields.
    pub budget: i64,
    /// The potions held.
    pub potions: i64,
    /// The share of its actions that are blunders.
    pub blunder: f64,
}

/// `GAMBIT_TIERS`, in the mod's order.
pub const GAMBIT_TIERS: [GambitTier; 4] = [
    GambitTier { key: "amateur", stake: 10, budget: 220, potions: 2, blunder: 0.35 },
    GambitTier { key: "seasoned", stake: 50, budget: 300, potions: 3, blunder: 0.15 },
    GambitTier { key: "veteran", stake: 200, budget: 360, potions: 3, blunder: 0.05 },
    GambitTier { key: "grandmaster", stake: 1000, budget: 450, potions: 4, blunder: 0.0 },
];
/// `GAMBIT_TIER_HASH`.
pub const GAMBIT_TIER_HASH: [i32; 2] = [73_856_093, 0x0127_409f];
/// `GAMBIT_TIER_BANDS`.
pub const GAMBIT_TIER_BANDS: [i32; 3] = [40, 75, 93];
/// `GAMBIT_BLUNDER_STRIKE`.
pub const GAMBIT_BLUNDER_STRIKE: f64 = 0.5;
/// `GAMBIT_POTION_LINE.king`.
pub const GAMBIT_POTION_LINE_KING: f64 = 0.5;
/// `GAMBIT_POTION_LINE.other`.
pub const GAMBIT_POTION_LINE_OTHER: f64 = 0.3;
/// `GAMBIT_BLOW_WEIGHTS.king`.
pub const GAMBIT_BLOW_WEIGHT_KING: f64 = 40.0;
/// `GAMBIT_BLOW_WEIGHTS.kill`.
pub const GAMBIT_BLOW_WEIGHT_KILL: f64 = 30.0;
/// `GAMBIT_MOVE_WEIGHTS`: alarm, flee, stay, reach, king, space, spaceMax, close.
pub mod move_weights {
    /// `alarm`.
    pub const ALARM: i64 = 4;
    /// `flee`.
    pub const FLEE: f64 = 5.0;
    /// `stay`.
    pub const STAY: f64 = -100.0;
    /// `reach`.
    pub const REACH: f64 = 50.0;
    /// `king`.
    pub const KING: f64 = 20.0;
    /// `space`.
    pub const SPACE: f64 = 0.5;
    /// `spaceMax`.
    pub const SPACE_MAX: i64 = 20;
    /// `close`.
    pub const CLOSE: f64 = 3.0;
}
/// `GAMBIT_HAZARD_PENALTY.warning`.
pub const GAMBIT_HAZARD_PENALTY_WARNING: f64 = 8.0;
/// `GAMBIT_HAZARD_PENALTY.active`.
pub const GAMBIT_HAZARD_PENALTY_ACTIVE: f64 = 40.0;
/// `GAMBIT_JITTER`.
pub const GAMBIT_JITTER: f64 = 0.1;

/// `tierFor(seed)` (TierFor): the seed read as an int32, hashed, its remainder by 100 banded.
pub fn tier_for(seed: i64) -> &'static GambitTier {
    let s = seed as u32 as i32;
    let h = ((s.wrapping_mul(GAMBIT_TIER_HASH[0]) ^ GAMBIT_TIER_HASH[1]) % 100 + 100) % 100;
    let band = GAMBIT_TIER_BANDS.iter().position(|&b| h < b).unwrap_or(GAMBIT_TIERS.len() - 1);
    &GAMBIT_TIERS[band]
}

/// `regularArmy(tier, rand32)`: Auto-filled to the tier's points, or None for a source that is not one.
pub fn regular_army(tier: &GambitTier, rand32: &mut dyn FnMut() -> f64) -> Option<Vec<i64>> {
    auto_fill(&[], tier.budget, rand32)
}

/// `dealRegular({army, tier, rand32})`: the player the host, the regular the guest; the regular's army first, then the
/// board, off one source. None where the law refuses.
pub fn deal_regular(army: &[i64], tier: &GambitTier, rand32: &mut dyn FnMut() -> f64) -> Option<GambitState> {
    let theirs = regular_army(tier, rand32)?;
    new_gambit_with([army, &theirs], rand32, [KG_POTIONS_PER_SIDE, tier.potions], [KG_POINT_BUDGET, tier.budget])
}

fn value(r: &mut Checked) -> Result<f64, RandError> {
    Ok(f32(next_double(r)?))
}
fn nearest_path(maps: &[Vec<i64>], c: i64, r: i64) -> i64 {
    let i = cell_index(c, r) as usize;
    maps.iter().fold(KG_UNREACHABLE, |m, d| m.min(d.get(i).copied().unwrap_or(KG_UNREACHABLE)))
}
fn hazard_penalty(st: &GambitState, c: i64, r: i64) -> f64 {
    match hazard_at(&st.hazards, c, r) {
        None => 0.0,
        Some(h) if h.active => GAMBIT_HAZARD_PENALTY_ACTIVE,
        Some(_) => GAMBIT_HAZARD_PENALTY_WARNING,
    }
}

fn blunder(st: &GambitState, mine: &[&GambitPiece], r: &mut Checked) -> Result<Option<GambitCmd>, RandError> {
    let p = mine[draw_below(mine.len() as u64, r)? as usize];
    let foes = foes_in_range(st, p);
    if !foes.is_empty() && value(r)? < f32(GAMBIT_BLUNDER_STRIKE) {
        let t = foes[draw_below(foes.len() as u64, r)? as usize];
        return Ok(Some(GambitCmd::Attack { piece: p.id, target: t.id }));
    }
    let cells = reachable(st, p);
    if cells.is_empty() {
        return Ok(None);
    }
    let [col, row] = cells[draw_below(cells.len() as u64, r)? as usize];
    Ok(Some(GambitCmd::Move { piece: p.id, col, row }))
}

fn escape_cell(
    st: &GambitState,
    p: &GambitPiece,
    maps: &[Vec<i64>],
    r: &mut Checked,
) -> Result<Option<[i64; 2]>, RandError> {
    let mut best = f64::NEG_INFINITY;
    let mut cell = None;
    for [c, row] in reachable(st, p) {
        if hazard_at(&st.hazards, c, row).is_some() {
            continue;
        }
        let near = nearest_path(maps, c, row) as f64;
        let score = f32((if p.king { near } else { -near }) + f32(value(r)? * f32(GAMBIT_JITTER)));
        if score > best {
            best = score;
            cell = Some([c, row]);
        }
    }
    Ok(cell)
}

fn playable(tier: &GambitTier) -> bool {
    (0.0..=1.0).contains(&tier.blunder)
}

/// `regularAction(state, side, tier, rand32)` (AiAction): the regular's choice, or None when it finds none. `r` is the
/// checked choices' source; its refusal is the JS's throw.
pub fn regular_action(
    st: &GambitState,
    side: i64,
    tier: &GambitTier,
    r: &mut Checked,
) -> Result<Option<GambitCmd>, RandError> {
    if !playable(tier) {
        return Ok(None);
    }
    let mine: Vec<&GambitPiece> = st.pieces.iter().filter(|p| p.side == side).collect();
    let foes: Vec<&GambitPiece> = st.pieces.iter().filter(|p| p.side != side).collect();
    if mine.is_empty() || foes.is_empty() {
        return Ok(None);
    }
    let last_action = st.actions == 1;
    if value(r)? < f32(tier.blunder) {
        return blunder(st, &mine, r);
    }
    let maps: Vec<Vec<i64>> = foes.iter().map(|f| path_map(&st.tiles, f.col, f.row)).collect();
    if st.potions.get(side as usize).is_some_and(|&n| n > 0) {
        let mut drinker = None;
        let mut low = f32(1.0);
        for p in &mine {
            let share = f32(f32(p.hp as f64) / f32(p.max_hp as f64));
            let line = if p.king { GAMBIT_POTION_LINE_KING } else { GAMBIT_POTION_LINE_OTHER };
            if share <= f32(line) && share < low {
                drinker = Some(p.id);
                low = share;
            }
        }
        if let Some(piece) = drinker {
            return Ok(Some(GambitCmd::Potion { piece }));
        }
    }
    for p in &mine {
        let Some(h) = hazard_at(&st.hazards, p.col, p.row) else { continue };
        if !h.active || !(last_action || p.hp <= hazard_damage(&h.kind)) {
            continue;
        }
        if let Some([col, row]) = escape_cell(st, p, &maps, r)? {
            return Ok(Some(GambitCmd::Move { piece: p.id, col, row }));
        }
    }
    let mut best = f64::NEG_INFINITY;
    let mut blow = None;
    for p in &mine {
        for t in foes_in_range(st, p) {
            let mut score = f32(p.atk as f64 + value(r)?);
            if t.king {
                score = f32(score + GAMBIT_BLOW_WEIGHT_KING);
            }
            if t.hp <= p.atk {
                score = f32(score + GAMBIT_BLOW_WEIGHT_KILL);
            }
            if score > best {
                best = score;
                blow = Some((p.id, t.id));
            }
        }
    }
    if let Some((piece, target)) = blow {
        return Ok(Some(GambitCmd::Attack { piece, target }));
    }
    use move_weights as w;
    let mut top = f32(0.0);
    let mut chosen = None;
    for p in &mine {
        let here = nearest_path(&maps, p.col, p.row);
        for [c, row] in reachable(st, p) {
            let there = nearest_path(&maps, c, row);
            let mut score = if p.king {
                if here <= w::ALARM && there > here {
                    f32((there - here) as f64 * w::FLEE)
                } else {
                    w::STAY
                }
            } else {
                let (mut in_range, mut king_in_range) = (false, false);
                for f in &foes {
                    if target_in_range(&st.tiles, p, c, row, f) {
                        in_range = true;
                        if f.king {
                            king_in_range = true;
                        }
                    }
                }
                if in_range {
                    let space = if p.ranged { f32(w::SPACE * there.min(w::SPACE_MAX) as f64) } else { 0.0 };
                    let king = if king_in_range { w::KING } else { 0.0 };
                    f32(w::REACH + king + space)
                } else {
                    f32((here - there) as f64 * w::CLOSE)
                }
            };
            score = f32(score - hazard_penalty(st, c, row));
            score = f32(score + f32(value(r)? * f32(GAMBIT_JITTER)));
            if score > top {
                top = score;
                chosen = Some((p.id, c, row));
            }
        }
    }
    Ok(chosen.map(|(piece, col, row)| GambitCmd::Move { piece, col, row }))
}

/// What `regularStep` answers: the command taken (End turn when none was), the new state and its events.
#[derive(Debug, Clone, PartialEq)]
pub struct RegularStep {
    /// The command.
    pub cmd: GambitCmd,
    /// The new state.
    pub state: GambitState,
    /// Its events.
    pub events: Vec<GambitEvent>,
}

/// `regularStep(state, side, tier, aiRand, gameRand)` (AiTurnRoutine's step): the regular's choice applied, or End turn
/// when it finds none or the law refuses it; None when the action is not the regular's, for an unplayable tier or a
/// broken choices' source.
// CLIENT-DECIDES: offline the regular's every choice, and so the game's winner and its stake.
pub fn regular_step(
    st: &GambitState,
    side: i64,
    tier: &GambitTier,
    ai_rand: &mut dyn FnMut() -> f64,
    game_rand: &mut dyn FnMut() -> f64,
) -> Option<RegularStep> {
    if st.over.is_some() || st.turn != side || st.ending || st.actions <= 0 || !playable(tier) {
        return None;
    }
    let cmd = regular_action(st, side, tier, &mut Checked::new(ai_rand)).ok()?;
    if let Some(cmd) = cmd {
        if let Step::Taken { state, events } = gambit_act(st, side, &cmd.to_value(), game_rand) {
            return Some(RegularStep { cmd, state, events });
        }
    }
    match gambit_act(st, side, &GambitCmd::End.to_value(), &mut || f64::NAN) {
        Step::Taken { state, events } => Some(RegularStep { cmd: GambitCmd::End, state, events }),
        Step::Refused(_) => None,
    }
}
