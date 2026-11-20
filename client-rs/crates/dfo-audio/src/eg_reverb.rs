//! Each hall of the Spire heard in its own space, ported from `src/systems/eliteGates/egReverb.js`: the hall's plan
//! (its open base and each fragment's zone), which zone a point stands in (with a mouth's hysteresis), and the seam
//! that holds [`crate::reverb::ReverbBus`]'s zone and crossfades it.

use crate::reverb::ReverbBus;

pub const EG_REVERB_OPEN: &str = "Quarry";
pub const EG_REVERB_FADE_S: f64 = 0.4;
pub const EG_REVERB_HYST_M: f64 = 1.0;
pub const EG_REVERB_OWNER: &str = "eg:spire";

/// A fragment's law name as the engine's preset.
pub fn eg_reverb_preset(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "cave" => Some("Cave"),
        "stoneroom" => Some("Stoneroom"),
        "quarry" => Some("Quarry"),
        _ => None,
    }
}

/// A hall fragment as the hall spec carries it.
pub struct Frag {
    pub cls: String,
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    pub reverb: Option<String>,
    pub hero: bool,
}
pub struct Cave {
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    pub half_w: f64,
}
/// A hero piece: its fragment's index and its box (x0, y0, z0, x1, y1, z1).
pub struct Hero {
    pub f: usize,
    pub bx: [f64; 6],
}
#[derive(Default)]
pub struct HallSpec {
    pub frags: Vec<Frag>,
    pub caves: Vec<Cave>,
    pub heroes: Vec<Hero>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub x: f64,
    pub half: f64,
    pub z0: f64,
    pub z1: f64,
    pub preset: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HallPlan {
    pub base: &'static str,
    pub zones: Vec<Zone>,
    pub second: Option<&'static str>,
}

/// egHallReverb.
pub fn eg_hall_reverb(spec: &HallSpec) -> HallPlan {
    let mut zones = vec![];
    for (fi, f) in spec.frags.iter().enumerate() {
        let Some(preset) = f.reverb.as_deref().and_then(eg_reverb_preset) else { continue };
        let cave = if f.cls == "passage" {
            spec.caves.iter().find(|q| (q.x - f.x).abs() < 0.5 && q.z0 <= f.z0 + 0.5 && q.z1 >= f.z1 - 0.5)
        } else {
            None
        };
        let hero = if f.hero { spec.heroes.iter().find(|q| q.f == fi) } else { None };
        let half = if let Some(h) = hero {
            (f.x - h.bx[0]).max(h.bx[3] - f.x)
        } else if let Some(c) = cave {
            c.half_w
        } else if f.cls == "chamber" {
            (f.z1 - f.z0) / 2.0
        } else {
            6.0
        };
        zones.push(Zone { x: f.x, half, z0: f.z0, z1: f.z1, preset });
    }
    let second = zones.iter().find(|q| q.preset != EG_REVERB_OPEN).map(|q| q.preset);
    HallPlan { base: EG_REVERB_OPEN, zones, second }
}

/// egReverbZoneAt: the zone a hall-frame point stands in (None the hall's own), `cur` kept within `hyst` of its edge.
pub fn eg_reverb_zone_at(zones: &[Zone], x: f64, z: f64, cur: Option<usize>, hyst: f64) -> Option<usize> {
    let inside = |q: &Zone, pad: f64| z >= q.z0 - pad && z <= q.z1 + pad && (x - q.x).abs() <= q.half + pad;
    if let Some(c) = cur {
        if zones.get(c).is_some_and(|q| inside(q, hyst)) {
            return Some(c);
        }
    }
    zones.iter().position(|q| inside(q, 0.0))
}

/// createEgReverb over the bus.
#[derive(Default)]
pub struct EgReverb {
    held: bool,
    key: String,
    plan: Option<HallPlan>,
    cur: Option<usize>,
    pub fades: u32,
    pub builds: u32,
}

impl EgReverb {
    pub fn hold(&mut self, bus: &mut ReverbBus) -> bool {
        if !self.held {
            self.held = bus.hold(EG_REVERB_OWNER);
        }
        self.held
    }
    /// A new hall: its two convolvers made. False with no zone made (asked again next frame).
    pub fn hall(&mut self, bus: &mut ReverbBus, key: &str, spec: &HallSpec) -> bool {
        if !self.held || key == self.key {
            return false;
        }
        self.key = key.to_string();
        let plan = eg_hall_reverb(spec);
        self.cur = None;
        self.builds += 1;
        let made = bus.zone(Some(plan.base), plan.second);
        self.plan = Some(plan);
        if !made {
            self.key.clear();
        }
        made
    }
    /// The zone turned at a mouth.
    pub fn at(&mut self, bus: &mut ReverbBus, x: f64, z: f64, now: f64) -> bool {
        let Some(plan) = self.plan.as_ref().filter(|_| self.held && x.is_finite() && z.is_finite()) else {
            return false;
        };
        let i = eg_reverb_zone_at(&plan.zones, x, z, self.cur, EG_REVERB_HYST_M);
        if i == self.cur {
            return false;
        }
        self.cur = i;
        self.fades += 1;
        bus.fade(i.map_or(plan.base, |i| plan.zones[i].preset), EG_REVERB_FADE_S, now);
        true
    }
    pub fn release(&mut self, bus: &mut ReverbBus) -> bool {
        let was = self.held;
        if self.held {
            bus.release(EG_REVERB_OWNER);
        }
        self.held = false;
        self.key.clear();
        self.plan = None;
        self.cur = None;
        was
    }
    /// The preset heard now, if a hall is planned.
    pub fn preset(&self) -> Option<&'static str> {
        self.plan.as_ref().map(|p| self.cur.map_or(p.base, |i| p.zones[i].preset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mouth_keeps_its_zone_within_the_hysteresis() {
        let zones = vec![Zone { x: 0.0, half: 3.0, z0: 10.0, z1: 20.0, preset: "Cave" }];
        assert_eq!(eg_reverb_zone_at(&zones, 0.0, 9.5, None, 1.0), None);
        assert_eq!(eg_reverb_zone_at(&zones, 0.0, 10.5, None, 1.0), Some(0));
        assert_eq!(eg_reverb_zone_at(&zones, 0.0, 9.5, Some(0), 1.0), Some(0));
        assert_eq!(eg_reverb_zone_at(&zones, 0.0, 8.5, Some(0), 1.0), None);
    }
}
