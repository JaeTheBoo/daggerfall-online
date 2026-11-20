//! The Master's work box, ported from `src/ui/professions/masterBox.js`: under a station's recipe at Master, three
//! lines to choose (Bonuses, and Effects one at most), the goods and catalysts it takes, the day's one work and the
//! last result. The options, the goods' counts and whether a choice is refused are the master law's
//! ([`MasterView`] and [`super::ProfState::master_refusal`]); the box keeps each station's picks and the menus' rule.

/// `MASTER_LINES`, `MASTER_PROCS_MAX`.
pub const MASTER_LINES: usize = 3;
pub const MASTER_PROCS_MAX: usize = 1;

/// One option (`masterOptions`' row with `masterOptionWords` said).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MasterOption {
    pub key: String,
    pub words: String,
    /// An effect (a proc), one at most.
    pub proc_: bool,
}

/// One good or catalyst line as the box says it, short when not held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MasterNeed {
    pub words: String,
    pub short: bool,
}

/// The box's frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MasterView {
    pub options: Vec<MasterOption>,
    pub goods: Vec<MasterNeed>,
    pub catalysts: Vec<MasterNeed>,
    /// Today's Master's work is made.
    pub made_today: bool,
    /// The station is free and the goods and catalysts are held (or made from raw): all but the lines.
    pub ready: bool,
    /// The last result of this recipe: its name and its three lines.
    pub last: Option<(String, Vec<String>)>,
}

/// The box's words.
pub const HEAD: &str = "Master's work";
pub const ABOUT: &str =
    "A Legendary piece with three lines you choose. Their values roll in the Legendary band. It carries no Legendary power.";
pub const TAKES: &str = "It takes these goods, the station's fee and these catalysts:";
pub const MADE_TODAY: &str = "Today's Master's work is made. The next can be made after midnight UTC.";
pub const ONE_A_DAY: &str = "One Master's work a day.";
pub const CHOOSE: &str = "Choose a line";
pub const GO: &str = "Make the Master's work";
pub const MAKING: &str = "Making...";
pub const LEGENDARY: &str = "Legendary";

/// "Line 1".
pub fn line_word(i: usize) -> String {
    format!("Line {}", i + 1)
}

/// One station's picks: the recipe they were made for and its lines ('' unchosen).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MasterPicks {
    pub recipe: String,
    pub lines: [String; MASTER_LINES],
}

impl MasterPicks {
    /// `masterPicks`: a new recipe starts empty.
    pub fn for_recipe(&mut self, recipe: &str) -> &mut [String; MASTER_LINES] {
        if self.recipe != recipe {
            *self = MasterPicks { recipe: recipe.into(), ..MasterPicks::default() };
        }
        &mut self.lines
    }
}

/// Whether option `o` is disabled in line `i`'s menu: chosen in another line, or an effect while another line holds
/// one.
pub fn option_disabled(lines: &[String], i: usize, o: &MasterOption, options: &[MasterOption]) -> bool {
    let others: Vec<&String> = lines.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, k)| k).collect();
    let procs = others.iter().filter(|k| options.iter().any(|x| &x.key == **k && x.proc_)).count();
    others.iter().any(|k| **k == o.key) || (o.proc_ && procs >= MASTER_PROCS_MAX)
}

/// The next option line `i` steps to (`dir` -1 or +1) past the disabled ones, '' (unchosen) in the cycle.
pub fn step_pick(lines: &[String], i: usize, options: &[MasterOption], dir: i32) -> String {
    // the menu's order: Bonuses, then Effects
    let order: Vec<&MasterOption> =
        options.iter().filter(|o| !o.proc_).chain(options.iter().filter(|o| o.proc_)).collect();
    let mut keys: Vec<&str> = vec![""];
    keys.extend(order.iter().filter(|o| !option_disabled(lines, i, o, options)).map(|o| o.key.as_str()));
    let at = keys.iter().position(|k| *k == lines[i]).unwrap_or(0) as i64;
    let n = keys.len() as i64;
    keys[(at + dir as i64).rem_euclid(n) as usize].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(k: &str, p: bool) -> MasterOption {
        MasterOption { key: k.into(), words: k.into(), proc_: p }
    }

    #[test]
    fn one_effect_and_no_repeats() {
        let options = [opt("dmg", false), opt("crit", false), opt("fire", true), opt("frost", true)];
        let lines = ["dmg".to_string(), "fire".to_string(), String::new()];
        assert!(option_disabled(&lines, 2, &options[0], &options));
        assert!(!option_disabled(&lines, 2, &options[1], &options));
        assert!(option_disabled(&lines, 2, &options[3], &options));
        assert!(!option_disabled(&lines, 1, &options[3], &options));
        assert_eq!(step_pick(&lines, 2, &options, 1), "crit");
        assert_eq!(step_pick(&lines, 2, &options, -1), "crit");
        let mut p = MasterPicks::default();
        p.for_recipe("a")[0] = "dmg".into();
        assert_eq!(p.for_recipe("a")[0], "dmg");
        assert_eq!(p.for_recipe("b")[0], "");
    }
}
