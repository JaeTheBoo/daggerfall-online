//! The enhanced pack's felt temperature (src/ui/temperatureCard.js): the plaque on the doll, the card's "Wearing it" /
//! "Without it" row, and the sheet's breakdown rows. The readout, the breakdown and the felt temperatures are the
//! survival rules' (dfo-scenerules: packTemperature, temperatureWear, temperatureReadout); this file lays them out.

use crate::card::{Ink, Line};

/// `COMFORT`: no discomfort from -10 to +10 degrees.
pub const COMFORT_LOW: f64 = -10.0;
pub const COMFORT_HIGH: f64 = 10.0;

/// `discomfort`: degrees outside the comfortable band.
pub fn discomfort(felt: f64) -> f64 {
    0f64.max(COMFORT_LOW - felt).max(felt - COMFORT_HIGH)
}

/// `signedDegrees`: "+3°", "-12°", "0°".
pub fn signed_degrees(v: f64) -> String {
    let r = (v + 0.5).floor() as i64;
    if r > 0 {
        format!("+{r}\u{b0}")
    } else {
        format!("{r}\u{b0}")
    }
}

/// One line of the breakdown: what adds to the felt temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub label: String,
    pub value: f64,
    pub note: Option<String>,
}

/// `breakdownLines`.
pub fn breakdown_lines(rows: &[Part]) -> Vec<String> {
    rows.iter()
        .map(|r| match &r.note {
            Some(n) => format!("{} {} ({n})", r.label, signed_degrees(r.value)),
            None => format!("{} {}", r.label, signed_degrees(r.value)),
        })
        .collect()
}

/// The readout: its number ("+12°"), its word ("Warm") and which side of the band it is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Readout {
    pub text: String,
    pub label: String,
}

/// `temperaturePlaque`: "Felt +12°".
pub fn temperature_plaque(r: &Readout) -> Line {
    Line::pair("Felt", vec![(r.text.clone(), Ink::Title)])
}

/// `temperatureCompareBlock`: `label` is "Wearing it" or "Without it"; `before`/`after` the felt temperatures with
/// their readouts. None when the rounded temperature does not move.
pub fn temperature_compare_lines(label: &str, before: (f64, &Readout), after: (f64, &Readout)) -> Option<Vec<Line>> {
    let round = |v: f64| (v + 0.5).floor();
    let change = round(after.0) - round(before.0);
    if change == 0.0 {
        return None;
    }
    let (b, a) = (discomfort(before.0), discomfort(after.0));
    let ink = if a < b {
        Ink::Up
    } else if a > b {
        Ink::Down
    } else {
        Ink::Same
    };
    let v = format!("{} {} \u{2192} {} {}", before.1.text, before.1.label, after.1.text, after.1.label);
    Some(vec![
        Line::text("Temperature", Ink::Title),
        Line::pair(label, vec![(v, Ink::Plain), (signed_degrees(change), ink)]),
    ])
}

/// `temperatureStatRows`: the breakdown and its sum, as `(key, value)` rows for the sheet.
pub fn temperature_stat_rows(rows: &[Part], r: &Readout) -> Vec<(String, String)> {
    if rows.is_empty() {
        return vec![];
    }
    let mut out: Vec<(String, String)> = rows
        .iter()
        .map(|x| {
            let note = x.note.as_ref().map(|n| format!(" ({n})")).unwrap_or_default();
            (x.label.clone(), format!("{}{note}", signed_degrees(x.value)))
        })
        .collect();
    out.push((format!("= Felt ({})", r.label.to_lowercase()), r.text.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmer_in_the_cold_is_better() {
        assert_eq!(discomfort(-25.0), 15.0);
        assert_eq!(discomfort(5.0), 0.0);
        let cold = Readout { text: "-25\u{b0}".into(), label: "Freezing".into() };
        let less = Readout { text: "-12\u{b0}".into(), label: "Cold".into() };
        let l = temperature_compare_lines("Wearing it", (-25.0, &cold), (-12.0, &less)).unwrap();
        assert_eq!(l[1].spans[1], ("+13\u{b0}".into(), Ink::Up));
        assert!(temperature_compare_lines("Wearing it", (3.2, &cold), (2.6, &cold)).is_none());
        let p = [Part { label: "Air".into(), value: -4.0, note: Some("night".into()) }];
        assert_eq!(breakdown_lines(&p), ["Air -4\u{b0} (night)"]);
    }
}
