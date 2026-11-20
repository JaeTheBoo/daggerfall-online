//! Button hit tests on the virtual 320x200 screen, the JS idiom of `pointToNative` followed by a rect test
//! (`x >= r.x && x < r.x + r.w`, the same half-open edges in every classic window).

use crate::native::{point_to_native, Metrics};

/// A clickable rect in virtual pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Button<T> {
    pub id: T,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl<T> Button<T> {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// The button under window pixel `(px, py)`: the FIRST that contains it, as the JS windows loop their buttons
/// (src/ui/messageBox.js, src/ui/controlsWindow.js). `None` outside the panel or over no button.
pub fn hit<T: Copy>(buttons: &[Button<T>], m: Metrics, px: f64, py: f64) -> Option<T> {
    let (x, y) = point_to_native(m, px, py)?;
    buttons.iter().find(|b| b.contains(x, y)).map(|b| b.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::native_metrics;

    #[test]
    fn hits_through_the_scale_and_letterbox() {
        // 1000x600: scale 3, the panel 960 wide centred (ox 20), 600 tall (oy 0)
        let m = native_metrics(1000.0, 600.0);
        let b = [
            Button { id: 1, x: 10.0, y: 10.0, w: 20.0, h: 10.0 },
            Button { id: 2, x: 25.0, y: 15.0, w: 10.0, h: 10.0 },
        ];
        assert_eq!(hit(&b, m, 20.0 + 30.0, 30.0), Some(1)); // virtual (10, 10): the top-left edge is in
        assert_eq!(hit(&b, m, 20.0 + 89.9, 44.0), Some(1)); // just inside the right edge
        assert_eq!(hit(&b, m, 20.0 + 30.0, 59.9), Some(1)); // just inside the bottom edge
        assert_eq!(hit(&b, m, 20.0 + 30.0, 60.0), None); // virtual y 20: the bottom edge is out
        assert_eq!(hit(&b, m, 20.0 + 90.0, 30.0), None); // virtual x 30: the right edge is out
        assert_eq!(hit(&b, m, 20.0 + 80.0, 50.0), Some(1)); // the overlap: the first button wins
        assert_eq!(hit(&b, m, 20.0 + 96.0, 66.0), Some(2)); // virtual (32, 22): the second button alone
        assert_eq!(hit(&b, m, 10.0, 30.0), None); // in the letterbox
    }
}
