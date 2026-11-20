//! `dfo_tail::song` held to `src/systems/song/songFiles.js` (`fixtures/tail/song.json`).
mod common;

use dfo_tail::song::{is_song_file_defined, song_file_to_record_name, SONG_FILES};

#[test]
fn song_files_match_the_js() {
    let fx = common::load("song.json");
    let files: Vec<&str> = fx["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(files, SONG_FILES);
    for c in fx["cases"].as_array().unwrap() {
        let name = c["name"].as_str();
        if let Some(n) = name {
            assert_eq!(is_song_file_defined(n), c["defined"].as_bool().unwrap(), "{c}");
        }
        assert_eq!(song_file_to_record_name(name), c["record"].as_str().unwrap(), "{c}");
    }
}
