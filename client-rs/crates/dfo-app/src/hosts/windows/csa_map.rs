//! The position reading's map (src/scenes/csaMapHost.js): the Come Sail Away runtime's map overlay, a list of quads
//! (the Bay's travel map, the painting of Tamriel, the line) and shadowed text, read into draws. The pictures and the
//! drawing are the renderer's. The pictures and the draw list are dfo-rulesc's (`come_sail_away::map`
//! `travel_map_picture`, `tamriel_map_picture`, `map_overlay_draws`); the runtime that holds the reading up (its boat,
//! its markers) does not stand in the app, so nothing asks for the map yet.

use serde_json::Value;

pub const UNPORTED: &[(&str, &str)] = &[(
    "csaMap",
    "src/systems/comeSailAway/comeSailAway.js:mapOverlay, StartShowBoatPosition (the runtime's reading and markers)",
)];

/// One draw of the overlay. Colours are [r, g, b, a].
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    /// `tex` is "map", "tamriel" or "line"; `rect` is [x, y, w, h].
    Quad {
        tex: String,
        rect: [f64; 4],
        color: [f64; 4],
    },
    Text {
        text: String,
        at: [f64; 2],
        scale: f64,
        color: [f64; 4],
        shadow: [f64; 4],
        shadow_pos: [f64; 2],
    },
}

fn rgba(v: Option<&Value>) -> [f64; 4] {
    let c = |k| v.and_then(|v| v.get(k)).and_then(Value::as_f64).unwrap_or(0.0);
    [c("r"), c("g"), c("b"), c("a")]
}

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

#[derive(Default)]
pub struct CsaMap;

impl CsaMap {
    /// The overlay's list read into draws; a draw of no known kind is skipped.
    pub fn draws(list: &Value) -> Vec<Draw> {
        let rows = list.as_array().map(Vec::as_slice).unwrap_or_default();
        rows.iter()
            .filter_map(|d| match d.get("kind").and_then(Value::as_str) {
                Some("quad") => {
                    let r = d.get("rect").cloned().unwrap_or_default();
                    Some(Draw::Quad {
                        tex: d.get("tex").and_then(Value::as_str).unwrap_or("map").into(),
                        rect: [num(&r, "x"), num(&r, "y"), num(&r, "w"), num(&r, "h")],
                        color: rgba(d.get("color")),
                    })
                }
                Some("text") => {
                    let sp = d.get("shadowPos").and_then(Value::as_array);
                    let at = |i: usize| sp.and_then(|s| s.get(i)).and_then(Value::as_f64).unwrap_or(0.0);
                    Some(Draw::Text {
                        text: d.get("text").and_then(Value::as_str).unwrap_or_default().into(),
                        at: [num(d, "x"), num(d, "y")],
                        scale: num(d, "scale"),
                        color: rgba(d.get("color")),
                        shadow: rgba(d.get("shadow")),
                        shadow_pos: [at(0), at(1)],
                    })
                }
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quads_and_text_are_read() {
        let list = json!([
            { "kind": "quad", "tex": "line", "rect": { "x": 1, "y": 2, "w": 3, "h": 4 }, "color": { "r": 1, "a": 1 } },
            { "kind": "text", "text": "Sea", "x": 5, "y": 6, "scale": 2, "shadowPos": [1, 1] },
            { "kind": "other" }
        ]);
        let d = CsaMap::draws(&list);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0], Draw::Quad { tex: "line".into(), rect: [1.0, 2.0, 3.0, 4.0], color: [1.0, 0.0, 0.0, 1.0] });
        assert!(matches!(&d[1], Draw::Text { text, shadow_pos: [1.0, 1.0], .. } if text == "Sea"));
    }
}
