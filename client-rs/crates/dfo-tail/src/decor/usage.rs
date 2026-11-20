//! `src/systems/decor/decorUse.js`: what a placed piece is for, past what it holds and the craft it serves - a bed
//! to sleep in, a hearth to cook at. `classic` is `src/world/customModels.js` classicModelIdOf (a town mod's model read as the
//! classic one it stands for), the host's registry; [`classic_plain`] is its answer where no alias stands.

use serde_json::Value;

use super::val::{get, is_num, is_str, js_number, nullish, truthy};

/// The station that makes any piece a hearth.
pub const COOKING_STATION: &str = "cooking";
/// `src/systems/improvedInteriorLighting.js` IIL_FIREPLACE_MODELS: Daggerfall's fireplaces.
pub const IIL_FIREPLACE_MODELS: [f64; 2] = [41116.0, 41117.0];
/// `src/systems/survival/hearth.js` HEARTH_ARCHIVE and HEARTH_RECORDS: the fires one can stand over.
pub const HEARTH_ARCHIVE: f64 = 210.0;
pub const HEARTH_RECORDS: [f64; 3] = [0.0, 1.0, 20.0];

/// `classicModelIdOf(id)` with no alias registered: `Number(id)`.
pub fn classic_plain(id: Option<&Value>) -> f64 {
    js_number(id)
}
/// `isHearthFlat(archive, record)`.
pub fn is_hearth_flat(archive: Option<&Value>, record: Option<&Value>) -> bool {
    is_num(archive, HEARTH_ARCHIVE) && record.and_then(Value::as_f64).is_some_and(|r| HEARTH_RECORDS.contains(&r))
}
/// `decorBed(piece)`: one of Daggerfall's beds, holding nothing and serving no craft.
pub fn decor_bed(piece: Option<&Value>, classic: &dyn Fn(Option<&Value>) -> f64) -> bool {
    if !truthy(piece) || truthy(get(piece, "storage")) || truthy(get(piece, "station")) || nullish(get(piece, "model"))
    {
        return false;
    }
    super::catalogue::BED_MODELS.contains(&classic(get(piece, "model")))
}
/// `decorHearth(piece)`: the cooking station, or a fire or a fireplace that holds nothing and serves no other craft.
pub fn decor_hearth(piece: Option<&Value>, classic: &dyn Fn(Option<&Value>) -> f64) -> bool {
    if !truthy(piece) || truthy(get(piece, "storage")) {
        return false;
    }
    if truthy(get(piece, "station")) {
        return is_str(get(piece, "station"), COOKING_STATION);
    }
    if !nullish(get(piece, "model")) {
        return IIL_FIREPLACE_MODELS.contains(&classic(get(piece, "model")));
    }
    let flat = get(piece, "flat");
    flat.is_some_and(Value::is_array) && is_hearth_flat(super::val::at(flat, 0), super::val::at(flat, 1))
}

/// A placed piece's own use, pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorUse {
    /// The cooking station opened the Stores page on The Fire.
    Stores,
    /// A hearth: open what a brazier opens, where the braziers answer.
    Hearth,
    /// A bed: sleep in it.
    Bed,
}
/// `useDecorPiece(piece, camps, mode, bed, stores)`: the use a press finds (`stores()` opens the Stores page and
/// answers whether it did), or None - the piece is left to its station or its storage.
pub fn use_decor_piece(
    piece: Option<&Value>,
    classic: &dyn Fn(Option<&Value>) -> f64,
    stores: &mut dyn FnMut() -> bool,
) -> Option<DecorUse> {
    if is_str(get(piece, "station"), COOKING_STATION) && !truthy(get(piece, "storage")) && stores() {
        return Some(DecorUse::Stores);
    }
    if decor_hearth(piece, classic) {
        return Some(DecorUse::Hearth);
    }
    decor_bed(piece, classic).then_some(DecorUse::Bed)
}
