//! The screenshot's words and name, ported from `src/ui/screenshot.js`. The native app reads the frame back
//! (`read_rgba` on its target) and writes the PNG; the gallery and the browser download are the JS's.

/// `screenshotName`: `dfo-20260923-141502.png`, local time, sortable. Takes the date and time's parts.
pub fn screenshot_name(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> String {
    format!("dfo-{y}{mo:02}{d:02}-{h:02}{mi:02}{s:02}.png")
}

/// What the gallery answered: kept, full, or not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Yes,
    Full,
    No,
}

/// `keptLine`: what the HUD says once the gallery has answered.
pub fn kept_line(kept: Kept, downloaded: bool) -> &'static str {
    match (kept, downloaded) {
        (Kept::Full, true) => "Screenshot saved. The gallery is full. Delete some under Screenshots.",
        (Kept::Full, false) => "The gallery is full. Delete some under Screenshots.",
        (Kept::No, true) => "Screenshot saved.",
        (Kept::No, false) => "The screenshot could not be kept.",
        (Kept::Yes, _) => "Screenshot added to Screenshots in the menu.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_sorts_by_time() {
        assert_eq!(screenshot_name(2026, 9, 23, 14, 15, 2), "dfo-20260923-141502.png");
        assert_eq!(kept_line(Kept::No, true), "Screenshot saved.");
    }
}
