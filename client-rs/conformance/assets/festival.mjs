// The Witches' Festival's pictures (dfo_scene::festival) against src/world/festivalArt.js: every painted picture by its
// record, size and texel hash. Procedural: reads no ARENA2 bytes. Matched by crates/dfo-scene/tests/festival.rs.
import './_worldpins.mjs';
import { FESTIVAL_PAINTERS, FESTIVAL_ARCHIVE } from '../../../src/world/festivalArt.js';
import { picture } from './_mesh.mjs';

export default async function () {
  return {
    archive: FESTIVAL_ARCHIVE,
    art: Object.entries(FESTIVAL_PAINTERS).map(([rec, paint]) => [Number(rec), picture(paint())]),
  };
}
