//! The staff events this game holds (`src/systems/staffEvents.js`): the hub's book read into raids, the cells'
//! ledgers, the event the player stands in, its room for one more monster, and its mini boss's calls. Staff set an
//! event from their panel; this book only follows what the relay says.

use serde_json::Value;

use super::law::{is_area_event, staff_event_id_of, staff_event_key, valid_staff_event, STAFF_EVENTS_MAX};
use crate::js::round;

/// How long a stood boss may stand nowhere before its call is stood again, ms.
pub const STAFF_BOSS_LOST_MS: f64 = 8000.0;
const ENDED_KEPT: usize = 32;

/// A staff event held as a raid: the fields the raid runtime reads, and the event's own.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffRaid {
    /// The event as `validStaffEvent` projects it.
    pub staff: Value,
    pub key: String,
    pub region_index: f64,
    pub location_index: f64,
    pub location_name: String,
    pub px: f64,
    pub py: f64,
    pub attack_amount: f64,
    pub killed: f64,
    pub cleansed: bool,
    pub routed: bool,
    pub boss_fc: f64,
    pub boss_up: bool,
    pub boss_down: bool,
    pub boss_said: f64,
    pub mine: f64,
    pub hand_seen: f64,
    pub boss_lost_at: Option<f64>,
}

/// A cell's last word on an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaffLedger {
    pub n: f64,
    pub bd: bool,
    pub bu: bool,
    pub bk: bool,
    pub fc: f64,
}

/// A town as the player stands in it: its region and location.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TownHere {
    pub region_index: f64,
    pub location_index: f64,
}

fn n(e: &Value, k: &str) -> f64 {
    e.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn raid_of(e: Value) -> StaffRaid {
    StaffRaid {
        key: staff_event_key(e["id"].as_str().unwrap_or("")),
        region_index: n(&e, "rg"),
        location_index: n(&e, "loc"),
        location_name: e["nm"].as_str().unwrap_or("").to_string(),
        px: n(&e, "px"),
        py: n(&e, "py"),
        attack_amount: n(&e, "n"),
        killed: 0.0,
        cleansed: false,
        routed: false,
        boss_fc: -1.0,
        boss_up: false,
        boss_down: false,
        boss_said: -1.0,
        mine: 0.0,
        hand_seen: n(&e, "fb"),
        boss_lost_at: None,
        staff: e,
    }
}

/// The book: the events held (in the order first heard), the ledgers, and the events heard ended.
#[derive(Clone, Debug, Default)]
pub struct StaffBook {
    raids: Vec<(String, StaffRaid)>,
    ledgers: Vec<(String, StaffLedger)>,
    ended: Vec<String>,
}

impl StaffBook {
    pub fn new() -> Self {
        Self::default()
    }

    fn raid_mut(&mut self, id: &str) -> Option<&mut StaffRaid> {
        self.raids.iter_mut().find(|(k, _)| k == id).map(|(_, r)| r)
    }
    fn ledger(&self, id: &str) -> Option<StaffLedger> {
        self.ledgers.iter().find(|(k, _)| k == id).map(|(_, l)| *l)
    }

    fn end_one(&mut self, id: &str) {
        if let Some(r) = self.raid_mut(id) {
            r.cleansed = true;
        }
        if !self.ended.iter().any(|x| x == id) {
            self.ended.push(id.to_string());
        }
        while self.ended.len() > ENDED_KEPT {
            self.ended.remove(0);
        }
    }

    /// `staffEventBook`: the hub's book - a new event held, one still named kept with its fields fresh, one no longer
    /// named over. Answers how many are live.
    pub fn book(&mut self, list: &Value) -> usize {
        let mut seen: Vec<String> = Vec::new();
        for raw in list.as_array().map(|l| &l[..l.len().min(STAFF_EVENTS_MAX)]).unwrap_or(&[]) {
            let Some(e) = valid_staff_event(raw) else { continue };
            let id = e["id"].as_str().unwrap_or("").to_string();
            if self.ended.contains(&id) {
                continue;
            }
            seen.push(id.clone());
            if let Some(had) = self.raid_mut(&id) {
                had.attack_amount = n(&e, "n");
                had.staff = e;
            } else {
                self.raids.push((id, raid_of(e)));
            }
        }
        let gone: Vec<String> =
            self.raids.iter().filter(|(id, r)| !seen.contains(id) && !r.cleansed).map(|(id, _)| id.clone()).collect();
        for id in gone {
            self.end_one(&id);
        }
        self.raids.iter().filter(|(_, r)| !r.cleansed).count()
    }

    /// `staffEventEnd`: an end, whatever ended it.
    pub fn end(&mut self, id: &str) -> bool {
        self.end_one(id);
        true
    }

    /// `staffEventLedger`: a cell's ledger for an event I hold.
    pub fn ledger_word(&mut self, id: &str, led: StaffLedger) -> bool {
        if !self.raids.iter().any(|(k, _)| k == id) {
            return false;
        }
        match self.ledgers.iter_mut().find(|(k, _)| k == id) {
            Some((_, l)) => *l = led,
            None => self.ledgers.push((id.to_string(), led)),
        }
        true
    }
    /// `staffLedgerOf`.
    pub fn ledger_of(&self, id: &str) -> Option<StaffLedger> {
        self.ledger(id)
    }

    /// `staffRaids`: the events live here.
    pub fn raids(&self) -> Vec<&StaffRaid> {
        self.raids.iter().map(|(_, r)| r).filter(|r| !r.cleansed).collect()
    }
    /// `staffRaidsEnded`: ended and not yet routed.
    pub fn raids_ended(&self) -> Vec<&StaffRaid> {
        self.raids.iter().map(|(_, r)| r).filter(|r| r.cleansed && !r.routed).collect()
    }
    /// A raid by its event id, for the runtime to mark (routed, killed, mine, boss).
    pub fn raid(&mut self, id: &str) -> Option<&mut StaffRaid> {
        self.raid_mut(id)
    }

    /// `staffBossBound`: the most health a peer's mini boss of event `key` may claim - staff's exact health, or the
    /// kind's `normal` bound times the event's multiplier, whichever is more; None for no live event of that key.
    pub fn boss_bound(&self, key: &str, normal: f64) -> Option<f64> {
        let r = self.raids().into_iter().find(|x| x.key == key)?;
        let hp = r.staff.get("hp").and_then(Value::as_f64).unwrap_or(0.0);
        let bh = r.staff.get("bh").and_then(Value::as_f64).unwrap_or(10.0);
        Some(hp.max(round(normal * 100f64.min(1f64.max(bh)))))
    }

    /// `staffRaidOfKey`.
    pub fn raid_of_key(&self, key: &str) -> Option<&StaffRaid> {
        let id = staff_event_id_of(key)?;
        self.raids.iter().find(|(k, _)| *k == id).map(|(_, r)| r)
    }

    /// `staffRaidHere`: the event I stand in - a town's while I stand in its town, an area's while I stand outdoors on
    /// its pixel.
    pub fn raid_here(&self, town: Option<TownHere>, px: Option<(f64, f64)>, outdoors: bool) -> Option<&StaffRaid> {
        self.raids.iter().map(|(_, r)| r).filter(|r| !r.cleansed).find(|r| {
            if is_area_event(&r.staff) {
                outdoors && px.is_some_and(|(x, y)| x == r.px && y == r.py)
            } else {
                town.is_some_and(|t| {
                    r.location_index == t.location_index && (r.location_index < 0.0 || r.region_index == t.region_index)
                })
            }
        })
    }

    /// `staffRaidRoom`: room for one more - fewer than `cap` standing, and its kills and my standing short of its total.
    pub fn room(&self, r: &StaffRaid, standing: f64, cap: f64) -> bool {
        if standing >= cap {
            return false;
        }
        let id = r.staff["id"].as_str().unwrap_or("");
        let killed = self.ledger(id).map_or(0.0, |l| l.n).max(r.killed);
        killed + standing < n(&r.staff, "n")
    }

    /// `staffBossWanted`: the boss call to answer now, or -1.
    pub fn boss_wanted(&self, r: &StaffRaid) -> f64 {
        let Some(led) = self.ledger(r.staff["id"].as_str().unwrap_or("")) else { return -1.0 };
        if !led.bd || led.bu || led.bk || r.boss_fc == led.fc {
            -1.0
        } else {
            led.fc
        }
    }

    /// `staffBossLost`: the call whose boss stood but stands nowhere now, for STAFF_BOSS_LOST_MS, or -1.
    pub fn boss_lost(&mut self, id: &str, standing: bool, now_ms: f64) -> f64 {
        let led = self.ledger(id);
        let Some(r) = self.raid_mut(id) else { return -1.0 };
        let Some(led) = led.filter(|l| l.bd && l.bu && !l.bk && !standing && !(r.boss_down && r.boss_fc == l.fc))
        else {
            r.boss_lost_at = None;
            return -1.0;
        };
        let at = *r.boss_lost_at.get_or_insert(now_ms);
        if now_ms - at < STAFF_BOSS_LOST_MS {
            return -1.0;
        }
        r.boss_lost_at = None;
        led.fc
    }

    /// `staffBossToSay`: the call whose boss line is due once it stands, or -1.
    pub fn boss_to_say(&mut self, id: &str) -> f64 {
        let led = self.ledger(id);
        let Some(r) = self.raid_mut(id) else { return -1.0 };
        match led {
            Some(l) if l.bd && l.bu && r.boss_said != l.fc => {
                r.boss_said = l.fc;
                l.fc
            }
            _ => -1.0,
        }
    }
}

/// `staffBossByHand`: has staff called a boss by hand since the last I stood?
pub fn staff_boss_by_hand(r: &StaffRaid) -> bool {
    let fb = r.staff.get("fb").and_then(Value::as_f64).unwrap_or(0.0);
    fb > if r.hand_seen.is_nan() { 0.0 } else { r.hand_seen }
}

/// `staffRaider`: one of the event's kinds, evenly.
pub fn staff_raider(r: &StaffRaid, random: &mut dyn FnMut() -> f64) -> f64 {
    let mt = r.staff["mt"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let len = mt.len() as f64;
    let i = (len - 1.0).min((random() * len).floor());
    mt.get(i as usize).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
