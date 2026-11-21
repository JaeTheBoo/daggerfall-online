//! The custom-class builder's panes, ported from `src/ui/enhanced/enhancedChargen.js` (`customClassStage` and the
//! popups it stands over: `customPickerPane`, `customBoxPane`, `customAdvPane`, `customRepPane`, `daggerGauge`,
//! `classIoCard`). The law is ChargenFlow's `flow.custom`: the app reads it into these panes, words every name
//! (skills, special picks, help topics, groups) and gives the dagger's place and multiplier as the flow answers
//! them; nothing here computes a class.
//!
//! Departures: the builder is one scroll window (`scroll`, the app's, from the wheel: `ScrollPane`), two columns
//! from 900px of view as the CSS has it; the dagger is drawn as a brass mark on its track, not the SVG blade; the
//! name and the paste box are the app's text fields, shown here as wells with a caret; clipboard and file are the
//! app's (`IoCopy`, `IoSave`, `IoLoad`, `IoPaste`, `IoOpen`).

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::chargen::{acts_row, row, stepper, ChargenRequest, Row};
use crate::talk::common::{diamond, ink_of, scroll_window};
use crate::tones::{c, tokens};

/// `CUSTOM_SKILL_GROUPS`: a group's label and its slots.
pub const CUSTOM_SKILL_GROUPS: [(&str, usize, usize); 3] = [("Primary", 0, 3), ("Major", 3, 6), ("Minor", 6, 12)];

/// The difficulty dagger as the flow places it: the points, where they and the band's ends and zero stand on the
/// track (`daggerFraction`, 0..1), and the advancement multiplier the career would carry.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dagger {
    pub points: i32,
    pub at: f64,
    pub band: (f64, f64),
    pub zero: f64,
    pub in_range: bool,
    pub multiplier: f64,
}

/// The export or import card under the builder (the view's own `classIo`), with its last word.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassIo {
    pub export: bool,
    pub note: Option<String>,
    /// What is in the paste box.
    pub paste: String,
}

/// The builder (`customClassStage`'s main pane).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Builder {
    pub name: String,
    /// The twelve slots' skill names, None for an empty slot.
    pub skills: Vec<Option<String>>,
    /// The eight attributes: shown name and value.
    pub stats: Vec<(String, i32)>,
    pub stat_cursor: usize,
    pub stat_pool: i32,
    /// The selected attribute's name and `ATTRIBUTE_BLURB`.
    pub help: (String, String),
    pub hp: i32,
    pub advantages: usize,
    pub disadvantages: usize,
    /// The reputations' row note, as the app words it from the groups (`repNote`).
    pub rep_note: String,
    pub dagger: Dagger,
    pub io: Option<ClassIo>,
    pub scroll: f64,
}

/// `customPickerPane`'s heading: a special list asks of its primary, the help asks what to know, else a skill.
pub fn picker_title(pick_list: bool, pick_primary: Option<&str>, help: bool) -> String {
    match (pick_list, pick_primary, help) {
        (true, Some(p), _) => format!("{p} of what?"),
        (true, None, _) => "Which one?".into(),
        (false, _, true) => "What do you want to know?".into(),
        _ => "Which skill?".into(),
    }
}

/// `repNote`: the groups set off zero, or every group neutral. `groups` are (shown name, value).
pub fn rep_note(groups: &[(String, i32)]) -> String {
    let set: Vec<String> =
        groups.iter().filter(|g| g.1 != 0).map(|(n, v)| format!("{n} {}{v}", if *v > 0 { "+" } else { "" })).collect();
    if set.is_empty() {
        "every group neutral".into()
    } else {
        set.join(", ")
    }
}

/// `REP_LABELS` in `REP_GROUPS` order: the group key and the painted art's word.
pub const REP_GROUPS: [(&str, &str); 5] = [
    ("merchants", "Merchants"),
    ("peasants", "Peasants"),
    ("scholars", "Scholars"),
    ("nobility", "Nobility"),
    ("underworld", "Underworld"),
];
/// `REP_MAX`.
pub const REP_MAX: i32 = 10;

const RH: f64 = 40.0;

/// A row that is no press (`.row-main` as a div): its name, the stepper beside it.
fn plain_row(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, name: &str) {
    s.boxed(r, Role::ListRow, Look::REST);
    let ty = r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0;
    s.text(r.x + 18.0, ty.floor(), name.to_string(), Face::Body, v.kit().body(), Align::Left);
}

fn head(v: &View, s: &mut Sheet<ChargenRequest>, x: f64, y: f64, w: f64, left: &str, right: &str) -> f64 {
    let ls = v.measure.line_h(Face::Small);
    s.text(x + 6.0, y + 4.0, left.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
    s.text(x + w - 6.0, y + 4.0, right.to_string(), Face::Small, v.kit().dim(), Align::Right);
    ls + 12.0
}

/// `daggerGauge`; answers its height.
fn dagger(v: &View, s: &mut Sheet<ChargenRequest>, x: f64, y: f64, w: f64, d: &Dagger) -> f64 {
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let k = v.kit();
    let red = ink_of(v, tokens::BLOOD);
    let (x, w) = (x + 18.0, w - 36.0);
    let mut cy = y + 10.0;
    s.text(x, cy, "DIFFICULTY", Face::Small, ink_of(v, tokens::BRASS), Align::Left);
    let val = format!("{}{}", if d.points > 0 { "+" } else { "" }, d.points);
    s.text(x + w, cy - 4.0, val, Face::Body, if d.in_range { ink_of(v, tokens::BRASS) } else { red }, Align::Right);
    cy += lb + 6.0;
    let track = Rect::new(x + 8.0, cy, w - 16.0, 30.0);
    let at = |f: f64| track.x + f.clamp(0.0, 1.0) * track.w;
    s.fill(Rect::new(track.x, track.bottom() - 2.0, track.w, 2.0), c("rgba(125,116,96,0.45)"));
    let (b0, b1) = (at(d.band.0), at(d.band.1));
    s.fill(Rect::new(b0, track.bottom() - 10.0, b1 - b0, 8.0), c("rgba(192,138,62,0.18)"));
    s.fill(Rect::new(at(d.zero) - 1.0, track.bottom() - 14.0, 2.0, 12.0), c("rgba(125,116,96,0.85)"));
    let mx = at(d.at);
    let blade = if d.in_range { c("#d8cfae") } else { c(tokens::BLOOD) };
    s.fill(Rect::new(mx - 1.5, track.y, 3.0, 18.0), blade);
    s.fill(Rect::new(mx - 6.0, track.y + 18.0, 12.0, 3.0), c(tokens::BRASS));
    diamond(s, mx, track.y + 25.0, 5.0, c(tokens::BRASS));
    cy = track.bottom() + 4.0;
    s.text(x + 6.0, cy, "WEAKER", Face::Small, ink_of(v, "#9c937d"), Align::Left);
    s.text(x + w - 6.0, cy, "STRONGER", Face::Small, ink_of(v, "#9c937d"), Align::Right);
    cy += ls + 6.0;
    let note = if d.in_range {
        format!("Skills advance at \u{00d7}{:.2} the effort.", d.multiplier)
    } else {
        "The dagger is in the red: bring it back inside the band to create this class.".into()
    };
    let ink = if d.in_range { k.dim() } else { red };
    cy += s.para(v, Rect::new(x, cy, w, 0.0), &note, Face::Small, ink);
    cy + 6.0 - y
}

/// The skills column; answers its height.
fn skills_col(v: &View, s: &mut Sheet<ChargenRequest>, x: f64, y: f64, w: f64, b: &Builder) -> f64 {
    let mut cy = y;
    for (label, from, to) in CUSTOM_SKILL_GROUPS {
        cy += head(v, s, x, cy, w, label, "");
        for slot in from..to {
            let name = b.skills.get(slot).cloned().flatten().unwrap_or_else(|| "Choose a skill".into());
            row(
                v,
                s,
                Rect::new(x, cy, w, RH),
                &Row { name, ..Row::default() },
                false,
                ChargenRequest::CustomSkill(slot),
            );
            cy += RH;
        }
        cy += 10.0;
    }
    cy - y
}

/// The attributes, then the class itself; answers the height.
fn side_col(v: &View, s: &mut Sheet<ChargenRequest>, x: f64, y: f64, w: f64, b: &Builder) -> f64 {
    let lb = v.measure.line_h(Face::Body);
    let pool = if b.stat_pool == 0 { "balanced".to_string() } else { format!("{} in hand", b.stat_pool) };
    let mut cy = y + head(v, s, x, y, w, "Attributes", &pool);
    for (i, (name, value)) in b.stats.iter().enumerate() {
        let r = Rect::new(x, cy, w, RH);
        let rw = Row { name: name.clone(), value: Some(*value), ..Row::default() };
        row(v, s, r, &rw, i == b.stat_cursor, ChargenRequest::CustomStat(i));
        stepper(v, s, r, *value, ChargenRequest::CustomStatStep(i, -1), ChargenRequest::CustomStatStep(i, 1));
        cy += RH;
    }
    cy += 8.0;
    s.text(x + 18.0, cy, b.help.0.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
    cy += v.measure.line_h(Face::Small) + 4.0;
    cy += s.para(v, Rect::new(x + 18.0, cy, w - 36.0, 0.0), &b.help.1, Face::Small, ink_of(v, "#c5bda2")) + 14.0;
    cy += head(v, s, x, cy, w, "The class itself", "");
    let r = Rect::new(x, cy, w, RH);
    plain_row(v, s, r, "Hit points per level");
    stepper(v, s, r, b.hp, ChargenRequest::CustomHp(-1), ChargenRequest::CustomHp(1));
    cy += RH;
    let taken = |n: usize| if n > 0 { format!("{n} taken") } else { "none taken".into() };
    let rows = [
        ("Special advantages", taken(b.advantages), ChargenRequest::CustomAdvantage),
        ("Special disadvantages", taken(b.disadvantages), ChargenRequest::CustomDisadvantage),
        ("Reputations", b.rep_note.clone(), ChargenRequest::CustomRep),
    ];
    for (name, sub, req) in rows {
        let h = lb + 24.0;
        row(v, s, Rect::new(x, cy, w, h), &Row { name: name.into(), sub, ..Row::default() }, false, req);
        cy += h;
    }
    cy += dagger(v, s, x, cy, w, &b.dagger);
    cy - y
}

/// `classIoCard`; answers its height.
fn io_card(v: &View, s: &mut Sheet<ChargenRequest>, x: f64, y: f64, w: f64, io: &ClassIo) -> f64 {
    let k = v.kit();
    let lb = v.measure.line_h(Face::Body);
    let probe = |s: &mut Sheet<ChargenRequest>, cy: f64| -> f64 {
        let mut cy = cy + 16.0;
        let (title, words) = if io.export {
            (
                "Export this class",
                "Everything you chose here: the name, skills, attributes, special advantages and disadvantages, and reputations.",
            )
        } else {
            (
                "Import a class",
                "A class exported from this screen. It replaces the class you are building, and Create still checks it.",
            )
        };
        s.text(x + 18.0, cy, title, Face::Body, k.body(), Align::Left);
        cy += lb + 6.0;
        cy += s.para(v, Rect::new(x + 18.0, cy, w - 36.0, 0.0), words, Face::Small, k.dim()) + 10.0;
        if !io.export {
            let well = Rect::new(x + 18.0, cy, w - 36.0, 64.0);
            s.boxed(well, Role::Input, Look { focus: true, ..Look::REST });
            let shown = if io.paste.is_empty() { "Paste a class here" } else { io.paste.as_str() };
            let ink = if io.paste.is_empty() { k.dim() } else { k.body() };
            s.para(v, well.inset(8.0), shown, Face::Small, ink);
            cy += 64.0 + 10.0;
        }
        let acts: Vec<(String, bool, ChargenRequest)> = if io.export {
            vec![
                ("Copy to clipboard".into(), true, ChargenRequest::IoCopy),
                ("Save as a file".into(), false, ChargenRequest::IoSave),
            ]
        } else {
            vec![
                ("Load".into(), true, ChargenRequest::IoLoad),
                ("Paste from clipboard".into(), false, ChargenRequest::IoPaste),
                ("Open a file".into(), false, ChargenRequest::IoOpen),
            ]
        };
        cy += acts_row(v, s, x + 18.0, cy, &acts) + 10.0;
        if let Some(n) = &io.note {
            cy += s.para(v, Rect::new(x + 18.0, cy, w - 36.0, 0.0), n, Face::Small, ink_of(v, "#f3cf86")) + 6.0;
        }
        cy + 10.0
    };
    let h = probe(&mut Sheet::new(), y) - y;
    s.boxed(Rect::new(x, y, w, h), Role::Panel, Look::REST);
    probe(s, y);
    h
}

/// The builder's content from `y`; answers its height.
fn builder_body(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, y: f64, b: &Builder) -> f64 {
    let k = v.kit();
    let x = r.x + 20.0;
    let w = r.w - 40.0;
    let mut cy = y + 16.0;
    let well = Rect::new(x, cy, w, 44.0);
    s.boxed(well, Role::Input, Look { focus: true, ..Look::REST });
    let (shown, ink) = if b.name.is_empty() {
        ("What is this class called?".to_string(), k.dim())
    } else {
        (format!("{}_", b.name), k.body())
    };
    let ty = well.y + (44.0 - v.measure.line_h(Face::Body)) / 2.0 + 2.0;
    s.text(well.x + 12.0, ty.floor(), shown, Face::Body, ink, Align::Left);
    cy += 44.0 + 14.0;
    let two = v.w >= 900.0;
    if two {
        let cw = (w - 34.0) / 2.0;
        let a = skills_col(v, s, x, cy, cw, b);
        let bh = side_col(v, s, x + cw + 34.0, cy, cw, b);
        cy += a.max(bh);
    } else {
        cy += skills_col(v, s, x, cy, w, b);
        cy += side_col(v, s, x, cy, w, b);
    }
    cy += 12.0;
    let on = |which: bool| b.io.as_ref().is_some_and(|io| io.export == which);
    let acts = [
        ("Create this class", Role::Primary, false, ChargenRequest::CustomExit),
        ("What do these mean?", Role::Button, false, ChargenRequest::CustomHelp),
        ("Export", Role::Button, on(true), ChargenRequest::ClassIo(true)),
        ("Import", Role::Button, on(false), ChargenRequest::ClassIo(false)),
    ];
    let mut ax = x;
    for (label, role, lit, req) in acts {
        let bw = (v.measure.width(Face::Body, &label.to_uppercase()) + 32.0).max(96.0);
        if ax + bw > x + w {
            ax = x;
            cy += 48.0;
        }
        s.button(v, Rect::new(ax, cy, bw, 40.0), &label.to_uppercase(), role, Look::on(lit), req);
        ax += bw + 8.0;
    }
    cy += 52.0;
    if let Some(io) = &b.io {
        cy += io_card(v, s, x, cy, w, io) + 12.0;
    }
    cy - y
}

/// The builder in the pane `r`, one scroll window.
pub fn draw_builder(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, b: &Builder) {
    let h = builder_body(v, &mut Sheet::new(), r, 0.0, b);
    let off = scroll_window(s, r, h, b.scroll, ChargenRequest::ScrollPane);
    builder_body(v, s, r, r.y - off, b);
    s.unclip();
}

/// A list pane with a heading over it (the picker, the special picks), one scroll window. Answers nothing: rows
/// are (name, note under it) and press `req(i)`.
#[allow(clippy::too_many_arguments)]
fn list_pane(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    r: Rect,
    title: &str,
    rows: &[Row],
    cursor: Option<usize>,
    scroll: f64,
    req: impl Fn(usize) -> ChargenRequest,
    extra: impl Fn(&mut Sheet<ChargenRequest>, f64) -> f64,
) {
    let k = v.kit();
    let lt = v.measure.line_h(Face::Title);
    let x = r.x + 30.0;
    let w = (r.w - 60.0).min(640.0);
    let rh = |rw: &Row| {
        if rw.sub.is_empty() {
            RH
        } else {
            v.measure.line_h(Face::Body) + v.measure.line_h(Face::Small) + 22.0
        }
    };
    let content = |s: &mut Sheet<ChargenRequest>, y: f64| -> f64 {
        let mut cy = y + 24.0;
        s.text(x, cy, title.to_string(), Face::Title, k.body(), Align::Left);
        cy += lt + 18.0;
        cy += extra(s, cy);
        for (i, rw) in rows.iter().enumerate() {
            let h = rh(rw);
            row(v, s, Rect::new(x, cy, w, h), rw, cursor == Some(i), req(i));
            cy += h;
        }
        cy + 16.0 - y
    };
    let h = content(&mut Sheet::new(), 0.0);
    let off = scroll_window(s, r, h, scroll, ChargenRequest::ScrollPane);
    content(s, r.y - off);
    s.unclip();
}

/// `customPickerPane`.
pub fn draw_picker(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    r: Rect,
    title: &str,
    rows: &[String],
    cursor: usize,
    scroll: f64,
) {
    let rows: Vec<Row> = rows.iter().map(|n| Row { name: n.clone(), ..Row::default() }).collect();
    list_pane(v, s, r, title, &rows, Some(cursor), scroll, ChargenRequest::PickRow, |_, _| 0.0);
}

/// `customAdvPane`: the picks (primary, secondary), a press on one removes it; Add one and Done under them.
#[allow(clippy::too_many_arguments)]
pub fn draw_adv(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    r: Rect,
    advantage: bool,
    picks: &[(String, Option<String>)],
    d: &Dagger,
    scroll: f64,
) {
    let title = if advantage { "Special advantages" } else { "Special disadvantages" };
    let rows: Vec<Row> = picks
        .iter()
        .map(|(p, sec)| Row {
            name: p.clone(),
            sub: match sec {
                Some(sc) => format!("{sc} \u{00b7} Click to remove"),
                None => "Click to remove".into(),
            },
            ..Row::default()
        })
        .collect();
    let x = r.x + 30.0;
    let w = (r.w - 60.0).min(640.0);
    let empty = rows.is_empty();
    let extra = |s: &mut Sheet<ChargenRequest>, y: f64| {
        let h = dagger(v, s, x, y, w, d) + 8.0;
        if empty {
            s.text(x, y + h, "None taken.", Face::Body, v.kit().dim(), Align::Left);
            return h + v.measure.line_h(Face::Body) + 8.0;
        }
        h
    };
    // the acts sit under the list, at the pane's foot
    let (foot, list) = r.cut_bottom(64.0);
    list_pane(v, s, list, title, &rows, None, scroll, ChargenRequest::AdvRemove, extra);
    let ay = foot.y + 8.0;
    acts_row(
        v,
        s,
        x,
        ay,
        &[("Add one".into(), true, ChargenRequest::AdvAdd), ("Done".into(), false, ChargenRequest::AdvExit)],
    );
}

/// `customRepPane`: the five groups with steppers, the points to distribute, Done.
pub fn draw_rep(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, points: i32, groups: &[(String, i32)]) {
    let k = v.kit();
    let x = r.x + 30.0;
    let w = (r.w - 60.0).min(640.0);
    let mut cy = r.y + 24.0;
    let pts = if points == 0 { "balanced".to_string() } else { format!("{points} to distribute") };
    cy += head(v, s, x, cy, w, "Reputations", &pts);
    let note = format!(
        "How each group regards a new member of this class, from -{REP_MAX} to +{REP_MAX}. Every point you add to one group must come from another."
    );
    cy += s.para(v, Rect::new(x + 6.0, cy, w - 12.0, 0.0), &note, Face::Small, k.dim()) + 10.0;
    for (i, (name, value)) in groups.iter().enumerate() {
        let rr = Rect::new(x, cy, w, RH);
        plain_row(v, s, rr, name);
        let key = REP_GROUPS.get(i).map_or("", |g| g.0);
        stepper(v, s, rr, *value, ChargenRequest::RepStep(key, -1), ChargenRequest::RepStep(key, 1));
        cy += RH;
    }
    acts_row(v, s, x, cy + 14.0, &[("Done".into(), true, ChargenRequest::RepExit)]);
}

/// `customBoxPane`: a refusal or a help topic, and Go on.
pub fn draw_box(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, lines: &[String]) {
    let k = v.kit();
    let lb = v.measure.line_h(Face::Body);
    let w = 560f64.min(r.w - 60.0);
    let shown: Vec<&String> = lines.iter().filter(|l| !l.trim().is_empty()).collect();
    let text_h: f64 =
        dfo_js::sum(shown.iter().map(|l| v.measure.wrap(Face::Body, l, w - 40.0).len() as f64 * lb + 8.0));
    let h = 20.0 + text_h + 12.0 + 40.0 + 20.0;
    let card = Rect::new((r.x + (r.w - w) / 2.0).floor(), (r.y + ((r.h - h) / 2.0).max(20.0)).floor(), w, h);
    s.boxed(card, Role::Panel, Look::REST);
    let mut ty = card.y + 20.0;
    for l in shown {
        ty += s.para(v, Rect::new(card.x + 20.0, ty, w - 40.0, 0.0), l, Face::Body, k.dim()) + 8.0;
    }
    acts_row(v, s, card.x + 20.0, ty + 12.0, &[("Go on".into(), true, ChargenRequest::CustomBox)]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::chargen::{sheet, ChargenData, ChargenPane};
    use crate::talk::common::{inside, test_view::views};

    fn builder() -> Builder {
        Builder {
            name: "Spellblade".into(),
            skills: (0..12).map(|i| (i % 3 != 2).then(|| format!("Skill {i}"))).collect(),
            stats: ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"]
                .iter()
                .map(|n| (n.to_string(), 50))
                .collect(),
            help: ("Strength".into(), "Raises the damage of every hit you land.".into()),
            hp: 12,
            rep_note: "every group neutral".into(),
            dagger: Dagger { points: 8, at: 0.4, band: (0.2, 0.9), zero: 0.3, in_range: true, multiplier: 1.3 },
            io: Some(ClassIo { export: false, note: None, paste: String::new() }),
            ..Default::default()
        }
    }

    #[test]
    fn panes_fit_and_press() {
        let data = |pane| ChargenData { state: "customClass".into(), biography_off: false, race_confirm: false, pane };
        let panes = [
            data(ChargenPane::CustomBuilder(builder())),
            data(ChargenPane::CustomPicker {
                title: "Which skill?".into(),
                rows: (0..30).map(|i| format!("Skill {i}")).collect(),
                cursor: 2,
                scroll: 0.0,
            }),
            data(ChargenPane::CustomBox { lines: vec!["Your class needs a name.".into()] }),
            data(ChargenPane::CustomAdv {
                advantage: true,
                picks: vec![("Expertise".into(), Some("Long Blade".into()))],
                dagger: builder().dagger,
                scroll: 0.0,
            }),
            data(ChargenPane::CustomRep {
                points: 2,
                groups: REP_GROUPS.iter().map(|g| (g.1.to_string(), 0)).collect(),
            }),
        ];
        for v in views() {
            for d in &panes {
                let s = sheet(&v, d);
                assert!(inside(&v, &s), "{:?} {}x{}", std::mem::discriminant(&d.pane), v.w, v.h);
            }
            let hits: Vec<ChargenRequest> = sheet(&v, &panes[0]).hits().into_iter().map(|h| h.1).collect();
            assert!(hits.contains(&ChargenRequest::CustomSkill(0)));
            // one column below 900px: the attributes are under the skills, below the fold
            assert_eq!(hits.contains(&ChargenRequest::CustomStatStep(0, 1)), v.w >= 900.0);
            assert!(
                hits.iter().any(|r| matches!(r, ChargenRequest::ScrollPane(m) if *m > 0.0)),
                "the builder overflows and scrolls"
            );
            let hits: Vec<ChargenRequest> = sheet(&v, &panes[4]).hits().into_iter().map(|h| h.1).collect();
            assert!(hits.contains(&ChargenRequest::RepStep("peasants", 1)) && hits.contains(&ChargenRequest::RepExit));
            let s = sheet(&v, &panes[3]);
            assert!(
                s.hits().iter().any(|h| h.1 == ChargenRequest::AdvRemove(0))
                    && s.hits().iter().any(|h| h.1 == ChargenRequest::AdvAdd)
            );
        }
    }

    #[test]
    fn words() {
        assert_eq!(picker_title(true, Some("Expertise"), false), "Expertise of what?");
        assert_eq!(picker_title(true, None, false), "Which one?");
        assert_eq!(picker_title(false, None, true), "What do you want to know?");
        assert_eq!(picker_title(false, None, false), "Which skill?");
        assert_eq!(rep_note(&[("Merchants".into(), 0)]), "every group neutral");
        assert_eq!(rep_note(&[("Merchants".into(), 2), ("Scholars".into(), -2)]), "Merchants +2, Scholars -2");
    }
}
