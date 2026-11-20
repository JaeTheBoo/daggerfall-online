//! The stats card (`src/ui/statsCard.js`): the paperdoll card's flip side in the enhanced pack. A Stats button turns
//! the card over to what a swing does (damage, hit, critical, backstab, per swing direction and against four
//! reference foes), the breakdown, defence, resistances, attributes, skills, the felt temperature and the boons.
//!
//! Every number is the rules' (combat/combatStats.js `computeCombatStats`, spellcast.js `savingChance`,
//! armourCard.js `dollArmour`, temperatureCard.js's rows), handed in as a [`StatsView`]; this file words and lays it
//! out on the page kit. The 3D turn is kept as its timing ([`flip_edge_ms`]): the face swaps when the card is edge-on.

use dfo_actors::combat::stats::signed;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};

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

/// armourCard.js `PART_NAMES`, DFU's BodyParts order.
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
    /// temperatureCard.js `temperatureStatRows` and `boonStatRows`, worded.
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
        // statsCard.js: FLIP_EDGE_MS is about 226 ms of the 900 ms turn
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
    fn the_face_swaps_at_the_edge() {
        let mut c = StatsCard::default();
        c.press_button(1000.0);
        assert!(!c.back_shows(1100.0));
        assert!(c.back_shows(1300.0));
        assert!((c.angle(1900.0) - 180.0).abs() < 1e-9);
    }
}
