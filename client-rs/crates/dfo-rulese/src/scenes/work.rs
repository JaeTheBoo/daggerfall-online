//! A commission's piece in words (`src/ui/workTab.js` `commissionPieceText`): "an Iron Dagger, Fine or better". The
//! recipes' names are src/net/recipeLaw.js RECIPES', which the host hands in by id (dfo-economy's market reads the same
//! list). The rest of the Work tab's rules are dfo-scenerules' (`ui::top::work_tab`).

/// src/net/recipeLaw.js `QUALITY_NAMES`.
pub const QUALITY_NAMES: [&str; 5] = ["Crude", "Standard", "Fine", "Superior", "Masterwork"];

/// `commissionPieceText(c)`: the recipe's name (its id where `name_of` knows none) with its article, and the least
/// quality the commission asks, when it asks one. A quality with no name stays a bare `{quality}`, as the JS's
/// formatter leaves an argument it was not handed.
pub fn commission_piece_text(recipe: &str, quality: Option<f64>, name_of: &dyn Fn(&str) -> Option<String>) -> String {
    let name = name_of(recipe).unwrap_or_else(|| recipe.to_string());
    let article = if name.chars().next().is_some_and(|c| "AEIOUaeiou".contains(c)) { "an" } else { "a" };
    match quality {
        None => format!("{article} {name}"),
        Some(q) => {
            let word = if q >= 0.0 && q.fract() == 0.0 { QUALITY_NAMES.get(q as usize).copied() } else { None };
            format!("{article} {name}, {} or better", word.unwrap_or("{quality}"))
        }
    }
}
