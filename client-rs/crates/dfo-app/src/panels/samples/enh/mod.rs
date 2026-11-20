//! The offline viewer's sample state for dfo-ui-enhanced's own screens, taken from that crate's `enh` example (its
//! four groups' builders), so `--screen enh:<name>` shows each screen filled. The builders keep each press's request
//! as an [`Intent::Ui`] (the crate's request, as [`crate::panels::req`] words it) instead of the example's `()`, and
//! the items and spells wear real ARENA2 pictures instead of the example's swatch.

use dfo_intent::Intent;
use dfo_ui::TexId;
use dfo_ui_enhanced::sheet::{Sheet, View};

mod goods;
pub mod menu;
mod play;
mod talk;

/// One sample screen: its name and the built sheet.
pub type Shot = (String, Sheet<Intent>);

/// The pictures the samples draw.
pub struct ShotArt {
    /// What stands behind a screen: in the app the world itself, so a clear pixel.
    pub world: TexId,
    /// A plain swatch for the pictures no ARENA2 file holds (a daedra's face, a service's mark).
    pub swatch: TexId,
    /// Item pictures (TEXTURE records), handed out by item id.
    pub items: Vec<TexId>,
    /// The spell icons, ICON00I0's squares.
    pub spells: Vec<Option<TexId>>,
}

impl ShotArt {
    /// A real item picture for sample item `id`.
    pub fn item(&self, id: u64) -> Option<TexId> {
        (!self.items.is_empty()).then(|| self.items[id as usize % self.items.len()])
    }

    /// Spell icon `n`.
    pub fn spell(&self, n: usize) -> Option<TexId> {
        self.spells.get(n).copied().flatten()
    }
}

/// The item pictures the samples hand out: the offline character's own (weapons, armour, cloak, ring, torch, gem,
/// book).
pub const SAMPLE_ICONS: [(u16, u16); 10] =
    [(234, 12), (234, 5), (245, 3), (245, 10), (239, 21), (245, 35), (216, 4), (210, 6), (254, 0), (209, 2)];

/// A sample press as the window's request: its screen is set by the panel that shows it.
pub fn ask_of<R: std::fmt::Debug>(r: &R) -> Intent {
    crate::panels::req(crate::panels::PanelId::Enhanced, r)
}

/// The sample screen `name` (`play-hud`, `goods-pack`, `menu-pause-system` ...), built for `v`.
pub fn shot(name: &str, v: &View, art: &ShotArt) -> Option<Sheet<Intent>> {
    let group = match name.split('-').next()? {
        "play" => play::shots(v, art),
        "menu" => menu::shots(v, art),
        "goods" => goods::shots(v, art),
        "talk" => talk::shots(v, art),
        _ => return None,
    };
    group.into_iter().find(|(n, _)| n == name).map(|(_, s)| s)
}
