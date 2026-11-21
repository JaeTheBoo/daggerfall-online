//! The character-creation wizard's step machine: src/ui/chargen.js `ChargenFlow` (its state, `input`, `applyHit`,
//! the class questions, the custom-class builder and its special picks, the biography, the stats and skills
//! rollouts and the summary) and `skillUp`/`skillDown`/`freshCareer`. It feeds dfo-ui-social's `ChargenView` and
//! takes its `ChargenRequest`s ([`ChargenFlow::request`]).
//!
//! What the JS flow reads from the page comes through [`FlowHost`]: TEXT.RSC's description and refusal boxes
//! (src/ui/chargenArt.js raceDescriptionLines, classDescriptionLines, textRecordLines, repBoxRows, bonusPointsRows),
//! the backstory's prose (buildBackstory), the page's die for the name and backstory seeds, DFRandom's reseed, the
//! name banks (nameHelper.js fullName), the constellation animation's clock and the wall clock. Each default is the
//! JS's answer with no art loaded. The sounds the flow plays, the hero-gender getter it hands the grammar and its
//! art-less canvas draw are the host's (drawn or heard).
//!
//! The rolls come from one injected stream, as the JS's `this.rolls`.

use dfo_assets::bio::Biog;
use dfo_rulesf::systems::custom_class as cc;
use dfo_sheet::races::{RaceTemplate, RACE_TEMPLATES};
use dfo_sysa::class_questions as cq;
use dfo_ui::msgbox::BoxRow;
use dfo_ui_cards::scrollbar::VerticalScrollBar;
use dfo_ui_social::chargen::{
    ChargenRequest, ChargenState, ChargenView, CustomSub, CustomView, PickView, QuestionView, SkillGroupView,
    StatsView, Step,
};
use dfo_ui_social::chargen_art::{
    ADV_PICKER_ITEM_COUNT, CLASS_LIST_ROWS, FACES_PER_RACE, PICK_SCROLL_RECT, QSCROLL_H, QSCROLL_TEXT_OFFSET,
    QUESTION_ROW_H, REFLEX_COUNT,
};
use serde_json::{json, Value};

use crate::career_data::parse_career_data;
use crate::headless::{js_num, roll_skills, roll_stats, skill_ids, STAT_KEYS};

/// src/ui/chargen.js `NAME_MAX_CHARACTERS`: DFU's TextBox default.
pub const NAME_MAX_CHARACTERS: usize = 31;
/// src/ui/chargenArt.js `QSCROLL_FRAMES`: the parchment's sixteen frames.
pub const QSCROLL_FRAMES: i64 = 16;
/// src/ui/chargenArt.js `DOUBLE_CLICK_DELAY_MS`.
pub const DOUBLE_CLICK_DELAY_MS: f64 = 300.0;
/// src/ui/chargenArt.js `PLAYER_REFLEXES.Average`.
pub const REFLEXES_AVERAGE: i64 = 2;
const QANIM_STUCK_MIN_MS: f64 = 2000.0;
const QANIM_STUCK_PAD_MS: f64 = 1000.0;
const NO_CLASS: i64 = cq::NO_CLASS_INDEX as i64;

/// The wizard's states, src/ui/chargen.js `STATES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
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
    Done,
}

impl State {
    /// The JS state's name.
    pub fn key(self) -> &'static str {
        match self {
            State::Race => "race",
            State::Gender => "gender",
            State::ClassMethod => "classMethod",
            State::ClassQuestions => "classQuestions",
            State::Class => "class",
            State::CustomClass => "customClass",
            State::BioMethod => "bioMethod",
            State::Biography => "biography",
            State::Name => "name",
            State::Face => "face",
            State::Stats => "stats",
            State::Skills => "skills",
            State::Reflexes => "reflexes",
            State::Summary => "summary",
            State::Done => "done",
        }
    }
}

/// An `input(action)` the keyboard makes. `Yes`, `No`, `Male`, `Female` and `ResetBonusPool` are the dialog
/// shortcuts' hits (DaggerfallShortcut Y, N, M, F, Ctrl-U); a bare letter is `Char`, which `hotkeyHit` also reads as
/// its shortcut (Y, N, M, F with no modifier).
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Up,
    Down,
    Confirm,
    Back,
    Plus,
    Minus,
    Reroll,
    Backspace,
    Char(String),
    ResetBonusPool,
}

impl Action {
    /// `hotkeyHit(button, action)` for the four letter buttons the flow asks about.
    fn hot(&self, button: char) -> bool {
        matches!(self, Action::Char(s) if s.chars().count() == 1 && s.to_ascii_uppercase().starts_with(button))
    }
}

/// An `applyHit(hit)` (chargenHit's answers, and the enhanced skin's calls).
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    /// A province by race key, with the description rows the hit carries.
    SetRace(String, Option<Vec<BoxRow>>),
    ConfirmRace,
    CancelRace,
    SetGender(bool),
    SaveRoll,
    LoadRoll,
    SetStatCursor(i64),
    SetSkillCursor(i64),
    SetClass(i64),
    ConfirmClass,
    CancelClass,
    ClassMethod {
        questions: bool,
    },
    AnswerClass(usize),
    QScroll(i64),
    ConfirmQClass,
    CancelQClass,
    CustomSkill(usize),
    CustomHp(i64),
    CustomHelp,
    CustomAdvantage,
    CustomDisadvantage,
    AdvAdd,
    AdvExit,
    AdvRemove(i64),
    CustomRep,
    CustomExit,
    PickBar(f64, f64),
    PickRow(i64, Option<f64>),
    PickStep(i64),
    RepClick(f64, f64),
    RepStep(String, f64),
    RepExit,
    CustomStatCursor(usize),
    CustomStatStep(i64),
    CustomBox,
    BioMethod {
        questions: bool,
    },
    AnswerBiography(usize),
    SetReflexes(i64),
    Restart,
    StatStep(i64),
    SkillStep(i64, Option<Group>),
    FaceStep(i64),
    RandomName,
}

/// A skill group of the rollout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Primary,
    Major,
    Minor,
}

impl Group {
    const ALL: [Group; 3] = [Group::Primary, Group::Major, Group::Minor];
    fn index(self) -> usize {
        self as usize
    }
    fn key(self) -> &'static str {
        ["primarySkills", "majorSkills", "minorSkills"][self.index()]
    }
}

/// What the flow reads from the page (see the module doc). Every default is the JS's answer with no art.
pub trait FlowHost {
    /// raceDescriptionLines: TEXT.RSC's race description.
    fn describe_race(&mut self, _race: &RaceTemplate) -> Vec<BoxRow> {
        vec![]
    }
    /// classDescriptionLines: None with no TEXT.RSC.
    fn describe_class(&mut self, _class_index: usize) -> Option<Vec<BoxRow>> {
        None
    }
    /// textRecordLines: a TEXT.RSC record's rows, None with none.
    fn describe_text(&mut self, _id: u32) -> Option<Vec<BoxRow>> {
        None
    }
    /// buildBackstory(backstoryId, effects, { raceKey, raceName, seed }).
    fn build_backstory(&mut self, _id: i32, _effects: &[String], _race: &RaceTemplate, _seed: f64) -> Vec<String> {
        vec![]
    }
    /// repBoxRows(changed): None with no TEXT.RSC.
    fn rep_box_rows(&mut self, _changed: &[f64]) -> Option<Vec<BoxRow>> {
        None
    }
    /// bonusPointsRows(): one empty row with no TEXT.RSC.
    fn bonus_points_rows(&mut self) -> Vec<BoxRow> {
        vec![BoxRow::default()]
    }
    /// `Math.floor(Math.random() * 0x7fffffff)`: the page's die for a seed.
    fn seed_random(&mut self) -> f64;
    /// srand(seed): DFRandom reseeded as the name screen opens.
    fn srand(&mut self, _seed: f64) {}
    /// fullName(getNameBank(raceKey), gender) off DFRandom.
    fn random_name(&mut self, race_key: &str, female: bool) -> String;
    /// processGrammar(line) on a class question's line.
    fn grammar(&mut self, line: &str) -> String {
        line.to_string()
    }
    /// startConstellationAnim(weightIndex): the animation's seconds, 0 with no CEL.
    fn anim_start(&mut self, _weight: usize) -> f64 {
        0.0
    }
    /// tickConstellationAnim(dt): whether it still runs.
    fn anim_tick(&mut self, _dt: f64) -> bool {
        false
    }
    fn anim_stop(&mut self) {}
    /// The wall clock in ms (`performance.now()`).
    fn now(&mut self) -> f64;
}

/// One of the eighteen stock careers as the flow takes it (loadCareers: the name and the revised career).
#[derive(Debug, Clone, PartialEq)]
pub struct Career {
    pub name: Option<String>,
    pub career: Value,
}

/// Which object `career` answers, for the JS's identity test (`this._statsCareer === this.career`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CareerId {
    Custom(u32),
    Question(u32),
    Stock(i64),
}

/// A special pick of the builder (`{ primary, secondary, difficulty }`).
pub type Pick = cc::Pick;

/// The custom-class builder's state (`this.custom`).
#[derive(Debug, Clone, PartialEq)]
pub struct Custom {
    pub class_name: String,
    pub hp: i64,
    /// The twelve buttons: 0-2 primary, 3-5 major, 6-11 minor.
    pub skills: Vec<Option<usize>>,
    /// In STAT_KEYS order.
    pub stats: [i64; 8],
    pub stat_pool: i64,
    pub stat_cursor: usize,
    /// merchants, peasants, scholars, nobility, underworld.
    pub reps: cc::Reps,
    pub rep_points: Option<i64>,
    pub advantages: Vec<Pick>,
    pub disadvantages: Vec<Pick>,
    pub advantage_adjust: i64,
    pub disadvantage_adjust: i64,
    pub pick_list: Option<Vec<&'static str>>,
    pub pick_primary: Option<String>,
    pub pick_items: Option<Vec<usize>>,
    pub sub: Option<Sub>,
    pub pick_slot: Option<usize>,
    pub pick_cursor: i64,
    pub pick_scroll: i64,
    pub boxed: Option<Vec<BoxRow>>,
    last_pick_click: Option<f64>,
}

/// The builder's open sub-window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub {
    SkillPick,
    Help,
    Rep,
    Advantage,
    Disadvantage,
}

impl Sub {
    pub fn key(self) -> &'static str {
        match self {
            Sub::SkillPick => "skillPick",
            Sub::Help => "help",
            Sub::Rep => "rep",
            Sub::Advantage => "advantage",
            Sub::Disadvantage => "disadvantage",
        }
    }
}

/// The rolled stats with their roll and pool (StatsRollout), STAT_KEYS order.
#[derive(Debug, Clone, PartialEq)]
struct SavedRoll {
    rolled: [f64; 8],
    working: [f64; 8],
    pool: f64,
}

/// `ChargenFlow`.
pub struct ChargenFlow<'a> {
    pub careers: Vec<Career>,
    rolls: Box<dyn FnMut() -> f64 + 'a>,
    pub state: State,
    pub name: String,
    pub female: bool,
    pub race_index: i64,
    pub face_index: i64,
    pub face_pick: i64,
    pub class_index: i64,
    pub class_list_index: i64,
    pub class_scroll: i64,
    /// `biogFor`: each class's biography (loadBiogs), None for a class with none.
    pub biogs: Vec<Option<Biog>>,
    pub biog_question_index: usize,
    pub biography_effects: Vec<String>,
    pub reflexes: i64,
    pub back_story: Vec<String>,
    pub rep_changes: Option<Vec<f64>>,
    pub biog_rep_box: Option<Vec<BoxRow>>,
    pub race_confirm: Option<Vec<BoxRow>>,
    pub class_confirm: Option<Vec<BoxRow>>,
    last_class_click: Option<f64>,
    last_class_row: Option<i64>,
    /// UI-CALM: a double click needs the same row twice.
    pub class_calm: bool,
    pub method_cursor: i64,
    pub bio_method_cursor: i64,
    pub custom: Option<Custom>,
    custom_career: Option<(u32, Value)>,
    question_career: Option<(u32, Value)>,
    minted: u32,
    pub custom_reps: Option<[i64; 5]>,
    pub is_custom: bool,
    /// TEXT.RSC 9000's questions and CLASSES.DAT (loadClassQuestionData).
    pub question_library: Vec<String>,
    pub classes_data: Option<Vec<u8>>,
    pub q_indices: Vec<usize>,
    pub q_answered: usize,
    pub q_weights: [u8; 3],
    pub q_class_index: i64,
    pub q_confirm: Option<Vec<BoxRow>>,
    pub q_anim_index: i64,
    q_anim_deadline: f64,
    q_anim_budget: f64,
    pub q_paint_blues: Option<[f64; 3]>,
    pub q_display: Option<cq::ShownQuestion>,
    pub q_label_y: f64,
    pub q_scroll_frame: i64,
    /// isOnlinePage(): online there is no biography.
    pub biography_off: bool,
    pub cursor: i64,
    pub stat_cursor: i64,
    pub skill_cursor: i64,
    pub sum_stat_pool: f64,
    pub sum_stat_cursor: i64,
    /// The spinner's row in each group.
    pub skill_sel: [i64; 3],
    pub rolled_stats: Option<[f64; 8]>,
    pub stats: Option<[f64; 8]>,
    pub stat_pool: f64,
    stats_career: Option<CareerId>,
    pub rolled_skills: Option<Vec<f64>>,
    pub skills: Option<Vec<f64>>,
    pub pools: [f64; 3],
    name_race_id: Option<u8>,
    name_gender: Option<bool>,
    pub pool_box: Option<Vec<BoxRow>>,
    pub skills_need_reroll: bool,
    saved_roll: Option<SavedRoll>,
    pub sum_name: String,
    pub sum_reflexes: i64,
    /// The race screen's back: the wizard is cancelled.
    pub cancelled: bool,
    pick_bar: Option<VerticalScrollBar>,
    /// PCAAO's `fixedStrengthDamageModifier` (on by default): the damage label's formula is (STR-50)/10, not /5.
    pub pcaao_fixed_strength: bool,
}

/// `freshCareer(career)`: a distinct copy (the JS re-reads the CFG; the arrays are copied).
pub fn fresh_career(career: Option<&Value>) -> Option<Value> {
    career.cloned()
}

/// `skillUp(working, pool)`.
pub fn skill_up(working: f64, pool: f64) -> (f64, f64) {
    if pool == 0.0 {
        (working, pool)
    } else {
        (working + 1.0, pool - 1.0)
    }
}

/// `skillDown(working, rolled, pool)`.
pub fn skill_down(working: f64, rolled: f64, pool: f64) -> (f64, f64) {
    if working == rolled {
        (working, pool)
    } else {
        (working - 1.0, pool + 1.0)
    }
}

fn text_box(host: &mut dyn FlowHost, id: u32) -> Vec<BoxRow> {
    host.describe_text(id).unwrap_or_else(|| vec![BoxRow::centred(format!("TEXT.RSC {id}"))])
}

impl<'a> ChargenFlow<'a> {
    /// `new ChargenFlow(careers, rolls)` with createChargenFlow's attachments (the biographies, the question data)
    /// and the page's online flag.
    pub fn new(careers: Vec<Career>, rolls: impl FnMut() -> f64 + 'a, online: bool) -> Self {
        ChargenFlow {
            careers,
            rolls: Box::new(rolls),
            state: State::Race,
            name: String::new(),
            female: false,
            race_index: 0,
            face_index: 0,
            face_pick: 0,
            class_index: 0,
            class_list_index: 0,
            class_scroll: 0,
            biogs: vec![],
            biog_question_index: 0,
            biography_effects: vec![],
            reflexes: REFLEXES_AVERAGE,
            back_story: vec![],
            rep_changes: None,
            biog_rep_box: None,
            race_confirm: None,
            class_confirm: None,
            last_class_click: None,
            last_class_row: None,
            class_calm: false,
            method_cursor: 0,
            bio_method_cursor: 0,
            custom: None,
            custom_career: None,
            question_career: None,
            minted: 0,
            custom_reps: None,
            is_custom: false,
            question_library: vec![],
            classes_data: None,
            q_indices: vec![],
            q_answered: 0,
            q_weights: [0; 3],
            q_class_index: NO_CLASS,
            q_confirm: None,
            q_anim_index: -1,
            q_anim_deadline: 0.0,
            q_anim_budget: 0.0,
            q_paint_blues: None,
            q_display: None,
            q_label_y: QSCROLL_TEXT_OFFSET,
            q_scroll_frame: 0,
            biography_off: online,
            cursor: 0,
            stat_cursor: 0,
            skill_cursor: 0,
            sum_stat_pool: 0.0,
            sum_stat_cursor: 0,
            skill_sel: [0; 3],
            rolled_stats: None,
            stats: None,
            stat_pool: 0.0,
            stats_career: None,
            rolled_skills: None,
            skills: None,
            pools: [0.0; 3],
            name_race_id: None,
            name_gender: None,
            pool_box: None,
            skills_need_reroll: false,
            saved_roll: None,
            sum_name: String::new(),
            sum_reflexes: 0,
            cancelled: false,
            pick_bar: None,
            pcaao_fixed_strength: true,
        }
    }

    fn roll(&mut self) -> f64 {
        (self.rolls)()
    }

    fn career_id(&self) -> Option<CareerId> {
        if let Some((n, _)) = &self.custom_career {
            Some(CareerId::Custom(*n))
        } else if let Some((n, _)) = &self.question_career {
            Some(CareerId::Question(*n))
        } else {
            self.stock(self.class_index).map(|_| CareerId::Stock(self.class_index))
        }
    }

    fn stock(&self, i: i64) -> Option<&Career> {
        usize::try_from(i).ok().and_then(|i| self.careers.get(i))
    }

    /// `get career`: the custom class, else the questions' class, else the stock class picked.
    pub fn career(&self) -> Option<&Value> {
        self.custom_career
            .as_ref()
            .map(|(_, c)| c)
            .or(self.question_career.as_ref().map(|(_, c)| c))
            .or_else(|| self.stock(self.class_index).map(|c| &c.career))
    }

    /// `get race`.
    pub fn race(&self) -> Option<&'static RaceTemplate> {
        usize::try_from(self.race_index).ok().and_then(|i| RACE_TEMPLATES.get(i))
    }

    fn race_t(&self) -> &'static RaceTemplate {
        self.race().expect("a race index the flow set")
    }

    fn mint(&mut self, c: Value) -> (u32, Value) {
        self.minted += 1;
        (self.minted, c)
    }

    fn biog(&self) -> Option<&Biog> {
        usize::try_from(self.class_index).ok().and_then(|i| self.biogs.get(i)).and_then(Option::as_ref)
    }

    fn has_biog_questions(&self) -> bool {
        self.biog().is_some_and(|b| !b.questions.is_empty())
    }

    fn enter_stats(&mut self, force: bool) {
        if !force && self.rolled_stats.is_some() && self.stats_career == self.career_id() {
            return;
        }
        let career = self.career().cloned().unwrap_or(Value::Null);
        let (stats, pool) = roll_stats(&career, &mut *self.rolls);
        self.rolled_stats = Some(stats);
        self.stats = Some(stats);
        self.stat_pool = pool;
        self.stats_career = self.career_id();
        self.stat_cursor = 0;
    }

    fn enter_skills(&mut self) {
        if !self.skills_need_reroll && self.rolled_skills.is_some() {
            return;
        }
        let first = self.rolled_skills.is_none();
        let career = self.career().cloned().unwrap_or(Value::Null);
        let skills = roll_skills(&career, &mut *self.rolls);
        self.rolled_skills = Some(skills.clone());
        self.skills = Some(skills);
        self.pools = [6.0; 3];
        if first {
            self.skill_cursor = 0;
            self.skill_sel = [0; 3];
        }
    }

    /// `skillRows()`: each group's skill ids.
    pub fn skill_rows(&self) -> [Vec<usize>; 3] {
        let c = self.career().cloned().unwrap_or(Value::Null);
        Group::ALL.map(|g| skill_ids(&c, g.key()))
    }

    fn skill_at(&self, cursor: i64) -> Option<(Group, usize, i64)> {
        let mut i = cursor;
        for (g, ids) in Group::ALL.into_iter().zip(self.skill_rows()) {
            if i < ids.len() as i64 {
                return usize::try_from(i).ok().map(|k| (g, ids[k], i));
            }
            i -= ids.len() as i64;
        }
        None
    }

    /// `derived()`: the bonus-stats window's seven labels.
    pub fn derived(&self) -> Option<[String; 7]> {
        let st = self.stats?;
        let sign = |n: f64| if n > 0.0 { format!("+{}", dfo_js::num_str(n)) } else { dfo_js::num_str(n) };
        let s = |k: &str| st[STAT_KEYS.iter().position(|x| *x == k).unwrap_or(0)];
        let bits = self
            .career()
            .and_then(|c| c.get("abilityFlagsAndSpellPointsBitfield"))
            .filter(|v| !v.is_null())
            .and_then(Value::as_f64)
            .unwrap_or(f64::from(0x1000));
        let mult = dfo_sheet::special::spell_point_multiplier(bits);
        Some([
            sign(if self.pcaao_fixed_strength {
                dfo_sheet::derived::pcaao_damage_modifier(s("strength"))
            } else {
                dfo_sheet::derived::damage_modifier(s("strength"))
            }),
            dfo_js::num_str(dfo_sheet::derived::max_encumbrance(s("strength"))),
            dfo_js::num_str(dfo_sheet::derived::spell_points_for(s("intelligence"), mult)),
            dfo_js::num_str(dfo_sheet::derived::magic_resist(s("willpower"))),
            sign(dfo_sheet::derived::to_hit_modifier(s("agility"))),
            sign(dfo_sheet::derived::hit_points_modifier(s("endurance"))),
            sign(dfo_sheet::derived::healing_rate_modifier(s("endurance"))),
        ])
    }

    /// `statTotal(stats)` of the working stats (CHAR1), and with the pool still to spend.
    pub fn stat_totals(&self) -> (f64, f64) {
        let now = self.stats.map_or(0.0, |s| s.iter().sum());
        (now, now + self.stat_pool_now())
    }

    fn scroll_to_class(&mut self) {
        let rows = CLASS_LIST_ROWS as i64;
        let max = (self.class_row_count() - rows).max(0);
        if self.class_list_index < self.class_scroll {
            self.class_scroll = self.class_list_index;
        } else if self.class_list_index >= self.class_scroll + rows {
            self.class_scroll = self.class_list_index - rows + 1;
        }
        self.class_scroll = self.class_scroll.min(max).max(0);
    }

    pub fn class_row_count(&self) -> i64 {
        self.careers.len() as i64 + 1
    }

    /// `classRowName(i)` before the localisation: the career's name, "Custom" past them.
    pub fn class_row_name(&self, i: usize) -> String {
        self.careers.get(i).and_then(|c| c.name.clone()).unwrap_or_else(|| "Custom".into())
    }

    fn leave_class(&mut self, host: &mut dyn FlowHost) {
        self.skills_need_reroll = true;
        if !self.biography_off && self.has_biog_questions() {
            self.enter_bio_method();
        } else {
            self.enter_name(host);
        }
    }

    fn enter_class_method(&mut self) {
        self.method_cursor = 0;
        self.state = State::ClassMethod;
    }

    fn enter_class_questions(&mut self, host: &mut dyn FlowHost) {
        if self.question_library.is_empty() || self.classes_data.is_none() {
            self.state = State::Class;
            return;
        }
        let n = self.question_library.len();
        self.q_indices = cq::pick_question_indices(n, &mut *self.rolls);
        self.q_answered = 0;
        self.q_weights = [0; 3];
        self.q_class_index = NO_CLASS;
        self.q_confirm = None;
        self.stop_question_anim(host);
        self.q_paint_blues = None;
        self.display_class_question(host);
        self.state = State::ClassQuestions;
    }

    fn display_class_question(&mut self, host: &mut dyn FlowHost) {
        let text = &self.question_library[self.q_indices[self.q_answered]];
        let mut q = cq::display_question(text);
        q.lines = q.lines.iter().map(|l| host.grammar(l)).collect();
        self.q_display = Some(q);
        self.q_label_y = QSCROLL_TEXT_OFFSET;
        self.q_scroll_frame = 0;
    }

    /// `scrollQuestion(dir)`: one pixel of the parchment.
    pub fn scroll_question(&mut self, dir: i64) {
        let label_h = self.q_display.as_ref().map_or(0, |q| q.lines.len()) as f64 * QUESTION_ROW_H;
        if dir > 0 && self.q_label_y + label_h > QSCROLL_H - QSCROLL_TEXT_OFFSET {
            self.q_scroll_frame = (self.q_scroll_frame + 1) % QSCROLL_FRAMES;
            self.q_label_y -= 1.0;
        } else if dir < 0 && self.q_label_y < QSCROLL_TEXT_OFFSET {
            self.q_scroll_frame =
                if self.q_scroll_frame - 1 < 0 { QSCROLL_FRAMES - 1 } else { self.q_scroll_frame - 1 };
            self.q_label_y += 1.0;
        }
    }

    /// `scrollQuestionRow(dir)`: a row's worth of pixels.
    pub fn scroll_question_row(&mut self, dir: i64) {
        for _ in 0..QUESTION_ROW_H as usize {
            self.scroll_question(dir);
        }
    }

    /// `get done`.
    pub fn done(&self) -> bool {
        self.state == State::Done
    }

    /// `wheel(dir)`.
    pub fn wheel(&mut self, dir: i64) {
        if self.done() || dir == 0 {
            return;
        }
        if self.state == State::ClassQuestions && self.q_confirm.is_none() {
            self.scroll_question_row(dir);
        }
    }

    fn stop_question_anim(&mut self, host: &mut dyn FlowHost) {
        if self.q_anim_index >= 0 {
            host.anim_stop();
        }
        self.q_anim_index = -1;
    }

    fn cel_anim_end(&mut self, host: &mut dyn FlowHost) {
        self.stop_question_anim(host);
        self.q_paint_blues = Some(self.constellation_blues());
        if self.q_answered == cq::QUESTION_COUNT {
            self.end_class_questions(host);
        } else {
            self.display_class_question(host);
        }
    }

    /// `tick(dt)`: the constellation animation's clock, and its budget's release.
    pub fn tick(&mut self, dt: f64, host: &mut dyn FlowHost) {
        if self.q_anim_index < 0 {
            return;
        }
        if self.state != State::ClassQuestions || self.q_confirm.is_some() {
            self.stop_question_anim(host);
            return;
        }
        if !host.anim_tick(dt) {
            self.cel_anim_end(host);
            return;
        }
        self.q_anim_budget -= if dt > 0.0 { dt } else { 0.0 };
        if self.q_anim_budget <= 0.0 {
            self.cel_anim_end(host);
        }
    }

    /// `answerClassQuestion(choice)`: the answer's weight, and on the tenth the class CLASSES.DAT names.
    pub fn answer_class_question(&mut self, choice: usize, host: &mut dyn FlowHost) -> bool {
        if self.state != State::ClassQuestions || self.q_confirm.is_some() || self.q_answered == cq::QUESTION_COUNT {
            return false;
        }
        if self.q_anim_index >= 0 {
            if host.now() < self.q_anim_deadline {
                return false;
            }
            self.cel_anim_end(host);
            if self.q_confirm.is_some() || self.q_answered == cq::QUESTION_COUNT || self.state != State::ClassQuestions
            {
                return false;
            }
        }
        let w = cq::answer_weight_index(self.q_indices[self.q_answered], choice).unwrap_or(0) as usize;
        self.q_weights[w] = self.q_weights[w].wrapping_add(1);
        if self.q_answered == cq::QUESTION_COUNT - 1 {
            let data = self.classes_data.as_deref().unwrap_or(&[]);
            self.q_class_index = cq::resolve_class_index(data, self.q_weights).map_or(NO_CLASS, i64::from);
        }
        self.q_answered += 1;
        let secs = host.anim_start(w);
        if secs > 0.0 {
            self.q_anim_index = w as i64;
            let budget = (secs * 2000.0).max(QANIM_STUCK_MIN_MS) + QANIM_STUCK_PAD_MS;
            self.q_anim_deadline = host.now() + budget;
            self.q_anim_budget = budget / 1000.0;
        } else {
            self.cel_anim_end(host);
        }
        true
    }

    fn end_class_questions(&mut self, host: &mut dyn FlowHost) {
        self.stop_question_anim(host);
        if self.q_class_index == NO_CLASS {
            self.state = State::Class;
            return;
        }
        self.q_confirm = host.describe_class(self.q_class_index as usize);
        if self.q_confirm.is_none() {
            self.accept_question_class(host);
        }
    }

    fn accept_question_class(&mut self, host: &mut dyn FlowHost) {
        self.stop_question_anim(host);
        self.q_confirm = None;
        let fresh = fresh_career(self.stock(self.q_class_index).map(|c| &c.career));
        let minted = fresh.map(|c| self.mint(c));
        self.adopt_career(self.q_class_index, minted, host);
    }

    fn cancel_question_class(&mut self, host: &mut dyn FlowHost) {
        self.stop_question_anim(host);
        self.q_confirm = None;
        self.q_class_index = NO_CLASS;
        self.state = State::Class;
    }

    fn accept_standard_class(&mut self, host: &mut dyn FlowHost) {
        self.adopt_career(self.class_list_index, None, host);
    }

    fn adopt_career(&mut self, class_index: i64, career: Option<(u32, Value)>, host: &mut dyn FlowHost) {
        self.class_index = class_index;
        self.custom_career = None;
        self.question_career = career;
        self.leave_class(host);
    }

    fn enter_custom_class(&mut self) {
        self.custom = Some(Custom {
            class_name: String::new(),
            hp: cc::HP_DEFAULT as i64,
            skills: vec![None; 12],
            stats: [cc::STAT_DEFAULT; 8],
            stat_pool: 0,
            stat_cursor: 0,
            reps: [0; 5],
            rep_points: None,
            advantages: vec![],
            disadvantages: vec![],
            advantage_adjust: 0,
            disadvantage_adjust: 0,
            pick_list: None,
            pick_primary: None,
            pick_items: None,
            sub: None,
            pick_slot: None,
            pick_cursor: 0,
            pick_scroll: 0,
            boxed: None,
            last_pick_click: None,
        });
        self.state = State::CustomClass;
    }

    /// `customDifficulty()`.
    pub fn custom_difficulty(&self) -> f64 {
        let c = self.custom.as_ref();
        cc::difficulty_points(
            c.map_or(cc::HP_DEFAULT, |c| c.hp as f64),
            c.map_or(0, |c| c.advantage_adjust) as f64,
            c.map_or(0, |c| c.disadvantage_adjust) as f64,
        )
    }

    fn custom_spend_stat(&mut self, delta: i64) {
        let Some(c) = self.custom.as_mut() else { return };
        let s = &mut c.stats[c.stat_cursor];
        if delta > 0 && *s < cc::FREE_EDIT_MAX {
            *s += 1;
            c.stat_pool -= 1;
        } else if delta < 0 && *s > cc::FREE_EDIT_MIN {
            *s -= 1;
            c.stat_pool += 1;
        }
    }

    fn custom_reset_bonus_pool(&mut self) {
        if let Some(c) = self.custom.as_mut() {
            c.stat_pool = 0;
            c.stat_cursor = 0;
        }
    }

    fn custom_hp(&mut self, delta: i64) {
        if let Some(c) = self.custom.as_mut() {
            c.hp = (c.hp + delta).clamp(dfo_sheet::level::HP_MIN as i64, dfo_sheet::level::HP_MAX as i64);
        }
    }

    fn custom_open_skill_pick(&mut self, slot: usize) {
        if let Some(c) = self.custom.as_mut() {
            c.sub = Some(Sub::SkillPick);
            c.pick_slot = Some(slot);
            c.pick_items = Some(cc::available_skills(&c.skills));
            c.pick_cursor = 0;
            c.pick_scroll = 0;
        }
    }

    fn custom_pick_skill(&mut self, index: i64) {
        let Some(c) = self.custom.as_mut() else { return };
        let Some(id) = usize::try_from(index).ok().and_then(|i| c.pick_items.as_ref()?.get(i).copied()) else {
            return;
        };
        if let Some(slot) = c.pick_slot.and_then(|s| c.skills.get_mut(s)) {
            *slot = Some(id);
        }
        c.sub = None;
    }

    /// `customExit()`: the builder's refusals (no name, an empty skill, points unspent, a difficulty out of range),
    /// else the built career, its picks folded on, the class it is nearest and the reputations.
    pub fn custom_exit(&mut self, host: &mut dyn FlowHost) {
        let dp = self.custom_difficulty();
        let Some(c) = self.custom.as_ref() else { return };
        let refusal = if c.class_name.is_empty() {
            Some(301)
        } else if c.skills.iter().any(Option::is_none) {
            Some(300)
        } else if c.stat_pool != 0 {
            Some(302)
        } else if !(cc::DIFFICULTY_MIN..=cc::DIFFICULTY_MAX).contains(&dp) {
            Some(306)
        } else {
            None
        };
        if let Some(id) = refusal {
            let rows = text_box(host, id);
            if let Some(c) = self.custom.as_mut() {
                c.boxed = Some(rows);
            }
            return;
        }
        let stats = c.stats.map(|s| s as f64);
        let mut career = cc::build_custom_career(&c.class_name, c.hp as f64, &c.skills, &stats, Some(dp));
        let picks: Vec<(String, String)> =
            c.advantages.iter().chain(&c.disadvantages).map(|p| (p.primary.clone(), p.secondary.clone())).collect();
        parse_career_data(&mut career, &picks);
        let custom: Vec<Option<i64>> = c.skills.iter().map(|s| s.map(|s| s as i64)).collect();
        let reps = [c.reps[1], c.reps[0], c.reps[2], c.reps[3], c.reps[4]];
        let lists: Vec<Vec<i64>> = self
            .careers
            .iter()
            .map(|k| {
                ["primarySkills", "majorSkills", "minorSkills"]
                    .iter()
                    .flat_map(|g| skill_ids(&k.career, g))
                    .map(|s| s as i64)
                    .collect()
            })
            .collect();
        self.custom_career = Some(self.mint(career));
        self.class_index = cc::class_affinity_index(&custom, &lists) as i64;
        self.custom_reps = Some(reps);
        self.leave_class(host);
    }

    fn open_special_adv(&mut self, which: Sub) {
        if let Some(c) = self.custom.as_mut() {
            c.sub = Some(which);
            c.pick_list = None;
            c.pick_primary = None;
            c.pick_cursor = 0;
            c.pick_scroll = 0;
        }
    }

    fn adv_lists(c: &mut Custom) -> (&mut Vec<Pick>, &Vec<Pick>) {
        if c.sub == Some(Sub::Advantage) {
            (&mut c.advantages, &c.disadvantages)
        } else {
            (&mut c.disadvantages, &c.advantages)
        }
    }

    fn adv_add(&mut self) {
        let Some(c) = self.custom.as_mut() else { return };
        if Self::adv_lists(c).0.len() >= cc::MAX_ITEMS {
            return;
        }
        let keys: &[&'static str] =
            if c.sub == Some(Sub::Advantage) { &cc::ADVANTAGE_KEYS } else { &cc::DISADVANTAGE_KEYS };
        c.pick_list = Some(keys.to_vec());
        c.pick_primary = None;
        c.pick_cursor = 0;
        c.pick_scroll = 0;
    }

    fn adv_push(c: &mut Custom, item: Pick) {
        let (list, other) = Self::adv_lists(c);
        if cc::cannot_add(&item, list, other) {
            return;
        }
        list.push(item);
        Self::adv_update_adjust(c);
    }

    fn adv_pick(&mut self, index: i64) {
        let Some(c) = self.custom.as_mut() else { return };
        let Some(key) = usize::try_from(index).ok().and_then(|i| c.pick_list.as_ref()?.get(i).copied()) else {
            return;
        };
        let Some(primary) = c.pick_primary.take() else {
            if cc::ONLY_ONE_KEYS.contains(&key) && Self::adv_lists(c).0.iter().any(|s| s.primary == key) {
                c.pick_list = None;
                return;
            }
            let Some(secondary) = cc::secondary_list_for(key) else {
                let item =
                    Pick { primary: key.into(), secondary: String::new(), difficulty: cc::adv_dis_adjustment(key, "") };
                c.pick_list = None;
                Self::adv_push(c, item);
                return;
            };
            c.pick_primary = Some(key.into());
            c.pick_list = Some(secondary.to_vec());
            c.pick_cursor = 0;
            c.pick_scroll = 0;
            return;
        };
        let item = Pick { difficulty: cc::adv_dis_adjustment(&primary, key), primary, secondary: key.into() };
        c.pick_list = None;
        Self::adv_push(c, item);
    }

    fn adv_cancel_pick(&mut self) {
        if let Some(c) = self.custom.as_mut() {
            c.pick_list = None;
            c.pick_primary = None;
        }
    }

    fn adv_remove(&mut self, index: i64) {
        let Some(c) = self.custom.as_mut() else { return };
        let list = Self::adv_lists(c).0;
        if index < 0 || index as usize >= list.len() {
            return;
        }
        list.remove(index as usize);
        Self::adv_update_adjust(c);
    }

    fn adv_update_adjust(c: &mut Custom) {
        if c.sub == Some(Sub::Advantage) {
            c.advantage_adjust = cc::total_adjust(&c.advantages);
        } else {
            c.disadvantage_adjust = cc::total_adjust(&c.disadvantages);
        }
    }

    /// `customImport(input)`: a class document loaded into the open builder. Ok carries the skipped lines.
    pub fn custom_import(&mut self, input: &Value) -> Result<Vec<Value>, String> {
        let Some(c) = self.custom.as_mut() else { return Err("Open the class builder first.".into()) };
        let (v, skipped) = cc::parse_custom_class_doc(input)?;
        c.class_name = v.name.chars().take(NAME_MAX_CHARACTERS).collect();
        c.hp = v.hp as i64;
        c.skills = v.skills.clone();
        c.stats = v.stats.map(|s| s as i64);
        c.stat_pool = cc::STAT_DEFAULT * 8 - c.stats.iter().sum::<i64>();
        c.stat_cursor = 0;
        c.reps = v.reps;
        c.rep_points = Some(cc::rep_points_to_distribute(&c.reps));
        c.advantages = v.advantages.clone();
        c.disadvantages = v.disadvantages.clone();
        c.advantage_adjust = cc::total_adjust(&c.advantages);
        c.disadvantage_adjust = cc::total_adjust(&c.disadvantages);
        c.sub = None;
        c.pick_list = None;
        c.pick_primary = None;
        c.pick_slot = None;
        c.boxed = None;
        Ok(skipped)
    }

    fn adv_exit(&mut self) {
        if let Some(c) = self.custom.as_mut() {
            c.sub = None;
            c.pick_list = None;
            c.pick_primary = None;
        }
    }

    fn custom_rep_exit(&mut self, host: &mut dyn FlowHost) {
        let Some(c) = self.custom.as_mut() else { return };
        if c.rep_points.unwrap_or(0) != 0 {
            c.boxed = Some(host.describe_text(303).unwrap_or_else(|| vec![BoxRow::centred("TEXT.RSC 303")]));
            return;
        }
        c.sub = None;
    }

    fn pick_count(&self) -> i64 {
        let Some(c) = self.custom.as_ref() else { return 0 };
        if let Some(l) = &c.pick_list {
            l.len() as i64
        } else if c.sub == Some(Sub::Help) {
            cc::HELP_TOPICS.len() as i64
        } else {
            c.pick_items.as_ref().map_or(0, |p| p.len() as i64)
        }
    }

    fn click_pick_row(&mut self, idx: i64, now: f64, host: &mut dyn FlowHost) -> bool {
        let n = self.pick_count();
        let Some(c) = self.custom.as_mut() else { return false };
        let was_double = c.last_pick_click.is_some_and(|t| now - t < DOUBLE_CLICK_DELAY_MS);
        c.pick_cursor = idx;
        self.scroll_pick(n);
        let c = self.custom.as_mut().expect("the builder");
        c.last_pick_click = Some(now);
        if !was_double {
            return true;
        }
        c.last_pick_click = None;
        self.use_pick_row(idx, host);
        true
    }

    fn use_pick_row(&mut self, idx: i64, host: &mut dyn FlowHost) {
        let Some(c) = self.custom.as_ref() else { return };
        if c.pick_list.is_some() {
            self.adv_pick(idx);
        } else if c.sub == Some(Sub::SkillPick) {
            self.custom_pick_skill(idx);
        } else if c.sub == Some(Sub::Help) {
            if let Some(t) = usize::try_from(idx).ok().and_then(|i| cc::HELP_TOPICS.get(i)) {
                let rows = text_box(host, t.2);
                let c = self.custom.as_mut().expect("the builder");
                c.sub = None;
                c.boxed = Some(rows);
            }
        }
    }

    fn pick_rows(&self) -> i64 {
        if self.custom.as_ref().is_some_and(|c| c.pick_list.is_some()) {
            ADV_PICKER_ITEM_COUNT as i64
        } else {
            CLASS_LIST_ROWS as i64
        }
    }

    /// `_openPickList()`: the list the picker's bar drives (total, rows, its scroll), None when none is open.
    fn open_pick_list(&self) -> Option<(i64, i64, i64)> {
        if self.state == State::Class {
            return self.class_confirm.is_none().then_some((
                self.class_row_count(),
                CLASS_LIST_ROWS as i64,
                self.class_scroll,
            ));
        }
        let c = self.custom.as_ref().filter(|c| self.state == State::CustomClass && c.boxed.is_none())?;
        let open = matches!(c.sub, Some(Sub::SkillPick | Sub::Help))
            || (matches!(c.sub, Some(Sub::Advantage | Sub::Disadvantage)) && c.pick_list.is_some());
        open.then_some((self.pick_count(), self.pick_rows(), c.pick_scroll))
    }

    fn set_pick_scroll(&mut self, v: i64) {
        if self.state == State::Class {
            self.class_scroll = v;
        } else if let Some(c) = self.custom.as_mut() {
            c.pick_scroll = v;
        }
    }

    /// `syncPickBar()`: the bar takes the open list's size and scroll (or drives it while dragged).
    pub fn sync_pick_bar(&mut self) -> bool {
        let p = self.open_pick_list();
        let bar = self.pick_bar.get_or_insert_with(|| VerticalScrollBar::new(PICK_SCROLL_RECT));
        let Some((total, rows, index)) = p else {
            bar.dragging = false;
            return false;
        };
        bar.total = total;
        bar.display = rows;
        if bar.dragging {
            let s = bar.scroll;
            self.set_pick_scroll(s);
        } else {
            bar.set_scroll(index);
        }
        true
    }

    fn press_pick_bar(&mut self, vx: f64, vy: f64) -> bool {
        if !self.sync_pick_bar() {
            return false;
        }
        let bar = self.pick_bar.as_mut().expect("synced");
        bar.press(vx, vy);
        let s = bar.scroll;
        self.set_pick_scroll(s);
        true
    }

    /// `hover(vx, vy, e)`: a held left button drags the picker's thumb.
    pub fn hover(&mut self, _vx: f64, vy: f64, held: bool) {
        if !self.sync_pick_bar() {
            return;
        }
        let bar = self.pick_bar.as_mut().expect("synced");
        if vy >= 0.0 && bar.update(held, vy) {
            let s = bar.scroll;
            self.set_pick_scroll(s);
        }
    }

    /// The picker's bar once a press or a hover has made it: its scroll and whether its thumb is dragged.
    pub fn pick_bar_state(&self) -> Option<(i64, bool)> {
        self.pick_bar.as_ref().map(|b| (b.scroll, b.dragging))
    }

    /// `releasePickBar()`.
    pub fn release_pick_bar(&mut self) {
        if let Some(b) = self.pick_bar.as_mut() {
            b.dragging = false;
        }
    }

    fn scroll_pick(&mut self, n: i64) {
        let rows = self.pick_rows();
        let Some(c) = self.custom.as_mut() else { return };
        let max = (n - rows).max(0);
        if c.pick_cursor < c.pick_scroll {
            c.pick_scroll = c.pick_cursor;
        } else if c.pick_cursor >= c.pick_scroll + rows {
            c.pick_scroll = c.pick_cursor - rows + 1;
        }
        c.pick_scroll = c.pick_scroll.min(max).max(0);
    }

    fn scroll_pick_items(&mut self) {
        let n = self.custom.as_ref().and_then(|c| c.pick_items.as_ref()).map_or(0, |p| p.len() as i64);
        self.scroll_pick(n);
    }

    /// `constellationBlues()`.
    pub fn constellation_blues(&self) -> [f64; 3] {
        self.q_weights.map(|w| 8.0 + 24.0 * f64::from(w))
    }

    fn enter_biography(&mut self) {
        self.reset_biography();
        self.state = State::Biography;
    }

    fn reset_biography(&mut self) {
        self.biog_question_index = 0;
        self.cursor = 0;
        self.biography_effects.clear();
        self.back_story.clear();
        self.rep_changes = None;
        self.biog_rep_box = None;
    }

    fn enter_bio_method(&mut self) {
        self.skills_need_reroll = true;
        self.bio_method_cursor = 0;
        self.state = State::BioMethod;
    }

    fn auto_biography(&mut self, host: &mut dyn FlowHost) {
        let Some(b) = self.biog().filter(|b| !b.questions.is_empty()).cloned() else {
            self.enter_name(host);
            return;
        };
        self.reset_biography();
        for (i, q) in b.questions.iter().enumerate() {
            let index = (self.roll() * q.answers.len() as f64).floor() as usize;
            for e in &q.answers[index].effects {
                self.biography_effects.push(dfo_sysa::biography::tag_effect(e, i as f64));
            }
        }
        self.finish_biography(host);
    }

    fn finish_biography(&mut self, host: &mut dyn FlowHost) {
        let id = self.biog().map_or(0, |b| b.backstory_id);
        let seed = host.seed_random();
        self.back_story = host.build_backstory(id, &self.biography_effects, self.race_t(), seed);
        let changed = dfo_sysa::biography::digest_rep_changes(&self.biography_effects, 5);
        self.biog_rep_box = host.rep_box_rows(&changed);
        self.rep_changes = Some(changed);
        if self.biog_rep_box.as_ref().is_none_or(Vec::is_empty) {
            self.enter_name(host);
        }
    }

    fn enter_name(&mut self, host: &mut dyn FlowHost) {
        let race_id = self.race_t().id;
        if self.name_race_id.is_some_and(|r| r != race_id) || self.name_gender.is_some_and(|g| g != self.female) {
            self.name.clear();
        }
        self.name_race_id = Some(race_id);
        self.name_gender = Some(self.female);
        let seed = host.seed_random();
        host.srand(seed);
        self.state = State::Name;
    }

    fn enter_face(&mut self) {
        self.face_pick = 0;
        self.state = State::Face;
    }

    fn enter_race(&mut self) {
        self.race_confirm = None;
        self.state = State::Race;
    }

    fn enter_biography_back(&mut self) {
        if self.biography_off || !self.has_biog_questions() {
            return;
        }
        self.enter_bio_method();
    }

    /// `skillBonuses()`: what the biography adds to each skill, None with no effects.
    pub fn skill_bonuses(&self) -> Option<Vec<f64>> {
        (!self.biography_effects.is_empty())
            .then(|| dfo_sysa::biography::biography_skill_bonuses(&self.biography_effects))
    }

    /// `biogQuestion()`.
    pub fn biog_question(&self) -> Option<&dfo_assets::bio::BiogQuestion> {
        self.biog()?.questions.get(self.biog_question_index)
    }

    fn answer_biography(&mut self, answer: usize, host: &mut dyn FlowHost) -> bool {
        let Some(q) = self.biog_question() else { return false };
        let Some(a) = q.answers.get(answer) else { return false };
        let tagged: Vec<String> =
            a.effects.iter().map(|e| dfo_sysa::biography::tag_effect(e, self.biog_question_index as f64)).collect();
        self.biography_effects.extend(tagged);
        let total = self.biog().map_or(0, |b| b.questions.len());
        if self.biog_question_index + 1 < total {
            self.biog_question_index += 1;
            self.cursor = 0;
        } else {
            self.finish_biography(host);
        }
        true
    }

    fn stat_pool_now(&self) -> f64 {
        if self.state == State::Summary {
            self.sum_stat_pool
        } else {
            self.stat_pool
        }
    }

    fn set_stat_pool(&mut self, v: f64) {
        if self.state == State::Summary {
            self.sum_stat_pool = v;
        } else {
            self.stat_pool = v;
        }
    }

    fn stat_cursor_now(&self) -> i64 {
        if self.state == State::Summary {
            self.sum_stat_cursor
        } else {
            self.stat_cursor
        }
    }

    fn set_stat_cursor(&mut self, v: i64) {
        if self.state == State::Summary {
            self.sum_stat_cursor = v;
        } else {
            self.stat_cursor = v;
        }
    }

    fn spend_stat(&mut self, delta: i64) {
        let Ok(k) = usize::try_from(self.stat_cursor_now()) else { return };
        let pool = self.stat_pool_now();
        let (Some(stats), Some(rolled)) = (self.stats.as_mut(), self.rolled_stats) else { return };
        let Some(s) = stats.get_mut(k) else { return };
        let (w, p) = if delta > 0 {
            dfo_sheet::spread::stat_up(*s, pool)
        } else {
            dfo_sheet::spread::stat_down(*s, rolled[k], pool)
        };
        *s = w;
        self.set_stat_pool(p);
    }

    fn sync_skill_sel(&mut self) {
        if let Some((g, _, i)) = self.skill_at(self.skill_cursor) {
            self.skill_sel[g.index()] = i;
        }
    }

    fn spend_skill(&mut self, delta: i64, group: Option<Group>) {
        let at = match group {
            Some(g) => {
                let ids = &self.skill_rows()[g.index()];
                usize::try_from(self.skill_sel[g.index()]).ok().and_then(|i| ids.get(i).copied()).map(|id| (g, id))
            }
            None => self.skill_at(self.skill_cursor).map(|(g, id, _)| (g, id)),
        };
        let Some((g, id)) = at else { return };
        let pool = self.pools[g.index()];
        let (Some(skills), Some(rolled)) = (self.skills.as_mut(), self.rolled_skills.as_ref()) else { return };
        let Some(s) = skills.get_mut(id) else { return };
        let (w, p) = if delta > 0 { skill_up(*s, pool) } else { skill_down(*s, rolled[id], pool) };
        *s = w;
        self.pools[g.index()] = p;
    }

    fn enter_summary(&mut self) {
        self.sum_stat_cursor = 0;
        self.sum_stat_pool = 0.0;
        self.pools = [0.0; 3];
        self.pool_box = None;
        self.sum_name = self.name.clone();
        self.sum_reflexes = self.reflexes;
        self.state = State::Summary;
    }

    fn confirm_summary(&mut self, host: &mut dyn FlowHost) {
        if self.sum_stat_pool > 0.0 || self.pools.iter().any(|p| *p > 0.0) {
            self.pool_box = Some(host.bonus_points_rows());
            return;
        }
        self.name = self.sum_name.clone();
        self.reflexes = self.sum_reflexes;
        self.state = State::Done;
    }

    fn restart_summary(&mut self) {
        self.pool_box = None;
        self.enter_race();
    }

    fn reroll(&mut self) {
        if self.state == State::Stats {
            self.enter_stats(true);
        }
    }

    fn save_roll(&mut self) {
        if let (Some(rolled), Some(working)) = (self.rolled_stats, self.stats) {
            self.saved_roll = Some(SavedRoll { rolled, working, pool: self.stat_pool });
        }
    }

    fn load_roll(&mut self) {
        let Some(r) = self.saved_roll.clone() else { return };
        self.rolled_stats = Some(r.rolled);
        self.stats = Some(r.working);
        self.stat_pool = r.pool;
        self.stat_cursor = 0;
    }

    fn type_into(s: &mut String, a: &Action) -> bool {
        match a {
            Action::Char(c) if s.encode_utf16().count() < NAME_MAX_CHARACTERS => s.push_str(c),
            Action::Backspace => {
                s.pop();
            }
            _ => return false,
        }
        true
    }

    /// `input(action)`: a key on the current screen.
    pub fn input(&mut self, a: &Action, host: &mut dyn FlowHost) {
        use Action as A;
        match self.state {
            State::Name => {
                if matches!(a, A::Char(_) | A::Backspace) {
                    Self::type_into(&mut self.name, a);
                } else if *a == A::Confirm && !self.name.is_empty() {
                    self.enter_face();
                } else if *a == A::Back {
                    self.enter_biography_back();
                }
            }
            State::Race => {
                if self.race_confirm.is_some() {
                    if a.hot('Y') {
                        self.apply(&Hit::ConfirmRace, host);
                    } else if a.hot('N') || *a == A::Back {
                        self.race_confirm = None;
                    }
                    return;
                }
                let n = RACE_TEMPLATES.len() as i64;
                match a {
                    A::Up => self.race_index = (self.race_index + n - 1) % n,
                    A::Down => self.race_index = (self.race_index + 1) % n,
                    A::Confirm => {
                        let rows = host.describe_race(self.race_t());
                        if rows.is_empty() {
                            self.state = State::Gender;
                        } else {
                            self.race_confirm = Some(rows);
                        }
                    }
                    A::Back => self.cancelled = true,
                    _ => {}
                }
            }
            State::Gender => {
                if a.hot('M') {
                    self.apply(&Hit::SetGender(false), host);
                } else if a.hot('F') {
                    self.apply(&Hit::SetGender(true), host);
                } else if matches!(a, A::Up | A::Down) {
                    self.female = !self.female;
                } else if *a == A::Back {
                    self.state = State::Race;
                }
            }
            State::ClassMethod => match a {
                A::Up | A::Down => self.method_cursor = if self.method_cursor == 0 { 1 } else { 0 },
                A::Confirm if self.method_cursor == 1 => self.enter_class_questions(host),
                A::Confirm | A::Back => self.state = State::Class,
                _ => {}
            },
            State::ClassQuestions => {
                if self.q_confirm.is_some() {
                    if a.hot('Y') {
                        self.accept_question_class(host);
                    } else if a.hot('N') || matches!(a, A::Confirm | A::Back) {
                        self.cancel_question_class(host);
                    }
                    return;
                }
                match a {
                    A::Char(c) if matches!(c.as_str(), "a" | "A") => {
                        self.answer_class_question(0, host);
                    }
                    A::Char(c) if matches!(c.as_str(), "b" | "B") => {
                        self.answer_class_question(1, host);
                    }
                    A::Char(c) if matches!(c.as_str(), "c" | "C") => {
                        self.answer_class_question(2, host);
                    }
                    A::Down => self.scroll_question_row(1),
                    A::Up => self.scroll_question_row(-1),
                    A::Back => {
                        self.stop_question_anim(host);
                        self.state = State::Class;
                    }
                    _ => {}
                }
            }
            State::Face => {
                let n = FACES_PER_RACE as i64;
                match a {
                    A::Up => self.face_pick = (self.face_pick + n - 1) % n,
                    A::Down => self.face_pick = (self.face_pick + 1) % n,
                    A::Confirm => {
                        self.face_index = self.face_pick;
                        self.state = State::Stats;
                        self.enter_stats(false);
                    }
                    A::Back => self.enter_name(host),
                    _ => {}
                }
            }
            State::Class => {
                if self.class_confirm.is_some() {
                    if a.hot('Y') {
                        self.class_confirm = None;
                        self.accept_standard_class(host);
                    } else if a.hot('N') || *a == A::Back {
                        self.class_confirm = None;
                    }
                    return;
                }
                match a {
                    A::Up => {
                        self.class_list_index = (self.class_list_index - 1).max(0);
                        self.scroll_to_class();
                    }
                    A::Down => {
                        self.class_list_index = (self.class_list_index + 1).min(self.class_row_count() - 1);
                        self.scroll_to_class();
                    }
                    A::Confirm => self.use_class(host),
                    A::Back => self.enter_race(),
                    _ => {}
                }
            }
            State::CustomClass => self.input_custom(a, host),
            State::BioMethod => {
                if self.biog_rep_box.take().is_some() {
                    self.enter_name(host);
                    return;
                }
                match a {
                    A::Up | A::Down => self.bio_method_cursor = if self.bio_method_cursor == 0 { 1 } else { 0 },
                    A::Confirm if self.bio_method_cursor == 1 => self.enter_biography(),
                    A::Confirm => self.auto_biography(host),
                    A::Back => self.state = State::Class,
                    _ => {}
                }
            }
            State::Biography => {
                let n = self.biog_question().map(|q| q.answers.len() as i64);
                if n.is_none() && self.biog_rep_box.is_none() {
                    self.enter_name(host);
                    return;
                }
                if self.biog_rep_box.take().is_some() {
                    self.enter_name(host);
                    return;
                }
                let n = n.unwrap_or(0);
                if n == 0 {
                    return;
                }
                match a {
                    A::Up => self.cursor = (self.cursor + n - 1) % n,
                    A::Down => self.cursor = (self.cursor + 1) % n,
                    A::Confirm => {
                        self.answer_biography(self.cursor as usize, host);
                    }
                    A::Back => self.enter_bio_method(),
                    _ => {}
                }
            }
            State::Stats => {
                if self.pool_box.take().is_some() {
                    return;
                }
                match a {
                    A::Up => self.stat_cursor = (self.stat_cursor + 7) % 8,
                    A::Down => self.stat_cursor = (self.stat_cursor + 1) % 8,
                    A::Plus => self.spend_stat(1),
                    A::Minus => self.spend_stat(-1),
                    A::Char(c) if c == "-" => self.spend_stat(-1),
                    A::Reroll => self.reroll(),
                    A::Char(c) if c == "r" || c == "R" => self.reroll(),
                    A::Confirm => {
                        if self.stat_pool > 0.0 {
                            self.pool_box = Some(host.bonus_points_rows());
                        } else {
                            self.state = State::Skills;
                            self.enter_skills();
                        }
                    }
                    A::Back => self.enter_face(),
                    _ => {}
                }
            }
            State::Reflexes => match a {
                A::Up => self.reflexes = (self.reflexes - 1).max(0),
                A::Down => self.reflexes = (self.reflexes + 1).min(REFLEX_COUNT as i64 - 1),
                A::Confirm => self.enter_summary(),
                A::Back => self.state = State::Skills,
                _ => {}
            },
            State::Summary => {
                if self.pool_box.take().is_some() {
                    return;
                }
                if matches!(a, A::Char(_) | A::Backspace) {
                    Self::type_into(&mut self.sum_name, a);
                } else if *a == A::Confirm {
                    self.confirm_summary(host);
                } else if *a == A::Back {
                    self.state = State::Reflexes;
                }
            }
            State::Skills => {
                if self.pool_box.take().is_some() {
                    return;
                }
                let total: i64 = self.skill_rows().iter().map(|g| g.len() as i64).sum();
                if total == 0 {
                    return;
                }
                match a {
                    A::Up => {
                        self.skill_cursor = (self.skill_cursor + total - 1) % total;
                        self.sync_skill_sel();
                    }
                    A::Down => {
                        self.skill_cursor = (self.skill_cursor + 1) % total;
                        self.sync_skill_sel();
                    }
                    A::Plus => self.spend_skill(1, None),
                    A::Minus => self.spend_skill(-1, None),
                    A::Char(c) if c == "-" => self.spend_skill(-1, None),
                    A::Confirm => {
                        if self.pools.iter().any(|p| *p > 0.0) {
                            self.pool_box = Some(host.bonus_points_rows());
                        } else {
                            self.skills_need_reroll = false;
                            self.state = State::Reflexes;
                        }
                    }
                    A::Back => self.state = State::Stats,
                    _ => {}
                }
            }
            State::Done => {}
        }
    }

    fn cust(&mut self) -> &mut Custom {
        self.custom.as_mut().expect("the builder")
    }

    fn input_custom(&mut self, a: &Action, host: &mut dyn FlowHost) {
        use Action as A;
        let Some(c) = self.custom.as_mut() else { return };
        if c.boxed.take().is_some() {
            return;
        }
        let (sub, listing, cursor) = (c.sub, c.pick_list.is_some(), c.pick_cursor);
        // the pickers' arrows: the cursor within the list, then the list scrolled to it
        let nav = |me: &mut Self, n: i64| {
            let c = me.custom.as_mut().expect("the builder");
            match a {
                A::Up => c.pick_cursor = (c.pick_cursor - 1).max(0),
                A::Down => c.pick_cursor = (c.pick_cursor + 1).min(n - 1),
                _ => {}
            }
        };
        match sub {
            Some(Sub::SkillPick) => {
                let n = self.cust().pick_items.as_ref().map_or(0, |p| p.len() as i64);
                match a {
                    A::Up | A::Down => {
                        nav(self, n);
                        self.scroll_pick_items();
                    }
                    A::Confirm => self.use_pick_row(cursor, host),
                    A::Back => self.cust().sub = None,
                    _ => {}
                }
            }
            Some(Sub::Help) => {
                let n = cc::HELP_TOPICS.len() as i64;
                match a {
                    A::Up | A::Down => {
                        nav(self, n);
                        self.scroll_pick(n);
                    }
                    A::Confirm => self.use_pick_row(cursor, host),
                    A::Back => self.cust().sub = None,
                    _ => {}
                }
            }
            Some(Sub::Advantage | Sub::Disadvantage) if listing => {
                let n = self.pick_count();
                match a {
                    A::Up | A::Down => {
                        nav(self, n);
                        self.scroll_pick(n);
                    }
                    A::Confirm => self.use_pick_row(cursor, host),
                    A::Back => self.adv_cancel_pick(),
                    _ => {}
                }
            }
            Some(Sub::Advantage | Sub::Disadvantage) => match a {
                A::Confirm => self.adv_add(),
                A::Back => self.adv_exit(),
                _ => {}
            },
            Some(Sub::Rep) => match a {
                A::Confirm => self.custom_rep_exit(host),
                A::Back => {
                    let c = self.cust();
                    c.boxed = None;
                    c.sub = None;
                }
                _ => {}
            },
            None => {
                if *a == A::ResetBonusPool {
                    self.custom_reset_bonus_pool();
                    return;
                }
                let c = self.cust();
                if matches!(a, A::Char(_) | A::Backspace) {
                    Self::type_into(&mut c.class_name, a);
                    return;
                }
                match a {
                    A::Up => c.stat_cursor = (c.stat_cursor + 7) % 8,
                    A::Down => c.stat_cursor = (c.stat_cursor + 1) % 8,
                    A::Confirm => self.custom_exit(host),
                    A::Back => self.state = State::Class,
                    _ => {}
                }
            }
        }
    }

    /// `clickClassRow(idx, now)`: a click selects; a second within the double-click delay uses the class.
    pub fn click_class_row(&mut self, idx: i64, now: f64, host: &mut dyn FlowHost) -> bool {
        let was_double = self.last_class_click.is_some_and(|t| now - t < DOUBLE_CLICK_DELAY_MS)
            && (!self.class_calm || Some(idx) == self.last_class_row);
        self.select_class_row(idx);
        self.last_class_click = Some(now);
        self.last_class_row = Some(idx);
        if was_double {
            self.last_class_click = None;
            self.use_class(host);
        }
        true
    }

    fn select_class_row(&mut self, idx: i64) {
        if self.class_confirm.is_some() && idx != self.class_list_index {
            self.class_confirm = None;
        }
        self.class_list_index = idx;
    }

    /// `useClass()`: the row past the careers opens the builder; a career asks its description first.
    pub fn use_class(&mut self, host: &mut dyn FlowHost) {
        if self.class_list_index == self.careers.len() as i64 {
            self.is_custom = true;
            self.enter_custom_class();
            return;
        }
        self.class_confirm = usize::try_from(self.class_list_index).ok().and_then(|i| host.describe_class(i));
        if self.class_confirm.is_none() {
            self.accept_standard_class(host);
        }
    }

    /// `applyHit(hit)`: a press's answer. False for the few the JS answers false (an answer refused).
    pub fn apply(&mut self, hit: &Hit, host: &mut dyn FlowHost) -> bool {
        use Hit as H;
        match hit {
            H::SetRace(key, describe) => {
                self.race_index = RACE_TEMPLATES.iter().position(|r| r.key == key).map_or(-1, |i| i as i64);
                self.race_confirm = describe.clone().filter(|d| !d.is_empty());
            }
            H::ConfirmRace => {
                self.race_confirm = None;
                self.state = State::Gender;
            }
            H::CancelRace => self.race_confirm = None,
            H::SetGender(female) => {
                self.female = *female;
                self.enter_class_method();
            }
            H::SaveRoll => self.save_roll(),
            H::LoadRoll => self.load_roll(),
            H::SetStatCursor(i) => self.set_stat_cursor(*i),
            H::SetSkillCursor(i) => {
                self.skill_cursor = *i;
                self.sync_skill_sel();
            }
            H::SetClass(i) => self.select_class_row(*i),
            H::ConfirmClass => {
                self.class_confirm = None;
                self.accept_standard_class(host);
            }
            H::CancelClass => self.class_confirm = None,
            H::ClassMethod { questions } => {
                if *questions {
                    self.enter_class_questions(host);
                } else {
                    self.state = State::Class;
                }
            }
            H::AnswerClass(c) => return self.answer_class_question(*c, host),
            H::QScroll(d) => self.scroll_question_row(*d),
            H::ConfirmQClass => self.accept_question_class(host),
            H::CancelQClass => self.cancel_question_class(host),
            H::CustomSkill(slot) => self.custom_open_skill_pick(*slot),
            H::CustomHp(d) => self.custom_hp(*d),
            H::CustomHelp => {
                if let Some(c) = self.custom.as_mut() {
                    c.sub = Some(Sub::Help);
                    c.pick_cursor = 0;
                    c.pick_scroll = 0;
                }
            }
            H::CustomAdvantage => self.open_special_adv(Sub::Advantage),
            H::CustomDisadvantage => self.open_special_adv(Sub::Disadvantage),
            H::AdvAdd => self.adv_add(),
            H::AdvExit => self.adv_exit(),
            H::AdvRemove(i) => self.adv_remove(*i),
            H::CustomRep => {
                if let Some(c) = self.custom.as_mut() {
                    c.sub = Some(Sub::Rep);
                    c.rep_points = Some(0);
                }
            }
            H::CustomExit => self.custom_exit(host),
            H::PickBar(x, y) => return self.press_pick_bar(*x, *y),
            H::PickRow(i, now) => {
                let now = now.unwrap_or_else(|| host.now());
                return self.click_pick_row(*i, now, host);
            }
            H::PickStep(d) => {
                let n = self.pick_count();
                if let Some(c) = self.custom.as_mut() {
                    c.pick_cursor = (c.pick_cursor + d).min(n - 1).max(0);
                }
                self.scroll_pick(n);
            }
            H::RepClick(x, y) => {
                if let (Some((group, value)), Some(c)) = (cc::rep_click(*x, *y), self.custom.as_mut()) {
                    let i = cc::REP_GROUPS.iter().position(|g| *g == group).unwrap_or(0);
                    c.reps[i] = value as i64;
                    c.rep_points = Some(cc::rep_points_to_distribute(&c.reps));
                }
            }
            H::RepStep(group, dir) => {
                if let Some(c) = self.custom.as_mut() {
                    if let Some(v) = cc::rep_step(&c.reps, group, *dir) {
                        let i = cc::REP_GROUPS.iter().position(|g| g == group).unwrap_or(0);
                        c.reps[i] = v;
                        c.rep_points = Some(cc::rep_points_to_distribute(&c.reps));
                    }
                }
            }
            H::RepExit => self.custom_rep_exit(host),
            H::CustomStatCursor(i) => {
                if let Some(c) = self.custom.as_mut() {
                    c.stat_cursor = *i;
                }
            }
            H::CustomStatStep(d) => self.custom_spend_stat(*d),
            H::CustomBox => {
                if let Some(c) = self.custom.as_mut() {
                    c.boxed = None;
                }
            }
            H::BioMethod { questions } => {
                if *questions {
                    self.enter_biography();
                } else {
                    self.auto_biography(host);
                }
            }
            H::AnswerBiography(i) => return self.answer_biography(*i, host),
            H::SetReflexes(r) => {
                if self.state == State::Summary {
                    self.sum_reflexes = *r;
                } else {
                    self.reflexes = *r;
                }
            }
            H::Restart => self.restart_summary(),
            H::StatStep(d) => self.spend_stat(*d),
            H::SkillStep(d, g) => self.spend_skill(*d, *g),
            H::FaceStep(d) => {
                let n = FACES_PER_RACE as i64;
                if self.state == State::Face {
                    self.face_pick = (self.face_pick + n + d) % n;
                } else {
                    self.face_index = (self.face_index + n + d) % n;
                }
            }
            H::RandomName => self.name = host.random_name(self.race_t().key, self.female),
        }
        true
    }

    /// The screen's request (dfo-ui-social `ChargenScreen::hit`, `key_down`, `wheel`) through `input` or `applyHit`,
    /// as the JS's clickNative and input do. `now` is the press's time for the list's double click.
    pub fn request(&mut self, r: ChargenRequest, now: f64, host: &mut dyn FlowHost) {
        use ChargenRequest as R;
        let hit = match r {
            R::None => return,
            R::Confirm => return self.input(&Action::Confirm, host),
            R::Back => return self.input(&Action::Back, host),
            R::Up => return self.input(&Action::Up, host),
            R::Down => return self.input(&Action::Down, host),
            R::Char(c) => return self.input(&Action::Char(c.to_string()), host),
            R::Backspace => return self.input(&Action::Backspace, host),
            R::RandomName => Hit::RandomName,
            R::SetRace(id) => {
                let Some(race) = RACE_TEMPLATES.iter().find(|r| r.id == id) else { return };
                let rows = host.describe_race(race);
                Hit::SetRace(race.key.into(), Some(rows))
            }
            R::ConfirmRace => Hit::ConfirmRace,
            R::CancelRace => Hit::CancelRace,
            R::SetGender { female } => Hit::SetGender(female),
            R::SetClass(i) => {
                self.click_class_row(i as i64, now, host);
                return;
            }
            R::ConfirmClass => Hit::ConfirmClass,
            R::CancelClass => Hit::CancelClass,
            R::PickBar(x, y) => Hit::PickBar(x, y),
            R::ClassMethod { questions } => Hit::ClassMethod { questions },
            R::QuestionScroll(d) => Hit::QScroll(i64::from(d)),
            R::AnswerClass(c) => Hit::AnswerClass(c),
            R::ConfirmQuestionClass => Hit::ConfirmQClass,
            R::CancelQuestionClass => Hit::CancelQClass,
            R::CustomBox => Hit::CustomBox,
            R::PickStep(d) => Hit::PickStep(i64::from(d)),
            R::PickRow(i) => Hit::PickRow(i as i64, Some(now)),
            R::RepExit => Hit::RepExit,
            R::RepClick(x, y) => Hit::RepClick(x, y),
            R::AdvAdd => Hit::AdvAdd,
            R::AdvExit => Hit::AdvExit,
            R::AdvRemove(i) => Hit::AdvRemove(i as i64),
            R::CustomExit => Hit::CustomExit,
            R::CustomHp(d) => Hit::CustomHp(i64::from(d)),
            R::CustomHelp => Hit::CustomHelp,
            R::CustomAdvantage => Hit::CustomAdvantage,
            R::CustomDisadvantage => Hit::CustomDisadvantage,
            R::CustomRep => Hit::CustomRep,
            R::CustomSkill(s) => Hit::CustomSkill(s),
            R::CustomStatStep(d) => Hit::CustomStatStep(i64::from(d)),
            R::CustomStatCursor(i) => Hit::CustomStatCursor(i),
            R::BioMethod { generate } => Hit::BioMethod { questions: !generate },
            R::AnswerBiography(i) => Hit::AnswerBiography(i),
            R::SetReflexes(r) => Hit::SetReflexes(r as i64),
            R::Reroll => return self.input(&Action::Reroll, host),
            R::SaveRoll => Hit::SaveRoll,
            R::LoadRoll => Hit::LoadRoll,
            R::SetStatCursor(i) => Hit::SetStatCursor(i as i64),
            R::StatStep(d) => Hit::StatStep(i64::from(d)),
            R::Restart => Hit::Restart,
            R::FaceStep(d) => Hit::FaceStep(i64::from(d)),
            R::SetSkillCursor(i) => Hit::SetSkillCursor(i as i64),
            R::SkillStep { group, dir } => Hit::SkillStep(i64::from(dir), Group::ALL.get(group).copied()),
        };
        self.apply(&hit, host);
    }

    /// `result()`: what finishChargen takes (the faction dictionary is the host's to attach).
    pub fn result(&self) -> Value {
        let race = self.race();
        let stats = self
            .stats
            .map(|s| Value::Object(STAT_KEYS.iter().zip(s).map(|(k, v)| ((*k).to_string(), js_num(v))).collect()));
        json!({
            "name": self.name,
            "gender": if self.female { "female" } else { "male" },
            "race": race.map(|r| r.key),
            "raceId": race.map(|r| r.id),
            "faceIndex": self.face_index,
            "careerIndex": self.class_index,
            "career": self.career(),
            "stats": stats,
            "skills": self.skills.as_ref().map(|s| s.iter().map(|v| js_num(*v)).collect::<Vec<_>>()),
            "biographyEffects": self.biography_effects,
            "reflexes": self.reflexes,
            "backStory": self.back_story,
            "isCustom": self.is_custom,
            "customReps": self.custom_reps,
        })
    }
}

/// SKILL_NAMES' English row (the localised name is the screen's).
fn skill_name(id: usize) -> String {
    dfo_sheet::skills::SKILL_NAMES_EN.get(id).map_or_else(String::new, |s| (*s).to_string())
}

fn to_i32(x: f64) -> i32 {
    x as i32
}

impl ChargenState for ChargenFlow<'_> {
    fn view(&self) -> ChargenView {
        let step = match self.state {
            State::Race => Step::Race,
            State::Gender => Step::Gender,
            State::ClassMethod => Step::ClassMethod,
            State::ClassQuestions => Step::ClassQuestions,
            State::Class => Step::Class,
            State::CustomClass => Step::CustomClass,
            State::BioMethod => Step::BioMethod,
            State::Biography => Step::Biography,
            State::Name => Step::Name,
            State::Face => Step::Face,
            State::Stats => Step::Stats,
            State::Skills => Step::Skills,
            State::Reflexes => Step::Reflexes,
            State::Summary | State::Done => Step::Summary,
        };
        let summary = self.state == State::Summary;
        let stats_view = |cursor: i64, pool: f64| StatsView {
            values: self.stats.map_or([0; 8], |s| s.map(to_i32)),
            rolled: self.rolled_stats.map_or([0; 8], |s| s.map(to_i32)),
            cursor: usize::try_from(cursor).unwrap_or(0),
            pool: to_i32(pool),
            free_edit: false,
        };
        let bonus = self.skill_bonuses();
        let rows = self.skill_rows();
        let skills = Group::ALL.map(|g| {
            let ids = &rows[g.index()];
            SkillGroupView {
                rows: ids
                    .iter()
                    .map(|&id| {
                        let v = self.skills.as_ref().and_then(|s| s.get(id)).copied().unwrap_or(0.0);
                        let r = self.rolled_skills.as_ref().and_then(|s| s.get(id)).copied().unwrap_or(0.0);
                        let b = bonus.as_ref().and_then(|b| b.get(id)).copied().unwrap_or(0.0);
                        (skill_name(id), to_i32(v + b), v != r)
                    })
                    .collect(),
                selected: usize::try_from(self.skill_sel[g.index()]).unwrap_or(0),
                pool: to_i32(self.pools[g.index()]),
            }
        });
        let pick = |names: Vec<String>, scroll: i64, sel: i64| PickView {
            names,
            scroll: usize::try_from(scroll).unwrap_or(0),
            selected: usize::try_from(sel).unwrap_or(0),
        };
        let custom = self.custom.as_ref().map(|c| {
            let picker = || {
                c.pick_list
                    .as_ref()
                    .map(|l| pick(l.iter().map(|s| (*s).to_string()).collect(), c.pick_scroll, c.pick_cursor))
            };
            let picks = |l: &Vec<Pick>| {
                l.iter().map(|p| (p.primary.clone(), (!p.secondary.is_empty()).then(|| p.secondary.clone()))).collect()
            };
            CustomView {
                class_name: c.class_name.clone(),
                stats: StatsView {
                    values: c.stats.map(|s| s as i32),
                    rolled: c.stats.map(|s| s as i32),
                    cursor: c.stat_cursor,
                    pool: c.stat_pool as i32,
                    free_edit: true,
                },
                skills: c.skills.iter().map(|s| s.map(|id| skill_name(id))).collect(),
                hp: c.hp as i32,
                difficulty: self.custom_difficulty(),
                sub: match c.sub {
                    None => CustomSub::None,
                    Some(Sub::SkillPick) => CustomSub::SkillPick(pick(
                        c.pick_items.iter().flatten().map(|id| skill_name(*id)).collect(),
                        c.pick_scroll,
                        c.pick_cursor,
                    )),
                    Some(Sub::Help) => CustomSub::Help(pick(
                        cc::HELP_TOPICS.iter().map(|t| t.1.to_string()).collect(),
                        c.pick_scroll,
                        c.pick_cursor,
                    )),
                    Some(Sub::Rep) => {
                        CustomSub::Rep { reps: c.reps.map(|r| r as i32), points: c.rep_points.unwrap_or(0) as i32 }
                    }
                    Some(s) => CustomSub::Advantages {
                        advantage: s == Sub::Advantage,
                        items: picks(if s == Sub::Advantage { &c.advantages } else { &c.disadvantages }),
                        pick: picker(),
                    },
                },
                info: c.boxed.clone(),
            }
        });
        ChargenView {
            step,
            race_name: self.race().map_or_else(String::new, |r| r.name.to_string()),
            race_box: self.race_confirm.clone(),
            female: self.female,
            method_cursor: usize::try_from(self.method_cursor).unwrap_or(0),
            bio_method_cursor: usize::try_from(self.bio_method_cursor).unwrap_or(0),
            class_list: pick(
                (0..self.class_row_count() as usize).map(|i| self.class_row_name(i)).collect(),
                self.class_scroll,
                self.class_list_index,
            ),
            class_box: self.class_confirm.clone(),
            question: self.q_display.as_ref().map(|q| QuestionView {
                lines: q.lines.clone(),
                label_y: self.q_label_y,
                frame: usize::try_from(self.q_scroll_frame).unwrap_or(0),
                a: q.a_index,
                b: q.b_index,
                c: q.c_index,
            }),
            question_box: self.q_confirm.clone(),
            custom,
            name: if summary { self.sum_name.clone() } else { self.name.clone() },
            face: usize::try_from(if self.state == State::Face { self.face_pick } else { self.face_index })
                .unwrap_or(0),
            stats: if summary {
                stats_view(self.sum_stat_cursor, self.sum_stat_pool)
            } else {
                stats_view(self.stat_cursor, self.stat_pool)
            },
            derived: self.derived(),
            skills,
            reflexes: usize::try_from(if summary { self.sum_reflexes } else { self.reflexes }).unwrap_or(0),
            reflex_info: vec![],
            biog: self.biog_question().map(|q| (q.text.to_vec(), q.answers.iter().map(|a| a.text.clone()).collect())),
            biog_cursor: usize::try_from(self.cursor).unwrap_or(0),
            rep_box: self.biog_rep_box.clone(),
            pool_box: self.pool_box.clone(),
        }
    }
}
