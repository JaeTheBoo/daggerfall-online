//! npcChapterLaw.js chapterChronicleLine against the JS (conformance/rulesz/b_chapter.mjs).
mod common;

use common::check;
use dfo_rulesz::chapter_chronicle::chapter_chronicle_line;
use serde_json::json;

#[test]
fn the_chapter_lines_are_the_js_ones() {
    check("b_chapter.json", 1300, |name, a| {
        assert_eq!(name, "chronicle");
        json!(chapter_chronicle_line(&a[0], a[1].as_f64()))
    });
}
