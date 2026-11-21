//! A work station's fee (src/scenes/stationFeeHost.js): where acts go through a home, a station's work pays its fee
//! first (a realm act) unless the room is the player's own or a palace's free one; a work not made gives the fee back.
//! The fee and its refund are the realm's; the host asks and says.

use dfo_net::account::account_refusal_text;
use dfo_netrest::laws::station::station_ok;
use serde_json::Value;

use super::{ask, WinOut};

pub const SCREEN: &str = "station";

pub const UNPORTED: &[(&str, &str)] = &[];

/// The station fee's refusal: its own words, else the account's sentence.
pub fn work_refusal_text(r: &Value) -> String {
    let e = r.get("error").and_then(Value::as_str);
    match (e, r.get("text").and_then(Value::as_str)) {
        (Some("station-fee"), Some(t)) if !t.is_empty() => t.into(),
        _ => account_refusal_text(e.unwrap_or("server")).into(),
    }
}

/// `stationRoomOf(modes, f)`: the free room a station stands in (its fee 0) - a home's own (`home`), else a palace's -
/// as (map id, building key), or None.
pub fn station_room_of(free: bool, home: Option<(f64, f64)>, palace: Option<(f64, f64)>) -> Option<(f64, f64)> {
    if !free {
        return None;
    }
    home.or(palace.filter(|(m, _)| *m > 0.0))
}

#[derive(Default)]
pub struct StationFees;

impl StationFees {
    /// `press(f, fee)`: through a home, a fee asked of the realm (a free room's work goes free); elsewhere nothing.
    pub fn press(&self, through_home: bool, station: &str, fee: f64, free_room: Option<(f64, f64)>) -> WinOut {
        if !through_home || !station_ok(Some(station)) {
            return WinOut::default();
        }
        if let (true, Some((m, k))) = (fee <= 0.0, free_room) {
            return WinOut {
                intents: vec![ask(SCREEN, "free", &[station, &m.to_string(), &k.to_string()])],
                ..Default::default()
            };
        }
        WinOut { intents: vec![ask(SCREEN, "fee", &[station])], ..Default::default() }
    }

    /// The refund's line, said when the realm gave it back.
    pub const REFUNDED: &'static str = "The work was not made, so the station fee was given back.";
    /// A fee the realm refused with no words of its own.
    pub const REFUSED: &'static str = "The realm refused this change. Try again later.";
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_station_fee_says_its_own_refusal_and_a_free_room_goes_free() {
        assert_eq!(work_refusal_text(&json!({ "error": "station-fee", "text": "Pay 5 gold." })), "Pay 5 gold.");
        assert_eq!(work_refusal_text(&json!({ "error": "server" })), account_refusal_text("server"));
        assert_eq!(station_room_of(true, None, Some((0.0, 1.0))), None);
        assert_eq!(station_room_of(true, Some((7.0, 2.0)), None), Some((7.0, 2.0)));
        let s = StationFees;
        assert!(s.press(false, "forge", 5.0, None).intents.is_empty());
        assert_eq!(
            s.press(true, "forge", 0.0, Some((7.0, 2.0))).intents,
            vec![ask(SCREEN, "free", &["forge", "7", "2"])]
        );
    }
}
