//! `cargo run -p dfo-ui-social --example social_c -- [out-dir] [tag]`: the trade and land pages with sample state, drawn
//! offscreen as `<out-dir>/social-<screen>-<tag>.png`: the Market (Materials with a part-buy picked), the Seat tab,
//! the Sigil Broker, the Stable and the Family tree. Needs ARENA2 (`sh tools/fetch-data.sh`).
mod shared;

use dfo_ui::Quads;
use dfo_ui_social::broker::{BrokerOffer, BrokerPick, BrokerState, BrokerWindow, Insignia, OfferState};
use dfo_ui_social::family::{CardAct, FamilyState, FamilyWindow, HallRow, HouseView, NoFamily, Plate, Tree};
use dfo_ui_social::holdings::{horse_mode, wagon_mode, CareLine, HoldingsState, StableModel, StablePage, StableView};
use dfo_ui_social::market::{MarketQuery, MarketRead, MarketRow, MarketSection, MarketState, MarketTab, MarketView};
use dfo_ui_social::seat::{Pledge, Seat, SeatData, SeatLine, SeatMine, SeatRead, SeatState, SeatTab, Standing};

struct Board;
impl MarketState for Board {
    fn wallet(&self) -> String {
        "Your silver: 1,240 Drakes (60 Drakes held in bids)".into()
    }
    fn road(&self) -> Vec<String> {
        vec!["12 Iron Ingots from Sentinel - 32 minutes".into()]
    }
    fn read(&self, _q: &MarketQuery) -> MarketRead {
        let row = |name: &str, price: &str, from: &str, units| MarketRow {
            name: name.into(),
            cols: vec![price.into(), from.into(), "median 3".into()],
            units,
            ..MarketRow::default()
        };
        let mut mine = row("Linen", "2 each", "here", 8);
        mine.mine = true;
        MarketRead::Rows(vec![
            row("Iron Ingot", "3 each", "here", 40),
            row("Steel Ingot", "7 each", "Sentinel +4", 12),
            mine,
            row("Ebony Ingot", "60 each", "Wayrest +9", 2),
        ])
    }
    fn total(&self) -> Option<u64> {
        None
    }
    fn families(&self, _view: MarketView) -> Vec<String> {
        vec!["Metals".into(), "Cloth".into(), "Wood".into()]
    }
    fn qualities(&self) -> Vec<String> {
        vec!["Fine".into(), "Superior".into(), "Masterwork".into()]
    }
    fn gold_ok(&self) -> bool {
        true
    }
    fn query(&self, _view: MarketView) -> String {
        String::new()
    }
    fn ask(&self, _row: usize, units: u32) -> (String, bool) {
        (format!("Buy {units} Iron Ingots for {} Drakes?", units * 3), true)
    }
    fn sections(&self, _view: MarketView) -> Vec<MarketSection> {
        vec![]
    }
}

struct Wayrest;
impl SeatState for Wayrest {
    fn seat(&self) -> Seat {
        Seat { key: 7, name: "Wayrest".into(), region: 17 }
    }
    fn read(&self) -> SeatRead {
        let mine = SeatMine {
            may_pledge: true,
            may_tribute: true,
            seasoned: true,
            pledges: vec![Pledge { region: 17, key: 7, held: false }],
            tribute_room: 450,
            ..SeatMine::default()
        };
        SeatRead::Data(SeatData {
            phase: "muster".into(),
            reckoning_at: Some(200_000.0),
            turning_at: Some(400_000.0),
            mine: Some(mine),
        })
    }
    fn now_s(&self) -> f64 {
        100_000.0
    }
    fn name_of(&self, _key: i64) -> Option<String> {
        None
    }
    fn charter(&self) -> Vec<String> {
        vec!["Wayrest - a palace seat. Unheld.".into()]
    }
    fn guide(&self) -> Vec<(String, String)> {
        vec![]
    }
    fn glossary(&self) -> Vec<(String, String)> {
        vec![]
    }
    fn week(&self) -> Vec<String> {
        vec!["The Muster: pledges close in 1d 3h.".into()]
    }
    fn battle(&self) -> Vec<SeatLine> {
        vec![]
    }
    fn standings(&self) -> Vec<Standing> {
        vec![
            Standing { line: "1. Iron Wolves - 1,820".into(), share: Some(0.6), mine: true },
            Standing { line: "2. The Gilded Hand - 940".into(), share: Some(0.31), mine: false },
        ]
    }
    fn standings_notes(&self) -> Vec<String> {
        vec!["To claim it at the Turning: 3,000 influence, and 5,000 silver from the guild's treasury.".into()]
    }
    fn mine_lines(&self) -> Vec<SeatLine> {
        vec![SeatLine { text: "Iron Wolves is pledged here.".into(), button: None, step: None }]
    }
    fn orders(&self) -> Vec<SeatLine> {
        vec![]
    }
    fn may_relinquish(&self) -> bool {
        false
    }
    fn chronicle(&self) -> Vec<String> {
        vec!["Week 12: the Charter stood unheld.".into()]
    }
    fn can_read_records(&self) -> bool {
        true
    }
}

struct Stall;
impl BrokerState for Stall {
    fn panoply_price(&self) -> i64 {
        20
    }
    fn offers(&self) -> Vec<BrokerOffer> {
        let o = |name: &str, set: &str, price, ok, reason: &str| BrokerOffer {
            name: name.into(),
            set_line: set.into(),
            price,
            state: OfferState { ok, reason: reason.into() },
        };
        vec![
            o("Dagon's Helm", "Dagon's Set · Rare", 4, true, ""),
            o("The Warden", "Warden's Set · Legendary", 6, false, "bought"),
            o("Regalia Cuirass", "The Regalia · Legendary", 12, false, "stones"),
        ]
    }
    fn purse(&self) -> (i64, i64) {
        (9, 1)
    }
    fn turns_in_ms(&self) -> f64 {
        5.0 * 3_600_000.0 + 12.0 * 60_000.0
    }
    fn insignia(&self) -> Vec<Insignia> {
        vec![Insignia {
            name: "Gatebreaker".into(),
            kind: "title".into(),
            line: "A title worn over your name".into(),
            price: 40,
            owned: true,
            worn: true,
        }]
    }
    fn panoply(&self) -> Option<Option<&'static str>> {
        Some(None)
    }
    fn card(&self, _pick: BrokerPick) -> Vec<String> {
        vec!["Rare: +8 Armor.".into(), "Dagon's Set (2): +5 Strength.".into()]
    }
}

struct Yard;
impl HoldingsState for Yard {
    fn stable(&self) -> StableModel {
        let view = StableView {
            persistence: true,
            has_horse: true,
            has_cart: true,
            horse_mode: horse_mode::LOOSE_STATIONARY,
            wagon_mode: wagon_mode::DEPLOYED,
            horse_at: Some(1250.0),
            wagon_at: Some(40.0),
            horse_name: "Shadowmere".into(),
            out: true,
            kg: 120.0,
            limit: 750.0,
            ..StableView::default()
        };
        StableModel {
            hcc: true,
            has_horse: true,
            has_cart: true,
            view: Some(view),
            wagon_name: "Wagon".into(),
            wagon_kind: None,
        }
    }
    fn horse_care(&self) -> Vec<CareLine> {
        vec![
            CareLine { text: "Fed, with food enough for 2 days.".into(), button: None },
            CareLine { text: "A sack of oats, a day's food".into(), button: Some(("Feed oats (3)".into(), true)) },
        ]
    }
}

struct House;
impl FamilyState for House {
    fn tree(&self) -> Result<Tree, NoFamily> {
        let p = |id, x, y, given: &str, dead, played| Plate { id, x, y, given: given.into(), dead, played };
        Ok(Tree {
            plates: vec![
                p(1, 0.0, 0.0, "Aldric", true, false),
                p(2, 1.0, 0.0, "Mira", false, false),
                p(3, 0.0, 1.0, "Ysolde", false, true),
                p(4, 1.0, 1.0, "Bran", false, false),
                p(5, 2.0, 1.0, "Edda", false, false),
            ],
            couples: vec![(1, 2)],
            families: vec![(vec![1, 2], vec![3, 4, 5])],
            current: 3,
        })
    }
    fn card(&self, id: i64) -> Vec<String> {
        match id {
            4 => vec!["Bran Hlaalu".into(), "Breton Knight, level 3".into(), "Not yet played".into()],
            _ => vec!["Ysolde Hlaalu".into(), "Dark Elf Nightblade, level 7".into(), "Played".into()],
        }
    }
    fn play(&self, id: i64) -> Option<CardAct> {
        (id == 4).then(|| CardAct {
            label: "Play as Bran".into(),
            armed_label: "Yes, play as Bran".into(),
            arm_text: String::new(),
            why: None,
        })
    }
    fn mantle(&self, _id: i64) -> Option<CardAct> {
        None
    }
    fn house(&self) -> Option<HouseView> {
        None
    }
    fn hall(&self) -> Vec<HallRow> {
        vec![]
    }
    fn guide(&self) -> Vec<(String, String)> {
        vec![]
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "/home/user/wt2/reports".into());
    let tag = args.next().unwrap_or_else(|| "v1".into());
    let mut kit = shared::Kit::new()?;
    let (w, h) = (shared::W as f64, shared::H as f64);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    let mut market = MarketTab::default();
    // pick Iron Ingot: wallet, road title and line, search, family, tier, currency, head, then the row
    market.click(&Board, 90.0, 15.0 + 10.0 * 8.0 + 2.0);
    let mut q = Quads::new();
    market.draw(&mut q, &Board, w, h, &kit.f3);
    shots.push(("market", q));

    let mut seat = SeatTab::default();
    let mut q = Quads::new();
    seat.draw(&mut q, &Wayrest, w, h, &kit.f3);
    shots.push(("seat", q));

    let mut broker = BrokerWindow::default();
    broker.click(&Stall, 90.0, 15.0 + 2.0 * 10.0 + 2.0);
    let mut q = Quads::new();
    broker.draw(&mut q, &Stall, w, h, &kit.f3);
    shots.push(("broker", q));

    let mut stable = StablePage::default();
    let mut q = Quads::new();
    stable.draw(&mut q, &Yard, w, h, &kit.f3);
    shots.push(("stable", q));

    let mut family = FamilyWindow::default();
    family.selected = Some(4);
    let mut q = Quads::new();
    family.draw(&mut q, &House, w, h, &kit.f3);
    shots.push(("family", q));

    for (name, quads) in shots {
        kit.shoot(&format!("{dir}/social-{name}-{tag}.png"), &quads)?;
    }
    Ok(())
}
