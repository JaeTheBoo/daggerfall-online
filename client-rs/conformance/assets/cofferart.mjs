// The Aurum coffer's pictures (src/world/aurumCofferArt.js, on festivalArt.js paintLayers): each record's size and an
// FNV hash of its top-down RGBA.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const A = await import('../../../src/world/aurumCofferArt.js');

export default async function () {
  const pictures = {};
  for (const [record, paint] of Object.entries(A.AURUM_COFFER_PAINTERS)) {
    const img = paint();
    pictures[record] = { width: img.width, height: img.height, data: fnv(img.colors) };
  }
  return { archive: A.AURUM_COFFER_ARCHIVE, pictures };
}
