//! A Hollow in every theatre on this screen (src/scenes/superDungeon/sdLanes.js createSdLanes): the hub's records
//! routed to their own lane's host - the Bay's `ev`, a province lane's `ln` - each lane's owed lines said, and the
//! focus every one-Hollow reader shows (dfo-hosts `sd_focus`).
//!
//! shortcut: no world scan stands the lanes' Hollows here (sdHost.js hollowOf, the theatres' scans), so no lane has a
//! site and the focus is the lane I stand in, else the Bay's; feed the sites when the world host stands the scans.

use std::collections::BTreeMap;

use dfo_assets::maps::PROVINCE_REGION_NAMES;
use dfo_events::super_dungeon::law::{sd_lane_of, sd_lane_open};
use dfo_hosts::sd::lanes::sd_focus;
use serde_json::{json, Value};

use super::host::HubHost;

/// Every lane's host there is: the Bay's (lane 0) always, a province's from its first record.
pub struct Lanes {
    lanes: BTreeMap<u32, HubHost>,
}

impl Default for Lanes {
    fn default() -> Self {
        Lanes { lanes: BTreeMap::from([(0, HubHost::default())]) }
    }
}

impl Lanes {
    /// A record the hub said at `now` (ms), to its own lane's host; one with no whole slot, or an unkept lane, is none.
    pub fn heard(&mut self, w: &Value, now: f64) {
        let Some(s) = w.get("s").and_then(Value::as_f64).filter(|s| s.fract() == 0.0 && s.abs() < 9.0e15) else {
            return;
        };
        let lane = sd_lane_of(s);
        if sd_lane_open(lane) {
            self.lanes.entry(lane as u32).or_default().heard(w, now);
        }
    }

    /// One frame of every lane's host: the lines owed and due at `t`, the Bay's first.
    pub fn frame(&mut self, t: f64) -> Vec<String> {
        let province = |lane: u32| lane.checked_sub(1).and_then(|i| PROVINCE_REGION_NAMES.get(i as usize)).copied();
        self.lanes.iter_mut().flat_map(|(&lane, h)| h.frame(t, province(lane).unwrap_or(""))).collect()
    }

    /// The hub's last record of `lane`'s Hollow (the Bay's is lane 0), read-only: the notice board's Super dungeon
    /// card.
    // shortcut: read by the panels' notice card once it shows the Hollow (the pkg-panels track).
    #[allow(dead_code)]
    pub fn record(&self, lane: u32) -> Option<&Value> {
        self.lanes.get(&lane)?.record()
    }

    /// The event board's Super dungeon row (sdLanes.js `timers`): the Bay's Hollow (`rec`, `name`, `site`) and each
    /// province lane's beside it (`lane`, `province`, `mine` when `here` is the theatre I stand in).
    // shortcut: `name` and `site` are null, as no world scan stands the Hollows here (hollowOf); the board's row then
    // reads the record alone. Feed them with the scans.
    // shortcut: read by the event board's source once its window feeds it (the winrows track).
    #[allow(dead_code)]
    pub fn timers(&self, here: Option<u32>) -> Value {
        let one = |h: &HubHost| json!({ "rec": h.record(), "name": null, "site": null });
        let mut v = self.lanes.get(&0).map_or_else(|| one(&HubHost::default()), one);
        let lanes: Vec<Value> = (self.lanes.iter().filter(|(l, _)| **l != 0))
            .map(|(&lane, h)| {
                let mut o = one(h);
                o["lane"] = json!(lane);
                o["province"] =
                    json!(lane.checked_sub(1).and_then(|i| PROVINCE_REGION_NAMES.get(i as usize)).unwrap_or(&""));
                o["mine"] = json!(here == Some(lane));
                o
            })
            .collect();
        v["lanes"] = Value::Array(lanes);
        v
    }

    /// The lane in focus: the one I stand in (`standing` my slot), else the Bay's.
    // shortcut: read by the one-Hollow readers (omen, banner, compass, Rift) once they stand in this client.
    #[allow(dead_code)]
    pub fn focus(&self, standing: Option<f64>) -> u32 {
        let hollows: Vec<(u32, Option<[f64; 2]>)> = self.lanes.keys().map(|&l| (l, None)).collect();
        sd_focus(standing.map(|s| sd_lane_of(s) as u32), None, &hollows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::law::SD_LANE_SPAN;
    use dfo_scenerules::scenes::super_dungeon::sd_host::SD_LINE_WAIT_MS;
    use serde_json::json;

    #[test]
    fn each_lane_hears_its_own_record_and_the_focus_is_mine() {
        let mut l = Lanes::default();
        let p = 3.0 * SD_LANE_SPAN + 1.0;
        l.heard(&json!({ "s": p, "ph": "dormant" }), 0.0);
        l.heard(&json!({ "s": p, "ph": "found", "fb": "Someone" }), 10.0);
        l.heard(&json!({ "s": 99.0 * SD_LANE_SPAN + 1.0, "ph": "found" }), 10.0);
        l.heard(&json!({ "s": 1.5, "ph": "found" }), 10.0);
        assert_eq!(
            l.lanes.keys().copied().collect::<Vec<_>>(),
            vec![0, 3],
            "an unkept lane and a broken slot are none"
        );
        assert!(!l.frame(10.0 + SD_LINE_WAIT_MS).is_empty(), "the province's lines said");
        assert_eq!(l.focus(Some(p)), 3);
        assert_eq!(l.focus(Some(5.0 * SD_LANE_SPAN + 1.0)), 0, "a lane with no host falls back to the Bay's");
        assert_eq!(l.focus(None), 0);
        assert_eq!(l.record(3).map(|r| &r["ph"]), Some(&json!("found")));
        assert!(l.record(0).is_none());
        let t = l.timers(Some(3));
        assert!(t["rec"].is_null(), "the Bay's Hollow unheard");
        assert_eq!(t["lanes"][0]["rec"]["ph"], "found");
        assert_eq!((t["lanes"][0]["lane"].as_u64(), t["lanes"][0]["mine"].as_bool()), (Some(3), Some(true)));
        assert_eq!(t["lanes"][0]["province"], PROVINCE_REGION_NAMES[2]);
    }
}
