//! `src/systems/questlines/qlLadders.js`: the guilds' ladders - each guild a player is a member of read as a
//! questline whose rungs are its ranks, each rung the quests its list offers a member at that rank, flagships marked.
//!
//! Read, never kept: the memberships, the lists' rows by guild group, the sheets (a flagship has a branch) and what
//! the layer saw finished well (`done`).

use dfo_quest::questlines::sheets::sheet_for;
use dfo_society::guild_words::Words;
use dfo_society::guilds::{is_member, order_of, quest_rank_for, temple_of, GuildDef, Memberships, GUILDS};

use crate::systems::quest::quest_lists::{membership_status, QuestData};

/// A list row's floor that is a rank (0-9); 10 and above is a reputation, read as no rung.
const RANK_FLOORS: i32 = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct LadderQuest {
    pub name: String,
    pub done: bool,
    pub flagship: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rung {
    pub rank: i32,
    pub title: String,
    pub reached: bool,
    pub quests: Vec<LadderQuest>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ladder {
    pub key: &'static str,
    pub group: i64,
    pub faction_id: i64,
    pub rank: i64,
    pub rank_title: String,
    pub rungs: Vec<Rung>,
}

/// `guildOfMembership`: one of the guilds by name, or a temple's or an order's by its `Temple:`/`Order:` name.
pub fn guild_of_membership(guild: &str) -> Option<GuildDef> {
    if let Some(d) = guild.strip_prefix("Temple:") {
        return temple_of(d);
    }
    if let Some(o) = guild.strip_prefix("Order:") {
        return order_of(o);
    }
    GUILDS.iter().find(|g| g.name == guild).copied()
}

/// `ladders`: one ladder a guild the player is a member of, its rungs rank by rank. `pools` are the lists' guild
/// rows by group (`QuestLists::guilds`); `done` says a quest was seen finished well.
pub fn ladders(
    memberships: &Memberships,
    pools: &[(i32, Vec<QuestData>)],
    done: &dyn Fn(&str) -> bool,
    level: f64,
    adult: bool,
    words: &dyn Words,
) -> Vec<Ladder> {
    let pool_of = |g: i64| pools.iter().find(|(k, _)| i64::from(*k) == g).map(|(_, l)| l.as_slice());
    let mut out = Vec::new();
    for (group, m) in memberships {
        if !is_member(Some(m)) {
            continue;
        }
        let Some(g) = guild_of_membership(&m.guild) else { continue };
        let divine = g.divine().and_then(membership_status);
        let offers = quest_rank_for(Some(&g), m.rank as f64, level);
        let rows = pool_of(g.guild_group).or_else(|| pool_of(*group)).unwrap_or(&[]);
        let mut by_rank: Vec<(i32, Vec<LadderQuest>)> = Vec::new();
        for r in rows.iter().filter(|r| {
            (r.membership == Some('M') || (divine.is_some() && r.membership == divine))
                && (0..RANK_FLOORS).contains(&r.min_req)
                && (!r.adult || adult)
        }) {
            let name = r.name.to_uppercase();
            let q = LadderQuest {
                done: done(&name),
                flagship: sheet_for(&name).is_some_and(|s| !s.branches.is_empty()),
                name,
            };
            let slot = match by_rank.iter().position(|(k, _)| *k == r.min_req) {
                Some(i) => &mut by_rank[i].1,
                None => {
                    by_rank.push((r.min_req, Vec::new()));
                    &mut by_rank.last_mut().expect("just pushed").1
                }
            };
            // A Map keyed by name: a repeat replaces the entry in its first place.
            match slot.iter_mut().find(|e| e.name == q.name) {
                Some(e) => *e = q,
                None => slot.push(q),
            }
        }
        by_rank.sort_by_key(|(k, _)| *k);
        let titles = g.rank_titles(words);
        let title = |rank: i64| {
            usize::try_from(rank).ok().and_then(|i| titles.get(i).cloned()).unwrap_or_else(|| rank.to_string())
        };
        let rungs = by_rank
            .into_iter()
            .map(|(rank, mut quests)| {
                // shortcut: byte order stands in for localeCompare, alike for the lists' A-Z/0-9 names.
                quests.sort_by(|a, b| a.name.cmp(&b.name));
                Rung { rank, title: title(rank.into()), reached: offers >= f64::from(rank), quests }
            })
            .collect();
        out.push(Ladder {
            key: g.name,
            group: g.guild_group,
            faction_id: g.faction_id,
            rank: m.rank,
            rank_title: title(m.rank),
            rungs,
        });
    }
    out
}
