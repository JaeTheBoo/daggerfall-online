//! The hosts the rules side asked for (dfo-rulesf's README, NOT REACHED): what the JS's setters hand each rule, made
//! from what this client shows, and what each rule's answer asks of the host. The rules are dfo-rulesf's; every one
//! here is CLIENT-DECIDES in the JS, so the native host never applies an outcome: a step that would change the
//! character goes to the server as a request, and only what is shown (a video, a word on a bar) stays here.

use std::collections::HashSet;

use dfo_intent::{Intent, UiAsk};
use dfo_rulesf::systems::boss_traits::{boss_traits_most, boss_traits_of_mask, trait_title, trait_word};
use dfo_rulesf::systems::crime_guilds::{handle_starting_crime_guild_quests, CrimeGuilds};
use dfo_rulesf::systems::infection::{infection_step, live_infections, InfectionStep};
use dfo_rulesf::systems::passive_specials::PassiveHost;
use dfo_rulesf::systems::wear_law::WearMove;
use serde_json::Value;

fn ask(screen: &str, verb: &str, args: Vec<String>) -> Intent {
    Intent::Ui(UiAsk { screen: screen.into(), verb: verb.into(), args })
}

/// What a round of infections asks of the host (`runInfections`'s `playVideo` and its deploy).
#[derive(Debug, Clone, PartialEq)]
pub enum InfectionCue {
    /// Play this video (the dream, or vampirism's fake death).
    Video(&'static str),
    /// Ask the server for the turn of this infection (`deployInfection`: the clock raise, the cemetery, the curse).
    Deploy(Intent),
}

/// `setInfectionHost` and `runInfections`: each live infection's step on `day`, a video played once per entry and
/// step (the JS marks `dreamScheduled` / `deathScheduled` on the served entry; this host keeps what it pushed).
#[derive(Debug, Default)]
pub struct InfectionHost {
    pushed: HashSet<(String, &'static str)>,
}

impl InfectionHost {
    pub fn run(&mut self, entity: &Value, day: f64) -> Vec<InfectionCue> {
        let mut out = Vec::new();
        for entry in live_infections(entity) {
            let key = entry.get("infection").and_then(Value::as_str).unwrap_or("").to_owned();
            let step = infection_step(entry, day);
            match step {
                InfectionStep::Idle => {}
                InfectionStep::Dream(v) | InfectionStep::Death(v) => {
                    if self.pushed.insert((key.clone(), step.kind())) {
                        out.push(InfectionCue::Video(v));
                    }
                    if matches!(step, InfectionStep::Death(_)) {
                        out.push(InfectionCue::Deploy(ask("infection", "deploy", vec![key])));
                    }
                }
                InfectionStep::Deploy => {
                    if self.pushed.insert((key.clone(), "deploy")) {
                        out.push(InfectionCue::Deploy(ask("infection", "deploy", vec![key])));
                    }
                }
            }
        }
        out
    }
}

/// `layWorn`'s equip act: dfo-rulesf `lay_worn_moves`' moves as the requests that make them. `table` holds the id worn
/// in each slot, `items` the pack's ids the moves index; a slot changes as each move is made.
pub fn lay_worn_intents(moves: &[WearMove], table: &[Option<u64>], items: &[u64]) -> Vec<Intent> {
    let mut t = table.to_vec();
    let mut out = Vec::new();
    for m in moves {
        match *m {
            WearMove::Off(s) => {
                if let Some(id) = t.get_mut(s as usize).and_then(Option::take) {
                    out.push(Intent::Unequip { item: id });
                }
            }
            WearMove::On(i, s) => {
                if let (Some(&id), Some(cell)) = (items.get(i), t.get_mut(s as usize)) {
                    *cell = Some(id);
                    out.push(Intent::Equip { item: id });
                }
            }
        }
    }
    out
}

/// `setCrimeGuildQuestHost` / `setCrimeGuildClock`: a letter come due asks the server to start its initiation
/// quest; the tallies here are the served entity's, so the letter's own clock is not written back.
pub fn crime_guild_asks(e: &CrimeGuilds, now: f64, inside: bool, online: bool) -> Vec<Intent> {
    let mut held = *e;
    let mut out = Vec::new();
    let mut start = |quest: &str, faction: f64| {
        out.push(ask("crimeGuild", "startQuest", vec![quest.into(), faction.to_string()]));
        true
    };
    handle_starting_crime_guild_quests(&mut held, now, inside, online, Some(&mut start));
    out
}

/// `setPassiveSpecialsHost`: what the client shows of where the player stands.
pub fn passive_host(clock_minutes: f64, inside: bool, in_dungeon: bool, swimming: bool) -> PassiveHost {
    // holy places and prisons are the server's to say; the shown place has neither mark
    PassiveHost { now: Some(clock_minutes), inside, in_prison: false, holy_place: false, swimming, in_dungeon }
}

/// The boss bar's title (src/systems/bossTraits.js `title`): the first trait's word before the name, at most the traits a
/// leader or the Colossus may carry; the name alone with none.
pub fn boss_bar_title(name: &str, mask: f64, leader: bool, colossus: bool) -> String {
    match boss_traits_of_mask(mask, Some(boss_traits_most(leader, colossus))).first() {
        Some(id) => trait_title(trait_word(id), name),
        None => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn worn_moves_become_requests_in_order() {
        let moves = [WearMove::Off(2), WearMove::On(1, 2), WearMove::Off(5)];
        let got = lay_worn_intents(&moves, &[None, None, Some(9), None, None, None], &[4, 7]);
        assert_eq!(got, [Intent::Unequip { item: 9 }, Intent::Equip { item: 7 }]);
    }

    #[test]
    fn an_infection_plays_its_dream_once() {
        let mut h = InfectionHost::default();
        let e = json!({"activeEffects": [{"infection": "Vampirism", "startingDay": 0, "daysOfSymptomsLeft": -1}]});
        let first = h.run(&e, 2.0);
        let again = h.run(&e, 2.0);
        assert_eq!(first.iter().filter(|c| matches!(c, InfectionCue::Video(_))).count(), 1, "{first:?}");
        assert!(again.iter().all(|c| !matches!(c, InfectionCue::Video(_))));
        assert!(h.run(&json!({}), 2.0).is_empty());
    }

    #[test]
    fn a_due_letter_asks_for_its_quest() {
        let e = CrimeGuilds { time_for_thieves_guild_letter: 10.0, ..CrimeGuilds::default() };
        assert_eq!(crime_guild_asks(&e, 100.0, false, false).len(), 1);
        assert!(crime_guild_asks(&e, 100.0, true, false).is_empty(), "inside: no letter");
        assert_eq!(boss_bar_title("Gortwog", 0.0, true, false), "Gortwog");
    }
}
