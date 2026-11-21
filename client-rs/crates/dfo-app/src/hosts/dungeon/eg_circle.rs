//! An Elite Breach's circle on this screen (src/scenes/eliteGates/egCircleHost.js `createEgCircleHost`): the circle
//! the relay rows stood once per build key (`standEgHall`), its Ramparts' portcullises raised or set as their halls'
//! doors stand (`egGatesFrame`), its lamps, and the names the activation ray shows (the way home, a spoil). What the
//! circle keeps is dfo-hosts' `CircleHost`; the circle's own mesh and lamps are the world frame's (world::frame
//! EliteCircle).

use dfo_hosts::elite::circle::{eg_circle_name, CircleHost, Gate};

use crate::world::frame::EliteCircle;

/// The circle host.
#[derive(Default)]
pub struct EgCircle {
    pub host: CircleHost,
}

/// The circle's build key (egCircleHost.js standEgHall's `${seed}:${c}:${geo}`).
pub fn circle_key(c: &EliteCircle) -> String {
    format!("{}:{}:{}", c.seed, c.c, c.geo)
}

impl EgCircle {
    /// One frame: the circle shown (None: no breach here), each portcullis raised where `open(h)` says its hall's door
    /// stands open. Answers whether a new circle was stood this frame.
    pub fn frame(&mut self, circle: Option<&EliteCircle>, open: impl Fn(i64) -> bool) -> bool {
        let Some(c) = circle else {
            if self.host.key.is_some() {
                self.host.down();
            }
            return false;
        };
        let key = circle_key(c);
        let new = self.host.key.as_deref() != Some(key.as_str());
        if new {
            self.host.stand(&key);
            // egGateParts: a hall whose spec carries a gate stands its portcullis
            for s in c.specs.iter().filter(|s| s.get("gate").is_some_and(|g| !g.is_null())) {
                if let Some(h) = s.get("h").and_then(serde_json::Value::as_i64) {
                    self.host.gate_stand(h);
                }
            }
        }
        self.host.gates_frame(open);
        new
    }

    // shortcut: the portcullis meshes (egHall.js egGateParts) are not built in dfo-app; drop the allow when they are.
    #[allow(dead_code)]
    /// The portcullises as they stand (each hall's, its offset and whether its draw is hidden).
    pub fn gates(&self) -> &[Gate] {
        &self.host.gates
    }

    // shortcut: no activation plaque stands in dfo-app; drop the allow when it asks the hosts for names.
    #[allow(dead_code)]
    /// The activation ray's name for `key`: the way home on the Redoubt's exit (a spoil's is the breach host's).
    pub fn name(&self, key: &str) -> Option<&'static str> {
        self.host.key.as_ref().and_then(|_| eg_circle_name(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn circle(c: f64) -> EliteCircle {
        let specs = vec![json!({ "h": 1, "gate": { "halfW": 2, "z": 5 } }), json!({ "h": 2 })];
        EliteCircle { seed: 7, c, geo: 0, specs, lamps: Vec::new() }
    }

    #[test]
    fn a_circle_stands_once_its_gates_follow_their_doors() {
        let mut e = EgCircle::default();
        assert!(e.frame(Some(&circle(1.0)), |_| false));
        assert!(!e.frame(Some(&circle(1.0)), |h| h == 1), "the same key is not stood again");
        assert_eq!(e.gates().len(), 1, "only a hall with a gate stands one");
        assert!(e.gates()[0].hidden && e.gates()[0].t[1] == -400.0, "an open door's portcullis sinks");
        assert_eq!(e.name("exit:0"), Some("The way home"));
        assert!(e.frame(Some(&circle(2.0)), |_| false), "a new circle");
        e.frame(None, |_| false);
        assert!(e.gates().is_empty() && e.name("exit:0").is_none());
    }
}
