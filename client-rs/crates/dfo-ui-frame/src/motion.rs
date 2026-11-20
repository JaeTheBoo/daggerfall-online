//! Windows unfold and fold (`src/ui/windowMotion.js`): a window opens from a bright line at its middle to its whole
//! height in 8 steps over 240 ms, and closes back to the line in 6 steps over 180 ms, fading. The JS runs CSS
//! keyframes over DOM windows; here [`unfold_at`] and [`fold_at`] answer the frame a window draws with, and
//! [`MotionFrame::clip`] cuts its rectangle.

pub const MOTION_IN_MS: f64 = 240.0;
pub const MOTION_OUT_MS: f64 = 180.0;
/// How far past its edges the clip reaches (the window's shadow and corner marks).
pub const REACH: f64 = 24.0;

/// A window's look at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionFrame {
    /// How far open: 0 the middle line, 1 the whole window and its reach.
    pub open: f64,
    /// The CSS brightness filter.
    pub brightness: f64,
    pub opacity: f64,
}

impl MotionFrame {
    pub const WHOLE: MotionFrame = MotionFrame { open: 1.0, brightness: 1.0, opacity: 1.0 };

    /// The visible part of `[x, y, w, h]`: `REACH` past each side; top and bottom the keyframes' blend of `50%` and
    /// `-REACH`.
    pub fn clip(&self, [x, y, w, h]: [f64; 4]) -> [f64; 4] {
        let cut = h * 0.5 * (1.0 - self.open) - REACH * self.open;
        [x - REACH, y + cut, w + 2.0 * REACH, (h - 2.0 * cut).max(0.0)]
    }
}

fn steps(t: f64, n: f64) -> f64 {
    (t.clamp(0.0, 1.0) * n).floor() / n
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// `wm-unfold` `ms` after the window opened (`steps(8, end)`); `None` once done, or under reduced motion.
pub fn unfold_at(ms: f64, reduced: bool) -> Option<MotionFrame> {
    if reduced || ms >= MOTION_IN_MS {
        return None;
    }
    let t = steps(ms / MOTION_IN_MS, 8.0);
    let brightness = if t < 0.35 { lerp(1.9, 1.25, t / 0.35) } else { lerp(1.25, 1.0, (t - 0.35) / 0.65) };
    Some(MotionFrame { open: t, brightness, opacity: 1.0 })
}

/// `wm-fold` `ms` after the window closed (`steps(6, end)`), its afterimage; `None` once gone.
pub fn fold_at(ms: f64, reduced: bool) -> Option<MotionFrame> {
    if ms >= MOTION_OUT_MS || (reduced && ms >= 100.0) {
        return None;
    }
    if reduced {
        return Some(MotionFrame { opacity: 1.0 - ms / 100.0, ..MotionFrame::WHOLE });
    }
    let t = steps(ms / MOTION_OUT_MS, 6.0);
    let (brightness, opacity) = if t < 0.45 {
        (lerp(1.0, 1.3, t / 0.45), 1.0)
    } else {
        let k = (t - 0.45) / 0.55;
        (lerp(1.3, 1.9, k), lerp(1.0, 0.2, k))
    };
    Some(MotionFrame { open: 1.0 - t, brightness, opacity })
}

/// `motionEnabled`: `?nomotion` off, `?motion` on, else on unless a test driver runs the page.
pub fn motion_enabled(nomotion: bool, motion: bool, webdriver: bool) -> bool {
    !nomotion && (motion || !webdriver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfold_opens_from_the_middle_and_fold_closes_to_it() {
        let f = unfold_at(0.0, false).unwrap();
        assert_eq!((f.open, f.brightness), (0.0, 1.9));
        assert_eq!(unfold_at(120.0, false).unwrap().open, 0.5);
        assert!(unfold_at(240.0, false).is_none());
        assert!(unfold_at(0.0, true).is_none());
        let g = fold_at(179.0, false).unwrap();
        assert!(g.open < 0.2 && g.opacity < 0.5);
        assert!(fold_at(180.0, false).is_none());
        assert_eq!(MotionFrame::WHOLE.clip([100.0, 100.0, 200.0, 100.0]), [76.0, 76.0, 248.0, 148.0]);
        assert_eq!(f.clip([0.0, 0.0, 10.0, 100.0])[3], 0.0);
        assert!(!motion_enabled(false, false, true) && motion_enabled(false, true, true));
    }
}
