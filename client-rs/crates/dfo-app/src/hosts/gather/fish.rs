//! Fishing's kind in the gathering host (src/scenes/fishHost.js `fishKind`): the net's cast just ahead of the look,
//! what E does there (dfo-seats `fish::fish_plan`) and the net's act (dfo-seats `fish::FishAct`: wind, fly, wait, tug,
//! haul). Where the cast stands, which school it lands in and the haul's count are the world's and the service's.

use dfo_audio::made::Mulberry32;
use dfo_seats::fish::{
    cast_at, fish_plan, haul_id, haul_key, FishAct, FishActOpts, CAST_REACH_M, FISH_KEY, NET_TIRED_WORDS,
};
use dfo_trades::professions::law::act_band;
use dfo_travel::forage_loot::ft;
use dfo_travel::foraging::attribute_average;
use serde_json::json;

use super::feed::{GatherRows, Kind, Node};
use super::gather::{Act, Plan, Started};
use super::haul::label;

pub const UNPORTED: &[(&str, &str)] = &[
    ("fish", "src/scenes/fishHost.js:looseNodesOf waterAt / waterY / busy (the cast's own water, the helm's hands)"),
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

/// Where the angler stands for the cast (`host.pixel()`, `host.ground()`, `inWater`, the look).
pub struct Angler {
    pub pixel: (i32, i32),
    pub climate: f64,
    pub region: Option<f64>,
    /// The player swims (the net's `water` check).
    pub in_water: bool,
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
}

/// The cast's key now (`castNow`): minted anew at a new pixel, a new day, or once its haul is asked.
#[derive(Default)]
pub struct Casts(Option<(String, (i32, i32), f64)>);

impl Casts {
    /// `looseNodesOf`: the cast just ahead of the look, while the pack holds a net and the player stands in the net's
    /// water; `gone` the book's taken-or-counted word on a key; `id` the haul id's dice.
    // shortcut: SHORE-CAST, HIGH-CAST and HELM-NET (the cast over dry ground, from a cliff, at the helm) are not
    // checked: the swimming body stands for the net's water. Check them once the hosts read the ground's water.
    pub fn node(
        &mut self,
        a: &Angler,
        pack: &[i64],
        now_ms: f64,
        gone: impl Fn(&str) -> bool,
        id: impl FnMut() -> f64,
    ) -> Option<Node> {
        if !a.in_water || !pack.contains(&ft::FISHING_NET) {
            return None;
        }
        let day = dfo_rulesg::node_law::utc_day_of_ms(now_ms);
        let stale = self.0.as_ref().is_none_or(|(k, px, d)| *px != a.pixel || *d != day || gone(k));
        if stale {
            let key = haul_key(a.pixel.0 as f64, a.pixel.1 as f64, day, &haul_id(id));
            self.0 = Some((key, a.pixel, day));
        }
        let key = self.0.as_ref()?.0.clone();
        Some(Node {
            key,
            kind: Kind::Haul,
            what: None,
            tier: 0.0,
            material: None,
            herb: None,
            foe: None,
            at: cast_at(a.eye, a.fwd),
            lift: 0.0,
            mark_h: 0.0,
            reach: Some(CAST_REACH_M),
            loose: true,
            yields: true,
            region: a.region,
            climate: Some(a.climate),
            closes_at_s: None,
            watch: None,
        })
    }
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

    #[test]
    fn the_cast_stands_ahead_in_the_nets_water_and_is_minted_anew_once_taken() {
        // TAMRIEL-WIDE: a pixel past the Bay's east edge
        let mut a = Angler {
            pixel: (1200, 300),
            climate: 231.0,
            region: Some(5.0),
            in_water: true,
            eye: [0.0, 1.0, 0.0],
            fwd: [0.0, 0.0, 1.0],
        };
        let (net, day_ms) = ([ft::FISHING_NET], 20_000.0 * 86_400_000.0);
        let mut c = Casts::default();
        assert!(c.node(&a, &[], day_ms, |_| false, || 0.5).is_none(), "no net, no cast");
        let n = c.node(&a, &net, day_ms, |_| false, || 0.5).unwrap();
        assert_eq!((n.key.as_str(), n.at, n.yields), ("haul:1200:300:20000:888888888888", [0.0, 1.0, 3.0], true));
        assert_eq!(c.node(&a, &net, day_ms, |_| false, || 0.1).unwrap().key, n.key, "the same cast");
        assert_ne!(c.node(&a, &net, day_ms, |_| true, || 0.1).unwrap().key, n.key, "taken: a new one");
        a.in_water = false;
        assert!(c.node(&a, &net, day_ms, |_| false, || 0.5).is_none(), "on dry ground");
    }
}
