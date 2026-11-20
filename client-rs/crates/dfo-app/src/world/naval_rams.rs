//! The rams' host (navalHost.js's `createNavalRams` deps and its `strike`): the sea's ships as the rams read them, my
//! helm's ram laid first, then each captain's galley's, and for every blow the host's own part of the law: a victor
//! under fire casts off her prize (`unlashPrize`), the struck ship is provoked unless the striker is of her kind
//! (`kindred`), the navy that saw a player strike a lawful ship is provoked (the witnesses), and a change of state is
//! handed on (`stateChanged`). The splinters, sounds, shakes and words come back as [`RamEvent`]s for the frame.
//!
//! The law itself is dfo-rulesg `naval_rams` (navalRams.js over navalRam.js). Nothing here is the server's: the rams
//! are CLIENT-DECIDES in the JS too (see that module's docs).

use std::collections::HashMap;

use dfo_rulesc::systems::naval::naval_law::WITNESS_RANGE;
use dfo_rulesg::naval_rams::{peer_ram_floor, GalleyRam, MyBoat, NavalRams, RamShip, STRUCK_GRACE_S};
use dfo_rulesg::ship_damage::ShipState;
use serde_json::Value;

/// What the host keeps on a sea entry beside what the rams read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeaMore {
    /// `cls.faction`: `pirate`, `merchant`, `navy`.
    pub faction: String,
    /// The crown whose colours she flies, if any.
    pub flag: Option<String>,
    /// `calledName(e)`: how the words name her.
    pub called: String,
    /// Who provoked her and when (navalAI.js `provoke`).
    pub provoked: HashMap<String, f64>,
    /// The prize she is lashed to, and until when (`ship.lashed`).
    pub lashed: Option<(String, f64)>,
    /// The victor taking her as a prize (`takenBy`).
    pub taken_by: Option<String>,
    /// When my blow last landed on her (`myBlowAt`).
    pub my_blow_at: Option<f64>,
}

/// navalShips.js NAVAL_FACTIONS' `lawful`.
fn lawful(faction: &str) -> bool {
    matches!(faction, "merchant" | "navy")
}

/// `kindred(a, b)`: one trade, or two lawful ones.
fn kindred(a: &str, b: &str) -> bool {
    a == b || (lawful(a) && lawful(b))
}

fn dist2d(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// What a ram leaves for the frame to show or send.
#[derive(Clone, Debug, PartialEq)]
pub enum RamEvent {
    /// The splinters and the crash (`NAVAL_SFX.hit`) where the blow lands; `shake` on my deck (0: none).
    Landed { at: [f64; 3], dir: [f64; 3], shake: f64 },
    /// The mid-screen word and how long it stands.
    Mid { text: String, secs: f64 },
    /// My blow is an act of fire on her (`chargePlayer('fire', e)`).
    Charge { ship: String },
    /// A ship another player stands: the directed hit frame's body.
    SendHit(Value),
    /// Her state changed (`stateChanged(entry, before, change, by)`).
    StateChanged { ship: String, before: ShipState, change: ShipState, by: String },
}

/// This step's sea as the host stands it.
#[derive(Clone, Debug)]
pub struct RamClock<'a> {
    pub now: f64,
    pub my_id: &'a str,
    pub sea_y: f64,
    /// The Captain's Due's hull share.
    pub due: f64,
    /// The ship my boarding takes, if any.
    pub boarding: Option<&'a str>,
    /// The crown whose letter of marque I hold (`deps.captain.marque().crown`).
    pub marque: Option<&'a str>,
}

/// The sea's entries (`ships` and `more` side by side, one place each) and the rams' memory.
#[derive(Debug, Default)]
pub struct SeaRams {
    pub ships: Vec<RamShip>,
    pub more: Vec<SeaMore>,
    rams: NavalRams,
}

impl SeaRams {
    pub fn new() -> Self {
        Self::default()
    }

    /// A ship joins the sea.
    pub fn add(&mut self, ship: RamShip, more: SeaMore) {
        self.ships.push(ship);
        self.more.push(more);
    }

    /// A ship's entry dropped: her place, her prize's lashing, and her cooldowns go with her.
    pub fn drop_ship(&mut self, id: &str) {
        let Some(i) = self.ships.iter().position(|s| s.id == id) else { return };
        self.ships.remove(i);
        self.more.remove(i);
        self.rams.forget(id);
    }

    /// The sea cleared (a door, the arc off).
    pub fn clear(&mut self) {
        for s in std::mem::take(&mut self.ships) {
            self.rams.forget(&s.id);
        }
        self.more.clear();
        self.rams.clear();
    }

    fn place(&self, id: &str) -> Option<usize> {
        self.ships.iter().position(|s| s.id == id)
    }

    /// `unlashPrize(victor)`.
    fn unlash(&mut self, victor: usize) {
        let Some((pid, _)) = self.more[victor].lashed.take() else { return };
        let vid = self.ships[victor].id.clone();
        if let Some(p) = self.place(&pid) {
            if self.more[p].taken_by.as_deref() == Some(vid.as_str()) {
                self.more[p].taken_by = None;
            }
        }
    }

    /// `strike`'s law around a hurt already laid (`change` its state change): the prize cast off, the provoking, the
    /// witnesses for a player's blow, the struck record and the change handed on.
    fn struck(&mut self, i: usize, by: &str, change: Option<ShipState>, c: &RamClock, out: &mut Vec<RamEvent>) {
        let by_player = by == c.my_id;
        if self.more[i].lashed.is_some() {
            self.unlash(i);
        }
        let striker = self.place(by).map(|s| self.more[s].faction.clone());
        if striker.is_none_or(|f| !kindred(&f, &self.more[i].faction)) {
            self.more[i].provoked.insert(by.to_string(), c.now);
        }
        if by_player && self.more[i].faction != "pirate" {
            // under my letter, the ships of the crown that signed it look on at my blow on a rival's ship
            let signed = c.marque.filter(|h| self.more[i].flag.as_deref().is_some_and(|f| f != *h));
            let at = self.ships[i].pos;
            for w in 0..self.ships.len() {
                let m = &self.more[w];
                let theirs = signed.is_some() && m.flag.as_deref() == signed;
                if m.faction == "navy" && !theirs && dist2d(self.ships[w].pos, at) < WITNESS_RANGE {
                    self.more[w].provoked.insert(by.to_string(), c.now);
                }
            }
        }
        if let Some(change) = change {
            if change == ShipState::Struck {
                self.ships[i].struck = Some((by.to_string(), c.now));
            }
            // a ram lands on a fighting ship only: she was afloat before it
            let ship = self.ships[i].id.clone();
            out.push(RamEvent::StateChanged { ship, before: ShipState::Afloat, change, by: by.to_string() });
        }
    }

    /// My helm's ram on the hulls as this frame poses them, laid before anything else reads the ships (and before
    /// [`SeaRams::galleys`]). `boats` my boats; `helm` the one at my helm.
    pub fn helm(
        &mut self,
        boats: &mut [MyBoat],
        helm: Option<usize>,
        c: &RamClock,
        random: &mut dyn FnMut() -> f64,
    ) -> Vec<RamEvent> {
        let mut out = Vec::new();
        let boat = helm.and_then(|h| boats.get(h));
        let Some(r) = self.rams.helm(boat, &self.ships, c.boarding, c.now, c.due, random) else { return out };
        out.push(RamEvent::Landed { at: r.stem, dir: r.fwd, shake: 3.0 });
        let text = if r.galley { "Your ram smashes into the hull!" } else { "You ram the ship!" };
        out.push(RamEvent::Mid { text: text.into(), secs: 2.0 });
        let id = self.ships[r.ship].id.clone();
        out.push(RamEvent::Charge { ship: id });
        self.more[r.ship].my_blow_at = Some(c.now);
        if let Some(h) = r.strike {
            let grace = match &self.ships[r.ship].struck {
                Some((by, at)) if by == c.my_id && c.now - at <= STRUCK_GRACE_S => 1.0,
                _ => 0.0,
            };
            let change = self.ships[r.ship].damage.apply(h.hull, h.crew, h.floor.max(grace));
            self.struck(r.ship, c.my_id, change, c, &mut out);
        }
        if let Some(hit) = r.hit {
            out.push(RamEvent::SendHit(hit));
        }
        if let Some(b) = helm.and_then(|h| boats.get_mut(h)) {
            b.damage.apply(r.recoil, 0.0, 0.0);
        }
        out
    }

    /// Each captain's galley that rams the ship she fights, this step of the sea's clock.
    pub fn galleys(&mut self, boats: &mut [MyBoat], c: &RamClock, random: &mut dyn FnMut() -> f64) -> Vec<RamEvent> {
        let mut out = Vec::new();
        let rams = self.rams.galleys(&mut self.ships, boats, c.boarding, c.now, c.my_id, c.sea_y, c.due, random);
        for r in rams {
            match r {
                GalleyRam::Mine { galley, bow, fwd, .. } => {
                    out.push(RamEvent::Landed { at: bow, dir: fwd, shake: 3.5 });
                    let text = format!("{} rams you!", self.more[galley].called);
                    out.push(RamEvent::Mid { text, secs: 2.0 });
                }
                GalleyRam::Ship { galley, ship, change, bow, fwd, .. } => {
                    out.push(RamEvent::Landed { at: bow, dir: fwd, shake: 0.0 });
                    let by = self.ships[galley].id.clone();
                    self.struck(ship, &by, change, c, &mut out);
                }
            }
        }
        out
    }

    /// Another player's ram on a ship I stand: the floor it lands with, or None where it lands not.
    pub fn peer(&self, id: &str, boarding: Option<&str>) -> Option<f64> {
        peer_ram_floor(&self.ships[self.place(id)?], boarding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_rulesg::ship_damage::ShipDamage;
    use dfo_sea::helm::forward_of_yaw;
    use dfo_sysb::naval::naval_ram::RamBox;

    fn dmg(hull: f64, player: bool) -> ShipDamage {
        ShipDamage { state: ShipState::Afloat, hull, max_hull: hull, crew: 40.0, max_crew: 40.0, player }
    }

    /// A ship whose hull box's near face stands at `face` across the way `f` comes.
    fn ship(id: &str, hull: i64, pos: [f64; 3], face: [f64; 3], f: [f64; 3]) -> RamShip {
        let h = [3.0, 3.0, 10.0];
        let c = [face[0] + f[0] * h[2], face[1], face[2] + f[2] * h[2]];
        RamShip {
            id: id.into(),
            owner: None,
            n: 0.0,
            boat_box: Some(RamBox { c, ax: [f[2], 0.0, -f[0]], az: f, h }),
            hull,
            damage: dmg(400.0, false),
            boarded: false,
            speed: 0.0,
            yaw: 0.0,
            pos,
            mode: "sail".into(),
            target: String::new(),
            fair: true,
            struck: None,
        }
    }

    fn more(faction: &str) -> SeaMore {
        SeaMore { faction: faction.into(), called: format!("the {faction}"), ..SeaMore::default() }
    }

    fn clock(now: f64) -> RamClock<'static> {
        RamClock { now, my_id: "me", sea_y: 0.0, due: 1.0, boarding: None, marque: None }
    }

    #[test]
    fn a_galley_ram_unlashes_the_victor_and_provokes_her() {
        let f = forward_of_yaw(0.0);
        let mut sea = SeaRams::new();
        let bow_z = dfo_sea::gunnery::hull_build(3).bow_z;
        let mut g = ship("g", 3, [0.0, 0.0, 0.0], [0.0; 3], f);
        (g.speed, g.mode, g.target, g.boat_box) = (8.0, "engage".into(), "v".into(), None);
        sea.add(g, more("pirate"));
        sea.add(ship("v", 1, [0.0, 0.0, 30.0], [f[0] * bow_z, 1.0, f[2] * bow_z], f), more("merchant"));
        sea.more[1].lashed = Some(("p".into(), 99.0));
        let mut prize = more("merchant");
        prize.taken_by = Some("v".into());
        sea.add(ship("p", 1, [500.0, 0.0, 0.0], [500.0, 0.0, 0.0], f), prize);
        let ev = sea.galleys(&mut [], &clock(10.0), &mut || 0.5);
        assert!(matches!(ev[0], RamEvent::Landed { shake, .. } if shake == 0.0), "{ev:?}");
        assert!(sea.ships[1].damage.hull < 400.0, "the hurt laid once by the galleys");
        assert_eq!(sea.more[1].provoked.get("g"), Some(&10.0));
        assert_eq!((sea.more[1].lashed.clone(), sea.more[2].taken_by.clone()), (None, None));
        // the cooldown holds her next step; dropped and come back, she rams afresh
        assert!(sea.galleys(&mut [], &clock(10.5), &mut || 0.5).is_empty());
        let g = sea.ships[0].clone();
        sea.drop_ship("g");
        sea.add(g, more("pirate"));
        assert!(!sea.galleys(&mut [], &clock(10.6), &mut || 0.5).is_empty());
    }

    #[test]
    fn my_helm_ram_charges_me_and_the_navy_near_looks_on() {
        let f = [0.0, 0.0, 1.0];
        let bow_z = dfo_rulesg::naval_rams::helm_bow_z(1, false);
        let mut sea = SeaRams::new();
        sea.add(ship("m", 1, [0.0, 0.0, 20.0], [0.0, 1.0, bow_z], f), more("merchant"));
        sea.add(ship("near", 1, [100.0, 0.0, 0.0], [100.0, 0.0, 0.0], f), more("navy"));
        sea.add(ship("far", 1, [2000.0, 0.0, 0.0], [2000.0, 0.0, 0.0], f), more("navy"));
        let mut boats = vec![MyBoat {
            charter: false,
            hull: 1,
            mod_build: false,
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            velocity: [0.0, 0.0, 8.0],
            damage: dmg(300.0, true),
            braced: false,
            boat_box: None,
        }];
        let ev = sea.helm(&mut boats, Some(0), &clock(5.0), &mut || 0.5);
        assert!(ev.contains(&RamEvent::Charge { ship: "m".into() }), "{ev:?}");
        assert!(ev.contains(&RamEvent::Mid { text: "You ram the ship!".into(), secs: 2.0 }));
        assert_eq!(sea.more[0].my_blow_at, Some(5.0));
        assert!(sea.ships[0].damage.hull < 400.0 && boats[0].damage.hull < 300.0, "the blow and its recoil");
        assert_eq!(sea.more[0].provoked.get("me"), Some(&5.0));
        assert_eq!(sea.more[1].provoked.get("me"), Some(&5.0), "a navy in sight is provoked");
        assert!(sea.more[2].provoked.is_empty(), "one out of sight is not");
    }

    #[test]
    fn kin_do_not_provoke_kin() {
        assert!(kindred("merchant", "navy") && kindred("pirate", "pirate") && !kindred("pirate", "navy"));
    }
}
