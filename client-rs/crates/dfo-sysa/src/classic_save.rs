//! `src/systems/classicSave.js`: the plain conversions of a Daggerfall save's import (DFU's SaveLoadManager /
//! StartGameBehaviour). The walk of the save tree and the snapshot it builds wait on the save-tree reader, which no
//! crate ports yet (see the report).

use crate::js::to_uint32;
use serde_json::Value;

/// `TRANSFORMED_RACES`: the races a classic save writes a vampire or a were-creature as.
pub mod transformed {
    pub const NONE: f64 = -1.0;
    pub const VAMPIRE: f64 = 9.0;
    pub const WEREWOLF: f64 = 10.0;
    pub const WEREBOAR: f64 = 11.0;
}
/// `LYCANTHROPY_TYPES.None`.
pub const LYCANTHROPY_NONE: f64 = 0.0;
/// `VAMPIRE_CLANS.Anthotis`: the clan whose curse took Intelligence too.
pub const ANTHOTIS: f64 = 157.0;

mod stat {
    pub const STRENGTH: usize = 0;
    pub const INTELLIGENCE: usize = 1;
    pub const WILLPOWER: usize = 2;
    pub const AGILITY: usize = 3;
    pub const ENDURANCE: usize = 4;
    pub const PERSONALITY: usize = 5;
    pub const SPEED: usize = 6;
    pub const LUCK: usize = 7;
}
mod skill {
    pub const JUMPING: usize = 3;
    pub const STEALTH: usize = 16;
    pub const SWIMMING: usize = 17;
    pub const CLIMBING: usize = 18;
    pub const RUNNING: usize = 21;
    pub const HAND_TO_HAND: usize = 30;
    pub const CRITICAL_STRIKE: usize = 34;
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// `list[i] -= by` on a list of numbers; an index past the list is left alone.
fn lower(list: Option<&mut Value>, at: &[usize], by: f64) {
    let Some(Value::Array(a)) = list else { return };
    for &i in at {
        if let Some(x) = a.get_mut(i) {
            *x = Value::from(num(Some(x)) - by);
        }
    }
}

/// `stripTransformedRace`: the live race behind a vampire's or a were-creature's, with the curse's bonuses taken off
/// the stats and skills (in place). Answers `(liveRace, classicTransformedRace)`.
pub fn strip_transformed_race(parsed: &mut Value, strip_lycanthropy: f64) -> (f64, f64) {
    let mut live = num(parsed.get("race")) + 1.0;
    let mut was = transformed::NONE;
    if [transformed::VAMPIRE, transformed::WEREWOLF, transformed::WEREBOAR].contains(&live) {
        was = live;
        live = num(parsed.get("race2")) + 1.0;
    }
    use skill::*;
    use stat::*;
    if was == transformed::VAMPIRE {
        lower(
            parsed.get_mut("currentStats"),
            &[STRENGTH, WILLPOWER, AGILITY, ENDURANCE, PERSONALITY, SPEED, LUCK],
            20.0,
        );
        if parsed.get("vampireClan").and_then(Value::as_f64) == Some(ANTHOTIS) {
            lower(parsed.get_mut("currentStats"), &[INTELLIGENCE], 20.0);
        }
        lower(parsed.get_mut("skills"), &[JUMPING, RUNNING, STEALTH, CRITICAL_STRIKE, CLIMBING, HAND_TO_HAND], 30.0);
    }
    if was == transformed::WEREWOLF || was == transformed::WEREBOAR || strip_lycanthropy != LYCANTHROPY_NONE {
        lower(parsed.get_mut("currentStats"), &[STRENGTH, SPEED, AGILITY, ENDURANCE], 40.0);
        let lost = [SWIMMING, RUNNING, STEALTH, CRITICAL_STRIKE, CLIMBING, HAND_TO_HAND, JUMPING];
        lower(parsed.get_mut("skills"), &lost, 30.0);
    }
    (live, was)
}

/// `classicPitchDegrees`: a classic save's pitch in degrees.
pub fn classic_pitch_degrees(pitch: f64) -> f64 {
    if pitch != 0.0 {
        pitch * 45.0 / 256.0
    } else {
        0.0
    }
}

/// `classicYawDegrees`: a classic save's yaw in degrees.
pub fn classic_yaw_degrees(yaw: f64) -> f64 {
    if yaw != 0.0 {
        yaw * 360.0 / 2048.0
    } else {
        0.0
    }
}

/// `convertClassicClimateWeathers`: each climate's weather as a byte, the top bit cleared and classic's 5 and 6
/// (rain and snow's order) swapped.
pub fn convert_classic_climate_weathers(weathers: &[f64]) -> Vec<u8> {
    weathers
        .iter()
        .map(|&w| match (to_uint32(w) & 0x7f) as u8 {
            5 => 6,
            6 => 5,
            b => b,
        })
        .collect()
}

/// `classicGlobalVars`: each global's index and whether it is set. `Err` on a value other than 0 or 1, as DFU throws.
pub fn classic_global_vars(globals: &[Value]) -> Result<Vec<(usize, bool)>, &'static str> {
    globals
        .iter()
        .enumerate()
        .map(|(i, g)| match g.as_f64() {
            Some(x) if x == 0.0 => Ok((i, false)),
            Some(x) if x == 1.0 => Ok((i, true)),
            _ => Err("ImportClassicGlobalVars() Ecnountered an unexpected global variable value."),
        })
        .collect()
}

/// One region's bank account.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BankAccount {
    pub region_index: usize,
    pub account_gold: i32,
    pub loan_total: i32,
    pub loan_due_date: u32,
    pub has_defaulted: bool,
}

/// `classicBankAccounts`: a region's account from each 13-byte entry of the bank record (`None` where the save has
/// no bank record); every other region empty.
pub fn classic_bank_accounts(record: Option<&[u8]>, region_count: usize) -> Vec<BankAccount> {
    let mut out: Vec<BankAccount> =
        (0..region_count).map(|region_index| BankAccount { region_index, ..BankAccount::default() }).collect();
    let Some(data) = record else { return out };
    let word = |p: usize| [data[p], data[p + 1], data[p + 2], data[p + 3]];
    let mut pos = 0;
    for (count, slot) in out.iter_mut().enumerate() {
        if pos + 13 >= data.len() {
            break;
        }
        *slot = BankAccount {
            region_index: count,
            account_gold: i32::from_le_bytes(word(pos)),
            loan_total: i32::from_le_bytes(word(pos + 4)),
            loan_due_date: u32::from_le_bytes(word(pos + 8)),
            has_defaulted: data[pos + 12] != 0,
        };
        pos += 13;
    }
    out
}
