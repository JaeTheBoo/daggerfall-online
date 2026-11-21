//! The Sigil Broker (src/scenes/sigilBrokerPool.js `createSigilBroker`): caged at the faithful's circle from the omen
//! until the Wrath's midnight, turned toward a player near her, freed once every one of the faithful fell, and her
//! window opened by a press on her once free. The pure law is dfo-tail `sigil::pool`; her hours and the circle's spots
//! are dfo-events `gate`.
//!
//! Drawn: her sprite (the Daedra Seducer's) through the mobiles' path, idle.
//! Not stood here: her cage's meshes and door, and her post's and cage's walls in the collider.

use dfo_events::gate::law::gate_spot_local;
use dfo_events::gate::rite::{cage_stands, rite_local_of, rite_window, RITE_GRACE_MS};
use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_tail::sigil::pool::{
    broker_facing, broker_place, cage_spot, press, text, turn_toward, BrokerPlace, CageDoor, CageSpot, Press,
    BROKER_BOX_H, BROKER_BOX_HX, BROKER_BOX_HZ, BROKER_MOBILE, BROKER_REACH, BROKER_TURN_RATE,
};

/// Her mobile id in the mobiles' path (none of the server's foes or the peers wears it).
pub const BROKER_MOBILE_ID: u64 = 1 << 62;

/// What her frame reads: the breach's site (`gateOmen.cageSite()`: day, pixel), the clock (relay ms), the gate pixel's
/// corner in the scene (`pixelTranslation`), the ground, my feet, and whether the faithful fell (`freed`, `freedAt`).
pub struct BrokerFrame<'a> {
    pub site: Option<(f64, f64, f64)>,
    pub now: f64,
    pub dt: f64,
    pub translation: Option<[f64; 3]>,
    pub height_at: &'a dyn Fn(f64, f64) -> Option<f64>,
    pub feet: Option<[f64; 3]>,
    pub freed: bool,
    pub freed_at: f64,
}

/// What a frame says: her words to the HUD, and whether midnight took her (her window is shut, if open).
#[derive(Debug, Default, PartialEq)]
pub struct BrokerSays {
    pub lines: Vec<&'static str>,
    pub gone: bool,
}

#[derive(Default)]
pub struct SigilBroker {
    at: Option<BrokerPlace>,
    spot: Option<(f64, CageSpot)>,
    door: CageDoor,
    yaw: Option<f64>,
}

impl SigilBroker {
    /// `frame(dt)`: where she stands, her cage's door, her turn.
    pub fn frame(&mut self, f: &BrokerFrame) -> BrokerSays {
        let mut says = BrokerSays::default();
        let was = self.at;
        let due = f.site.filter(|s| cage_stands(s.0, f.now));
        self.at = due.zip(f.translation).and_then(|(s, t)| {
            if self.spot.is_none_or(|(d, _)| d != s.0) {
                self.spot = Some((s.0, cage_spot(rite_local_of(s.0), gate_spot_local(s.0))));
            }
            let (_, spot) = self.spot?;
            broker_place(Some(s), true, spot, t, |x, z| (f.height_at)(x, z).unwrap_or(f64::NAN))
        });
        if let Some(at) = self.at {
            let near = f.feet.map(|p| (p[0] - at.feet[0]).hypot(p[2] - at.feet[2]));
            if self.door.tend(at.day, f.now, f.freed, f.freed_at, near) {
                says.lines.push(text::FREED);
            }
        }
        // midnight took her (or a page asleep across it woke on the next day's cage): her window is shut
        if let Some(w) = was {
            if due.is_none_or(|s| s.0 != w.day) {
                says.gone = true;
            }
        }
        match self.at {
            Some(at) => {
                let want = broker_facing(at.feet, at.rest, f.feet);
                self.yaw = Some(turn_toward(self.yaw.unwrap_or(at.rest), want, f.dt, BROKER_TURN_RATE));
            }
            None => self.yaw = None,
        }
        says
    }

    /// Her sprite as a mobile, idle, while she stands.
    // shortcut: the JS reads her idle frames off the boss court's act (gateBoss.js bossFrame at IDLE_ANIM_SPEED);
    // the mobiles' clock plays the Seducer's own idle here.
    pub fn mobile(&self) -> Option<Mobile> {
        let at = self.at?;
        Some(Mobile {
            id: BROKER_MOBILE_ID,
            kind: MobileKind::Monster { mobile_type: BROKER_MOBILE as u16, female: false },
            anim: MobileAnim::Idle,
            feet: at.feet.map(|v| v as f32),
            yaw: self.yaw.unwrap_or(at.rest) as f32,
        })
    }

    /// Whether she stands free now (`stands`).
    pub fn stands(&self) -> bool {
        self.at.is_some() && self.door.open
    }

    /// A press from `eye` along `dir` (`pickActivatableHit` on her box, `activate(key, mode)`): None when the look
    /// misses her or she is past reach; else what it does (`mode` "info", "steal" or anything else).
    // shortcut: her box is tested by its axis-aligned bounds, not its turned box, and a wall in front is not asked.
    pub fn press(&self, eye: [f64; 3], dir: [f64; 3], mode: &str, now: f64) -> Option<Press> {
        let at = self.at?;
        let (c, s) = (at.rest.cos().abs(), at.rest.sin().abs());
        let (hw, hd) = (BROKER_BOX_HX * c + BROKER_BOX_HZ * s, BROKER_BOX_HX * s + BROKER_BOX_HZ * c);
        let f = at.feet;
        let d = ray_box(eye, dir, [f[0] - hw, f[1], f[2] - hd], [f[0] + hw, f[1] + BROKER_BOX_H, f[2] + hd])?;
        if d > BROKER_REACH {
            return None;
        }
        Some(press(mode, self.door.open, now, rite_window(at.day).1 + RITE_GRACE_MS))
    }

    /// `hoverName`'s words: her name and what she deals in, or who holds her.
    pub fn hover(&self) -> Option<(&'static str, &'static str)> {
        self.at.map(|_| (text::NAME, self.door.hover_sub()))
    }
}

/// The distance along `dir` (unit) from `o` to the box, 0 inside; None for a miss or a box behind.
fn ray_box(o: [f64; 3], dir: [f64; 3], min: [f64; 3], max: [f64; 3]) -> Option<f64> {
    let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
    for k in 0..3 {
        if dir[k].abs() < 1e-12 {
            if o[k] < min[k] || o[k] > max[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[k] - o[k]) / dir[k], (max[k] - o[k]) / dir[k]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    (t0 <= t1).then_some(t0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::gate::law::gate_times;

    /// A gate day and a time inside its cage's hours.
    fn day_and_now() -> (f64, f64) {
        let day = (0..4000).map(f64::from).find(|&d| dfo_events::gate::law::is_gate_day(d)).expect("a gate day");
        (day, gate_times(day).omen_at + 1000.0)
    }

    fn frame<'a>(site: Option<(f64, f64, f64)>, now: f64, feet: Option<[f64; 3]>, freed: bool) -> BrokerFrame<'a> {
        BrokerFrame {
            site,
            now,
            dt: 0.1,
            translation: Some([0.0; 3]),
            height_at: &|_, _| Some(2.0),
            feet,
            freed,
            freed_at: f64::NAN,
        }
    }

    #[test]
    fn she_stands_caged_in_her_hours_and_a_press_says_what_frees_her() {
        let (day, now) = day_and_now();
        let mut b = SigilBroker::default();
        assert_eq!(b.frame(&frame(Some((day, 2000.0, 300.0)), now, None, false)), BrokerSays::default());
        let m = b.mobile().expect("she stands");
        assert_eq!((m.kind, m.feet[1]), (MobileKind::Monster { mobile_type: 29, female: false }, 2.0));
        assert!(!b.stands());
        let at = b.at.expect("placed").feet;
        let eye = [at[0], at[1] + 1.5, at[2] - 3.0];
        assert_eq!(b.press(eye, [0.0, 0.0, 1.0], "grab", now), Some(Press::Say(text::HELD)));
        assert_eq!(b.press(eye, [0.0, 0.0, -1.0], "grab", now), None, "looking away");
        assert_eq!(b.hover(), Some((text::NAME, text::CAGED)));
    }

    #[test]
    fn freed_her_window_opens_and_midnight_takes_her() {
        let (day, now) = day_and_now();
        let site = Some((day, 2000.0, 300.0));
        let mut b = SigilBroker::default();
        b.frame(&frame(site, now, None, false));
        let at = b.at.expect("placed").feet;
        let feet = Some([at[0], at[1], at[2] - 3.0]);
        let says = b.frame(&frame(site, now + 5000.0, feet, true));
        assert_eq!(says.lines, vec![text::FREED], "seen shut long enough, said near her");
        assert!(b.stands());
        let eye = [at[0], at[1] + 1.5, at[2] - 3.0];
        assert_eq!(b.press(eye, [0.0, 0.0, 1.0], "grab", now), Some(Press::Open));
        assert_eq!(b.press(eye, [0.0, 0.0, 1.0], "info", now), Some(Press::Say(text::INFO)));
        let gone = b.frame(&frame(None, now + 6000.0, feet, true));
        assert!(gone.gone && b.mobile().is_none());
    }

    #[test]
    fn no_ground_or_no_site_stands_nobody() {
        let (day, now) = day_and_now();
        let mut b = SigilBroker::default();
        let f = BrokerFrame { height_at: &|_, _| None, ..frame(Some((day, 1.0, 1.0)), now, None, false) };
        b.frame(&f);
        assert!(b.mobile().is_none());
        b.frame(&frame(None, now, None, false));
        assert!(b.mobile().is_none());
    }
}
