//! The Oblivion Gate's world rules: the clearing a gate (and every arch, star and fissure beside it) keeps from World of
//! Daggerfall's rock (world/gate/gateClearance.js), and the boss's spoils thrown from his chest on the thrown torch's
//! flight (world/gate/gateSpew.js). The gate's model, its fire and its sounds are the drawing crates'.

pub mod clearance;
pub mod spew;

/// JS `String(n)` for a number: the shortest digits that read back as `n`, in an exponent past 1e21 or under 1e-6,
/// "NaN", "Infinity", and "0" for -0. The keys and the player text built from numbers read it.
pub fn js_num_str(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if n == 0.0 {
        return "0".into();
    }
    let a = n.abs();
    if !(1e-6..1e21).contains(&a) {
        // Rust writes "1.5e-7" and "1e21"; JS writes "1.5e-7" and "1e+21".
        let s = format!("{n:e}");
        return match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        };
    }
    format!("{n}")
}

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
