use dfo_ui_panes::classic::bank::*;

fn at(r: [f64; 4]) -> (f64, f64) {
    (BANK_PANEL[0] + r[0] + 1.0, BANK_PANEL[1] + r[1] + 1.0)
}

fn rect(b: BankButton) -> [f64; 4] {
    BUTTONS.iter().find(|(x, _)| *x == b).unwrap().1
}

#[test]
fn deposit_takes_digits_and_commits_the_amount() {
    let mut w = BankWindow::new(None);
    let v = BankView::default();
    let (x, y) = at(rect(BankButton::DepositGold));
    assert_eq!(w.click(&v, x, y), BankIntent::Click);
    assert_eq!(w.txn, Txn::DepositGold);
    let (x, y) = at(rect(BankButton::WithdrawGold));
    assert_eq!(w.click(&v, x, y), BankIntent::None, "every button is off while a field is open");
    for c in "12a3456789012".chars() {
        w.key_down("Digit", Some(c));
    }
    assert_eq!(w.value, "123456789", "digits only, nine at most");
    let (x, y) = at(EXIT_RECT);
    assert_eq!(w.click(&v, x, y), BankIntent::Click, "EXIT waits for the field");
    assert_eq!(w.key_down("KeyE", Some('e')), BankIntent::None);
    assert_eq!(w.key_down("Enter", None), BankIntent::Commit { txn: Txn::DepositGold, amount: 123456789 });
    assert_eq!(w.txn, Txn::None);
}

#[test]
fn zero_commits_nothing_and_repay_needs_a_loan() {
    let mut w = BankWindow::new(None);
    w.open_input(Txn::BorrowLoan);
    w.key_down("Digit0", Some('0'));
    assert_eq!(w.key_down("Enter", None), BankIntent::None);
    let (x, y) = at(rect(BankButton::LoanRepay));
    assert_eq!(w.click(&BankView::default(), x, y), BankIntent::None);
    let v = BankView { has_loan: true, ..BankView::default() };
    assert_eq!(w.click(&v, x, y), BankIntent::Click);
    let (x, y) = at(rect(BankButton::SellShip));
    w.open_input(Txn::None);
    assert_eq!(w.click(&v, x, y), BankIntent::Button(BankButton::SellShip));
}

#[test]
fn boxes_answer_and_waiting_boxes_hold() {
    let mut w = BankWindow::new(None);
    w.show_box(vec![], true, false);
    assert_eq!(w.key_down("KeyQ", None), BankIntent::None);
    assert_eq!(w.key_down("KeyN", None), BankIntent::Answer(false));
    w.show_box(vec![], true, false);
    assert_eq!(w.key_down("Escape", None), BankIntent::None, "Escape closes without the No");
    assert!(!w.has_box());
    w.show_box(vec![], false, true);
    w.key_down("Enter", None);
    assert!(w.has_box(), "the counting box stays until the caller answers");
    assert_eq!(w.key_down("Escape", None), BankIntent::None);
}
