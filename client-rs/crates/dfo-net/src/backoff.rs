//! `net/backoff.js`: how a tab asks again - a wait jittered to anywhere in [ms/2, 3ms/2).

/// The answers worth asking again within one press: the network, and the service's own fault.
pub const ASK_AGAIN_NOW: [&str; 2] = ["offline", "server"];

/// `jittered(ms, rand)`: `ms`, jittered to anywhere in [ms/2, 3ms/2), rounded as `Math.round` rounds.
pub fn jittered(ms: f64, rand: f64) -> f64 {
    js_round(ms * (0.5 + rand)).max(0.0)
}

/// `Math.round`: halves go up.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_spans_half_to_one_and_a_half() {
        assert_eq!(jittered(1000.0, 0.0), 500.0);
        assert_eq!(jittered(1000.0, 0.999), 1499.0);
        assert_eq!(js_round(-2.5), -2.0);
    }
}
