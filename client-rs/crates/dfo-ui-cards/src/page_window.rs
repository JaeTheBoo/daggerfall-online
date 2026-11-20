//! A shared journal page (src/ui/pageWindow.js): "<name>'s journal", the page's heading and lines, and Keep / Put it away.
//! Keeping it is the caller's (the journal's store); this window answers [`PageRequest`]s.

use dfo_ui::native::Metrics;
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::panel::{draw_panel, panel_hit, panel_layout, Panel, PanelButton, PanelLayout};

pub const PAGE_KEEP_TEXT: &str = "Keep in my journal";
pub const PAGE_KEPT_TEXT: &str = "Kept in your journal";
pub const PAGE_CLOSE_TEXT: &str = "Put it away";
pub const PAGE_KEPT_NOTE: &str = "A copy is in your journal, under Notes.";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageView {
    pub title: String,
    pub head: Option<String>,
    pub lines: Vec<String>,
    pub kept: bool,
    pub can_keep: bool,
}

/// `pageView`: a page someone showed, "Someone" when unnamed.
pub fn page_view(name: Option<&str>, head: Option<&str>, lines: Vec<String>, kept: bool, can_keep: bool) -> PageView {
    let who = name.filter(|n| !n.is_empty()).unwrap_or("Someone");
    PageView {
        title: format!("{who}'s journal"),
        head: head.filter(|h| !h.is_empty()).map(String::from),
        lines,
        kept,
        can_keep,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageRequest {
    Keep,
    Close,
}

/// The open page: `peer` is who showed it.
#[derive(Debug, Clone, PartialEq)]
pub struct PageWindow {
    pub peer: String,
    pub view: PageView,
    layout: Option<PanelLayout>,
}

impl PageWindow {
    pub fn new(peer: &str, view: PageView) -> PageWindow {
        PageWindow { peer: peer.into(), view, layout: None }
    }

    /// The store kept it: the button greys.
    pub fn kept(&mut self) {
        self.view.kept = true;
    }

    fn panel(&self) -> Panel {
        let mut buttons = Vec::new();
        if self.view.can_keep {
            let label = if self.view.kept { PAGE_KEPT_TEXT } else { PAGE_KEEP_TEXT };
            buttons.push(PanelButton { label: label.into(), enabled: !self.view.kept });
        }
        buttons.push(PanelButton { label: PAGE_CLOSE_TEXT.into(), enabled: true });
        Panel {
            title: self.view.title.clone(),
            sub: self.view.head.clone(),
            lines: self.view.lines.clone(),
            note: self.view.kept.then(|| PAGE_KEPT_NOTE.into()),
            buttons,
        }
    }

    /// Escape closes (unless a surface above owns the key: the caller does not pass it then).
    pub fn key(&mut self, code: &str) -> Option<PageRequest> {
        (code == "Escape").then_some(PageRequest::Close)
    }

    pub fn click(&mut self, vx: f64, vy: f64) -> Option<PageRequest> {
        let p = self.panel();
        let i = panel_hit(&p, self.layout.as_ref()?, vx, vy)?;
        Some(if self.view.can_keep && i == 0 { PageRequest::Keep } else { PageRequest::Close })
    }

    pub fn draw(&mut self, out: &mut Quads, m: Metrics, font: &Font) {
        let p = self.panel();
        let l = panel_layout(&p, font);
        draw_panel(out, m, font, &p, &l);
        self.layout = Some(l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_words() {
        let v = page_view(None, Some(""), vec!["a".into()], false, true);
        assert_eq!(v.title, "Someone's journal");
        assert_eq!(v.head, None);
    }
}
