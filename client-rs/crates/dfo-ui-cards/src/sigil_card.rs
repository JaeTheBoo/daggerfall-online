//! A sigil's card (sigilCard.js): the stage gems, the growth meter and the damage line. `sigilView` and its progress
//! words are the rules' (dfo-scenerules); the duel sleep of a set's sigil is applied here as the JS does it.

use crate::card::{Ink, Line, Pip};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stage {
    pub name: String,
    pub grown: bool,
    pub awake: bool,
}

/// `sigilView` as the card reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SigilView {
    pub name: String,
    pub stage: i32,
    pub rank: i32,
    pub dormant: bool,
    /// Renown holds it below its growth.
    pub held: bool,
    /// A weapon's sigil (it adds damage); armour's grows its set.
    pub blow: bool,
    pub pct: f64,
    pub full: f64,
    pub frac: f64,
    pub xp: u64,
    pub to: Option<u64>,
    pub party: u32,
    pub unlock: u32,
    pub stages: Vec<Stage>,
    /// `sigilProgressText`'s words.
    pub progress: String,
}

fn pct_text(p: f64) -> String {
    if p.fract() == 0.0 {
        format!("{p}")
    } else {
        format!("{p:.1}")
    }
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

const GEM: [f64; 4] = [0.95, 0.80, 0.45, 1.0];

/// `sigilCard`: `set_piece` for a set's piece, `duel_sleep` when sets sleep in a duel.
pub fn sigil_card_lines(v0: &SigilView, full: bool, set_piece: bool, duel_sleep: bool) -> Vec<Line> {
    let duel = set_piece && !v0.blow && duel_sleep;
    let mut v = v0.clone();
    if duel {
        v.dormant = true;
        v.held = false;
        v.name = "Asleep".into();
        v.stages.iter_mut().for_each(|s| s.awake = false);
    }
    let gems = |next: Option<usize>| -> Vec<Pip> {
        v.stages
            .iter()
            .enumerate()
            .map(|(i, s)| Pip { on: s.grown || Some(i) == next, ink: if s.awake { Ink::Rgb(GEM) } else { Ink::Dim } })
            .collect()
    };
    let next_name = v.stages.get((v.stage + 1).max(0) as usize).map(|s| s.name.clone()).unwrap_or_default();
    let mut out = Vec::new();
    if !full {
        let prog = match v.to {
            None => "Fully grown".to_string(),
            Some(to) => format!("{}/{}", thousands(v.xp), thousands(to)),
        };
        out.push(Line {
            spans: vec![("Sigil".into(), Ink::Dim), (v.name.clone(), Ink::Title), (prog, Ink::Dim)],
            pips: gems(usize::try_from(v.rank + 1).ok()),
            ..Line::default()
        });
        if v.blow {
            let t = if v.dormant {
                format!("Works online: up to +{}% damage", v.full)
            } else {
                format!("+{}% damage (up to +{}%)", pct_text(v.pct), v.full)
            };
            out.push(Line::text(t, Ink::Plain));
        } else if !set_piece {
            out.push(Line::text("A sigil with no set", Ink::Plain));
        }
        if v.held {
            out.push(Line::text(format!("Renown limit: {next_name} at Renown {}", v.unlock), Ink::Dim));
        }
        return out;
    }
    out.push(Line { spans: vec![("Sigil".into(), Ink::Dim), (v.name.clone(), Ink::Title)], ..Line::default() });
    let effect = if !v.blow {
        if !set_piece {
            "A sigil with no set".to_string()
        } else if duel {
            "A set's sigil: inactive in a duel".into()
        } else if v.dormant {
            "A set's sigil: works online only".into()
        } else {
            "A set's sigil: the set grows with its lowest piece".into()
        }
    } else if v.dormant {
        format!("Works online only: +{}% damage at Ascendant", v.full)
    } else {
        format!("+{}% damage now \u{b7} +{}% at Ascendant", pct_text(v.pct), v.full)
    };
    out.push(Line { spans: vec![(effect, Ink::Plain)], pips: gems(None), bar: Some(v.frac), ..Line::default() });
    let mut prog = vec![(v.progress.clone(), Ink::Plain)];
    if v.party > 1 {
        prog.push((format!("won in a fight of {}", v.party), Ink::Dim));
    }
    out.push(Line { spans: prog, ..Line::default() });
    if v.held {
        out.push(Line::text(
            format!("Your Renown limits it to {}. {next_name} at Renown {}", v.name, v.unlock),
            Ink::Dim,
        ));
    } else if !v.dormant && v.xp == 0 {
        let t = if v.blow {
            "It grows as you earn Renown with this weapon."
        } else {
            "It grows as you earn Renown wearing it."
        };
        out.push(Line::text(t, Ink::Dim));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_and_duel() {
        let v = SigilView {
            name: "Kindled".into(),
            blow: true,
            pct: 2.5,
            full: 10.0,
            xp: 7420,
            to: Some(12500),
            stages: vec![Stage { name: "Kindled".into(), grown: true, awake: true }, Stage::default()],
            ..SigilView::default()
        };
        let c = sigil_card_lines(&v, false, false, false);
        assert_eq!(c[0].spans[2].0, "7,420/12,500");
        assert_eq!(c[1].spans[0].0, "+2.5% damage (up to +10%)");
        let mut armour = v.clone();
        armour.blow = false;
        let d = sigil_card_lines(&armour, true, true, true);
        assert_eq!(d[0].spans[1].0, "Asleep");
        assert_eq!(d[1].spans[0].0, "A set's sigil: inactive in a duel");
    }
}
