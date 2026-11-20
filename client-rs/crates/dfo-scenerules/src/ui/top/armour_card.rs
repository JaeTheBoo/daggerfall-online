//! The armour card's sums (`src/ui/armourCard.js`): the body parts' names, how often a blow strikes each part, and the
//! overall armour a doll's parts make, weighted by that table. What a piece would change when worn
//! (`wearComparison`) reads the whole equip and entity-mods systems: the host's sheet computes it.

/// `PART_NAMES`: the body parts in their index order, as the card says them.
pub const PART_NAMES: [&str; 7] = ["Head", "Right arm", "Left arm", "Chest", "Hands", "Legs", "Feet"];

/// `struckCounts(table)`: how many of the struck-part table's slots fall on each of the seven parts.
pub fn struck_counts(table: &[usize]) -> [f64; 7] {
    let mut out = [0.0; 7];
    for &p in table {
        if let Some(c) = out.get_mut(p) {
            *c += 1.0;
        }
    }
    out
}

/// `overallArmour(parts, table)`: the parts' armour weighted by how often each is struck.
pub fn overall_armour(parts: &[f64], table: &[usize]) -> f64 {
    let counts = struck_counts(table);
    parts.iter().enumerate().fold(0.0, |sum, (p, v)| sum + v * counts.get(p).copied().unwrap_or(f64::NAN))
        / table.len() as f64
}

/// `tenth(x)`: rounded to a tenth.
pub fn tenth(x: f64) -> f64 {
    crate::js::round(x * 10.0) / 10.0
}
