//! The Roll's notices (src/scenes/rollNoticeHost.js `rollNoticeDoors`): the tracker's four hooks said in chat, the
//! words dfo-ui-social's `roll_notice`. The tracker's rows come through [`WindowRows::roll_words`].

use dfo_ui_social::roll_notice::{on_capped, on_ceiling, on_full, on_standing, RollNotice};

use super::feed::{RollWord, WindowRows};
use super::WinOut;

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct RollNotices {
    /// The Chapters tutorial page is due (`noteFirstUse('chapters')`), until the tutorials read it.
    pub chapters_page: bool,
}

impl RollNotices {
    /// One tracker word, said.
    pub fn heard(&mut self, w: &RollWord, mine: &[i64]) -> Vec<String> {
        let n: RollNotice = match w {
            RollWord::Capped(f) => on_capped(f),
            RollWord::Standing { changes, first } => on_standing(mine, changes, *first),
            RollWord::Ceiling(owed) => {
                let fs: Vec<i64> = owed.iter().map(|(f, _)| *f).collect();
                on_ceiling(&fs, |f| owed.iter().find(|(g, _)| *g == f).map_or(0, |(_, o)| *o))
            }
            RollWord::Full(f) => on_full(f),
        };
        self.chapters_page |= n.chapters_page;
        n.lines
    }

    pub fn frame(&mut self, rows: &dyn WindowRows) -> WinOut {
        let words = rows.roll_words();
        if words.is_empty() {
            return WinOut::default();
        }
        let mine = rows.roll_memberships();
        let says = words.iter().flat_map(|w| self.heard(w, &mine)).collect();
        WinOut { says, ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ceiling_names_what_is_owed_and_the_cap_shows_the_chapters_page() {
        let mut r = RollNotices::default();
        let l = r.heard(&RollWord::Ceiling(vec![(40, 12)]), &[]);
        assert_eq!(l, vec!["Mages Guild: quests cannot raise your standing any further today. 12 more is owed and arrives over the coming days.".to_string()]);
        assert!(!r.chapters_page);
        r.heard(&RollWord::Capped(vec![40]), &[]);
        assert!(r.chapters_page);
    }
}
