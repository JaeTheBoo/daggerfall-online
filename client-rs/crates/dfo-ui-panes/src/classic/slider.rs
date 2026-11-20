//! `src/ui/horizontalSlider.js`: DFU's HorizontalSlider as plain state. The thumb is the vertical scroll bar's
//! thumb laid on its side, so it reuses [`thumb_span`] and [`clamp_scroll`].

use crate::listpicker::{clamp_scroll, thumb_span};

pub const SLIDER_HEIGHT: f64 = 4.0;
pub const SLIDER_DISPLAY_UNITS: usize = 20;
pub const SLIDER_INDICATOR_OFFSET: f64 = 2.0;
pub const TROUGH_COLOR: [f64; 4] = [0.5, 0.5, 0.5, 0.3];
pub const TINT: [f64; 4] = [1.0, 1.0, 0.0, 1.0];

/// Unity's `Mathf.RoundToInt`: halves go to the even neighbour.
pub fn round_to_int(v: f64) -> i64 {
    v.round_ties_even() as i64
}

/// What the slider counts: whole numbers, tenths, or a list of names.
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Int,
    Float,
    Choices(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slider {
    pub mode: Mode,
    pub min: i64,
    pub max: i64,
    pub display: usize,
    pub total: usize,
    pub index: usize,
}

impl Slider {
    fn build(mode: Mode, min: i64, max: i64, start: i64) -> Slider {
        let display = SLIDER_DISPLAY_UNITS;
        let total = (max - min) as usize + display;
        Slider { mode, min, max, display, total, index: clamp_scroll(start - min, total, display) }
    }

    pub fn int(min: i64, max: i64, start: i64) -> Slider {
        Slider::build(Mode::Int, min, max, start)
    }

    /// A one-decimal slider: the units are tenths.
    pub fn float(min: f64, max: f64, start: f64) -> Slider {
        Slider::build(Mode::Float, round_to_int(min * 10.0), round_to_int(max * 10.0), round_to_int(start * 10.0))
    }

    pub fn choices(items: &[&str], selected: usize) -> Slider {
        let n = items.len() as i64;
        Slider::build(Mode::Choices(items.iter().map(|s| s.to_string()).collect()), 0, n - 1, selected as i64)
    }

    pub fn set_index(&mut self, v: i64) -> usize {
        self.index = clamp_scroll(v, self.total, self.display);
        self.index
    }

    /// `sliderValue`: the selected unit.
    pub fn value(&self) -> i64 {
        self.index as i64 + self.min
    }

    /// `sliderGetValue`: tenths come back as a decimal.
    pub fn get(&self) -> f64 {
        match self.mode {
            Mode::Float => self.value() as f64 / 10.0,
            _ => self.value() as f64,
        }
    }

    /// `indicatorText`: the face drawn right of the trough.
    pub fn indicator(&self) -> String {
        let v = self.value();
        match &self.mode {
            Mode::Int => v.to_string(),
            Mode::Float => format!("{:.1}", v as f64 / 10.0),
            Mode::Choices(items) => items.get(v as usize).cloned().unwrap_or_default(),
        }
    }

    /// `sliderThumb` over a trough `[x, y, w, h]`.
    pub fn thumb(&self, r: [f64; 4]) -> Option<[f64; 4]> {
        thumb_span(r[2], self.total, self.display, self.index).map(|(x, w)| [r[0] + x, r[1], w, r[3]])
    }

    /// `sliderClick`: a press `local_x` into a trough `w` wide pages by the display either side of the thumb.
    pub fn click(&mut self, w: f64, local_x: f64) -> usize {
        let Some([tx, _, tw, _]) = self.thumb([0.0, 0.0, w, SLIDER_HEIGHT]) else { return self.index };
        let i = self.index as i64;
        if local_x < tx {
            self.set_index(i - self.display as i64)
        } else if local_x > tx + tw {
            self.set_index(i + self.display as i64)
        } else {
            self.index
        }
    }

    /// `sliderDrag`: `drag_px` from where the drag began at `start`.
    pub fn drag(&mut self, w: f64, drag_px: f64, start: usize) -> usize {
        let scale = w / self.total as f64;
        self.set_index(start as i64 + (drag_px / scale).trunc() as i64)
    }

    /// `sliderScroll`: one unit a wheel notch.
    pub fn scroll(&mut self, dir: i32) -> usize {
        self.set_index(self.index as i64 + if dir < 0 { -1 } else { 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_slider_counts_tenths_and_pages() {
        let mut s = Slider::float(0.1, 16.0, 2.0);
        assert_eq!((s.min, s.max, s.total, s.index), (1, 160, 179, 19));
        assert_eq!(s.indicator(), "2.0");
        let [tx, _, tw, _] = s.thumb([0.0, 0.0, 70.0, 4.0]).unwrap();
        assert_eq!(tw, 10.0);
        assert!((tx - 19.0 * 60.0 / 159.0).abs() < 1e-9);
        s.click(70.0, 69.0);
        assert_eq!(s.index, 39);
        s.drag(70.0, -1000.0, 39);
        assert_eq!((s.index, s.get()), (0, 0.1));
        assert_eq!(round_to_int(2.5), 2);
        assert_eq!(round_to_int(3.5), 4);
    }

    #[test]
    fn choices_name_their_unit() {
        let mut s = Slider::choices(&["Vanilla", "Click", "Hold"], 2);
        assert_eq!(s.indicator(), "Hold");
        s.scroll(1);
        assert_eq!(s.index, 2, "the last choice is the end");
    }
}
