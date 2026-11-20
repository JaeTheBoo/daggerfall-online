//! A room's own pieces as decorating sees them (`src/scenes/decor/decorBase.js`): every prop model and flat the
//! room's layout stood, by its base key, each in or taken out of the room. A piece taken out is not drawn, not solid,
//! gives no light and is no aim target; one that holds furniture contents is never taken out. The room's taken-out
//! list is the account service's (src/net/decorLaw.js decides which names are lawful); this keeps what is shown in step with
//! it. dfo-render reads [`BaseRoom::is_hidden`] for each piece's draw, batch and light.

use dfo_tail::decor::law::{decor_base_key_ok, decor_hidden_of, decor_is_door_key, DECOR_HIDDEN_CAP};
use serde_json::Value;

/// `baseBucketOf`: the collider bucket a piece stands in.
pub fn base_bucket_of(key: &str) -> String {
    format!("base:{key}")
}
/// `INTERIOR_SHELL_BUCKET`: the bucket the room's own shell stands in.
pub const INTERIOR_SHELL_BUCKET: &str = "interior";
/// src/player/activate.js RAY_DISTANCE and DEFAULT_ACTIVATION_DISTANCE (Daggerfall units at GLOBAL_SCALE).
pub const RAY_DISTANCE: f64 = 3072.0 * 0.025;
pub const DEFAULT_ACTIVATION_DISTANCE: f64 = 128.0 * 0.025;

/// One piece: a model (`model`) or a flat (`flat`, archive and record), where it stands, its box if measured.
#[derive(Clone, Debug, PartialEq)]
pub struct BasePiece {
    pub key: String,
    pub model: Option<f64>,
    pub flat: Option<[f64; 2]>,
    pub at: Option<[f64; 3]>,
    pub bounds: Option<([f64; 3], [f64; 3])>,
    pub hidden: bool,
    /// The cupboard, shelf or bed it is holds something: never taken out.
    pub holds: bool,
    pub furnished: bool,
}

/// An aim target while decorating (src/scenes/decor/decorBase.js aimTargets' shape).
#[derive(Clone, Debug, PartialEq)]
pub struct AimTarget {
    pub key: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub distance: f64,
    pub reach: f64,
    pub mesh_collider: bool,
    pub no_surface: bool,
}

/// `createBaseRoom`'s pieces, in the layout's order, and the names it was told to keep out that it does not have.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BaseRoom {
    pieces: Vec<BasePiece>,
    stray: Vec<String>,
}

impl BaseRoom {
    fn find(&self, key: &str) -> Option<usize> {
        self.pieces.iter().position(|p| p.key == key)
    }
    fn set(&mut self, p: BasePiece) {
        match self.find(&p.key) {
            Some(i) => self.pieces[i] = p,
            None => self.pieces.push(p),
        }
    }
    /// `addModel`: a prop model as the build stood it.
    pub fn add_model(&mut self, key: &str, model: f64, at: Option<[f64; 3]>, aabb: Option<([f64; 3], [f64; 3])>) {
        let p = BasePiece {
            key: key.into(),
            model: Some(model),
            flat: None,
            at,
            bounds: aabb,
            hidden: false,
            holds: false,
            furnished: false,
        };
        self.set(p);
    }
    /// `addFlat`: a flat as the build stood it.
    pub fn add_flat(&mut self, key: &str, flat: [f64; 2], at: Option<[f64; 3]>) {
        let p = BasePiece {
            key: key.into(),
            model: None,
            flat: Some(flat),
            at,
            bounds: None,
            hidden: false,
            holds: false,
            furnished: false,
        };
        self.set(p);
    }
    /// `keep`: a piece the room keeps, never offered (only while it is in the room).
    pub fn keep(&mut self, key: &str) {
        if let Some(i) = self.find(key).filter(|&i| !self.pieces[i].hidden) {
            self.pieces.remove(i);
        }
    }
    /// `furnish`: the piece is a cupboard, shelf or bed; `holds` whether it holds anything now.
    pub fn furnish(&mut self, key: &str, holds: bool) {
        if let Some(i) = self.find(key) {
            self.pieces[i].furnished = true;
            self.pieces[i].holds = holds;
        }
    }
    /// `hide`: take a piece out (not one that holds something). Answers whether it changed.
    pub fn hide(&mut self, key: &str) -> bool {
        match self.find(key) {
            Some(i) if !self.pieces[i].hidden && !self.pieces[i].holds => {
                self.pieces[i].hidden = true;
                true
            }
            _ => false,
        }
    }
    /// `show`: put a piece back. Answers whether it changed.
    pub fn show(&mut self, key: &str) -> bool {
        match self.find(key) {
            Some(i) if self.pieces[i].hidden => {
                self.pieces[i].hidden = false;
                true
            }
            _ => false,
        }
    }
    /// Whether a piece is out of the room (an unknown key is not).
    pub fn is_hidden(&self, key: &str) -> bool {
        self.find(key).is_some_and(|i| self.pieces[i].hidden)
    }
    /// `row`: a piece the crosshair can name, or None once it is out of the room.
    pub fn row(&self, key: &str) -> Option<&BasePiece> {
        self.find(key).map(|i| &self.pieces[i]).filter(|p| !p.hidden)
    }
    /// `list`: every piece, in the layout's order.
    pub fn list(&self) -> &[BasePiece] {
        &self.pieces
    }
    /// `aimTargets`: each piece still in the room, under its own bucket (a piece with no box: a 0.8 m cube at its spot).
    pub fn aim_targets(&self) -> Vec<AimTarget> {
        self.pieces
            .iter()
            .filter(|p| !p.hidden)
            .filter_map(|p| {
                let (min, max) = p.bounds.or_else(|| p.at.map(|a| (a.map(|v| v - 0.4), a.map(|v| v + 0.4))))?;
                Some(AimTarget {
                    key: base_bucket_of(&p.key),
                    min,
                    max,
                    distance: RAY_DISTANCE,
                    reach: DEFAULT_ACTIVATION_DISTANCE,
                    mesh_collider: p.model.is_some(),
                    no_surface: p.model.is_none(),
                })
            })
            .collect()
    }
    /// `hidden`: the list the room keeps out: every piece out and the stray names, sorted.
    pub fn hidden(&self) -> Vec<String> {
        let mut out: Vec<String> = self.stray.clone();
        for p in self.pieces.iter().filter(|p| p.hidden) {
            if !out.contains(&p.key) {
                out.push(p.key.clone());
            }
        }
        out.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        out
    }
    /// `setHidden`: the room as the service keeps it: every named piece out, every other back. A name the law does
    /// not take is no name, a door's name is the doors' list's, no more than the cap is kept; a list the law refuses
    /// whole takes everything back. Anything but a list changes nothing (answers false).
    pub fn set_hidden(&mut self, keys: &Value) -> bool {
        let Some(a) = keys.as_array() else { return false };
        let mut named: Vec<Value> = Vec::new();
        for k in a {
            let Some(s) = k.as_str() else { continue };
            if decor_base_key_ok(s) && !decor_is_door_key(Some(k)) && !named.contains(k) {
                named.push(k.clone());
            }
        }
        named.truncate(DECOR_HIDDEN_CAP);
        let want = decor_hidden_of(Some(&Value::Array(named))).unwrap_or_default();
        self.stray = want.iter().filter(|k| self.find(k).is_none()).cloned().collect();
        let keys: Vec<String> = self.pieces.iter().map(|p| p.key.clone()).collect();
        for k in keys {
            if want.contains(&k) {
                self.hide(&k);
            } else {
                self.show(&k);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn set_hidden_takes_out_the_lawful_names() {
        let mut r = BaseRoom::default();
        r.add_model("m1:74237", 74237.0, Some([0.0; 3]), None);
        r.add_flat("f2:210.1", [210.0, 1.0], Some([1.0, 0.0, 1.0]));
        r.add_model("m3:60512", 60512.0, None, None);
        r.furnish("m3:60512", true);
        assert!(r.set_hidden(&json!(["f2:210.1", "m3:60512", "bad", "m9:1", "intdoor:3"])));
        assert!(r.is_hidden("f2:210.1"));
        assert!(!r.is_hidden("m3:60512"), "a piece that holds something stays");
        assert_eq!(r.hidden(), ["f2:210.1", "m9:1"]);
        assert_eq!(r.aim_targets().len(), 1);
        assert!(!r.set_hidden(&json!("nope")));
    }
}
