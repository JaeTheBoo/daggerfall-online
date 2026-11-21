//! The harbour's host (src/scenes/harbourHost.js): the port towns near the player's map pixel (an isle's past the
//! Veil, an Arena port's past the Bay, the Bay's own ports round it), read again only when the pixel changes, and the
//! harbour book over them. The client asks the towns each frame outdoors (client.rs). The book (dfo-rulesh
//! `harbour_book`) and each harbour's keep (dfo-rulesn `capital_keep::harbour_keep`) are ported but not stood here:
//! their readers, the quays and the naval host's sea fight, do not stand in the app yet.

pub const UNPORTED: &[(&str, &str)] = &[
    ("harbour", "src/systems/naval/harbourBook.js:createHarbourBook, harbourOf (stood when the quays stand)"),
    ("harbour", "src/systems/naval/harbourKeep.js:harbourKeep (stood with the book)"),
];

/// A port town near: its port id, its map pixel and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct PortTown {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub name: Option<String>,
}

#[derive(Default)]
pub struct HarbourHost {
    at: Option<(i32, i32)>,
    towns: Vec<PortTown>,
}

impl HarbourHost {
    /// `navalHarbourNear`'s towns at map pixel `at`: read by `read` only when the pixel moved, one town once.
    pub fn near(&mut self, at: (i32, i32), read: &dyn Fn(i32, i32) -> Vec<PortTown>) -> &[PortTown] {
        if self.at != Some(at) {
            let mut towns: Vec<PortTown> = Vec::new();
            for t in read(at.0, at.1) {
                if !towns.iter().any(|o| o.id == t.id) {
                    towns.push(t);
                }
            }
            self.at = Some(at);
            self.towns = towns;
        }
        &self.towns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_towns_are_read_when_the_pixel_moves_and_kept_once() {
        let t = |id: &str| PortTown { id: id.into(), x: 0, y: 0, name: None };
        let mut h = HarbourHost::default();
        assert_eq!(h.near((1, 1), &|_, _| vec![t("a"), t("a"), t("b")]).len(), 2);
        assert_eq!(h.near((1, 1), &|_, _| vec![]).len(), 2, "same pixel: kept");
        assert!(h.near((2, 1), &|_, _| vec![]).is_empty());
    }
}
