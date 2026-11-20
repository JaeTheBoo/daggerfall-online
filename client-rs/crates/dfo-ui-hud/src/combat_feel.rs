//! The combat feel readout, ported from `src/ui/combatFeelReadout.js`: a developer's box at the top-left that says,
//! once a second, how a fight feels online (round trips, blows, shots, takes, fixes). It reads the snapshot of
//! `dfo_combat::feel::CombatFeel::snapshot`, a JSON value as the JS's.

use dfo_ui::text::Font;
use dfo_ui::Quads;
use serde_json::Value;

use crate::kit::{fill, rgb, text, text_w};

/// How often the readout is redrawn.
pub const READOUT_EVERY_MS: f64 = 1000.0;

fn shown(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v >= 10.0 => format!("{}", v.round()),
        // JS toFixed rounds an exact half up; Rust's formatter rounds it to even
        Some(v) if v >= 1.0 => format!("{:.1}", (v * 10.0).round() / 10.0),
        Some(v) => format!("{:.2}", (v * 100.0).round() / 100.0),
    }
}

fn spread(m: &Value) -> String {
    if m["n"].as_f64().unwrap_or(0.0) == 0.0 {
        return "-".into();
    }
    format!("{}/{}/{}", shown(m["p50"].as_f64()), shown(m["p95"].as_f64()), shown(m["p99"].as_f64()))
}

/// `combatFeelText`: the readout's lines for a snapshot.
pub fn combat_feel_text(snap: &Value) -> String {
    let m = &snap["measures"];
    let c = &snap["counts"];
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    [
        format!(
            "combat {} s, {}{}",
            n(&snap["windowS"]),
            if snap["served"].as_bool().unwrap_or(false) { "server" } else { "room host" },
            if snap["fighting"].as_bool().unwrap_or(false) { ", fighting" } else { "" }
        ),
        format!("round trip {} ms", spread(&m["roundTrip"])),
        format!("blow {} ms ({}, {} unanswered)", spread(&m["blow"]), n(&m["blow"]["n"]), n(&c["unanswered"])),
        format!("shot {}  cast {} ms", spread(&m["shot"]), spread(&m["cast"])),
        format!("take {} ms ({}, {} refused)", spread(&m["take"]), n(&m["take"]["n"]), n(&c["takesRefused"])),
        format!("foe blow {} ms ({})", spread(&m["foeBlow"]), n(&m["foeBlow"]["n"])),
        format!("foes every {} ms", spread(&m["foeGap"])),
        format!("snap {} m ({} far)", spread(&m["snap"]), n(&c["snapsFar"])),
        format!(
            "fixes {} ({}/min, {} m)  cuts {}",
            n(&c["fixes"]),
            n(&c["fixesPerMinute"]),
            spread(&m["fix"]),
            n(&c["cuts"])
        ),
        format!("frame {} ms, 1% {} ms", shown(m["frame"]["p50"].as_f64()), shown(m["frame"]["p99"].as_f64())),
    ]
    .join("\n")
}

/// Draws the readout's `lines` at the top-left (8 px in, 12 px rows, a dim plate).
pub fn draw_combat_feel(out: &mut Quads, font: &Font, lines: &str) {
    let rows: Vec<&str> = lines.lines().collect();
    let w = rows.iter().map(|l| text_w(font, l, 12.0)).fold(0.0, f64::max) + 16.0;
    fill(out, [8.0, 8.0, w, rows.len() as f64 * 15.6 + 8.0], [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.65]);
    for (i, l) in rows.iter().enumerate() {
        text(out, font, l, 16.0, 12.0 + i as f64 * 15.6, 12.0, rgb(0xe9e4d9, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_snapshot_reads_as_lines() {
        let one = json!({ "n": 3, "p50": 42.4, "p95": 7.25, "p99": 0.5 });
        let none = json!({ "n": 0, "p50": null, "p95": null, "p99": null });
        let snap = json!({ "windowS": 60, "served": true, "fighting": false,
            "measures": { "roundTrip": one, "blow": none, "frame": { "n": 1, "p50": 16.7, "p99": 33.4 } },
            "counts": { "unanswered": 0, "fixes": 2, "fixesPerMinute": 0.5, "cuts": 1 } });
        let t = combat_feel_text(&snap);
        assert!(t.starts_with("combat 60 s, server\nround trip 42/7.3/0.50 ms\nblow - ms (0, 0 unanswered)"), "{t}");
        assert!(t.ends_with("frame 17 ms, 1% 33 ms"), "{t}");
    }
}
