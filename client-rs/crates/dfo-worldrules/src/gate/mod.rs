//! The Oblivion Gate's world rules: the clearing a gate (and every arch, star and fissure beside it) keeps from World of
//! Daggerfall's rock (src/world/gate/gateClearance.js), and the boss's spoils thrown from his chest on the thrown torch's
//! flight (src/world/gate/gateSpew.js). The gate's model, its fire and its sounds are the drawing crates'.

pub mod clearance;
pub mod spew;

/// JS `String(n)` for a number: the one in [`crate::js`], under the name the gate's ports call it by.
pub use crate::js::num_text as js_num_str;

/// `Number.isSafeInteger`.
pub fn is_safe_integer(n: f64) -> bool {
    n.is_finite() && n.trunc() == n && n.abs() <= 9_007_199_254_740_991.0
}

#[cfg(test)]
mod tests {
    use super::js_num_str;

    #[test]
    fn numbers_read_as_js() {
        assert_eq!(js_num_str(1e21), "1e+21");
        assert_eq!(js_num_str(1.5e-7), "1.5e-7");
        assert_eq!(js_num_str(0.000001), "0.000001");
        assert_eq!(js_num_str(-0.0), "0");
        assert_eq!(js_num_str(12.5), "12.5");
        assert_eq!(js_num_str(-3.0), "-3");
    }
}
