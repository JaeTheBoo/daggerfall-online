//! The caravan's room (dfo_scene::caravan) against src/world/caravanRoomModel.js (conformance/assets/caravan.mjs): its model
//! buffer for buffer, built and painted, its measures and its ceiling's arc. Skips without the fixture.

mod sdcommon;

use dfo_scene::caravan::{caravan_room_model, ceiling_arc, CARAVAN_ENTER, CARAVAN_LANTERN, CARAVAN_ROOM};
use sdcommon::{f64s, fixture, model, same};
use serde_json::json;

#[test]
fn caravan_room_matches_the_js() {
    let Some(fx) = fixture("caravan") else { return };
    let r = CARAVAN_ROOM;
    let (cy, rad, half) = ceiling_arc(&r);
    let got = json!({
        "room": f64s(&[r.half_x, r.floor_y, r.eaves_y, r.peak_y, r.rear_z, r.front_z]),
        "arc": f64s(&[cy, rad, half]),
        "marks": f64s(&[CARAVAN_ENTER, CARAVAN_LANTERN].concat()),
        "built": model(&caravan_room_model(None)),
        "painted": model(&caravan_room_model(Some([40, 41, 42, 43, 44]))),
    });
    same("caravan", &got, &fx);
}
