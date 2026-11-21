//! The builders' and testers' dev hosts (src/scenes/poiEditorHost.js, testPresetHost.js): offline alone, as the JS's
//! `?editor` and `?test=` pages are. Display and requests only.

pub mod input;
pub mod poi_editor;
pub mod poi_panel;
pub mod poi_uv;
pub mod staff_draw;
pub mod test_preset;

use dfo_intent::Intent;

#[derive(Default)]
pub struct Staff3Hosts {
    pub poi: poi_editor::PoiEditorHost,
    pub test: test_preset::TestPresetHost,
    /// The POI editor's UV dialog.
    pub uv: poi_uv::PoiUvHost,
    /// The drawn surface in the pointer's pixels (the cursor's ray), set by the draw.
    pub screen: (f64, f64),
    /// The editor's door was knocked on (`?editor` asked once, at boot).
    door_asked: bool,
    /// Alt held (the editor's orbit), as the key events say it.
    pub alt: bool,
    /// The press's button while main hands one over (0 left, 1 middle, 2 right).
    pub middle: Option<u8>,
    /// The working set's generation and the feed snapshot it was last laid over (poiEditorHost.js frame).
    pub overlay_at: Option<(u64, usize)>,
}

impl Staff3Hosts {
    /// The frame: offline, the page's boot (`DFO_TEST`, an heir, `DFO_CLASS` headless, the wizard) asked for before the character is made.
    pub fn step(&mut self, online: bool, chargen_done: bool, out: &mut Vec<Intent>) {
        if online {
            return;
        }
        self.test.boot(&test_preset::BootParams::from_env(), chargen_done, out);
    }

    /// The editor's door (src/scenes/world.js startPoiEditor, poiEditorMount.js enter): `DFO_EDITOR` stands for the
    /// page's `?editor`, offline alone (systems/online/onlineLane.js refuses it online), outdoors and on foot. The
    /// builder's role is the service's to check at every write (`poi save`): the door is a courtesy, not the lock.
    // shortcut: the service's `poiMe` builder answer is not asked before the door opens (world.js startPoiEditor);
    // upgrade when the account service runs offline.
    pub fn editor_door(
        &mut self,
        online: bool,
        outdoors_on_foot: bool,
        cam: dfo_scene::poi::editor_eye::EyeCam,
    ) -> Option<&'static str> {
        if self.door_asked || std::env::var_os("DFO_EDITOR").is_none() {
            return None;
        }
        self.door_asked = true;
        if online {
            return None;
        }
        if !outdoors_on_foot {
            return Some("The POI editor opens outdoors, on foot.");
        }
        self.poi.enter(true, cam);
        None
    }
}
