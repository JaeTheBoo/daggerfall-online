//! The character wizard, ported from `src/ui/enhanced/enhancedChargen.js` (layout from ENHANCED_CSS's `.shell`,
//! `.wizard`, `.stagebody`, `.choose`, `.question`, `.row` and `.actionbar` rules): the stage rail down the side (a
//! progress strip on a phone), the stage's pane, and the action bar (Back, a quieter press, the stage's primary).
//!
//! The law is `src/ui/chargen.js`'s ChargenFlow: the app reads it into a `ChargenPane` per stage and hands every press
//! back as a request named after the flow's own arm (`applyHit`'s keys, `input`, `useClass`, `reroll`...).
//!
//! Departures: the province map is the app's picture (`MapPane::map`) with the named plates over it (untangled as
//! the JS lays them); a province is picked by its plate, not its outline. The sky is the kit's backdrop, not
//! `src/ui/pixelGround.js`. Lists start at their `first` row instead of scrolling. The custom-class builder's panes are
//! `chargen_custom`'s.

use dfo_ui::TexId;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::chargen_custom;
use crate::talk::common::{diamond, ink_of};
use crate::tones::{c, tokens};

/// One stage of the walk: its id, the words a player reads, and the flow states it folds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    pub id: &'static str,
    pub label: &'static str,
    pub states: &'static [&'static str],
}

/// `STAGE_RAIL`.
pub const STAGE_RAIL: [Stage; 10] = [
    Stage { id: "race", label: "Homeland", states: &["race"] },
    Stage { id: "gender", label: "Sex", states: &["gender"] },
    Stage { id: "class", label: "Class", states: &["classMethod", "classQuestions", "class", "customClass"] },
    Stage { id: "biography", label: "History", states: &["bioMethod", "biography"] },
    Stage { id: "name", label: "Name", states: &["name"] },
    Stage { id: "face", label: "Face", states: &["face"] },
    Stage { id: "stats", label: "Attributes", states: &["stats"] },
    Stage { id: "skills", label: "Skills", states: &["skills"] },
    Stage { id: "reflexes", label: "Reflexes", states: &["reflexes"] },
    Stage { id: "summary", label: "Review", states: &["summary"] },
];

/// `railOf`: online there is no biography, so no History.
pub fn rail_of(biography_off: bool) -> Vec<Stage> {
    STAGE_RAIL.iter().copied().filter(|s| !(biography_off && s.id == "biography")).collect()
}

/// `stageOf`: the rail index a flow state stands in, or -1.
pub fn stage_of(rail: &[Stage], state: &str) -> i32 {
    rail.iter().position(|s| s.states.contains(&state)).map_or(-1, |i| i as i32)
}

/// `CLASS_WAYS`: the three ways the classic classes are grouped.
pub const CLASS_WAYS: [(&str, [&str; 6]); 3] = [
    ("Magic", ["Mage", "Spellsword", "Battlemage", "Sorcerer", "Healer", "Nightblade"]),
    ("Stealth", ["Bard", "Burglar", "Rogue", "Acrobat", "Thief", "Assassin"]),
    ("Combat", ["Monk", "Archer", "Ranger", "Barbarian", "Warrior", "Knight"]),
];

/// `classWayOf`.
pub fn class_way_of(name: &str) -> Option<&'static str> {
    CLASS_WAYS.iter().find(|(_, names)| names.contains(&name)).map(|(w, _)| *w)
}

/// `leadingAttributes`: the indices of a career's `n` highest attributes, ties in DFCareer order.
pub fn leading_attributes(career: &[i32; 8], n: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..8).collect();
    idx.sort_by(|&a, &b| career[b].cmp(&career[a]).then(a.cmp(&b)));
    idx.truncate(n);
    idx
}

/// `CLASS_FILE_EXT`.
pub const CLASS_FILE_EXT: &str = ".dfclass.json";

/// `classFileName`: a class's name as a file name.
pub fn class_file_name(name: &str) -> String {
    let n = if name.is_empty() { "custom class" } else { name };
    let kept: String =
        n.trim().chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | ' ' | '-')).collect();
    let mut out = String::new();
    let mut space = false;
    for ch in kept.chars() {
        if ch.is_whitespace() {
            space = true;
        } else {
            if space {
                out.push('-');
            }
            space = false;
            out.push(ch.to_ascii_lowercase());
        }
    }
    if space {
        out.push('-');
    }
    if out.is_empty() {
        out = "custom-class".into();
    }
    out + CLASS_FILE_EXT
}

/// "Play as a Mage", "Play as an Archer".
pub fn play_as(name: &str) -> String {
    let an = name.chars().next().is_some_and(|ch| "aeiouAEIOU".contains(ch));
    format!("Play as {} {name}", if an { "an" } else { "a" })
}

/// One label to keep apart (`untangleLabels`'s items): its centre, size, and whether it is an inert province.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub inert: bool,
}

/// `untangleLabels`: centres moved apart vertically (an inert plate gives way to a live one) and kept inside the
/// box.
pub fn untangle_labels(items: &[Plate], width: f64, height: f64, gap: f64) -> Vec<(f64, f64)> {
    let mut at: Vec<(f64, f64)> = items.iter().map(|q| (q.x, q.y)).collect();
    let clamp_y = |at: &mut Vec<(f64, f64)>, i: usize| {
        let h = items[i].h / 2.0;
        at[i].1 = at[i].1.min(height - h).max(h);
    };
    let clamp_x = |at: &mut Vec<(f64, f64)>, i: usize| {
        let w = items[i].w / 2.0;
        at[i].0 = at[i].0.min(width - w).max(w);
    };
    for i in 0..items.len() {
        clamp_x(&mut at, i);
        clamp_y(&mut at, i);
    }
    for _ in 0..60 {
        let mut moved = false;
        for i in 0..items.len() {
            for j in i + 1..items.len() {
                let dx = (items[i].w + items[j].w) / 2.0 + gap - (at[i].0 - at[j].0).abs();
                let dy = (items[i].h + items[j].h) / 2.0 + gap - (at[i].1 - at[j].1).abs();
                if dx <= 0.0 || dy <= 0.0 {
                    continue;
                }
                moved = true;
                // j > i always here, so a tie moves j down
                let down = if at[j].1 >= at[i].1 { 1.0 } else { -1.0 };
                let (si, sj) = if items[i].inert == items[j].inert {
                    (0.5, 0.5)
                } else if items[i].inert {
                    (1.0, 0.0)
                } else {
                    (0.0, 1.0)
                };
                at[i].1 -= down * dy * si;
                at[j].1 += down * dy * sj;
                clamp_y(&mut at, i);
                clamp_y(&mut at, j);
            }
        }
        if !moved {
            break;
        }
    }
    at
}

/// `REFLEX_ROWS`: key, label, note.
pub const REFLEX_ROWS: [(&str, &str, &str); 5] = [
    ("VeryHigh", "Very High", "Enemies strike fastest."),
    ("High", "High", "Enemies strike faster."),
    ("Average", "Average", "The pace the game is balanced for."),
    ("Low", "Low", "Enemies strike slower."),
    ("VeryLow", "Very Low", "Enemies strike slowest."),
];

/// The flow's arms a press reaches.
#[derive(Debug, Clone, PartialEq)]
pub enum ChargenRequest {
    /// `flow.input(action)`: "confirm", "back", "backspace", "char:x".
    Input(String),
    /// Off the first stage: the wizard cancelled (`onExit('cancel')`).
    Cancel,
    SetRace(String),
    ConfirmRace,
    CancelRace,
    SetGender(&'static str),
    ClassMethod(&'static str),
    AnswerClass(usize),
    ConfirmQClass,
    CancelQClass,
    /// `clickClassRow(i)`.
    ClassRow(usize),
    UseClass,
    ConfirmClass,
    CancelClass,
    BioMethod(&'static str),
    AnswerBio(usize),
    RandomName,
    FacePick(usize),
    SetStatCursor(usize),
    StatStep(usize, i32),
    Reroll,
    SetSkillCursor(usize),
    SkillStep(usize, i32),
    /// The reflex value (`PLAYER_REFLEXES[key]`), by its row key.
    SetReflexes(&'static str),
    FaceStep(i32),
    Restart,
    ConfirmSummary,
    /// The builder's presses, by the flow's `applyHit` keys: `customSkill` (a slot), `customStatCursor`,
    /// `customStatCursor` then `customStatStep`, `customHp`, `customAdvantage`, `customDisadvantage`, `customRep`,
    /// `customExit` (Create), `customHelp`.
    CustomSkill(usize),
    CustomStat(usize),
    CustomStatStep(usize, i32),
    /// A step of the hit points.
    CustomHp(i32),
    CustomAdvantage,
    CustomDisadvantage,
    CustomRep,
    CustomExit,
    CustomHelp,
    /// The view's own export (true) or import (false) card toggled.
    ClassIo(bool),
    IoCopy,
    IoSave,
    IoLoad,
    IoPaste,
    IoOpen,
    /// `flow.usePickRow(i)`: the skill, special or help picker.
    PickRow(usize),
    /// `customBox`: Go on.
    CustomBox,
    AdvRemove(usize),
    AdvAdd,
    AdvExit,
    /// `repStep`: a group key and a direction.
    RepStep(&'static str, i32),
    RepExit,
    /// The wheel over a scrolling pane, which scrolls up to this many pixels.
    ScrollPane(f64),
}

/// A big choice (`.bigbtn`): its words and the press.
#[derive(Debug, Clone, PartialEq)]
pub struct Big {
    pub label: String,
    pub note: String,
    pub on: bool,
    pub req: ChargenRequest,
}

/// A province plate on the map: its centre in 0..1 of the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct MapLabel {
    pub key: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub inert: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MapPane {
    /// TAMRIEL2's picture, or None: the homelands by name.
    pub map: Option<TexId>,
    pub labels: Vec<MapLabel>,
    /// The races by name (the fallback grid): key, name.
    pub races: Vec<(String, String)>,
    pub selected: String,
    /// The plate under the pointer, for the readout.
    pub hover: Option<String>,
    /// The readout: title and words (`refreshHover`).
    pub readout: (String, String),
    /// The confirm card: its title, paragraphs, and the race's shown name.
    pub confirm: Option<(String, Vec<String>, String)>,
}

/// One list row: its name, its line under, a stepper's value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub name: String,
    pub sub: String,
    /// A heading above the row (`.classway`).
    pub head: Option<String>,
    pub value: Option<i32>,
}

/// The class list's card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClassCard {
    pub name: String,
    pub way: Option<String>,
    /// The career's eight attributes, for the profile bars.
    pub attrs: Option<[i32; 8]>,
    pub attr_names: Vec<String>,
    pub lines: Vec<(String, String)>,
    pub text: String,
    /// The confirm's paragraphs.
    pub confirm: Option<Vec<String>>,
    pub custom: bool,
}

/// What a stage's pane shows.
#[derive(Debug, Clone, PartialEq)]
pub enum ChargenPane {
    Map(MapPane),
    /// A title over big choices (sex, the class and history methods, reflexes).
    Choose {
        title: String,
        options: Vec<Big>,
        tall: bool,
    },
    /// A question and its answers (the class quiz, the history).
    Question {
        count: String,
        question: String,
        answers: Vec<String>,
        bio: bool,
    },
    /// A titled card with lines and presses (the quiz's verdict, word gets around, points left).
    Card {
        title: String,
        lines: Vec<String>,
        acts: Vec<(String, bool, ChargenRequest)>,
    },
    ClassList {
        rows: Vec<Row>,
        at: usize,
        first: usize,
        card: ClassCard,
    },
    Name {
        value: String,
    },
    Faces {
        pictures: Vec<Option<TexId>>,
        pick: usize,
        missing: bool,
    },
    Stats {
        pool: i32,
        total: String,
        rows: Vec<Row>,
        cursor: usize,
        help: (String, String),
        derived: Vec<(String, String)>,
    },
    /// The three skill groups: name, pool, rows.
    Skills {
        groups: Vec<(String, i32, Vec<Row>)>,
        cursor: usize,
    },
    Summary {
        name: String,
        sub: String,
        face: Option<TexId>,
        attrs: Vec<Row>,
        stat_pool: i32,
        total: i32,
        groups: Vec<(String, i32, Vec<Row>)>,
        reflex: String,
    },
    Pending {
        label: String,
    },
    CustomBuilder(crate::talk::chargen_custom::Builder),
    /// The builder's picker: its heading (`picker_title`), rows, cursor, scroll.
    CustomPicker {
        title: String,
        rows: Vec<String>,
        cursor: usize,
        scroll: f64,
    },
    /// A refusal or help topic over the builder.
    CustomBox {
        lines: Vec<String>,
    },
    /// The special advantages (true) or disadvantages: (primary, secondary) shown names.
    CustomAdv {
        advantage: bool,
        picks: Vec<(String, Option<String>)>,
        dagger: crate::talk::chargen_custom::Dagger,
        scroll: f64,
    },
    /// The reputation window: points to distribute and the five groups (shown name, value) in `REP_GROUPS` order.
    CustomRep {
        points: i32,
        groups: Vec<(String, i32)>,
    },
}

/// The sex stage.
pub fn gender_pane(gender: &str) -> ChargenPane {
    let opt = |key: &'static str, label: &str| Big {
        label: label.into(),
        note: String::new(),
        on: gender == key,
        req: ChargenRequest::SetGender(key),
    };
    ChargenPane::Choose {
        title: "Are you a man or a woman?".into(),
        options: vec![opt("male", "Man"), opt("female", "Woman")],
        tall: false,
    }
}

/// The class method stage.
pub fn class_method_pane() -> ChargenPane {
    ChargenPane::Choose {
        title: "How do you want to choose?".into(),
        options: vec![
            Big {
                label: "Choose from a list".into(),
                note: "The eighteen classic classes, or build your own.".into(),
                on: false,
                req: ChargenRequest::ClassMethod("list"),
            },
            Big {
                label: "Answer ten questions".into(),
                note: "The game picks a class from your answers.".into(),
                on: false,
                req: ChargenRequest::ClassMethod("questions"),
            },
        ],
        tall: true,
    }
}

/// The history method stage.
pub fn bio_method_pane() -> ChargenPane {
    ChargenPane::Choose {
        title: "Where have you been?".into(),
        options: vec![
            Big {
                label: "Answer twelve questions".into(),
                note: "Your answers move skills, gold, gear and how people take to you.".into(),
                on: false,
                req: ChargenRequest::BioMethod("questions"),
            },
            Big {
                label: "Let it be written for you".into(),
                note: "Answered at random, and every answer still counts.".into(),
                on: false,
                req: ChargenRequest::BioMethod("generate"),
            },
        ],
        tall: true,
    }
}

/// The reflexes stage, `current` the chosen row's key.
pub fn reflex_pane(current: &str) -> ChargenPane {
    ChargenPane::Choose {
        title: "How quick are you?".into(),
        options: REFLEX_ROWS
            .iter()
            .map(|&(k, l, n)| Big {
                label: l.into(),
                note: n.into(),
                on: k == current,
                req: ChargenRequest::SetReflexes(k),
            })
            .collect(),
        tall: true,
    }
}

/// `pendingStage`'s words.
pub fn pending_words(label: &str) -> (String, &'static str) {
    (format!("{label} has nothing to show"), "This step could not load what it needed. Go back and choose again.")
}

/// The wizard as the flow stands.
#[derive(Debug, Clone, PartialEq)]
pub struct ChargenData {
    /// The flow's state (`flow.state`).
    pub state: String,
    pub biography_off: bool,
    /// The race confirm is up (Back off the first stage then backs out of it, not the wizard).
    pub race_confirm: bool,
    pub pane: ChargenPane,
}

/// The bar's primary press (words, disabled, request) and its quieter one.
type BarPresses = (Option<(String, bool, ChargenRequest)>, Option<(String, ChargenRequest)>);

/// The action bar's primary and quieter presses, per pane (`stagePrimary`, `stageSecondary`).
fn bar_presses(d: &ChargenData) -> BarPresses {
    match &d.pane {
        ChargenPane::Card { title, .. } if title == "Word gets around" => {
            (Some(("Go on".into(), false, ChargenRequest::Input("confirm".into()))), None)
        }
        ChargenPane::Name { value } => {
            (Some(("Continue".into(), value.is_empty(), ChargenRequest::Input("confirm".into()))), None)
        }
        ChargenPane::Choose { title, .. } if title == "How quick are you?" => {
            (Some(("Continue".into(), false, ChargenRequest::Input("confirm".into()))), None)
        }
        ChargenPane::Summary { stat_pool, groups, .. } => {
            let left = stat_pool + groups.iter().map(|g| g.1).sum::<i32>();
            let label = if left > 0 { format!("{left} left to spend") } else { "Begin your life".into() };
            (Some((label, false, ChargenRequest::ConfirmSummary)), Some(("Start over".into(), ChargenRequest::Restart)))
        }
        _ => (None, None),
    }
}

/// A `.step` pair after a value (`stepper`).
pub(crate) fn stepper(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    r: Rect,
    value: i32,
    less: ChargenRequest,
    more: ChargenRequest,
) {
    let minus = Rect::new(r.right() - 74.0, r.y + (r.h - 34.0) / 2.0, 34.0, 34.0);
    let plus = minus.shift(40.0, 0.0);
    s.text(
        minus.x - 10.0,
        (r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0).floor(),
        value.to_string(),
        Face::Body,
        ink_of(v, tokens::BRASS),
        Align::Right,
    );
    s.button(v, minus, "\u{2212}", Role::Button, Look::REST, less);
    s.button(v, plus, "+", Role::Button, Look::REST, more);
}

/// One list row (`.row`): the name, its line, and a brass mark when chosen.
pub(crate) fn row(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, row: &Row, on: bool, req: ChargenRequest) {
    s.boxed(r, Role::ListRow, Look { on, ..v.look_at(r) });
    let lb = v.measure.line_h(Face::Body);
    let has_sub = !row.sub.is_empty();
    let ty = if has_sub {
        r.y + (r.h - lb - v.measure.line_h(Face::Small) - 3.0) / 2.0
    } else {
        r.y + (r.h - lb) / 2.0 + 2.0
    };
    s.text(r.x + 18.0, ty.floor(), row.name.clone(), Face::Body, v.kit().body(), Align::Left);
    if has_sub {
        s.text(r.x + 18.0, (ty + lb + 3.0).floor(), row.sub.clone(), Face::Small, v.kit().dim(), Align::Left);
    }
    let main = if row.value.is_some() { Rect::new(r.x, r.y, r.w - 90.0, r.h) } else { r };
    s.hit(main, req);
}

/// Centred words wrapped to `w`; answers the height.
#[allow(clippy::too_many_arguments)]
fn centred(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    cx: f64,
    y: f64,
    w: f64,
    text: &str,
    face: Face,
    ink: crate::kit::Ink,
) -> f64 {
    let lh = v.measure.line_h(face);
    let lines = v.measure.wrap(face, text, w);
    for (i, l) in lines.iter().enumerate() {
        s.text(cx, y + i as f64 * lh, l.clone(), face, ink, Align::Centre);
    }
    lines.len() as f64 * lh
}

pub fn sheet(v: &View, d: &ChargenData) -> Sheet<ChargenRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    s.backdrop(v.screen());
    let rail = rail_of(d.biography_off);
    let here = stage_of(&rail, &d.state);
    let at = here.max(0) as usize;
    let phone = v.w <= 720.0;
    let (lb, ls, lt) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small), v.measure.line_h(Face::Title));

    // ── the side: brand, rail, foot (a strip on a phone)
    let pane = if phone {
        let top_h = 14.0 + lt + 6.0 + 10.0 + 6.0 + ls + 12.0;
        let top = Rect::new(0.0, 0.0, v.w, top_h);
        s.fill(top, c(tokens::INK));
        s.text(16.0, 14.0, "New Character", Face::Title, k.body(), Align::Left);
        let segs = Rect::new(16.0, 14.0 + lt + 6.0, v.w - 32.0, 6.0);
        for (i, seg) in segs.columns(rail.len(), 3.0).iter().enumerate() {
            s.fill(*seg, c(if i <= at { tokens::BRASS } else { tokens::IRON }));
        }
        let step = format!("{} of {} · {}", at + 1, rail.len(), rail.get(at).map_or("", |r| r.label));
        s.text(16.0, segs.bottom() + 6.0, step, Face::Small, k.dim(), Align::Left);
        Rect::new(0.0, top_h + 1.0, v.w, v.h - top_h - 1.0)
    } else {
        let side = Rect::new(0.0, 0.0, 264.0, v.h);
        s.fill(side, c(tokens::INK));
        // the FNT title cut is wider than the JS's serif: it falls back to the body face where it would cross the rail
        let brand =
            if v.measure.width(Face::Title, "New Character") > side.w - 44.0 { Face::Body } else { Face::Title };
        s.text(22.0, 30.0, "New Character", brand, k.body(), Align::Left);
        s.text(22.0, 30.0 + lt + 9.0, "DFO ONLINE", Face::Small, ink_of(v, tokens::BRASS), Align::Left);
        let mut y = 30.0 + lt + 9.0 + ls + 24.0 + 6.0;
        let rh = 48f64.min(((v.h - y - 50.0) / rail.len() as f64).floor());
        for (i, st) in rail.iter().enumerate() {
            let r = Rect::new(0.0, y, side.w, rh);
            let (ink, edge) = match i.cmp(&at) {
                std::cmp::Ordering::Equal => (ink_of(v, tokens::BRASS), Some(tokens::BRASS)),
                std::cmp::Ordering::Less => (ink_of(v, tokens::DIM), Some("#3a3226")),
                std::cmp::Ordering::Greater => (ink_of(v, "#4a4740"), None),
            };
            if i == at {
                s.fill(r, c(tokens::CARD_GROUND));
            }
            if let Some(e) = edge {
                s.fill(Rect::new(0.0, r.y, 2.0, r.h), c(e));
            }
            s.text(22.0, (r.y + (rh - lb) / 2.0 + 2.0).floor(), st.label, Face::Body, ink, Align::Left);
            y += rh;
        }
        let foot = format!("step {} of {}", at + 1, rail.len());
        s.text(22.0, v.h - 20.0 - ls, foot, Face::Small, k.dim(), Align::Left);
        Rect::new(265.0, 0.0, v.w - 265.0, v.h)
    };
    s.fill(pane, c(tokens::SLATE));

    // ── the action bar
    let bar_h = 64.0;
    let (bar, body) = pane.cut_bottom(bar_h);
    s.fill(bar, c(tokens::INK));
    s.fill(Rect::new(bar.x, bar.y, bar.w, 1.0), c(tokens::IRON));
    let mut x = bar.x + 20.0;
    let bw = |t: &str| (v.measure.width(Face::Body, &t.to_uppercase()) + 32.0).max(96.0);
    let back = if here <= 0 { "Cancel" } else { "Back" };
    let back_req =
        if here <= 0 && !d.race_confirm { ChargenRequest::Cancel } else { ChargenRequest::Input("back".into()) };
    let r = Rect::new(x, bar.y + 12.0, bw(back), 40.0);
    s.button(v, r, &back.to_uppercase(), Role::Button, Look::REST, back_req);
    x = r.right() + 8.0;
    let (primary, secondary) = bar_presses(d);
    if let Some((label, req)) = secondary {
        let r = Rect::new(x, bar.y + 12.0, bw(&label), 40.0);
        s.button(v, r, &label.to_uppercase(), Role::Button, Look::REST, req);
        x = r.right() + 8.0;
    }
    if let Some((label, disabled, req)) = primary {
        let r = Rect::new(x, bar.y + 12.0, bw(&label), 40.0);
        s.button(v, r, &label.to_uppercase(), Role::Primary, Look::disabled(disabled), req);
    }

    draw_pane(v, &mut s, body, &d.pane);
    s
}

/// `.stagebody`'s two columns: the list and the detail (`minmax(280px, 340px)`), one column on a phone.
fn split(r: Rect) -> (Rect, Rect) {
    if r.w < 620.0 {
        let (top, bottom) = r.cut_top((r.h * 0.55).floor());
        return (top, Rect::new(bottom.x, bottom.y + 1.0, bottom.w, bottom.h - 1.0));
    }
    let dw = (r.w * 0.34).clamp(280.0, 340.0);
    let (detail, list) = r.cut_right(dw);
    (list, Rect::new(detail.x + 1.0, detail.y, detail.w - 1.0, detail.h))
}

pub(crate) fn acts_row(
    v: &View,
    s: &mut Sheet<ChargenRequest>,
    x: f64,
    y: f64,
    acts: &[(String, bool, ChargenRequest)],
) -> f64 {
    let mut x = x;
    for (label, primary, req) in acts {
        let w = (v.measure.width(Face::Body, &label.to_uppercase()) + 32.0).max(96.0);
        let role = if *primary { Role::Primary } else { Role::Button };
        s.button(v, Rect::new(x, y, w, 40.0), &label.to_uppercase(), role, Look::REST, req.clone());
        x += w + 8.0;
    }
    40.0
}

fn draw_pane(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, pane: &ChargenPane) {
    let k = v.kit();
    let (lb, ls, lt) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small), v.measure.line_h(Face::Title));
    match pane {
        ChargenPane::Choose { title, options, tall } => {
            let bh = if *tall { 88f64.max(26.0 + lb + 7.0 + ls * 2.0 + 10.0) } else { 88.0 };
            let (cols, bw) = if *tall { (1, 420f64.min(r.w - 60.0)) } else { (2, 260f64.min((r.w - 72.0) / 2.0)) };
            let rows = options.len().div_ceil(cols);
            let gap = if *tall && options.len() > 3 { 8.0 } else { 12.0 };
            let bh = if *tall && options.len() > 3 {
                ((r.h - 80.0 - lt - 28.0) / rows as f64 - gap).min(bh).max(52.0)
            } else {
                bh
            };
            let total_h = lt + 28.0 + rows as f64 * (bh + gap) - gap;
            let mut y = (r.y + ((r.h - total_h) / 2.0).max(20.0)).floor();
            let cx = r.x + r.w / 2.0;
            y += centred(v, s, cx, y, r.w - 60.0, title, Face::Title, k.body()) + 28.0;
            let gw = cols as f64 * bw + (cols - 1) as f64 * 12.0;
            for (i, o) in options.iter().enumerate() {
                let (row_i, col) = (i / cols, i % cols);
                let b = Rect::new(
                    (cx - gw / 2.0 + col as f64 * (bw + 12.0)).floor(),
                    y + row_i as f64 * (bh + gap),
                    bw,
                    bh,
                );
                s.boxed(b, Role::Tile, Look { on: o.on, ..v.look_at(b) });
                let lit = o.on || b.contains(v.pointer.x, v.pointer.y);
                let lk = if lit { ink_of(v, tokens::BRASS) } else { k.body() };
                if *tall {
                    s.text(b.x + 22.0, b.y + (bh - lb - ls - 7.0) / 2.0, o.label.clone(), Face::Body, lk, Align::Left);
                    s.text(
                        b.x + 22.0,
                        b.y + (bh - lb - ls - 7.0) / 2.0 + lb + 7.0,
                        o.note.clone(),
                        Face::Small,
                        k.dim(),
                        Align::Left,
                    );
                } else {
                    s.label(v, b, &o.label, Face::Body, lk);
                }
                s.hit(b, o.req.clone());
            }
        }
        ChargenPane::Question { count, question, answers, bio } => {
            let w = 760f64.min(r.w - 60.0);
            let x = (r.x + (r.w - w) / 2.0).floor();
            let mut y = r.y + 34.0;
            s.text(x, y, count.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
            y += ls + 12.0;
            y += s.para(v, Rect::new(x, y, w, 0.0), question, Face::Body, k.body()) + 24.0;
            for (i, a) in answers.iter().enumerate() {
                let lines = v.measure.wrap(Face::Body, a, w - 36.0);
                let h = (lines.len() as f64 * lb + 30.0).max(52.0);
                let b = Rect::new(x, y, w, h);
                if b.bottom() > r.bottom() {
                    break;
                }
                s.boxed(b, Role::Tile, v.look_at(b));
                let ink = if b.contains(v.pointer.x, v.pointer.y) { k.body() } else { k.dim() };
                s.para(
                    v,
                    Rect::new(x + 18.0, y + (h - lines.len() as f64 * lb) / 2.0 + 2.0, w - 36.0, 0.0),
                    a,
                    Face::Body,
                    ink,
                );
                let req = if *bio { ChargenRequest::AnswerBio(i) } else { ChargenRequest::AnswerClass(i) };
                s.hit(b, req);
                y += h + 8.0;
            }
        }
        ChargenPane::Card { title, lines, acts } => {
            let w = 560f64.min(r.w - 60.0);
            let cx = r.x + r.w / 2.0;
            let text_h: f64 =
                lines.iter().map(|l| v.measure.wrap(Face::Body, l, w - 40.0).len() as f64 * lb + 8.0).sum();
            let card_h = 20.0 + text_h + 12.0 + 40.0 + 20.0;
            let mut y = (r.y + ((r.h - lt - 28.0 - card_h) / 2.0).max(20.0)).floor();
            y += centred(v, s, cx, y, r.w - 60.0, title, Face::Title, k.body()) + 28.0;
            let card = Rect::new((cx - w / 2.0).floor(), y, w, card_h);
            s.boxed(card, Role::Panel, Look::REST);
            let mut ty = card.y + 20.0;
            for l in lines {
                ty += s.para(v, Rect::new(card.x + 20.0, ty, w - 40.0, 0.0), l, Face::Body, k.dim()) + 8.0;
            }
            acts_row(v, s, card.x + 20.0, ty + 12.0, acts);
        }
        ChargenPane::Name { value } => {
            let cx = r.x + r.w / 2.0;
            let mut y = (r.y + (r.h - lt - 28.0 - 52.0 - 28.0 - 40.0) / 2.0).floor();
            y += centred(v, s, cx, y, r.w - 60.0, "What are you called?", Face::Title, k.body()) + 28.0;
            let bw = 420f64.min(r.w * 0.8);
            let b = Rect::new((cx - bw / 2.0).floor(), y, bw, 52.0);
            s.boxed(b, Role::Input, Look { focus: true, ..Look::REST });
            s.label(v, b, &format!("{value}_"), Face::Title, k.body());
            y += 52.0 + 28.0;
            let w = (v.measure.width(Face::Body, "SUGGEST ONE") + 32.0).max(96.0);
            s.button(
                v,
                Rect::new((cx - w / 2.0).floor(), y, w, 40.0),
                "SUGGEST ONE",
                Role::Button,
                Look::REST,
                ChargenRequest::RandomName,
            );
        }
        ChargenPane::Faces { pictures, pick, missing } => {
            let cx = r.x + r.w / 2.0;
            let mut y = r.y + 40.0;
            y += centred(v, s, cx, y, r.w - 60.0, "Which face is yours?", Face::Title, k.body()) + 28.0;
            if *missing {
                let t = "The portraits for this race could not be loaded. Any of the ten will do.";
                y += centred(v, s, cx, y, r.w - 60.0, t, Face::Body, k.dim()) + 16.0;
            }
            let cell = 76.0;
            let cols = 5usize.min(((r.w - 40.0 + 10.0) / (cell + 10.0)).floor() as usize).max(1);
            let gw = cols as f64 * (cell + 10.0) - 10.0;
            for (i, p) in pictures.iter().enumerate() {
                let b = Rect::new(
                    (cx - gw / 2.0).floor() + (i % cols) as f64 * (cell + 10.0),
                    y + (i / cols) as f64 * (cell + 10.0),
                    cell,
                    cell,
                );
                s.boxed(b, Role::Tile, Look { on: i == *pick, ..v.look_at(b) });
                match p {
                    Some(tex) => s.image(b.inset(6.0), *tex),
                    None => s.label(v, b, &(i + 1).to_string(), Face::Body, ink_of(v, "#4a4740")),
                }
                s.hit(b, ChargenRequest::FacePick(i));
            }
            let rows = pictures.len().div_ceil(cols) as f64;
            y += rows * (cell + 10.0) + 18.0;
            let w = (v.measure.width(Face::Body, "THIS ONE") + 32.0).max(96.0);
            s.button(
                v,
                Rect::new((cx - w / 2.0).floor(), y, w, 40.0),
                "THIS ONE",
                Role::Primary,
                Look::REST,
                ChargenRequest::Input("confirm".into()),
            );
        }
        ChargenPane::ClassList { rows, at, first, card } => {
            let (list, detail) = split(r);
            s.fill(detail, c(tokens::CARD_GROUND));
            let rh = 52.0;
            let mut y = list.y;
            for (i, rw) in rows.iter().enumerate().skip(*first) {
                let head_h = if rw.head.is_some() { ls + 14.0 } else { 0.0 };
                if y + head_h + rh > list.bottom() {
                    break;
                }
                if let Some(h) = &rw.head {
                    s.text(
                        list.x + 18.0,
                        y + 10.0,
                        h.to_uppercase(),
                        Face::Small,
                        ink_of(v, tokens::BRASS),
                        Align::Left,
                    );
                    y += head_h;
                }
                row(v, s, Rect::new(list.x, y, list.w, rh), rw, i == *at, ChargenRequest::ClassRow(i));
                y += rh;
            }
            draw_class_card(v, s, detail, card);
        }
        ChargenPane::Stats { pool, total, rows, cursor, help, derived } => {
            let (list, detail) = split(r);
            s.fill(detail, c(tokens::CARD_GROUND));
            let mut y = list.y + 12.0;
            s.text(list.x + 18.0, y, format!("POINTS TO SPEND  {pool}"), Face::Small, k.dim(), Align::Left);
            s.text(list.right() - 18.0, y, format!("ATTRIBUTE TOTAL  {total}"), Face::Small, k.dim(), Align::Right);
            y += ls + 12.0;
            let rh = ((list.bottom() - y) / rows.len().max(1) as f64).clamp(40.0, 52.0);
            for (i, rw) in rows.iter().enumerate() {
                let rr = Rect::new(list.x, y, list.w, rh);
                row(v, s, rr, rw, i == *cursor, ChargenRequest::SetStatCursor(i));
                stepper(
                    v,
                    s,
                    rr.inset(0.0),
                    rw.value.unwrap_or(0),
                    ChargenRequest::StatStep(i, -1),
                    ChargenRequest::StatStep(i, 1),
                );
                y += rh;
            }
            let mut dy = detail.y + 24.0;
            let dx = detail.x + 20.0;
            let dw = detail.w - 40.0;
            s.text(dx, dy, help.0.clone(), Face::Body, k.body(), Align::Left);
            dy += lb + 4.0;
            dy += s.para(v, Rect::new(dx, dy, dw, 0.0), &help.1, Face::Small, k.dim()) + 14.0;
            s.text(dx, dy, "What these buy you", Face::Body, k.body(), Align::Left);
            dy += lb + 8.0;
            for (label, val) in derived {
                s.text(dx, dy, label.clone(), Face::Small, k.dim(), Align::Left);
                s.text(dx + dw, dy, val.clone(), Face::Small, k.body(), Align::Right);
                dy += ls + 4.0;
            }
            dy += 10.0;
            let ok = if *pool > 0 { format!("{pool} left to spend") } else { "Continue".into() };
            let w = v.measure.width(Face::Body, &ok.to_uppercase()) + 32.0;
            if dy + 40.0 <= detail.bottom() {
                s.button(
                    v,
                    Rect::new(dx, dy, w, 40.0),
                    &ok.to_uppercase(),
                    Role::Primary,
                    Look::disabled(*pool > 0),
                    ChargenRequest::Input("confirm".into()),
                );
                let w2 = v.measure.width(Face::Body, "ROLL AGAIN") + 32.0;
                if dx + w + 8.0 + w2 <= detail.right() {
                    s.button(
                        v,
                        Rect::new(dx + w + 8.0, dy, w2, 40.0),
                        "ROLL AGAIN",
                        Role::Button,
                        Look::REST,
                        ChargenRequest::Reroll,
                    );
                }
            }
        }
        ChargenPane::Skills { groups, cursor } => {
            let left: i32 = groups.iter().map(|g| g.1).sum();
            let acts_h = 60.0;
            let (top, foot) = r.cut_top(r.h - acts_h);
            let cols = if top.w >= 700.0 { 3 } else { 1 };
            let mut at = 0;
            let rh = 44.0;
            let col_rects = Rect::new(top.x + 12.0, top.y + 12.0, top.w - 24.0, top.h - 12.0).columns(cols, 12.0);
            let mut y = col_rects[0].y;
            for (gi, (name, pool, rows)) in groups.iter().enumerate() {
                let col = col_rects[gi.min(cols - 1)];
                if cols > 1 {
                    y = col.y;
                }
                s.text(col.x + 6.0, y + 4.0, name.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
                s.text(col.right() - 6.0, y + 4.0, format!("{pool} to spend"), Face::Small, k.dim(), Align::Right);
                y += ls + 12.0;
                for rw in rows {
                    if y + rh <= col.bottom() {
                        let rr = Rect::new(col.x, y, col.w, rh);
                        row(v, s, rr, rw, at == *cursor, ChargenRequest::SetSkillCursor(at));
                        stepper(
                            v,
                            s,
                            rr,
                            rw.value.unwrap_or(0),
                            ChargenRequest::SkillStep(at, -1),
                            ChargenRequest::SkillStep(at, 1),
                        );
                    }
                    y += rh;
                    at += 1;
                }
                y += 10.0;
            }
            let ok = if left > 0 { format!("{left} left to spend") } else { "Continue".into() };
            let w = v.measure.width(Face::Body, &ok.to_uppercase()) + 32.0;
            s.button(
                v,
                Rect::new(foot.x + 20.0, foot.y + 10.0, w, 40.0),
                &ok.to_uppercase(),
                Role::Primary,
                Look::disabled(left > 0),
                ChargenRequest::Input("confirm".into()),
            );
        }
        ChargenPane::Summary { name, sub, face, attrs, stat_pool, total, groups, reflex } => {
            let (list, detail) = split(r);
            s.fill(detail, c(tokens::CARD_GROUND));
            let mut y = list.y + 16.0;
            let pic = Rect::new(list.x + 18.0, y, 56.0, 64.0);
            s.boxed(pic, Role::Well, Look::REST);
            if let Some(t) = face {
                s.image(pic.inset(4.0), *t);
            }
            let nb = Rect::new(pic.right() + 14.0, y + 4.0, (list.w - 110.0).min(320.0), 34.0);
            s.boxed(nb, Role::Input, Look::REST);
            s.text(nb.x + 10.0, nb.y + (34.0 - lb) / 2.0 + 2.0, name.clone(), Face::Body, k.body(), Align::Left);
            s.text(nb.x, nb.bottom() + 8.0, sub.clone(), Face::Small, k.dim(), Align::Left);
            y = pic.bottom() + 14.0;
            let cols = Rect::new(list.x + 12.0, y, list.w - 24.0, list.bottom() - y).columns(3, 10.0);
            let rh = 30.0;
            let head = |s: &mut Sheet<ChargenRequest>, col: Rect, y: f64, label: &str, note: String| {
                s.text(col.x, y, label.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
                s.text(col.right(), y, note, Face::Small, k.dim(), Align::Right);
            };
            let note = |pool: i32, total: Option<i32>| {
                let mut n: Vec<String> = vec![];
                if let Some(t) = total {
                    n.push(format!("total {t}"));
                }
                if pool > 0 {
                    n.push(format!("{pool} to spend"));
                }
                n.join("  ·  ")
            };
            let mut cy = y;
            head(s, cols[0], cy, "Attributes", note(*stat_pool, Some(*total)));
            cy += ls + 8.0;
            for (i, a) in attrs.iter().enumerate() {
                let rr = Rect::new(cols[0].x, cy, cols[0].w, rh);
                if rr.bottom() <= list.bottom() {
                    s.text(rr.x, rr.y + (rh - ls) / 2.0, a.name.clone(), Face::Small, k.body(), Align::Left);
                    stepper(
                        v,
                        s,
                        rr,
                        a.value.unwrap_or(0),
                        ChargenRequest::StatStep(i, -1),
                        ChargenRequest::StatStep(i, 1),
                    );
                }
                cy += rh;
            }
            let mut at = 0;
            let mut ys = [y, y];
            for (gi, (gname, pool, rows)) in groups.iter().enumerate() {
                let ci = if gi < 2 { 0 } else { 1 };
                let col = cols[1 + ci];
                head(s, col, ys[ci], gname, note(*pool, None));
                ys[ci] += ls + 8.0;
                for rw in rows {
                    let rr = Rect::new(col.x, ys[ci], col.w, rh);
                    if rr.bottom() <= list.bottom() {
                        s.text(rr.x, rr.y + (rh - ls) / 2.0, rw.name.clone(), Face::Small, k.body(), Align::Left);
                        stepper(
                            v,
                            s,
                            rr,
                            rw.value.unwrap_or(0),
                            ChargenRequest::SkillStep(at, -1),
                            ChargenRequest::SkillStep(at, 1),
                        );
                    }
                    ys[ci] += rh;
                    at += 1;
                }
                ys[ci] += 8.0;
            }
            let (dx, dw) = (detail.x + 20.0, detail.w - 40.0);
            let mut dy = detail.y + 24.0;
            s.text(dx, dy, "Reflexes", Face::Body, k.body(), Align::Left);
            dy += lb + 8.0;
            for (rk, label, _) in REFLEX_ROWS {
                let b = Rect::new(dx, dy, dw, 32.0);
                s.button(v, b, label, Role::Tile, Look::on(*reflex == rk), ChargenRequest::SetReflexes(rk));
                dy += 36.0;
            }
            dy += 10.0;
            s.text(dx, dy, "Face", Face::Body, k.body(), Align::Left);
            dy += lb + 8.0;
            let half = (dw - 8.0) / 2.0;
            s.button(
                v,
                Rect::new(dx, dy, half, 40.0),
                "PREVIOUS",
                Role::Button,
                Look::REST,
                ChargenRequest::FaceStep(-1),
            );
            s.button(
                v,
                Rect::new(dx + half + 8.0, dy, half, 40.0),
                "NEXT",
                Role::Button,
                Look::REST,
                ChargenRequest::FaceStep(1),
            );
        }
        ChargenPane::Map(m) => draw_map(v, s, r, m),
        ChargenPane::CustomBuilder(b) => chargen_custom::draw_builder(v, s, r, b),
        ChargenPane::CustomPicker { title, rows, cursor, scroll } => {
            chargen_custom::draw_picker(v, s, r, title, rows, *cursor, *scroll)
        }
        ChargenPane::CustomBox { lines } => chargen_custom::draw_box(v, s, r, lines),
        ChargenPane::CustomAdv { advantage, picks, dagger, scroll } => {
            chargen_custom::draw_adv(v, s, r, *advantage, picks, dagger, *scroll)
        }
        ChargenPane::CustomRep { points, groups } => chargen_custom::draw_rep(v, s, r, *points, groups),
        ChargenPane::Pending { label } => {
            let (h, p) = pending_words(label);
            let card = Rect::new(r.x + 30.0, r.y + 30.0, r.w - 60.0, 30.0 + lt + 10.0 + 2.0 * lb + 30.0);
            s.fill(card, c(tokens::SLATE));
            s.boxed(card, Role::Panel, Look::REST);
            s.text(card.x + 20.0, card.y + 24.0, h, Face::Title, k.body(), Align::Left);
            s.para(v, Rect::new(card.x + 20.0, card.y + 34.0 + lt, card.w - 40.0, 0.0), p, Face::Body, k.dim());
        }
    }
}

fn draw_class_card(v: &View, s: &mut Sheet<ChargenRequest>, detail: Rect, card: &ClassCard) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let (dx, dw) = (detail.x + 20.0, detail.w - 40.0);
    let mut y = detail.y + 24.0;
    s.text(dx, y, card.name.clone(), Face::Title, k.body(), Align::Left);
    y += v.measure.line_h(Face::Title) + 10.0;
    if let Some(w) = &card.way {
        s.text(dx, y, w.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
        y += ls + 10.0;
    }
    let acts_y = detail.bottom() - 32.0 - 40.0;
    if let Some(paras) = &card.confirm {
        for p in paras {
            if y >= acts_y - lb {
                break;
            }
            y += s.para(v, Rect::new(dx, y, dw, 0.0), p, Face::Small, k.dim()) + 10.0;
        }
        let yes = play_as(&card.name);
        acts_row(
            v,
            s,
            dx,
            acts_y,
            &[(yes, true, ChargenRequest::ConfirmClass), ("Choose again".into(), false, ChargenRequest::CancelClass)],
        );
        return;
    }
    if let Some(attrs) = &card.attrs {
        for (i, val) in attrs.iter().enumerate() {
            let name = card.attr_names.get(i).cloned().unwrap_or_default();
            s.text(dx, y, name, Face::Small, k.dim(), Align::Left);
            let bar = Rect::new(dx + 96.0, y + 2.0, dw - 96.0 - 30.0, 6.0);
            s.fill(bar, c("rgba(0,0,0,0.4)"));
            s.fill(
                Rect::new(bar.x, bar.y, (bar.w * (*val as f64).clamp(0.0, 100.0) / 100.0).round(), bar.h),
                c(tokens::BRASS),
            );
            s.text(dx + dw, y, val.to_string(), Face::Small, k.body(), Align::Right);
            y += ls + 4.0;
        }
        y += 6.0;
    }
    for (label, text) in &card.lines {
        s.text(dx, y, label.to_uppercase(), Face::Small, ink_of(v, tokens::BRASS), Align::Left);
        y += ls + 2.0;
        y += s.para(v, Rect::new(dx, y, dw, 0.0), text, Face::Small, k.dim()) + 6.0;
    }
    let text = if card.custom {
        "Twelve skills, your own attributes, your own advantages, and a difficulty that moves as you spend."
    } else {
        "Read what this class is before you commit to it."
    };
    if y < acts_y - 2.0 * ls {
        s.para(v, Rect::new(dx, y + 4.0, dw, 0.0), text, Face::Small, k.dim());
    }
    let read = if card.custom { "Build it".to_string() } else { format!("Read about the {}", card.name) };
    acts_row(v, s, dx, acts_y, &[(read, true, ChargenRequest::UseClass)]);
}

fn draw_map(v: &View, s: &mut Sheet<ChargenRequest>, r: Rect, m: &MapPane) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let (left, detail) = split(r);
    s.fill(detail, c(tokens::CARD_GROUND));
    if m.map.is_none() || m.labels.is_empty() {
        let mut y = left.y + 20.0;
        let note = "The province map needs TAMRIEL2.IMG. Choose a homeland by name instead.";
        y += s.para(v, Rect::new(left.x + 20.0, y, left.w - 40.0, 0.0), note, Face::Small, k.dim()) + 12.0;
        let cols = Rect::new(left.x + 20.0, y, left.w - 40.0, 40.0).columns(2, 8.0);
        for (i, (key, name)) in m.races.iter().enumerate() {
            let b = Rect::new(cols[i % 2].x, y + (i / 2) as f64 * 48.0, cols[0].w, 40.0);
            s.button(v, b, name, Role::Tile, Look::on(*key == m.selected), ChargenRequest::SetRace(key.clone()));
        }
    } else if let Some(tex) = m.map {
        // the picture keeps its 320x200 aspect inside the column
        let w = left.w.min(left.h * 1.6) - 16.0;
        let box_r = left.centre(w, (w / 1.6).floor());
        s.image(box_r, tex);
        let plates: Vec<Plate> = m
            .labels
            .iter()
            .map(|l| Plate {
                x: l.x * box_r.w,
                y: l.y * box_r.h,
                w: v.measure.width(Face::Small, &l.name.to_uppercase()) + 12.0,
                h: ls + 6.0,
                inert: l.inert,
            })
            .collect();
        let at = untangle_labels(&plates, box_r.w, box_r.h, 4.0);
        for ((l, p), (x, y)) in m.labels.iter().zip(&plates).zip(at) {
            let pr = Rect::new((box_r.x + x - p.w / 2.0).floor(), (box_r.y + y - p.h / 2.0).floor(), p.w, p.h);
            let on = l.key == m.selected;
            let hot = m.hover.as_deref() == Some(l.key.as_str()) || (!l.inert && pr.contains(v.pointer.x, v.pointer.y));
            s.fill(pr, c(if l.inert { "rgba(14,16,19,0.5)" } else { "rgba(14,16,19,0.82)" }));
            let ink = if l.inert {
                ink_of(v, "#4a4740")
            } else if on || hot {
                k.gold()
            } else {
                k.body()
            };
            if on {
                diamond(s, pr.x - 6.0, pr.y + pr.h / 2.0, 6.0, c(tokens::BRASS));
            }
            s.label(v, pr, &l.name.to_uppercase(), Face::Small, ink);
            if !l.inert {
                s.hit(pr, ChargenRequest::SetRace(l.key.clone()));
            }
        }
    }
    let (dx, dw) = (detail.x + 20.0, detail.w - 40.0);
    let mut y = detail.y + 24.0;
    match &m.confirm {
        Some((title, paras, race)) => {
            y += s.para(v, Rect::new(dx, y, dw, 0.0), title, Face::Body, k.body()) + 10.0;
            let acts_y = detail.bottom() - 32.0 - 88.0;
            for p in paras {
                if y >= acts_y - lb {
                    break;
                }
                y += s.para(v, Rect::new(dx, y, dw, 0.0), p, Face::Small, k.dim()) + 10.0;
            }
            let yes = format!("Play as {race}");
            s.button(
                v,
                Rect::new(dx, acts_y, dw, 40.0),
                &yes.to_uppercase(),
                Role::Primary,
                Look::REST,
                ChargenRequest::ConfirmRace,
            );
            s.button(
                v,
                Rect::new(dx, acts_y + 48.0, dw, 40.0),
                "CHOOSE AGAIN",
                Role::Button,
                Look::REST,
                ChargenRequest::CancelRace,
            );
        }
        None => {
            s.text(dx, y, m.readout.0.clone(), Face::Body, k.body(), Align::Left);
            y += lb + 10.0;
            s.para(v, Rect::new(dx, y, dw, 0.0), &m.readout.1, Face::Small, k.dim());
        }
    }
}

/// `refreshHover`'s readout for the province under the pointer (`province` its shown name, `race` the people's).
pub fn map_readout(hover: Option<(&str, &str)>) -> (String, String) {
    match hover {
        Some((province, race)) => {
            (province.to_string(), format!("Home of the {race}. Click to read what it means to be born here."))
        }
        None => (
            "Where are you from?".into(),
            "Your homeland sets your face, your name and how much of Tamriel greets you kindly.".into(),
        ),
    }
}

/// The wizard's keys, through the flow's own action table (`overlayAction`): the app maps a key to an action
/// ("back", "confirm", "up", "down"...) and hands it here; a typed character goes to the name box.
pub fn key(action: &str) -> Option<ChargenRequest> {
    (!action.is_empty()).then(|| ChargenRequest::Input(action.to_string()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn panes() -> Vec<ChargenData> {
        let data =
            |state: &str, pane| ChargenData { state: state.into(), biography_off: false, race_confirm: false, pane };
        let rows: Vec<Row> = ["Mage", "Spellsword", "Battlemage", "Bard", "Archer"]
            .iter()
            .enumerate()
            .map(|(i, n)| Row {
                name: n.to_string(),
                sub: "Intelligence · Willpower".into(),
                head: (i == 0 || i == 3).then(|| if i == 0 { "Magic".into() } else { "Stealth".into() }),
                value: None,
            })
            .collect();
        let attrs: Vec<Row> =
            STAT_KEYS_NAMES.iter().map(|n| Row { name: n.to_string(), value: Some(50), ..Row::default() }).collect();
        let skill = |n: &str| Row { name: n.into(), value: Some(30), ..Row::default() };
        let groups = vec![
            ("Primary".to_string(), 2, vec![skill("Destruction"), skill("Alteration"), skill("Mysticism")]),
            ("Major".to_string(), 0, vec![skill("Thaumaturgy"), skill("Restoration"), skill("Illusion")]),
            ("Minor".to_string(), 1, (0..6).map(|i| skill(&format!("Minor {i}"))).collect()),
        ];
        vec![
            data(
                "race",
                ChargenPane::Map(MapPane {
                    races: vec![("breton".into(), "Breton".into()), ("redguard".into(), "Redguard".into())],
                    selected: "breton".into(),
                    readout: map_readout(None),
                    ..MapPane::default()
                }),
            ),
            data("gender", gender_pane("female")),
            data("classMethod", class_method_pane()),
            data(
                "classQuestions",
                ChargenPane::Question {
                    count: "Question 3 of 10".into(),
                    question: "You are on a long journey and run short of food. Do you:".into(),
                    answers: vec!["Hunt.".into(), "Beg at a farm.".into(), "Steal from a camp.".into()],
                    bio: false,
                },
            ),
            data(
                "class",
                ChargenPane::ClassList {
                    rows,
                    at: 1,
                    first: 0,
                    card: ClassCard {
                        name: "Spellsword".into(),
                        way: Some("Magic".into()),
                        attrs: Some([55, 60, 50, 45, 55, 40, 50, 45]),
                        attr_names: STAT_KEYS_NAMES.iter().map(|s| s.to_string()).collect(),
                        lines: vec![("Primary".into(), "Destruction, Alteration, Long Blade".into())],
                        ..ClassCard::default()
                    },
                },
            ),
            data("bioMethod", bio_method_pane()),
            data("name", ChargenPane::Name { value: "Ysolde".into() }),
            data("face", ChargenPane::Faces { pictures: vec![None; 10], pick: 2, missing: true }),
            data(
                "stats",
                ChargenPane::Stats {
                    pool: 4,
                    total: "400 → 404".into(),
                    rows: attrs.clone(),
                    cursor: 0,
                    help: ("Strength".into(), "Raises the damage of every hit you land.".into()),
                    derived: vec![("Damage".into(), "+0".into()), ("Hit points".into(), "26".into())],
                },
            ),
            data("skills", ChargenPane::Skills { groups: groups.clone(), cursor: 0 }),
            data("reflexes", reflex_pane("Average")),
            data(
                "summary",
                ChargenPane::Summary {
                    name: "Ysolde".into(),
                    sub: "High Rock · Breton · Spellsword".into(),
                    face: None,
                    attrs,
                    stat_pool: 0,
                    total: 404,
                    groups,
                    reflex: "Average".into(),
                },
            ),
        ]
    }

    const STAT_KEYS_NAMES: [&str; 8] =
        ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];

    #[test]
    fn every_stage_fits_and_back_is_always_there() {
        for v in views() {
            for d in panes() {
                let s = sheet(&v, &d);
                assert!(inside(&v, &s), "{} {}x{}", d.state, v.w, v.h);
                let hits = s.hits();
                let first = d.state == "race";
                let back = if first { ChargenRequest::Cancel } else { ChargenRequest::Input("back".into()) };
                assert!(hits.iter().any(|(_, r)| *r == back), "{}", d.state);
            }
        }
    }

    #[test]
    fn rail_and_helpers() {
        assert_eq!(rail_of(true).len(), 9);
        assert_eq!(stage_of(&rail_of(false), "customClass"), 2);
        assert_eq!(stage_of(&rail_of(true), "name"), 3);
        assert_eq!(class_way_of("Bard"), Some("Stealth"));
        assert_eq!(leading_attributes(&[50, 70, 70, 40, 30, 20, 10, 0], 2), vec![1, 2]);
        assert_eq!(class_file_name("My  Great Class!"), "my-great-class.dfclass.json");
        assert_eq!(class_file_name(""), "custom-class.dfclass.json");
        assert_eq!(play_as("Archer"), "Play as an Archer");
        let a = untangle_labels(
            &[
                Plate { x: 50.0, y: 50.0, w: 40.0, h: 10.0, inert: false },
                Plate { x: 52.0, y: 52.0, w: 40.0, h: 10.0, inert: true },
            ],
            200.0,
            100.0,
            4.0,
        );
        assert_eq!(a[0], (50.0, 50.0), "the live plate stays");
        assert!(a[1].1 >= 64.0, "the inert one gives way");
    }
}
