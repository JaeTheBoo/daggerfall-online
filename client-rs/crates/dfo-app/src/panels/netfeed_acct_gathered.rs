//! pkg-panels-acct: src/ui/collections/gatheredPart.js over the character's save and the account's wardrobe: the
//! Trophies and the Fish (gatheredLog.js, `modData.gatheredLog`), the Tunes (musicBox.js, `modData.musicBox`) and
//! the Annals' pages (the wardrobe's `annals` bits).

use dfo_ui_systems::collections::{Gathered, GatheredRow};
use serde_json::Value;

/// trophies.js `TROPHY_BEASTS` (the bounty tiers' foes, then the high hides' foes, once each), then a mod's beast
/// once taken (gatheredPart.js `trophyKeys`).
fn trophy_keys(log: &dfo_trades::hunt::trophies::GatheredLog) -> Vec<i64> {
    let tiers = dfo_trades::bounty::board::BOUNTY_TIERS.iter().flat_map(|t| t.foes.iter().copied());
    let hides = dfo_trades::professions::materials::rows()
        .hides
        .iter()
        .filter(|h| h.tier >= dfo_trades::hunt::skin::HIGH_HIDE_TIER as f64)
        .filter_map(|h| h.hide.as_ref())
        .flat_map(|p| p.foes.iter().copied());
    let mut keys: Vec<i64> = Vec::new();
    for k in tiers.chain(hides).chain(log.trophies.keys().copied()) {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    keys
}

/// `drawGatheredPart`'s rows for `part`: every row of the set, held or not (`day` None: not yet).
pub fn gathered(part: Gathered, save: &Value, wardrobe: Option<&Value>) -> Vec<GatheredRow> {
    let log =
        dfo_trades::hunt::trophies::GatheredLog::read(save.pointer("/modData/gatheredLog").unwrap_or(&Value::Null));
    let row = |name: String, g: Option<&dfo_trades::hunt::trophies::Gathered>| GatheredRow {
        name,
        day: g.map(|g| g.day),
        n: g.map_or(0, |g| g.n),
        ..GatheredRow::default()
    };
    match part {
        Gathered::Trophies => trophy_keys(&log)
            .into_iter()
            .map(|k| row(dfo_trades::hunt::trophies::trophy_beast_name(k), log.trophies.get(&k)))
            .collect(),
        Gathered::Fish => dfo_worldrules::fish::catalog()
            .iter()
            .map(|s| row(s.item_name.clone(), log.fish.get(&(s.template_index as i64))))
            .collect(),
        Gathered::Tunes => {
            let mb = dfo_sysa::music_box::read_music_box(save.pointer("/modData/musicBox"));
            dfo_sysa::music_box::MUSIC_TUNES
                .iter()
                .map(|x| {
                    let day = mb.tunes.get(x.key).and_then(Value::as_i64);
                    GatheredRow { name: dfo_sysa::music_box::tune_name(x.key), day, ..GatheredRow::default() }
                })
                .collect()
        }
        Gathered::Annals => {
            // annalsHeldOf: a bit a page, the first 31 pages; unread, none is held
            let bits = wardrobe.and_then(|w| w.get("annals")).and_then(Value::as_i64).filter(|b| *b >= 0);
            use dfo_events::elite::run::{EG_ANNALS, EG_ANNALS_FOUND};
            EG_ANNALS
                .iter()
                .enumerate()
                .map(|(p, (title, text))| {
                    let found = bits.is_some_and(|b| p < 31 && b & (1 << p) != 0);
                    GatheredRow {
                        name: if found { (*title).into() } else { String::new() },
                        day: found.then_some(0),
                        text: if found { (*text).into() } else { String::new() },
                        lord: p >= EG_ANNALS_FOUND,
                        ..GatheredRow::default()
                    }
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_gathered_parts_read_the_save_and_the_wardrobe() {
        let save = json!({ "modData": { "gatheredLog": { "fish": { "9005": { "n": 3, "day": 20000 } },
            "trophies": { "99999": { "n": 1, "day": 1 } } } } });
        let fish = gathered(Gathered::Fish, &save, None);
        assert_eq!(fish.len(), 7);
        let m = fish.iter().find(|r| r.name == "Mackerel").expect("mackerel");
        assert_eq!((m.n, m.day), (3, Some(20000)));
        let tr = gathered(Gathered::Trophies, &save, None);
        assert!(tr.len() > 1 && tr.last().is_some_and(|r| r.day == Some(1)));
        let annals = gathered(Gathered::Annals, &save, Some(&json!({ "annals": 1 })));
        assert!(annals[0].day.is_some() && annals[1].day.is_none());
        assert!(!gathered(Gathered::Tunes, &save, None).is_empty());
    }
}
