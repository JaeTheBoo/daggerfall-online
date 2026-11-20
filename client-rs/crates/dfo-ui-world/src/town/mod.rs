//! The town maps, ported from `src/ui/town` with the ink they paint in (`src/ui/ink/inkTown.js`): the held map's
//! town sheet ([`sheet`]) with its name plates ([`nameplates`]), the Imperial City's sheet ([`imperial`]), and the
//! door that picks between the held map and the classic automap ([`door`]).

pub mod here;
pub mod imperial;
pub mod nameplates;
pub mod sheet;

/// A sheet's view (src/ui/ink/inkMap.js): map pixel `(ox, oy)` at the paper's top-left, `scale` paper pixels a map pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetView {
    pub ox: f64,
    pub oy: f64,
    pub scale: f64,
}

impl SheetView {
    /// `toPaper`.
    pub fn to_paper(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.ox) * self.scale, (y - self.oy) * self.scale)
    }

    /// `toMap`: paper pixels back to map pixels.
    pub fn to_map(&self, px: f64, py: f64) -> (f64, f64) {
        (self.ox + px / self.scale, self.oy + py / self.scale)
    }

    /// `viewCentredOn`.
    pub fn centred_on(x: f64, y: f64, scale: f64, paper: (f64, f64)) -> SheetView {
        SheetView { ox: x - paper.0 / (2.0 * scale), oy: y - paper.1 / (2.0 * scale), scale }
    }
}

/// `townMapDoor`: which window the town map key opens.
pub mod door {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TownDoor {
        /// The held map, on its town sheet.
        Held,
        /// The classic exterior automap (dfo-ui's automap).
        Classic,
        /// Neither is ready yet.
        None,
    }

    /// `createTownMapWindow`'s choice: the held map when it is worn, else the classic automap once its art is in.
    pub fn town_map_door(held_map_worn: bool, classic_art_loaded: bool) -> TownDoor {
        if held_map_worn {
            TownDoor::Held
        } else if classic_art_loaded {
            TownDoor::Classic
        } else {
            TownDoor::None
        }
    }
}
