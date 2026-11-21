//! src/scenes/naval/crewDeal.js `crewDealOf`: a boat of mine's crew as the harbour office's exchange deals in it - what
//! she stands (crewed, a booked passage's, her crew, room and spare men) and the men signed on or off. The pricing and
//! the words are dfo-sysb `naval::crew_trade`'s; the boat's state, her roster's sync and her damage's `muster` and
//! `discharge` are the naval host's, handed in as [`CrewBoat`].
//!
//! CLIENT-DECIDES: crewDeal.js:20 - the client signs men on and off its own boat and pays for them at the exchange.

use dfo_motor::jsmath::{floor, max, min};
use dfo_sea::crew::player_crew_count;
use dfo_sysb::naval::crew_trade::{crew_room, crew_spare, sign_off_order, Hand, SpareWhy};

/// The boat and her sea-fight state as the exchange reads and changes them.
pub trait CrewBoat {
    /// `!!boat.crewed`.
    fn crewed(&self) -> bool;
    fn hull(&self) -> f64;
    /// `!!boat.uid && fleetCrossed(boat.uid)`.
    fn crossed(&self) -> bool;
    /// `!!charterRecord(boat.charter)`.
    fn charter(&self) -> bool;
    /// Her damage's crew and whole (`st.damage.crew`, `maxCrew`).
    fn crew(&self) -> f64;
    fn max_crew(&self) -> f64;
    fn in_fight(&self) -> bool;
    /// Her named hands (`st.crew.hands`).
    fn hands(&self) -> Vec<Hand>;
    /// Whether a hand of hers is in the player's shore party (false for a boat with no uid).
    fn away(&self, name: &str) -> bool;
    /// Her roster made to match her deck, answered.
    fn sync(&mut self) -> Vec<Hand>;
    /// navalDamage.js `muster` and `discharge`.
    fn muster(&mut self, crew: f64);
    fn discharge(&mut self, crew: f64);
    /// shipCrew.js `release`: a named hand paid off.
    fn release(&mut self, name: &str);
    /// `st.lastCrew = d.crew`.
    fn set_last_crew(&mut self, crew: f64);
}

/// What she stands at the exchange (`stands()`).
#[derive(Debug, Clone, PartialEq)]
pub struct Stands {
    pub crewed: bool,
    pub charter: bool,
    pub crew: f64,
    pub max_crew: f64,
    pub fighting: bool,
    pub room: f64,
    pub spare: f64,
    /// Why none may leave her (crewTrade.js crewSpare's `why`); the hand it names indexes the synced hands.
    pub why: Option<SpareWhy>,
    pub hands: Vec<Hand>,
}

/// A hand's name and post.
pub type Named = (String, String);

fn named(hands: &[Hand]) -> Vec<Named> {
    hands.iter().map(|h| (h.name.clone(), h.role.clone())).collect()
}

/// `Math.max(0, Math.floor(Number(k) || 0))`.
fn whole(k: f64) -> f64 {
    max(0.0, floor(if k.is_nan() { 0.0 } else { k }))
}

/// `stands()`: a crewed hull whose deck stands men syncs her roster first.
pub fn stands(b: &mut dyn CrewBoat) -> Stands {
    let crewed = b.crewed() && b.max_crew() > 0.0;
    let hands = if crewed { b.sync() } else { Vec::new() };
    let (spare, why) = crew_spare(b.hull(), b.crew(), &hands, &|n| b.away(n), b.crossed());
    Stands {
        crewed,
        charter: b.charter(),
        crew: b.crew(),
        max_crew: b.max_crew(),
        fighting: b.in_fight(),
        room: crew_room(b.crew(), b.max_crew()),
        spare,
        why,
        hands,
    }
}

/// `signOn(k)`: her crew raised by `k` (never past her whole: `muster`'s), her new hands named by the sync. The men
/// she took and the named hands who joined her.
pub fn sign_on(b: &mut dyn CrewBoat, k: f64) -> (f64, Vec<Named>) {
    let was = b.crew();
    let before: Vec<String> = b.hands().into_iter().map(|h| h.name).collect();
    b.muster(was + whole(k));
    b.set_last_crew(b.crew());
    b.sync();
    let joined = named(&b.hands()).into_iter().filter(|h| !before.contains(&h.0)).collect();
    (b.crew() - was, joined)
}

/// `signOff(k)`: as many of `k` as may leave her; the named hands past what her deck then stands paid off, the least
/// worth losing first. The men who left her and the named hands among them.
pub fn sign_off(b: &mut dyn CrewBoat, k: f64) -> (f64, Vec<Named>) {
    let n = min(whole(k), stands(b).spare);
    if n <= 0.0 {
        return (0.0, Vec::new());
    }
    let was = b.crew();
    let hands = b.hands();
    let keep = max(0.0, hands.len() as f64 - player_crew_count(b.hull(), was - n)) as usize;
    let going: Vec<Named> = {
        let away = |name: &str| b.away(name);
        sign_off_order(&hands, &away)
            .into_iter()
            .take(keep)
            .map(|i| (hands[i].name.clone(), hands[i].role.clone()))
            .collect()
    };
    for (name, _) in &going {
        b.release(name);
    }
    b.discharge(was - n);
    b.set_last_crew(b.crew());
    b.sync();
    (was - b.crew(), going)
}
