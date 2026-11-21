//! Ports `src/ui/enhanced/enhancedControls.js`: the key bindings, a category of Settings (`paneControls`). The intro
//! card, the head with Primary/Secondary, Defaults and Confirm (and what a Confirm still owes), the standard's groups of
//! rows (a mod's group while the mod is on), the fixed keys, and a closing Confirm. A key in use asks beside its row
//! (Yes, No, and Use for both where a share is possible); Defaults asks in the head.
//!
//! Departures: the staging (`src/systems/controlsConfig.js`) is the app's and comes in as data, each row with its key's
//! words and its marks already worked out; the capture of the next key or button is the app's once `Arm` is
//! answered. The clear press draws "X" (the FNT faces have no ✕). The player-menu bind card (`peerMenuBindCard`) is
//! another file's and is not drawn here.

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{act_w, acts, Act, Flow, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::{c, tokens};

/// `MULTIPLE_ASSIGNMENTS`.
pub const MULTIPLE_ASSIGNMENTS: &str = "You have multiple assignments...";
/// `SHARED_KEY_PREFIX`.
pub const SHARED_KEY_PREFIX: &str = "Also:";
/// `DEFAULTS_PROMPT`.
pub const DEFAULTS_PROMPT: &str = "Are you sure you want to set default controls?";
/// `CONFIRM_LABEL`.
pub const CONFIRM_LABEL: &str = "Confirm";
/// `UNSAVED_ROW`.
pub const UNSAVED_ROW: &str = "Not saved yet. Press Confirm.";
/// `FIXED_KEYS_HEAD`, `FIXED_KEYS_NOTE`.
pub const FIXED_KEYS_HEAD: &str = "Fixed keys";
pub const FIXED_KEYS_NOTE: &str = "These keys are listed for reference and cannot be changed.";
/// `SHARE_KEY_LABEL` (src/systems/controlsConfig.js).
pub const SHARE_KEY_LABEL: &str = "Use for both";
const ARMED_WORDS: &str = "PRESS A KEY OR BUTTON";

/// `unsavedCount(n)`.
pub fn unsaved_count(n: u32) -> String {
    format!(
        "{n} change{} not saved yet. Press {CONFIRM_LABEL} to keep {}.",
        if n == 1 { "" } else { "s" },
        if n == 1 { "it" } else { "them" }
    )
}

/// A holder of the key a replace prompt is about.
#[derive(Debug, Clone, PartialEq)]
pub struct Holder {
    pub action: String,
    pub primary: bool,
}

/// The question standing over the pane.
#[derive(Debug, Clone, PartialEq)]
pub enum Prompt {
    Defaults,
    Replace {
        action: String,
        holders: Vec<Holder>,
        using_primary: bool,
        /// `replaceKeybindPromptRows`, and `sharedFloatNote` where it speaks.
        rows: Vec<String>,
        can_share: bool,
    },
}

/// `promptMarks`: the row the key goes to and the rows that hold it now, in the shown set.
pub fn prompt_marks(p: Option<&Prompt>, using_primary: bool) -> (Option<&str>, Vec<&str>) {
    match p {
        Some(Prompt::Replace { action, holders, .. }) => (
            Some(action.as_str()),
            holders.iter().filter(|h| h.primary == using_primary).map(|h| h.action.as_str()).collect(),
        ),
        _ => (None, Vec::new()),
    }
}

/// A key's clash, as its button wears it (`ctl-dupe`, `ctl-cross`, `ctl-shared`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Clash {
    #[default]
    None,
    Dupe,
    Cross,
    Shared,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyRow {
    pub action: String,
    pub label: String,
    /// `buttonText(code, true)`.
    pub key: String,
    pub unsaved: bool,
    pub clash: Clash,
    /// The swing and float hints and the shared key's line, already said.
    pub subs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyGroup {
    pub title: String,
    pub rows: Vec<KeyRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ControlsData {
    pub using_primary: bool,
    pub armed: Option<String>,
    pub prompt: Option<Prompt>,
    pub owed: u32,
    /// The saved note, or the multiple-assignments refusal.
    pub notice: Option<String>,
    pub dupes_ok: bool,
    pub groups: Vec<KeyGroup>,
    /// `fixedKeyRows`: (label, key).
    pub fixed: Vec<(String, String)>,
    pub scroll: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    Share,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ControlsRequest {
    Arm(String),
    Clear(String),
    SwitchDict,
    Defaults,
    Confirm,
    Answer(Answer),
}

const INTRO: [&str; 3] = [
    "Click a binding, then press the key you want. Every key binds, Escape included. Hold Ctrl, Shift or Alt while you press to bind a combination. Right-click a binding, or press ✕, to clear it.",
    "A key already in use asks whether to move it or use it for both. A shared key does every job it is bound to, and its rows say so. Keys used inside windows (Escape, Enter, the arrows and a window's own letters) are not listed here.",
    "Nothing is saved until you press Confirm. A key not saved yet is marked on its row.",
];

/// The pane in `area` (the Settings list column).
pub fn sheet(v: &View, area: Rect, d: &ControlsData) -> Sheet<ControlsRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let mut f = Flow::new(area.inset(16.0), d.scroll);
    let card_pad = 20.0;
    // the intro card: read once, scrolls away
    let intro_h = card_h(v, f.area.w - 2.0 * card_pad, &INTRO);
    if let Some(r) = f.take(intro_h, 16.0) {
        s.boxed(r, Role::Panel, Look::REST);
        let mut y = r.y + card_pad;
        s.text(r.x + card_pad, y, "Controls", Face::Title, k.body(), Align::Left);
        y += v.measure.line_h(Face::Title) + 4.0;
        for p in INTRO {
            y += s.para(v, Rect::new(r.x + card_pad, y, r.w - 2.0 * card_pad, 0.0), p, Face::Small, k.dim()) + 8.0;
        }
    }
    // the head: the law and its buttons, or the Defaults question
    let defaults = d.prompt == Some(Prompt::Defaults);
    // a key-in-use question makes the rest of the pane inert: only its answers stay pressable
    let blocked = matches!(d.prompt, Some(Prompt::Replace { .. }));
    let head_lines: Vec<String> = if defaults {
        vec![DEFAULTS_PROMPT.into()]
    } else {
        let mut l = vec![format!(
            "Nothing is saved until you press {CONFIRM_LABEL}, including Defaults. Leaving this page drops your changes."
        )];
        if d.owed > 0 {
            l.push(unsaved_count(d.owed));
        }
        let refusal = d.notice.as_deref() == Some(MULTIPLE_ASSIGNMENTS) || !d.dupes_ok;
        if let Some(n) = d.notice.as_deref().filter(|n| *n != MULTIPLE_ASSIGNMENTS) {
            l.push(n.into());
        }
        if refusal {
            l.push(MULTIPLE_ASSIGNMENTS.into());
        }
        l
    };
    let line_refs: Vec<&str> = head_lines.iter().map(String::as_str).collect();
    let title_h = if defaults { 0.0 } else { v.measure.line_h(Face::Title) + 4.0 };
    let head_h = card_h(v, f.area.w - 2.0 * card_pad, &line_refs) - title_h + ACT_H + 10.0;
    if let Some(r) = f.take(head_h, 16.0) {
        s.boxed(r, Role::Panel, Look { focus: defaults, ..Look::REST });
        let mut y = r.y + card_pad;
        if defaults {
            s.text(r.x + card_pad, y, "Default controls", Face::Title, k.body(), Align::Left);
            y += v.measure.line_h(Face::Title) + 4.0;
        }
        for (i, l) in head_lines.iter().enumerate() {
            let ink = if l == MULTIPLE_ASSIGNMENTS {
                k.tinted(c(tokens::BLOOD))
            } else if i > 0 && d.owed > 0 && *l == unsaved_count(d.owed) {
                k.brass()
            } else {
                k.dim()
            };
            y += s.para(v, Rect::new(r.x + card_pad, y, r.w - 2.0 * card_pad, 0.0), l, Face::Small, ink) + 8.0;
        }
        let list = if defaults {
            vec![
                Act::primary("Yes", ControlsRequest::Answer(Answer::Yes)),
                Act::new("No", ControlsRequest::Answer(Answer::No)),
            ]
        } else {
            vec![
                Act::new(if d.using_primary { "Primary" } else { "Secondary" }, ControlsRequest::SwitchDict)
                    .disabled(blocked),
                Act::new("Defaults", ControlsRequest::Defaults).disabled(blocked),
                Act::primary(CONFIRM_LABEL, ControlsRequest::Confirm).on(d.owed > 0).disabled(blocked),
            ]
        };
        acts(&mut s, v, r.x + card_pad, y, r.w - 2.0 * card_pad, &list);
    }
    let (want, holders) = prompt_marks(d.prompt.as_ref(), d.using_primary);
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let mut tip: Option<(Rect, &Prompt)> = None;
    for g in &d.groups {
        if let Some(r) = f.take(v.measure.line_h(Face::Title) + 16.0, 0.0) {
            s.boxed(r, Role::Header, Look::REST);
            s.text(r.x + 18.0, r.y + 8.0, g.title.clone(), Face::Title, k.brass(), Align::Left);
        }
        for row in &g.rows {
            let mut subs: Vec<&str> = Vec::new();
            if row.unsaved {
                subs.push(UNSAVED_ROW);
            }
            subs.extend(row.subs.iter().map(String::as_str));
            let h = (12.0 + lb + subs.len() as f64 * (ls + 3.0)).max(52.0);
            let Some(r) = f.take(h, 0.0) else { continue };
            let marked = want == Some(row.action.as_str()) || holders.contains(&row.action.as_str());
            s.boxed(r, Role::ListRow, Look { on: marked || row.unsaved, ..Look::REST });
            s.text(r.x + 18.0, r.y + 6.0, row.label.clone(), Face::Body, k.body(), Align::Left);
            for (i, sub) in subs.iter().enumerate() {
                let ink = if *sub == UNSAVED_ROW { k.brass() } else { k.dim() };
                s.text(r.x + 18.0, r.y + 6.0 + lb + 3.0 + i as f64 * (ls + 3.0), *sub, Face::Small, ink, Align::Left);
            }
            let armed = d.armed.as_deref() == Some(row.action.as_str());
            let word = if armed { ARMED_WORDS } else { row.key.as_str() };
            let kw = act_w(v, word).max(110.0);
            let clear = Rect::new(r.right() - 18.0 - 34.0, r.y + (h - 34.0) / 2.0, 34.0, 34.0);
            let key = Rect::new(clear.x - 2.0 - kw, r.y + (h - ACT_H) / 2.0, kw, ACT_H);
            let look = Look { on: armed || want == Some(row.action.as_str()), disabled: blocked, ..Look::REST };
            let role = match row.clash {
                Clash::Dupe => Role::Warn,
                _ => Role::Button,
            };
            s.button(v, key, word, role, look, ControlsRequest::Arm(row.action.clone()));
            if row.clash == Clash::Cross || row.clash == Clash::Shared {
                let tone = if row.clash == Clash::Cross { "#4a9ae8" } else { tokens::VERDIGRIS };
                s.fill(Rect::new(key.x + 4.0, key.bottom() - 4.0, key.w - 8.0, 2.0), c(tone));
            }
            s.button(v, clear, "X", Role::Button, Look::disabled(blocked), ControlsRequest::Clear(row.action.clone()));
            if let Some(p @ Prompt::Replace { action, .. }) = &d.prompt {
                if *action == row.action {
                    tip = Some((key, p));
                }
            }
        }
        f.gap(16.0);
    }
    // the fixed keys: words and keys only, nothing pressed
    if !d.fixed.is_empty() {
        let note_h = v.measure.wrap(Face::Small, FIXED_KEYS_NOTE, f.area.w - 40.0).len() as f64 * ls;
        if let Some(r) = f.take(v.measure.line_h(Face::Title) + note_h + 30.0, 0.0) {
            s.boxed(r, Role::Header, Look::REST);
            s.text(r.x + 18.0, r.y + 8.0, FIXED_KEYS_HEAD, Face::Title, k.brass(), Align::Left);
            s.para(
                v,
                Rect::new(r.x + 18.0, r.y + 12.0 + v.measure.line_h(Face::Title), r.w - 40.0, 0.0),
                FIXED_KEYS_NOTE,
                Face::Small,
                k.dim(),
            );
        }
        for (label, keyw) in &d.fixed {
            if let Some(r) = f.take(44.0, 0.0) {
                s.boxed(r, Role::Rule, Look::REST);
                s.text(r.x + 18.0, r.y + (44.0 - lb) / 2.0, label.clone(), Face::Body, k.body(), Align::Left);
                s.text(r.right() - 18.0, r.y + (44.0 - lb) / 2.0, keyw.clone(), Face::Body, k.brass(), Align::Right);
            }
        }
        f.gap(16.0);
    }
    if let Some(r) = f.take(ACT_H + 2.0 * card_pad, 0.0) {
        s.boxed(r, Role::Panel, Look::REST);
        let a = Act::primary(CONFIRM_LABEL, ControlsRequest::Confirm).disabled(blocked);
        acts(&mut s, v, r.x + card_pad, r.y + card_pad, r.w, &[a]);
    }
    // the key-in-use question, beside the binding being changed, over everything
    if let Some((key, Prompt::Replace { rows, can_share, .. })) = tip {
        let w = 340.0_f64.min(area.w - 16.0);
        let row_refs: Vec<&str> = rows.iter().map(String::as_str).collect();
        let h = card_h(v, w - 32.0, &row_refs) + ACT_H + 8.0;
        let x = (key.right() - w).clamp(area.x, area.right() - w);
        let y =
            if key.bottom() + 6.0 + h <= area.bottom() { key.bottom() + 6.0 } else { (key.y - 6.0 - h).max(area.y) };
        let r = Rect::new(x, y, w, h);
        s.boxed(r, Role::Window, Look::REST);
        let mut ty = r.y + 16.0;
        s.text(r.x + 16.0, ty, "Key in use", Face::Title, k.body(), Align::Left);
        ty += v.measure.line_h(Face::Title) + 4.0;
        for l in rows {
            ty += s.para(v, Rect::new(r.x + 16.0, ty, w - 32.0, 0.0), l, Face::Small, k.dim()) + 8.0;
        }
        let mut list = vec![
            Act::primary("Yes", ControlsRequest::Answer(Answer::Yes)),
            Act::new("No", ControlsRequest::Answer(Answer::No)),
        ];
        if *can_share {
            list.push(Act::new(SHARE_KEY_LABEL, ControlsRequest::Answer(Answer::Share)));
        }
        acts(&mut s, v, r.x + 16.0, ty, w - 32.0, &list);
    }
    s
}

/// A card's height: its padding, a title line and the wrapped lines (8px apart).
fn card_h(v: &View, w: f64, lines: &[&str]) -> f64 {
    let ls = v.measure.line_h(Face::Small);
    let body: f64 = dfo_js::sum(lines.iter().map(|l| v.measure.wrap(Face::Small, l, w).len() as f64 * ls + 8.0));
    40.0 + v.measure.line_h(Face::Title) + 4.0 + body
}

/// Escape with a question standing answers No (src/ui/enhanced/enhancedMenu.js onKey: `dismissControlsPrompt`).
pub fn key(d: &ControlsData, escape: bool) -> Option<ControlsRequest> {
    (escape && d.prompt.is_some() && d.armed.is_none()).then_some(ControlsRequest::Answer(Answer::No))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn sample(prompt: Option<Prompt>) -> ControlsData {
        let row = |a: &str, key: &str| KeyRow {
            action: a.into(),
            label: a.into(),
            key: key.into(),
            unsaved: a == "Jump",
            clash: Clash::None,
            subs: vec![],
        };
        ControlsData {
            using_primary: true,
            armed: None,
            prompt,
            owed: 1,
            notice: None,
            dupes_ok: true,
            groups: vec![KeyGroup { title: "Movement".into(), rows: vec![row("Jump", "Space"), row("Crouch", "C")] }],
            fixed: vec![("Map".into(), "M".into())],
            scroll: 0.0,
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(unsaved_count(1), "1 change not saved yet. Press Confirm to keep it.");
        assert_eq!(unsaved_count(3), "3 changes not saved yet. Press Confirm to keep them.");
        let p = Prompt::Replace {
            action: "Jump".into(),
            holders: vec![
                Holder { action: "Swim".into(), primary: true },
                Holder { action: "Fly".into(), primary: false },
            ],
            using_primary: true,
            rows: vec![],
            can_share: false,
        };
        assert_eq!(prompt_marks(Some(&p), true), (Some("Jump"), vec!["Swim"]));
        assert_eq!(prompt_marks(None, true), (None, vec![]));
    }

    #[test]
    fn rows_arm_and_a_standing_question_holds_the_rest() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let area = Rect::new(0.0, 0.0, 700.0, 3000.0);
        let reqs: Vec<_> = sheet(&v, area, &sample(None)).hits().into_iter().map(|(_, q)| q).collect();
        assert!(reqs.contains(&ControlsRequest::Arm("Crouch".into())));
        assert!(reqs.contains(&ControlsRequest::Clear("Jump".into())));
        let p = Prompt::Replace {
            action: "Jump".into(),
            holders: vec![],
            using_primary: true,
            rows: vec!["Space is in use.".into()],
            can_share: true,
        };
        let reqs: Vec<_> = sheet(&v, area, &sample(Some(p))).hits().into_iter().map(|(_, q)| q).collect();
        assert!(!reqs.contains(&ControlsRequest::Arm("Crouch".into())));
        assert!(reqs.contains(&ControlsRequest::Answer(Answer::Share)));
    }
}
