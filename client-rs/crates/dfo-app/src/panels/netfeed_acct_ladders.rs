//! qlJournal's ladders: src/scenes/quest/questBridge.js `ladderRows` over systems/questlines/qlLadders.js `ladders`,
//! read off the save (its memberships, level and the questline layer's `history`) and the quest pack's lists.

use std::sync::OnceLock;

use dfo_rulesd::systems::quest::quest_lists::QuestLists;
use dfo_rulesd::systems::questlines::ladders::ladders;
use dfo_society::guild_words::{English, Words};
use dfo_society::guilds::{Membership, Memberships};
use dfo_ui_systems::questlines::{Ladder, LadderQuest, QlEntry, Rung};
use serde_json::Value;

/// `questLists.guilds`: the pack's lists, read once.
fn lists() -> &'static QuestLists {
    static LISTS: OnceLock<QuestLists> = OnceLock::new();
    LISTS.get_or_init(|| {
        let pack = crate::world::sites::quest_pack();
        let read = |n: &str| pack.read_list_table(n).map(|t| t.strip_prefix('\u{feff}').unwrap_or(t).to_string());
        QuestLists::load(&read, &[], false)
    })
}

/// guilds.js `activeMemberships`: the vampire's book while the curse holds, else the mortal one; a flat (old) book
/// is the mortal one.
// shortcut: carryInvitationOnly's swap is not run, upgrade when a cursed member's ladders differ.
pub fn memberships(e: &Value) -> Memberships {
    let store = e.get("guildMemberships");
    let vamp = e.pointer("/racialOverride/racial").and_then(Value::as_str) == Some("vampirism")
        && !e.pointer("/racialOverride/ended").and_then(Value::as_bool).unwrap_or(false);
    let book = match store {
        Some(s) if s.get("mortal").is_some() || s.get("vampire").is_some() => {
            s.get(if vamp { "vampire" } else { "mortal" })
        }
        other => other,
    };
    book.and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(k, m)| {
            Some((
                k.parse::<i64>().ok()?,
                Membership {
                    guild: m.get("guild")?.as_str()?.to_string(),
                    rank: m.get("rank").and_then(Value::as_f64)? as i64,
                    last_rank_change: m.get("lastRankChange").and_then(Value::as_f64).unwrap_or(f64::NAN),
                    probation: m.get("probation").and_then(Value::as_bool).unwrap_or(false),
                },
            ))
        })
        .collect()
}

/// questBridge.js `questTitle`: the pack's DisplayName, else the name.
fn quest_title(name: &str) -> String {
    crate::world::sites::quest_pack()
        .get_quest_source_lines(name, true, "")
        .and_then(|ls| {
            ls.iter().find_map(|l| {
                let t = l.trim_start();
                (t.len() >= 12 && t[..12].eq_ignore_ascii_case("DisplayName:")).then(|| t[12..].trim().to_string())
            })
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.to_string())
}

/// questBridge.js `ladderRows`, as journal entries. `adult` is PlayerNudity.
// CLIENT-DECIDES: adult rows stay off (this client has no ChildGuard setting).
pub fn ladder_entries(e: &Value) -> Vec<QlEntry> {
    let history = e.pointer("/quest/questlines/history").and_then(Value::as_object);
    let done = |n: &str| history.is_some_and(|h| h.contains_key(n));
    let level = e.get("level").and_then(Value::as_f64).unwrap_or(1.0);
    ladders(&memberships(e), &lists().guilds, &done, level, false, &English)
        .into_iter()
        .map(|l| QlEntry::Ladder {
            title: English.faction_name(l.faction_id).unwrap_or_else(|| l.key.to_string()),
            ladder: Ladder {
                rank_title: l.rank_title,
                rungs: l
                    .rungs
                    .into_iter()
                    .map(|r| Rung {
                        title: r.title,
                        reached: r.reached,
                        quests: r
                            .quests
                            .into_iter()
                            .map(|q| LadderQuest { title: quest_title(&q.name), done: q.done, flagship: q.flagship })
                            .collect(),
                    })
                    .collect(),
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curse_reads_the_vampire_book() {
        let e = serde_json::json!({
            "guildMemberships": { "mortal": { "40": { "guild": "Mages Guild", "rank": 2 } }, "vampire": {} },
            "racialOverride": { "racial": "vampirism" }
        });
        assert!(memberships(&e).is_empty());
        let flat = serde_json::json!({ "guildMemberships": { "40": { "guild": "Mages Guild", "rank": 2 } } });
        assert_eq!(memberships(&flat).get(&40).map(|m| m.rank), Some(2));
    }
}
