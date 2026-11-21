//! The work tab's words for a sale's pay and a walled writ: src/ui/workTab.js `paidText`, `writWalledText`.

use dfo_economy::js::locale_en;
use dfo_economy::market::marks_text;

/// `paidText(pay, tax)`: "114 silver struck to your account (6 silver tax taken)".
pub fn paid_text(pay: f64, tax: f64) -> String {
    if tax > 0.0 {
        format!("{} struck to your account ({} tax taken)", marks_text(pay), marks_text(tax))
    } else {
        format!("{} struck to your account", marks_text(pay))
    }
}

/// `writWalledText(n, material)`: the units held that no writ may spend.
pub fn writ_walled_text(n: f64, material: &str) -> String {
    format!(
        "{} {material} you hold can't fill a writ. Only what you gathered or bought with silver counts.",
        locale_en(n)
    )
}
