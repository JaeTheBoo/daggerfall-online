// The ship refit (dfo_scene::ship_refit) against src/world/shipRefit.js: each storey's records and each open deck's,
// field for field. Procedural: reads no ARENA2 bytes. Matched by crates/dfo-scene/tests/shiprefit.rs.
import { SHIP_REFIT, refitRecords, refitDeckRecords } from '../../../src/world/shipRefit.js';

const m3 = (r) => [r.ModelIdNum, r.ModelId, r.ObjectType, r.XPos, r.YPos, r.ZPos, r.XRotation, r.YRotation, r.ZRotation];
const fl = (r) => [r.TextureArchive, r.TextureRecord, r.XPos, r.YPos, r.ZPos, r.FactionID, r.Flags];

export default async function () {
  return Object.entries(SHIP_REFIT).map(([key, ship]) => ({
    key, block: ship.block, index: ship.index, record: ship.record, start: ship.deck.start,
    storeys: Object.entries(ship.storeys).map(([name, s]) => {
      const { models, flats } = refitRecords(s);
      return [name, models.map(m3), flats.map(fl)];
    }),
    deck: refitDeckRecords(ship.deck).map(m3),
  }));
}
