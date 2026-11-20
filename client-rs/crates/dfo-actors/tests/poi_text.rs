//! Holds `dfo_actors::poi::text` to the JS POI sentences: replays every case `conformance/actors/poi_text.mjs`
//! recorded and compares each sentence character for character.

mod common;

use common::{load, n};
use dfo_actors::poi::text;

#[test]
fn sentences_match_js() {
    let cases = load("poi_text");
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (i, c) in cases.iter().enumerate() {
        let (f, a) = (c["f"].as_str().unwrap(), &c["a"]);
        let want = c["r"].as_str().unwrap();
        *seen.entry(f.to_string()).or_default() += 1;
        let s = |k: &str| a[k].as_str().unwrap();
        let got = match f {
            "number" => text::format_number(n(&a["n"])),
            "problem" => text::problem_text(&a["p"]),
            "gltf" => text::gltf_error_text(s("c"), &a["a"]),
            "warn" => text::gltf_warning_text(s("c"), &a["a"]),
            "mesh" => text::mesh_error_text(s("c")),
            "image" => text::image_error_text(s("c")),
            "diff" => text::diff_text(&a["c"]),
            "pack" => text::pack_error_text(&a["r"]),
            "where" => text::problem_where(s("path"), Some(&a["doc"]).filter(|d| !d.is_null())),
            _ => panic!("unknown case {f}"),
        };
        assert_eq!(got, want, "case {i} {f} {a}");
    }
    assert!(seen["problem"] >= 300 && seen["diff"] >= 20 && seen["where"] >= 20, "{seen:?}");
}
