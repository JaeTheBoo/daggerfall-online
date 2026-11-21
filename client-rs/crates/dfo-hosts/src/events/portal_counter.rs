//! The Portal Stone's counter (src/scenes/portalCounter.js), its input side: the count's field and the step a keeper's
//! Portal Stone row raises. The sale (src/systems/portalStone.js buyPortalStones, src/systems/portalAsk.js) and its words stay with the
//! rules; the window is the app's service flow.

/// src/systems/item/itemTransfer.js SPLIT_INPUT_MAX: the field holds this many characters.
pub const SPLIT_INPUT_MAX: usize = 8;

/// portalCountField: numeric, seeded with one (never the most), labelled with the most (howManyItems).
#[derive(Clone, Debug, PartialEq)]
pub struct CountField {
    pub numeric: bool,
    pub max_characters: usize,
    pub initial: &'static str,
    pub label: String,
}
pub fn portal_count_field(max: u32) -> CountField {
    CountField {
        numeric: true,
        max_characters: SPLIT_INPUT_MAX,
        initial: "1",
        label: format!("Pick how many items (max {max})?"),
    }
}

/// parseSplitAmount: int.TryParse's surface (white space round, one sign, digits), then 1..=max; else None.
pub fn parse_count(text: &str, max: u32) -> Option<u32> {
    let n: i64 = text.trim().parse().ok()?;
    (1..=i64::from(max)).contains(&n).then_some(n as u32)
}

/// The row's press: why not at once, the one stone's offer, or the count's question.
#[derive(Clone, Debug, PartialEq)]
pub enum CounterStep {
    Refuse,
    Offer(u32),
    Count(CountField),
}
pub fn counter_step(max: u32) -> CounterStep {
    match max {
        0 => CounterStep::Refuse,
        1 => CounterStep::Offer(1),
        m => CounterStep::Count(portal_count_field(m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_matches_the_js() {
        assert_eq!(parse_count(" +3 ", 5), Some(3));
        assert_eq!([parse_count("0", 5), parse_count("6", 5), parse_count("3x", 5), parse_count("", 5)], [None; 4]);
        assert_eq!(counter_step(0), CounterStep::Refuse);
        assert_eq!(counter_step(1), CounterStep::Offer(1));
        let CounterStep::Count(f) = counter_step(9) else { panic!() };
        assert_eq!((f.initial, f.label.as_str()), ("1", "Pick how many items (max 9)?"));
    }
}
