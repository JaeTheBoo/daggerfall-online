//! The character sheet (`src/ui/enhanced/enhancedCharSheet.js`: `sheetModel`, `SKILL_GROUPS`), drawn as the pause
//! window's Stats page draws it (`src/ui/enhanced/enhancedMenu.js` `pauseStats`: the rail of sections, and `statsCharacter`,
//! `statsAttributes`, `statsSkills`, `statsSpecials`). `pane` draws the page into any box, so the menu's Stats tab can
//! host it; `sheet` stands it in its own window.
//!
//! `sheetModel` reads the live entity through the stat law (live stats, the encumbrance formula, mastery); here it is
//! plain data (`SheetModel`) the app fills from dfo-sheet. The pure parts it holds are ported: `SKILL_GROUPS`, the
//! mastery row's reason (`mastery_why`), the arena record line, the kind line.
//!
//! Departures: the Standing, Effects and Master Skills pages and the profession pages are the menu's (their state is
//! not the sheet model's) and are not drawn here; a skill's tick line is the app's words (`SkillRow::tick`); a long
//! page is cut at the window's foot rather than scrolled.

use super::common::{divider, finish, fit, journal, meter_row, qname, rail_row, stat_row, window, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// The career's three groups in DFU's order, and the remainder (`SKILL_GROUPS`).
pub const SKILL_GROUPS: [&str; 4] = ["Primary", "Major", "Minor", "Miscellaneous"];

/// The page's sections (`STATS_SECTIONS`, the four this module draws).
pub const SECTIONS: [(&str, &str); 4] =
    [("character", "Character"), ("attributes", "Attributes"), ("skills", "Skills"), ("specials", "Advantages")];

/// A skill's line on the page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkillRow {
    pub name: String,
    /// `skillValueText`: the value as shown (with a mentor's or a curse's change said).
    pub text: String,
    /// The trained value the bar climbs (`skillBase`).
    pub base: f64,
    pub mastered: bool,
    /// `skillTickText` of the progress toward the next point, or empty.
    pub tick: String,
}

/// A group of skills (`groups`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkillGroup {
    pub name: String,
    pub career: bool,
    pub skills: Vec<SkillRow>,
}

/// A special advantage or disadvantage (`classSpecials`).
#[derive(Debug, Clone, PartialEq)]
pub struct Special {
    pub label: String,
    pub advantage: bool,
    /// From the race (else the class).
    pub race: bool,
}

/// `sheetModel`'s display half.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SheetModel {
    pub name: String,
    pub race: String,
    pub career: String,
    pub level: u32,
    pub gold: u64,
    pub health: (i64, i64),
    pub fatigue: (i64, i64),
    pub magicka: (i64, i64),
    pub encumbrance: (i64, i64),
    /// The eight in `STAT_KEYS_ORDER`, by their shown names.
    pub attributes: Vec<(String, i64)>,
    pub specials: Vec<Special>,
    pub groups: Vec<SkillGroup>,
    pub mentor: Option<String>,
    /// `(title, record, banner)`.
    pub arena: Option<(Option<String>, String, Option<String>)>,
    /// `"Hand-to-Hand dmg: 1-2"`.
    pub hand_to_hand: Option<String>,
    /// How many masteries wait (the Master Skills door's count), when the door stands.
    pub master: Option<usize>,
    /// The Growth door's count.
    pub growth: usize,
}

/// The page as the app keeps it: which section, and whether the miscellaneous skills show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SheetView {
    pub section: usize,
    pub all_skills: bool,
}

/// The doors under the page (`pauseStats`'s rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    Pack,
    Spellbook,
    Chronicle,
    Arena,
    Growth,
    Master,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetRequest {
    Section(usize),
    ToggleMisc,
    Door(Door),
    Close,
}

/// The mastery row's reason when it is neither mastered nor ready (`sheetModel` master.groups).
pub fn mastery_why(mastered: bool, candidate: bool, active: bool, value: i64) -> Option<String> {
    if mastered || candidate {
        None
    } else if !active {
        Some("Off".into())
    } else if value < 100 {
        Some(format!("{} to 100", 100 - value))
    } else {
        Some("No slot left".into())
    }
}

/// The arena's record line (`arenaSheetLine`).
pub fn arena_record(wins: u32, losses: u32) -> String {
    format!("{wins} won, {losses} lost")
}

/// The kind line under the name (`statsCharacter`).
pub fn kind_line(race: &str, career: &str, level: u32) -> String {
    if career.is_empty() {
        format!("{race} · Level {level}")
    } else {
        format!("{race} {career} · Level {level}")
    }
}

fn frac(now: i64, max: i64) -> f64 {
    if max > 0 {
        now as f64 / max as f64
    } else {
        0.0
    }
}

/// The page in `body`: rail, detail and doors.
pub fn pane(s: &mut Sheet<SheetRequest>, v: &View, body: Rect, m: &SheetModel, at: SheetView, doors: &[Door]) {
    let k = v.kit();
    let (rail, detail) = journal(s, body);
    for (i, (_, label)) in SECTIONS.iter().enumerate() {
        let r = Rect::new(rail.x, rail.y + 4.0 + i as f64 * 44.0, rail.w, 44.0);
        if r.bottom() > rail.bottom() {
            break;
        }
        rail_row(s, v, r, label, i == at.section, None, SheetRequest::Section(i));
    }
    // the doors stand at the detail's foot
    let foot_h = ACT_H + 12.0;
    let (foot, page) = detail.cut_bottom(foot_h);
    let mut presses: Vec<(String, Role, Door)> = doors
        .iter()
        .map(|d| {
            let (w, role) = match d {
                Door::Pack => ("Pack".to_string(), Role::Button),
                Door::Spellbook => ("Spellbook".into(), Role::Button),
                Door::Chronicle => ("Chronicle".into(), Role::Button),
                Door::Arena => ("Arena".into(), Role::Button),
                Door::Growth if m.growth > 0 => (format!("Growth ({})", m.growth), Role::Primary),
                Door::Growth => ("Growth".into(), Role::Button),
                Door::Master => match m.master {
                    Some(n) if n > 0 => (format!("Master Skills ({n})"), Role::Primary),
                    _ => ("Master Skills".into(), Role::Button),
                },
            };
            (w, role, *d)
        })
        .collect();
    presses.retain(|(_, _, d)| *d != Door::Master || m.master.is_some());
    let mut x = foot.x;
    for (word, role, d) in presses {
        let w = (v.measure.width(Face::Small, &word) + 24.0).ceil();
        if x + w > foot.right() {
            break;
        }
        let r = Rect::new(x, foot.y + 10.0, w, ACT_H - 6.0);
        let look = v.look_at(r);
        s.boxed(r, role, look);
        s.label(v, r, &word, Face::Small, k.ink(role, look));
        s.hit(r, SheetRequest::Door(d));
        x += w + 8.0;
    }
    let (x, w) = (page.x, page.w);
    let mut y = page.y;
    let bottom = page.bottom();
    match SECTIONS.get(at.section).map(|s| s.0) {
        Some("attributes") => {
            y += divider(s, v, x, y, w, "Attributes");
            for (name, value) in &m.attributes {
                if y + 44.0 > bottom {
                    break;
                }
                y += meter_row(s, v, x, y, w, name, &format!("{value} / 100"), *value as f64 / 100.0, c("#d8cfae"));
            }
        }
        Some("skills") => {
            if let Some(note) = &m.mentor {
                y += s.para(v, Rect::new(x, y, w, 0.0), note, Face::Small, k.gold()) + 8.0;
            }
            for g in &m.groups {
                if (!g.career && !at.all_skills) || g.skills.is_empty() || y + 40.0 > bottom {
                    continue;
                }
                y += divider(s, v, x, y, w, &g.name);
                let cols = if w >= 420.0 { 2 } else { 1 };
                let cw = (w - 18.0 * (cols as f64 - 1.0)) / cols as f64;
                for (i, sk) in g.skills.iter().enumerate() {
                    let cx = x + (i % cols) as f64 * (cw + 18.0);
                    let ry = y + (i / cols) as f64 * 40.0;
                    if ry + 36.0 > bottom {
                        break;
                    }
                    let name = if sk.mastered { format!("\u{25c6} {}", sk.name) } else { sk.name.clone() };
                    let ink = if sk.mastered { k.gold() } else { k.dim() };
                    s.text(cx, ry, fit(v, Face::Small, &name.to_uppercase(), cw - 50.0), Face::Small, ink, Align::Left);
                    s.text(cx + cw, ry, sk.text.clone(), Face::Small, k.body(), Align::Right);
                    let mr = Rect::new(cx, ry + v.measure.line_h(Face::Small) + 4.0, cw, 6.0);
                    s.boxed(mr, Role::Well, Look::REST);
                    s.meter(mr.inset(1.0), sk.base.min(100.0) / 100.0, c("rgba(216,207,174,0.75)"));
                    if !sk.tick.is_empty() {
                        s.text(
                            cx,
                            mr.bottom() + 2.0,
                            fit(v, Face::Small, &sk.tick, cw),
                            Face::Small,
                            k.dim(),
                            Align::Left,
                        );
                    }
                }
                y += g.skills.len().div_ceil(cols) as f64 * 40.0 + 4.0;
                if g.name == "Miscellaneous" || g.career {
                    if let Some(h) = &m.hand_to_hand {
                        if g.skills.iter().any(|sk| h.starts_with(&sk.name)) && y + 24.0 < bottom {
                            s.text(x + 8.0, y, h.clone(), Face::Small, k.body(), Align::Left);
                            y += v.measure.line_h(Face::Small) + 6.0;
                        }
                    }
                }
            }
            let misc = m.groups.get(3).map_or(0, |g| g.skills.len());
            let word = if at.all_skills {
                "Hide miscellaneous".to_string()
            } else {
                format!("Show {misc} miscellaneous skills")
            };
            let r = Rect::new(x, (y + 4.0).min(bottom - 44.0).max(page.y), w, 44.0_f64.min(bottom - page.y));
            rail_row(s, v, r, &word, false, None, SheetRequest::ToggleMisc);
        }
        Some("specials") => {
            if m.specials.is_empty() {
                y += divider(s, v, x, y, w, "Advantages");
                s.text(
                    x + w / 2.0,
                    y + 12.0,
                    "No special advantages or disadvantages.",
                    Face::Small,
                    k.dim(),
                    Align::Centre,
                );
                return;
            }
            for (adv, title) in [(true, "Advantages"), (false, "Disadvantages")] {
                let list: Vec<&Special> = m.specials.iter().filter(|r| r.advantage == adv).collect();
                if list.is_empty() || y + 40.0 > bottom {
                    continue;
                }
                y += divider(s, v, x, y, w, title);
                for r in list {
                    if y + 36.0 > bottom {
                        break;
                    }
                    let src = if r.race {
                        if m.race.is_empty() {
                            "Race"
                        } else {
                            &m.race
                        }
                    } else if m.career.is_empty() {
                        "Class"
                    } else {
                        &m.career
                    };
                    y += stat_row(s, v, x, y, w, &r.label, src);
                }
            }
        }
        _ => {
            let name = if m.name.is_empty() { "Adventurer" } else { &m.name };
            y += qname(s, v, x, y, w, name);
            s.text(
                x + w / 2.0,
                y - 8.0,
                kind_line(&m.race, &m.career, m.level).to_uppercase(),
                Face::Small,
                k.dim(),
                Align::Centre,
            );
            y += v.measure.line_h(Face::Small) + 6.0;
            for (label, (now, max), tone) in
                [("Health", m.health, "#8c3a32"), ("Fatigue", m.fatigue, "#d8cfae"), ("Magicka", m.magicka, "#4e7f72")]
            {
                if y + 40.0 > bottom {
                    return;
                }
                y += meter_row(s, v, x, y, w, label, &format!("{now} / {max}"), frac(now, max), c(tone));
            }
            if y + 70.0 > bottom {
                return;
            }
            y += divider(s, v, x, y, w, "Burden");
            let half = (w - 18.0) / 2.0;
            stat_row(s, v, x, y, half, "Gold", &m.gold.to_string());
            y += stat_row(
                s,
                v,
                x + half + 18.0,
                y,
                half,
                "Encumbrance",
                &format!("{} / {}", m.encumbrance.0, m.encumbrance.1),
            );
            if let Some((title, record, banner)) = &m.arena {
                if y + 80.0 < bottom {
                    y += divider(s, v, x, y, w, "The Arena");
                    y += stat_row(s, v, x, y, w, "Title", title.as_deref().unwrap_or("None yet"));
                    y += stat_row(s, v, x, y, w, "Record", record);
                    if let Some(b) = banner {
                        stat_row(s, v, x, y, w, "Banner", b);
                    }
                }
            }
        }
    }
}

/// The sheet in its own window (`.px-win`, 920 x 620).
pub fn sheet(v: &View, m: &SheetModel, at: SheetView) -> Sheet<SheetRequest> {
    let mut s = Sheet::new();
    s.backdrop(v.screen());
    let win = window(&mut s, v, 920.0, 620.0);
    let body = super::common::head(&mut s, v, win, "Character", Some(SheetRequest::Close));
    pane(
        &mut s,
        v,
        Rect::new(body.x + 26.0, body.y + 18.0, body.w - 52.0, body.h - 30.0),
        m,
        at,
        &[Door::Pack, Door::Spellbook, Door::Chronicle, Door::Growth, Door::Master],
    );
    finish(v, s)
}

/// Back and the sheet's own key close it.
pub fn key(k: Key) -> Option<SheetRequest> {
    matches!(k, Key::Back | Key::CharacterSheet).then_some(SheetRequest::Close)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    pub fn sample() -> SheetModel {
        let skill = |n: &str, v: f64| SkillRow {
            name: n.into(),
            text: format!("{v}"),
            base: v,
            mastered: v > 60.0,
            tick: String::new(),
        };
        SheetModel {
            name: "Aldric".into(),
            race: "Breton".into(),
            career: "Spellsword".into(),
            level: 7,
            gold: 1840,
            health: (54, 70),
            fatigue: (120, 140),
            magicka: (30, 88),
            encumbrance: (82, 120),
            attributes: [
                "Strength",
                "Intelligence",
                "Willpower",
                "Agility",
                "Endurance",
                "Personality",
                "Speed",
                "Luck",
            ]
            .iter()
            .enumerate()
            .map(|(i, n)| (n.to_string(), 40 + i as i64 * 5))
            .collect(),
            specials: vec![Special { label: "Resistance to Magic".into(), advantage: true, race: true }],
            groups: vec![
                SkillGroup {
                    name: "Primary".into(),
                    career: true,
                    skills: vec![skill("Long Blade", 64.0), skill("Destruction", 41.0), skill("Restoration", 33.0)],
                },
                SkillGroup {
                    name: "Major".into(),
                    career: true,
                    skills: vec![skill("Block", 28.0), skill("Alteration", 22.0)],
                },
                SkillGroup { name: "Minor".into(), career: true, skills: vec![skill("Etiquette", 12.0)] },
                SkillGroup { name: "Miscellaneous".into(), career: false, skills: vec![skill("Hand-to-Hand", 10.0)] },
            ],
            mentor: None,
            arena: Some((Some("Pit Dog".into()), arena_record(12, 3), None)),
            hand_to_hand: Some("Hand-to-Hand dmg: 1-2".into()),
            master: Some(1),
            growth: 2,
        }
    }

    #[test]
    fn every_section_keeps_inside_and_presses_land() {
        let mm = MonoMeasure { glyph: 7.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            for section in 0..SECTIONS.len() {
                let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &mm);
                let s = sheet(&v, &sample(), SheetView { section, all_skills: true });
                assert!(hits_inside(&s, v.screen()));
                assert!(boxes_inside(&s, v.screen()));
                let (r, _) = s.hits().into_iter().find(|(_, q)| *q == SheetRequest::Section(2)).expect("rail");
                assert_eq!(s.hit_at(r.x + 4.0, r.y + 4.0), Some(SheetRequest::Section(2)));
            }
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(mastery_why(false, false, true, 64), Some("36 to 100".into()));
        assert_eq!(mastery_why(false, false, false, 64), Some("Off".into()));
        assert_eq!(mastery_why(false, false, true, 100), Some("No slot left".into()));
        assert_eq!(mastery_why(true, false, true, 100), None);
        assert_eq!(kind_line("Breton", "", 3), "Breton · Level 3");
        assert_eq!(key(Key::Back), Some(SheetRequest::Close));
    }
}
