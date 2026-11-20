//! A house offered at its own door (`src/ui/homeTransferWindow.js`): the owner's questions, one game window each -
//! who receives it (an account name), for how much (0 is a gift), whether the furnishings and then the goods stay,
//! and the offer said back to confirm; an offer already out can be withdrawn. The account named answers its own
//! door: accept (at the price) or decline.
//!
//! The steps are drawn with the game's own windows (dfo-ui's `ChoiceWindow` and the field box); this module says
//! which window stands and what each answer leads to. The service keeps the gold, the goods and the owner: an act goes
//! out as a [`TransferRequest`]. Whether the wallet holds the price, and the gold held back while the realm answers
//! (`walletReserve`), are the host's.
use dfo_intent::UiAsk;
use dfo_ui::talk::ChoiceOption;

/// The service's most (`PRICE_MAX`).
pub const PRICE_MAX: u64 = 100_000_000;

/// An offer as the house's view carries it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offer {
    pub id: String,
    pub price: u64,
    pub keep_decor: bool,
    pub keep_items: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    OfferOut(String),
    Name,
    Price(String),
    Keep(String, u64),
    Goods(String, u64),
    Confirm { to: String, price: u64, keep_decor: bool, keep_items: bool },
    Answer { offer: Offer, accept: bool },
}

/// What the host shows for a step.
#[derive(Debug, Clone, PartialEq)]
pub enum Shown {
    Choice { lines: Vec<String>, options: Vec<ChoiceOption> },
    Field { lines: Vec<String>, label: String, numeric: bool, max: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransferRequest {
    Offer { map_id: i64, building: i64, to: String, price: u64, keep_decor: bool, keep_items: bool },
    Cancel { map_id: i64, building: i64, id: String },
    Accept { map_id: i64, building: i64, id: String, price: u64 },
    Decline { map_id: i64, building: i64, id: String },
}

impl TransferRequest {
    pub fn ask(&self) -> UiAsk {
        let at = |m: &i64, b: &i64| vec![m.to_string(), b.to_string()];
        let (verb, args) = match self {
            TransferRequest::Offer { map_id, building, to, price, keep_decor, keep_items } => (
                "offer",
                [
                    at(map_id, building),
                    vec![to.clone(), price.to_string(), keep_decor.to_string(), keep_items.to_string()],
                ]
                .concat(),
            ),
            TransferRequest::Cancel { map_id, building, id } => {
                ("cancel", [at(map_id, building), vec![id.clone()]].concat())
            }
            TransferRequest::Accept { map_id, building, id, price } => {
                ("accept", [at(map_id, building), vec![id.clone(), price.to_string()]].concat())
            }
            TransferRequest::Decline { map_id, building, id } => {
                ("decline", [at(map_id, building), vec![id.clone()]].concat())
            }
        };
        UiAsk { screen: "homeTransfer".into(), verb: verb.into(), args }
    }
}

/// The questions at one door. `step` is None once the chain is over (an act sent, or Escape).
#[derive(Debug, Clone, PartialEq)]
pub struct HomeTransfer {
    pub map_id: i64,
    pub building: i64,
    pub step: Option<Step>,
    /// A word for the host's line (a name that is not one), taken once.
    pub said: Option<&'static str>,
}

fn opt(code: &str, label: &str) -> ChoiceOption {
    ChoiceOption { code: code.into(), label: label.into() }
}

/// `NAME_RE`: 3 to 16 letters and digits.
pub fn name_ok(s: &str) -> bool {
    (3..=16).contains(&s.chars().count()) && s.chars().all(|c| c.is_ascii_alphanumeric())
}

impl HomeTransfer {
    /// The owner's door: the questions, or (`giving`, an offer's id) the offer already out.
    pub fn open(map_id: i64, building: i64, giving: Option<String>) -> HomeTransfer {
        let step = Some(giving.map_or(Step::Name, Step::OfferOut));
        HomeTransfer { map_id, building, step, said: None }
    }

    /// The account named on the offer: accept it, or decline it.
    pub fn answer(map_id: i64, building: i64, offer: Offer, accept: bool) -> HomeTransfer {
        HomeTransfer { map_id, building, step: Some(Step::Answer { offer, accept }), said: None }
    }

    pub fn shown(&self) -> Option<Shown> {
        let esc = |l: &str| opt("Escape", l);
        let choice = |line: String, options: Vec<ChoiceOption>| Shown::Choice { lines: vec![line], options };
        Some(match self.step.as_ref()? {
            Step::OfferOut(_) => choice(
                "An offer for this house is already out.".into(),
                vec![opt("KeyW", "W - withdraw the offer"), esc("Esc - leave it")],
            ),
            Step::Name => Shown::Field {
                lines: vec!["Transfer this house".into()],
                label: "To account: ".into(),
                numeric: false,
                max: 16,
            },
            Step::Price(to) => Shown::Field {
                lines: vec![format!("Offer the house to {to}.")],
                label: "Price in gold (0 is a gift): ".into(),
                numeric: true,
                max: 9,
            },
            Step::Keep(..) => choice(
                "Leave the furnishings with the house?".into(),
                vec![opt("KeyY", "Y - leave them"), opt("KeyN", "N - take them back"), esc("Esc - cancel")],
            ),
            Step::Goods(..) => choice(
                "Leave the goods in its chests and stalls?".into(),
                vec![opt("KeyY", "Y - leave the goods"), opt("KeyN", "N - keep the goods"), esc("Esc - cancel")],
            ),
            Step::Confirm { to, price, keep_decor, keep_items } => {
                let kept = format!(
                    "{}{}",
                    if *keep_decor { "furnishings stay" } else { "furnishings return" },
                    if *keep_items { ", goods stay" } else { "" }
                );
                choice(
                    format!("Offer this house to {to} for {price} gold. {kept}."),
                    vec![opt("KeyY", "Y - offer it"), esc("Esc - cancel")],
                )
            }
            Step::Answer { offer, accept } => {
                let kept = format!(
                    "{}{}",
                    if offer.keep_decor { "The furnishings stay." } else { "The furnishings do not stay." },
                    if offer.keep_items { " The goods stay." } else { "" }
                );
                let line = match (accept, offer.price) {
                    (false, _) => "Decline this house?".to_string(),
                    (true, 0) => format!("Take this house? {kept}"),
                    (true, p) => format!("Take this house for {p} gold? {kept}"),
                };
                let yes = if *accept { "Y - accept" } else { "Y - decline" };
                choice(line, vec![opt("KeyY", yes), esc("Esc - not now")])
            }
        })
    }

    /// A choice window's pick (its option's code).
    pub fn choose(&mut self, code: &str) -> Option<TransferRequest> {
        let (m, b) = (self.map_id, self.building);
        let step = self.step.take()?;
        if code == "Escape" {
            return None;
        }
        match (step, code) {
            (Step::OfferOut(id), "KeyW") => Some(TransferRequest::Cancel { map_id: m, building: b, id }),
            (Step::Keep(to, price), "KeyY") => {
                self.step = Some(Step::Goods(to, price));
                None
            }
            (Step::Keep(to, price), "KeyN") => {
                self.step = Some(Step::Confirm { to, price, keep_decor: false, keep_items: false });
                None
            }
            (Step::Goods(to, price), "KeyY" | "KeyN") => {
                self.step = Some(Step::Confirm { to, price, keep_decor: true, keep_items: code == "KeyY" });
                None
            }
            (Step::Confirm { to, price, keep_decor, keep_items }, "KeyY") => {
                Some(TransferRequest::Offer { map_id: m, building: b, to, price, keep_decor, keep_items })
            }
            (Step::Answer { offer, accept: true }, "KeyY") => {
                Some(TransferRequest::Accept { map_id: m, building: b, id: offer.id, price: offer.price })
            }
            (Step::Answer { offer, accept: false }, "KeyY") => {
                Some(TransferRequest::Decline { map_id: m, building: b, id: offer.id })
            }
            (s, _) => {
                self.step = Some(s);
                None
            }
        }
    }

    /// A field's entry: the name (asked again, with a word, when it is not one) or the price (clamped to the
    /// service's range).
    pub fn submit(&mut self, raw: &str) {
        match self.step.take() {
            Some(Step::Name) => {
                let to = raw.trim();
                if name_ok(to) {
                    self.step = Some(Step::Price(to.to_string()));
                } else {
                    self.said = Some("That is not an account name.");
                    self.step = Some(Step::Name);
                }
            }
            Some(Step::Price(to)) => {
                let price = raw.trim().parse::<u64>().unwrap_or(0).min(PRICE_MAX);
                self.step = Some(Step::Keep(to, price));
            }
            s => self.step = s,
        }
    }

    /// A field cancelled, or the window closed: the chain ends.
    pub fn cancel(&mut self) {
        self.step = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owners_questions_and_the_answer() {
        let mut h = HomeTransfer::open(7, 42, None);
        assert!(matches!(h.shown(), Some(Shown::Field { max: 16, .. })));
        h.submit("no!");
        assert_eq!(h.said, Some("That is not an account name."));
        assert_eq!(h.step, Some(Step::Name));
        h.submit(" Aldric ");
        h.submit("999999999999");
        assert_eq!(h.step, Some(Step::Keep("Aldric".into(), PRICE_MAX)));
        assert_eq!(h.choose("KeyY"), None);
        assert_eq!(h.choose("KeyN"), None);
        let Some(Shown::Choice { lines, .. }) = h.shown() else { panic!("confirm") };
        assert_eq!(lines[0], "Offer this house to Aldric for 100000000 gold. furnishings stay.");
        let r = h.choose("KeyY").expect("offer");
        assert_eq!(r.ask().args, ["7", "42", "Aldric", "100000000", "true", "false"]);
        assert_eq!(h.step, None);
        let mut out = HomeTransfer::open(7, 42, Some("o1".into()));
        assert_eq!(out.choose("KeyW"), Some(TransferRequest::Cancel { map_id: 7, building: 42, id: "o1".into() }));
        let offer = Offer { id: "o2".into(), price: 500, keep_decor: true, keep_items: true };
        let a = HomeTransfer::answer(7, 42, offer, true);
        let Some(Shown::Choice { lines, .. }) = a.shown() else { panic!("answer") };
        assert_eq!(lines[0], "Take this house for 500 gold? The furnishings stay. The goods stay.");
        let mut esc = HomeTransfer::open(7, 42, None);
        esc.submit("Mara");
        esc.submit("0");
        assert_eq!(esc.choose("Escape"), None);
        assert_eq!(esc.step, None);
    }
}
