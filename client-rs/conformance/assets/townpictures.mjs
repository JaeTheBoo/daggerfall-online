// The town stand-ins' own pictures (src/world/townPictures.js TOWN_PICTURES) as painted, before the texture door's
// Daggerfall look: each record's name, size and an FNV hash of its top-down RGBA.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const { TOWN_PICTURES } = await import('../../../src/world/townPictures.js');

export default async function () {
  const pictures = [];
  for (const p of TOWN_PICTURES) {
    const pic = await p.draw();
    pictures.push({ name: p.name, width: pic.width, height: pic.height, data: fnv(pic.data) });
  }
  return { pictures };
}
