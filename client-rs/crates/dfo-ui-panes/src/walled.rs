//! The Stores' units a market listing or the guild Stores may not take, said where the player looks for them
//! (src/ui/storesWalled.js): the market's List form and the guild Stores' Put in. The walls are the service's; this
//! only names what stands behind them.

/// How many materials one line names; the rest are counted.
pub const WALLED_SAID: usize = 8;

/// One material in the Stores, by where its units came from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoreRow {
    pub material: String,
    /// Bought with gold, bought with silver (the `gold` origin), and loose (brought from the pack, or made of it).
    pub bought: i64,
    pub gold: i64,
    pub loose: i64,
}

/// Who the line is for: a gold listing, a silver listing, or the guild Stores (which take a silver listing's units).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    Gold,
    Silver,
    Guild,
}

/// `walledUnits`: a listing in gold may not take the silver-bought units, one in silver the gold-bought; neither the
/// loose ones.
pub fn walled_units(s: &StoreRow, gold: bool) -> i64 {
    (if gold { s.bought } else { s.gold }) + s.loose
}

fn grouped(n: i64) -> String {
    let d = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `walledText`: `{name} ({n})` of each such material, at most [`WALLED_SAID`] by name, in its line; empty for none.
pub fn walled_text(stores: &[StoreRow], whose: Whose, name_of: &dyn Fn(&str) -> String) -> String {
    let rows: Vec<(&str, i64)> = stores
        .iter()
        .map(|s| (s.material.as_str(), walled_units(s, whose == Whose::Gold)))
        .filter(|(_, n)| *n > 0)
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let shown =
        rows.iter().take(WALLED_SAID).map(|(k, n)| format!("{} ({})", name_of(k), grouped(*n))).collect::<Vec<_>>();
    let mut list = shown.join(", ");
    if rows.len() > WALLED_SAID {
        list = format!("{list} and {} more", rows.len() - WALLED_SAID);
    }
    match whose {
        Whose::Guild => format!(
            "Not for the guild Stores: {list}. The guild takes only what you gathered or bought with silver. Goods \
             bought with gold or from your pack stay in your own Stores."
        ),
        Whose::Gold => format!(
            "Not for a gold sale: {list}. Goods bought with silver sell only for silver, and goods from your pack, or \
             made from them, only go to crafting stations."
        ),
        Whose::Silver => format!(
            "Not for a silver sale: {list}. Goods bought with gold sell only for gold, and goods from your pack, or \
             made from them, only go to crafting stations."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walled_words() {
        let row = |m: &str, bought, gold, loose| StoreRow { material: m.into(), bought, gold, loose };
        let stores = vec![row("leather", 1200, 0, 3), row("essence", 0, 5, 0)];
        let name = |k: &str| k.to_uppercase();
        assert!(walled_text(&stores, Whose::Gold, &name).starts_with("Not for a gold sale: LEATHER (1,203)."));
        assert!(
            walled_text(&stores, Whose::Silver, &name).starts_with("Not for a silver sale: LEATHER (3), ESSENCE (5).")
        );
        let many: Vec<StoreRow> = (0..10).map(|i| row(&format!("m{i}"), 0, 1, 0)).collect();
        assert!(walled_text(&many, Whose::Guild, &name).contains("M7 (1) and 2 more."));
        assert_eq!(walled_text(&[], Whose::Gold, &name), "");
    }
}
