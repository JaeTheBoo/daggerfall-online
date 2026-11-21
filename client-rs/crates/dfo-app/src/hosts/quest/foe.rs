//! A quest's foes as the client-run machine reads a party's word of them (src/scenes/quest/questFoeHost.js): a party
//! member's quest foe found on my copy (`partyQuestFoe`, `countsByName`), and a member's kept kills credited to my
//! copy once each (`creditKeptKills` over dfo-scenerules' `KeptKillLedger`). Standing the foes themselves
//! (`bindQuestFoeHost`, `placeFoeEnv`) is the game server's: this client stands no foe of its own.

use dfo_quest::action::Kind;
use dfo_quest::{Machine, Quest};
use dfo_scenerules::scenes::quest::{KeptKillLedger, KeptKillRow};

/// `countsByName`: a Foe of `quest` named `symbol` that a task of its own counts (a `killed` or `injured` trigger
/// naming it), while no quest item rides it.
pub fn counts_by_name(quest: &Quest, symbol: &str) -> bool {
    let rides = (quest.resources.iter())
        .find(|r| r.symbol.name == symbol)
        .and_then(|r| r.foe())
        .is_some_and(|f| !f.item_queue.is_empty());
    !rides
        && (quest.tasks.iter().flat_map(|t| &t.actions)).any(|a| {
            a.is_trigger_condition()
                && match &a.kind {
                    Kind::KilledFoe(k) => k.foe_symbol.name == symbol,
                    Kind::InjuredFoe(k) => k.foe_symbol.name == symbol,
                    _ => false,
                }
        })
}

/// `partyQuestFoe`: my quest (its uid) holding a party member's foe tagged quest `q`, Foe `s` - my copy kept in step
/// with the party, else any live copy of the same quest whose tasks count that Foe.
pub fn party_quest_foe(machine: &Machine, q: &str, s: &str) -> Option<u64> {
    let uid = machine.shared_candidate_named(q)?;
    let quest = machine.quests().iter().find(|x| x.uid == uid)?;
    let holds = quest.resources.iter().any(|r| r.symbol.name == s && r.foe().is_some());
    let linked = machine.has_shared_quest_named(q);
    (holds && !quest.tombstoned && (linked || counts_by_name(quest, s))).then_some(uid)
}

/// `creditKeptKills`: a party member's pose rows onto my copies - each row whose Foe my copy holds is its injury and
/// its kill, once (`ledger.credit`). Answers how many it counted.
pub fn credit_kept_kills(
    machine: &mut Machine,
    ledger: &mut KeptKillLedger,
    owner: &str,
    rows: &[KeptKillRow],
    now: f64,
) -> usize {
    let mut n = 0;
    for r in rows {
        let Some(uid) = party_quest_foe(machine, &r.q, &r.s) else { continue };
        if !ledger.credit(owner, &r.q, &r.s, &r.i.to_string(), now) {
            continue;
        }
        let foe = machine.quest_mut(uid).and_then(|q| q.resource_mut(&r.s)).and_then(|r| r.foe_mut());
        if let Some(foe) = foe {
            foe.injured = true;
            foe.credit_partner_kill(Some(owner));
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_of_no_quest_i_hold_counts_nothing() {
        let Some(mut machine) = crate::hosts::quest::QuestHost::new().machine else { return };
        let mut ledger = KeptKillLedger::default();
        let rows = [KeptKillRow { q: "S0000999".into(), s: "rat".into(), i: 4.0 }];
        assert_eq!(credit_kept_kills(&mut machine, &mut ledger, "acct", &rows, 0.0), 0);
        assert!(party_quest_foe(&machine, "S0000999", "rat").is_none());
    }

    #[test]
    fn a_kill_is_credited_once() {
        let mut ledger = KeptKillLedger::default();
        assert!(ledger.credit("a", "Q", "s", "1", 0.0));
        assert!(!ledger.credit("a", "Q", "s", "1", 10.0), "the same kill twice counts once");
    }
}
