//! `cargo run -p dfo-ui-social --example smoke -- <out.png>`: checks the shared example kit draws text.
mod shared;
use dfo_ui::native::native_metrics;
use dfo_ui::text::{shadow_text, Label};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: smoke <out.png>")?;
    let mut kit = shared::Kit::new()?;
    let m = native_metrics(shared::W as f64, shared::H as f64);
    let mut q = dfo_ui::Quads::new();
    shadow_text(&mut q, &kit.f3, "Social kit", m, 10.0, 10.0, Label::default());
    kit.shoot(&out, &q)
}
