//! The marks over the people's heads drawn (src/scenes/npcMarksHost.js `draw` over render/npcMarkPass.js): the marks
//! host's placed marks handed to dfo-render's [`NpcMarkPass`] after the billboards.

use dfo_hosts::npc_marks::{MarkKind, NpcMark};
use dfo_render::npc_mark::{MarkDraw, NpcMarkPass};
use dfo_render::{wgpu, Gpu, Stage, WorldPasses};

/// The mark pass, built on the first frame drawn.
#[derive(Default)]
pub struct MarkPasses {
    built: Option<NpcMarkPass>,
}

/// NPC_MARK_KINDS: quest 0, merchant 1, service 2.
pub fn mark_draw(m: &NpcMark) -> MarkDraw {
    let kind = match m.kind {
        MarkKind::Quest => 0,
        MarkKind::Merchant => 1,
        MarkKind::Service => 2,
    };
    MarkDraw { at: m.at.map(|v| v as f32), kind, alpha: m.alpha as f32 }
}

/// The camera's right in the scene, off its forward.
pub fn right_of(fwd: [f32; 3]) -> [f32; 3] {
    let r = [-fwd[2], 0.0, fwd[0]];
    let n = (r[0] * r[0] + r[2] * r[2]).sqrt();
    if n > 1e-6 {
        [r[0] / n, 0.0, r[2] / n]
    } else {
        [1.0, 0.0, 0.0]
    }
}

impl MarkPasses {
    /// The frame's marks, at `format` on `layout` (the renderer's frame layout).
    pub fn set(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        layout: &wgpu::BindGroupLayout,
        marks: &[NpcMark],
        fwd: [f32; 3],
    ) {
        if marks.is_empty() && self.built.is_none() {
            return;
        }
        let pass = self.built.get_or_insert_with(|| NpcMarkPass::new(&gpu.device, format, layout));
        let list: Vec<MarkDraw> = marks.iter().map(mark_draw).collect();
        pass.set(&gpu.device, &list, right_of(fwd));
    }
}

/// The frame's other passes, then the marks at the flats' stage.
pub struct Chain<'a>(pub &'a dyn WorldPasses, pub &'a MarkPasses);

impl WorldPasses for Chain<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        self.0.draw(stage, pass);
        if let (Stage::Flats, Some(p)) = (stage, &self.1.built) {
            p.draw(pass);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_keeps_its_kind_and_the_right_is_level() {
        let m = NpcMark { at: [1.0, 2.0, 3.0], kind: MarkKind::Service, alpha: 0.5, distance: 4.0 };
        assert_eq!(mark_draw(&m), MarkDraw { at: [1.0, 2.0, 3.0], kind: 2, alpha: 0.5 });
        assert_eq!(right_of([0.0, 0.0, 1.0]), [-1.0, 0.0, 0.0]);
    }
}
