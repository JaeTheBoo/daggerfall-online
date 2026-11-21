//! The guild window's Ranks page (`src/ui/guild/guildRanksPage.js`): the ranks by name with how many stand at each, and
//! what each rank may do as a grid, a power a row and a rank under the guildmaster a column. The guildmaster edits both
//! (a field a rank, one added or taken at the bottom; a tick a cell) and saves them; every other member reads them.
//!
//! The guild law decides who may edit, which names stand and what a save sends: the host hands the page `master` and a
//! `names_ok` check (`guildMay(me, 'renameRanks')`, `guildRankNamesOf`), and turns [`RanksRequest::SetPowers`]'s whole
//! table into the changes the service keeps (`guildPowersChanged`). The page keeps only its drafts.
use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::sheet::{Align, Face, Sheet};
use dfo_ui_enhanced::tones::c;

use super::social::{acts, card, field, frame, ink, note, sec, Press, BONE, BRASS, DIM};
use crate::flow::Flow;

/// dfo-society's `GUILD_RANKS_MIN`, `GUILD_RANKS_MAX` and `GUILD_RANK_NAME_MAX`, for the presses' reasons and the
/// field's length (the service checks again).
pub const RANKS_MIN: usize = 4;
pub const RANKS_MAX: usize = 8;
pub const RANK_NAME_MAX: usize = 20;

/// An editable power's name on the grid (`guildPowerName`).
pub fn power_name(p: &str) -> &str {
    match p {
        "invite" => "Invite and answer requests",
        "remove" => "Remove lower ranks",
        "promote" => "Promote and demote",
        "deposit" => "Put into the treasuries",
        "withdraw" => "Take from the treasuries",
        "vaultGrant" => "Set vault access",
        "shop" => "Buy hall furniture",
        "logo" => "Send a guild logo",
        "hallEntry" => "Choose who enters the hall",
        "decorate" => "Decorate the hall",
        "notes" => "Take down board notes",
        _ => p,
    }
}

/// What the page is handed: the guild's rank names, how many members stand at each, and for each editable power (in
/// `GUILD_POWERS_EDITABLE` order) the ranks under the guildmaster that hold it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RanksView {
    pub id: String,
    pub names: Vec<String>,
    pub counts: Vec<usize>,
    pub powers: Vec<(String, Vec<usize>)>,
    /// May rename the ranks and set the powers (the guild law's answer for the reader's rank).
    pub master: bool,
    /// An act is out: every press waits.
    pub busy: bool,
}

/// What the page asks the guild book for.
#[derive(Debug, Clone, PartialEq)]
pub enum RanksRequest {
    RenameRanks(Vec<String>),
    /// The whole table; the host keeps only what differs from the law's default.
    SetPowers(Vec<(String, Vec<usize>)>),
    /// Back to the law's defaults (`setPowers({})`).
    ResetPowers,
}

impl RanksRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            RanksRequest::RenameRanks(n) => ("renameRanks", n.clone()),
            RanksRequest::SetPowers(t) => (
                "setPowers",
                t.iter()
                    .map(|(p, r)| format!("{p}={}", r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")))
                    .collect(),
            ),
            RanksRequest::ResetPowers => ("setPowers", vec![]),
        };
        UiAsk { screen: "guild".into(), verb: verb.into(), args }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Field(usize),
    Add,
    Drop,
    SaveNames,
    Tick(usize, usize),
    SavePowers,
    Reset,
    ResetSure,
}

/// The page's drafts, each kept for the view it was taken from (`rankNamesFor`, `powersFor`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuildRanksPage {
    names: Option<(String, Vec<String>)>,
    powers: Option<(String, Vec<Vec<usize>>)>,
    pub focus: Option<usize>,
    pub armed_reset: bool,
}

const SAME: &str = "unchanged";
const WAIT: &str = "a moment";

impl GuildRanksPage {
    fn names_key(v: &RanksView) -> String {
        format!("{}|{}", v.id, v.names.join("\u{1f}"))
    }

    fn powers_key(v: &RanksView) -> String {
        format!("{}|{}|{:?}", v.id, v.names.len(), v.powers)
    }

    fn holders(v: &RanksView) -> Vec<Vec<usize>> {
        let n = v.names.len();
        v.powers.iter().map(|(_, r)| r.iter().copied().filter(|&x| x > 0 && x < n).collect()).collect()
    }

    /// The drafts taken afresh when the guild's own names or table moved under them.
    fn sync(&mut self, v: &RanksView) {
        if !v.master {
            return;
        }
        let k = Self::names_key(v);
        if self.names.as_ref().is_none_or(|(f, _)| *f != k) {
            self.names = Some((k, v.names.clone()));
        }
        let k = Self::powers_key(v);
        if self.powers.as_ref().is_none_or(|(f, _)| *f != k) {
            self.powers = Some((k, Self::holders(v)));
        }
    }

    pub fn draft_names<'a>(&'a self, v: &'a RanksView) -> &'a [String] {
        self.names.as_ref().map_or(&v.names, |(_, n)| n)
    }

    fn names_same(&self, v: &RanksView) -> bool {
        self.draft_names(v) == v.names.as_slice()
    }

    fn powers_same(&self, v: &RanksView) -> bool {
        self.powers.as_ref().is_none_or(|(_, p)| *p == Self::holders(v))
    }

    /// Save ranks' reason to stay shut, if any.
    fn save_why(&self, v: &RanksView, names_ok: bool) -> Option<&'static str> {
        if v.busy {
            Some(WAIT)
        } else if !names_ok {
            Some("different names of 1 to 20 letters")
        } else if self.names_same(v) {
            Some(SAME)
        } else {
            None
        }
    }

    /// A press on the page; a request when it goes to the book.
    pub fn press(&mut self, hit: Hit, v: &RanksView, names_ok: bool) -> Option<RanksRequest> {
        self.sync(v);
        if !matches!(hit, Hit::Field(_)) {
            self.focus = None;
        }
        let len = self.draft_names(v).len();
        match hit {
            Hit::Field(i) => self.focus = Some(i),
            Hit::Add if len < RANKS_MAX && !v.busy => {
                if let Some((_, n)) = &mut self.names {
                    n.push(format!("Rank {}", len + 1));
                }
            }
            Hit::Drop if len > RANKS_MIN && !v.busy => {
                if let Some((_, n)) = &mut self.names {
                    n.pop();
                }
            }
            Hit::SaveNames if self.save_why(v, names_ok).is_none() => {
                return Some(RanksRequest::RenameRanks(self.draft_names(v).to_vec()));
            }
            Hit::Tick(p, r) => {
                if let Some((_, t)) = &mut self.powers {
                    if let Some(row) = t.get_mut(p) {
                        if let Some(i) = row.iter().position(|&x| x == r) {
                            row.remove(i);
                        } else {
                            row.push(r);
                            row.sort_unstable();
                        }
                    }
                }
            }
            Hit::SavePowers if !v.busy && !self.powers_same(v) => {
                let t = self.powers.as_ref().map(|(_, t)| t.clone()).unwrap_or_default();
                let table = v.powers.iter().zip(t).map(|((p, _), r)| (p.clone(), r)).collect();
                return Some(RanksRequest::SetPowers(table));
            }
            Hit::Reset if !v.busy => self.armed_reset = true,
            Hit::ResetSure if !v.busy => {
                self.armed_reset = false;
                return Some(RanksRequest::ResetPowers);
            }
            _ => {}
        }
        None
    }

    /// A key while a name has the caret: Backspace, Tab to the next field, Escape lets it go.
    pub fn key(&mut self, code: &str) {
        let Some(i) = self.focus else { return };
        match code {
            "Backspace" => {
                if let Some((_, n)) = &mut self.names {
                    if let Some(s) = n.get_mut(i) {
                        s.pop();
                    }
                }
            }
            "Tab" => self.focus = self.names.as_ref().map(|(_, n)| (i + 1) % n.len().max(1)),
            "Escape" | "Enter" => self.focus = None,
            _ => {}
        }
    }

    /// A letter typed into the focused name, up to the law's length.
    pub fn typed(&mut self, ch: char) {
        let Some(i) = self.focus else { return };
        if let Some(s) = self.names.as_mut().and_then(|(_, n)| n.get_mut(i)) {
            if !ch.is_control() && s.chars().count() < RANK_NAME_MAX {
                s.push(ch);
            }
        }
    }

    /// The book's answer: a save that stood drops its draft, so the page reads the guild's own again.
    pub fn answered(&mut self, req: &RanksRequest, ok: bool) {
        if !ok {
            return;
        }
        match req {
            RanksRequest::RenameRanks(_) => self.names = None,
            RanksRequest::SetPowers(_) | RanksRequest::ResetPowers => self.powers = None,
        }
    }

    /// The page's cards into the guild window's column; answers each card's box.
    pub fn draw(
        &mut self,
        f: &mut Flow<'_, '_, Hit>,
        v: &RanksView,
        names_ok: &dyn Fn(&[String]) -> bool,
    ) -> Vec<Rect> {
        self.sync(v);
        let ok = names_ok(self.draft_names(v));
        let a = card(f, |f| self.names_card(f, v, ok));
        let b = card(f, |f| self.grid_card(f, v));
        vec![a, b]
    }

    fn names_card(&self, f: &mut Flow<'_, '_, Hit>, v: &RanksView, names_ok: bool) {
        sec(f, "Ranks");
        note(f, &format!("A guild has {RANKS_MIN} to {RANKS_MAX} ranks. New members join at the lowest."));
        if !v.master {
            f.y += 4.0;
            for (r, name) in v.names.iter().enumerate() {
                let n = v.counts.get(r).copied().unwrap_or(0);
                let m = if n == 1 { "member" } else { "members" };
                f.sheet.text(f.x, f.y, format!("{}. {name} - {n} {m}", r + 1), Face::Body, ink(BONE), Align::Left);
                f.y += 19.0 + 2.0;
            }
            f.y += 2.0;
            return;
        }
        let names = self.draft_names(v);
        let fw = f.w.min(460.0);
        f.y += 6.0;
        for (i, name) in names.iter().enumerate() {
            if i > 0 {
                f.y += 4.0;
            }
            field(f, fw, &format!("Rank {}", i + 1), name, self.focus == Some(i), Hit::Field(i));
        }
        f.y += 6.0;
        let len = names.len();
        let moving: usize = v.counts.iter().skip(len).sum();
        if moving > 0 {
            let who = if moving == 1 { "member moves" } else { "members move" };
            let to = names.last().map_or("the lowest rank", |s| s.as_str());
            note(f, &format!("If you save, {moving} {who} to {to}."));
        }
        let max_why = format!("{RANKS_MAX} at most");
        let min_why = format!("{RANKS_MIN} at least");
        acts(
            f,
            &[
                (
                    Press {
                        label: "Add a rank",
                        enabled: len < RANKS_MAX && !v.busy,
                        why: Some(if len >= RANKS_MAX { &max_why } else { WAIT }),
                        warn: false,
                    },
                    Hit::Add,
                ),
                (
                    Press {
                        label: "Remove the lowest",
                        enabled: len > RANKS_MIN && !v.busy,
                        why: Some(if len <= RANKS_MIN { &min_why } else { WAIT }),
                        warn: false,
                    },
                    Hit::Drop,
                ),
            ],
        );
        let why = self.save_why(v, names_ok);
        acts(f, &[(Press { label: "Save ranks", enabled: why.is_none(), why, warn: false }, Hit::SaveNames)]);
    }

    fn grid_card(&self, f: &mut Flow<'_, '_, Hit>, v: &RanksView) {
        sec(f, "What each rank may do");
        note(f, "The guildmaster may do all of it. A rank acts only on the ranks under its own.");
        let names = &v.names;
        let n = names.len();
        let held = match (&self.powers, v.master) {
            (Some((_, t)), true) => t.clone(),
            _ => Self::holders(v),
        };
        // the table: the powers' column as wide as its longest name, a rank's at least 56px; 4px 8px a cell
        let m = |face, t: &str| f.v.measure.width(face, t);
        let first = v.powers.iter().map(|(p, _)| m(Face::Small, power_name(p))).fold(0.0, f64::max) + 16.0;
        let cols: Vec<f64> = (1..n).map(|r| m(Face::Small, &names[r]).max(56.0) + 16.0).collect();
        f.y += 4.0;
        let rule = c("rgba(255,255,255,0.06)");
        // the rows' heights as Chrome lays the table at the window's line height (measured in the JS window)
        let head_h = 22.0;
        f.sheet.fill(Rect::new(f.x, f.y, first, head_h - 1.0), c("#161b22"));
        let mut x = f.x + first;
        for (i, w) in cols.iter().enumerate() {
            f.sheet.text(x + w / 2.0, f.y + 5.0, names[i + 1].clone(), Face::Small, ink(BRASS), Align::Centre);
            x += w;
        }
        let total = first + dfo_js::sum(cols.iter().copied());
        f.sheet.fill(Rect::new(f.x, f.y + head_h - 1.0, total, 1.0), rule);
        f.y += head_h;
        let row_h = 31.0;
        for (pi, (p, _)) in v.powers.iter().enumerate() {
            f.sheet.fill(Rect::new(f.x, f.y, first, row_h - 1.0), c("#161b22"));
            f.sheet.text(f.x + 8.0, f.y + 9.0, power_name(p), Face::Small, ink("#cdbf9f"), Align::Left);
            let mut x = f.x + first;
            for (ci, w) in cols.iter().enumerate() {
                let r = ci + 1;
                let has = held.get(pi).is_some_and(|h| h.contains(&r));
                let bx = Rect::new((x + w / 2.0 - 8.0).round(), f.y + 7.0, 16.0, 16.0);
                if v.master {
                    tick_box(f.sheet, bx, has);
                    f.sheet.hit(bx, Hit::Tick(pi, r));
                } else if has {
                    // the read-only mark: a tick drawn, not the font's (the pixel face has no check glyph)
                    tick(f.sheet, bx, DIM);
                } else {
                    f.sheet.fill(Rect::new(bx.x + 4.0, bx.y + 8.0, 8.0, 1.0), c(DIM));
                }
                x += w;
            }
            f.sheet.fill(Rect::new(f.x, f.y + row_h - 1.0, total, 1.0), rule);
            f.y += row_h;
        }
        f.y += 4.0;
        if !v.master {
            return;
        }
        let why = if v.busy {
            Some(WAIT)
        } else if self.powers_same(v) {
            Some(SAME)
        } else {
            None
        };
        let save = (Press { label: "Save permissions", enabled: why.is_none(), why, warn: false }, Hit::SavePowers);
        let reset = if self.armed_reset {
            (Press { label: "Sure? Defaults", enabled: !v.busy, why: Some(WAIT), warn: true }, Hit::ResetSure)
        } else {
            (Press { label: "Use the defaults", enabled: !v.busy, why: Some(WAIT), warn: false }, Hit::Reset)
        };
        acts(f, &[save, reset]);
    }
}

/// Chrome's checkbox with `accent-color` brass: a brass square with a white tick, or a light box with a grey edge.
fn tick_box(s: &mut Sheet<Hit>, r: Rect, on: bool) {
    if on {
        s.fill(r, c(BRASS));
        tick(s, r, "#ffffff");
    } else {
        s.fill(r, c("#ffffff"));
        frame(s, r, "#767676");
    }
}

fn tick(s: &mut Sheet<Hit>, r: Rect, css: &str) {
    let k = c(css);
    for i in 0..3 {
        s.fill(Rect::new(r.x + 3.0 + i as f64, r.y + 7.0 + i as f64, 2.0, 2.0), k);
    }
    for i in 0..6 {
        s.fill(Rect::new(r.x + 6.0 + i as f64, r.y + 9.0 - i as f64, 2.0, 2.0), k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::{MonoMeasure, View};
    use dfo_ui_enhanced::skin::{Dress, Skin};

    pub fn view() -> RanksView {
        let p = |k: &str, r: &[usize]| (k.to_string(), r.to_vec());
        RanksView {
            id: "g1".into(),
            names: ["Guildmaster", "Officer", "Member", "Recruit"].map(String::from).to_vec(),
            counts: vec![1, 0, 0, 1],
            powers: vec![p("invite", &[1]), p("deposit", &[1, 2, 3])],
            master: true,
            busy: false,
        }
    }

    #[test]
    fn names_added_saved_and_the_grid_ticked() {
        let mm = MonoMeasure { glyph: 7.0 };
        let vw = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let v = view();
        let ok = |n: &[String]| n.iter().all(|s| !s.is_empty());
        let mut page = GuildRanksPage::default();
        let mut s = Sheet::new();
        let mut f = Flow::new(&mut s, &vw, 0.0, 600.0, 0.0);
        page.draw(&mut f, &v, &ok);
        assert!(s.hits().iter().all(|(_, h)| *h != Hit::SaveNames), "unchanged: Save is shut");
        assert!(s.hits().iter().all(|(_, h)| *h != Hit::Drop), "four at least");
        assert_eq!(page.press(Hit::Add, &v, true), None);
        assert_eq!(page.draft_names(&v).len(), 5);
        page.press(Hit::Field(4), &v, true);
        page.key("Backspace");
        page.typed('X');
        assert_eq!(page.draft_names(&v)[4], "Rank X");
        let Some(RanksRequest::RenameRanks(n)) = page.press(Hit::SaveNames, &v, true) else { panic!("save") };
        assert_eq!(n.len(), 5);
        assert_eq!(page.press(Hit::SavePowers, &v, true), None, "nothing ticked");
        page.press(Hit::Tick(0, 2), &v, true);
        let r = page.press(Hit::SavePowers, &v, true).expect("ticked");
        assert_eq!(r, RanksRequest::SetPowers(vec![("invite".into(), vec![1, 2]), ("deposit".into(), vec![1, 2, 3])]));
        assert_eq!(r.ask().args[0], "invite=1,2");
        assert_eq!(page.press(Hit::Reset, &v, true), None);
        assert_eq!(page.press(Hit::ResetSure, &v, true), Some(RanksRequest::ResetPowers));
        let read = RanksView { master: false, ..v };
        let mut s = Sheet::new();
        let mut f = Flow::new(&mut s, &vw, 0.0, 600.0, 0.0);
        GuildRanksPage::default().draw(&mut f, &read, &ok);
        assert!(s.hits().is_empty(), "a member only reads");
    }
}
