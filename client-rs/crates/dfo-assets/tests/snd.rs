//! Every DAGGER.SND record reads to the same id, name, WAV header and PCM as src/formats/sndFile.js.
mod common;
use dfo_assets::snd::SndFile;

#[test]
fn every_sound_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("snd") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, dfo_assets::snd::FILENAME);
    let f = SndFile::new(&bytes).unwrap();
    let want = fx["records"].as_array().unwrap();
    assert_eq!(f.count() as u64, fx["count"].as_u64().unwrap());
    assert_eq!(f.count(), want.len());
    for (i, w) in want.iter().enumerate() {
        let id = f.record_id(i).unwrap();
        assert_eq!(id as u64, w["id"].as_u64().unwrap(), "#{i}");
        assert_eq!(
            f.record_index(id).map_or(-1, |x| x as i64),
            w["indexOfId"].as_i64().unwrap(),
            "#{i}"
        );
        let s = f.sound(i).unwrap();
        assert_eq!(s.name, w["name"].as_str().unwrap(), "#{i}");
        assert_eq!(
            s.wave_data.len() as u64,
            w["size"].as_u64().unwrap(),
            "#{i}"
        );
        assert_eq!(
            common::fnv(&s.wave_header),
            w["header"].as_str().unwrap(),
            "#{i}"
        );
        assert_eq!(
            common::fnv(s.wave_data),
            w["data"].as_str().unwrap(),
            "#{i}"
        );
        assert_eq!(
            common::fnv(&f.stream(i).unwrap()),
            w["stream"].as_str().unwrap(),
            "#{i}"
        );
    }
}
