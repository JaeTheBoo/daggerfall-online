//! The spawned dungeons' hosts (src/scenes/spawnStandHost.js, src/scenes/spawnGroundHost.js): which place a map pixel
//! builds (an isle's past the Veil; past the Bay a province's Hollow, the open zone's hall, a capital, an Arena place,
//! the land's, a lair, then a spawned dungeon; in the Bay the index's place, then a spawned dungeon). Spawned
//! dungeons stand online only. Whether a pixel spawns, its template and its ledger's expiry are the world's: the host
//! keeps the order the JS asks in and the pixel's key.

pub const UNPORTED: &[(&str, &str)] = &[];

/// Where a pixel's place comes from, in the order the build asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    EtherIsle,
    Hollow,
    ZoneHall,
    Capital,
    Arena,
    Country,
    Lair,
    Indexed,
    Spawned,
}

#[derive(Default)]
pub struct SpawnHosts;

impl SpawnHosts {
    /// `_locationToBuild`'s order at a pixel: past the Veil, past the Bay (with the land's places), or the Bay's.
    pub fn build_order(in_ether: bool, past_bay: bool, online: bool) -> Vec<Source> {
        use Source::*;
        let mut out = if in_ether {
            return vec![EtherIsle];
        } else if past_bay {
            let mut v = vec![Hollow];
            if online {
                v.push(ZoneHall);
            }
            v.extend([Capital, Arena, Country, Lair]);
            v
        } else {
            vec![Indexed]
        };
        if online {
            out.push(Spawned);
        }
        out
    }

    // pkg-winrows-drive
    /// src/scenes/spawnGroundHost.js `_spawnCloneAt`: the clone a pixel's spawn is, the template its hash picks
    /// (dfo-worldrules pickTemplate over spawnTemplates) dressed where it stands (`place`: regionIndex, regionName,
    /// politic, climate) by dfo-rulesi's synthesizeDungeonLocation, elite by the same hash on every client.
    pub fn clone_at(
        locations: &[serde_json::Value],
        is_main: &dyn Fn(&serde_json::Value) -> bool,
        salt: f64,
        px: f64,
        py: f64,
        place: &serde_json::Value,
    ) -> Option<serde_json::Value> {
        use dfo_worldrules::spawned as sp;
        let templates = sp::spawn_templates(locations, is_main);
        let template = &locations[templates[sp::pick_template(templates.len(), salt, px, py)?]];
        let elite = sp::is_elite_spawn(salt, px, py, sp::SPAWN_CHANCE, sp::ELITE_CHANCE);
        dfo_rulesi::spawned_location::synthesize_dungeon_location(template, salt, px, py, place, elite, None)
    }

    // pkg-winrows-smallports
    /// src/world/spawnedDungeons.js:spawnsDungeon (dfo-worldrules): whether the salted roll stands a spawn (either kind)
    /// on the pixel.
    pub fn spawns(salt: f64, px: i32, py: i32) -> bool {
        dfo_worldrules::spawned::spawns_dungeon(
            salt,
            f64::from(px),
            f64::from(py),
            dfo_worldrules::spawned::ANY_SPAWN_CHANCE,
        )
    }

    // pkg-winrows-smallports
    /// src/world/spawnGroundPlace.js:createSpawnGroundPlace `spawnAt` / `groundLocationAt` (dfo-rulesl) over the
    /// world's reads.
    pub fn spawn_at(w: &dyn dfo_rulesl::ground_place::SpawnWorld, px: i32, py: i32, clocks: bool) -> bool {
        dfo_rulesl::ground_place::spawn_at(w, px, py, clocks)
    }
    pub fn ground_place(
        w: &dyn dfo_rulesl::ground_place::SpawnWorld,
        online: bool,
        px: i32,
        py: i32,
        stood: bool,
    ) -> dfo_rulesl::ground_place::GroundPlace {
        dfo_rulesl::ground_place::ground_location_at(w, online, px, py, stood)
    }

    // pkg-winrows-smallports
    /// src/scenes/spawnStandHost.js:spawnPastBayAt (dfo-rulesj) with the ledger: on Drop the key leaves the index
    /// (the caller's) and, roaded, its ledger row is forgotten here.
    pub fn past_bay(
        ledger: &mut dfo_worldrules::spawned::SpawnLedger,
        key: &str,
        now: f64,
        spawned: bool,
        wild_hall: bool,
        inside: bool,
        roaded: impl FnOnce() -> bool,
    ) -> dfo_rulesj::spawn_stand::SpawnPastBay {
        use dfo_rulesj::spawn_stand::{spawn_past_bay, SpawnPastBay};
        let v = spawn_past_bay(spawned, wild_hall, inside, roaded, || ledger.expired(key, now));
        if v == (SpawnPastBay::Drop { forget: true }) {
            ledger.forget(key);
        }
        v
    }

    /// The location index's key of a pixel.
    pub fn key(px: i32, py: i32) -> String {
        format!("{px},{py}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_template_no_clone() {
        let none = SpawnHosts::clone_at(&[], &|_| false, 1.0, 3.0, 4.0, &serde_json::json!({}));
        assert!(none.is_none());
    }

    #[test]
    fn spawns_stand_online_and_never_past_the_veil() {
        assert_eq!(SpawnHosts::build_order(true, true, true), vec![Source::EtherIsle]);
        assert_eq!(SpawnHosts::build_order(false, false, false), vec![Source::Indexed]);
        assert_eq!(SpawnHosts::build_order(false, false, true), vec![Source::Indexed, Source::Spawned]);
        let past = SpawnHosts::build_order(false, true, true);
        assert_eq!((past[1], *past.last().unwrap()), (Source::ZoneHall, Source::Spawned));
        assert_eq!(SpawnHosts::key(-2, 7), "-2,7");
    }

    // pkg-winrows-smallports
    #[test]
    fn the_roll_and_the_past_bay_verdict_match_the_js() {
        // node: spawnsDungeon(WORLD_SALT, x, 200) for x in 100..130
        let js = "100000000001110000000100000000";
        let rs: String = (100..130)
            .map(|x| if SpawnHosts::spawns(dfo_worldrules::spawned::WORLD_SALT, x, 200) { '1' } else { '0' })
            .collect();
        assert_eq!(rs, js);
        use dfo_rulesj::spawn_stand::SpawnPastBay as V;
        let mut l = dfo_worldrules::spawned::SpawnLedger::new();
        assert_eq!(SpawnHosts::past_bay(&mut l, "1,2", 0.0, false, false, false, || true), V::Roll);
        assert_eq!(SpawnHosts::past_bay(&mut l, "1,2", 0.0, true, false, true, || true), V::Keep);
        assert_eq!(SpawnHosts::past_bay(&mut l, "1,2", 0.0, true, false, false, || false), V::Keep);
        l.note("1,2", 0.0);
        assert_eq!(SpawnHosts::past_bay(&mut l, "1,2", 0.0, true, false, false, || true), V::Drop { forget: true });
        assert_eq!(l.size(), 0);
    }
}
