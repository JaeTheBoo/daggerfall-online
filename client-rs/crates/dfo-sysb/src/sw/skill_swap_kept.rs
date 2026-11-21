//! The skill lists a character's swaps gave up, oldest first (src/systems/skillSwapKept.js). The server keeps them
//! as its own field; the page reads them to show and to predict a swap's answer.

use serde_json::Value;

/// The most lists a character keeps (`SWAP_KEPT_MAX`).
pub const SWAP_KEPT_MAX: usize = 32;
/// How many skills each list holds: primary, major and minor.
const LIST_SIZES: [usize; 3] = [3, 3, 6];
/// SKILL_COUNT (src/systems/skills.js).
const SKILL_COUNT: f64 = dfo_sheet::skills::SKILL_COUNT as f64;

/// Three lists of skill ids: primary, major, minor.
pub type KeptEntry = Vec<Vec<f64>>;

/// `entryOk`: three lists of integer skill ids in 0..SKILL_COUNT, of 3, 3 and 6.
fn entry_of(entry: &Value) -> Option<KeptEntry> {
    let lists = entry.as_array().filter(|a| a.len() == LIST_SIZES.len())?;
    lists
        .iter()
        .zip(LIST_SIZES)
        .map(|(l, size)| {
            let l = l.as_array().filter(|l| l.len() == size)?;
            l.iter()
                .map(|id| id.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0 && *n < SKILL_COUNT))
                .collect::<Option<Vec<f64>>>()
        })
        .collect()
}

/// `keptListsOf(value)`: the entries of the right shape, the last SWAP_KEPT_MAX. Anything else keeps none.
pub fn kept_lists_of(value: &Value) -> Vec<KeptEntry> {
    let Some(a) = value.as_array() else { return Vec::new() };
    let ok: Vec<KeptEntry> = a.iter().filter_map(entry_of).collect();
    ok[ok.len().saturating_sub(SWAP_KEPT_MAX)..].to_vec()
}

/// `keptAfterSwap(kept, career)`: `career`'s three lists added at the end, an earlier copy of them dropped, and the
/// oldest past SWAP_KEPT_MAX. A career whose lists are not of the right shape changes nothing.
pub fn kept_after_swap(kept: &Value, career: &Value) -> Vec<KeptEntry> {
    let before = kept_lists_of(kept);
    let field = |k: &str| career.get(k).cloned().unwrap_or(Value::Null);
    let lists = Value::Array(vec![field("primarySkills"), field("majorSkills"), field("minorSkills")]);
    let Some(lists) = entry_of(&lists) else { return before };
    // JSON.stringify equality: the same numbers in the same order (-0 prints as 0)
    let same =
        |e: &KeptEntry| e.iter().zip(&lists).all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y));
    let mut out: Vec<KeptEntry> = before.into_iter().filter(|e| !same(e)).collect();
    out.push(lists);
    let cut = out.len().saturating_sub(SWAP_KEPT_MAX);
    out.split_off(cut)
}
