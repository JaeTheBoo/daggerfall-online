//! The classic (320x200 canvas) windows' shots.
use dfo_ui::Quads;
use dfo_ui_panes::tavern::*;

use crate::{Ctx, H, W};

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    if ctx.wants("tavern") {
        let w0 = TavernWindow { art: Some(ctx.img(TAVERN_IMG)), ..TavernWindow::default() };
        let mut w0 = w0;
        let mut q = Quads::new();
        w0.draw(&mut q, W as f64, H as f64, &ctx.f3);
        ctx.save("tavern", &q)?;
    }
    Ok(())
}
