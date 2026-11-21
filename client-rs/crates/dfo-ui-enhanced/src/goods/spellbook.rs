//! The spellbook (`src/ui/enhanced/enhancedSpellbook.js`, `mountEnhancedSpellbook`): the `.px-win` with its head
//! (Spellbook and the magicka under it, Close), the rail of spells (name and cost), and the chosen spell's page - its
//! name between wings, its cost (and "Not enough magicka"), its target and element chips, its effects with their
//! numbers, the presses (Ready, Quickslot or the hotbar's, the PvP set, Rename, Icon, No icon, Delete), the icon grid,
//! the rename field, the notice and the delete question.
//!
//! `bookModel` reads each spell through the effect law (`spellPointCost`, `classicEffectSettings`); here the rows come
//! in as plain data (`BookData`). The pure parts are ported: an effect's three number lines (`effect_parts`), the
//! cost line, the book's fixed words.
//!
//! Departures: a spell row is not dragged to the hotbar from here (the app starts that drag); the icon grid shows
//! the pictures the app hands in (`icons`) and each icon's number when it has none.

use dfo_ui::TexId;

use super::common::{ask, divider, finish, fit, head, journal, qname, rail_row, window, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

pub const NO_SPELLS: &str = "No spells yet.";
pub const NO_EFFECTS: &str = "No effects.";
pub const DELETE_SPELL_PROMPT: &str = "Do you want to delete this spell?";
pub const CANNOT_DELETE_VAMP: &str = "Cannot delete special vampire spells.";
pub const CANNOT_DELETE_WERE: &str = "Cannot delete special lycanthropy spell.";
pub const EFFECT_NOT_FOUND: &str = "<effect not found>";
pub const ENTER_SPELL_NAME: &str = "Enter spell name :";
pub const SLOTTED_TEXT: &str =
    "In the quickslot. Press its key to ready it, or hold the key to cycle through your spells.";
pub const UNSLOTTED_TEXT: &str = "Taken out of the quickslot.";
/// The rename field's limit (`maxLength`).
pub const NAME_MAX: usize = 30;

/// An effect's numbers as `classicEffectSettings` gives them; a part is drawn only where the template has it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EffectNumbers {
    pub duration: Option<(i64, i64, i64)>,
    pub chance: Option<(i64, i64, i64)>,
    /// `(baseMin, baseMax, plusMin, plusMax, perLevel)`.
    pub magnitude: Option<(i64, i64, i64, i64, i64)>,
}

/// `effectWords`' parts: the duration, chance and magnitude lines.
pub fn effect_parts(n: EffectNumbers) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some((base, plus, per)) = n.duration {
        parts.push(format!("Duration: {base} + {plus} per {per} level(s)"));
    }
    if let Some((base, plus, per)) = n.chance {
        parts.push(format!("Chance: {base} + {plus} per {per} level(s)"));
    }
    if let Some((bmin, bmax, pmin, pmax, per)) = n.magnitude {
        parts.push(format!("Magnitude: {bmin} - {bmax} + {pmin} - {pmax} per {per} level(s)"));
    }
    parts
}

/// The cost line under the name, and whether it is short.
pub fn cost_line(cost: i64, magicka: Option<i64>) -> (String, bool) {
    let short = magicka.is_some_and(|m| cost > m);
    if short {
        (format!("{cost} spell points. Not enough magicka"), true)
    } else {
        (format!("{cost} spell points"), false)
    }
}

/// One effect as the page shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EffectRow {
    pub group: String,
    pub subgroup: String,
    pub parts: Vec<String>,
}

/// One spell (`bookModel`'s row).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellRow {
    pub name: String,
    pub cost: i64,
    /// Why it cannot be deleted (a vampire's or a lycanthrope's spell).
    pub undeletable: Option<String>,
    pub effects: Vec<EffectRow>,
    pub target: Option<String>,
    pub element: Option<String>,
    pub no_icon: bool,
    pub icon: usize,
    /// In the quickslot (or, in hotbar mode, the shown slot it holds).
    pub slotted: Option<usize>,
    /// `spellInitials`: what "No icon" shows instead.
    pub initials: String,
}

/// The book, one frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BookData {
    pub magicka: Option<i64>,
    pub rows: Vec<SpellRow>,
    pub picked: usize,
    pub notice: Option<String>,
    pub renaming: Option<String>,
    pub choosing_icon: bool,
    /// The icon grid's pictures (`SPELL_ICON_COUNT` of them), none where not loaded.
    pub icons: Vec<Option<TexId>>,
    pub deleting: bool,
    /// The hotbar stands over the diamond (`hotbarMode`).
    pub hotbar: bool,
    /// The PvP set's press label, when there is a second set.
    pub second_set: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookRequest {
    Pick(usize),
    Ready,
    Quickslot,
    Hotbar,
    SecondSet,
    Rename,
    RenameSave,
    Icon,
    NoIcon,
    IconPick(usize),
    Delete,
    Yes,
    No,
    Close,
    /// A press outside the window closes the book (`closeOnOutsideTap`).
    Outside,
    /// A press on the window's own ground: nothing.
    Inside,
}

#[allow(clippy::too_many_arguments)]
fn press(
    s: &mut Sheet<BookRequest>,
    v: &View,
    x: f64,
    y: f64,
    word: &str,
    role: Role,
    on: bool,
    req: BookRequest,
) -> f64 {
    let w = (v.measure.width(Face::Small, word) + 28.0).ceil();
    let r = Rect::new(x, y, w, ACT_H - 6.0);
    let look = Look { on, ..v.look_at(r) };
    s.boxed(r, role, look);
    s.label(v, r, word, Face::Small, v.kit().ink(role, look));
    s.hit(r, req);
    w
}

/// The book, built.
pub fn sheet(v: &View, d: &BookData) -> Sheet<BookRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    s.hit(v.screen(), BookRequest::Outside);
    let win = window(&mut s, v, 920.0, 620.0_f64.min(v.h * 0.86));
    s.hit(win, BookRequest::Inside);
    let body = head(&mut s, v, win, "Spellbook", Some(BookRequest::Close));
    if let Some(m) = d.magicka {
        s.text(win.x + win.w / 2.0, body.y - 14.0, format!("{m} magicka"), Face::Small, k.dim(), Align::Centre);
    }
    let body = Rect::new(body.x + 26.0, body.y + 18.0, body.w - 52.0, body.h - 30.0);
    if d.rows.is_empty() {
        s.text(body.x + body.w / 2.0, body.y + 24.0, NO_SPELLS, Face::Body, k.dim(), Align::Centre);
        return finish(v, s);
    }
    let picked = d.picked.min(d.rows.len() - 1);
    let (rail, detail) = journal(&mut s, body);
    for (i, r) in d.rows.iter().enumerate() {
        let rr = Rect::new(rail.x, rail.y + 4.0 + i as f64 * 44.0, rail.w, 44.0);
        if rr.bottom() > rail.bottom() {
            break;
        }
        rail_row(&mut s, v, rr, &r.name, i == picked, Some(&r.cost.to_string()), BookRequest::Pick(i));
    }
    let sel = &d.rows[picked];
    let (x, w) = (detail.x, detail.w);
    let mut y = detail.y;
    y += qname(&mut s, v, x, y, w, &sel.name);
    let (cost, short) = cost_line(sel.cost, d.magicka);
    s.text(
        x + w / 2.0,
        y - 8.0,
        cost,
        Face::Small,
        if short { k.gold() } else { k.tinted(c("#c5bda2")) },
        Align::Centre,
    );
    y += v.measure.line_h(Face::Small) + 4.0;
    let chips: Vec<&String> = [sel.target.as_ref(), sel.element.as_ref()].into_iter().flatten().collect();
    if !chips.is_empty() {
        let widths: Vec<f64> = chips.iter().map(|t| v.measure.width(Face::Small, t) + 20.0).collect();
        let mut cx = x + (w - dfo_js::sum(widths.iter().copied()) - 8.0 * (widths.len() as f64 - 1.0)) / 2.0;
        for (t, cw) in chips.iter().zip(widths) {
            let r = Rect::new(cx.max(x), y, cw.min(w), 26.0);
            s.boxed(r, Role::Chip, Look::REST);
            s.label(v, r, &fit(v, Face::Small, t, r.w - 8.0), Face::Small, k.ink(Role::Chip, Look::REST));
            cx += cw + 8.0;
        }
        y += 34.0;
    }
    y += divider(&mut s, v, x, y, w, "Effects");
    // the presses, the icon grid and the rename field stand under the effects; a long list gives way to them
    let grid_h = if d.choosing_icon {
        16.0 + ((d.icons.len().max(1) as f64 / ((w - 16.0) / 50.0).floor().max(1.0)).ceil() * 50.0).min(200.0)
    } else {
        0.0
    };
    let rename_h = if d.renaming.is_some() { ACT_H + 12.0 } else { 0.0 };
    let notice_h = if d.notice.is_some() { 2.0 * v.measure.line_h(Face::Small) + 10.0 } else { 0.0 };
    let acts_rows = if w < 560.0 { 2.0 } else { 1.0 };
    let foot = detail.bottom() - acts_rows * (ACT_H + 4.0) - grid_h - rename_h - notice_h - 10.0;
    let lh = v.measure.line_h(Face::Small);
    if sel.effects.is_empty() {
        s.text(x + w / 2.0, y, NO_EFFECTS, Face::Body, k.dim(), Align::Centre);
    }
    for e in &sel.effects {
        if y + v.measure.line_h(Face::Body) > foot {
            break;
        }
        s.text(x + 4.0, y + (v.measure.line_h(Face::Body) - lh) / 2.0, "\u{25c6}", Face::Small, k.gold(), Align::Left);
        s.text(x + 22.0, y, fit(v, Face::Body, &e.group, w * 0.55), Face::Body, k.body(), Align::Left);
        if !e.subgroup.is_empty() {
            let gx = x + 22.0 + v.measure.width(Face::Body, &fit(v, Face::Body, &e.group, w * 0.55)) + 10.0;
            s.text(
                gx,
                y + (v.measure.line_h(Face::Body) - lh) / 2.0,
                fit(v, Face::Small, &e.subgroup, (x + w - gx).max(0.0)),
                Face::Small,
                k.dim(),
                Align::Left,
            );
        }
        y += v.measure.line_h(Face::Body);
        for p in &e.parts {
            if y + lh > foot {
                break;
            }
            s.text(x + 22.0, y, fit(v, Face::Small, p, w - 22.0), Face::Small, k.tinted(c("#c5bda2")), Align::Left);
            y += lh;
        }
        y += 8.0;
    }
    // the presses (`.sb-acts`) follow the effects, as the JS's flow lays them
    let mut ax = x;
    let mut ay = y.min(foot) + 10.0;
    let mut presses: Vec<(String, Role, bool, BookRequest)> =
        vec![("Ready".into(), Role::Primary, false, BookRequest::Ready)];
    if d.hotbar {
        let word = match sel.slotted {
            Some(at) => format!("Off hotbar {}", at + 1),
            None => "Add to hotbar".into(),
        };
        presses.push((word, Role::Button, sel.slotted.is_some(), BookRequest::Hotbar));
    } else {
        let word = if sel.slotted.is_some() { "Unslot" } else { "Quickslot" };
        presses.push((word.into(), Role::Button, sel.slotted.is_some(), BookRequest::Quickslot));
    }
    if let Some(l) = &d.second_set {
        presses.push((l.clone(), Role::Button, false, BookRequest::SecondSet));
    }
    presses.push(("Rename".into(), Role::Button, false, BookRequest::Rename));
    presses.push(("Icon".into(), Role::Button, d.choosing_icon, BookRequest::Icon));
    presses.push((
        if sel.no_icon { "Use icon" } else { "No icon" }.into(),
        Role::Button,
        sel.no_icon,
        BookRequest::NoIcon,
    ));
    presses.push(("Delete".into(), Role::Button, false, BookRequest::Delete));
    for (word, role, on, req) in presses {
        let pw = (v.measure.width(Face::Small, &word) + 28.0).ceil();
        if ax + pw > x + w {
            ax = x;
            ay += ACT_H;
        }
        ax += press(&mut s, v, ax, ay, &word, role, on, req) + 8.0;
    }
    ay += ACT_H + 4.0;
    if d.choosing_icon {
        let g = Rect::new(x, ay + 6.0, w, grid_h - 10.0);
        s.boxed(g, Role::Well, Look::REST);
        let per = ((g.w - 16.0) / 50.0).floor().max(1.0) as usize;
        for (n, pic) in d.icons.iter().enumerate() {
            let r = Rect::new(g.x + 8.0 + (n % per) as f64 * 50.0, g.y + 8.0 + (n / per) as f64 * 50.0, 44.0, 44.0);
            if r.bottom() > g.bottom() - 4.0 {
                break;
            }
            let on = !sel.no_icon && n == sel.icon;
            let look = Look { on, ..v.look_at(r) };
            s.boxed(r, Role::Tile, look);
            match pic {
                Some(t) => s.image(r.centre(32.0, 32.0), *t),
                None => s.label(v, r, &(n + 1).to_string(), Face::Small, k.dim()),
            }
            s.hit(r, BookRequest::IconPick(n));
        }
        ay = g.bottom() + 4.0;
    }
    if let Some(text) = &d.renaming {
        let label = ENTER_SPELL_NAME;
        let lw = v.measure.width(Face::Small, label);
        s.text(x, ay + 6.0 + (ACT_H - 6.0 - lh) / 2.0, label, Face::Small, k.dim(), Align::Left);
        let save_w = (v.measure.width(Face::Small, "Save") + 28.0).ceil();
        let field = Rect::new(x + lw + 10.0, ay + 6.0, (w - lw - save_w - 20.0).max(40.0), ACT_H - 6.0);
        s.boxed(field, Role::Input, Look { focus: true, ..Look::REST });
        s.text(
            field.x + 8.0,
            field.y + (field.h - lh) / 2.0,
            fit(v, Face::Small, text, field.w - 12.0),
            Face::Small,
            k.body(),
            Align::Left,
        );
        press(&mut s, v, field.right() + 10.0, ay + 6.0, "Save", Role::Primary, false, BookRequest::RenameSave);
        ay += ACT_H + 6.0;
    }
    if let Some(n) = &d.notice {
        s.para(v, Rect::new(x, ay + 4.0, w, 0.0), n, Face::Small, k.tinted(c("#d98074")));
    }
    if d.deleting {
        s.hit(win, BookRequest::No);
        ask(&mut s, v, win, &[DELETE_SPELL_PROMPT.to_string()], ("Yes", BookRequest::Yes), Some(BookRequest::No));
    }
    finish(v, s)
}

/// The book's keys (`onKey`): Y/N on the question; Up/Down step the rail (wrapping); Back shuts the icon grid, then
/// the book; the spell key closes it too.
pub fn key(d: &BookData, k: Key) -> Option<BookRequest> {
    let n = d.rows.len();
    if d.deleting {
        return match k {
            Key::Yes => Some(BookRequest::Yes),
            Key::No | Key::Back => Some(BookRequest::No),
            _ => None,
        };
    }
    match k {
        Key::Down if n > 0 => Some(BookRequest::Pick((d.picked + 1) % n)),
        Key::Up if n > 0 => Some(BookRequest::Pick((d.picked + n - 1) % n)),
        Key::Back if d.choosing_icon => Some(BookRequest::Icon),
        Key::Back | Key::CastSpell => Some(BookRequest::Close),
        _ => None,
    }
}

/// The rename field's text as the book saves it (`form.onsubmit`): control characters as spaces, trimmed.
pub fn clean_name(typed: &str) -> String {
    typed
        .chars()
        .map(|ch| if (ch as u32) < 0x20 || ch as u32 == 0x7f { ' ' } else { ch })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    pub fn sample() -> BookData {
        BookData {
            magicka: Some(30),
            rows: vec![
                SpellRow {
                    name: "Fireball".into(),
                    cost: 42,
                    effects: vec![EffectRow {
                        group: "Damage".into(),
                        subgroup: "Health".into(),
                        parts: effect_parts(EffectNumbers { magnitude: Some((1, 10, 1, 4, 2)), ..Default::default() }),
                    }],
                    target: Some("Area around caster".into()),
                    element: Some("Fire".into()),
                    initials: "FI".into(),
                    ..Default::default()
                },
                SpellRow { name: "Heal".into(), cost: 12, slotted: Some(0), ..Default::default() },
            ],
            icons: vec![None; 12],
            ..Default::default()
        }
    }

    #[test]
    fn the_book_lays_out_inside_and_its_presses_land() {
        let m = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let mut d = sample();
            d.choosing_icon = true;
            d.renaming = Some("Fireball".into());
            d.notice = Some("Icon changed.".into());
            let s = sheet(&v, &d);
            assert!(hits_inside(&s, v.screen()));
            assert!(boxes_inside(&s, v.screen()));
            for req in [BookRequest::Ready, BookRequest::Pick(1), BookRequest::Delete] {
                let (r, _) = s.hits().into_iter().find(|(_, q)| *q == req).expect("press");
                assert_eq!(s.hit_at(r.x + 3.0, r.y + 3.0), Some(req));
            }
            assert!(s.words().contains(&"42 spell points. Not enough magicka"));
        }
    }

    #[test]
    fn the_question_covers_the_book() {
        let m = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &m);
        let mut d = sample();
        d.deleting = true;
        let s = sheet(&v, &d);
        let (r, _) = s.hits().into_iter().find(|(_, q)| *q == BookRequest::Ready).expect("ready");
        assert_ne!(s.hit_at(r.x + 3.0, r.y + 3.0), Some(BookRequest::Ready));
        assert_eq!(key(&d, Key::Back), Some(BookRequest::No));
    }

    #[test]
    fn keys_and_words() {
        let d = sample();
        assert_eq!(key(&d, Key::Up), Some(BookRequest::Pick(1)));
        assert_eq!(key(&d, Key::Down), Some(BookRequest::Pick(1)));
        assert_eq!(key(&d, Key::CastSpell), Some(BookRequest::Close));
        assert_eq!(clean_name(" Fire\u{7}ball "), "Fire ball");
        assert_eq!(
            effect_parts(EffectNumbers { duration: Some((1, 2, 3)), chance: Some((4, 5, 6)), ..Default::default() }),
            vec!["Duration: 1 + 2 per 3 level(s)".to_string(), "Chance: 4 + 5 per 6 level(s)".to_string()]
        );
    }
}
