//! The family line's windows (`src/ui/legacy`): the founding question (`src/ui/legacy/legacyModelChoice.js`: Casual, Enduring or
//! Bloodline), the Succession after a death and the kin met in the world (`src/ui/legacy/legacySuccession.js`, `src/ui/legacy/legacyDoor.js`).
//!
//! The heirs, the toll and whether a choice is refused are the legacy rules': they come in as [`Succession`] and the
//! window answers [`LegacyRequest`]s. A choice is pressed twice (its `confirm` the second press's words); End the line
//! asks again. The Plus face's portraits are not drawn: a card shows its name and line.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::questlines::{act_row, fold_view, para, TEXT_W_FULL};

/// A press that is a whole lit row, not a cell.
const WHOLE_ROW: usize = usize::MAX;

/// `MODELS` and `NO_LINEAGE` (`src/systems/legacy/family.js`, `src/systems/legacy/casual.js`).
pub const ENDURING: &str = "enduring";
pub const BLOODLINE: &str = "bloodline";
pub const NO_LINEAGE: &str = "none";

/// The question's words: the classic face's title and lines, and the Plus face's.
pub const LEGACY_MODEL_TITLE: &str = "HOW WILL YOUR LINE ENDURE?";
pub const LEGACY_MODEL_LINES: [&str; 2] =
    ["Choose your family\u{2019}s way with death.", "It cannot be changed later."];
pub const LEGACY_CHOICE_TITLE: &str = "WILL YOUR LINE ENDURE?";
pub const LEGACY_CHOICE_LINES: [&str; 2] =
    ["Play Casual, or found a line and choose", "its way with death. It cannot be changed later."];
pub const BLOODLINE_ONLINE_LINE: &str = "Online, a death is final on every device.";

/// `LEGACY_MODEL_TAGS`.
pub fn model_tag(id: &str) -> &'static str {
    match id {
        ENDURING => "Not permadeath",
        BLOODLINE => "Permadeath",
        _ => "No death cost",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOption {
    pub id: &'static str,
    pub title: &'static str,
    pub lines: Vec<String>,
}

/// `legacyModelOptions({ online, tollShare })`: the least costly first.
pub fn legacy_model_options(online: bool, toll_share: f64) -> Vec<ModelOption> {
    let pct = (toll_share * 100.0).round() as i64;
    let mut out = Vec::new();
    if online {
        out.push(ModelOption {
            id: NO_LINEAGE,
            title: "Casual",
            lines: vec![
                "No family line, no heirs and no permadeath.".into(),
                "A death costs no gold, no years and no gear.".into(),
                "You rise again at half health.".into(),
                "In the Wild, a player's kill still takes a share.".into(),
            ],
        });
    }
    let enduring = if online {
        vec![
            "A death is not the end, but it costs years.".into(),
            format!("Arkay takes {pct}% of a lifespan for every road back."),
            "When the span is spent, an heir takes over.".into(),
        ]
    } else {
        vec![
            "A death is not the end, but it costs years.".into(),
            format!("Arkay takes {pct}% of a lifespan for every road back,"),
            "and when the span is spent the mantle passes on".into(),
            "to an heir. Elders may pass it on at any time.".into(),
        ]
    };
    let bloodline = if online {
        vec![
            "A death is final. An heir takes your place.".into(),
            "With no one left, the line ends.".into(),
            BLOODLINE_ONLINE_LINE.into(),
        ]
    } else {
        vec![
            "A death is final. An heir takes your place:".into(),
            "a sibling, a child or a newborn of your blood.".into(),
            "They may recover what you lost from your remains.".into(),
            "With no one left, the line ends.".into(),
        ]
    };
    out.push(ModelOption { id: ENDURING, title: "Enduring", lines: enduring });
    out.push(ModelOption { id: BLOODLINE, title: "Bloodline", lines: bloodline });
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyRequest {
    None,
    /// The founding answer: a model, or no lineage online.
    Model(&'static str),
    /// The second press of a choice: the rules' `choose(key)`; its refusal comes back through [`SuccessionWindow::refused`].
    Choose(String),
    /// One of the window's other acts (the kin's Talk or Goodbye).
    Act(String),
    /// End the line (asked twice while a choice stands).
    End,
    /// Escape on the kin's window: Goodbye.
    Close,
}

/// The founding question: Up and Down, Enter, the number keys, or a click on Choose.
#[derive(Debug, Default)]
pub struct ModelChoice {
    pub cursor: usize,
    page: Page,
}

impl ModelChoice {
    fn view(&self, opts: &[ModelOption], online: bool, font: &Font) -> PageView {
        let (title, lead) =
            if online { (LEGACY_CHOICE_TITLE, LEGACY_CHOICE_LINES) } else { (LEGACY_MODEL_TITLE, LEGACY_MODEL_LINES) };
        let mut rows: Vec<Row> = lead.iter().map(|l| Row::note(*l)).collect();
        for (i, o) in opts.iter().enumerate() {
            rows.push(Row {
                // The tag rides in the label: a cell would cut it.
                label: format!("{}. {} - {}", i + 1, o.title, model_tag(o.id)),
                tone: Tone::Title,
                cells: vec![Cell::Button { label: "Choose".into(), enabled: true }],
                selected: i == self.cursor,
            });
            for l in &o.lines {
                rows.extend(para(font, l, Tone::Plain, TEXT_W_FULL));
            }
        }
        let hint = if online {
            "Click one \u{b7} up/down and Enter \u{b7} 1, 2 or 3"
        } else {
            "Click one \u{b7} up/down and Enter \u{b7} 1 or 2"
        };
        PageView { title: title.into(), rows, foot: hint.into(), ..PageView::default() }
    }

    pub fn click(&mut self, opts: &[ModelOption], online: bool, font: &Font, vx: f64, vy: f64) -> LegacyRequest {
        let v = self.view(opts, online, font);
        let row_of =
            |r: usize| opts.iter().position(|o| v.rows[r].label.contains(o.title) && v.rows[r].tone == Tone::Title);
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Cell { row, .. }) => {
                row_of(row).map_or(LegacyRequest::None, |i| LegacyRequest::Model(opts[i].id))
            }
            Some(PageHit::Row(row)) => {
                if let Some(i) = row_of(row) {
                    self.cursor = i;
                }
                LegacyRequest::None
            }
            _ => LegacyRequest::None,
        }
    }

    pub fn key_down(&mut self, opts: &[ModelOption], code: &str) -> LegacyRequest {
        let n = opts.len().max(1);
        match code {
            "ArrowUp" => self.cursor = (self.cursor + n - 1) % n,
            "ArrowDown" => self.cursor = (self.cursor + 1) % n,
            "Enter" | "NumpadEnter" => {
                return opts.get(self.cursor).map_or(LegacyRequest::None, |o| LegacyRequest::Model(o.id))
            }
            _ => {
                let d =
                    code.strip_prefix("Digit").or(code.strip_prefix("Numpad")).and_then(|d| d.parse::<usize>().ok());
                if let Some(o) = d.and_then(|d| d.checked_sub(1)).and_then(|i| opts.get(i)) {
                    return LegacyRequest::Model(o.id);
                }
            }
        }
        LegacyRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, opts: &[ModelOption], online: bool, width: f64, height: f64, font: &Font) {
        let v = self.view(opts, online, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

/// One heir (or the kin met): the card's name and line, the act's word, why it is refused beforehand, and the second
/// press's words.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Heir {
    pub key: String,
    pub name: String,
    pub sub: String,
    pub act: String,
    pub why: Option<String>,
    pub confirm: Option<String>,
}

/// `mountSuccession`'s deps.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Succession {
    pub title: String,
    pub lines: Vec<String>,
    pub choices: Vec<Heir>,
    /// End the line: its label and the second press's ask.
    pub end: Option<(String, String)>,
    /// The other buttons (the kin's Talk, Goodbye): key and label.
    pub acts: Vec<(String, String)>,
    /// The kin's window: Escape is Goodbye.
    pub kin: bool,
}

/// `createKinOverlay`'s card: one of the line met in the world, with Talk and Goodbye.
pub fn kin_succession(
    title: &str,
    lines: Vec<String>,
    name: &str,
    sub: &str,
    act: &str,
    why: Option<String>,
) -> Succession {
    let mut c = act.chars();
    let lower = c.next().map(|f| f.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default();
    Succession {
        title: title.into(),
        lines,
        choices: vec![Heir {
            key: "play".into(),
            name: name.into(),
            sub: sub.into(),
            act: act.into(),
            why,
            confirm: Some(format!("Yes - {lower}")),
        }],
        end: None,
        acts: vec![("talk".into(), "Talk".into()), ("bye".into(), "Goodbye".into())],
        kin: true,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Btn {
    Go(String),
    Act(String),
    End,
}

/// The Succession window: each heir's card with its button, the window's acts and End the line. The keys walk the
/// buttons (`walkButtons`): the arrows and Tab move the lit one, Enter and Space press it.
#[derive(Debug, Default)]
pub struct SuccessionWindow {
    busy: bool,
    why: Option<String>,
    end_armed: bool,
    armed: Option<String>,
    /// The lit button, by its place among the enabled ones.
    pub lit: usize,
    page: Page,
}

impl SuccessionWindow {
    fn view(&self, s: &Succession, font: &Font) -> (PageView, Vec<(usize, usize, Btn)>) {
        let w = TEXT_W_FULL;
        let mut rows = Vec::new();
        for (i, l) in s.lines.iter().enumerate() {
            rows.extend(para(font, l, if i == 0 { Tone::Plain } else { Tone::Note }, w));
        }
        let mut btns = Vec::new();
        for c in &s.choices {
            let asked = self.armed.as_deref() == Some(c.key.as_str()) && c.confirm.is_some();
            let label = if asked { c.confirm.clone().unwrap() } else { c.act.clone() };
            rows.push(Row::title(&c.name));
            rows.extend(para(font, &c.sub, Tone::Note, w));
            btns.push((rows.len(), WHOLE_ROW, Btn::Go(c.key.clone())));
            rows.push(act_row(label, !self.busy && c.why.is_none()));
            if let Some(why) = &c.why {
                rows.extend(para(font, why, Tone::Bad, w));
            }
        }
        if let Some(why) = &self.why {
            rows.extend(para(font, why, Tone::Bad, w));
        }
        if !s.acts.is_empty() {
            let r = rows.len();
            for (i, (key, _)) in s.acts.iter().enumerate() {
                btns.push((r, i, Btn::Act(key.clone())));
            }
            let cells = s.acts.iter().map(|(_, l)| Cell::Button { label: l.clone(), enabled: !self.busy }).collect();
            rows.push(Row::plain("", cells));
        }
        if let Some((label, ask)) = &s.end {
            btns.push((rows.len(), WHOLE_ROW, Btn::End));
            let l = if self.end_armed { ask.clone() } else { label.clone() };
            rows.push(act_row(l, !self.busy));
        }
        (PageView { title: s.title.clone(), rows, ..PageView::default() }, btns)
    }

    fn press(&mut self, s: &Succession, b: &Btn) -> LegacyRequest {
        if self.busy {
            return LegacyRequest::None;
        }
        match b {
            Btn::Go(key) => {
                let Some(c) = s.choices.iter().find(|c| c.key == *key) else { return LegacyRequest::None };
                if c.why.is_some() {
                    return LegacyRequest::None;
                }
                if c.confirm.is_some() && self.armed.as_deref() != Some(key.as_str()) {
                    self.armed = Some(key.clone());
                    return LegacyRequest::None;
                }
                self.armed = None;
                self.busy = true;
                self.why = None;
                LegacyRequest::Choose(key.clone())
            }
            Btn::Act(key) => {
                self.busy = true;
                self.armed = None;
                LegacyRequest::Act(key.clone())
            }
            Btn::End => {
                if !s.choices.is_empty() && !self.end_armed {
                    self.end_armed = true;
                    return LegacyRequest::None;
                }
                self.busy = true;
                LegacyRequest::End
            }
        }
    }

    /// The rules refused the choice: the line says why ("Not now." when they give none) and the buttons wake.
    pub fn refused(&mut self, why: Option<String>) {
        self.busy = false;
        self.why = Some(why.unwrap_or_else(|| "Not now.".into()));
    }

    pub fn click(&mut self, s: &Succession, font: &Font, vx: f64, vy: f64) -> LegacyRequest {
        let (v, btns) = self.view(s, font);
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) if s.kin => LegacyRequest::Close,
            Some(hit @ (PageHit::Cell { .. } | PageHit::Row(_))) => {
                let (row, cell) = match hit {
                    PageHit::Cell { row, cell, .. } => (row, cell),
                    PageHit::Row(row) => (row, WHOLE_ROW),
                    _ => unreachable!(),
                };
                match btns.iter().find(|(r, c, _)| *r == row && *c == cell) {
                    Some((_, _, b)) => self.press(s, &b.clone()),
                    None => LegacyRequest::None,
                }
            }
            _ => LegacyRequest::None,
        }
    }

    /// `walkButtons` (and the kin's Escape).
    pub fn key_down(&mut self, s: &Succession, font: &Font, code: &str, shift: bool) -> LegacyRequest {
        if code == "Escape" && s.kin {
            return LegacyRequest::Close;
        }
        let (_, btns) = self.view(s, font);
        let open: Vec<Btn> = btns
            .into_iter()
            .filter(|(_, _, b)| match b {
                Btn::Go(k) => !self.busy && s.choices.iter().any(|c| c.key == *k && c.why.is_none()),
                _ => !self.busy,
            })
            .map(|(_, _, b)| b)
            .collect();
        if open.is_empty() {
            return LegacyRequest::None;
        }
        let n = open.len();
        match code {
            "ArrowDown" | "ArrowRight" => self.lit = (self.lit + 1) % n,
            "Tab" if !shift => self.lit = (self.lit + 1) % n,
            "ArrowUp" | "ArrowLeft" | "Tab" => self.lit = (self.lit + n - 1) % n,
            "Enter" | "NumpadEnter" | "Space" => return self.press(s, &open[self.lit.min(n - 1)]),
            _ => {}
        }
        LegacyRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &Succession, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_in_order() {
        let on = legacy_model_options(true, 0.2);
        assert_eq!(on.iter().map(|o| o.id).collect::<Vec<_>>(), [NO_LINEAGE, ENDURING, BLOODLINE]);
        assert_eq!(on[1].lines[1], "Arkay takes 20% of a lifespan for every road back.");
        assert_eq!(legacy_model_options(false, 0.25).len(), 2);
        let mut c = ModelChoice::default();
        assert_eq!(c.key_down(&on, "Digit3"), LegacyRequest::Model(BLOODLINE));
        assert_eq!(c.key_down(&on, "ArrowUp"), LegacyRequest::None);
        assert_eq!(c.key_down(&on, "Enter"), LegacyRequest::Model(BLOODLINE));
    }

    #[test]
    fn a_choice_is_pressed_twice() {
        let s = kin_succession("Your kin", vec![], "Aldo", "Your brother", "Play as them", None);
        assert_eq!(s.choices[0].confirm.as_deref(), Some("Yes - play as them"));
        let mut w = SuccessionWindow::default();
        let font_free = |w: &mut SuccessionWindow, b: &Btn| w.press(&s, b);
        assert_eq!(font_free(&mut w, &Btn::Go("play".into())), LegacyRequest::None);
        assert_eq!(font_free(&mut w, &Btn::Go("play".into())), LegacyRequest::Choose("play".into()));
        assert_eq!(font_free(&mut w, &Btn::Act("talk".into())), LegacyRequest::None); // busy until refused
        w.refused(None);
        assert_eq!(w.why.as_deref(), Some("Not now."));
        assert_eq!(font_free(&mut w, &Btn::Act("bye".into())), LegacyRequest::Act("bye".into()));
    }
}
