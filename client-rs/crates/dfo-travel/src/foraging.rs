//! Foraging's tables (src/systems/foraging/foragingCore.js): when a forager can look, and what a basket may hold by
//! climate and month.

use crate::js::JsMath;
use crate::travel::climate;

/// The index `roll01` (0..1) picks in a list of `len`; none for a roll below 0 or not a number (the JS reads nothing).
pub fn pick_one_of(len: usize, roll01: f64) -> Option<usize> {
    let i = (len.saturating_sub(1) as f64).js_min((roll01 * len as f64).floor());
    (i >= 0.0 && len > 0).then_some(i as usize)
}
/// Two attributes' average, rounded toward zero.
pub fn attribute_average(a: f64, b: f64) -> f64 {
    ((a + b) / 2.0).trunc()
}
/// The attribute's band: 0 under 40, 1 under 60, 2 under 80, 3 from 80.
pub fn attribute_band(v: f64) -> usize {
    if v <= 39.0 {
        0
    } else if v <= 59.0 {
        1
    } else if v <= 79.0 {
        2
    } else {
        3
    }
}
/// Daylight to forage by: past 06 and before 18.
pub fn is_foraging_daylight(hour: f64) -> bool {
    !(hour <= 6.0 || hour >= 18.0)
}
pub fn is_desert_climate(c: i64) -> bool {
    c == climate::DESERT || c == climate::DESERT2
}
/// Frostfall to Sun's Dawn.
pub fn is_winter_month(month: f64) -> bool {
    month >= 8.0 || month <= 1.0
}
/// The basket's block (A..E) for a climate and month.
pub fn basket_block(c: i64, month: f64) -> char {
    if is_desert_climate(c) {
        'A'
    } else if c == climate::SUBTROPICAL {
        'B'
    } else if c == climate::SWAMP || c == climate::RAINFOREST {
        'C'
    } else if c == climate::MOUNTAIN || is_winter_month(month) {
        'D'
    } else {
        'E'
    }
}

/// A block's counts (by attribute band, then by a d6), the foods it draws from, and its fruit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BasketBlock {
    pub counts: [[u8; 6]; 4],
    pub foods: &'static [u8],
    pub fruit: &'static str,
}
const COUNT_BD: [[u8; 6]; 4] = [[0, 0, 0, 1, 1, 2], [0, 0, 1, 1, 2, 2], [0, 1, 1, 2, 2, 3], [1, 1, 2, 2, 3, 3]];
const COUNT_CE: [[u8; 6]; 4] = [[0, 0, 1, 2, 2, 3], [0, 1, 2, 2, 3, 3], [1, 2, 2, 3, 3, 4], [2, 2, 3, 3, 4, 4]];
/// The blocks A..E.
pub fn basket(block: char) -> Option<BasketBlock> {
    Some(match block {
        'A' => BasketBlock {
            counts: [[0, 0, 0, 0, 0, 1], [0, 0, 0, 0, 1, 1], [0, 0, 0, 1, 1, 1], [0, 0, 1, 1, 1, 1]],
            foods: &[2, 3, 4],
            fruit: "Orange",
        },
        'B' => BasketBlock { counts: COUNT_BD, foods: &[2, 2, 3, 4], fruit: "Orange" },
        'C' => BasketBlock { counts: COUNT_CE, foods: &[2, 2, 3, 4], fruit: "Orange" },
        'D' => BasketBlock { counts: COUNT_BD, foods: &[2, 3, 3, 4, 4], fruit: "Apple" },
        'E' => BasketBlock { counts: COUNT_CE, foods: &[2, 3, 4], fruit: "Apple" },
        _ => return None,
    })
}
