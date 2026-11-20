//! The sky's WGSL parses and validates with naga, as wgpu would take it.
use dfo_ui_intro::intro_sky::SKY_WGSL;

#[test]
fn sky_wgsl_validates() {
    let module = naga::front::wgsl::parse_str(SKY_WGSL).expect("parses");
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .expect("validates");
    assert!(module.entry_points.iter().any(|e| e.name == "fs_main"));
}
