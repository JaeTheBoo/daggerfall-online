//! A gem's kind and grade (`src/systems/loot/gemGrades.js`): DFU's eight gems are the plain grade; the port's four
//! other grades of each are template rows 1900..1931.

use crate::shared::{js, round};

/// DFU's eight gems, the kinds, in their templates' order (the Gems group, 0..7).
pub const GEM_IDS: [&str; 8] = ["ruby", "emerald", "sapphire", "diamond", "jade", "turquoise", "malachite", "amber"];
/// Each kind's name, in `GEM_IDS` order.
pub const GEM_KIND_NAMES: [&str; 8] =
    ["Ruby", "Emerald", "Sapphire", "Diamond", "Jade", "Turquoise", "Malachite", "Amber"];
/// A gem's grade, poorest first.
pub const GEM_GRADES: [&str; 5] = ["chipped", "flawed", "plain", "flawless", "perfect"];
/// The grades the port's rows carry, in their rows' order.
pub const GEM_ROW_GRADES: [&str; 4] = ["chipped", "flawed", "flawless", "perfect"];
/// The port's first graded row.
pub const GEM_GRADE_TEMPLATE_BASE: i64 = 1900;

/// A grade's word ("" for plain).
pub fn gem_grade_word(grade: &str) -> Option<&'static str> {
    Some(match grade {
        "chipped" => "Chipped",
        "flawed" => "Flawed",
        "plain" => "",
        "flawless" => "Flawless",
        "perfect" => "Perfect",
        _ => return None,
    })
}

/// `GEM_GRADE_TEMPLATES`: the port's 32 rows in order.
pub fn gem_grade_templates() -> Vec<i64> {
    (0..GEM_ROW_GRADES.len() as i64).flat_map(|g| (0..8).map(move |k| GEM_GRADE_TEMPLATE_BASE + g * 8 + k)).collect()
}

/// `gemId(kind, grade)`: the kind alone for a plain gem, else `grade-kind`.
pub fn gem_id(kind: &str, grade: &str) -> String {
    if grade == "plain" {
        kind.to_string()
    } else {
        format!("{grade}-{kind}")
    }
}

/// `ALL_GEM_IDS`: DFU's eight, then the port's thirty-two in their rows' order.
pub fn all_gem_ids() -> &'static [String] {
    static IDS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let mut v: Vec<String> = GEM_IDS.iter().map(|s| s.to_string()).collect();
        for g in GEM_ROW_GRADES {
            for k in GEM_IDS {
                v.push(gem_id(k, g));
            }
        }
        v
    })
}

/// `isGemId(id)`.
pub fn is_gem_id(id: &str) -> bool {
    all_gem_ids().iter().any(|x| x == id)
}

/// `gemKind(id)`: the kind of a gem id, `None` for anything else.
pub fn gem_kind(id: &str) -> Option<&str> {
    is_gem_id(id).then(|| id.find('-').map_or(id, |i| &id[i + 1..]))
}

/// `gemGrade(id)`: the grade of a gem id, `None` for anything else.
pub fn gem_grade(id: &str) -> Option<&str> {
    is_gem_id(id).then(|| id.find('-').map_or("plain", |i| &id[..i]))
}

/// `GEM_NAMES[id]`: "Ruby", "Flawless Ruby".
pub fn gem_name(id: &str) -> Option<String> {
    let kind = gem_kind(id)?;
    let k = GEM_IDS.iter().position(|x| *x == kind)?;
    let w = gem_grade_word(gem_grade(id)?)?;
    Some(format!("{w} {}", GEM_KIND_NAMES[k]).trim().to_string())
}

/// `gemTemplateOf(id)`: the template a gem is minted on, `None` for no gem.
pub fn gem_template_of(id: &str) -> Option<i64> {
    if !is_gem_id(id) {
        return None;
    }
    if id.contains('-') {
        let at = all_gem_ids().iter().position(|x| x == id)? - GEM_IDS.len();
        gem_grade_templates().get(at).copied()
    } else {
        GEM_IDS.iter().position(|x| *x == id).map(|i| i as i64)
    }
}

/// `GEM_GRADE_PRICE[grade]`.
pub fn gem_grade_price(grade: &str) -> Option<f64> {
    Some(match grade {
        "chipped" => 0.25,
        "flawed" => 0.5,
        "plain" => 1.0,
        "flawless" => 2.0,
        "perfect" => 4.0,
        _ => return None,
    })
}

/// `gradedGemPrice(basePrice, grade)`: the grade's share of the kind's price, rounded, never under one gold.
pub fn graded_gem_price(base_price: f64, grade: &str) -> f64 {
    js::max(1.0, round(base_price * gem_grade_price(grade).unwrap_or(1.0)))
}
