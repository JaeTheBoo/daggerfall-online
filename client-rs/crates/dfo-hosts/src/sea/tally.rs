//! The last volley's tally as the HUD shows it (src/scenes/naval/navalTally.js): how many balls of my broadside hit,
//! holed her, struck her rigging and took men, once every ball of it has ended. The counts come from the shots' own
//! events; nothing here decides a hit.

use std::collections::HashMap;

/// A volley's count.
#[derive(Debug, Clone, PartialEq)]
pub struct Tally {
    pub balls: u32,
    pub ended: u32,
    pub hits: u32,
    pub holed: u32,
    pub rig: u32,
    pub men: f64,
    pub at: f64,
    pub volley: String,
}

/// A shot's event the tally counts: a hit (its target on the sea or a serpent's segment, its zone), a splash, a
/// landing or a ball gone.
#[derive(Debug, Clone, PartialEq)]
pub enum ShotEvent<'a> {
    Hit { target: &'a str, on_sea: bool, zone: &'a str },
    Splash,
    Land,
    Gone,
}

/// The shown tally: balls, hits, holed, rig, men (rounded once as it is shown).
pub type Shown = (u32, u32, u32, u32, f64);

#[derive(Debug, Default)]
pub struct VolleyTally {
    open: HashMap<String, Tally>,
    last: Option<Tally>,
}

fn serpent_segment(target: &str) -> bool {
    target.starts_with("serpent:")
}

impl VolleyTally {
    /// A volley of `balls` fired.
    pub fn fired(&mut self, id: &str, balls: u32) {
        let t = Tally { balls, ended: 0, hits: 0, holed: 0, rig: 0, men: 0.0, at: 0.0, volley: id.to_string() };
        self.open.insert(id.to_string(), t);
    }

    /// One of its balls' events at `clock`.
    pub fn count(&mut self, volley: Option<&str>, e: &ShotEvent, clock: f64) {
        let Some(id) = volley else { return };
        let Some(t) = self.open.get_mut(id) else { return };
        match *e {
            ShotEvent::Hit { target, on_sea, zone } => {
                if serpent_segment(target) {
                    t.hits += 1;
                    t.ended += 1;
                } else if !on_sea {
                    if zone != "rig" {
                        t.ended += 1;
                    }
                } else if zone == "rig" {
                    t.rig += 1;
                } else {
                    t.hits += 1;
                    if zone == "holed" {
                        t.holed += 1;
                    }
                    t.ended += 1;
                }
            }
            ShotEvent::Splash | ShotEvent::Land | ShotEvent::Gone => t.ended += 1,
        }
        if t.ended >= t.balls {
            let mut done = self.open.remove(id).expect("open");
            done.at = clock;
            self.last = Some(done);
        }
    }

    /// Men a ball of `volley` took (a share).
    pub fn men(&mut self, volley: Option<&str>, n: f64) {
        let Some(id) = volley.filter(|_| n > 0.0) else { return };
        if let Some(t) = self.open.get_mut(id) {
            t.men += n;
        } else if let Some(t) = self.last.as_mut().filter(|t| t.volley == id) {
            t.men += n;
        }
    }

    /// The last volley's tally while it is shown (`span` after it ended).
    pub fn shown(&self, now: f64, span: f64) -> Option<Shown> {
        let l = self.last.as_ref().filter(|l| now - l.at <= span)?;
        // Math.round of a share that is never negative
        Some((l.balls, l.hits, l.holed, l.rig, (l.men + 0.5).floor()))
    }
}
