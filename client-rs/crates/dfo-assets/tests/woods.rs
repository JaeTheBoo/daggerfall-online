//! WOODS.WLD reads to the same header, heightmap, offsets and large map data as src/formats/woodsFile.js
//! (conformance/assets/woods.mjs).
mod common;
use dfo_assets::woods::WoodsFile;

#[test]
fn woods_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("woods") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, "WOODS.WLD");
    let f = WoodsFile::new(&bytes).unwrap();
    let h = &fx["header"];
    let u = |k: &str| h[k].as_u64().unwrap() as u32;
    let hd = f.header;
    assert_eq!(
        [
            hd.offset_size,
            hd.width,
            hd.height,
            hd.null_value1,
            hd.data_section1_offset,
            hd.unknown1,
            hd.unknown2,
            hd.height_map_offset
        ],
        [
            u("offsetSize"),
            u("width"),
            u("height"),
            u("nullValue1"),
            u("dataSection1Offset"),
            u("unknown1"),
            u("unknown2"),
            u("heightMapOffset")
        ]
    );
    assert_eq!(common::fnv(&f.height_map), fx["heightMap"].as_str().unwrap());
    let offsets: Vec<u8> = f.data_offsets.iter().flat_map(|x| x.to_le_bytes()).collect();
    assert_eq!(common::fnv(&offsets), fx["dataOffsets"].as_str().unwrap());
    let mut large = Vec::with_capacity(500_000 * 25);
    for y in 0..500 {
        for x in 0..1000 {
            large.extend(f.large_map_data(x, y).iter().flatten());
        }
    }
    assert_eq!(common::fnv(&large), fx["largeMapData"].as_str().unwrap());
    for r in fx["ranges"].as_array().unwrap() {
        let (x, y, dim) =
            (r["x"].as_i64().unwrap() as i32, r["y"].as_i64().unwrap() as i32, r["dim"].as_u64().unwrap() as usize);
        assert_eq!(common::fnv(&f.height_map_values_range_1dim(x, y, dim)), r["small"].as_str().unwrap(), "{r}");
        assert_eq!(common::fnv(&f.large_height_map_values_range(x, y, dim)), r["large"].as_str().unwrap(), "{r}");
    }
}
