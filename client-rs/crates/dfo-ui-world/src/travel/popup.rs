//! The travel popup, ported from `src/ui/travel/travelPopUp.js` (DaggerfallTravelPopUp.cs on TRAV0I04.IMG): the
//! three choices (speed, transport, sleep), the gold, the trip's cost and days, Begin and Exit, and the boxes it pushes
//! (diseased, not enough gold, Travel Options' three ship refusals).
//!
//! The trip's time, cost, days and refusals are the caller's ([`PopupState`]), asked again for each choice; the popup
//! counts the days down and hands back [`PopupRequest::Travel`]. Departure: Immersive Travel's carriage and seafarer
//! popups are not here.

use dfo_ui::hud::Art;
use dfo_ui::msgbox::DEFAULT_HIGHLIGHT_COLOR;
use dfo_ui::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use dfo_ui::native::{draw_img, draw_rect, Metrics, NATIVE_W};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use super::{format, TEXT};
use crate::kit::in_rect;

pub const NATIVE: [f64; 4] = [49.0, 28.0, 223.0, 97.0];
pub const EXIT: [f64; 4] = [222.0, 112.0, 48.0, 10.0];
pub const BEGIN: [f64; 4] = [222.0, 98.0, 48.0, 10.0];
pub const CAUTIOUS: [f64; 4] = [50.0, 51.0, 108.0, 9.0];
pub const RECKLESS: [f64; 4] = [50.0, 61.0, 108.0, 9.0];
pub const FOOT_HORSE: [f64; 4] = [163.0, 51.0, 108.0, 9.0];
pub const SHIP: [f64; 4] = [163.0, 61.0, 108.0, 9.0];
pub const INNS: [f64; 4] = [50.0, 83.0, 108.0, 9.0];
pub const CAMPOUT: [f64; 4] = [163.0, 83.0, 108.0, 9.0];

pub const TOGGLE_SIZE: f64 = 4.75;
pub const TOGGLE_CAUTIOUS: [f64; 2] = [52.25, 53.0];
pub const TOGGLE_RECKLESS: [f64; 2] = [52.25, 63.25];
pub const TOGGLE_INN: [f64; 2] = [52.25, 85.5];
pub const TOGGLE_CAMPOUT: [f64; 2] = [165.0, 85.5];
pub const TOGGLE_FOOT: [f64; 2] = [165.0, 53.0];
pub const TOGGLE_SHIP: [f64; 2] = [165.0, 63.25];
pub const TRAVEL_TOGGLE_COLOR: [f64; 4] = [85.0 / 255.0, 117.0 / 255.0, 48.0 / 255.0, 1.0];
pub const LABEL_GOLD: [f64; 2] = [148.0, 97.0];
pub const LABEL_COST: [f64; 2] = [117.0, 107.0];
pub const LABEL_TIME: [f64; 2] = [129.0, 117.0];
/// One day of the countdown, seconds.
pub const COUNTDOWN_TICK: f64 = 0.05;
pub const ONLINE_TRAVEL_ROWS: [&str; 2] =
    ["Online, the trip's days pass only for you.", "The world's time does not move."];
const ONLINE_TRAVEL_ROW_H: f64 = 9.0;
/// TEXT.RSC records the two boxes read (the caller passes their rows in).
pub const NOT_ENOUGH_GOLD_TEXT_ID: u32 = 454;
pub const DISEASED_WARNING_TEXT_ID: u32 = 1010;

/// The three choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    pub speed_cautious: bool,
    pub travel_ship: bool,
    pub sleep_mode_inn: bool,
}

impl Default for Choice {
    fn default() -> Self {
        Choice { speed_cautious: true, travel_ship: true, sleep_mode_inn: true }
    }
}

/// The trip as the caller works it out for a choice.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Quote {
    pub total_cost: i64,
    pub days: i64,
    pub minutes: i64,
    /// A player-controlled journey: no cost, the time shown instead.
    pub walked: bool,
}

/// Travel Options' three ship refusals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipRefusal {
    NoPort,
    NoDestPort,
    NoSailing,
}

impl ShipRefusal {
    pub fn text(self) -> &'static str {
        match self {
            ShipRefusal::NoPort => TEXT.msg_no_port,
            ShipRefusal::NoDestPort => TEXT.msg_no_dest_port,
            ShipRefusal::NoSailing => TEXT.msg_no_sailing,
        }
    }
}

/// What the popup asks of the game.
pub trait PopupState {
    fn quote(&self, c: Choice) -> Quote;
    fn gold_pieces(&self) -> i64;
    /// The player could pay this quote (the gold check is the caller's).
    fn affordable(&self, q: &Quote) -> bool;
    /// A disease or poison runs: Begin asks first.
    fn diseased(&self) -> bool;
    /// Travel Options' ports-only rule refuses a ship for this choice.
    fn ship_refusal(&self, c: Choice) -> Option<ShipRefusal>;
    /// Online: the world's time does not move.
    fn no_world_time(&self) -> bool;
    /// TEXT.RSC 1010 and 454 as rows; empty takes the English line.
    fn diseased_rows(&self) -> Vec<String> {
        vec!["You are diseased. Travel anyway?".into()]
    }
    fn gold_rows(&self) -> Vec<String> {
        vec!["You do not have enough gold.".into()]
    }
}

/// What a press asks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PopupRequest {
    /// Make the journey with this choice (after the countdown, or at once when walked).
    Travel {
        choice: Choice,
        quote: Quote,
    },
    Exit,
    /// I: Travel Options' location info window.
    LocationInfo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Top {
    Diseased,
    Gold,
    Ship(ShipRefusal),
}

/// `TravelPopUpWindow`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TravelPopup {
    pub choice: Choice,
    /// The countdown runs.
    pub fast_travel: bool,
    pub days_left: i64,
    wait: f64,
    top: Option<Top>,
    last_mouse: (f64, f64),
    exit_deferred: bool,
    box_layout: Option<BoxLayout>,
    /// Travel Options is on (its I key and its refusals).
    pub travel_options: bool,
    pub coords_only: bool,
}

impl TravelPopup {
    pub fn new(travel_options: bool, coords_only: bool) -> TravelPopup {
        TravelPopup { travel_options, coords_only, ..TravelPopup::default() }
    }

    fn begin(&mut self, s: &dyn PopupState) -> Option<PopupRequest> {
        if s.diseased() {
            self.top = Some(Top::Diseased);
            return None;
        }
        self.gold_check(s)
    }

    fn gold_check(&mut self, s: &dyn PopupState) -> Option<PopupRequest> {
        let quote = s.quote(self.choice);
        if self.coords_only || quote.walked {
            return Some(PopupRequest::Travel { choice: self.choice, quote });
        }
        if !s.affordable(&quote) {
            self.top = Some(Top::Gold);
            return None;
        }
        self.fast_travel = true;
        self.days_left = quote.days;
        None
    }

    fn set_ship(&mut self, ship: bool, s: &dyn PopupState) {
        if ship {
            if let Some(r) = s.ship_refusal(self.choice) {
                self.top = Some(Top::Ship(r));
                return;
            }
        }
        self.choice.travel_ship = ship;
    }

    /// A key down; `binding` is the key's DaggerfallShortcut name, if any (TravelBegin, TravelExit,
    /// TravelSpeedToggle, TravelTransportModeToggle, TravelInnCampOutToggle).
    pub fn key(&mut self, code: &str, binding: Option<&str>, s: &dyn PopupState) -> Option<PopupRequest> {
        match self.top {
            Some(Top::Diseased) => {
                if code == "KeyY" {
                    self.top = None;
                    return self.gold_check(s);
                }
                if code == "KeyN" || code == "Escape" {
                    self.top = None;
                }
                return None;
            }
            Some(_) => {
                self.top = None;
                return None;
            }
            None => {}
        }
        if code == "Escape" {
            return Some(PopupRequest::Exit);
        }
        if code == "KeyI" && !self.coords_only && self.travel_options {
            return Some(PopupRequest::LocationInfo);
        }
        match binding {
            Some("TravelBegin") => return self.begin(s),
            Some("TravelExit") => self.exit_deferred = true,
            Some("TravelSpeedToggle") => self.choice.speed_cautious = !self.choice.speed_cautious,
            Some("TravelTransportModeToggle") => self.choice.travel_ship = !self.choice.travel_ship,
            Some("TravelInnCampOutToggle") => self.choice.sleep_mode_inn = !self.choice.sleep_mode_inn,
            _ => {}
        }
        None
    }

    /// A key up: Exit's key leaves on its release, as DFU's does.
    pub fn key_up(&mut self, binding: Option<&str>) -> Option<PopupRequest> {
        if self.top.is_some() || !self.exit_deferred || binding != Some("TravelExit") {
            return None;
        }
        self.exit_deferred = false;
        Some(PopupRequest::Exit)
    }

    pub fn click(&mut self, vx: f64, vy: f64, s: &dyn PopupState) -> Option<PopupRequest> {
        if self.top == Some(Top::Diseased) {
            match self.box_layout.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                Some(MbButton::Yes) => return self.key("KeyY", None, s),
                Some(MbButton::No) => return self.key("KeyN", None, s),
                _ => return None,
            }
        }
        if self.top.is_some() {
            self.top = None;
            return None;
        }
        if in_rect(BEGIN, vx, vy) {
            return self.begin(s);
        }
        if in_rect(EXIT, vx, vy) {
            return Some(PopupRequest::Exit);
        }
        if in_rect(CAUTIOUS, vx, vy) {
            self.choice.speed_cautious = true;
        } else if in_rect(RECKLESS, vx, vy) {
            self.choice.speed_cautious = false;
        } else if in_rect(SHIP, vx, vy) {
            self.set_ship(true, s);
        } else if in_rect(FOOT_HORSE, vx, vy) {
            self.choice.travel_ship = false;
        } else if in_rect(INNS, vx, vy) {
            self.choice.sleep_mode_inn = true;
        } else if in_rect(CAMPOUT, vx, vy) {
            self.choice.sleep_mode_inn = false;
            if s.ship_refusal(self.choice).is_some() {
                self.choice.travel_ship = false;
            }
        }
        None
    }

    pub fn hover(&mut self, vx: f64, vy: f64) {
        self.last_mouse = (vx, vy);
    }

    /// The wheel over a pair of choices flips it.
    pub fn wheel(&mut self, dir: i32, s: &dyn PopupState) {
        if dir == 0 || self.top.is_some() {
            return;
        }
        let (vx, vy) = self.last_mouse;
        let over = |r| in_rect(r, vx, vy);
        if over(CAUTIOUS) || over(RECKLESS) {
            self.choice.speed_cautious = !self.choice.speed_cautious;
        } else if over(FOOT_HORSE) || over(SHIP) {
            let to = !self.choice.travel_ship;
            self.set_ship(to, s);
        } else if over(INNS) || over(CAMPOUT) {
            self.choice.sleep_mode_inn = !self.choice.sleep_mode_inn;
            if over(CAMPOUT) && s.ship_refusal(self.choice).is_some() {
                self.choice.travel_ship = false;
            }
        }
    }

    /// The countdown: one day each [`COUNTDOWN_TICK`], then the journey.
    pub fn tick(&mut self, dt: f64, s: &dyn PopupState) -> Option<PopupRequest> {
        if !self.fast_travel || self.top.is_some() {
            return None;
        }
        self.wait += dt;
        if self.days_left > 0 {
            if self.wait > COUNTDOWN_TICK {
                self.wait = 0.0;
                self.days_left -= 1;
            }
            return None;
        }
        self.fast_travel = false;
        Some(PopupRequest::Travel { choice: self.choice, quote: s.quote(self.choice) })
    }

    /// TRAV0I04 (or a dark panel without it), the three toggles, the gold, cost and days, and a pushed box.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        m: Metrics,
        font: &Font,
        art: Option<Art>,
        boxes: Option<&MsgBoxArt>,
        s: &dyn PopupState,
    ) {
        let [nx, ny, nw, nh] = NATIVE;
        match art {
            Some(a) => draw_img(out, Art { w: nw, h: nh, ..a }, m, nx, ny),
            None => draw_rect(out, m, nx, ny, nw, nh, [0.05, 0.04, 0.03, 0.95]),
        }
        let c = self.choice;
        let speed = if c.speed_cautious { TOGGLE_CAUTIOUS } else { TOGGLE_RECKLESS };
        let sleep = if c.sleep_mode_inn { TOGGLE_INN } else { TOGGLE_CAMPOUT };
        let ride = if c.travel_ship { TOGGLE_SHIP } else { TOGGLE_FOOT };
        for [x, y] in [speed, sleep, ride] {
            draw_rect(out, m, x, y, TOGGLE_SIZE, TOGGLE_SIZE, TRAVEL_TOGGLE_COLOR);
        }
        let q = s.quote(c);
        let l = Label::default();
        shadow_text(out, font, &s.gold_pieces().to_string(), m, LABEL_GOLD[0], LABEL_GOLD[1], l);
        if q.walked {
            shadow_text(out, font, TEXT.msg_player_controlled, m, LABEL_COST[0], LABEL_COST[1], l);
            let (h, mi) = ((q.minutes / 60).to_string(), (q.minutes % 60).to_string());
            shadow_text(out, font, &format(TEXT.msg_time_format, &[&h, &mi]), m, LABEL_TIME[0], LABEL_TIME[1], l);
        } else {
            shadow_text(out, font, &q.total_cost.to_string(), m, LABEL_COST[0], LABEL_COST[1], l);
            let days = if self.fast_travel { self.days_left } else { q.days };
            shadow_text(out, font, &days.to_string(), m, LABEL_TIME[0], LABEL_TIME[1], l);
        }
        if s.no_world_time() && !q.walked {
            for (i, row) in ONLINE_TRAVEL_ROWS.iter().enumerate() {
                let y = ny + nh + 4.0 + i as f64 * ONLINE_TRAVEL_ROW_H;
                shadow_text(out, font, row, m, 0.0, y, Label { center_in: Some(NATIVE_W), ..l });
            }
        }
        if art.is_none() {
            let star = |on: bool| if on { "*" } else { "" };
            let rows = [
                (format!("Cautiously {}", star(c.speed_cautious)), CAUTIOUS),
                (format!("Recklessly {}", star(!c.speed_cautious)), RECKLESS),
                (format!("Foot/horse {}", star(!c.travel_ship)), FOOT_HORSE),
                (format!("Ship {}", star(c.travel_ship)), SHIP),
                (format!("Inns {}", star(c.sleep_mode_inn)), INNS),
                (format!("Camp out {}", star(!c.sleep_mode_inn)), CAMPOUT),
                ("Begin (B)".into(), BEGIN),
                ("Exit (E)".into(), EXIT),
            ];
            for (label, r) in rows {
                shadow_text(out, font, &label, m, r[0] + 8.0, r[1], l);
            }
        }
        self.box_layout = self.top.map(|top| {
            let (rows, buttons): (Vec<BoxRow>, &[MbButton]) = match top {
                Top::Diseased => {
                    (s.diseased_rows().into_iter().map(BoxRow::centred).collect(), &[MbButton::Yes, MbButton::No])
                }
                Top::Gold => (s.gold_rows().into_iter().map(BoxRow::centred).collect(), &[]),
                Top::Ship(r) => (vec![BoxRow::centred(r.text())], &[]),
            };
            layout_message_box(font, rows, buttons)
        });
        if let (Some(b), Some(art)) = (&self.box_layout, boxes) {
            draw_message_box(out, art, m, font, b, None, DEFAULT_HIGHLIGHT_COLOR);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Trip {
        sick: bool,
        rich: bool,
    }
    impl PopupState for Trip {
        fn quote(&self, c: Choice) -> Quote {
            Quote { total_cost: if c.travel_ship { 90 } else { 40 }, days: 3, minutes: 4000, walked: false }
        }
        fn gold_pieces(&self) -> i64 {
            50
        }
        fn affordable(&self, _: &Quote) -> bool {
            self.rich
        }
        fn diseased(&self) -> bool {
            self.sick
        }
        fn ship_refusal(&self, _: Choice) -> Option<ShipRefusal> {
            Some(ShipRefusal::NoPort)
        }
        fn no_world_time(&self) -> bool {
            true
        }
    }

    #[test]
    fn begin_counts_the_days_down_then_travels() {
        let s = Trip { sick: false, rich: true };
        let mut p = TravelPopup::new(true, false);
        assert_eq!(p.click(225.0, 100.0, &s), None);
        assert!(p.fast_travel);
        let mut got = None;
        for _ in 0..10 {
            got = got.or(p.tick(0.06, &s));
        }
        assert!(matches!(got, Some(PopupRequest::Travel { .. })));
    }

    #[test]
    fn a_ship_refusal_and_the_gold_box_stop_the_trip() {
        let s = Trip { sick: false, rich: false };
        let mut p = TravelPopup::new(true, false);
        p.click(170.0, 53.0, &s);
        assert!(!p.choice.travel_ship);
        p.click(170.0, 63.0, &s);
        assert_eq!(p.top, Some(Top::Ship(ShipRefusal::NoPort)));
        assert!(!p.choice.travel_ship);
        p.click(0.0, 0.0, &s);
        p.click(225.0, 100.0, &s);
        assert_eq!(p.top, Some(Top::Gold));
        assert!(!p.fast_travel);
    }

    #[test]
    fn a_diseased_player_is_asked_first() {
        let s = Trip { sick: true, rich: true };
        let mut p = TravelPopup::new(true, false);
        p.key("KeyB", Some("TravelBegin"), &s);
        assert_eq!(p.top, Some(Top::Diseased));
        p.key("KeyY", None, &s);
        assert!(p.fast_travel);
    }
}
