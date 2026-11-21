//! The realm's holds on the character's pieces (src/scenes/realmHoldHost.js): the notice when the realm locks a piece
//! it found twice, and the trade hold's notice when it changes. Which pieces are locked and why a trade is held are
//! the realm's word; the host only says it.

use super::feed::WindowRows;
use super::WinOut;

/// The most pieces a notice names; past it the rest are counted.
pub const NAMED_MAX: usize = 3;

pub const UNPORTED: &[(&str, &str)] = &[(
    "realmHold",
    "src/systems/item/itemBound.js:setRealmLocked (the lock on the locked keys; lockedPiecesOf is net_rows.rs's)",
)];

/// `stowedReader`: the stowed keys off the session's last landed save, parsed once a landing
/// (src/scenes/realmHoldHost.js `stowedKeysOf`).
#[derive(Default)]
pub struct Stowed {
    text: Option<String>,
    keys: Vec<String>,
}

impl Stowed {
    /// The keys for `landed` (the save's text), parsed again only when it changed; an unreadable save stows nothing.
    pub fn keys(&mut self, landed: Option<&str>) -> &[String] {
        if landed != self.text.as_deref() {
            self.text = landed.map(str::to_owned);
            self.keys = landed
                .and_then(|t| serde_json::from_str(t).ok())
                .map(|v| dfo_rulesk::stowed::stowed_keys_of(&v))
                .unwrap_or_default();
        }
        &self.keys
    }
}

const TAIL_ONE: &str = "It stays with you and cannot be traded, sold, dropped or stored where others can take it. \
     Your other pieces and your trading are not affected.";
const TAIL_MANY: &str = "They stay with you and cannot be traded, sold, dropped or stored where others can take them. \
     Your other pieces and your trading are not affected.";

/// `piecesLockedNotice(names, count)`: the notice for `count` pieces locked, naming up to [`NAMED_MAX`] of them.
pub fn pieces_locked_notice(names: &[String], count: usize) -> Option<String> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(match names.first().filter(|n| !n.is_empty()) {
            Some(n) => format!("The realm has locked your {n}: it found the same piece somewhere else too. {TAIL_ONE}"),
            None => format!(
                "The realm has locked one of your pieces: it found the same piece somewhere else too. {TAIL_ONE}"
            ),
        });
    }
    let shown = &names[..names.len().min(NAMED_MAX)];
    let head = format!("The realm has locked {count} of your pieces");
    let tail = format!("it found the same pieces somewhere else too. {TAIL_MANY}");
    if shown.is_empty() {
        return Some(format!("{head}: {tail}"));
    }
    let more = count.saturating_sub(shown.len());
    let list = if more > 0 { format!("{} and {more} more", shown.join(", ")) } else { shown.join(", ") };
    Some(format!("{head} ({list}): {tail}"))
}

#[derive(Default)]
pub struct RealmHolds;

impl RealmHolds {
    /// The realm's words heard this frame, said.
    pub fn frame(&mut self, r: &dyn WindowRows) -> WinOut {
        let mut out = WinOut::default();
        if let Some((names, unfound)) = r.pieces_locked() {
            out.says.extend(pieces_locked_notice(&names, names.len() + unfound));
        }
        out.says.extend(r.trade_held());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_names_three_and_counts_the_rest() {
        assert_eq!(pieces_locked_notice(&[], 0), None);
        assert!(pieces_locked_notice(&["Silver Ring".into()], 1)
            .unwrap()
            .starts_with("The realm has locked your Silver Ring:"));
        assert!(pieces_locked_notice(&[], 1).unwrap().contains("one of your pieces"));
        let names: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        let n = pieces_locked_notice(&names, 5).unwrap();
        assert!(n.starts_with("The realm has locked 5 of your pieces (a, b, c and 2 more): it found"), "{n}");
        assert!(pieces_locked_notice(&[], 2).unwrap().starts_with("The realm has locked 2 of your pieces: it found"));
    }

    #[test]
    fn stowed_keys_skip_the_own_lists_and_reparse_only_on_a_new_landing() {
        let mut st = Stowed::default();
        assert!(st.keys(None).is_empty());
        assert!(st.keys(Some("not json")).is_empty());
        let own = r#"{"items":[{"uid":"a1","templateIndex":3}]}"#;
        assert!(st.keys(Some(own)).is_empty());
        assert_eq!(st.keys(Some("{}")).len(), 0);
    }
}
