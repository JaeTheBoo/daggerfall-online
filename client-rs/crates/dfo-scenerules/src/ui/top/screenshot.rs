//! The screenshot's words and file name (`src/ui/screenshot.js`).

/// `keptLine(kept, downloaded)`: what the toast says. `kept` is the gallery's answer: Some("full"), another
/// Some(..) for kept, None for not kept.
pub fn kept_line(kept: Option<&str>, downloaded: bool) -> &'static str {
    match kept {
        Some("full") if downloaded => "Screenshot saved. The gallery is full. Delete some under Screenshots.",
        Some("full") => "The gallery is full. Delete some under Screenshots.",
        None if downloaded => "Screenshot saved.",
        None => "The screenshot could not be kept.",
        Some(_) => "Screenshot added to Screenshots in the menu.",
    }
}

/// `screenshotName(d)`: `dfo-YYYYMMDD-HHMMSS.png` of the local date and time (year, month 1-12, day, hours,
/// minutes, seconds).
pub fn screenshot_name(y: i64, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> String {
    format!("dfo-{y}{mo:02}{d:02}-{h:02}{mi:02}{s:02}.png")
}
