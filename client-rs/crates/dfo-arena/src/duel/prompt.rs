//! The challenge strip's rules (not its layout): which ask it stands for and what it says. Ported from
//! `src/ui/duelPrompt.js` (`duelPromptSub` and `createDuelPrompt`'s paint).
use super::session::{AskRow, DUEL_ASK_TTL_MS};

/// `duelPromptSub`: the seconds left to answer, whole and never below one.
pub fn duel_prompt_sub(ms_left: f64) -> String {
    let ms = if ms_left.is_finite() { ms_left } else { 0.0 };
    let s = (ms / 1000.0).ceil().max(1.0);
    format!("Answer within {}s", super::js::int_string(s))
}

/// The default line of an ask (`line`): "<who> challenges you to a duel".
pub fn duel_prompt_line(who: &str) -> String {
    format!("{who} challenges you to a duel")
}

/// What the strip shows: the peer it stands for, its line and its countdown.
#[derive(Clone, Debug, PartialEq)]
pub struct PromptView {
    /// The asker.
    pub peer: String,
    /// The first line.
    pub line: String,
    /// The second line.
    pub sub: String,
}

/// The strip's paint: the newest ask (`asks` newest first), named by `name` ("Someone" for none or an empty one),
/// counted down from `ttl_ms` (DUEL_ASK_TTL_MS for a duel's); None when no ask stands - the strip goes.
pub fn duel_prompt_view(
    asks: &[AskRow],
    name: impl Fn(&str) -> Option<String>,
    now: f64,
    ttl_ms: Option<f64>,
    line: impl Fn(&str, &str) -> String,
) -> Option<PromptView> {
    let top = asks.first()?;
    let who = name(&top.peer).filter(|n| !n.is_empty()).unwrap_or_else(|| "Someone".into());
    Some(PromptView {
        peer: top.peer.clone(),
        line: line(&top.peer, &who),
        sub: duel_prompt_sub(ttl_ms.unwrap_or(DUEL_ASK_TTL_MS) - (now - top.at)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view() {
        let asks = [AskRow { peer: "p1".into(), at: 1000.0 }, AskRow { peer: "p2".into(), at: 500.0 }];
        let v = duel_prompt_view(&asks, |_| Some(String::new()), 2500.0, None, |_, w| duel_prompt_line(w)).unwrap();
        assert_eq!(v.peer, "p1");
        assert_eq!(v.line, "Someone challenges you to a duel");
        assert_eq!(v.sub, "Answer within 29s");
        assert!(duel_prompt_view(&[], |_| None, 0.0, None, |_, w| duel_prompt_line(w)).is_none());
    }
}
