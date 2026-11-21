//! The shared helpers' string-to-number and white-space rules, held to answers node gives for `Number(s)` and `\s`.

use dfo_netrest::js::{js_space, js_trim, str_number};

#[test]
fn str_number_matches_js() {
    let nan = ["+-1", "--1", "-+5", "\u{85}1", "-0x10", "e5", "infinity"];
    for s in nan {
        assert!(str_number(s).is_nan(), "{s:?}");
    }
    let want: [(&str, f64); 7] = [
        ("0xff58afe22be594f", 1_149_978_103_972_256_100.0),
        (" 12 ", 12.0),
        ("\u{feff}7", 7.0),
        (".5", 0.5),
        ("1.e5", 100_000.0),
        ("+Infinity", f64::INFINITY),
        ("-Infinity", f64::NEG_INFINITY),
    ];
    for (s, x) in want {
        assert_eq!(str_number(s).to_bits(), x.to_bits(), "{s:?}");
    }
}

#[test]
fn white_space_matches_js() {
    assert!(!js_space('\u{85}'));
    assert!(js_space('\u{feff}') && js_space('\u{a0}') && js_space('\u{3000}'));
    assert_eq!(js_trim("\u{feff} Bob\u{2028}"), "Bob");
    assert_eq!(js_trim("\u{85}Bob"), "\u{85}Bob");
}
