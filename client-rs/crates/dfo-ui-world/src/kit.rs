//! Small pieces every world screen shares: rect tests, a canvas picture on the screen, and the page kit's panels
//! re-exported for the DOM screens.
//!
//! dfo-ui's textured quads cut texels under half alpha, so a canvas handed to [`upload_canvas`] should be painted on
//! an opaque ground (parchment, the chart's sea): soft edges then blend into that ground, not into the frame.

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::{draw_img_crop, Metrics};
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};

pub use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};

/// `[x, y, w, h]` holds `(x, y)`, the right and bottom edges excluded.
pub fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// An uploaded picture as the [`Art`] dfo-ui's draw calls take. `upload` is
/// [`dfo_ui::gpu::UiRenderer::upload`] in the app and a counter in tests.
pub fn upload_image(img: &UiImage, upload: &mut dyn FnMut(&UiImage) -> TexId) -> Art {
    Art { tex: upload(img), w: img.width as f64, h: img.height as f64 }
}

/// The whole picture into virtual rect `dst`.
pub fn draw_art(out: &mut Quads, art: Art, m: Metrics, dst: [f64; 4]) {
    draw_img_crop(out, art, m, [0.0, 0.0, art.w, art.h], dst);
}

/// `page::fit` for text drawn at `scale`: cut to `w` window pixels with "..." where it does not fit.
pub fn fit_scaled(font: &Font, text: &str, w: f64, scale: f64) -> String {
    dfo_ui::page::fit(font, text, w / scale.max(1e-9))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_exclude_their_far_edges() {
        assert!(in_rect([1.0, 1.0, 2.0, 2.0], 1.0, 2.9));
        assert!(!in_rect([1.0, 1.0, 2.0, 2.0], 3.0, 2.0));
    }
}
