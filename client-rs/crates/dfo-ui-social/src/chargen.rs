//! The classic character-creation wizard's screens, ported from `src/ui/chargen.js` (`ChargenFlow`'s draw, its
//! keyboard map) and `src/ui/chargenArt.js` (`drawChargenNative`, `chargenHit`): the race map, the gender box, the
//! class method, list and questions, the custom-class builder with its pickers, reputation and special advantage
//! windows, the biography method and questions, the name, face, stats, skills, reflexes and summary screens.
//!
//! The wizard's rules (the roll, the pools, the class the answers pick, the biography's effects) live with the
//! character sheet's port: the screen draws the [`ChargenView`] its [`ChargenState`] hands it each frame and answers
//! every press and key as a [`ChargenRequest`]. The message boxes it draws are laid out at draw time and kept for
//! the next hit, as the JS keeps `_raceBox` and `_genderBox`.
//!
//! Departures: the art-less text panels are not ported (no ARENA2, no wizard); the dagger's fading trail and the
//! constellation animations do not draw; the race and method screens' keyboard legibility lines are kept.

use dfo_assets::baseimage::DfBitmap;
use dfo_ui::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton};
use dfo_ui::native::{draw_backdrop, draw_img, draw_rect, Metrics, DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR};
use dfo_ui::text::{draw_text, measure_text, shadow_text, Font, Label};
use dfo_ui::{clip_quad, Quads};

use crate::chargen_art::*;

/// The wizard's screens, in DFU's order of windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Step {
    #[default]
    Race,
    Gender,
    ClassMethod,
    ClassQuestions,
    Class,
    CustomClass,
    BioMethod,
    Biography,
    Name,
    Face,
    Stats,
    Skills,
    Reflexes,
    Summary,
}

/// A StatsRollout: eight values in DFCareer order, the roll they started from, the selected row and the pool.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsView {
    pub values: [i32; STAT_COUNT],
    pub rolled: [i32; STAT_COUNT],
    pub cursor: usize,
    pub pool: i32,
    /// The builder's rollout: values never turn green, there is no roll to differ from.
    pub free_edit: bool,
}

/// One SkillsRollout group (primary, major, minor): its rows and its own spinner.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkillGroupView {
    /// Name, the value shown (the biography bonus included) and whether the player changed it from the roll.
    pub rows: Vec<(String, i32, bool)>,
    pub selected: usize,
    pub pool: i32,
}

/// A DaggerfallListPickerWindow: its names, the first row shown and the selected row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickView {
    pub names: Vec<String>,
    pub scroll: usize,
    pub selected: usize,
}

/// The class-questions screen: the question's rows, the label's y in the scroll, the scroll frame and where the
/// a, b and c answers start.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuestionView {
    pub lines: Vec<String>,
    pub label_y: f64,
    pub frame: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
}

/// The builder's open sub-window.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CustomSub {
    #[default]
    None,
    SkillPick(PickView),
    Help(PickView),
    /// The five bars (merchants, peasants, scholars, nobility, underworld) and the points label.
    Rep {
        reps: [i32; 5],
        points: i32,
    },
    /// The advantage (true) or disadvantage window: each item's primary and secondary label, and a picker over it.
    Advantages {
        advantage: bool,
        items: Vec<(String, Option<String>)>,
        pick: Option<PickView>,
    },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CustomView {
    pub class_name: String,
    pub stats: StatsView,
    /// The twelve skill buttons' names (none for an empty slot).
    pub skills: Vec<Option<String>>,
    pub hp: i32,
    /// The difficulty points the dagger stands at.
    pub difficulty: f64,
    pub sub: CustomSub,
    /// A refusal or help box over everything (click anywhere closes it).
    pub info: Option<Vec<BoxRow>>,
}

/// One frame of the wizard, as the flow sees it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChargenView {
    pub step: Step,
    /// The race the keyboard is on (named under the map's prompt) and its open description box.
    pub race_name: String,
    pub race_box: Option<Vec<BoxRow>>,
    pub female: bool,
    /// 0 is the top button of the method screens.
    pub method_cursor: usize,
    pub bio_method_cursor: usize,
    pub class_list: PickView,
    pub class_box: Option<Vec<BoxRow>>,
    pub question: Option<QuestionView>,
    pub question_box: Option<Vec<BoxRow>>,
    pub custom: Option<CustomView>,
    pub name: String,
    /// The face shown (the face screen's own pick, or the document's on the summary).
    pub face: usize,
    pub stats: StatsView,
    /// The bonus-stats window's seven derived labels.
    pub derived: Option<[String; 7]>,
    pub skills: [SkillGroupView; 3],
    pub reflexes: usize,
    /// The reflex screen's TEXT.RSC 307 rows.
    pub reflex_info: Vec<BoxRow>,
    /// The biography question: its two lines and up to ten answers; the cursor's answer is lit.
    pub biog: Option<(Vec<String>, Vec<String>)>,
    pub biog_cursor: usize,
    /// The reputation box that closes the biography (click anywhere closes it).
    pub rep_box: Option<Vec<BoxRow>>,
    /// "You must distribute your bonus points" (click anywhere closes it).
    pub pool_box: Option<Vec<BoxRow>>,
}

/// The flow's reads for the screen.
pub trait ChargenState {
    fn view(&self) -> ChargenView;
}

/// What a press or key asks the flow to do (`chargenHit`'s answers and `input`'s actions).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChargenRequest {
    None,
    Confirm,
    Back,
    Up,
    Down,
    Char(char),
    Backspace,
    RandomName,
    /// A province clicked: the race there (the flow opens its description box).
    SetRace(u8),
    ConfirmRace,
    CancelRace,
    SetGender {
        female: bool,
    },
    SetClass(usize),
    ConfirmClass,
    CancelClass,
    /// A press on a list picker's bar, native pixels (the flow drives the bar).
    PickBar(f64, f64),
    ClassMethod {
        questions: bool,
    },
    QuestionScroll(i32),
    AnswerClass(usize),
    ConfirmQuestionClass,
    CancelQuestionClass,
    CustomBox,
    PickStep(i32),
    PickRow(usize),
    RepExit,
    /// A click on the reputation window, panel-local (the flow's repClick law).
    RepClick(f64, f64),
    AdvAdd,
    AdvExit,
    AdvRemove(usize),
    CustomExit,
    CustomHp(i32),
    CustomHelp,
    CustomAdvantage,
    CustomDisadvantage,
    CustomRep,
    CustomSkill(usize),
    CustomStatStep(i32),
    CustomStatCursor(usize),
    BioMethod {
        generate: bool,
    },
    AnswerBiography(usize),
    SetReflexes(usize),
    Reroll,
    SaveRoll,
    LoadRoll,
    SetStatCursor(usize),
    StatStep(i32),
    Restart,
    FaceStep(i32),
    SetSkillCursor(usize),
    SkillStep {
        group: usize,
        dir: i32,
    },
}

/// The wizard's screen. It keeps the boxes it laid out for the next press.
#[derive(Debug, Default)]
pub struct ChargenScreen {
    race_box: Option<BoxLayout>,
    gender_box: Option<BoxLayout>,
    class_box: Option<BoxLayout>,
    question_box: Option<BoxLayout>,
    list_row_h: f64,
    pick_row_h: f64,
    adv_rows: Vec<(AdvLabel, f64)>,
}

fn alt(out: &mut Quads, font: &Font, text: &str, m: Metrics, x: f64, y: f64, l: Label) {
    shadow_text(out, font, text, m, x, y, Label { shadow: ALT_SHADOW_1, ..l });
}

fn plain(color: [f64; 4]) -> Label {
    Label { color, ..Label::default() }
}

fn centred(w: f64, color: [f64; 4]) -> Label {
    Label { center_in: Some(w), color, ..Label::default() }
}

fn draw_box(
    out: &mut Quads,
    art: &ChargenArt,
    m: Metrics,
    font: &Font,
    rows: &[BoxRow],
    buttons: &[MbButton],
) -> BoxLayout {
    let b = layout_message_box(font, rows.to_vec(), buttons);
    draw_message_box(out, &art.boxes, m, font, &b, None, dfo_ui::msgbox::DEFAULT_HIGHLIGHT_COLOR);
    b
}

/// `genderBox`: the TEXT.RSC 2200 prompt with Male and Female (laid out as two buttons).
pub fn gender_box(font: &Font) -> BoxLayout {
    layout_message_box(font, vec![BoxRow::centred(GENDER_PROMPT)], &[MbButton::Yes, MbButton::No])
}

impl ChargenScreen {
    /// `drawChargenNative`: the black parent panel, then the step's window.
    pub fn draw(&mut self, out: &mut Quads, art: &ChargenArt, v: &ChargenView, width: f64, height: f64, font: &Font) {
        let m = dfo_ui::native::native_metrics(width, height);
        draw_backdrop(out, width, height, [0.0, 0.0, 0.0, 1.0]);
        self.list_row_h = font.fnt.fixed_height as f64 + 1.0;
        let img = |out: &mut Quads, name: &str, x: f64, y: f64| {
            if let Some(a) = art.img(name) {
                draw_img(out, a, m, x, y);
            }
        };
        match v.step {
            Step::Name => {
                img(out, "CHAR00I0.IMG", 0.0, 0.0);
                let [rx, ry, rw, rh] = RANDOM_NAME;
                draw_rect(out, m, rx, ry, rw, rh, RANDOM_BUTTON_BG);
                let lw = measure_text(&font.fnt, RANDOM_LABEL);
                let l = Label { shadow: [0.0, 0.0, 0.0, 1.0], ..Label::default() };
                shadow_text(out, font, RANDOM_LABEL, m, rx + ((rw - lw) / 2.0).round(), ry + 2.0, l);
                shadow_text(out, font, &format!("{}_", v.name), m, NAME_BOX[0], NAME_BOX[1], plain(INPUT_TEXT));
            }
            Step::Race => {
                img(out, "TMAP00I0.IMG", 0.0, 0.0);
                shadow_text(out, font, HOME_PROVINCE_PROMPT, m, 0.0, 16.0, centred(320.0, DEFAULT_TEXT_COLOR));
                shadow_text(out, font, &v.race_name, m, 0.0, 26.0, centred(320.0, SELECTED_TEXT));
                self.race_box =
                    v.race_box.as_ref().map(|rows| draw_box(out, art, m, font, rows, &[MbButton::Yes, MbButton::No]));
            }
            Step::Gender => {
                img(out, "TMAP00I0.IMG", 0.0, 0.0);
                let b = gender_box(font);
                draw_box_records(out, &art.boxes, m, font, &b, &[BUTTON_MALE, BUTTON_FEMALE]);
                let word = if v.female { "Female" } else { "Male" };
                shadow_text(out, font, word, m, b.x, b.y + b.h + 4.0, centred(b.w, SELECTED_TEXT));
                self.gender_box = Some(b);
            }
            Step::Face => self.draw_face_screen(out, art, v, m),
            Step::Class => {
                self.draw_face_screen(out, art, v, m);
                draw_dim(out, m);
                self.list_picker(out, art, m, font, &v.class_list, CLASS_LIST_ROWS);
                self.class_box =
                    v.class_box.as_ref().map(|rows| draw_box(out, art, m, font, rows, &[MbButton::Yes, MbButton::No]));
            }
            Step::ClassMethod | Step::BioMethod => {
                img(out, "TMAP00I0.IMG", 0.0, 0.0);
                draw_dim(out, m);
                let class = v.step == Step::ClassMethod;
                let [px, py, pw, ph] = if class { METHOD_PANEL } else { BIO_METHOD_PANEL };
                img(out, if class { "BUTN01I0.IMG" } else { "BUTN02I0.IMG" }, px, py);
                if let (false, Some(rows)) = (class, &v.rep_box) {
                    draw_box(out, art, m, font, rows, &[]);
                    return;
                }
                let word = match (class, if class { v.method_cursor } else { v.bio_method_cursor }) {
                    (true, 0) => "Choose from a list",
                    (true, _) => "Answer ten questions",
                    (false, 0) => "Have your history generated",
                    (false, _) => "Answer questions",
                };
                shadow_text(out, font, word, m, px, py + ph + 4.0, centred(pw, SELECTED_TEXT));
            }
            Step::ClassQuestions => self.draw_questions(out, art, v, m, font),
            Step::CustomClass => self.draw_custom(out, art, v, m, font),
            Step::Biography => {
                img(out, "BIOG00I0.IMG", 0.0, 0.0);
                if let Some(rows) = &v.rep_box {
                    draw_box(out, art, m, font, rows, &[]);
                    return;
                }
                let Some((lines, answers)) = &v.biog else { return };
                for (j, line) in lines.iter().take(BIOG_QUESTION_LINES).enumerate() {
                    let y = BIOG_QUESTION_TOP + j as f64 * BIOG_LINE_SPACE;
                    shadow_text(out, font, line, m, BIOG_QUESTION_LEFT, y, Label::default());
                }
                for (i, a) in answers.iter().take(BIOG_BUTTONS).enumerate() {
                    let [bx, by, ..] = biog_button_rect(i);
                    let color = if i == v.biog_cursor { SELECTED_TEXT } else { DEFAULT_TEXT_COLOR };
                    shadow_text(out, font, a, m, bx + BIOG_LABEL_OFF[0], by + BIOG_LABEL_OFF[1], plain(color));
                }
            }
            Step::Stats => {
                img(out, "CHAR02I0.IMG", 0.0, 0.0);
                draw_stat_block(out, art, m, font, &v.stats);
                if let Some(d) = &v.derived {
                    for (text, [x, y]) in d.iter().zip(DERIVED_POS) {
                        alt(out, font, text, m, x, y, Label::default());
                    }
                }
                if let Some(rows) = &v.pool_box {
                    draw_box(out, art, m, font, rows, &[]);
                }
            }
            Step::Skills => {
                img(out, "CHAR03I0.IMG", 0.0, 0.0);
                draw_skill_block(out, art, m, font, &v.skills);
                if let Some(rows) = &v.pool_box {
                    draw_box(out, art, m, font, rows, &[]);
                }
            }
            Step::Reflexes => {
                img(out, "CHAR05I0.IMG", 0.0, 0.0);
                // the info panel is a parchment popup whose top is 15, not the middle a free box takes
                let mut b = layout_message_box(font, v.reflex_info.clone(), &[]);
                b.text_y = REFLEX_INFO_TOP + (b.text_y - b.y);
                b.y = REFLEX_INFO_TOP;
                draw_message_box(out, &art.boxes, m, font, &b, None, dfo_ui::msgbox::DEFAULT_HIGHLIGHT_COLOR);
                draw_reflex_block(out, art, m, v.reflexes, [REFLEX_PICKER[0], REFLEX_PICKER[1]]);
            }
            Step::Summary => {
                img(out, "CHAR04I0.IMG", 0.0, 0.0);
                draw_stat_block(out, art, m, font, &v.stats);
                draw_skill_block(out, art, m, font, &v.skills);
                draw_face_block(out, art, m, v.face);
                draw_reflex_block(out, art, m, v.reflexes, SUMMARY_REFLEX_ORIGIN);
                let l = plain(INPUT_TEXT);
                shadow_text(out, font, &format!("{}_", v.name), m, SUMMARY_NAME[0], SUMMARY_NAME[1], l);
                if let Some(rows) = &v.pool_box {
                    draw_box(out, art, m, font, rows, &[]);
                }
            }
        }
    }

    fn draw_face_screen(&self, out: &mut Quads, art: &ChargenArt, v: &ChargenView, m: Metrics) {
        if let Some(a) = art.img("CHAR01I0.IMG") {
            draw_img(out, a, m, 0.0, 0.0);
        }
        draw_face_block(out, art, m, v.face);
    }

    /// `drawListPicker`: PICK00I0, the visible rows from `scroll` (the selected one lit) and the thumb.
    fn list_picker(&mut self, out: &mut Quads, art: &ChargenArt, m: Metrics, font: &Font, p: &PickView, rows: usize) {
        let [ox, oy, ..] = PICK_PANEL;
        if let Some(a) = art.img("PICK00I0.IMG") {
            draw_img(out, a, m, ox, oy);
        }
        let h = font.fnt.fixed_height as f64 + 1.0;
        for (i, name) in p.names.iter().enumerate().skip(p.scroll).take(rows) {
            let color = if i == p.selected { SELECTED_TEXT } else { DEFAULT_TEXT_COLOR };
            let y = oy + PICK_LIST[1] + (i - p.scroll) as f64 * h;
            let l = Label { color, shadow: DEFAULT_SHADOW_COLOR, ..Label::default() };
            shadow_text(out, font, name, m, ox + PICK_LIST[0], y, l);
        }
        draw_picker_thumb(out, m, p.names.len(), rows, p.scroll);
        self.pick_row_h = h;
    }

    fn draw_questions(&mut self, out: &mut Quads, art: &ChargenArt, v: &ChargenView, m: Metrics, font: &Font) {
        // EndQuestions blanks the chart and the scroll: only the box draws over the black
        if let Some(rows) = &v.question_box {
            self.question_box = Some(draw_box(out, art, m, font, rows, &[MbButton::Yes, MbButton::No]));
            return;
        }
        self.question_box = None;
        let (Some(chart), Some(q)) = (art.chart, &v.question) else { return };
        draw_img(out, chart, m, 0.0, 0.0);
        if !art.scroll.is_empty() {
            draw_img(out, art.scroll[q.frame % art.scroll.len()], m, 0.0, QSCROLL_Y);
        }
        // the label is pixel-clipped to the text area, so a scrolling row slides out at the edge
        let (top, bottom) = (QSCROLL_Y + QSCROLL_TEXT_OFFSET, QSCROLL_Y + QSCROLL_H - QSCROLL_TEXT_OFFSET);
        let clip = [m.ox + QSCROLL_TEXT_LEFT * m.s, m.oy + top * m.s, QSCROLL_W * m.s, (bottom - top) * m.s];
        let mut rows = Quads::new();
        for (i, line) in q.lines.iter().enumerate() {
            let vy = QSCROLL_Y + q.label_y + i as f64 * QUESTION_ROW_H;
            if vy + QUESTION_ROW_H <= top || vy >= bottom {
                continue;
            }
            let (x, y) = (m.ox + QSCROLL_TEXT_LEFT * m.s, m.oy + vy * m.s);
            draw_text(&mut rows, font, line, x, y, m.s, [0.0, 0.0, 0.0, 1.0]);
        }
        out.extend(rows.into_iter().filter_map(|q| clip_quad(q, clip)));
    }

    fn draw_custom(&mut self, out: &mut Quads, art: &ChargenArt, v: &ChargenView, m: Metrics, font: &Font) {
        let Some(c) = &v.custom else { return };
        if let Some(a) = art.img("CUST00I0.IMG") {
            draw_img(out, a, m, 0.0, 0.0);
        }
        shadow_text(out, font, &format!("{}_", c.class_name), m, 100.0, 5.0, plain(INPUT_TEXT));
        draw_stat_block(out, art, m, font, &c.stats);
        for (r, name) in CUSTOM_SKILL_RECTS.iter().zip(&c.skills) {
            if let Some(n) = name {
                let (x, y) = (r[0] + CUSTOM_SKILL_LABEL_OFF[0], r[1] + CUSTOM_SKILL_LABEL_OFF[1]);
                shadow_text(out, font, n, m, x, y, Label::default());
            }
        }
        shadow_text(out, font, &c.hp.to_string(), m, CUSTOM_HP_LABEL[0], CUSTOM_HP_LABEL[1], Label::default());
        if let Some(d) = art.img("CUST08I0.IMG") {
            draw_img(out, d, m, CUSTOM_DAGGER_X, dagger_y(c.difficulty));
        }
        match &c.sub {
            CustomSub::None => {}
            CustomSub::SkillPick(p) | CustomSub::Help(p) => self.list_picker(out, art, m, font, p, CLASS_LIST_ROWS),
            CustomSub::Rep { reps, points } => {
                let [px, py, ..] = REP_PANEL;
                if let Some(a) = art.img("CUST03I0.IMG") {
                    draw_img(out, a, m, px, py);
                }
                for (i, &v) in reps.iter().enumerate() {
                    let x = px + REP_COLUMN_X[i];
                    if v > 0 {
                        draw_rect(out, m, x, py + 76.0 - v as f64 * 5.0, 5.0, v as f64 * 5.0, REP_GREEN);
                    } else if v < 0 {
                        draw_rect(out, m, x, py + 77.0, 5.0, -v as f64 * 5.0, REP_RED);
                    }
                    shadow_text(out, font, &v.to_string(), m, px + REP_LABEL_X[i], py + 143.0, Label::default());
                }
                shadow_text(out, font, &points.to_string(), m, px + 64.0, py + 173.0, Label::default());
            }
            CustomSub::Advantages { advantage, items, pick } => {
                let [px, py, ..] = SPECIAL_ADV_PANEL;
                if let Some(a) = art.img("CUST01I0.IMG") {
                    draw_img(out, a, m, px, py);
                }
                if *advantage {
                    if let Some(a) = art.img("CUST02I0.IMG") {
                        draw_img(out, a, m, px, py);
                    }
                }
                let f = art.small_font.as_ref().unwrap_or(font);
                self.adv_rows.clear();
                for row in label_rows(items) {
                    shadow_text(out, f, &row.text, m, px + LABEL_ORIGIN[0], py + row.y, Label::default());
                    let w = measure_text(&f.fnt, &row.text);
                    self.adv_rows.push((row, w));
                }
                if let Some(p) = pick {
                    self.list_picker(out, art, m, f, p, ADV_PICKER_ITEM_COUNT);
                }
            }
        }
        if let Some(rows) = &c.info {
            draw_box(out, art, m, font, rows, &[]);
        }
    }

    /// `chargenHit`: the request a press at virtual `(vx, vy)` makes. `picker` is TAMRIEL2's raw bitmap
    /// ([`ChargenArt::picker`]), the race map's click law.
    pub fn hit(&self, v: &ChargenView, picker: Option<&DfBitmap>, vx: f64, vy: f64) -> ChargenRequest {
        use ChargenRequest as R;
        let inr = |r: [f64; 4]| in_rect(r, vx, vy);
        let box_hit = |b: &Option<BoxLayout>| b.as_ref().and_then(|b| message_box_hit(b, vx, vy));
        match v.step {
            Step::Name if inr(RANDOM_NAME) => R::RandomName,
            Step::Name | Step::Face if inr(OK) => R::Confirm,
            Step::Face if inr(FACE_PREV) => R::Up,
            Step::Face if inr(FACE_NEXT) => R::Down,
            Step::Race if v.race_box.is_some() => match box_hit(&self.race_box) {
                Some(MbButton::Yes) => R::ConfirmRace,
                Some(MbButton::No) => R::CancelRace,
                _ => R::None,
            },
            Step::Race => picker.and_then(|p| race_at_picker_point(p, vx, vy)).map_or(R::None, |r| R::SetRace(r.id)),
            Step::Gender => match box_hit(&self.gender_box) {
                Some(MbButton::Yes) => R::SetGender { female: false },
                Some(MbButton::No) => R::SetGender { female: true },
                _ => R::None,
            },
            Step::Class if v.class_box.is_some() => match box_hit(&self.class_box) {
                Some(MbButton::Yes) => R::ConfirmClass,
                Some(MbButton::No) => R::CancelClass,
                _ => R::None,
            },
            Step::Class => match self.picker_hit(&v.class_list, CLASS_LIST_ROWS, vx, vy) {
                Some(PickerHit::Step(-1)) => R::Up,
                Some(PickerHit::Step(_)) => R::Down,
                Some(PickerHit::Bar) => R::PickBar(vx, vy),
                Some(PickerHit::Row(i)) => R::SetClass(i),
                None => R::None,
            },
            Step::ClassMethod => {
                let (lx, ly) = (vx - METHOD_PANEL[0], vy - METHOD_PANEL[1]);
                if in_rect(METHOD_CHOOSE_CLASS, lx, ly) {
                    R::ClassMethod { questions: false }
                } else if in_rect(METHOD_CHOOSE_QUESTIONS, lx, ly) {
                    R::ClassMethod { questions: true }
                } else {
                    R::None
                }
            }
            Step::ClassQuestions if v.question_box.is_some() => match box_hit(&self.question_box) {
                Some(MbButton::Yes) => R::ConfirmQuestionClass,
                Some(MbButton::No) => R::CancelQuestionClass,
                _ => R::None,
            },
            Step::ClassQuestions => v.question.as_ref().map_or(R::None, |q| question_hit(q, vy)),
            Step::CustomClass => v.custom.as_ref().map_or(R::None, |c| self.custom_hit(c, vx, vy)),
            Step::BioMethod if v.rep_box.is_some() => R::Confirm,
            Step::BioMethod => {
                let (lx, ly) = (vx - BIO_METHOD_PANEL[0], vy - BIO_METHOD_PANEL[1]);
                if in_rect(BIO_CHOOSE_GENERATE, lx, ly) {
                    R::BioMethod { generate: true }
                } else if in_rect(BIO_CHOOSE_QUESTIONS, lx, ly) {
                    R::BioMethod { generate: false }
                } else {
                    R::None
                }
            }
            Step::Biography if v.rep_box.is_some() => R::Confirm,
            Step::Biography => {
                let n = v.biog.as_ref().map_or(0, |(_, a)| a.len()).min(BIOG_BUTTONS);
                (0..n).find(|&i| inr(biog_button_rect(i))).map_or(R::None, R::AnswerBiography)
            }
            Step::Reflexes => match (0..REFLEX_COUNT).find(|&i| inr(reflex_row_rect(i, [127.0, 148.0]))) {
                Some(i) => R::SetReflexes(i),
                None if inr(OK) => R::Confirm,
                None => R::None,
            },
            Step::Stats | Step::Skills | Step::Summary if v.pool_box.is_some() => R::Confirm,
            Step::Stats if inr(REROLL) => R::Reroll,
            Step::Stats if inr(SAVE_ROLL) => R::SaveRoll,
            Step::Stats if inr(LOAD_ROLL) => R::LoadRoll,
            Step::Stats | Step::Skills | Step::Summary if inr(OK) => R::Confirm,
            Step::Stats => stat_block_hit(v.stats.cursor, vx, vy).map_or(R::None, |h| match h {
                StatHit::Cursor(i) => R::SetStatCursor(i),
                StatHit::Step(d) => R::StatStep(d),
            }),
            Step::Summary if inr(RESTART) => R::Restart,
            Step::Summary if inr(FACE_PREV) => R::FaceStep(-1),
            Step::Summary if inr(FACE_NEXT) => R::FaceStep(1),
            Step::Summary => {
                if let Some(i) = (0..REFLEX_COUNT).find(|&i| inr(reflex_row_rect(i, SUMMARY_REFLEX_ORIGIN))) {
                    return R::SetReflexes(i);
                }
                match stat_block_hit(v.stats.cursor, vx, vy) {
                    Some(StatHit::Cursor(i)) => R::SetStatCursor(i),
                    Some(StatHit::Step(d)) => R::StatStep(d),
                    None => skill_block_hit(&v.skills, vx, vy),
                }
            }
            Step::Skills => skill_block_hit(&v.skills, vx, vy),
            _ => R::None,
        }
    }

    fn picker_hit(&self, p: &PickView, rows: usize, vx: f64, vy: f64) -> Option<PickerHit> {
        let (lx, ly) = (vx - PICK_PANEL[0], vy - PICK_PANEL[1]);
        if in_rect(PICK_PREV, lx, ly) {
            return Some(PickerHit::Step(-1));
        }
        if in_rect(PICK_NEXT, lx, ly) {
            return Some(PickerHit::Step(1));
        }
        if in_rect(PICK_SCROLL_RECT, vx, vy) {
            return Some(PickerHit::Bar);
        }
        let [plx, ply, plw, _] = PICK_LIST;
        if lx >= plx && lx < plx + plw && ly >= ply {
            let h = if self.pick_row_h > 0.0 { self.pick_row_h } else { 8.0 };
            let row = ((ly - ply) / h).floor() as usize;
            let i = p.scroll + row;
            if row < rows && i < p.names.len() {
                return Some(PickerHit::Row(i));
            }
        }
        None
    }

    fn custom_hit(&self, c: &CustomView, vx: f64, vy: f64) -> ChargenRequest {
        use ChargenRequest as R;
        if c.info.is_some() {
            return R::CustomBox;
        }
        let picked = |h: Option<PickerHit>| match h {
            Some(PickerHit::Step(d)) => R::PickStep(d),
            Some(PickerHit::Bar) => R::PickBar(vx, vy),
            Some(PickerHit::Row(i)) => R::PickRow(i),
            None => R::None,
        };
        match &c.sub {
            CustomSub::SkillPick(p) | CustomSub::Help(p) => return picked(self.picker_hit(p, CLASS_LIST_ROWS, vx, vy)),
            CustomSub::Rep { .. } => {
                let (lx, ly) = (vx - REP_PANEL[0], vy - REP_PANEL[1]);
                if lx < 0.0 || ly < 0.0 || lx >= REP_PANEL[2] || ly >= REP_PANEL[3] {
                    return R::None;
                }
                if in_rect(REP_EXIT, lx, ly) {
                    return R::RepExit;
                }
                return if (REP_BAR_TOP..=REP_BAR_BOTTOM).contains(&ly) { R::RepClick(lx, ly) } else { R::None };
            }
            CustomSub::Advantages { pick: Some(p), .. } => {
                return picked(self.picker_hit(p, ADV_PICKER_ITEM_COUNT, vx, vy));
            }
            CustomSub::Advantages { .. } => {
                let (lx, ly) = (vx - SPECIAL_ADV_PANEL[0], vy - SPECIAL_ADV_PANEL[1]);
                if lx < 0.0 || ly < 0.0 || lx >= SPECIAL_ADV_PANEL[2] || ly >= SPECIAL_ADV_PANEL[3] {
                    return R::None;
                }
                if in_rect(SPECIAL_ADV_ADD, lx, ly) {
                    return R::AdvAdd;
                }
                if in_rect(SPECIAL_ADV_EXIT, lx, ly) {
                    return R::AdvExit;
                }
                return self
                    .adv_rows
                    .iter()
                    .find(|(r, w)| in_rect([LABEL_ORIGIN[0], r.y, *w, LABEL_HIT_HEIGHT], lx, ly))
                    .map_or(R::None, |(r, _)| R::AdvRemove(r.index));
            }
            CustomSub::None => {}
        }
        let inr = |r: [f64; 4]| in_rect(r, vx, vy);
        let fixed = [
            (CUSTOM_EXIT, R::CustomExit),
            (CUSTOM_HP_UP, R::CustomHp(1)),
            (CUSTOM_HP_DOWN, R::CustomHp(-1)),
            (CUSTOM_HELP, R::CustomHelp),
            (CUSTOM_ADVANTAGE, R::CustomAdvantage),
            (CUSTOM_DISADVANTAGE, R::CustomDisadvantage),
            (CUSTOM_REP, R::CustomRep),
        ];
        if let Some((_, r)) = fixed.iter().find(|(rect, _)| inr(*rect)) {
            return *r;
        }
        if let Some(i) = CUSTOM_SKILL_RECTS.iter().position(|r| inr(*r)) {
            return R::CustomSkill(i);
        }
        match stat_block_hit(c.stats.cursor, vx, vy) {
            Some(StatHit::Cursor(i)) => R::CustomStatCursor(i),
            Some(StatHit::Step(d)) => R::CustomStatStep(d),
            None => R::None,
        }
    }

    /// `ChargenFlow.input`'s keys: the arrows move, Return confirms, Escape backs out, the name screen types and the
    /// Yes/No boxes take Y and N (they have no default button, so Return is inert there).
    pub fn key_down(&self, v: &ChargenView, code: &str, ch: Option<char>) -> ChargenRequest {
        use ChargenRequest as R;
        let yes_no = match v.step {
            Step::Race if v.race_box.is_some() => Some((R::ConfirmRace, R::CancelRace)),
            Step::Class if v.class_box.is_some() => Some((R::ConfirmClass, R::CancelClass)),
            Step::ClassQuestions if v.question_box.is_some() => Some((R::ConfirmQuestionClass, R::CancelQuestionClass)),
            _ => None,
        };
        if let Some((yes, no)) = yes_no {
            return match code {
                "KeyY" => yes,
                "KeyN" | "Escape" => no,
                _ => R::None,
            };
        }
        if v.step == Step::Gender {
            return match code {
                "KeyM" => R::SetGender { female: false },
                "KeyF" => R::SetGender { female: true },
                "ArrowUp" => R::Up,
                "ArrowDown" => R::Down,
                "Escape" => R::Back,
                _ => R::None,
            };
        }
        match code {
            "Enter" | "NumpadEnter" => R::Confirm,
            "Escape" => R::Back,
            "ArrowUp" => R::Up,
            "ArrowDown" => R::Down,
            "Backspace" if v.step == Step::Name => R::Backspace,
            _ if v.step == Step::Name => ch.filter(|c| !c.is_control()).map_or(R::None, R::Char),
            _ => R::None,
        }
    }

    /// The wheel over a list or the question scroll.
    pub fn wheel(&self, v: &ChargenView, dir: i32) -> ChargenRequest {
        match v.step {
            Step::ClassQuestions => ChargenRequest::QuestionScroll(dir.signum()),
            Step::Class => {
                if dir < 0 {
                    ChargenRequest::Up
                } else {
                    ChargenRequest::Down
                }
            }
            _ => ChargenRequest::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum PickerHit {
    Step(i32),
    Bar,
    Row(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum StatHit {
    Cursor(usize),
    Step(i32),
}

/// QuestionScroll's clicks: the margins scroll, then the last row under the click picks a, b or c (no x test).
fn question_hit(q: &QuestionView, vy: f64) -> ChargenRequest {
    if !(QSCROLL_Y..QSCROLL_Y + QSCROLL_H).contains(&vy) {
        return ChargenRequest::None;
    }
    let ly = vy - QSCROLL_Y;
    if ly < QSCROLL_TEXT_OFFSET {
        return ChargenRequest::QuestionScroll(-1);
    }
    if ly > QSCROLL_H - QSCROLL_TEXT_OFFSET {
        return ChargenRequest::QuestionScroll(1);
    }
    let mut label = 0;
    for i in 0..q.lines.len() {
        let top = q.label_y + i as f64 * QUESTION_ROW_H;
        if ly > top && ly < top + QUESTION_ROW_H {
            label = i;
        }
    }
    if label >= q.a && label < q.b {
        ChargenRequest::AnswerClass(0)
    } else if label >= q.b && label < q.c {
        ChargenRequest::AnswerClass(1)
    } else if label >= q.c {
        ChargenRequest::AnswerClass(2)
    } else {
        ChargenRequest::None
    }
}

fn stat_block_hit(cursor: usize, vx: f64, vy: f64) -> Option<StatHit> {
    let [bx, by, bw, bh] = STAT_BUTTON;
    for i in 0..STAT_COUNT {
        if in_rect([bx, by + i as f64 * STAT_STEP, bw, bh], vx, vy) {
            return Some(StatHit::Cursor(i));
        }
    }
    let sy = STAT_SPINNER[1] + cursor as f64 * STAT_STEP;
    if (STAT_SPINNER[0]..STAT_SPINNER[0] + UD_SPINNER[0]).contains(&vx) {
        if (sy..sy + UD_UP_H).contains(&vy) {
            return Some(StatHit::Step(1));
        }
        if vy >= sy + UD_DOWN[1] && vy < sy + UD_DOWN[1] + UD_DOWN[3] {
            return Some(StatHit::Step(-1));
        }
    }
    None
}

fn skill_block_hit(groups: &[SkillGroupView; 3], vx: f64, vy: f64) -> ChargenRequest {
    let mut idx = 0;
    for (g, group) in groups.iter().enumerate() {
        for i in 0..group.rows.len() {
            let y = SKILL_GROUP_TOP[g] + i as f64 * SKILL_ROW_STEP;
            if in_rect([SKILL_LABEL_X, y, 106.0, 7.0], vx, vy) {
                return ChargenRequest::SetSkillCursor(idx);
            }
            idx += 1;
        }
        let sy = SKILL_SPINNER_TOP[g] + group.selected as f64 * SKILL_ROW_STEP;
        if (sy..sy + 9.0).contains(&vy) {
            if (SKILL_SPINNER_X..SKILL_SPINNER_X + LR_ARROW_W).contains(&vx) {
                return ChargenRequest::SkillStep { group: g, dir: -1 };
            }
            let rx = SKILL_SPINNER_X + LR_RIGHT_X;
            if vx >= rx && vx < rx + LR_ARROW_W {
                return ChargenRequest::SkillStep { group: g, dir: 1 };
            }
        }
    }
    ChargenRequest::None
}

/// StatsRollout: the eight values (green where changed from the roll) and the spinner on the selected row.
fn draw_stat_block(out: &mut Quads, art: &ChargenArt, m: Metrics, font: &Font, s: &StatsView) {
    let [sx, sy, sw, _] = STAT_PANEL;
    for i in 0..STAT_COUNT {
        let modified = !s.free_edit && s.values[i] != s.rolled[i];
        let color = if modified { MODIFIED_STAT } else { DEFAULT_TEXT_COLOR };
        alt(out, font, &s.values[i].to_string(), m, sx, sy + i as f64 * STAT_STEP, centred(sw, color));
    }
    let (x, y) = (STAT_SPINNER[0], STAT_SPINNER[1] + s.cursor as f64 * STAT_STEP);
    if let Some(a) = art.img("CHAR02I1.IMG") {
        dfo_ui::native::draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [x, y, UD_SPINNER[0], UD_SPINNER[1]]);
    }
    let [vx, vy, vw, _] = UD_VALUE;
    alt(out, font, &s.pool.to_string(), m, x + vx, y + vy, centred(vw, DEFAULT_TEXT_COLOR));
}

/// SkillsRollout: three groups, each with its own spinner on its selected row carrying its own pool.
fn draw_skill_block(out: &mut Quads, art: &ChargenArt, m: Metrics, font: &Font, groups: &[SkillGroupView; 3]) {
    let lr = art.img("CHAR03I1.IMG");
    for (g, group) in groups.iter().enumerate() {
        for (i, (name, value, modified)) in group.rows.iter().enumerate() {
            let y = SKILL_GROUP_TOP[g] + i as f64 * SKILL_ROW_STEP;
            alt(out, font, name, m, SKILL_LABEL_X, y, Label::default());
            let color = if *modified { MODIFIED_STAT } else { DEFAULT_TEXT_COLOR };
            alt(out, font, &value.to_string(), m, SKILL_VALUE_X, y, plain(color));
        }
        let sy = SKILL_SPINNER_TOP[g] + group.selected as f64 * SKILL_ROW_STEP;
        let Some(lr) = lr else { continue };
        draw_img(out, lr, m, SKILL_SPINNER_X, sy);
        // centred in the 37-wide spinner, so the number sits between the arrows
        let [_, vy, vw, _] = LR_VALUE;
        let x = SKILL_SPINNER_X + (lr.w - vw) / 2.0;
        alt(out, font, &group.pool.to_string(), m, x, sy + vy, centred(vw, DEFAULT_TEXT_COLOR));
    }
}

/// FacePicker: the face centred in its 64x40 display.
fn draw_face_block(out: &mut Quads, art: &ChargenArt, m: Metrics, face: usize) {
    let Some(&a) = art.faces.get(face.min(FACES_PER_RACE - 1)) else { return };
    let [px, py, pw, ph] = FACE_DISPLAY;
    draw_img(out, a, m, (px + (pw - a.w) / 2.0).round(), (py + (ph - a.h) / 2.0).round());
}

/// ReflexPicker.Draw: CHAR05I1's band for the pick, counted from the top, in the picked row.
fn draw_reflex_block(out: &mut Quads, art: &ChargenArt, m: Metrics, pick: usize, origin: [f64; 2]) {
    let Some(strip) = art.img("CHAR05I1.IMG") else { return };
    let v = pick.min(REFLEX_COUNT - 1) as f64;
    let band = strip.h / REFLEX_COUNT as f64;
    let dst = [origin[0], origin[1] + v * REFLEX_ROW_H, REFLEX_PICKER[2], REFLEX_ROW_H];
    dfo_ui::native::draw_img_crop(out, strip, m, [0.0, v * band, strip.w, band], dst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ChargenRequest as R;

    fn at(step: Step) -> ChargenView {
        ChargenView { step, ..ChargenView::default() }
    }

    #[test]
    fn classic_buttons_answer() {
        let s = ChargenScreen::default();
        assert_eq!(s.hit(&at(Step::Name), None, 280.0, 5.0), R::RandomName);
        assert_eq!(s.hit(&at(Step::Name), None, 270.0, 180.0), R::Confirm);
        assert_eq!(s.hit(&at(Step::Face), None, 250.0, 70.0), R::Up);
        assert_eq!(s.hit(&at(Step::Face), None, 290.0, 70.0), R::Down);
        assert_eq!(s.hit(&at(Step::Stats), None, 270.0, 150.0), R::Reroll);
        assert_eq!(s.hit(&at(Step::Stats), None, 170.0, 163.0), R::SaveRoll);
        assert_eq!(s.hit(&at(Step::Stats), None, 170.0, 172.0), R::LoadRoll);
        // the stat buttons, then the spinner riding row 2
        assert_eq!(s.hit(&at(Step::Stats), None, 10.0, 20.0 + 22.0 * 3.0 + 1.0), R::SetStatCursor(3));
        let mut v = at(Step::Stats);
        v.stats.cursor = 2;
        assert_eq!(s.hit(&v, None, 45.0, 21.0 + 44.0 + 1.0), R::StatStep(1));
        assert_eq!(s.hit(&v, None, 45.0, 21.0 + 44.0 + 14.0), R::StatStep(-1));
        v.pool_box = Some(vec![]);
        assert_eq!(s.hit(&v, None, 1.0, 1.0), R::Confirm);
        assert_eq!(s.hit(&at(Step::ClassMethod), None, 80.0, 80.0), R::ClassMethod { questions: false });
        assert_eq!(s.hit(&at(Step::ClassMethod), None, 80.0, 130.0), R::ClassMethod { questions: true });
        assert_eq!(s.hit(&at(Step::BioMethod), None, 80.0, 60.0), R::BioMethod { generate: true });
        assert_eq!(s.hit(&at(Step::Reflexes), None, 130.0, 148.0 + 9.0 * 4.0 + 1.0), R::SetReflexes(4));
        assert_eq!(s.hit(&at(Step::Summary), None, 250.0, 95.0 + 1.0), R::SetReflexes(0));
        assert_eq!(s.hit(&at(Step::Summary), None, 270.0, 150.0), R::Restart);
    }

    #[test]
    fn lists_skills_and_questions() {
        let s = ChargenScreen::default();
        let mut v = at(Step::Class);
        v.class_list = PickView { names: (0..19).map(|i| i.to_string()).collect(), scroll: 3, selected: 3 };
        assert_eq!(s.hit(&v, None, 60.0 + 30.0, 36.0 + 27.0 + 8.0 * 2.0 + 1.0), R::SetClass(5));
        assert_eq!(s.hit(&v, None, 60.0 + 180.0, 36.0 + 11.0), R::Up);
        assert_eq!(s.hit(&v, None, 60.0 + 180.0, 36.0 + 109.0), R::Down);
        assert_eq!(s.hit(&v, None, 60.0 + 182.0, 36.0 + 50.0), R::PickBar(242.0, 86.0));
        let mut k = at(Step::Skills);
        k.skills[1] = SkillGroupView { rows: vec![("A".into(), 1, false); 3], selected: 1, pool: 2 };
        k.skills[0] = SkillGroupView { rows: vec![("B".into(), 1, false); 3], selected: 0, pool: 0 };
        assert_eq!(s.hit(&k, None, 70.0, 81.0 + 10.0 + 1.0), R::SetSkillCursor(4));
        assert_eq!(s.hit(&k, None, 204.0, 80.0 + 10.0 + 1.0), R::SkillStep { group: 1, dir: -1 });
        assert_eq!(s.hit(&k, None, 230.0, 80.0 + 10.0 + 1.0), R::SkillStep { group: 1, dir: 1 });
        let q = QuestionView { lines: vec!["q".into(); 6], label_y: 16.0, frame: 0, a: 2, b: 3, c: 5 };
        assert_eq!(question_hit(&q, 121.0), R::QuestionScroll(-1));
        assert_eq!(question_hit(&q, 199.0), R::QuestionScroll(1));
        assert_eq!(question_hit(&q, 120.0 + 16.0 + 7.0 * 2.0 + 1.0), R::AnswerClass(0));
        assert_eq!(question_hit(&q, 120.0 + 16.0 + 7.0 * 4.0 + 1.0), R::AnswerClass(1));
        assert_eq!(question_hit(&q, 120.0 + 16.0 + 7.0 * 5.0 + 1.0), R::AnswerClass(2));
    }

    #[test]
    fn builder_and_keys() {
        let s = ChargenScreen::default();
        let mut v = at(Step::CustomClass);
        v.custom = Some(CustomView::default());
        assert_eq!(s.hit(&v, None, 265.0, 175.0), R::CustomExit);
        assert_eq!(s.hit(&v, None, 253.0, 47.0), R::CustomHp(1));
        assert_eq!(s.hit(&v, None, 70.0, 82.0), R::CustomSkill(3));
        v.custom.as_mut().unwrap().sub = CustomSub::Rep { reps: [0; 5], points: 0 };
        assert_eq!(s.hit(&v, None, 76.0 + 130.0, 5.5 + 166.0), R::RepExit);
        assert_eq!(s.hit(&v, None, 76.0 + 10.0, 5.5 + 50.0), R::RepClick(10.0, 50.0));
        assert_eq!(s.hit(&v, None, 300.0, 50.0), R::None);
        v.custom.as_mut().unwrap().info = Some(vec![]);
        assert_eq!(s.hit(&v, None, 0.0, 0.0), R::CustomBox);
        let mut r = at(Step::Race);
        r.race_box = Some(vec![]);
        assert_eq!(s.key_down(&r, "Enter", None), R::None);
        assert_eq!(s.key_down(&r, "KeyY", Some('y')), R::ConfirmRace);
        assert_eq!(s.key_down(&at(Step::Name), "KeyA", Some('a')), R::Char('a'));
        assert_eq!(s.key_down(&at(Step::Name), "Backspace", None), R::Backspace);
        assert_eq!(s.key_down(&at(Step::Gender), "KeyF", Some('f')), R::SetGender { female: true });
        assert_eq!(s.key_down(&at(Step::Stats), "Enter", None), R::Confirm);
    }
}
