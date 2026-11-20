//! The enhanced pack's armour readings (armourCard.js): the doll's number on each worn panel, the overall figure's
//! plaque, and the card's comparison of a wear. The numbers come from the rules (wearComparison, dollArmour,
//! overallArmour, struckCounts: dfo-scenerules); this file lays them out.

use crate::card::{delta, tenth, Ink, Line};

/// `PART_NAMES`: DFU's BodyParts order.
pub const PART_NAMES: [&str; 7] = ["Head", "Right arm", "Left arm", "Chest", "Hands", "Legs", "Feet"];
pub const LINES_HEAD: &str = "Compared with what it replaces";

/// A weapon's damage range, `[low, high]`.
pub type Range = [i32; 2];

/// One part a wear moves: the doll's number now and after.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartMove {
    pub part: usize,
    pub before: i32,
    pub after: i32,
}

/// A hand's row: what it holds now (named) and its range, against the weapon's.
#[derive(Debug, Clone, PartialEq)]
pub struct HandRow {
    pub label: String,
    pub held: Option<String>,
    pub before: Option<Range>,
    pub after: Range,
}

/// `wearComparison`'s answer, as the card reads it (pieces named already).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Comparison {
    pub replaces: Vec<String>,
    pub parts: Vec<PartMove>,
    pub damage: Option<(Range, Range)>,
    pub hands: Option<Vec<HandRow>>,
    pub overall: Option<(f64, f64)>,
}

/// `armourBadge`: the part's number and its tip; `nil` (drawn dim) at 0.
pub fn armour_badge(doll: &[i32; 7], part: usize) -> (String, String, bool) {
    let v = doll[part];
    (v.to_string(), format!("{}: armor {v}", PART_NAMES[part]), v == 0)
}

/// `armourPlaque`: "Armour 12.3" and its tip naming the weights (`counts` of `table_len`).
pub fn armour_plaque(overall: f64, counts: &[u32; 7], table_len: u32) -> (Line, String) {
    let fig = format!("{:.1}", tenth(overall));
    let weights: Vec<String> =
        PART_NAMES.iter().zip(counts).map(|(n, c)| format!("{} {c}", n.to_lowercase())).collect();
    let tip = format!(
        "Armor {fig}: the average armor a blow meets, with each part weighted by how often it is hit ({} in {table_len})",
        weights.join(", ")
    );
    (Line::pair("Armour", vec![(fig, Ink::Title)]), tip)
}

fn range(r: Range) -> String {
    format!("{} - {}", r[0], r[1])
}

/// `compareBlock`: the head, then the hands (or the damage), the overall figure and each part. `armour_or_weapon`
/// is false for a piece that is neither (a ring, a shirt): with no part moved it has no block.
pub fn compare_lines(c: &Comparison, armour_or_weapon: bool) -> Option<Vec<Line>> {
    if c.parts.is_empty() && c.damage.is_none() && !armour_or_weapon {
        return None;
    }
    let head = if c.replaces.is_empty() {
        "Replaces nothing".to_string()
    } else {
        format!("Replaces {}", c.replaces.join(", "))
    };
    let mut out = vec![Line::text(head, Ink::Title)];
    let pair_of = |b: Range, a: Range| {
        vec![
            (format!("{} \u{2192} {}", range(b), range(a)), Ink::Plain),
            delta((a[0] - b[0]) as f64, 0),
            ("/".into(), Ink::Dim),
            delta((a[1] - b[1]) as f64, 0),
        ]
    };
    if let Some(hands) = &c.hands {
        for h in hands {
            let spans = match h.before {
                Some(b) => pair_of(b, h.after),
                None => {
                    vec![(format!("{} \u{2192} {}", h.held.as_deref().unwrap_or("empty"), range(h.after)), Ink::Plain)]
                }
            };
            out.push(Line::pair(format!("vs {}", h.label), spans));
        }
    } else if let Some((b, a)) = c.damage {
        out.push(Line::pair("Damage", pair_of(b, a)));
    }
    if let Some((b, a)) = c.overall {
        let (b, a) = (tenth(b), tenth(a));
        out.push(Line::pair("Overall", vec![(format!("{b:.1} \u{2192} {a:.1}"), Ink::Plain), delta(a - b, 1)]));
    }
    for p in &c.parts {
        let spans =
            vec![(format!("{} \u{2192} {}", p.before, p.after), Ink::Plain), delta((p.after - p.before) as f64, 0)];
        out.push(Line::pair(PART_NAMES.get(p.part).copied().unwrap_or("?"), spans));
    }
    Some(out)
}

/// One of `lineComparison`'s rows: the line's words, its change (`None` is new), and the resist count now and after.
#[derive(Debug, Clone, PartialEq)]
pub struct LineRow {
    pub text: String,
    pub delta: Option<i32>,
    pub resist: Option<(i32, i32)>,
}

/// `lineCompareBlock`: each line against the same line on what the wear replaces, then the lines it would lose.
pub fn line_compare_lines(rows: &[LineRow], lost: &[String]) -> Option<Vec<Line>> {
    if rows.is_empty() && lost.is_empty() {
        return None;
    }
    let mut out = vec![Line::text(LINES_HEAD, Ink::Title)];
    for r in rows {
        let d = match r.delta {
            None => ("new".to_string(), Ink::Up),
            Some(d) if d > 0 => (format!("\u{25b2}{d}"), Ink::Up),
            Some(d) if d < 0 => (format!("\u{25bc}{}", -d), Ink::Down),
            Some(_) => ("=".to_string(), Ink::Same),
        };
        let mut spans = vec![(r.text.clone(), Ink::Plain), d];
        if let Some((now, then)) = r.resist {
            spans.push((format!("{now}% \u{2192} {then}% counts"), Ink::Dim));
        }
        out.push(Line { spans, ..Line::default() });
    }
    for t in lost {
        out.push(Line { spans: vec![(t.clone(), Ink::Dim), ("lost".into(), Ink::Down)], ..Line::default() });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cuirass_against_nothing() {
        let c = Comparison {
            parts: vec![PartMove { part: 3, before: 0, after: 7 }],
            overall: Some((0.0, 1.4)),
            ..Comparison::default()
        };
        let l = compare_lines(&c, true).unwrap();
        assert_eq!(l[0].spans[0].0, "Replaces nothing");
        assert_eq!(l[1].key, "Overall");
        assert_eq!(l[1].spans[1], ("+1.4".into(), Ink::Up));
        assert_eq!(l[2].key, "Chest");
        assert_eq!(l[2].spans[0].0, "0 \u{2192} 7");
        assert!(compare_lines(&Comparison::default(), false).is_none());
        let (_, tip) = armour_plaque(3.0, &[2, 3, 3, 4, 4, 3, 1], 20);
        assert!(tip.ends_with("(head 2, right arm 3, left arm 3, chest 4, hands 4, legs 3, feet 1 in 20)"));
    }
}
