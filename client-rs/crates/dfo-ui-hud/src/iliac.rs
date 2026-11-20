//! Iliac Hand's panel at the tavern table, ported from the drawing half of `src/ui/iliacTableHud.js`
//! (`createIliacTableHud`): the setup's deck and regular choices, the turn track and magicka gems, the other player's
//! backs, the three holdings with their lanes and duel, the hand tray, the line, the presses and the log.
//!
//! The panel paints an [`IliacModel`] and answers presses as [`IliacPress`]. The model's builder (`iliacHudModel`, with
//! `stagedRefusal`, `stagedSpend`, `viewCostOf` and `iliacFace`) reads the card book and the rules' refusals: that
//! half is the rules crate's. The words that need no card book are here.
//!
//! shortcut: a card is drawn as its name on a plate (the JS's own fallback when it cannot paint); the binder's card
//! faces (`cardCanvasCopy`) are not ported yet. Upgrade when the card painter is.

use dfo_ui::hud::Art;
use dfo_ui::native::draw_img_crop;
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::{Kit, KitArt, Look, Rect, Role};
use dfo_ui_enhanced::skin::{Dress, Skin};

use crate::kit::{border, dashed, ellipsis, fill, in_rect, rgb, text, text_shadow, text_w, wrap, PX};

/// A temper as the panel names it.
pub fn temper_word(temper: &str) -> &str {
    match temper {
        "tight" => "careful",
        "loose" => "reckless",
        "bluffer" => "sly",
        other => other,
    }
}

/// `ILIAC_REFUSAL_WORDS`.
pub fn refusal_word(why: &str) -> Option<&'static str> {
    Some(match why {
        "over" => "The game is over.",
        "committed" => "You have committed this turn.",
        "shape" => "That is not a valid play.",
        "hand" => "That card is not in your hand.",
        "holding" => "No such holding.",
        "spell" => "Spells cannot be played there.",
        "magicka" => "Not enough magicka.",
        "room" => "No room on your side there.",
        _ => return None,
    })
}

/// A game's end as its player's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
    Drawn,
    Void,
}

/// `VERDICT_WORDS`.
pub fn verdict_word(o: Outcome) -> &'static str {
    match o {
        Outcome::Won => "Victory",
        Outcome::Lost => "Defeat",
        Outcome::Drawn => "A draw",
        Outcome::Void => "No contest",
    }
}

/// The decided game as the view carries it (`view.result`).
#[derive(Debug, Clone, PartialEq)]
pub struct GameResult {
    /// Who holds each holding (a seat), or `None` for a tie.
    pub held: [Option<usize>; 3],
    pub total: [i64; 2],
    pub winner: Option<usize>,
    /// `"holdings"` or `"power"`.
    pub by_holdings: bool,
}

/// `resultLine`: the result said, for seat `me`. `end` is the session's or the relay's word.
pub fn result_line(result: Option<&GameResult>, me: usize, end: Option<&str>) -> String {
    match end {
        Some("left") => return "You concede the game.".into(),
        Some("won-left") => return "Your opponent concedes. You win.".into(),
        Some("void") => return "No contest. The game is called off.".into(),
        _ => {}
    }
    let Some(r) = result else { return String::new() };
    let them = 1 - me;
    let held = r.held.iter().filter(|x| **x == Some(me)).count();
    let theirs = r.held.iter().filter(|x| **x == Some(them)).count();
    match r.winner {
        None => format!("A draw: {held} holdings each, and {} power to {}.", r.total[me], r.total[them]),
        Some(w) => {
            let won = w == me;
            if r.by_holdings {
                format!(
                    "{} - {} of three holdings {}.",
                    if won { "You win" } else { "You lose" },
                    if won { held } else { theirs },
                    if won { "held" } else { "lost" }
                )
            } else {
                format!("{} on power, {} to {}.", if won { "You win" } else { "You lose" }, r.total[me], r.total[them])
            }
        }
    }
}

/// Who holds a holding as the board stands for the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    Mine,
    Theirs,
}

/// `holdingLead`: the result's word once decided, else the greater power shown (a tie nobody's).
pub fn holding_lead(result: Option<&GameResult>, h: usize, me: usize, power: [i64; 2]) -> Option<Lead> {
    let them = 1 - me;
    if let Some(r) = result {
        return match r.held[h] {
            Some(x) if x == me => Some(Lead::Mine),
            Some(x) if x == them => Some(Lead::Theirs),
            _ => None,
        };
    }
    (power[me] > power[them]).then_some(Lead::Mine).or((power[them] > power[me]).then_some(Lead::Theirs))
}

/// `iliacOutcome`: the end as the player's; `None` while it is played and for a watcher (`viewer` `None`).
pub fn iliac_outcome(result: Option<&GameResult>, viewer: Option<usize>, end: Option<&str>) -> Option<Outcome> {
    let viewer = viewer?;
    match end {
        Some("left") => return Some(Outcome::Lost),
        Some("won-left") => return Some(Outcome::Won),
        Some("void") => return Some(Outcome::Void),
        _ => {}
    }
    let r = result?;
    Some(match r.winner {
        None => Outcome::Drawn,
        Some(w) if w == viewer => Outcome::Won,
        Some(_) => Outcome::Lost,
    })
}

/// One row of the season's board.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardRow {
    pub rank: u32,
    pub name: Option<String>,
    pub rating: i64,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub you: bool,
}

/// The season's board as the account service answers it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    pub error: Option<String>,
    pub season: Option<(u32, u32)>,
    pub rows: Vec<BoardRow>,
    pub pinned: Option<BoardRow>,
    pub champion: Option<String>,
    /// The title's needs: games and different players.
    pub title_needs: Option<(u32, u32)>,
    /// The caller's rating and games this season.
    pub me: Option<(i64, u32)>,
}

/// `boardLines`.
pub fn board_lines(b: &Board) -> Vec<String> {
    if let Some(e) = &b.error {
        return vec![e.clone()];
    }
    let row = |r: &BoardRow| {
        format!(
            "{}. {} - {} ({}-{}-{}){}",
            r.rank,
            r.name.as_deref().unwrap_or("?"),
            r.rating,
            r.wins,
            r.losses,
            r.draws,
            if r.you { " - you" } else { "" }
        )
    };
    let (n, day) = b.season.map_or(("?".to_string(), "?".to_string()), |(n, d)| (n.to_string(), d.to_string()));
    let mut out = vec![format!("Season {n}, day {day}.")];
    if b.rows.is_empty() {
        out.push("No ranked game has been played this season.".into());
    }
    out.extend(b.rows.iter().map(row));
    if let Some(p) = &b.pinned {
        out.push("...".into());
        out.push(row(p));
    }
    out.push(match &b.champion {
        Some(c) => format!("Iliac Champion: {c}."),
        None => {
            let (g, f) = b.title_needs.unwrap_or((10, 5));
            format!("No Iliac Champion yet. The top player needs {g} games against {f} different players.")
        }
    });
    if let Some((rating, games)) = b.me {
        out.push(format!("Your rating {rating}, {games} {} this season.", if games == 1 { "game" } else { "games" }));
    }
    out
}

/// `prizeLine`: a card won (`from_patron`) or lost for keeps, by its name.
pub fn prize_line(card_name: Option<&str>, from_patron: bool, other: &str) -> String {
    let Some(name) = card_name else { return String::new() };
    if from_patron {
        format!("{other} pays you a card: {name}.")
    } else {
        format!("{other} takes a card from your deck: {name}.")
    }
}

/// A card as the panel shows it (`iliacFace`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Face {
    /// The card's id; `None` draws its back (the JS paints the back for a card it cannot name).
    pub id: Option<String>,
    pub name: String,
    pub power: Option<i64>,
    /// The card's printed power: a higher shown power is green, a lower red.
    pub base_power: Option<i64>,
    pub down: bool,
    /// The staged play's index, for a staged card.
    pub staged: Option<usize>,
}

/// A holding as the panel shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Holding {
    /// The location card's id; `None` draws its back.
    pub id: Option<String>,
    pub name: String,
    pub text: String,
    /// `[yours, theirs]`.
    pub power: [i64; 2],
    pub mine: Vec<Face>,
    pub theirs: Vec<Face>,
    pub staged: Vec<Face>,
    pub lead: Option<Lead>,
    /// Places left `[yours, theirs]`.
    pub open: [usize; 2],
    /// A picked card may go here.
    pub target: bool,
}

/// A card in the hand.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HandCard {
    pub face: Face,
    pub picked: bool,
    pub staged: bool,
    pub playable: bool,
}

/// A press's kind of button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Plain,
    Primary,
    Warn,
    Quiet,
}

/// One button under the line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Action {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub kind: Kind,
}

/// A setup choice.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Choice {
    pub name: String,
    /// A deck's refusal, or a regular's temper.
    pub word: Option<String>,
    pub chosen: bool,
    /// A regular who has paid a card tonight.
    pub paid: bool,
}

/// A setup switch (for keeps, ranked).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Switch {
    pub on: bool,
    pub enabled: bool,
    pub why: Option<String>,
}

/// The line's tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Warn,
    Wait,
    Turn,
    Won,
    Lost,
}

/// The phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Setup,
    Playing,
    Over,
}

/// The panel's model (`iliacHudModel`'s answer).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IliacModel {
    pub phase: Phase,
    pub title: String,
    pub note: Option<String>,
    pub decks: Vec<Choice>,
    pub foes: Vec<Choice>,
    pub keeps: Option<Switch>,
    pub ranked: Option<Switch>,
    pub board: Option<Vec<String>>,
    pub holdings: Vec<Holding>,
    pub hand: Vec<HandCard>,
    pub tone: Option<Tone>,
    pub outcome: Option<Outcome>,
    pub dealt: bool,
    pub spectator: bool,
    /// The other player: name, cards in hand, cards in deck, committed.
    pub them: (String, usize, usize, bool),
    /// Your magicka and the staged spend.
    pub magicka: i64,
    pub spend: i64,
    pub turn: u32,
    pub turns: u32,
    pub sides: [String; 2],
    pub actions: Vec<Action>,
    pub message: String,
    pub log: Vec<String>,
}

/// A press on the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IliacPress {
    Deck(usize),
    Foe(usize),
    Keeps,
    Ranked,
    Pick(usize),
    Hold(usize),
    Unstage(usize),
    /// A button by its model id: deal, regulars, board, holdem, gambit, pack, commit, clear, again, stand.
    Action(String),
}

/// `ILIAC_LANE_CARD_H`, `ILIAC_HAND_CARD_H`, `ILIAC_PLACE_CARD_H`.
pub const LANE_CARD_H: f64 = 46.0;
pub const HAND_CARD_H: f64 = 80.0;
pub const PLACE_CARD_H: f64 = 43.0;
/// `ILIAC_CARD_ASPECT` (src/render/iliacCardFaces.js): a card's width over its height.
pub const CARD_ASPECT: f64 = 0.7;
/// The rules' ceilings: a hand's most, the magicka's, the turns, a side's room.
pub const BACKS_MAX: usize = 7;
pub const GEMS_MAX: i64 = 10;
pub const TRACK_MAX: u32 = 6;
pub const SLOTS_MAX: usize = 4;

const BRASS: [f64; 4] = rgb(0xc08a3e, 1.0);
/// The kit's frame edge on the classic skin.
const EDGE: [f64; 4] = rgb(0xe9e4d9, 1.0);
const GOLD: [f64; 4] = rgb(0xf3cf86, 1.0);
const WORD: [f64; 4] = rgb(0xefe8d6, 1.0);
/// The chrome's `--cp-dim`.
const DIM: [f64; 4] = rgb(0xb9ab93, 1.0);
const RED: [f64; 4] = rgb(0xe0584a, 1.0);

fn card_w(h: f64) -> f64 {
    (h * CARD_ASPECT).round()
}

/// The panel and its last drawn hit boxes.
#[derive(Debug, Clone, Default)]
pub struct IliacPanel {
    /// The header's fold: the table's words put away so the cloth shows.
    pub collapsed: bool,
    /// The card back painted at each card height the panel draws, plain and greyed (`crate::iliac_back`, uploaded by
    /// the app): a height with none draws the flat stand-in.
    pub backs: Vec<(u32, bool, Art)>,
    /// The kit's window frame picture (`dfo_ui_enhanced::kit::frame_rgba`, uploaded by the app); none draws a bevel.
    pub kit_art: Option<KitArt>,
    hits: Vec<([f64; 4], Hit)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Hit {
    Press(IliacPress),
    Fold,
}

struct Pen<'a> {
    out: &'a mut Quads,
    font: &'a Font,
    kit: &'a Kit,
    backs: &'a [(u32, bool, Art)],
    hits: &'a mut Vec<([f64; 4], Hit)>,
}

impl Pen<'_> {
    fn plate(&mut self, r: [f64; 4], edge: [f64; 4]) {
        self.kit.paint(self.out, Role::Well, rect(r), Look::REST);
        if edge == GOLD {
            border(self.out, r, 2.0, GOLD);
        }
    }

    /// `.ic`'s gold band (`0 0 0 1px #050608, 0 0 0 3px #f3cf86, 0 0 12px` glow) round a picked card or a target.
    fn halo(&mut self, r: [f64; 4]) {
        for (k, a) in [(9.0, 0.06), (7.0, 0.1), (5.0, 0.16)] {
            border(self.out, [r[0] - k, r[1] - k, r[2] + 2.0 * k, r[3] + 2.0 * k], 2.0, rgb(0xf3cf86, a));
        }
        border(self.out, [r[0] - 3.0, r[1] - 3.0, r[2] + 6.0, r[3] + 6.0], 2.0, GOLD);
        border(self.out, [r[0] - 1.0, r[1] - 1.0, r[2] + 2.0, r[3] + 2.0], 1.0, rgb(0x050608, 1.0));
    }

    /// One card, `h` tall: its back (or its name on parchment), `.ic`'s ring and drop, its power badge.
    #[allow(clippy::too_many_arguments)]
    fn card(&mut self, f: &Face, x: f64, y: f64, h: f64, alpha: f64, grey: bool, press: Option<IliacPress>) {
        let w = card_w(h);
        let r = [x, y, w, h];
        fill(self.out, [x + 2.0, y + 2.0, w, h], [0.0, 0.0, 0.0, 0.4 * alpha]);
        border(self.out, [x - 1.0, y - 1.0, w + 2.0, h + 2.0], 1.0, rgb(0x050608, alpha));
        let back = self.backs.iter().find(|b| f64::from(b.0) == h && b.1 == grey).map(|b| b.2);
        if let (None, Some(art)) = (&f.id, back) {
            draw_img_crop(self.out, art, PX, [0.0, 0.0, art.w, art.h], r);
            // textured quads are cut-out (no soft alpha): the card's opacity is the well's ground laid back over it
            if alpha < 1.0 {
                fill(self.out, r, rgb(0x0b0d10, 1.0 - alpha));
            }
        } else if f.id.is_none() {
            // no back uploaded: a blue field in a gold rule
            fill(self.out, r, rgb(0x16384a, alpha));
            border(self.out, [x + 3.0, y + 3.0, w - 6.0, h - 6.0], 1.0, rgb(0xc9a24a, alpha));
        } else {
            fill(self.out, r, rgb(0xf4ecd8, alpha));
            let mut ly = y + 2.0;
            for l in wrap(self.font, &f.name, 11.0, w - 6.0).iter().take(((h - 4.0) / 13.2) as usize) {
                text(self.out, self.font, l, x + 3.0, ly, 11.0, rgb(0x1a1a1a, alpha));
                ly += 13.2;
            }
        }
        if f.down {
            // repeating-linear-gradient(135deg, .62 0 3px, .28 3px 6px) under a gold inset
            fill(self.out, r, rgb(0x080a10, 0.45));
            border(self.out, r, 1.0, rgb(0xc9a24a, 1.0));
        }
        if f.staged.is_some() {
            dashed(self.out, r, 2.0, 1.0, GOLD);
        }
        if let (Some(p), Some(base)) = (f.power, f.base_power) {
            let (bg, ink) = if p > base {
                (rgb(0x2f7a43, 1.0), rgb(0xfff6ee, 1.0))
            } else if p < base {
                (rgb(0x4a1a12, 1.0), rgb(0xffb4a6, 1.0))
            } else {
                (rgb(0x8e2a1c, 1.0), rgb(0xfff6ee, 1.0))
            };
            let s = p.to_string();
            let pw = (text_w(self.font, &s, 11.0) + 6.0).max(14.0);
            let pr = [x + w + 3.0 - pw, y + h + 3.0 - 14.0, pw, 14.0];
            border(self.out, [pr[0] - 1.0, pr[1] - 1.0, pw + 2.0, 16.0], 1.0, rgb(0x050608, 1.0));
            fill(self.out, pr, bg);
            text(self.out, self.font, &s, pr[0] + (pw - text_w(self.font, &s, 11.0)) / 2.0, pr[1] + 1.5, 11.0, ink);
        }
        if let Some(p) = press {
            self.hits.push((r, Hit::Press(p)));
        }
    }

    /// A press in the kit's dress: 13 px words, 3 px 10 px padding inside a 2 px edge.
    fn button(&mut self, r: [f64; 4], label: &str, kind: Kind, enabled: bool, press: Option<Hit>) {
        let role = match kind {
            Kind::Primary => Role::Primary,
            Kind::Warn => Role::Warn,
            Kind::Quiet | Kind::Plain => Role::Button,
        };
        self.kit.paint(self.out, role, rect(r), Look::disabled(!enabled));
        let ink = match (kind, enabled) {
            (_, false) => [239.0 / 255.0, 232.0 / 255.0, 214.0 / 255.0, 0.45],
            (Kind::Primary, _) => rgb(0xfff2cc, 1.0),
            _ => WORD,
        };
        let tw = text_w(self.font, label, 13.0);
        text_shadow(self.out, self.font, label, r[0] + (r[2] - tw) / 2.0, mid(r[1], r[3], 13.0), 13.0, ink);
        if enabled {
            if let Some(h) = press {
                self.hits.push((r, h));
            }
        }
    }
}

/// A diamond (a square turned 45 degrees) of half-diagonal `r` at `c`, one row a pixel.
fn diamond(out: &mut Quads, (cx, cy): (f64, f64), r: f64, color: [f64; 4]) {
    let mut y = -r;
    while y < r {
        let half = r - (y + 0.5).abs();
        fill(out, [cx - half, cy + y, half * 2.0, 1.0], color);
        y += 1.0;
    }
}

/// `.gem`: a hexagon 8 x 12 (`clip-path` 28%/72%), lit in three blue bands or spent in two.
fn gem(out: &mut Quads, x: f64, y: f64, lit: bool) {
    let bands: [(f64, u32); 3] = if lit {
        [(3.0, 0xb7c8ff), (6.0, 0x6f8fe6), (12.0, 0x3f5fc4)]
    } else {
        [(3.0, 0x56648f), (12.0, 0x344068), (12.0, 0x344068)]
    };
    for row in 0..12 {
        let fy = f64::from(row) + 0.5;
        let inset = if fy < 3.36 {
            4.0 * (1.0 - fy / 3.36)
        } else if fy > 8.64 {
            4.0 * ((fy - 8.64) / 3.36)
        } else {
            0.0
        };
        let c = bands.iter().find(|(to, _)| fy < *to).map_or(bands[2].1, |b| b.1);
        fill(out, [x + inset, y + f64::from(row), 8.0 - 2.0 * inset, 1.0], rgb(c, 1.0));
    }
}

/// The top of `size`-pixel words centred in a line box at `y`, `h` tall.
fn mid(y: f64, h: f64, size: f64) -> f64 {
    (y + (h - size) / 2.0).round()
}

fn rect([x, y, w, h]: [f64; 4]) -> Rect {
    Rect::new(x, y, w, h)
}

impl IliacPanel {
    /// The panel's box at a `view` (window px) for a body `h` tall.
    pub fn frame(view: (f64, f64), h: f64) -> [f64; 4] {
        let (x, w) = if view.0 >= 1100.0 {
            (view.0 - 16.0 - 540.0, 540.0)
        } else {
            let w = (view.0 - 32.0).min(760.0);
            ((view.0 - w) / 2.0, w)
        };
        [x, view.1 - 18.0 - h, w, h]
    }

    /// `press`: what the last drawn panel has at `(px, py)`. The fold is the panel's own.
    pub fn press(&mut self, px: f64, py: f64) -> Option<IliacPress> {
        let hit = self.hits.iter().rev().find(|(r, _)| in_rect(*r, px, py))?.1.clone();
        match hit {
            Hit::Fold => {
                self.collapsed = !self.collapsed;
                None
            }
            Hit::Press(p) => Some(p),
        }
    }

    /// `render`: draws `m` at the bottom of `view`. Answers the panel's box.
    pub fn draw(&mut self, out: &mut Quads, m: &IliacModel, font: &Font, view: (f64, f64)) -> [f64; 4] {
        // measure once with nothing drawn, then draw at the measured height
        let mut scratch = Quads::new();
        let mut hits = Vec::new();
        let h = self.lay(&mut scratch, &mut hits, m, font, Self::frame(view, 0.0));
        let frame = Self::frame(view, h);
        let mut hits = Vec::new();
        self.lay(out, &mut hits, m, font, frame);
        self.hits = hits;
        frame
    }

    fn lay(&self, out: &mut Quads, hits: &mut Vec<([f64; 4], Hit)>, m: &IliacModel, font: &Font, f: [f64; 4]) -> f64 {
        let kit = Kit::new(Dress::new(Skin::EnhancedPlus, None), self.kit_art);
        let mut p = Pen { out, font, kit: &kit, backs: &self.backs, hits };
        // the window is painted under everything once its height is known: draw into a list, then put it first
        let mut body = Quads::new();
        std::mem::swap(p.out, &mut body);
        let (x0, w) = (f[0] + 14.0, f[2] - 28.0);
        // the header band: 7 px 12 px 6 px around 14 px words, a 2 px groove under it
        let head = [f[0] + 2.0, f[1] + 2.0, f[2] - 4.0, 39.0];
        kit.paint(p.out, Role::Header, rect(head), Look::REST);
        text(p.out, font, &m.title.to_uppercase(), x0 + 2.0, f[1] + 16.0, 14.0, rgb(0x050608, 1.0));
        text(p.out, font, &m.title.to_uppercase(), x0, f[1] + 14.0, 14.0, rgb(0xefe0b8, 1.0));
        let fold = [x0 + w - 24.0, f[1] + 9.0, 24.0, 24.0];
        p.button(fold, if self.collapsed { "+" } else { "-" }, Kind::Plain, true, Some(Hit::Fold));
        let mut y = f[1] + 49.0;
        if let Some(n) = &m.note {
            for l in wrap(font, n, 12.0, w) {
                text(p.out, font, &l, x0, mid(y, 16.2, 12.0), 12.0, DIM);
                y += 16.2;
            }
        }
        y += 6.0;
        if !self.collapsed {
            y = self.body(&mut p, m, x0, y, w);
        }
        // the line: 3 px 0 3 px 8 px around 14 px words, its tone's rule at the left
        let tone_c = match m.tone {
            Some(Tone::Warn) | Some(Tone::Lost) => rgb(0xffc4bb, 1.0),
            Some(Tone::Won) | Some(Tone::Turn) => GOLD,
            Some(Tone::Wait) => rgb(0xd8cfae, 1.0),
            None => WORD,
        };
        let lines = wrap(font, &m.message, 14.0, w - 11.0);
        let mh = lines.len() as f64 * 18.9 + 6.0;
        let (band, rule) = match m.tone {
            Some(Tone::Warn) | Some(Tone::Lost) => (Some(rgb(0x781e14, 0.3)), rgb(0xb83a2e, 1.0)),
            Some(Tone::Turn) | Some(Tone::Won) => (None, GOLD),
            Some(Tone::Wait) => (Some([0.0; 4]), rgb(0x7a5424, 1.0)),
            None => (Some([0.0; 4]), [0.0; 4]),
        };
        match band {
            Some(b) => fill(p.out, [x0, y, w, mh], b),
            // linear-gradient(90deg, rgba(243,207,134,0.13), transparent 85%), in bands
            None => {
                let n = 32.0;
                let span = w * 0.85;
                for k in 0..32 {
                    let a = 0.13 * (1.0 - (f64::from(k) + 0.5) / n);
                    fill(p.out, [x0 + span * f64::from(k) / n, y, span / n, mh], rgb(0xf3cf86, a));
                }
            }
        }
        fill(p.out, [x0, y, 3.0, mh], rule);
        for (i, l) in lines.iter().enumerate() {
            let ly = mid(y + 3.0 + i as f64 * 18.9, 18.9, 14.0);
            text_shadow(p.out, font, l, x0 + 11.0, ly, 14.0, tone_c);
        }
        y += mh + 8.0;
        // the presses, wrapping; a quiet or warn press stands at the row's end
        let mut bx = x0;
        for a in &m.actions {
            let bw = (text_w(font, &a.label, 13.0) + 24.0).round();
            if matches!(a.kind, Kind::Quiet | Kind::Warn) && bx + bw <= x0 + w {
                bx = x0 + w - bw;
            }
            if bx > x0 && bx + bw > x0 + w {
                bx = x0;
                y += 33.5;
            }
            let press = Some(Hit::Press(IliacPress::Action(a.id.clone())));
            p.button([bx, y, bw, 27.5], &a.label, a.kind, a.enabled, press);
            bx += bw + 6.0;
        }
        y += 27.5 + 8.0;
        if !m.log.is_empty() {
            let lh = 2.0 + 4.0 + m.log.len().min(4) as f64 * 16.0 + 4.0;
            kit.paint(p.out, Role::Footer, rect([x0, y, w, lh]), Look::REST);
            for (i, l) in m.log.iter().rev().take(4).rev().enumerate() {
                text(
                    p.out,
                    font,
                    &ellipsis(font, l, 12.0, w),
                    x0,
                    mid(y + 6.0 + i as f64 * 16.0, 16.0, 12.0),
                    12.0,
                    DIM,
                );
            }
            y += lh;
        }
        let h = (y + 10.0 + 2.0 - f[1]).round();
        std::mem::swap(p.out, &mut body);
        kit.paint(p.out, Role::Window, rect([f[0], f[1], f[2], h]), Look::REST);
        p.out.extend(body);
        h
    }

    fn body(&self, p: &mut Pen, m: &IliacModel, x0: f64, mut y: f64, w: f64) -> f64 {
        let font = p.font;
        if m.phase == Phase::Setup {
            y = self.options(p, "YOUR DECK", &m.decks, IliacPress::Deck, x0, y, w);
            if !m.foes.is_empty() {
                y = self.options(p, "PLAY AGAINST", &m.foes, IliacPress::Foe, x0, y, w);
            }
            if let Some(b) = &m.board {
                let h = b.len() as f64 * 13.0 + 12.0;
                p.plate([x0, y, w, h], EDGE);
                for (i, l) in b.iter().enumerate() {
                    text(p.out, font, l, x0 + 8.0, y + 6.0 + i as f64 * 13.0, 10.0, WORD);
                }
                y += h + 8.0;
            }
            let mut bx = x0;
            let bw = ((w - 6.0) / 2.0).floor();
            for (s, name, why, press) in [
                (
                    &m.ranked,
                    "Ranked",
                    "Counts on the season board. Uses your realm character's cards.",
                    IliacPress::Ranked,
                ),
                (&m.keeps, "Play for a card", "The loser pays one from their deck", IliacPress::Keeps),
            ] {
                let Some(s) = s else { continue };
                let r = [bx, y, bw, 34.0];
                p.plate(r, if s.on { GOLD } else { rgb(0x5a5446, 1.0) });
                border(p.out, [r[0] + 6.0, r[1] + 11.0, 12.0, 12.0], 2.0, if s.on { GOLD } else { rgb(0x7a7260, 1.0) });
                if s.on {
                    fill(p.out, [r[0] + 8.0, r[1] + 13.0, 8.0, 8.0], BRASS);
                }
                let a = if s.enabled { 1.0 } else { 0.55 };
                text_shadow(p.out, font, name, r[0] + 24.0, r[1] + 5.0, 11.0, [WORD[0], WORD[1], WORD[2], a]);
                let why = ellipsis(font, s.why.as_deref().unwrap_or(why), 9.0, bw - 30.0);
                text(p.out, font, &why, r[0] + 24.0, r[1] + 20.0, 9.0, [DIM[0], DIM[1], DIM[2], a]);
                if s.enabled {
                    p.hits.push((r, Hit::Press(press)));
                }
                bx += bw + 6.0;
            }
            if m.ranked.is_some() || m.keeps.is_some() {
                y += 40.0;
            }
            return y;
        }
        if let Some(o) = m.outcome {
            let c = match o {
                Outcome::Won => GOLD,
                Outcome::Lost => RED,
                _ => WORD,
            };
            let word = verdict_word(o).to_uppercase();
            let tw = text_w(font, &word, 18.0);
            text_shadow(p.out, font, &word, x0 + (w - tw) / 2.0, y + 4.0, 18.0, c);
            y += 30.0;
        }
        if !m.dealt {
            return y;
        }
        // the bar: the turn track's diamonds at the left, the magicka gems at the right, 11 px caps
        let bar = 14.8;
        let ty = mid(y, bar, 11.0);
        let mut tx = x0 + text(p.out, font, "TURN", x0, ty, 11.0, DIM) + 6.0;
        let reached = m.turn.min(m.turns);
        for n in 1..=m.turns.min(TRACK_MAX) {
            let (c, ring) = if (m.phase == Phase::Over && n <= reached) || (m.phase != Phase::Over && n < m.turn) {
                (rgb(0x7a5424, 1.0), None)
            } else if m.phase != Phase::Over && n == m.turn {
                (GOLD, None)
            } else {
                (rgb(0x040507, 0.8), Some(rgb(0x5a5446, 1.0)))
            };
            diamond(p.out, (tx + 5.65, y + bar / 2.0), 6.65, rgb(0x050608, 1.0));
            diamond(p.out, (tx + 5.65, y + bar / 2.0), 5.65, ring.unwrap_or(c));
            if ring.is_some() {
                diamond(p.out, (tx + 5.65, y + bar / 2.0), 4.65, c);
            }
            tx += 12.0;
        }
        text_shadow(p.out, font, &format!("{reached}/{}", m.turns), tx + 4.0, ty, 11.0, WORD);
        if !m.spectator {
            let left = (m.magicka - m.spend).max(0);
            let count = format!("{left}/{}", m.magicka);
            let gems = m.magicka.min(GEMS_MAX) as f64;
            let cw = text_w(font, &count, 11.0);
            let mut gx = x0 + w - cw - 6.0 - (gems * 12.0 - 4.0);
            let lw = text_w(font, "MAGICKA", 11.0);
            text(p.out, font, "MAGICKA", gx - 6.0 - lw, ty, 11.0, DIM);
            for k in 0..m.magicka.min(GEMS_MAX) {
                gem(p.out, gx, y + 1.4, k < left);
                gx += 12.0;
            }
            text_shadow(p.out, font, &count, x0 + w - cw, ty, 11.0, WORD);
        }
        y += bar + 6.1;
        // the other player: the name, their hand's backs, the counts, the committed chip
        let (name, hand, deck, committed) = &m.them;
        let name = ellipsis(font, name, 13.0, w / 3.0);
        let fy = mid(y, 17.5, 13.0);
        let mut fx = x0 + text_shadow(p.out, font, &name, x0, fy, 13.0, WORD) + 8.0;
        for _ in 0..(*hand).min(BACKS_MAX) {
            border(p.out, [fx - 1.0, y + 1.2, 11.0, 15.0], 1.0, rgb(0x050608, 1.0));
            fill(p.out, [fx, y + 2.2, 9.0, 13.0], rgb(0x16384a, 1.0));
            border(p.out, [fx, y + 2.2, 9.0, 13.0], 1.0, rgb(0xc9a24a, 1.0));
            fx += 7.0;
        }
        fx += 2.0 + 8.0;
        fx += text(p.out, font, &format!("{hand} in hand - {deck} in deck"), fx, mid(y, 17.5, 12.0), 12.0, DIM);
        if *committed {
            let tw = text_w(font, "COMMITTED", 11.0);
            let c = [fx + 8.0, y + 1.3, tw + 12.0, 14.8];
            border(p.out, [c[0] - 1.0, c[1] - 1.0, c[2] + 2.0, c[3] + 2.0], 1.0, rgb(0x050608, 1.0));
            fill(p.out, c, rgb(0x543e16, 0.65));
            border(p.out, c, 1.0, rgb(0x7a5424, 1.0));
            text(p.out, font, "COMMITTED", c[0] + 6.0, mid(c[1], c[3], 11.0), 11.0, GOLD);
        }
        y += 17.5 + 6.0;
        // the holdings: a panel each, 4 px 5 px 5 px inside a 2 px edge
        let n = m.holdings.len().max(1) as f64;
        let hw = ((w - 6.0 * (n - 1.0)) / n).floor();
        let lane_w = card_w(LANE_CARD_H);
        let per_row = (((hw - 14.0 + 3.0) / (lane_w + 3.0)).floor() as usize).max(1);
        let lane_h = |count: usize| ((count.max(1)).div_ceil(per_row)) as f64 * (LANE_CARD_H + 4.0) - 4.0;
        let mut tallest: f64 = 0.0;
        for (h, hd) in m.holdings.iter().enumerate() {
            let hx = x0 + h as f64 * (hw + 6.0);
            let theirs = hd.theirs.len() + hd.open[1].min(SLOTS_MAX);
            let mine = hd.mine.len() + hd.staged.len() + hd.open[0].min(SLOTS_MAX);
            let bh = 6.0 + PLACE_CARD_H + 4.0 + lane_h(theirs) + 4.0 + 21.5 + 4.1 + lane_h(mine) + 6.9;
            tallest = tallest.max(bh);
            let r = [hx, y, hw, bh];
            if hd.target {
                p.halo(r);
                p.hits.push((r, Hit::Press(IliacPress::Hold(h))));
            }
            p.kit.paint(p.out, Role::Panel, rect(r), Look::REST);
            let lead = if m.spectator { None } else { hd.lead };
            match lead {
                Some(Lead::Mine) => fill(p.out, [hx, y, hw, 2.0], GOLD),
                Some(Lead::Theirs) => fill(p.out, [hx, y, hw, 2.0], RED),
                None => {}
            }
            let (cx, cy) = (hx + 7.0, y + 6.0);
            let place = Face { id: hd.id.clone(), name: hd.name.clone(), ..Face::default() };
            p.card(&place, cx, cy, PLACE_CARD_H, 1.0, false, None);
            let name_c = match lead {
                Some(Lead::Mine) => GOLD,
                Some(Lead::Theirs) => rgb(0xff9a8a, 1.0),
                None => rgb(0xefe0b8, 1.0),
            };
            let wx = cx + card_w(PLACE_CARD_H) + 5.0;
            let ww = hx + hw - 7.0 - wx;
            text_shadow(p.out, font, &ellipsis(font, &hd.name, 13.0, ww), wx, mid(cy, 17.5, 13.0), 13.0, name_c);
            for (i, l) in wrap(font, &hd.text, 11.0, ww).iter().take(2).enumerate() {
                text(p.out, font, l, wx, mid(cy + 17.6 + i as f64 * 13.75, 13.75, 11.0), 11.0, DIM);
            }
            let mut ly = cy + PLACE_CARD_H + 4.0;
            ly = self.lane(p, &hd.theirs, &[], hd.open[1], cx, ly, per_row) + 4.0;
            // the duel: each side's power in a chip, the one ahead in brass, the sides' words between
            let (p0, p1) = (hd.power[0].to_string(), hd.power[1].to_string());
            let chip = |s: &str| (text_w(font, s, 13.0) + 12.0).max(24.0);
            let (s0, s1) = (m.sides[0].to_uppercase(), m.sides[1].to_uppercase());
            let parts =
                [chip(&p0), text_w(font, &s0, 11.0), text_w(font, "-", 11.0), text_w(font, &s1, 11.0), chip(&p1)];
            let dw: f64 = dfo_js::sum(parts.iter().copied()) + 4.0 * 5.0;
            let mut dx = (hx + (hw - dw) / 2.0).round();
            let wy = mid(ly, 21.5, 11.0);
            for (k, s) in [(0usize, &p0), (1, &s0), (2, &"-".to_string()), (3, &s1), (4, &p1)] {
                if k % 4 != 0 {
                    text(p.out, font, s, dx, wy, 11.0, DIM);
                    dx += parts[k] + 5.0;
                    continue;
                }
                let ahead = lead == Some(if k == 0 { Lead::Mine } else { Lead::Theirs });
                let c = [dx, ly, parts[k], 21.5];
                p.kit.paint(p.out, Role::Chip, rect(c), Look::REST);
                if ahead {
                    let [x, yy, cw, ch] = c;
                    fill(p.out, [x, yy, cw, 2.0], GOLD);
                    fill(p.out, [x, yy + 2.0, 2.0, ch - 4.0], BRASS);
                    fill(p.out, [x + cw - 2.0, yy + 2.0, 2.0, ch - 4.0], rgb(0x7a5424, 1.0));
                    fill(p.out, [x, yy + ch - 2.0, cw, 2.0], rgb(0x5c3f1a, 1.0));
                }
                let tw = text_w(font, s, 13.0);
                let ink = if ahead { GOLD } else { WORD };
                text_shadow(p.out, font, s, dx + (parts[k] - tw) / 2.0, mid(ly, 21.5, 13.0), 13.0, ink);
                dx += parts[k] + 5.0;
            }
            ly += 21.5 + 4.1;
            self.lane(p, &hd.mine, &hd.staged, hd.open[0], cx, ly, per_row);
        }
        y += tallest + 6.1;
        if !m.spectator {
            // the tray: a well, 10 px 8 px 6 px inside a 2 px edge, the cards on its floor
            let hand_w = card_w(HAND_CARD_H);
            let per = (((w - 20.0 + 6.0) / (hand_w + 6.0)).floor() as usize).max(1);
            let rows = m.hand.len().max(1).div_ceil(per) as f64;
            let th = rows * HAND_CARD_H + (rows - 1.0) * 10.0 + 20.0;
            p.kit.paint(p.out, Role::Well, rect([x0, y, w, th]), Look::REST);
            if m.hand.is_empty() {
                text(p.out, font, "No cards in hand.", x0 + 10.0, y + th / 2.0 - 6.0, 12.0, DIM);
            }
            for (i, c) in m.hand.iter().enumerate() {
                let cx = x0 + 10.0 + (i % per) as f64 * (hand_w + 6.0);
                let lift = if c.picked { 8.0 } else { 0.0 };
                let cy = y + 12.0 + (i / per) as f64 * (HAND_CARD_H + 10.0) - lift;
                let off = !c.staged && !c.playable && !c.picked;
                let alpha = if c.staged {
                    0.3
                } else if off {
                    0.45
                } else {
                    1.0
                };
                if c.picked {
                    p.halo([cx, cy, hand_w, HAND_CARD_H]);
                }
                let press = (c.playable || c.picked).then_some(IliacPress::Pick(i));
                p.card(&c.face, cx, cy, HAND_CARD_H, alpha, off, press);
            }
            y += th + 6.0;
        }
        y
    }

    #[allow(clippy::too_many_arguments)]
    fn lane(&self, p: &mut Pen, cards: &[Face], staged: &[Face], open: usize, x: f64, y: f64, per_row: usize) -> f64 {
        let lw = card_w(LANE_CARD_H);
        let mut i = 0;
        let at = |i: usize| (x + (i % per_row) as f64 * (lw + 3.0), y + (i / per_row) as f64 * (LANE_CARD_H + 4.0));
        for c in cards {
            let (cx, cy) = at(i);
            p.card(c, cx, cy, LANE_CARD_H, 1.0, false, None);
            i += 1;
        }
        for c in staged {
            let (cx, cy) = at(i);
            let press = c.staged.map(IliacPress::Unstage);
            p.card(&Face { power: None, ..c.clone() }, cx, cy, LANE_CARD_H, 0.85, false, press);
            i += 1;
        }
        for _ in 0..open.min(SLOTS_MAX) {
            let (cx, cy) = at(i);
            fill(p.out, [cx, cy, lw, LANE_CARD_H], rgb(0x040507, 0.35));
            border(p.out, [cx, cy, lw, LANE_CARD_H], 1.0, rgb(0xa39880, 0.22));
            i += 1;
        }
        y + (i.max(1)).div_ceil(per_row) as f64 * (LANE_CARD_H + 4.0) - 4.0
    }

    #[allow(clippy::too_many_arguments)]
    fn options(
        &self,
        p: &mut Pen,
        head: &str,
        items: &[Choice],
        press: fn(usize) -> IliacPress,
        x0: f64,
        mut y: f64,
        w: f64,
    ) -> f64 {
        let font = p.font;
        text(p.out, font, head, x0, y, 10.0, DIM);
        y += 15.0;
        let cols = (((w + 6.0) / 156.0).floor() as usize).max(1);
        let cw = ((w - 6.0 * (cols as f64 - 1.0)) / cols as f64).floor();
        for (i, c) in items.iter().enumerate() {
            let r = [x0 + (i % cols) as f64 * (cw + 6.0), y + (i / cols) as f64 * 36.0, cw, 30.0];
            p.plate(r, if c.chosen { GOLD } else { rgb(0x5a5446, 1.0) });
            let name = ellipsis(font, &c.name, 11.0, cw - 14.0);
            text_shadow(p.out, font, &name, r[0] + 8.0, r[1] + 4.0, 11.0, if c.chosen { GOLD } else { WORD });
            let word = if c.paid { Some("HAS PAID A CARD TONIGHT".to_string()) } else { c.word.clone() };
            if let Some(wd) = word {
                let bad = c.paid || head == "YOUR DECK";
                text(
                    p.out,
                    font,
                    &ellipsis(font, &wd, 9.0, cw - 14.0),
                    r[0] + 8.0,
                    r[1] + 18.0,
                    9.0,
                    if bad { rgb(0xffb4a6, 1.0) } else { DIM },
                );
            }
            p.hits.push((r, Hit::Press(press(i))));
        }
        y + (items.len().max(1)).div_ceil(cols) as f64 * 36.0 + 6.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(held: [Option<usize>; 3], winner: Option<usize>, by_holdings: bool) -> GameResult {
        GameResult { held, total: [12, 9], winner, by_holdings }
    }

    #[test]
    fn the_result_is_said_as_the_js_says_it() {
        assert_eq!(result_line(None, 0, Some("won-left")), "Your opponent concedes. You win.");
        assert_eq!(
            result_line(Some(&r([Some(0), Some(0), Some(1)], Some(0), true)), 0, None),
            "You win - 2 of three holdings held."
        );
        assert_eq!(
            result_line(Some(&r([Some(0), Some(1), None], Some(1), false)), 0, None),
            "You lose on power, 12 to 9."
        );
        assert_eq!(
            result_line(Some(&r([Some(0), Some(1), None], None, false)), 0, None),
            "A draw: 1 holdings each, and 12 power to 9."
        );
    }

    #[test]
    fn lead_and_outcome() {
        assert_eq!(holding_lead(None, 0, 1, [3, 5]), Some(Lead::Mine));
        assert_eq!(holding_lead(None, 0, 0, [3, 3]), None);
        assert_eq!(holding_lead(Some(&r([Some(1), None, None], None, true)), 0, 0, [9, 0]), Some(Lead::Theirs));
        assert_eq!(iliac_outcome(None, None, Some("void")), None);
        assert_eq!(iliac_outcome(Some(&r([None; 3], Some(1), true)), Some(1), None), Some(Outcome::Won));
    }

    #[test]
    fn board_lines_name_the_champion_or_the_need() {
        let b = Board { season: Some((3, 12)), me: Some((1510, 1)), ..Board::default() };
        assert_eq!(
            board_lines(&b),
            [
                "Season 3, day 12.",
                "No ranked game has been played this season.",
                "No Iliac Champion yet. The top player needs 10 games against 5 different players.",
                "Your rating 1510, 1 game this season.",
            ]
        );
    }
}
