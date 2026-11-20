//! A placed music box's list (src/scenes/musicBoxPress.js): the tunes this character holds, the quiet row first, the box's
//! own pick starred and selected. Picking asks to set the box's tune; the list picker window draws it (dfo-ui).

/// The quiet row and the lines the HUD says (MUSIC_BOX_TEXT's English).
pub const MUSIC_BOX_QUIET: &str = "Off - the room's own music";
pub const MUSIC_BOX_NONE: &str =
    "The music box has no tunes yet. Foes sometimes drop sheet music. Use a sheet to add its tune.";
pub const MUSIC_BOX_OFF: &str = "The music box stops.";

/// The HUD's count line.
pub fn music_box_count(n: usize, total: usize) -> String {
    format!("Music box: {n} of {total} tunes collected.")
}

/// The HUD's line when a tune starts.
pub fn music_box_playing(name: &str) -> String {
    format!("The music box plays {name}.")
}

/// openMusicBox's list: the rows and the selected row, or None with no tunes (the HUD says MUSIC_BOX_NONE). `held` the
/// tunes' keys and names, `now` the box's pick.
pub fn music_box_rows(held: &[(String, String)], now: Option<&str>) -> Option<(Vec<String>, usize)> {
    if held.is_empty() {
        return None;
    }
    let mut rows = vec![MUSIC_BOX_QUIET.to_string()];
    rows.extend(held.iter().map(|(k, n)| if Some(k.as_str()) == now { format!("* {n}") } else { n.clone() }));
    let sel = now.and_then(|n| held.iter().position(|(k, _)| k == n)).map_or(0, |i| i + 1);
    Some((rows, sel))
}

/// The tune a picked row names (None: the quiet row, the room's own music).
pub fn music_box_pick(held: &[(String, String)], row: usize) -> Option<&str> {
    row.checked_sub(1).and_then(|i| held.get(i)).map(|(k, _)| k.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_star_the_pick() {
        let held = vec![("a".to_string(), "Aria".to_string()), ("b".to_string(), "Ballad".to_string())];
        assert_eq!(music_box_rows(&[], None), None);
        let (rows, sel) = music_box_rows(&held, Some("b")).unwrap();
        assert_eq!(rows, vec![MUSIC_BOX_QUIET, "Aria", "* Ballad"]);
        assert_eq!(sel, 2);
        assert_eq!(music_box_rows(&held, None).unwrap().1, 0);
        assert_eq!(music_box_pick(&held, 0), None);
        assert_eq!(music_box_pick(&held, 1), Some("a"));
        assert_eq!(music_box_count(3, 40), "Music box: 3 of 40 tunes collected.");
    }
}
