//! Bad input the fixtures do not carry: each must answer, never panic.

use dfo_actors::combat::diverse::has_diverse_weapons_sprite;
use dfo_actors::formats::lz4::lz4_block_decompress;
use dfo_actors::formats::save_tree::read_record;
use dfo_actors::formats::save_vars::read_cstring_fixed;

#[test]
fn bad_input_answers() {
    assert!(!has_diverse_weapons_sprite("é_1-2"));
    assert!(!has_diverse_weapons_sprite("é"));
    assert!(lz4_block_decompress(&[0x10, 0], 1 << 62).is_err());
    assert!(read_record(&[], 0, 1).is_err());
    assert!(read_record(&[0], 5, usize::MAX).is_err());
    assert_eq!(read_cstring_fixed(&[65], 0, 4), "A");
    assert_eq!(read_cstring_fixed(&[65], usize::MAX, 4), "");
}
