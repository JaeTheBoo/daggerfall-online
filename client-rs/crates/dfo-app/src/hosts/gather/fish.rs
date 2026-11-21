//! Fishing's kind in the gathering host (src/scenes/fishHost.js `fishKind`): the net's cast just ahead of the look,
//! what E does there (dfo-seats `fish::fish_plan`) and the net's act (dfo-seats `fish::FishAct`: wind, fly, wait, tug,
//! haul). Where the cast stands, which school it lands in and the haul's count are the world's and the service's.

use dfo_audio::made::Mulberry32;
use dfo_seats::fish::{fish_plan, FishAct, FishActOpts, FISH_KEY, NET_TIRED_WORDS};
use dfo_trades::professions::law::act_band;
use dfo_travel::forage_loot::ft;
use dfo_travel::foraging::attribute_average;
use serde_json::json;

use super::feed::{GatherRows, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;

pub const UNPORTED: &[(&str, &str)] = &[
    ("fish", "src/scenes/fishHost.js:looseNodesOf (the cast over water ahead of the look: the world's water)"),
    ("fish", "src/scenes/fishHost.js:schoolAt (which school a throw lands in: the stood schools are the stream's)"),
    ("fish", "src/systems/hunt/gatheredLog.js:noteGathered (the Collections page's fish: the character's log)"),
    ("fish", "src/scenes/fishHost.js:fishKind answered (a trophy fish into the pack: the pack's)"),
    ("fish", "src/systems/firmamentLive.js:firmActMult (the Firmament's patient line: the act takes 1)"),
];

/// `NET_WHERE_WORDS`: where the ground refuses the cast.
const NET_WHERE_WORDS: [(&str, &str); 2] = [("inside", "not in here"), ("town", "not in a settlement")];

/// `plan`: what E does at the cast.
pub fn plan(n: &Node, rows: &dyn GatherRows) -> Plan {
    let tired = rows.tired_in_water().then(|| NET_TIRED_WORDS.to_string());
    let place = rows.checks_refusal(&NET_WHERE_WORDS).or(tired);
    let f = fish_plan(
        rows.taken(&n.key, "fish"),
        rows.counting(&n.key, "fish"),
        rows.rank("fishing"),
        rows.stores_full(FISH_KEY),
        place.as_deref(),
        &rows.school_words(),
        &rows.full_words(),
        &label(FISH_KEY, 2.0, rows.cc_on()),
    );
    Plan {
        id: "fish",
        harvest: f.harvest,
        verb: f.verb.into(),
        rest: f.rest,
        ready: f.ready,
        needs_rank: None,
        profession: "fishing",
    }
}

/// `start`: the net's act on its own ground; `seed` the act's dice.
pub fn start(n: &Node, p: &Plan, rows: &dyn GatherRows, seed: f64) -> Result<Started, String> {
    if let Some(r) = rows.act_refusal(ft::FISHING_NET, &[]) {
        return Err(r);
    }
    if n.climate.is_none() {
        return Err("There is no water here to fish.".into());
    }
    let mut dice = Mulberry32::new(seed as u32);
    let act = FishAct::new(
        FishActOpts {
            rank: rows.rank("fishing"),
            band: act_band(attribute_average(rows.stat("intelligence"), rows.stat("agility"))),
            angler: rows.spec("fishing", 50).as_deref() == Some("angler"),
            hour: rows.hour(),
            storm: rows.storm(),
            gentle: rows.gentle(),
            firm: 1.0,
        },
        Box::new(move || dice.next_f64()),
        None,
    );
    Ok(Started {
        act: Act::Fish(act),
        harvest: p.harvest,
        profession: "fishing",
        label: rows.key_label("Interact"),
        held_by_use: false,
        material: Some(FISH_KEY.into()),
        ask: json!({ "climate": n.climate, "region": n.region }),
    })
}

#[cfg(test)]
mod tests {
    use super::super::herb::tests::{patch, Rows};
    use super::*;

    #[test]
    fn the_cast_needs_its_water() {
        let mut n = patch(1.0);
        n.kind = super::super::feed::Kind::Haul;
        let r = Rows { rank: 12.0, tools: vec![], taken: vec![] };
        let pl = plan(&n, &r);
        assert_eq!((pl.verb.as_str(), pl.rest.as_str(), pl.ready), ("Cast the net", "Fishing 12", true));
        assert_eq!(start(&n, &pl, &r, 1.0).err().as_deref(), Some("There is no water here to fish."));
        n.climate = Some(231.0);
        let s = start(&n, &pl, &r, 1.0).ok().unwrap();
        assert_eq!((s.act.word(), s.ask["climate"].as_f64()), ("fish", Some(231.0)));
    }
}
