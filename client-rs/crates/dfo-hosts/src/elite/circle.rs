//! An Elite Breach's circle on this screen (`src/scenes/eliteGates/egCircleHost.js`): which band dress records are up
//! this breach, the Ramparts' portcullises stood or sunk as their halls' doors stand, the circle's lamps, and the
//! names the activation ray shows for the way home and the spoils. The meshes, collider buckets and uploads the JS
//! makes are the app's (see the report's dfo-app wiring); this holds what decides what is drawn.

use std::collections::{BTreeMap, BTreeSet};

/// src/world/eliteGates/egBandArt.js EG_DRESS_RECORDS then src/world/eliteGates/egKit.js EG_KIT_RECORDS: every record a band's dress puts up.
pub const EG_BAND_RECORDS: [u32; 21] = [0, 1, 2, 4, 31, 32, 33, 56, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 81];
/// src/world/eliteGates/egBandArt.js EG_CUTOUT_RECORDS: the banner and the fixture's pictures have holes.
pub const EG_CUTOUT_RECORDS: [u32; 2] = [64, 67];
/// The bucket every hall of a circle stands as on the collider.
pub const EG_BUCKET: &str = "eg:hall";

/// src/net/eliteGates/egLaw.js EG_TEXT.wayHome.
pub const EG_WAY_HOME: &str = "The way home";

/// A Rampart's portcullis: its hall, its moving bucket's offset and whether its draw is hidden.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub h: i64,
    pub t: [f64; 3],
    pub hidden: bool,
}

/// The circle's dress and portcullises, as the host keeps them.
#[derive(Clone, Debug, Default)]
pub struct CircleHost {
    /// The band dress records up this breach, by band.
    band_recs: BTreeMap<i64, BTreeSet<u32>>,
    /// The circle stood (its build key), if any.
    pub key: Option<String>,
    pub gates: Vec<Gate>,
}

impl CircleHost {
    /// egBandWhole: is band `band`'s dress up whole this breach?
    pub fn band_whole(&self, band: i64) -> bool {
        self.band_recs.get(&band).map_or(0, BTreeSet::len) >= EG_BAND_RECORDS.len()
    }

    /// egBandRec: one record of `band`'s dress put up; answers whether it was new (the caller uploads it then, a cutout
    /// asking for its holes).
    pub fn band_rec(&mut self, band: i64, rec: u32) -> bool {
        self.band_recs.entry(band).or_default().insert(rec)
    }

    /// egBandsDown: every band's dress this breach put up, as `(band, record)` to free - refused (empty) while a circle
    /// stands.
    pub fn bands_down(&mut self, in_circle: bool) -> Vec<(i64, u32)> {
        if in_circle {
            return Vec::new();
        }
        let out = self.band_recs.keys().flat_map(|&b| EG_BAND_RECORDS.iter().map(move |&r| (b, r))).collect();
        self.band_recs.clear();
        out
    }

    /// A circle stood under `key`: answers whether it is a new one (its mesh, look and lamps built again).
    pub fn stand(&mut self, key: &str) -> bool {
        let new = self.key.as_deref() != Some(key);
        self.key = Some(key.to_string());
        self.gates.clear();
        new
    }

    /// egGateStand: a Rampart's portcullis stood.
    pub fn gate_stand(&mut self, h: i64) {
        self.gates.push(Gate { h, t: [0.0; 3], hidden: false });
    }

    /// egGatesFrame: each portcullis stood or sunk as its hall's door stands (`open(h)`, the outer host's word).
    pub fn gates_frame(&mut self, open: impl Fn(i64) -> bool) {
        for g in &mut self.gates {
            let o = open(g.h);
            g.t[1] = if o { -400.0 } else { 0.0 };
            g.hidden = o;
        }
    }

    /// egCircleDown: the circle let go.
    pub fn down(&mut self) {
        self.key = None;
        self.gates.clear();
    }
}

/// The activation namer the circle adds: the Redoubt's way home for an `exit:` key; a `spoil` key is the host's to name.
pub fn eg_circle_name(key: &str) -> Option<&'static str> {
    key.starts_with("exit:").then_some(EG_WAY_HOME)
}
