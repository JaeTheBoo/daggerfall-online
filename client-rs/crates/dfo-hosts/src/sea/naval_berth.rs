//! Port of src/scenes/naval/navalBerth.js: a bought boat keeps her berth on a voyage. Each sites step, the boat at my
//! helm lying in a port's waters is said to the captain's office as berthed there (still, under BERTH_STILL of her
//! own way); a helm let go in a port's waters, no hostile near, berths the boat it held.

/// Her own way (m/s) under which she lies still at a berth.
pub const BERTH_STILL: f64 = 0.5;

/// The captain's `berth` event (harbourOffice.js `event`).
#[derive(Clone, Debug, PartialEq)]
pub struct BerthEvent {
    pub port: String,
    pub boat: Option<String>,
    pub still: bool,
}

/// The boat at my helm as the watch reads her: her uid, whether she lies in the port's waters (the naval host's
/// `yardHere`) and her own way through the water (m/s).
#[derive(Clone, Debug, PartialEq)]
pub struct HelmBoat {
    pub uid: Option<String>,
    pub lies: bool,
    pub own_way: f64,
}

/// `createBerthWatch(deps)`: the boat at my helm at the last step.
#[derive(Default)]
pub struct BerthWatch {
    helm: Option<HelmBoat>,
}

impl BerthWatch {
    /// `step(boat, port)`: `boat` the boat at my helm (none), `port` the board port whose waters I stand in, `clear`
    /// no hostile ship near me. Answers the event to hand the captain's office, if any.
    pub fn step(&mut self, boat: Option<HelmBoat>, port: Option<&str>, clear: bool) -> Option<BerthEvent> {
        let ev = match (&boat, &self.helm, port) {
            (Some(b), _, Some(p)) if b.lies => {
                Some(BerthEvent { port: p.into(), boat: b.uid.clone(), still: b.own_way <= BERTH_STILL })
            }
            (None, Some(h), Some(p)) if clear => Some(BerthEvent { port: p.into(), boat: h.uid.clone(), still: true }),
            _ => None,
        };
        self.helm = boat;
        ev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helm_let_go_in_port_berths_her() {
        let mut w = BerthWatch::default();
        let b = HelmBoat { uid: Some("u1".into()), lies: true, own_way: 2.0 };
        assert!(!w.step(Some(b.clone()), Some("port:3"), true).unwrap().still);
        assert_eq!(w.step(None, Some("port:3"), false), None);
        assert_eq!(w.step(Some(b), Some("port:3"), true).map(|e| e.port), Some("port:3".into()));
        let ev = w.step(None, Some("port:3"), true).unwrap();
        assert!(ev.still && ev.boat.as_deref() == Some("u1"));
        assert_eq!(w.step(None, Some("port:3"), true), None);
    }
}
