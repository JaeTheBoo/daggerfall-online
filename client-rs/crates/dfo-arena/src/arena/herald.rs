//! The Herald's choice at the gate and the banners' recruiters (`src/systems/arena/arenaHerald.js`): what each says
//! and which presses stand - a press that cannot be taken is not offered, and a line says why.

use super::ladder::{
    exhibition_for, ladder_title, next_exhibition_hour, next_ladder_bout, ArenaLadder, Exhibition, NextBout,
};
use super::league::{join_refusal, laurel_worn, league_standings, other_banner, roll_league, ArenaLeague};
use super::text::{self, herald as h, recruiter as r, teams as t};
use super::{Choice, ChoiceOption};
use serde::Serialize;

/// `FIGHT_HEALTH_MIN`: the share of health a fighter needs to be let onto the sand.
pub const FIGHT_HEALTH_MIN: f64 = 0.5;

/// `heraldChoice`'s options.
#[derive(Clone, Debug)]
pub struct HeraldIn<'a> {
    /// The game's clock, minutes.
    pub game_minutes: f64,
    /// The bout on the city's sand now (`{ a, b }` its fighters' names).
    pub city_bout: Option<(&'a str, &'a str)>,
    /// The save's ladder.
    pub ladder: Option<&'a ArenaLadder>,
    /// The player's share of health.
    pub health_share: f64,
    /// Whether the host opens the Arena window.
    pub window: bool,
    /// The banners' record.
    pub league: Option<&'a ArenaLeague>,
    /// How many ladder replays the records keep.
    pub replays: i64,
    /// The hour's bout has had its word on this screen.
    pub fought: bool,
}
impl Default for HeraldIn<'_> {
    fn default() -> Self {
        HeraldIn {
            game_minutes: 0.0,
            city_bout: None,
            ladder: None,
            health_share: 1.0,
            window: true,
            league: None,
            replays: 0,
            fought: false,
        }
    }
}
/// `heraldChoice`'s answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeraldChoice {
    /// The lines.
    pub lines: Vec<String>,
    /// The presses.
    pub options: Vec<ChoiceOption>,
    /// The hour's exhibition.
    pub exhibition: Option<Exhibition>,
    /// The player's next ladder bout.
    pub next: Option<NextBout>,
}
fn opt(code: &str, label: Option<&str>, act: &'static str) -> ChoiceOption {
    ChoiceOption { code: code.into(), label: label.map(Into::into), act, stake: None }
}
/// `heraldChoice(o)`: the Herald's lines and presses.
pub fn herald_choice(o: &HeraldIn) -> HeraldChoice {
    let mut lines = Vec::new();
    let g = if o.game_minutes.is_nan() { f64::NAN } else { o.game_minutes };
    let hour = (0f64.max(g) / 60.0).floor();
    let hi = if hour.is_finite() { hour as i64 } else { 0 };
    lines.push(h::GREET[(hi % h::GREET.len() as i64) as usize].to_string());
    lines.push(String::new());
    let ex = exhibition_for(o.game_minutes);
    let can_watch = !o.fought && (o.city_bout.is_some() || ex.as_ref().is_some_and(|e| e.open));
    if let Some((a, b)) = o.city_bout {
        lines.push(h::on_now(a, b));
        if o.fought {
            lines.push(h::UNDER_WAY.into());
        }
    } else if !can_watch {
        lines.push(h::NO_WATCH.into());
        lines.push(h::next_at(&next_exhibition_hour(o.game_minutes)));
    }
    let fresh = super::ladder::new_arena_ladder();
    let ladder = o.ladder.unwrap_or(&fresh);
    let next = next_ladder_bout(ladder);
    let fit = o.health_share >= FIGHT_HEALTH_MIN;
    match &next {
        None => lines.push(h::LADDER_DONE.into()),
        Some(n) => {
            lines.push(h::ladder_next(&n.tier_name, &n.label));
            if !fit {
                lines.push(h::NO_FIGHT.into());
            }
        }
    }
    if let Some(title) = ladder_title(ladder) {
        lines.push(h::title(title));
    }
    if let Some(league) = o.league {
        if let Some(team) = roll_league(league, o.game_minutes).team {
            lines.push(if laurel_worn(league, o.game_minutes) {
                t::LAUREL_YOU.into()
            } else {
                t::under(t::the(&team).unwrap_or(""))
            });
        }
    }
    if o.replays > 0 {
        lines.push(text::replay::HERALD_LINE.into());
    }
    let mut options = Vec::new();
    if can_watch {
        options.push(opt("KeyW", Some(h::WATCH), "watch"));
    }
    if next.is_some() && fit {
        options.push(opt("KeyF", Some(h::FIGHT), "fight"));
    }
    if o.replays > 0 {
        options.push(opt("KeyR", Some(text::replay::HERALD), "replay"));
    }
    if o.window {
        options.push(opt("KeyA", Some(h::WINDOW), "window"));
    }
    options.push(opt("KeyH", Some(h::HALL), "hall"));
    options.push(opt("KeyL", Some(h::LEAVE), "leave"));
    options.push(opt("Escape", None, "leave"));
    HeraldChoice { lines, options, exhibition: ex, next }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// `recruiterChoice({ banner, league, gameMinutes, window })`: a banner's recruiter at the gate.
pub fn recruiter_choice(banner: &str, league: &ArenaLeague, game_minutes: f64, window: bool) -> Choice {
    let me = t::the(banner).unwrap_or("");
    let l = roll_league(league, game_minutes);
    let st = league_standings(&l, game_minutes);
    let mut lines: Vec<String> = r::greet(banner).iter().map(|s| s.to_string()).collect();
    lines.push(String::new());
    lines.push(format!("{}, {}.", cap(&t::season(st.season)), t::season_day(st.day)));
    lines.push(t::standing(st.red, st.blue));
    let why = join_refusal(&l, banner, game_minutes);
    let other = t::the(other_banner(banner)).unwrap_or("");
    match why {
        Some("already") => {
            lines.push(r::yours(me));
            lines.push(t::given(st.given));
            if laurel_worn(&l, game_minutes) {
                lines.push(t::LAUREL_YOU.into());
            }
        }
        Some("other") => lines.push(r::theirs(other)),
        Some("season") => lines.push(r::wait(other)),
        _ => {
            lines.push(r::PITCH.into());
            lines.push(r::RULE.into());
        }
    }
    let mut options = Vec::new();
    if why.is_none() {
        options.push(ChoiceOption { code: "KeyJ".into(), label: Some(r::join(me)), act: "join", stake: None });
    }
    if why == Some("already") {
        options.push(ChoiceOption { code: "KeyQ".into(), label: Some(r::quit(me)), act: "quit", stake: None });
    }
    if window {
        options.push(opt("KeyA", Some(r::WINDOW), "window"));
    }
    options.push(opt("KeyL", Some(r::LEAVE), "leave"));
    options.push(opt("Escape", None, "leave"));
    Choice { lines, options }
}
/// `quitAsk(banner)`: the question before a banner is quit.
pub fn quit_ask(banner: &str) -> Choice {
    Choice {
        lines: vec![r::ask_quit(t::the(banner).unwrap_or("undefined"))],
        options: vec![opt("KeyY", Some(r::YES), "quit"), opt("KeyN", Some(r::NO), "stay"), opt("Escape", None, "stay")],
    }
}
