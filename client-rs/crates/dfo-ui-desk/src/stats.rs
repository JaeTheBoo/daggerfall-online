//! The stats card (`src/ui/statsCard.js`): the paperdoll card's flip side in the enhanced pack. A Stats button turns
//! the card over to what a swing does (damage, hit, critical, backstab, per swing direction and against four
//! reference foes), the breakdown, defence, resistances, attributes, skills, the felt temperature and the boons.
//!
//! Every number is the rules' (src/combat/combatStats.js `computeCombatStats`, src/systems/spellcast.js `savingChance`,
//! src/ui/armourCard.js `dollArmour`, src/ui/temperatureCard.js's rows), handed in as a [`StatsView`]; this file words and lays it
//! out on the page kit. The 3D turn is kept as its timing ([`flip_edge_ms`]): the face swaps when the card is edge-on.

use crate::plus::{self, bevel, line_top, px, DIM, HI, INK, SOFT};
use dfo_actors::combat::stats::signed;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;

pub const FLIP_MS: f64 = 900.0;
pub const FLIP_MID: f64 = 0.45;
pub const FLIP_PAST: f64 = 6.0;
pub const FLIP_EASE: [f64; 4] = [0.3, 0.7, 0.25, 1.0];

/// `flipEdgeMs`: the moment (ms into the turn) the card is edge-on, where the first leg's eased turn crosses 90
/// degrees.
pub fn flip_edge_ms(ms: f64, [x1, y1, x2, y2]: [f64; 4], mid: f64, past: f64) -> f64 {
    let (ax, bx, cx) = (1.0 - 3.0 * x2 + 3.0 * x1, 3.0 * x2 - 6.0 * x1, 3.0 * x1);
    let (ay, by, cy) = (1.0 - 3.0 * y2 + 3.0 * y1, 3.0 * y2 - 6.0 * y1, 3.0 * y1);
    let want = 90.0 / (90.0 + past);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..40 {
        let s = (lo + hi) / 2.0;
        if ((ay * s + by) * s + cy) * s < want {
            lo = s;
        } else {
            hi = s;
        }
    }
    (ms * mid * ((ax * lo + bx) * lo + cx) * lo + 0.5).floor()
}

/// src/ui/armourCard.js `PART_NAMES`, DFU's BodyParts order.
pub const PART_NAMES: [&str; 7] = ["Head", "Right arm", "Left arm", "Chest", "Hands", "Legs", "Feet"];

/// A damage roll's range and its makings (the headline's).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Damage {
    pub min: i64,
    pub max: i64,
    pub avg: f64,
    pub crit_min: i64,
    pub crit_max: i64,
    pub roll: [i64; 2],
    pub mat_mod: f64,
    pub str_mod: f64,
    pub two_handed: bool,
    pub prof: f64,
    pub racial: f64,
}

/// The hit roll's terms (percentage points).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Terms {
    pub base: f64,
    pub armour: f64,
    pub dodge: f64,
    pub other: f64,
}

/// The headline swing against one foe.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Headline {
    pub dmg: Damage,
    pub hit: f64,
    pub per_swing: f64,
    pub terms: Terms,
}

/// A swing direction against one foe.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwingFoe {
    pub min: i64,
    pub max: i64,
    pub hit: f64,
    pub per_swing: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Swing {
    pub key: String,
    pub label: String,
    pub damage_mod: f64,
    pub hit_mod: f64,
    pub by_foe: Vec<SwingFoe>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Attribute {
    pub name: String,
    pub value: i64,
    pub base: i64,
    pub effect: Option<String>,
}

/// A harm's resistance (`resistanceRows`): the throw's chance, the ward's, immune.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resist {
    pub label: String,
    pub save: f64,
    pub ward: f64,
    pub immune: bool,
}

impl Resist {
    /// The chance it is turned away at all: the ward first, then the throw.
    pub fn total(&self) -> f64 {
        if self.immune {
            100.0
        } else {
            (100.0 - (100.0 - self.ward) * (1.0 - self.save / 100.0) + 0.5).floor()
        }
    }
}

/// `computeCombatStats`' answer and the card's other rows, as the rules hand them in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsView {
    /// `None`: the numbers could not be computed.
    pub ok: bool,
    pub weapon: Option<String>,
    pub skill_name: String,
    pub skill: i64,
    pub level: i64,
    /// The reference foes' labels.
    pub foes: Vec<String>,
    /// Per foe.
    pub head: Vec<Headline>,
    pub crit_damage: bool,
    pub crit_chance: f64,
    pub crit_hit_bonus: f64,
    pub crit_damage_mult: f64,
    pub crit_skill: i64,
    pub backstab_chance: f64,
    pub backstab_mult: f64,
    pub backstab_skill: i64,
    pub swings: Vec<Swing>,
    pub headline_key: String,
    pub is_bow: bool,
    pub overhaul: bool,
    pub doll: [i64; 7],
    pub overall_armour: f64,
    pub dodging: i64,
    pub avoid_hit: f64,
    pub health: f64,
    pub max_health: f64,
    pub resists: Vec<Resist>,
    pub attributes: Vec<Attribute>,
    pub carry: f64,
    /// src/ui/temperatureCard.js `temperatureStatRows` and `boonStatRows`, worded.
    pub temperature: Vec<(String, String)>,
    pub boons: Vec<(String, String)>,
}

fn pct(x: f64) -> String {
    format!("{}%", (x * 100.0 + 0.5).floor())
}

/// `one`: a tenth, always with its decimal.
fn one(x: f64) -> String {
    format!("{:.1}", (x * 10.0 + 0.5).floor() / 10.0)
}

/// The classic face is ASCII: a `±` would draw as `?`, so it is written out.
fn ascii(s: String) -> String {
    s.replace('±', "+/-")
}

fn row(k: impl Into<String>, v: impl Into<String>) -> Row {
    Row::plain(ascii(k.into()), vec![Cell::Text(ascii(v.into()))])
}

/// The card's own state: which face is up, the foe scored against, the page's scroll.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatsCard {
    pub flipped: bool,
    pub foe: usize,
    pub page: Page,
    /// When the turn started (ms), while it runs.
    turned_at: Option<f64>,
    /// The back's scroll (CSS px).
    pub scroll: f64,
}

/// Where the drawn back's presses fall (window pixels).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsHits {
    pub chips: Vec<[f64; 4]>,
    pub tiles: Vec<[f64; 4]>,
    pub wells: Vec<[f64; 4]>,
    pub button: [f64; 4],
}

/// The foe chips' row index on the built page.
const FOE_ROW: usize = 1;

impl StatsCard {
    /// The Stats / Paperdoll button's word.
    pub fn button_label(&self) -> &'static str {
        if self.flipped {
            "Paperdoll"
        } else {
            "Stats"
        }
    }

    /// The button: turn the card (ignored while a turn runs).
    pub fn press_button(&mut self, now: f64) {
        if self.turned_at.is_some_and(|t| now - t < FLIP_MS) {
            return;
        }
        self.flipped = !self.flipped;
        self.turned_at = Some(now);
        if self.flipped {
            self.page = Page::default();
        }
    }

    /// Which face shows at `now`: the back once the turning card has passed edge-on.
    pub fn back_shows(&self, now: f64) -> bool {
        match self.turned_at {
            Some(t) if now - t < flip_edge_ms(FLIP_MS, FLIP_EASE, FLIP_MID, FLIP_PAST) => !self.flipped,
            _ => self.flipped,
        }
    }

    /// The card's turn (degrees about its upright, 0 the doll, 180 the back) at `now`, for the app's hinge.
    pub fn angle(&self, now: f64) -> f64 {
        let end = if self.flipped { 180.0 } else { 0.0 };
        let Some(t) = self.turned_at else { return end };
        let u = ((now - t) / FLIP_MS).clamp(0.0, 1.0);
        let start = 180.0 - end;
        let mid = if self.flipped { 90.0 + FLIP_PAST } else { 90.0 - FLIP_PAST };
        if u < FLIP_MID {
            start + (mid - start) * ease(u / FLIP_MID)
        } else {
            mid + (end - mid) * ((u - FLIP_MID) / (1.0 - FLIP_MID))
        }
    }

    /// `buildStatsPage`.
    pub fn build(&mut self, s: &StatsView) -> PageView {
        let mut v = PageView { title: "Combat Stats".into(), ..PageView::default() };
        if !s.ok || s.foes.is_empty() || s.head.is_empty() {
            v.rows.push(Row::note("The stats could not be calculated for this character."));
            return v;
        }
        self.foe = self.foe.min(s.foes.len() - 1).min(s.head.len() - 1);
        let foe = &s.foes[self.foe];
        let head = &s.head[self.foe];
        let d = &head.dmg;
        let weapon = s.weapon.clone().unwrap_or("Bare hands".into());
        let r = &mut v.rows;
        r.push(Row::note(format!("{weapon} - {} {}% - Level {}", s.skill_name, s.skill, s.level)));
        r.push(Row::plain(format!("Against a level-{}:", s.level), vec![Cell::Step(foe.clone())]));
        debug_assert_eq!(r.len(), FOE_ROW + 1);
        let range = if d.min == d.max { d.min.to_string() } else { format!("{}-{}", d.min, d.max) };
        let dmg_sub = if s.crit_damage {
            format!("avg {} - crit {}-{}", one(d.avg), d.crit_min, d.crit_max)
        } else {
            format!("average {}", one(d.avg))
        };
        r.push(row(format!("Damage ({dmg_sub})"), range));
        r.push(row(format!("Hit chance (vs {})", foe.to_lowercase()), pct(head.hit)));
        let crit_sub = if s.crit_damage {
            format!("+{} hit - x{:.2} dmg", s.crit_hit_bonus, s.crit_damage_mult)
        } else {
            format!("+{} to hit", s.crit_hit_bonus)
        };
        r.push(row(format!("Critical ({crit_sub})"), pct(s.crit_chance)));
        let bs_sub =
            if s.backstab_chance > 0.0 { format!("x{} from behind", s.backstab_mult) } else { "needs skill 2+".into() };
        r.push(row(format!("Backstab ({bs_sub})"), pct(s.backstab_chance)));
        r.push(row("Per swing (expected damage)", one(head.per_swing)));

        r.push(Row::title(if s.is_bow { "The shot" } else { "Swing directions" }));
        r.push(Row::plain(
            "",
            vec![Cell::Text("Damage".into()), Cell::Text("Hit".into()), Cell::Text("Per swing".into())],
        ));
        for w in &s.swings {
            let Some(m) = w.by_foe.get(self.foe) else { continue };
            r.push(Row {
                selected: w.key == s.headline_key,
                ..Row::plain(
                    w.label.clone(),
                    vec![
                        Cell::Text(format!("{}-{}", m.min, m.max)),
                        Cell::Text(pct(m.hit)),
                        Cell::Text(one(m.per_swing)),
                    ],
                )
            });
        }

        r.push(Row::title("Breakdown"));
        r.push(row(if s.weapon.is_some() { "Weapon roll" } else { "Fists" }, format!("{}-{}", d.roll[0], d.roll[1])));
        if d.mat_mod != 0.0 {
            r.push(row("Material", signed(d.mat_mod)));
        }
        let str_v =
            if d.two_handed && s.overhaul { format!("{} (two-handed)", signed(d.str_mod)) } else { signed(d.str_mod) };
        r.push(row("Strength", str_v));
        if d.prof != 0.0 {
            r.push(row("Proficiency", signed(d.prof)));
        }
        if d.racial != 0.0 {
            r.push(row("Race", signed(d.racial)));
        }
        let t = head.terms;
        r.push(row("Attack (skill, gear, swing)", format!("{}%", signed(t.base))));
        r.push(row("Foe's armour", format!("{}%", signed((t.armour + 0.5).floor()))));
        r.push(row("Foe's dodging", format!("{}%", signed(-t.dodge))));
        r.push(row("Attributes & adjustments", format!("{}%", signed(t.other + t.dodge))));
        r.push(row("= Hit chance", pct(head.hit)));

        r.push(Row::title("Defence"));
        r.push(row("Armour", one((s.overall_armour * 10.0 + 0.5).floor() / 10.0)));
        for (i, part) in PART_NAMES.iter().enumerate() {
            let name = part.replace("Left ", "L. ").replace("Right ", "R. ");
            r.push(Row {
                tone: if s.doll[i] == 0 { Tone::Dim } else { Tone::Plain },
                ..row(name, s.doll[i].to_string())
            });
        }
        r.push(row("Dodging", format!("{}%", s.dodging)));
        if s.avoid_hit != 0.0 {
            r.push(row("Biography", format!("{} to be hit", signed(-s.avoid_hit))));
        }
        r.push(row("Health", format!("{} / {}", (s.health + 0.5).floor(), (s.max_health + 0.5).floor())));

        r.push(Row::title("Resistances"));
        for x in &s.resists {
            let total = x.total();
            let tone = if x.immune || total >= 60.0 {
                Tone::Good
            } else if total <= 25.0 {
                Tone::Bad
            } else {
                Tone::Plain
            };
            let v = if x.immune { "Immune".to_string() } else { format!("{total}%") };
            r.push(Row { tone, ..row(x.label.clone(), v) });
        }

        r.push(Row::title("Attributes"));
        for a in &s.attributes {
            let shown = if a.value == a.base { a.value.to_string() } else { format!("{} ({})", a.value, a.base) };
            let tone = match a.value.cmp(&a.base) {
                std::cmp::Ordering::Greater => Tone::Good,
                std::cmp::Ordering::Less => Tone::Bad,
                _ => Tone::Plain,
            };
            let label = match &a.effect {
                Some(e) => format!("{} ({e})", a.name),
                None => a.name.clone(),
            };
            r.push(Row { tone, ..row(label, shown) });
        }
        r.push(row("Carry limit", format!("{} kg", s.carry)));

        r.push(Row::title("Skills in play"));
        r.push(row(s.skill_name.clone(), format!("{}%", s.skill)));
        r.push(row("Critical Strike", format!("{}%", s.crit_skill)));
        r.push(row("Backstabbing", format!("{}%", s.backstab_skill)));
        r.push(row("Dodging", format!("{}%", s.dodging)));
        for (title, rows) in [("Temperature", &s.temperature), ("Boons", &s.boons)] {
            if !rows.is_empty() {
                r.push(Row::title(title));
                r.extend(rows.iter().map(|(k, v)| row(k.clone(), v.clone())));
            }
        }
        v.foot = if s.overhaul {
            "Rules: Physical Combat And Armor Overhaul. Damage is before the foe's armor reduces it.".into()
        } else {
            "Rules: the original game's combat formulas. Damage is before any armor effects.".into()
        };
        v
    }

    /// A press on the built page: the foe chips step the foe scored against; Close turns the card back.
    pub fn press(&mut self, s: &StatsView, hit: PageHit, now: f64) {
        match hit {
            PageHit::Cell { row, dir, .. } if row == FOE_ROW && !s.foes.is_empty() => {
                let n = s.foes.len() as i64;
                let step = if dir == 0 { 1 } else { dir as i64 };
                self.foe = (self.foe as i64 + step).rem_euclid(n) as usize;
            }
            PageHit::Close => self.press_button(now),
            _ => {}
        }
    }
}

/// The Plus card's measures (src/ui/statsCard.js STATS_CARD_CSS), in CSS px.
const PAD: [f64; 2] = [12.0, 14.0];
const CHIP_H: f64 = 12.0 * 1.2 + 6.0 + 4.0;
const ROW_H: f64 = 13.0 * 1.4 + 4.0;

fn in_r(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

fn tone_color(t: Tone) -> u32 {
    match t {
        Tone::Good => 0x7fbf8a,
        Tone::Bad => 0xe0786c,
        Tone::Dim => DIM,
        _ => INK,
    }
}

impl StatsCard {
    /// The back in the Plus dress, laid in the card's border box `card` (window pixels): the head, the foe chips, the
    /// five tiles, the swing table, then a well per section of [`StatsCard::build`]; the Paperdoll button stands at
    /// the foot. Content past the card's foot is cut (the JS scrolls it).
    pub fn draw(&mut self, out: &mut Quads, font: &Font, s: &StatsView, card: [f64; 4], w: f64, h: f64) -> StatsHits {
        let hud = Hud::new(w, h);
        let k = |v: f64| hud.css(v);
        let mut hits = StatsHits::default();
        bevel(&hud, out, card, plus::PANEL);
        hud.frame(
            out,
            [card[0] + k(2.0), card[1] + k(2.0), card[2] - k(4.0), card[3] - k(4.0)],
            1.0,
            hex(0x07080b, 1.0),
        );
        let built = self.build(s);
        let (x0, cw) = (card[0] + k(2.0 + PAD[1]), card[2] - k(4.0 + PAD[1] * 2.0));
        let (top, foot) = (card[1] + k(2.0), card[1] + card[3] - k(2.0));
        let mut y = card[1] + k(2.0 + PAD[0] - self.scroll);
        let shows = |y: f64, hgt: f64| y >= top && y + hgt <= foot;
        let mid = x0 + cw / 2.0;
        let text_c = |out: &mut Quads, t: &str, y: f64, line: f64, size: f64, c: u32| {
            if shows(y, k(line)) {
                hud.text_c(out, font, t, mid, line_top(&hud, font, y, line, px(size)), px(size), hex(c, 1.0));
            }
        };
        text_c(out, &built.title.to_uppercase(), y, 23.0, 20.0, HI);
        y += k(23.0);
        if !s.ok || s.foes.is_empty() || s.head.is_empty() {
            let msg = built.rows.first().map(|r| r.label.clone()).unwrap_or_default();
            text_c(out, &msg, y + k(6.0), 15.4, 11.0, DIM);
            return hits;
        }
        let note = &built.rows[0].label;
        text_c(out, note, y + k(4.0), 16.8, 12.0, SOFT);
        y += k(4.0 + 16.8 + 8.0 + 4.0);

        // the foe chips: a centred, wrapping row after the "Against" word
        let against = format!("Against a level-{}:", s.level);
        let mut items: Vec<(f64, Option<usize>)> = vec![(hud.text_w(font, &against, px(11.0)) + k(2.0), None)];
        items.extend(s.foes.iter().enumerate().map(|(i, f)| (hud.text_w(font, f, px(12.0)) + k(24.0), Some(i))));
        let mut lines: Vec<Vec<(f64, Option<usize>)>> = vec![Vec::new()];
        let mut run = 0.0;
        for it in items {
            let last = lines.last_mut().expect("a line");
            if !last.is_empty() && run + k(6.0) + it.0 > cw {
                lines.push(vec![it]);
                run = it.0;
            } else {
                run += if last.is_empty() { it.0 } else { k(6.0) + it.0 };
                last.push(it);
            }
        }
        for line in &lines {
            let lw: f64 = dfo_js::sum(line.iter().map(|i| i.0)) + k(6.0) * (line.len() as f64 - 1.0);
            let mut x = mid - lw / 2.0;
            for &(iw, foe) in line {
                match foe {
                    None => {
                        if shows(y, k(CHIP_H)) {
                            let ty = line_top(&hud, font, y, CHIP_H, px(11.0));
                            hud.text(out, font, &against, x, ty, px(11.0), hex(DIM, 1.0));
                        }
                    }
                    Some(i) => {
                        let r = [x, y, iw - k(4.0), k(CHIP_H)];
                        if shows(y, k(CHIP_H)) {
                            let on = i == self.foe;
                            bevel(&hud, out, r, if on { plus::CHIP_ON } else { plus::CHIP });
                            let ty = line_top(&hud, font, y, CHIP_H, px(12.0));
                            let c = hex(if on { HI } else { SOFT }, 1.0);
                            hud.text_c(out, font, &s.foes[i], x + r[2] / 2.0, ty, px(12.0), c);
                            hits.chips.push(r);
                        }
                    }
                }
                x += iw + k(6.0);
            }
            y += k(CHIP_H + 6.0);
        }
        y += k(10.0 - 6.0);

        // the five tiles
        let foe = &s.foes[self.foe];
        let head = &s.head[self.foe];
        let d = &head.dmg;
        let range = if d.min == d.max { d.min.to_string() } else { format!("{}-{}", d.min, d.max) };
        let tiles: [(&str, String, String); 5] = [
            (
                "Damage",
                range,
                if s.crit_damage {
                    format!("avg {} - crit {}-{}", one(d.avg), d.crit_min, d.crit_max)
                } else {
                    format!("average {}", one(d.avg))
                },
            ),
            ("Hit chance", pct(head.hit), format!("vs {}", foe.to_lowercase())),
            (
                "Critical",
                pct(s.crit_chance),
                if s.crit_damage {
                    format!("+{} hit - x{:.2} dmg", s.crit_hit_bonus, s.crit_damage_mult)
                } else {
                    format!("+{} to hit", s.crit_hit_bonus)
                },
            ),
            (
                "Backstab",
                pct(s.backstab_chance),
                if s.backstab_chance > 0.0 {
                    format!("x{} from behind", s.backstab_mult)
                } else {
                    "needs skill 2+".into()
                },
            ),
            ("Per swing", one(head.per_swing), "expected damage".into()),
        ];
        let tw = (cw - k(32.0)) / 5.0;
        let wrap = |t: &str, size: f64, max: f64| wrap_text(&font.fnt, t, max / (hud.u * px(size)));
        let laid: Vec<(Vec<String>, Vec<String>)> = tiles
            .iter()
            // the key's 0.12em letter spacing is not drawn, so it wraps as if it were
            .map(|(key, _, sub)| (wrap(&key.to_uppercase(), 10.0, (tw - k(16.0)) / 1.3), wrap(sub, 11.0, tw - k(16.0))))
            .collect();
        let th = laid
            .iter()
            .map(|(kl, sl)| k(7.0 + 8.0 + 4.0 + 6.0 + 24.2) + k(14.0) * kl.len() as f64 + k(15.4) * sl.len() as f64)
            .fold(0.0, f64::max);
        for (i, ((_, big, _), (kl, sl))) in tiles.iter().zip(&laid).enumerate() {
            let r = [x0 + (tw + k(8.0)) * i as f64, y, tw, th];
            if !shows(y, th) {
                continue;
            }
            bevel(&hud, out, r, plus::TILE);
            hits.tiles.push(r);
            let cx = r[0] + tw / 2.0;
            let mut ty = y + k(2.0 + 7.0);
            for l in kl {
                hud.text_c(out, font, l, cx, line_top(&hud, font, ty, 14.0, px(10.0)), px(10.0), hex(SOFT, 1.0));
                ty += k(14.0);
            }
            ty += k(3.0);
            hud.text_c(out, font, big, cx, line_top(&hud, font, ty, 24.2, px(22.0)), px(22.0), hex(HI, 1.0));
            ty += k(24.2 + 3.0);
            for l in sl {
                hud.text_c(out, font, l, cx, line_top(&hud, font, ty, 15.4, px(11.0)), px(11.0), hex(DIM, 1.0));
                ty += k(15.4);
            }
        }
        y += th + k(10.0);

        // the swing table, then a well per section of the built page
        let swing_title = if s.is_bow { "The shot" } else { "Swing directions" };
        let mut sections: Vec<(String, Vec<Row>)> = Vec::new();
        let mut in_swings = false;
        for r in &built.rows {
            if r.tone == Tone::Title {
                in_swings = r.label == swing_title;
                if !in_swings {
                    sections.push((r.label.clone(), Vec::new()));
                }
            } else if !in_swings {
                if let Some(sec) = sections.last_mut() {
                    sec.1.push(r.clone());
                }
            }
        }
        let cols = [1.3, 1.0, 0.7, 0.9];
        let inner = cw - k(4.0 + 20.0);
        let col_w = (inner - k(8.0) - k(18.0)) / 3.9;
        let col_x = |c: usize| k(4.0) + dfo_js::sum(cols[..c].iter().copied()) * col_w + k(6.0) * c as f64;
        let table: Vec<(Vec<String>, bool, bool)> =
            std::iter::once((vec![String::new(), "DAMAGE".into(), "HIT".into(), "PER SWING".into()], true, false))
                .chain(s.swings.iter().filter_map(|w| {
                    let m = w.by_foe.get(self.foe)?;
                    Some((
                        vec![w.label.clone(), format!("{}-{}", m.min, m.max), pct(m.hit), one(m.per_swing)],
                        false,
                        w.key == s.headline_key,
                    ))
                }))
                .collect();
        let well_h = |rows: f64| k(2.0 + 7.0 + 13.2 + 4.0 + 2.0 + 6.0 + 8.0 + 2.0) + rows;
        let table_h = k(14.0 + 4.0 + 1.0) + (k(ROW_H) + k(1.0)) * (table.len() as f64 - 1.0);
        let mut wells: Vec<(String, f64)> = vec![(swing_title.to_uppercase(), table_h)];
        wells.extend(sections.iter().map(|(t, rows)| (t.to_uppercase(), k(ROW_H + 1.0) * rows.len() as f64)));
        for (wi, (title, body)) in wells.iter().enumerate() {
            let wh = well_h(*body);
            let r = [x0, y, cw, wh];
            if y >= foot {
                break;
            }
            if y >= top {
                // a well cut at the card's foot shows its top
                let cut = [r[0], r[1], r[2], r[3].min(foot - r[1])];
                bevel(&hud, out, cut, plus::WELL);
                hits.wells.push(r);
            }
            let ix = x0 + k(2.0 + 10.0);
            let mut ry = y + k(2.0 + 7.0);
            if shows(ry, k(13.2)) {
                hud.text(out, font, title, ix, line_top(&hud, font, ry, 13.2, px(12.0)), px(12.0), hex(HI, 1.0));
            }
            ry += k(13.2 + 4.0);
            if shows(ry, k(3.0)) {
                hud.rect(out, ix, ry, inner, k(2.0), hex(plus::RING, 1.0));
                hud.rect(out, ix, ry + k(2.0), inner, 1.0, hex(0x32302c, 1.0));
            }
            ry += k(2.0 + 6.0);
            let rule = |out: &mut Quads, ry: f64| {
                hud.rect(out, ix, ry, inner, 1.0, hex(0x07090b, 1.0));
                hud.rect(out, ix, ry + 1.0, inner, 1.0, hex(0x1e1f1e, 1.0));
            };
            if wi == 0 {
                for (cells, th_row, on) in &table {
                    let (lh, size) = if *th_row { (14.0, 10.0) } else { (13.0 * 1.4, 13.0) };
                    let rh = k(lh + 4.0);
                    if shows(ry, rh) {
                        if *on {
                            hud.rect(out, ix, ry, inner, rh, hex(0x181512, 1.0));
                            hud.rect(out, ix, ry, k(2.0), rh, hex(0xc08a3e, 1.0));
                        }
                        let c = hex(
                            if *th_row {
                                DIM
                            } else if *on {
                                HI
                            } else {
                                INK
                            },
                            1.0,
                        );
                        let ty = line_top(&hud, font, ry + k(2.0), lh, px(size));
                        for (ci, t) in cells.iter().enumerate() {
                            let cx = ix + col_x(ci);
                            if ci == 0 {
                                hud.text(out, font, t, cx, ty, px(size), c);
                            } else {
                                let right = cx + cols[ci] * col_w;
                                hud.text(out, font, t, right - hud.text_w(font, t, px(size)), ty, px(size), c);
                            }
                        }
                        if *th_row {
                            rule(out, ry + rh);
                        }
                    }
                    ry += rh + k(1.0);
                }
            } else {
                for row in &sections[wi - 1].1 {
                    let rh = k(ROW_H + 1.0);
                    if shows(ry, rh) {
                        let ty = line_top(&hud, font, ry + k(2.0), 18.2, px(13.0));
                        let kc = if row.tone == Tone::Dim { DIM } else { SOFT };
                        hud.text(out, font, &row.label, ix, ty, px(13.0), hex(kc, 1.0));
                        if let Some(Cell::Text(v)) = row.cells.first() {
                            let vw = hud.text_w(font, v, px(13.0));
                            hud.text(out, font, v, ix + inner - vw, ty, px(13.0), hex(tone_color(row.tone), 1.0));
                        }
                        rule(out, ry + rh - k(1.0) - 1.0);
                    }
                    ry += rh;
                }
            }
            y += wh + k(10.0);
        }

        // the button, over the content at the card's foot
        let label = self.button_label().to_uppercase();
        let bw = (hud.text_w(font, &label, px(12.0)) + k(32.0)).max(k(92.0));
        let b = [card[0] + (card[2] - bw) / 2.0, card[1] + card[3] - k(6.0 + 28.0), bw, k(28.0)];
        bevel(&hud, out, b, plus::BUTTON);
        hud.rect(out, b[0] + k(2.0), b[1] + k(2.0), b[2] - k(4.0), k(2.0), hex(0x2e3137, 1.0));
        hud.text_c(
            out,
            font,
            &label,
            b[0] + bw / 2.0,
            line_top(&hud, font, b[1], 28.0, px(12.0)),
            px(12.0),
            hex(INK, 1.0),
        );
        hits.button = b;
        hits
    }

    /// A press on the drawn back: a foe chip scores against that foe, the button turns the card.
    pub fn click(&mut self, hits: &StatsHits, x: f64, y: f64, now: f64) -> bool {
        if in_r(hits.button, x, y) {
            self.press_button(now);
            return true;
        }
        match hits.chips.iter().position(|r| in_r(*r, x, y)) {
            Some(i) => {
                self.foe = i;
                true
            }
            None => false,
        }
    }

    /// The wheel scrolls the back (CSS px), never above its top.
    pub fn wheel(&mut self, dy: f64) {
        self.scroll = (self.scroll + dy).max(0.0);
    }
}

/// The first leg's cubic-bezier easing, `FLIP_EASE` solved for x then read as y.
fn ease(x: f64) -> f64 {
    let [x1, y1, x2, y2] = FLIP_EASE;
    let bez = |a: f64, b: f64, t: f64| 3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + t.powi(3);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..40 {
        let t = (lo + hi) / 2.0;
        if bez(x1, x2, t) < x {
            lo = t;
        } else {
            hi = t;
        }
    }
    bez(y1, y2, lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_falls_where_the_js_puts_it() {
        // src/ui/statsCard.js: FLIP_EDGE_MS is about 226 ms of the 900 ms turn
        let e = flip_edge_ms(FLIP_MS, FLIP_EASE, FLIP_MID, FLIP_PAST);
        assert!((220.0..=232.0).contains(&e), "{e}");
    }

    #[test]
    fn resist_total_counts_the_ward_first() {
        let r = Resist { save: 50.0, ward: 20.0, ..Resist::default() };
        assert_eq!(r.total(), 60.0);
        assert_eq!(Resist { immune: true, ..r }.total(), 100.0);
    }

    #[test]
    fn the_foe_chip_steps_and_the_page_words_the_headline() {
        let head = Headline {
            dmg: Damage { min: 2, max: 9, avg: 5.5, roll: [2, 9], ..Damage::default() },
            hit: 0.734,
            per_swing: 4.04,
            ..Headline::default()
        };
        let s = StatsView {
            ok: true,
            skill_name: "Long Blade".into(),
            skill: 40,
            level: 5,
            foes: vec!["Rat".into(), "Orc".into()],
            head: vec![head.clone(), head],
            ..StatsView::default()
        };
        let mut c = StatsCard::default();
        let v = c.build(&s);
        assert_eq!(v.rows[0].label, "Bare hands - Long Blade 40% - Level 5");
        assert!(v.rows.iter().any(|r| r.label == "Hit chance (vs rat)" && r.cells == vec![Cell::Text("73%".into())]));
        c.press(&s, PageHit::Cell { row: FOE_ROW, cell: 0, dir: 1 }, 0.0);
        assert_eq!(c.foe, 1);
    }

    #[test]
    fn the_plus_back_keeps_the_js_measures() {
        let s = StatsView {
            ok: true,
            skill_name: "Hand-to-Hand".into(),
            level: 1,
            foes: vec!["Soft".into(), "Tough".into()],
            head: vec![Headline::default(); 2],
            ..StatsView::default()
        };
        let mut c = StatsCard { flipped: true, ..StatsCard::default() };
        let hits = c.draw(&mut Vec::new(), &crate::test_font(), &s, [270.0, 20.0, 420.0, 560.0], 960.0, 600.0);
        // five tiles over the 388 px content row, 8 apart; the button 6 px over the card's foot
        assert_eq!(hits.tiles.len(), 5);
        assert_eq!(hits.tiles[0][0], 286.0);
        assert!((hits.tiles[0][2] - 71.2).abs() < 1e-9);
        assert_eq!(hits.button[1] + hits.button[3], 574.0);
        assert_eq!(hits.wells[0][0], 286.0);
        let r = hits.chips[1];
        assert!(c.click(&hits, r[0] + 1.0, r[1] + 1.0, 0.0));
        assert_eq!(c.foe, 1);
        assert!(c.click(&hits, hits.button[0] + 1.0, hits.button[1] + 1.0, 0.0));
        assert!(!c.flipped);
    }

    #[test]
    fn the_face_swaps_at_the_edge() {
        let mut c = StatsCard::default();
        c.press_button(1000.0);
        assert!(!c.back_shows(1100.0));
        assert!(c.back_shows(1300.0));
        assert!((c.angle(1900.0) - 180.0).abs() < 1e-9);
    }
}
