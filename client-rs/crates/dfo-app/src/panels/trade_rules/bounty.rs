//! The bounty board online (pkg-panels-trade): src/scenes/bountyHost.js `boardRows`/`heldRows` over the town the
//! player stands at, through dfo-trades `bounty::host::BountyHost::board_rows` (the JS ported there), with the
//! world's clock, the player's level and the town from what the client already has.

use dfo_trades::bounty::board::{Posting as LawPosting, MINUTES_PER_DAY};
use dfo_trades::bounty::host::{BountyDeps, BountyHost, Pixel, Social, StandOrder, Stood};
use dfo_ui_systems::bounty::{BountyState, Held, ItemRule, NoticeRow, NoticeState, Posting};

/// What the board is read with online.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardAt {
    /// Classic minutes, the world's clock (bountyHost.js deps.now).
    pub now: f64,
    pub level: f64,
    pub px: i64,
    pub py: i64,
    pub town: String,
}

struct NetDeps<'a>(&'a BoardAt, &'a Option<Social>, Vec<String>);

impl BountyDeps for NetDeps<'_> {
    fn now(&self) -> f64 {
        self.0.now
    }
    fn level(&self) -> f64 {
        self.0.level
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        if (px, py) == (self.0.px, self.0.py) {
            self.0.town.clone()
        } else {
            String::new()
        }
    }
    fn site_ok(&self, x: i64, y: i64) -> bool {
        use dfo_trades::bounty::board::world_pixel_ok;
        world_pixel_ok(x) && world_pixel_ok(y) && site_ok(x, y)
    }
    fn player_pixel(&self) -> Option<Pixel> {
        Some(Pixel { x: self.0.px, y: self.0.py })
    }
    fn can_stand(&self) -> bool {
        false
    }
    fn stand_pack(&mut self, _o: &StandOrder) -> Option<Stood> {
        None
    }
    fn say(&mut self, line: &str) {
        self.2.push(line.to_string());
    }
    fn social(&self) -> Option<Social> {
        self.1.clone()
    }
    fn show_notice(&mut self, _n: &dfo_trades::bounty::host::Notice) -> bool {
        false
    }
}

fn posting_of(p: &LawPosting) -> Posting {
    Posting {
        id: p.id.clone(),
        slot_key: p.slot_key.clone(),
        title: p.title.clone(),
        tier: p.tier as u32,
        tier_label: p.tier_label.clone(),
        count: p.count.max(0) as u32,
        foes: p.foes.clone(),
        graveyard: p.graveyard,
        dungeon: p.kind == "dungeon",
        far: format!("{} {}", p.far, p.dir),
        gold: p.gold.max(0.0) as u32,
        story: p.story.clone(),
        poster: p.poster.into(),
        map_line: p.map_line.clone(),
        item: ItemRule { condition: p.item.condition, magic: p.item.magic_chance > 0.0 },
        town: p.town.name.clone(),
    }
}

fn state_of(s: &str) -> NoticeState {
    match s {
        "held" => NoticeState::Held,
        "paid" => NoticeState::Paid,
        "full" => NoticeState::Full,
        _ => NoticeState::Open,
    }
}

/// The board's feed: bountyHost.js `openBoard`'s window deps, read as the window draws, over the ledger kept on
/// NetWorld (`trade.bounty_save`) and the hub party's mates (`{ acct, name, p, online }`, their poses' `bq`).
pub struct LiveBounty {
    pub at: BoardAt,
    pub social: Option<Social>,
    pub host: std::cell::RefCell<BountyHost>,
}

impl LiveBounty {
    pub fn with(at: BoardAt, save: Option<&serde_json::Value>, social: Option<Social>) -> Self {
        let mut host = BountyHost::new();
        if let Some(rec) = save {
            host.reset(rec);
        }
        LiveBounty { at, social, host: std::cell::RefCell::new(host) }
    }

    /// bountyHost.js take/drop/share for each press (verb, id), in order: the ledger's new save record and the lines
    /// said (the refusals' words among them).
    pub fn apply(&self, presses: &[(String, String)]) -> (serde_json::Value, Vec<String>) {
        let mut d = NetDeps(&self.at, &self.social, Vec::new());
        let mut h = self.host.borrow_mut();
        for (verb, id) in presses {
            match verb.as_str() {
                "Take" => {
                    if let Err(why) = h.take(&mut d, id) {
                        d.2.push(why.to_string());
                    }
                }
                "Drop" => {
                    h.drop_bounty(&mut d, id);
                }
                "Share" => {
                    h.share(&mut d, id);
                }
                _ => {}
            }
        }
        (h.save_data(), d.2)
    }
}

impl BountyState for LiveBounty {
    fn town(&self) -> String {
        self.at.town.clone()
    }
    /// bountyHost.js `boardRows(town)`.
    fn rows(&self) -> Vec<NoticeRow> {
        let d = NetDeps(&self.at, &self.social, Vec::new());
        let rows = self.host.borrow_mut().board_rows(&d, self.at.px, self.at.py, &self.at.town);
        rows.into_iter()
            .map(|r| {
                let posting = posting_of(&r.posting);
                NoticeRow {
                    held: r.held.map(|(killed, left, shared)| Held {
                        id: posting.id.clone(),
                        posting: posting.clone(),
                        killed: killed.max(0) as u32,
                        left,
                        from: None,
                        shared,
                    }),
                    state: state_of(r.state),
                    mates: r.mates,
                    posting,
                }
            })
            .collect()
    }
    /// bountyHost.js `heldRows()`.
    fn held(&self) -> Vec<Held> {
        let d = NetDeps(&self.at, &self.social, Vec::new());
        self.host
            .borrow_mut()
            .held_rows(&d)
            .into_iter()
            .map(|(id, p, killed, left, shared, from)| Held {
                id,
                posting: posting_of(&p),
                killed: killed.max(0) as u32,
                left,
                from,
                shared,
            })
            .collect()
    }
    /// bountyHost.js `nextDayIn`.
    fn next_day_in(&self) -> f64 {
        MINUTES_PER_DAY - self.at.now.rem_euclid(MINUTES_PER_DAY)
    }
    fn in_party(&self) -> bool {
        self.social.as_ref().is_some_and(|s| s.in_party)
    }
}

/// The map files world.js siteOk reads: the game's own location pixels, the climate and the height bytes (the Bay's
/// WOODS.WLD with the continent round it, groundWoods; the continent's climate past the Bay).
struct SiteWorld {
    locs: std::collections::HashSet<(i32, i32)>,
    maps: dfo_assets::maps::MapsFile<'static>,
    ground: Option<dfo_terrain::continent::GroundWoods<'static>>,
    woods: &'static dfo_assets::woods::WoodsFile<'static>,
}

fn site_world() -> Option<&'static SiteWorld> {
    static W: std::sync::OnceLock<Option<SiteWorld>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let keep = |v: Vec<u8>| -> &'static [u8] { Box::leak(v.into_boxed_slice()) };
        let read = |n: &str| super::super::arena2_read(n).map(keep);
        let maps =
            dfo_assets::maps::MapsFile::new(read("MAPS.BSA")?, read("CLIMATE.PAK")?, read("POLITIC.PAK")?).ok()?;
        let woods: &'static _ = Box::leak(Box::new(dfo_assets::woods::WoodsFile::new(read("WOODS.WLD")?).ok()?));
        let continent = dfo_terrain::continent::Continent::load_default().ok();
        let ground =
            continent.map(|c| dfo_terrain::continent::GroundWoods { bay: woods, continent: Box::leak(Box::new(c)) });
        let locs = dfo_scene::build::all_locations(&maps)
            .iter()
            .map(|l| {
                let t = &l.map_table_data;
                dfo_assets::maps::longitude_latitude_to_map_pixel(t.longitude as i32, t.latitude as i32)
            })
            .collect();
        Some(SiteWorld { locs, maps, ground, woods })
    })
    .as_ref()
}

/// tamrielPlacesHost.js placeOnPixel: a capital's slice, an Arena place or the countryside's place on a pixel past the
/// Bay (the places bake).
// shortcut: the lairs' roll (lairAt) is not baked, so a lair's own pixel passes; upgrade when the bake holds lairs.
fn place_on_pixel(x: i32, y: i32) -> bool {
    crate::places::places_bake()
        .is_some_and(|b| b.capital_on(x, y).is_some() || b.arena_on(x, y).is_some() || b.country.contains_key(&(x, y)))
}

/// world.js bountyHost `siteOk`: may a pack stand on map pixel (x, y). In the Bay: inside its edge, on no location of
/// the game's own, on no spawned dungeon; past it: on no place (provinceQuestPlaces.placeOnPixel), on no spawned
/// dungeon. Then never sea (gateSeaPixel) nor mountain, read off the ground (groundWoods, groundClimateIndex).
// shortcut: without the map files nothing is refused but the bound; without the continent bake past the Bay only the
// places and dungeons are refused.
pub fn site_ok(x: i64, y: i64) -> bool {
    use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};
    if !dfo_travel::world::world_pixel_ok(x as f64) || !dfo_travel::world::world_pixel_ok(y as f64) {
        return false;
    }
    if spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE) {
        return false;
    }
    let (xi, yi) = (x as i32, y as i32);
    let bay = dfo_terrain::in_bay(xi, yi);
    let Some(w) = site_world() else { return !bay || (x > 0 && y > 0 && x < 999 && y < 499) };
    if bay {
        if !(x > 0 && y > 0 && x < 999 && y < 499) || w.locs.contains(&(xi, yi)) {
            return false;
        }
    } else if place_on_pixel(xi, yi) {
        return false;
    }
    let (climate, height) = match &w.ground {
        Some(g) => (g.climate(&w.maps, xi, yi), g.height_map_value(xi, yi)),
        None if bay => (w.maps.climate_index(xi, yi), w.woods.height_map_value(xi, yi)),
        None => return true,
    };
    !dfo_events::gate::site::gate_sea_pixel(f64::from(climate), f64::from(height))
        && i64::from(climate) != dfo_travel::route::TV_MOUNTAIN_CLIMATE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_board_reads_its_days_notices() {
        let b = LiveBounty::with(
            BoardAt { now: 3000.0, level: 5.0, px: 200, py: 200, town: "Daggerfall".into() },
            None,
            None,
        );
        let rows = b.rows();
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|r| r.state == NoticeState::Open && r.posting.town == "Daggerfall"));
        assert_eq!(b.next_day_in(), 1440.0 - 120.0);
        // a Take holds it in the ledger's save, and the board read over that save shows it held
        let id = rows[0].posting.id.clone();
        let (save, said) = b.apply(&[("Take".into(), id.clone())]);
        assert!(!said.is_empty());
        let b2 = LiveBounty::with(b.at.clone(), Some(&save), None);
        assert!(b2.held().iter().any(|h| h.id == id));
        let (save, _) = b2.apply(&[("Drop".into(), id.clone())]);
        assert!(LiveBounty::with(b.at.clone(), Some(&save), None).held().is_empty());
    }

    #[test]
    fn past_the_bay_sea_and_mountain_are_refused() {
        let Some(g) = site_world().and_then(|w| w.ground.as_ref()) else {
            return eprintln!("skipped: no ARENA2 or no continent bake");
        };
        let w = site_world().unwrap();
        let (mut sea, mut mountain, mut land) = (None, None, None);
        // world pixels past the Bay's own map, east and west of it
        'scan: for y in (-600..1500).step_by(11) {
            for x in (-900..3000).step_by(13) {
                if dfo_terrain::in_bay(x, y) {
                    continue;
                }
                let (c, h) = (g.climate(&w.maps, x, y), g.height_map_value(x, y));
                if dfo_events::gate::site::gate_sea_pixel(f64::from(c), f64::from(h)) {
                    sea.get_or_insert((x, y));
                } else if i64::from(c) == dfo_travel::route::TV_MOUNTAIN_CLIMATE {
                    mountain.get_or_insert((x, y));
                } else if !place_on_pixel(x, y)
                    && !dfo_worldrules::spawned::spawns_dungeon(
                        dfo_worldrules::spawned::WORLD_SALT,
                        f64::from(x),
                        f64::from(y),
                        dfo_worldrules::spawned::ANY_SPAWN_CHANCE,
                    )
                {
                    land.get_or_insert((x, y));
                }
                if sea.is_some() && mountain.is_some() && land.is_some() {
                    break 'scan;
                }
            }
        }
        let (sea, land) = (sea.expect("a sea pixel past the Bay"), land.expect("a land pixel past the Bay"));
        assert!(!site_ok(i64::from(sea.0), i64::from(sea.1)), "sea past the Bay: {sea:?}");
        assert!(site_ok(i64::from(land.0), i64::from(land.1)), "open land past the Bay: {land:?}");
        if let Some(m) = mountain {
            assert!(!site_ok(i64::from(m.0), i64::from(m.1)), "a mountain past the Bay: {m:?}");
        }
        // a place past the Bay (an Arena town from the bake) is never a hunt's ground
        if let Some(p) = crate::places::places_bake().and_then(|b| b.arena.first()) {
            assert!(!site_ok(i64::from(p.bx), i64::from(p.by)), "a place past the Bay");
        }
        assert!(!site_ok(i64::from(i32::MAX), 0), "off the world");
    }
}
