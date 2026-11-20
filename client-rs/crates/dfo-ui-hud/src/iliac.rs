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

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, ellipsis, fill, in_rect, rgb, text, text_shadow, text_w, wrap};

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
/// `ILIAC_CARD_ASPECT` (render/iliacCardFaces.js): a card's width over its height.
pub const CARD_ASPECT: f64 = 0.7;
/// The rules' ceilings: a hand's most, the magicka's, the turns, a side's room.
pub const BACKS_MAX: usize = 7;
pub const GEMS_MAX: i64 = 10;
pub const TRACK_MAX: u32 = 6;
pub const SLOTS_MAX: usize = 4;

const PANEL_BG: [f64; 4] = rgb(0x2a2f24, 1.0);
const BRASS: [f64; 4] = rgb(0xc08a3e, 1.0);
/// The kit's frame edge on the classic skin.
const EDGE: [f64; 4] = rgb(0xe9e4d9, 1.0);
const GOLD: [f64; 4] = rgb(0xf3cf86, 1.0);
const WORD: [f64; 4] = rgb(0xefe8d6, 1.0);
const DIM: [f64; 4] = rgb(0xa39880, 1.0);
const RED: [f64; 4] = rgb(0xe0584a, 1.0);
const WELL: [f64; 4] = rgb(0x1c2019, 1.0);

fn card_w(h: f64) -> f64 {
    (h * CARD_ASPECT).round()
}

/// The panel and its last drawn hit boxes.
#[derive(Debug, Clone, Default)]
pub struct IliacPanel {
    /// The header's fold: the table's words put away so the cloth shows.
    pub collapsed: bool,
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
    hits: &'a mut Vec<([f64; 4], Hit)>,
}

impl Pen<'_> {
    fn plate(&mut self, r: [f64; 4], edge: [f64; 4]) {
        fill(self.out, r, WELL);
        border(self.out, r, 2.0, edge);
    }

    fn card(&mut self, f: &Face, x: f64, y: f64, h: f64, cls_alpha: f64, press: Option<IliacPress>) {
        let w = card_w(h);
        let r = [x, y, w, h];
        if f.id.is_none() {
            // the back: a blue field in a gold rule, a compass rose at its heart
            fill(self.out, r, rgb(0x16384a, cls_alpha));
            border(self.out, r, 1.0, rgb(0x050608, 1.0));
            border(self.out, [x + 3.0, y + 3.0, w - 6.0, h - 6.0], 1.0, rgb(0xc9a24a, cls_alpha));
            let (cx, cy, rr) = (x + w / 2.0, y + h / 2.0, (w.min(h) * 0.3).floor());
            fill(self.out, [cx - 1.0, cy - rr, 2.0, rr * 2.0], rgb(0xe0b070, cls_alpha));
            fill(self.out, [cx - rr, cy - 1.0, rr * 2.0, 2.0], rgb(0xe0b070, cls_alpha));
            fill(self.out, [cx - 2.0, cy - 2.0, 4.0, 4.0], rgb(0xf3cf86, cls_alpha));
        } else {
            fill(self.out, r, rgb(0xf4ecd8, cls_alpha));
            border(self.out, r, 1.0, rgb(0x050608, 1.0));
            let size = if h >= HAND_CARD_H { 9.0 } else { 7.0 };
            let mut ly = y + 3.0;
            for l in wrap(self.font, &f.name, size, w - 4.0).iter().take(((h - 6.0) / (size + 2.0)) as usize) {
                text(self.out, self.font, l, x + 2.0, ly, size, rgb(0x1a1a1a, cls_alpha));
                ly += size + 2.0;
            }
        }
        if f.down {
            fill(self.out, r, rgb(0x080a10, 0.62));
            border(self.out, r, 1.0, rgb(0xc9a24a, 1.0));
        }
        if f.staged.is_some() {
            border(self.out, [x - 3.0, y - 3.0, w + 6.0, h + 6.0], 1.0, GOLD);
        }
        if let (Some(p), Some(base)) = (f.power, f.base_power) {
            let bg = if p > base {
                rgb(0x2f7a43, 1.0)
            } else if p < base {
                rgb(0x4a1a12, 1.0)
            } else {
                rgb(0x8e2a1c, 1.0)
            };
            let s = p.to_string();
            let pw = text_w(self.font, &s, 9.0).max(8.0) + 6.0;
            let pr = [x + w + 3.0 - pw, y + h - 11.0, pw, 14.0];
            fill(self.out, pr, bg);
            text(self.out, self.font, &s, pr[0] + 3.0, pr[1] + 2.5, 9.0, rgb(0xfff6ee, 1.0));
        }
        if let Some(p) = press {
            self.hits.push((r, Hit::Press(p)));
        }
    }

    fn button(&mut self, r: [f64; 4], label: &str, kind: Kind, enabled: bool, press: Option<Hit>) {
        let (bg, edge, ink) = match kind {
            Kind::Primary => (rgb(0xefede8, 1.0), EDGE, rgb(0xd8d0b8, 1.0)),
            Kind::Warn => (rgb(0x3a1410, 1.0), rgb(0xb83a2e, 1.0), rgb(0xffc4bb, 1.0)),
            Kind::Quiet => (rgb(0x1c2019, 1.0), EDGE, WORD),
            Kind::Plain => (rgb(0xefede8, 1.0), EDGE, rgb(0xd8d0b8, 1.0)),
        };
        let a = if enabled { 1.0 } else { 0.45 };
        fill(self.out, r, [bg[0], bg[1], bg[2], a]);
        border(self.out, r, 2.0, [edge[0], edge[1], edge[2], a]);
        let tw = text_w(self.font, label, 11.0);
        text_shadow(
            self.out,
            self.font,
            label,
            r[0] + (r[2] - tw) / 2.0,
            r[1] + (r[3] - 11.0) / 2.0,
            11.0,
            [ink[0], ink[1], ink[2], a],
        );
        if enabled {
            if let Some(h) = press {
                self.hits.push((r, h));
            }
        }
    }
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
        let mut p = Pen { out, font, hits };
        let start = p.out.len();
        let (x0, w) = (f[0] + 12.0, f[2] - 24.0);
        let mut y = f[1] + 8.0;
        // the window: drawn first, sized after
        p.out.push(dfo_ui::Quad {
            tex: None,
            x: f[0],
            y: f[1],
            w: f[2],
            h: f[3],
            uv: dfo_ui::FULL_UV,
            color: PANEL_BG,
        });
        // the header and its fold
        text_shadow(p.out, font, &m.title.to_uppercase(), x0, y + 6.0, 12.0, WORD);
        let fold = [x0 + w - 24.0, y, 24.0, 24.0];
        p.button(fold, if self.collapsed { "+" } else { "-" }, Kind::Quiet, true, Some(Hit::Fold));
        fill(p.out, [f[0], f[1] + 38.0, f[2], 2.0], EDGE);
        y = f[1] + 50.0;
        if let Some(n) = &m.note {
            for l in wrap(font, n, 10.0, w) {
                text(p.out, font, &l, x0, y + 3.0, 10.0, DIM);
                y += 16.0;
            }
            y += 6.0;
        }
        if !self.collapsed {
            y = self.body(&mut p, m, x0, y, w);
        }
        // the line
        let tone_c = match m.tone {
            Some(Tone::Warn) | Some(Tone::Lost) => rgb(0xffc4bb, 1.0),
            Some(Tone::Won) => GOLD,
            Some(Tone::Wait) => DIM,
            _ => WORD,
        };
        let lines = wrap(font, &m.message, 11.0, w - 12.0);
        let mh = lines.len() as f64 * 14.0 + 8.0;
        let (band, rule) = match m.tone {
            Some(Tone::Warn) | Some(Tone::Lost) => (rgb(0x781e14, 0.3), rgb(0xb83a2e, 1.0)),
            Some(Tone::Turn) | Some(Tone::Won) => (rgb(0xf3cf86, 0.07), GOLD),
            Some(Tone::Wait) => ([0.0; 4], BRASS),
            None => ([0.0; 4], [0.0; 4]),
        };
        fill(p.out, [x0, y, w, mh], band);
        fill(p.out, [x0, y, 3.0, mh], rule);
        for (i, l) in lines.iter().enumerate() {
            text(p.out, font, l, x0 + 8.0, y + 4.0 + i as f64 * 14.0, 11.0, tone_c);
        }
        y += mh + 6.0;
        // the presses, wrapping
        let mut bx = x0;
        for a in &m.actions {
            let bw = text_w(font, &a.label, 11.0) + 20.0;
            // a quiet press stands at the row's end (the kit's margin-left: auto)
            if a.kind == Kind::Quiet && bx + bw <= x0 + w {
                bx = x0 + w - bw;
            }
            if bx > x0 && bx + bw > x0 + w {
                bx = x0;
                y += 28.0;
            }
            p.button(
                [bx, y, bw, 24.0],
                &a.label,
                a.kind,
                a.enabled,
                Some(Hit::Press(IliacPress::Action(a.id.clone()))),
            );
            bx += bw + 6.0;
        }
        y += 32.0;
        if !m.log.is_empty() {
            fill(p.out, [x0, y, w, 2.0], EDGE);
            y += 8.0;
        }
        for l in &m.log {
            text(p.out, font, &ellipsis(font, l, 10.0, w), x0, y, 10.0, DIM);
            y += 16.0;
        }
        let h = y + 8.0 - f[1];
        if let Some(q) = p.out.get_mut(start) {
            q.h = h;
        }
        border(p.out, [f[0], f[1], f[2], h], 2.0, EDGE);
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
        // the turn track and the gems
        let mut tx = x0;
        tx += text(p.out, font, "TURN", tx, y + 2.0, 10.0, DIM) + 6.0;
        let reached = m.turn.min(m.turns);
        for n in 1..=m.turns.min(TRACK_MAX) {
            let c = if m.phase == Phase::Over {
                if n <= reached {
                    rgb(0x7a5424, 1.0)
                } else {
                    rgb(0x040507, 0.8)
                }
            } else if n < m.turn {
                rgb(0x7a5424, 1.0)
            } else if n == m.turn {
                GOLD
            } else {
                rgb(0x040507, 0.8)
            };
            fill(p.out, [tx, y + 3.0, 8.0, 8.0], c);
            border(p.out, [tx, y + 3.0, 8.0, 8.0], 1.0, rgb(0x5a5446, 1.0));
            tx += 12.0;
        }
        tx += 2.0 + text_shadow(p.out, font, &format!("{reached}/{}", m.turns), tx + 2.0, y + 1.0, 11.0, WORD);
        if !m.spectator {
            let left = (m.magicka - m.spend).max(0);
            // right-aligned, as the bar's space-between puts it
            let count = format!("{left}/{}", m.magicka);
            let span = text_w(font, "MAGICKA", 10.0)
                + 6.0
                + m.magicka.min(GEMS_MAX) as f64 * 12.0
                + 2.0
                + text_w(font, &count, 11.0);
            let mut gx = x0 + w - span;
            gx += text(p.out, font, "MAGICKA", gx, y + 2.0, 10.0, DIM) + 6.0;
            for k in 0..m.magicka.min(GEMS_MAX) {
                fill(p.out, [gx, y + 1.0, 8.0, 12.0], if k < left { rgb(0x6f8fe6, 1.0) } else { rgb(0x344068, 1.0) });
                gx += 12.0;
            }
            text_shadow(p.out, font, &count, gx + 2.0, y + 1.0, 11.0, WORD);
        }
        y += 22.0;
        // the other player
        let (name, hand, deck, committed) = &m.them;
        let mut fx = x0 + text_shadow(p.out, font, &ellipsis(font, name, 12.0, w / 3.0), x0, y, 12.0, WORD) + 8.0;
        for _ in 0..(*hand).min(BACKS_MAX) {
            fill(p.out, [fx, y, 9.0, 13.0], rgb(0x16384a, 1.0));
            border(p.out, [fx, y, 9.0, 13.0], 1.0, rgb(0xc9a24a, 1.0));
            fx += 7.0;
        }
        fx += 8.0 + text(p.out, font, &format!("{hand} in hand - {deck} in deck"), fx + 6.0, y + 2.0, 10.0, DIM);
        if *committed {
            let tw = text_w(font, "COMMITTED", 10.0);
            fill(p.out, [fx + 8.0, y, tw + 12.0, 14.0], rgb(0x543e16, 0.65));
            text(p.out, font, "COMMITTED", fx + 14.0, y + 2.0, 10.0, GOLD);
        }
        y += 22.0;
        // the holdings
        let n = m.holdings.len().max(1) as f64;
        let hw = ((w - 6.0 * (n - 1.0)) / n).floor();
        let lane_w = card_w(LANE_CARD_H);
        let per_row = (((hw - 10.0 + 3.0) / (lane_w + 3.0)).floor() as usize).max(1);
        let lane_h = |count: usize| ((count.max(1)).div_ceil(per_row)) as f64 * (LANE_CARD_H + 3.0);
        let mut tallest: f64 = 0.0;
        for (h, hd) in m.holdings.iter().enumerate() {
            let hx = x0 + h as f64 * (hw + 6.0);
            let theirs = hd.theirs.len() + hd.open[1].min(SLOTS_MAX);
            let mine = hd.mine.len() + hd.staged.len() + hd.open[0].min(SLOTS_MAX);
            let bh = 10.0 + PLACE_CARD_H + 4.0 + lane_h(theirs) + 4.0 + 16.0 + 4.0 + lane_h(mine);
            tallest = tallest.max(bh);
            let mut edge = EDGE;
            if !m.spectator {
                match hd.lead {
                    Some(Lead::Mine) => edge = GOLD,
                    Some(Lead::Theirs) => edge = RED,
                    None => {}
                }
            }
            let r = [hx, y, hw, bh];
            if hd.target {
                border(p.out, [hx - 3.0, y - 3.0, hw + 6.0, bh + 6.0], 2.0, GOLD);
                p.hits.push((r, Hit::Press(IliacPress::Hold(h))));
            }
            p.plate(r, EDGE);
            fill(p.out, [hx, y, hw, 2.0], edge);
            let pw = card_w(PLACE_CARD_H);
            p.card(
                &Face { id: hd.id.clone(), name: hd.name.clone(), ..Face::default() },
                hx + 5.0,
                y + 5.0,
                PLACE_CARD_H,
                1.0,
                None,
            );
            let name_c = match hd.lead {
                Some(Lead::Mine) => GOLD,
                Some(Lead::Theirs) => RED,
                None => rgb(0xefe0b8, 1.0),
            };
            let wx = hx + 5.0 + pw + 5.0;
            let ww = hw - (wx - hx) - 5.0;
            text_shadow(p.out, font, &ellipsis(font, &hd.name, 11.0, ww), wx, y + 5.0, 11.0, name_c);
            for (i, l) in wrap(font, &hd.text, 9.0, ww).iter().take(3).enumerate() {
                text(p.out, font, l, wx, y + 19.0 + i as f64 * 11.0, 9.0, DIM);
            }
            let mut ly = y + 5.0 + PLACE_CARD_H + 4.0;
            ly = self.lane(p, &hd.theirs, &[], hd.open[1], hx + 5.0, ly, per_row);
            // the duel
            // the duel: each side's power in a chip, the one ahead in gold
            let words = format!("{} - {}", m.sides[0].to_uppercase(), m.sides[1].to_uppercase());
            let (p0, p1) = (hd.power[0].to_string(), hd.power[1].to_string());
            let chip = |s: &str| (text_w(font, s, 11.0) + 8.0).max(24.0);
            let dw = chip(&p0) + 5.0 + text_w(font, &words, 10.0) + 5.0 + chip(&p1);
            let mut dx = hx + (hw - dw) / 2.0;
            for (k, s) in [(0, &p0), (1, &words), (2, &p1)] {
                if k == 1 {
                    dx += text(p.out, font, s, dx, ly + 5.0, 10.0, DIM) + 5.0;
                    continue;
                }
                let ahead = hd.lead == Some(if k == 0 { Lead::Mine } else { Lead::Theirs });
                let cw = chip(s);
                fill(p.out, [dx, ly, cw, 20.0], WELL);
                border(p.out, [dx, ly, cw, 20.0], 2.0, if ahead { GOLD } else { EDGE });
                let tw = text_w(font, s, 11.0);
                text_shadow(p.out, font, s, dx + (cw - tw) / 2.0, ly + 4.5, 11.0, if ahead { GOLD } else { WORD });
                dx += cw + 5.0;
            }
            ly += 24.0;
            self.lane(p, &hd.mine, &hd.staged, hd.open[0], hx + 5.0, ly, per_row);
        }
        y += tallest + 8.0;
        if !m.spectator {
            let hand_w = card_w(HAND_CARD_H);
            let per = (((w - 16.0 + 6.0) / (hand_w + 6.0)).floor() as usize).max(1);
            let rows = m.hand.len().max(1).div_ceil(per) as f64;
            let th = rows * (HAND_CARD_H + 10.0) + 16.0;
            p.plate([x0, y, w, th], EDGE);
            if m.hand.is_empty() {
                text(p.out, font, "No cards in hand.", x0 + 10.0, y + th / 2.0 - 5.0, 10.0, DIM);
            }
            for (i, c) in m.hand.iter().enumerate() {
                let cx = x0 + 8.0 + (i % per) as f64 * (hand_w + 6.0);
                let lift = if c.picked { 8.0 } else { 0.0 };
                let cy = y + 10.0 + (i / per) as f64 * (HAND_CARD_H + 10.0) - lift;
                let alpha = if c.staged {
                    0.3
                } else if c.playable || c.picked {
                    1.0
                } else {
                    0.45
                };
                let press = (c.playable || c.picked).then_some(IliacPress::Pick(i));
                p.card(&c.face, cx, cy, HAND_CARD_H, alpha, press);
                if c.picked {
                    border(p.out, [cx - 3.0, cy - 3.0, hand_w + 6.0, HAND_CARD_H + 6.0], 2.0, GOLD);
                }
            }
            y += th + 8.0;
        }
        y
    }

    #[allow(clippy::too_many_arguments)]
    fn lane(&self, p: &mut Pen, cards: &[Face], staged: &[Face], open: usize, x: f64, y: f64, per_row: usize) -> f64 {
        let lw = card_w(LANE_CARD_H);
        let mut i = 0;
        let at = |i: usize| (x + (i % per_row) as f64 * (lw + 3.0), y + (i / per_row) as f64 * (LANE_CARD_H + 3.0));
        for c in cards {
            let (cx, cy) = at(i);
            p.card(c, cx, cy, LANE_CARD_H, 1.0, None);
            i += 1;
        }
        for c in staged {
            let (cx, cy) = at(i);
            let press = c.staged.map(IliacPress::Unstage);
            p.card(&Face { power: None, ..c.clone() }, cx, cy, LANE_CARD_H, 0.85, press);
            i += 1;
        }
        for _ in 0..open.min(SLOTS_MAX) {
            let (cx, cy) = at(i);
            fill(p.out, [cx, cy, lw, LANE_CARD_H], rgb(0x040507, 0.35));
            border(p.out, [cx, cy, lw, LANE_CARD_H], 1.0, rgb(0xa39880, 0.22));
            i += 1;
        }
        y + (i.max(1)).div_ceil(per_row) as f64 * (LANE_CARD_H + 3.0)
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
