//! The skin's small looks that the JS writes as style sheets, as values the Rust screens draw with:
//! - UI-CALM's type sizes and quiet inks (`src/ui/uiCalmStyle.js`; the rest of that sheet restyles DOM screens whose
//!   Rust ports draw their own look);
//! - the classic cursor (`src/ui/cursor.js`): DFU's arrow, its hot spot at the tip, at most 32 px;
//! - the Vulkan backdrop guard (`src/ui/vulkanBackdrop.js`): which GPUs lose the blurred backdrops;
//! - the reading face (`src/ui/textFont.js`): the player's choice of face for the words, and the system face search;
//! - the Ascend screen's press effects (`src/ui/levelUp/levelUpStyle.js`): a star's gem pulse, flash and dim, the
//!   value's shake, and the rising +1 and falling -1;
//! - the carriage's wheel (`src/ui/carriageWheel.js`): a rim, six spokes and a hub, for a map to stroke.

use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_world::canvas::{Canvas, Pt, Rgba};

/// `CALM_TYPE`: the type floor's sizes, px.
pub const CALM_LABEL: f64 = 12.0;
pub const CALM_LINE: f64 = 14.0;
pub const CALM_NAME: f64 = 16.0;
pub const CALM_HEAD: f64 = 18.0;
/// `CALM_INK`.
pub const CALM_INK_LINE: &str = "#ddd5bd";
pub const CALM_INK_QUIET: &str = "#bdb4a0";
/// The windows' dim ink one step lighter (`--dim`).
pub const CALM_DIM: &str = "#b9b2a1";

/// `DFU_CURSOR_FILE`, under the app's root (the port's own art, not ARENA2's).
pub const DFU_CURSOR_FILE: &str = "art/dfu-cursor/Cursor2.png";
pub const DFU_CURSOR_HOTSPOT: [f64; 2] = [0.0, 0.0];
pub const MAX_CURSOR_DIP: f64 = 32.0;

/// The classic cursor at the pointer (`classic`: the skin is not Enhanced), at most [`MAX_CURSOR_DIP`] on its long side.
pub fn draw_cursor(out: &mut Quads, tex: TexId, size: (f64, f64), at: (f64, f64)) {
    let k = (MAX_CURSOR_DIP / size.0.max(size.1)).min(1.0);
    let (w, h) = (size.0 * k, size.1 * k);
    let (x, y) = (at.0 - DFU_CURSOR_HOTSPOT[0] * k, at.1 - DFU_CURSOR_HOTSPOT[1] * k);
    out.push(Quad { tex: Some(tex), x, y, w, h, uv: FULL_UV, color: [1.0; 4] });
}

/// `backdropFlips`: the desktop shell on a Vulkan GPU drops blurred backdrops.
pub fn backdrop_flips(gpu_name: &str, shell: bool) -> bool {
    shell
        && gpu_name.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "vulkan")
}

/// `TEXT_FONTS`: the reading faces a player may pick, id and label.
pub const TEXT_FONTS: [(&str, &str); 5] =
    [("game", "Game"), ("sans", "Sans"), ("mono", "Monospace"), ("dyslexic", "Dyslexic"), ("system", "My font")];
pub const DYSLEXIC_FAMILY: &str = "OpenDyslexic";

/// `textFont()`: the saved pick if it is one, else the game's own.
pub fn text_font(pref: Option<&str>) -> &'static str {
    TEXT_FONTS.iter().find(|(id, _)| Some(*id) == pref).map_or("game", |(id, _)| id)
}

/// `cleanFamily`: a typed family name made safe (no quotes, braces, angles, semicolons or breaks), one space, 64 max.
pub fn clean_family(name: &str) -> String {
    let kept: String = name.chars().filter(|c| !"\"'\\{}<>;\n\r".contains(*c)).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(64).collect()
}

/// `fontMatches(families, typed)`: the families starting with it, then holding it; every family for an exact or empty
/// search.
pub fn font_matches(families: &[String], typed: &str) -> Vec<String> {
    let q = typed.trim().to_lowercase();
    if q.is_empty() || families.iter().any(|f| f.to_lowercase() == q) {
        return families.to_vec();
    }
    let (mut starts, mut holds) = (Vec::new(), Vec::new());
    for f in families {
        let n = f.to_lowercase();
        if n.starts_with(&q) {
            starts.push(f.clone());
        } else if n.contains(&q) {
            holds.push(f.clone());
        }
    }
    starts.extend(holds);
    starts
}

/// A star's press on the Ascend screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarFx {
    /// Chosen: the gem pulses (`lv-pick`, 240 ms, 3 steps).
    Pick,
    /// Raised: the gem flashes (`lv-flash`, 320 ms, 4 steps).
    Up,
    /// Lowered: the gem dims in (`lv-dim`, 260 ms, 3 steps).
    Down,
}

fn stepped(ms: f64, dur: f64, n: f64) -> Option<f64> {
    (ms >= 0.0 && ms < dur).then(|| ((ms / dur) * n).floor() / n)
}

fn keyframes(t: f64, frames: &[(f64, f64)]) -> f64 {
    let i = frames.iter().rposition(|&(at, _)| at <= t).unwrap_or(0);
    let (a, va) = frames[i];
    match frames.get(i + 1) {
        Some(&(b, vb)) => va + (vb - va) * (t - a) / (b - a),
        None => va,
    }
}

/// The gem's scale and opacity `ms` into its effect; `None` once done or under reduced motion.
pub fn star_gem(fx: StarFx, ms: f64, reduced: bool) -> Option<(f64, f64)> {
    if reduced {
        return None;
    }
    Some(match fx {
        StarFx::Pick => (keyframes(stepped(ms, 240.0, 3.0)?, &[(0.0, 1.6), (0.5, 1.25), (1.0, 1.0)]), 1.0),
        StarFx::Up => (keyframes(stepped(ms, 320.0, 4.0)?, &[(0.0, 1.9), (0.4, 1.4), (1.0, 1.0)]), 1.0),
        StarFx::Down => {
            let t = stepped(ms, 260.0, 3.0)?;
            (keyframes(t, &[(0.0, 0.6), (1.0, 1.0)]), keyframes(t, &[(0.0, 0.5), (1.0, 1.0)]))
        }
    })
}

/// A refused press shakes the value (`lv-shake`, 240 ms, 4 steps): its x offset.
pub fn star_shake(ms: f64, reduced: bool) -> Option<f64> {
    if reduced {
        return None;
    }
    let t = stepped(ms, 240.0, 4.0)?;
    Some(keyframes(t, &[(0.0, 0.0), (0.25, -3.0), (0.5, 3.0), (0.75, -2.0), (1.0, 0.0)]))
}

/// The +1 that rises (`lv-rise`, 640 ms, 8 steps) or the -1 that falls (`lv-fall`, 560 ms, 7 steps): its y offset and
/// opacity; none under reduced motion.
pub fn star_pop(up: bool, ms: f64, reduced: bool) -> Option<(f64, f64)> {
    if reduced {
        return None;
    }
    let (dur, n, reach) = if up { (640.0, 8.0, -26.0) } else { (560.0, 7.0, 20.0) };
    let t = stepped(ms, dur, n)?;
    Some((reach * t, keyframes(t, &[(0.0, 1.0), (0.7, 1.0), (1.0, 0.0)])))
}

/// `WHEEL_SPOKES`.
pub const WHEEL_SPOKES: usize = 6;

fn ring(x: f64, y: f64, r: f64) -> Vec<Pt> {
    (0..48)
        .map(|i| {
            let a = i as f64 * std::f64::consts::TAU / 48.0;
            (x + a.cos() * r, y + a.sin() * r)
        })
        .collect()
}

/// `wheelPath` stroked: the rim, each spoke from the hub's ring out, then the hub, in one pen.
pub fn stroke_wheel(cv: &mut Canvas, x: f64, y: f64, r: f64, pen: f64, col: Rgba) {
    cv.stroke_ring(&ring(x, y, r), pen, col);
    for i in 0..WHEEL_SPOKES {
        let a = i as f64 * std::f64::consts::TAU / WHEEL_SPOKES as f64;
        cv.stroke(&[(x + a.cos() * r * 0.3, y + a.sin() * r * 0.3), (x + a.cos() * r, y + a.sin() * r)], pen, col);
    }
    cv.stroke_ring(&ring(x, y, r * 0.3), pen, col);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks() {
        assert!(backdrop_flips("ANGLE (NVIDIA, Vulkan 1.3)", true));
        assert!(!backdrop_flips("ANGLE (NVIDIA, Vulkan 1.3)", false));
        assert!(!backdrop_flips("Direct3D11", true));
        assert_eq!(text_font(Some("mono")), "mono");
        assert_eq!(text_font(Some("comic")), "game");
        assert_eq!(clean_family("  'Fira  Code'; }"), "Fira Code");
        let f: Vec<String> = ["Arial", "Fira Code", "Code New Roman"].map(String::from).to_vec();
        assert_eq!(font_matches(&f, "code"), vec!["Code New Roman".to_string(), "Fira Code".into()]);
        assert_eq!(font_matches(&f, "arial"), f);
        assert_eq!(star_gem(StarFx::Pick, 0.0, false), Some((1.6, 1.0)));
        assert_eq!(star_gem(StarFx::Pick, 240.0, false), None);
        assert_eq!(star_shake(60.0, false), Some(-3.0));
        let (dy, a) = star_pop(true, 600.0, false).unwrap();
        assert!(dy < -20.0 && a < 0.5);
        let mut q = Vec::new();
        draw_cursor(&mut q, TexId(1), (64.0, 64.0), (10.0, 10.0));
        assert_eq!((q[0].w, q[0].x), (32.0, 10.0));
        let mut cv = Canvas::new(32, 32);
        stroke_wheel(&mut cv, 16.0, 16.0, 12.0, 1.5, [1.0; 4]);
        assert!(cv.image().rgba.chunks(4).any(|p| p[3] > 0));
    }
}
