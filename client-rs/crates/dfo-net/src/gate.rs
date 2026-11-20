//! `wire.js` tokenGate: a token bucket - `rate` tokens a second, `cap` deep - that the client runs on its own frames
//! out (the relay's own law, run first) and on the frames coming in.

/// A bucket as the JS keeps it: tokens left, and when it was last read (ms).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bucket {
    /// Tokens in the bucket, a fraction included.
    pub tokens: f64,
    /// When it was last read, on the session's clock (ms).
    pub at: f64,
}

/// The gate's answer: the bucket after the ask, and whether a token was spent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gated {
    /// The bucket to keep: spent only when `pass`, but always read at `now`.
    pub bucket: Bucket,
    /// Whether the frame may go.
    pub pass: bool,
}

/// `tokenGate(bucket, nowMs, rate, cap)`.
pub fn token_gate(bucket: Option<Bucket>, now: f64, rate: f64, cap: f64) -> Gated {
    let b = bucket.unwrap_or(Bucket {
        tokens: cap,
        at: now,
    });
    let refill = ((now - b.at) / 1000.0) * rate;
    let tokens = cap.min(b.tokens + refill.max(0.0));
    if tokens < 1.0 {
        return Gated {
            bucket: Bucket { tokens, at: now },
            pass: false,
        };
    }
    Gated {
        bucket: Bucket {
            tokens: tokens - 1.0,
            at: now,
        },
        pass: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_spends_the_bucket_then_refills() {
        let mut b = None;
        for _ in 0..2 {
            let g = token_gate(b, 0.0, 2.0, 2.0);
            assert!(g.pass);
            b = Some(g.bucket);
        }
        assert!(!token_gate(b, 0.0, 2.0, 2.0).pass);
        assert!(token_gate(b, 500.0, 2.0, 2.0).pass);
    }
}
