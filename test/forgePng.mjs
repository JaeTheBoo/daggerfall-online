// A forge picture read as the studio decodes it (src/systems/studioArt/studioArt.js decodePlaced): its pixels, and
// where its PNG says it is drawn - its place, and grown past Daggerfall's box, where the box lies in it.
import { readPng } from '../tools/pngIO.mjs';
import { pngBox, pngOffset } from '../src/formats/pngOffset.js';

/** @param {Uint8Array | Buffer} bytes */
export function readForgePng(bytes) {
  const view = new Uint8Array(bytes), picture = readPng(bytes);
  const at = pngOffset(view), box = pngBox(view);
  if (!at) return picture;
  return { ...picture, place: [at.x, at.y], ...(box ? { box: [box.x, box.y, box.width, box.height] } : {}) };
}
