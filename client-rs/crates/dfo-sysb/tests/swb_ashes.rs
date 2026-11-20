//! Warm Ashes - Ships against the JS: conformance/fixtures/sysb/swb_ashes.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::js::mulberry32;
use dfo_sysb::swb::warm_ashes_ships::{self as w, LeaveGate, LeaveShipEnd, WarmAshes, WarmAshesHost, WarmAshesSave};

/// The fixture's logging host.
struct Host<R: FnMut() -> f64> {
    r: R,
    owns: bool,
    region: f64,
    gate: Option<LeaveGate>,
    running: bool,
    found: bool,
    log: Vec<Value>,
}

impl<R: FnMut() -> f64> WarmAshesHost for Host<R> {
    fn random(&mut self) -> f64 {
        (self.r)()
    }
    fn owns_ship(&mut self) -> bool {
        self.owns
    }
    fn assign_ship(&mut self, t: f64) {
        self.log.push(json!(["assign", t]));
    }
    fn reset_ship(&mut self) {
        self.log.push(json!(["reset"]));
    }
    fn start_quest(&mut self, name: &str, faction: f64) -> bool {
        self.log.push(json!(["get", name, faction]));
        if self.found {
            self.log.push(json!(["start"]));
        }
        self.found
    }
    fn set_transport_mode_ship(&mut self) {
        self.log.push(json!(["ship"]));
    }
    fn current_region_index(&mut self) -> Option<f64> {
        Some(self.region)
    }
    fn set_block_variant(&mut self, b: &str, v: &str) {
        self.log.push(json!(["variant", b, v, -8]));
    }
    fn leave_ship_gate(&mut self) -> LeaveGate {
        self.gate.unwrap_or(LeaveGate::Proceed)
    }
    fn raid_ashore(&mut self) {
        self.log.push(json!(["ashore"]));
    }
    fn raid_running(&mut self) -> bool {
        self.running
    }
}

fn script(seed: u32) -> Value {
    let rng = std::rc::Rc::new(std::cell::RefCell::new(mulberry32(seed)));
    let r = || {
        let g = rng.clone();
        move || (g.borrow_mut())()
    };
    let mut h = Host { r: r(), owns: false, region: 31.0, gate: None, running: false, found: true, log: vec![] };
    let next = r();
    let mut wa = WarmAshes::default();
    let gates = [Some(LeaveGate::Proceed), Some(LeaveGate::Wait), Some(LeaveGate::Naval), None];
    let mut steps = Vec::new();
    for _ in 0..60 {
        let op = (next() * 8.0).floor() as u8;
        h.owns = next() < 0.4;
        h.region = if next() < 0.6 { 31.0 } else { 17.0 };
        h.gate = gates[(next() * 4.0).floor() as usize];
        h.running = next() < 0.15;
        h.found = next() < 0.8;
        let ans = match op {
            0 | 1 => {
                let ocean = [0.0, 5.0, -1.0, f64::NAN, 120.0][(next() * 5.0).floor() as usize];
                let ship = next() < 0.7;
                json!(wa.on_pre_fast_travel(&mut h, ocean, ship).word())
            }
            2 => json!(wa.raid_at_sea(&mut h).word()),
            3 => {
                wa.on_post_fast_travel();
                Value::Null
            }
            4 => {
                let dt = [0.01, 0.05, 0.1, 0.0][(next() * 4.0).floor() as usize];
                json!(wa.frame(&mut h, dt))
            }
            5 => {
                let end = wa.leave_ship(&mut h);
                if end == LeaveShipEnd::EndQuest {
                    h.log.push(json!(["end"]));
                }
                json!([end != LeaveShipEnd::Wait, end == LeaveShipEnd::EndQuest])
            }
            6 => json!(wa.raid_refusal(&mut h).map(|o| o.word())),
            _ => {
                let d = [
                    None,
                    Some(WarmAshesSave { temp_ship: true, has_traveled_by_ship: false }),
                    Some(WarmAshesSave { temp_ship: false, has_traveled_by_ship: true }),
                ][(next() * 3.0).floor() as usize];
                wa.restore_save_data(d);
                Value::Null
            }
        };
        let gate = match h.gate {
            Some(LeaveGate::Proceed) => json!("proceed"),
            Some(LeaveGate::Wait) => json!("wait"),
            Some(LeaveGate::Naval) => json!("naval"),
            None => Value::Null,
        };
        let sd = wa.save_data();
        let under = wa.raid_under_way(&mut h);
        steps.push(json!([
            op,
            h.owns,
            num(h.region),
            gate,
            h.running,
            h.found,
            ans,
            { "TempShip": sd.temp_ship, "HasTraveledbyShip": sd.has_traveled_by_ship },
            wa.board_pending(),
            under,
            std::mem::take(&mut h.log)
        ]));
    }
    Value::Array(steps)
}

#[test]
fn swb_ashes_match_js() {
    check("swb_ashes.json", 11, |name, a| match name {
        "leaveMatches" => json!(w::leave_ship_matches(a[0].as_str().unwrap_or(""))),
        "script" => script(f(&a[0]) as u32),
        _ => panic!("unknown case {name}"),
    });
}
