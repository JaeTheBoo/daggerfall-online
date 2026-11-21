//! Port of src/scenes/naval/veilParty.js: a party crosses the Veil together. The crossing is the captain's; her party
//! aboard never holds it back (`kin`), a stranger still does. A member aboard her keeps her captain, their side of the
//! Veil and the pixel her deck last carried them in; when the captain's party pose stands across it within
//! VEIL_FOLLOW_MS of stepped time, a member still where she left them follows by the party's own journey, landing
//! beside the captain, no fare, the crossing's CROSS_DAYS. Nothing new rides the wire.

use dfo_society::party_rest_law::{member_present, Member, PartyPose};
use dfo_society::party_travel_law::beside_target_of;
use dfo_sysb::naval::ether_crossing::CROSS_DAYS;
use dfo_travel::route::in_ether;

/// How long after my last frame aboard her a crossing of her captain's is followed (ms of stepped frames).
pub const VEIL_FOLLOW_MS: f64 = 60_000.0;
/// How far from the pixel her deck last carried me I may be and still follow (map pixels).
pub const VEIL_STAY_PX: f64 = 1.0;

pub fn follow_text(name: &str) -> String {
    format!("{name} sails across the Veil. You cross with the ship.")
}
pub fn landed_text(name: &str) -> String {
    format!("You cross the Veil with {name}.")
}
pub fn missed_text(name: &str) -> String {
    format!("You could not cross the Veil with {name}.")
}

/// worldEthericSea.js `inEther` at a pixel (a pose with no pixel is on no side).
pub fn in_ether_at(x: f64, y: f64) -> bool {
    x.is_finite() && y.is_finite() && in_ether(x as i64, y as i64)
}

/// `veilJourney`: the journey that follows `name`'s crossing to pixel `to` (its `pick`, `opts` and `computed`).
#[derive(Clone, Debug, PartialEq)]
pub struct VeilJourney {
    pub to: (f64, f64),
    pub name: String,
    /// The captain's account: the far end lands beside their party row, read when it is built ([`beside_at`]).
    pub acct: String,
    pub beside_text: String,
    pub minutes: f64,
    pub total_cost: f64,
    pub speed_cautious: bool,
    pub travel_ship: bool,
    pub sleep_mode_inn: bool,
}

pub fn veil_journey(to: (f64, f64), name: &str, acct: &str) -> VeilJourney {
    VeilJourney {
        to,
        name: name.to_string(),
        acct: acct.to_string(),
        beside_text: landed_text(name),
        minutes: CROSS_DAYS * 1440.0,
        total_cost: 0.0,
        speed_cautious: false,
        travel_ship: true,
        sleep_mode_inn: false,
    }
}

/// The pick's `besideAt`: beside the captain's pose at the far end, while their seat is present.
pub fn beside_at(row: Option<&Member>, to: (f64, f64)) -> Option<[f64; 3]> {
    let r = row.filter(|r| member_present(Some(r)))?;
    beside_target_of(r.p.as_ref(), to.0, to.1)
}

/// The world host's doors (the JS `deps`).
pub trait VeilWorld {
    /// The social picture's other members (none without one).
    fn others(&self) -> Vec<Member>;
    fn account_of_peer(&self, peer: &str) -> Option<String>;
    fn is_party_peer(&self, peer: &str) -> bool;
    /// The owner peer of the ship I am aboard, or `None`.
    fn aboard_owner(&self) -> Option<String>;
    /// My travel pixel.
    fn here(&self) -> (f64, f64);
    /// Past the Veil.
    fn across(&self, x: f64, y: f64) -> bool {
        in_ether_at(x, y)
    }
    /// Outdoors, on my feet, nothing moving me.
    fn ready(&self) -> bool;
    /// The party's journey begun; it settles through [`VeilParty::settled`].
    fn travel(&mut self, j: VeilJourney);
    fn say(&mut self, text: String);
}

#[derive(Clone, Debug, PartialEq)]
struct Rode {
    acct: String,
    side: bool,
    x: f64,
    y: f64,
    off: f64,
    tried: Option<(f64, f64)>,
}

fn pose_xy(p: Option<&PartyPose>) -> (f64, f64) {
    p.map_or((f64::NAN, f64::NAN), |p| (p.px.unwrap_or(f64::NAN), p.py.unwrap_or(f64::NAN)))
}

/// `createVeilParty`'s answer.
#[derive(Default)]
pub struct VeilParty {
    rode: Option<Rode>,
    following: Option<(Rode, (f64, f64), String)>,
}

impl VeilParty {
    pub fn new() -> VeilParty {
        VeilParty::default()
    }

    fn row_of(w: &dyn VeilWorld, acct: &str) -> Option<Member> {
        w.others().into_iter().find(|m| m.acct == acct)
    }

    /// A rider aboard my ship is my party's: never holds the crossing back.
    pub fn kin(w: &dyn VeilWorld, id: &str) -> bool {
        w.is_party_peer(id)
    }

    pub fn following(&self) -> bool {
        self.following.is_some()
    }

    /// One frame the world steps (`dt` seconds): aboard her, the place and the window start again; off her, the
    /// window runs and I am held to where she left me.
    pub fn step(&mut self, w: &mut dyn VeilWorld, dt: f64) {
        if self.following.is_some() {
            return;
        }
        let here = w.here();
        let owner = w.aboard_owner();
        let acct = owner.as_deref().and_then(|o| w.account_of_peer(o));
        if let Some(acct) = acct.filter(|a| Self::row_of(w, a).is_some()) {
            let side = w.across(here.0, here.1);
            self.rode = Some(Rode { acct, side, x: here.0, y: here.1, off: 0.0, tried: None });
        } else if let Some(r) = self.rode.as_mut() {
            r.off += if dt.is_nan() { 0.0 } else { dt.max(0.0) } * 1000.0;
            let moved = (here.0 - r.x).abs().max((here.1 - r.y).abs()) > VEIL_STAY_PX;
            if owner.is_some() || moved || r.off > VEIL_FOLLOW_MS || w.across(here.0, here.1) != r.side {
                self.rode = None;
            }
        }
        let Some(rode) = self.rode.clone() else { return };
        let Some(row) = Self::row_of(w, &rode.acct) else { return };
        let (px, py) = pose_xy(row.p.as_ref());
        if !member_present(Some(&row)) || w.across(px, py) == rode.side || !w.ready() {
            return;
        }
        if rode.tried == Some((px, py)) {
            return; // the landing that failed, not asked again
        }
        let name = row.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| "your captain".to_string());
        let to = (px, py);
        self.rode = None;
        w.say(follow_text(&name));
        self.following = Some((rode.clone(), to, name.clone()));
        w.travel(veil_journey(to, &name, &rode.acct));
    }

    /// The journey settled: on a miss I am sent back where she left me, and her next crossing from that pixel is
    /// followed in the window.
    pub fn settled(&mut self, w: &mut dyn VeilWorld, went: bool) {
        let Some((left, to, name)) = self.following.take() else { return };
        if went {
            return;
        }
        w.say(missed_text(&name));
        self.rode = Some(Rode { tried: Some(to), ..left });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    struct W {
        here: (f64, f64),
        owner: Option<String>,
        captain: Member,
        said: Vec<String>,
        travels: Vec<VeilJourney>,
    }

    impl VeilWorld for W {
        fn others(&self) -> Vec<Member> {
            vec![self.captain.clone()]
        }
        fn account_of_peer(&self, peer: &str) -> Option<String> {
            (peer == "peerA").then(|| "acctA".to_string())
        }
        fn is_party_peer(&self, peer: &str) -> bool {
            peer == "peerA"
        }
        fn aboard_owner(&self) -> Option<String> {
            self.owner.clone()
        }
        fn here(&self) -> (f64, f64) {
            self.here
        }
        fn across(&self, x: f64, _y: f64) -> bool {
            x >= 1000.0
        }
        fn ready(&self) -> bool {
            true
        }
        fn travel(&mut self, j: VeilJourney) {
            self.travels.push(j);
        }
        fn say(&mut self, text: String) {
            self.said.push(text);
        }
    }

    fn at(px: f64) -> Option<PartyPose> {
        Some(PartyPose { px: Some(px), py: Some(100.0), inside: Some(0.0), ..PartyPose::default() })
    }

    /// Numbers as f64, so the JS's integers and Rust's floats of one value compare equal.
    fn nums(v: Value) -> Value {
        match v {
            Value::Number(n) => serde_json::json!(n.as_f64()),
            Value::Array(a) => Value::Array(a.into_iter().map(nums).collect()),
            Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, nums(v))).collect()),
            v => v,
        }
    }

    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-hosts/veilparty.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: Value = serde_json::from_str(&text).unwrap();
        let captain = Member { acct: "acctA".into(), name: Some("Mira".into()), online: Some(true), p: at(900.0) };
        let mut w = W { here: (900.0, 100.0), owner: Some("peerA".into()), captain, said: vec![], travels: vec![] };
        let mut v = VeilParty::new();
        let mut frames = Vec::new();
        let mut fr = |v: &mut VeilParty, w: &mut W, dt| {
            v.step(w, dt);
            frames.push(json!([v.following(), w.said, w.travels.len()]));
        };
        fr(&mut v, &mut w, 0.016);
        w.owner = None;
        fr(&mut v, &mut w, 0.5);
        w.captain.p = at(1005.0);
        fr(&mut v, &mut w, 0.5);
        v.settled(&mut w, false);
        fr(&mut v, &mut w, 0.5);
        w.captain.p = at(1006.0);
        fr(&mut v, &mut w, 0.5);
        v.settled(&mut w, true);
        fr(&mut v, &mut w, 0.5);
        assert_eq!(nums(json!(frames)), nums(fx["frames"].clone()));
        for (j, t) in w.travels.iter().zip(fx["travels"].as_array().unwrap()) {
            assert_eq!(nums(json!({ "x": j.to.0, "y": j.to.1 })), nums(t[0].clone()));
            assert_eq!((json!(j.name), json!(j.beside_text)), (t[1].clone(), t[2].clone()));
            assert_eq!(nums(json!(j.minutes)), nums(t[4]["minutes"].clone()));
        }
        assert_eq!(json!([VeilParty::kin(&w, "peerA"), VeilParty::kin(&w, "peerB")]), fx["kin"]);
    }
}
