//! Foraging's quest and list patches (`src/systems/foraging/foragingLaw.js` `FORAGE_FIX_PATCHES`, `applyForageFix`):
//! the port's fixes over the mod author's own text, applied as it is read. Each patch is an exact old text and how
//! many times it must occur; a patch that finds its text any other number of times refuses the read.

use dfo_quest::questlines::sheets::{apply_text_patches, TextPatch};

fn p(old: &str, new: &str, count: usize) -> TextPatch {
    TextPatch { old: old.into(), new: new.into(), count }
}

const RICH: &str = "\n_rich_ task:\n\twhen _desert_ or _desert2_ or _mountain_ or _mountainwoods_ or _atmine_\n";
const ORS: &str = "_desert_ or _desert2_ or _mountain_ or _mountainwoods_ or _atmine_";

/// One task fires: bounty on rich ground, scarce elsewhere.
fn mining_patches() -> Vec<TextPatch> {
    let mut out = vec![p(
        "_mountainwoods_ task:\n\tclimate mountainwoods\n",
        &format!("_mountainwoods_ task:\n\tclimate mountainwoods\n{RICH}"),
        1,
    )];
    for (what, not) in [("elements", ""), ("gems", ""), ("elements", "not "), ("gems", "not ")] {
        out.push(p(&format!("\twhen _{what}_ and {not}{ORS}\n"), &format!("\twhen _{what}_ and {not}_rich_\n"), 1));
    }
    out
}

/// Bundles are group 9 (UselessItems2), not 20.
fn fetch_patches(n: u32) -> Vec<TextPatch> {
    ["possesses", "handsover"]
        .iter()
        .map(|verb| {
            p(
                &format!("\tplayer {verb} {n} items class 20 subclass 1604"),
                &format!("\tplayer {verb} {n} items class 9 subclass 1604"),
                1,
            )
        })
        .collect()
}

/// `FORAGE_FIX_PATCHES[name]`.
pub fn forage_fix_patches(name: &str) -> Option<Vec<TextPatch>> {
    Some(match name {
        "QuestList-ForagingQuests" => vec![p(", Commoner, ", ", Commoners, ", 2), p(", Noble, ", ", Nobility, ", 2)],
        "MiningQuest" | "MiningQuestWeak" | "MiningQuestWeaker" | "MiningQuestWeakest" => mining_patches(),
        "FetchWood01" => fetch_patches(2),
        "FetchWood02" => fetch_patches(4),
        "FetchWood03" => fetch_patches(6),
        "FetchWood04" => fetch_patches(8),
        "ForageSummerPlantsQuest" => vec![
            p(
                "\tget item _plant5_\n\tmake _plant4_ permanent\n",
                "\tget item _plant5_\n\tmake _plant5_ permanent\n",
                2,
            ),
            p(
                "\tget item _plant6_\n\tmake _plant4_ permanent\n",
                "\tget item _plant6_\n\tmake _plant6_ permanent\n",
                1,
            ),
        ],
        _ => return None,
    })
}

/// `applyForageFix(questName, text)`: the text with its patches applied, unchanged with none; the error names a patch
/// that no longer finds its text.
pub fn apply_forage_fix(name: &str, text: &str) -> Result<String, String> {
    match forage_fix_patches(name) {
        Some(ps) => apply_text_patches("FORAGE-FIX", name, &ps, text),
        None => Ok(text.to_string()),
    }
}
