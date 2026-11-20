//! The film's scene and post WGSL parse and validate with naga, as wgpu would take them.
use dfo_ui_intro::intro_film::{FILM_POST_WGSL, FILM_WGSL};

fn validate(src: &str) -> naga::Module {
    let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    module
}

#[test]
fn film_wgsl_validates() {
    let m = validate(FILM_WGSL);
    for name in
        ["fs_sky", "fs_continent", "fs_ocean", "fs_deck", "fs_ground", "fs_landmark", "fs_house", "fs_tree", "fs_bird"]
    {
        assert!(m.entry_points.iter().any(|e| e.name == name), "{name}");
    }
}

#[test]
fn film_post_wgsl_validates() {
    let m = validate(FILM_POST_WGSL);
    assert!(m.entry_points.iter().any(|e| e.name == "fs_post"));
    assert!(m.entry_points.iter().any(|e| e.name == "fs_down"));
}
