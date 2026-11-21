//! The builders' and testers' dev hosts (src/scenes/poiEditorHost.js, testPresetHost.js): offline alone, as the JS's
//! `?editor` and `?test=` pages are. Display and requests only.

// shortcut: the POI editor's doors (pointer, wheel, keys) wait for the client's input routing to hand them the cursor's
// ray while it is open; drop this allow when the input reaches them.
#![allow(dead_code)]

pub mod input;
pub mod poi_editor;
pub mod staff_draw;
pub mod test_preset;

use dfo_intent::Intent;

#[derive(Default)]
pub struct Staff3Hosts {
    pub poi: poi_editor::PoiEditorHost,
    pub test: test_preset::TestPresetHost,
}

impl Staff3Hosts {
    /// The frame: offline, the `DFO_TEST` entry asked for before the character is made.
    pub fn step(&mut self, online: bool, chargen_done: bool, out: &mut Vec<Intent>) {
        if online {
            return;
        }
        let id = std::env::var("DFO_TEST").ok();
        self.test.boot(id.as_deref(), chargen_done, out);
    }
}
