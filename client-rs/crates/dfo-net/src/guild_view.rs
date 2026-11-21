//! The player's guild as the guild window reads it: the answer to `accountGuilds.mine` (src/net/guild/guildBook.js
//! `_refresh`: `this.guild = mine.data?.guild ?? null`), the view the service builds (server-account/src/guilds.js
//! `viewOf`), put on the Player's `guild`.

use dfo_intent::Guild;
use serde_json::Value;

/// `GUILD_RANK_MASTER` (src/net/guild/guildLaw.js).
pub const GUILD_RANK_MASTER: i64 = 0;
/// `GUILD_RANK_NAMES` (src/net/guild/guildLaw.js): the defaults where the view names none.
pub const GUILD_RANK_NAMES: [&str; 4] = ["Guildmaster", "Officer", "Member", "Recruit"];
/// `GUILD_RANKS_MIN`, `GUILD_RANKS_MAX` (src/net/guild/guildLaw.js).
pub const GUILD_RANKS_MIN: usize = 4;
pub const GUILD_RANKS_MAX: usize = 8;

/// `GUILD_POWERS_EDITABLE` (guildLaw.js) with each one's words (src/ui/guild/guildRanksPage.js `guildPowerName`).
pub const GUILD_POWERS_EDITABLE: [(&str, &str); 11] = [
    ("invite", "Invite and answer requests"),
    ("remove", "Remove lower ranks"),
    ("promote", "Promote and demote"),
    ("deposit", "Put into the treasuries"),
    ("withdraw", "Take from the treasuries"),
    ("vaultGrant", "Set vault access"),
    ("shop", "Buy hall furniture"),
    ("logo", "Send a guild logo"),
    ("hallEntry", "Choose who enters the hall"),
    ("decorate", "Decorate the hall"),
    ("notes", "Take down board notes"),
];

/// `guildMay(rank, power, table)` (guildLaw.js): the guildmaster may do all; another rank as the table lists it.
fn may(rank: i64, power: &str, powers: &Value) -> bool {
    rank == GUILD_RANK_MASTER || powers[power].as_array().is_some_and(|r| r.iter().any(|x| x.as_i64() == Some(rank)))
}

/// JS truthiness of a view field: present, not null, false, 0 or "".
fn truthy(v: &Value) -> bool {
    !(v.is_null() || *v == Value::Bool(false) || v.as_f64() == Some(0.0) || v.as_str() == Some(""))
}

/// The Player's guild from the `mine` answer: None for a character in none (`guild: null`) or a refused read.
pub fn guild_of_mine(answer: &Value) -> Option<Guild> {
    if answer.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let v = answer.get("data").unwrap_or(answer).get("guild").filter(|g| g.is_object())?;
    let rank = v["rank"].as_i64().unwrap_or(i64::MAX);
    // guildRanksPage.js namesOf: the guild's own names, else the defaults
    let rank_names: Vec<String> = match v["ranks"].as_array().filter(|r| r.len() >= GUILD_RANKS_MIN) {
        Some(r) => r.iter().map(|n| n.as_str().unwrap_or_default().to_string()).collect(),
        None => GUILD_RANK_NAMES.map(String::from).to_vec(),
    };
    let n = rank_names.len();
    let members = v["members"].as_array().cloned().unwrap_or_default();
    let rank_counts = (0..n).map(|r| members.iter().filter(|m| m["rank"].as_i64() == Some(r as i64)).count()).collect();
    let powers_v = &v["powers"];
    // guildRanksPage.js gridNodes: each editable power a row (guildPowerName its words), a rank a column; the
    // guildmaster holds every one, another rank as `holders` reads the view's table
    let powers = GUILD_POWERS_EDITABLE
        .iter()
        .map(|(k, words)| {
            let r = powers_v[*k].as_array();
            let held = |i: usize| i == 0 || r.is_some_and(|a| a.iter().any(|x| x.as_u64() == Some(i as u64)));
            (k.to_string(), words.to_string(), (0..n).map(held).collect())
        })
        .collect();
    let master = may(rank, "renameRanks", powers_v);
    // guildLogoPage.js guildLogoNodes: the approved logo, a review under way, and whether this rank sends one
    // (socialPanel.js `guildMay(me, 'logo', v.powers)`; the guildmaster's alone while the table says `[0]`)
    let logo = dfo_ui_cards::guild::logo_view(&dfo_ui_cards::guild::LogoFacts {
        approved: truthy(&v["logo"]),
        under_review: truthy(&v["logoReview"]),
        may: may(rank, "logo", powers_v),
        master_only: powers_v.get("logo").is_none_or(|l| *l == serde_json::json!([0])),
    });
    Some(Guild {
        name: v["name"].as_str().unwrap_or_default().to_string(),
        marks: v["treasury"].as_i64().unwrap_or(0),
        guild_marks: v["marks"].as_i64().unwrap_or(0),
        rank_names,
        rank_counts,
        master,
        powers,
        can_add_rank: master && n < GUILD_RANKS_MAX,
        can_remove_rank: master && n > GUILD_RANKS_MIN,
        requests: v["requests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|q| q["name"].as_str().map(str::to_string))
            .collect(),
        can_answer: may(rank, "invite", powers_v),
        logo_state: logo.state,
        logo_send: logo.can_send,
        logo_withdraw: logo.can_withdraw,
        logo_take_down: logo.can_take_down,
        ..Guild::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_mine_answer_fills_the_window() {
        let a = json!({ "ok": true, "data": { "guild": {
            "name": "Order of the Hart", "rank": 0, "treasury": 120, "ranks": ["Lord", "Knight", "Squire", "Page"],
            "powers": { "invite": [0, 1], "deposit": [0, 1, 2, 3] },
            "members": [{ "rank": 0 }, { "rank": 2 }, { "rank": 2 }],
            "requests": [{ "id": "q1", "name": "Wanderer", "at": 1 }] } } });
        let g = guild_of_mine(&a).unwrap();
        assert_eq!((g.name.as_str(), g.marks, g.master, g.can_answer), ("Order of the Hart", 120, true, true));
        assert_eq!(g.rank_counts, vec![1, 0, 2, 0]);
        assert_eq!(g.rank_names[0], "Lord");
        assert_eq!(g.requests, vec!["Wanderer".to_string()]);
        assert!(g.can_add_rank && !g.can_remove_rank);
        let invite = g.powers.iter().find(|p| p.0 == "invite").unwrap();
        assert_eq!(invite.2, vec![true, true, false, false]);
        // none, or a refusal: no guild
        assert!(guild_of_mine(&json!({ "ok": true, "data": { "guild": null } })).is_none());
        assert!(guild_of_mine(&json!({ "ok": false })).is_none());
        // the logo card: the guildmaster may send one; a review under way may be withdrawn
        assert!(g.logo_send && !g.logo_withdraw && !g.logo_take_down);
        assert!(g.logo_state.starts_with("A square picture"));
        let a = json!({ "ok": true, "data": { "guild": { "name": "H", "rank": 2, "logo": "k1", "logoReview": { "at": 1 } } } });
        let g = guild_of_mine(&a).unwrap();
        assert!(g.logo_state.starts_with("Approved.") && g.logo_state.contains("under review"));
        assert!(!g.logo_send && !g.logo_withdraw && !g.logo_take_down);
    }
}
