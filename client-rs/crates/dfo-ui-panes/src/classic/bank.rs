//! `src/ui/bankWindow.js`: the classic banking window (DFU's DaggerfallBankingWindow) over BANK00I0.IMG. The window
//! draws the four labels the caller hands it, takes an amount for the four transactions that need one, and answers a
//! message box. Every decision (refusals, prices, the ledger, the server's ask) is the caller's: a press comes back as
//! a [`BankIntent`] and the caller shows any answer through [`BankWindow::show_box`].

use dfo_ui::hud::Art;
use dfo_ui::msgbox::{layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use dfo_ui::native::{draw_backdrop, draw_img, native_metrics, SCREEN_DIM};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use super::mouse::prompt;
use super::popup::Pen;

pub const BANK_IMG: &str = "BANK00I0.IMG";
pub const BANK_PANEL: [f64; 4] = [48.0, 10.0, 225.0, 181.0];
pub const AMOUNT_MAX_CHARS: usize = 9;

/// Panel-relative label corners: account, inventory, loan due, loan due by.
pub const BANK_LABELS: [[f64; 2]; 4] = [[150.0, 14.0], [156.0, 24.0], [96.0, 34.0], [71.0, 44.0]];
pub const INPUT_RECT: [f64; 4] = [113.0, 146.0, 103.0, 12.0];
pub const EXIT_RECT: [f64; 4] = [92.0, 159.0, 40.0, 19.0];
/// The silver sale's row (bankWindow.js `sellMarks`, the port's own): drawn under the ship buttons, right of EXIT.
pub const MARKS_RECT: [f64; 4] = [140.0, 164.0, 77.0, 8.0];

/// The ten buttons, in the JS's hit order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankButton {
    DepositGold,
    WithdrawGold,
    WithdrawLetter,
    LoanRepay,
    DepositLetters,
    LoanBorrow,
    BuyHouse,
    SellHouse,
    BuyShip,
    SellShip,
}

pub const BUTTONS: [(BankButton, [f64; 4]); 10] = [
    (BankButton::DepositGold, [120.0, 58.0, 45.0, 8.0]),
    (BankButton::WithdrawGold, [172.0, 58.0, 45.0, 8.0]),
    (BankButton::WithdrawLetter, [172.0, 76.0, 45.0, 8.0]),
    (BankButton::LoanRepay, [120.0, 94.0, 45.0, 8.0]),
    (BankButton::DepositLetters, [120.0, 76.0, 45.0, 8.0]),
    (BankButton::LoanBorrow, [172.0, 94.0, 45.0, 8.0]),
    (BankButton::BuyHouse, [120.0, 112.0, 45.0, 8.0]),
    (BankButton::SellHouse, [172.0, 112.0, 45.0, 8.0]),
    (BankButton::BuyShip, [120.0, 130.0, 45.0, 8.0]),
    (BankButton::SellShip, [172.0, 130.0, 45.0, 8.0]),
];

/// The transaction waiting for an amount (DFU's TransactionType, less the kinds that take none).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Txn {
    #[default]
    None,
    DepositGold,
    WithdrawGold,
    WithdrawLetter,
    RepayLoan,
    BorrowLoan,
    /// The port's own silver sale (bankWindow.js MARKS_ENTRY).
    SellMarks,
}

/// What the caller's ledger reads: the label faces, and whether a loan stands to repay.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BankView {
    pub account: String,
    pub inventory: String,
    pub loan_due: String,
    pub loan_by: String,
    pub has_loan: bool,
    /// The silver sale's row: its words and whether it may be pressed (bankWindow.js enabled('sellMarks')); None
    /// where the Marks service is not read.
    pub marks: Option<(String, bool)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BankIntent {
    None,
    /// ButtonClick: an amount field opened, or EXIT with a field open.
    Click,
    /// ButtonClick, then the caller runs the button's decision (and may call [`BankWindow::open_input`] for a loan).
    Button(BankButton),
    /// Enter on a whole amount of at least 1: run the transaction (empty or zero does nothing at all).
    Commit {
        txn: Txn,
        amount: u32,
    },
    /// Yes or No on a Yes/No box.
    Answer(bool),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
struct BankBox {
    rows: Vec<BoxRow>,
    yes_no: bool,
    waiting: bool,
}

#[derive(Default)]
pub struct BankWindow {
    pub art: Option<Art>,
    pub txn: Txn,
    /// The typed amount.
    pub value: String,
    boxed: Option<BankBox>,
    layout: Option<BoxLayout>,
}

fn in_panel(r: [f64; 4], x: f64, y: f64) -> bool {
    let (rx, ry) = (r[0] + BANK_PANEL[0], r[1] + BANK_PANEL[1]);
    x >= rx && y >= ry && x < rx + r[2] && y < ry + r[3]
}

impl BankWindow {
    pub fn new(art: Option<Art>) -> Self {
        BankWindow { art, ..Default::default() }
    }

    /// A message box: `yes_no` gives it Yes and No, `waiting` holds it until the caller replaces it (the server's
    /// answer is on its way).
    pub fn show_box(&mut self, rows: Vec<BoxRow>, yes_no: bool, waiting: bool) {
        self.boxed = Some(BankBox { rows, yes_no, waiting });
    }

    pub fn clear_box(&mut self) {
        self.boxed = None;
    }

    pub fn has_box(&self) -> bool {
        self.boxed.is_some()
    }

    /// `toggleTransactionInput`: a live transaction never switches straight to another.
    pub fn open_input(&mut self, next: Txn) {
        let cur = self.txn;
        if cur != next && (cur == Txn::None || next == Txn::None) {
            self.txn = next;
        }
        self.value.clear();
    }

    /// `enabled`: nothing while a field is open, and repay only with a loan.
    pub fn enabled(&self, b: BankButton, v: &BankView) -> bool {
        self.txn == Txn::None && (b != BankButton::LoanRepay || v.has_loan)
    }

    fn dismiss(&mut self, answer: Option<bool>) -> BankIntent {
        let Some(b) = &self.boxed else { return BankIntent::None };
        if b.waiting {
            return BankIntent::None;
        }
        let yes_no = b.yes_no;
        self.boxed = None;
        match answer {
            Some(a) if yes_no => BankIntent::Answer(a),
            _ => BankIntent::None,
        }
    }

    fn commit(&mut self) -> BankIntent {
        let txn = self.txn;
        let amount = self.value.parse::<u32>().ok().filter(|n| *n >= 1);
        self.open_input(Txn::None);
        match amount {
            Some(amount) => BankIntent::Commit { txn, amount },
            None => BankIntent::None,
        }
    }

    /// A key's down edge; `ch` is the typed character.
    pub fn key_down(&mut self, code: &str, ch: Option<char>) -> BankIntent {
        if let Some(b) = &self.boxed {
            if !b.yes_no {
                return self.dismiss(None);
            }
            return match code {
                "KeyY" => self.dismiss(Some(true)),
                "KeyN" => self.dismiss(Some(false)),
                // a close, never the No that offers the next house
                "Escape" => self.dismiss(None),
                _ => BankIntent::None,
            };
        }
        if code == "Enter" {
            return if self.txn != Txn::None { self.commit() } else { BankIntent::None };
        }
        if code == "Escape" || (code == "KeyE" && self.txn == Txn::None) {
            return BankIntent::Close;
        }
        if self.txn != Txn::None {
            if code == "Backspace" {
                self.value.pop();
            } else if let Some(c) = ch.filter(|c| c.is_ascii_digit() && self.value.len() < AMOUNT_MAX_CHARS) {
                self.value.push(c);
            }
        }
        BankIntent::None
    }

    pub fn click(&mut self, v: &BankView, vx: f64, vy: f64) -> BankIntent {
        if let Some(b) = &self.boxed {
            if !b.yes_no {
                return self.dismiss(None);
            }
            return match self.layout.as_ref().and_then(|l| message_box_hit(l, vx, vy)) {
                Some(MbButton::Yes) => self.dismiss(Some(true)),
                Some(MbButton::No) => self.dismiss(Some(false)),
                _ => BankIntent::None,
            };
        }
        if in_panel(EXIT_RECT, vx, vy) {
            return if self.txn == Txn::None { BankIntent::Close } else { BankIntent::Click };
        }
        if in_panel(MARKS_RECT, vx, vy) {
            // bankWindow.js _button('sellMarks'): the amount field, when the service may sell
            if self.txn == Txn::None && v.marks.as_ref().is_some_and(|m| m.1) {
                self.open_input(Txn::SellMarks);
                return BankIntent::Click;
            }
            return BankIntent::None;
        }
        let Some((b, _)) = BUTTONS.iter().find(|(_, r)| in_panel(*r, vx, vy)) else { return BankIntent::None };
        if !self.enabled(*b, v) {
            return BankIntent::None;
        }
        let opens = match b {
            BankButton::DepositGold => Txn::DepositGold,
            BankButton::WithdrawGold => Txn::WithdrawGold,
            BankButton::WithdrawLetter => Txn::WithdrawLetter,
            BankButton::LoanRepay => Txn::RepayLoan,
            _ => return BankIntent::Button(*b),
        };
        self.open_input(opens);
        BankIntent::Click
    }

    pub fn draw(&mut self, out: &mut Quads, width: f64, height: f64, font: &Font, v: &BankView, boxes: &MsgBoxArt) {
        let Some(art) = self.art else { return };
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        let [px, py, ..] = BANK_PANEL;
        draw_img(out, art, m, px, py);
        let faces = [&v.account, &v.inventory, &v.loan_due, &v.loan_by];
        for (t, [x, y]) in faces.into_iter().zip(BANK_LABELS) {
            shadow_text(out, font, t, m, px + x, py + y, Label::default());
        }
        if let Some((t, _)) = &v.marks {
            shadow_text(out, font, t, m, px + MARKS_RECT[0], py + MARKS_RECT[1], Label::default());
        }
        if self.txn != Txn::None {
            let text = format!("{}_", self.value);
            shadow_text(out, font, &text, m, px + INPUT_RECT[0] + 2.0, py + INPUT_RECT[1] + 2.0, Label::default());
        }
        self.layout = self.boxed.as_ref().map(|b| {
            let buttons: &[MbButton] = if b.yes_no { &[MbButton::Yes, MbButton::No] } else { &[] };
            let l = layout_message_box(font, b.rows.clone(), buttons);
            prompt(out, boxes, &Pen { m, font }, &l);
            l
        });
    }
}
