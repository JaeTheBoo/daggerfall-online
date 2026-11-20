// The dungeon automap sheet (src/ui/automap/automapSheet.js), flat plan, on a 960x600 paper: a made level of square
// floors (two storeys), two rooms revealed, one walked, a note, the way in, a walked teleporter pair and the player.
// The Rust twin is `cargo run -p dfo-ui-world --example automapsheet`; both build the level from LEVEL below.
import { createAutomapSheet } from '/src/ui/automap/automapSheet.js';

export const LEVEL = [
  ['a', 0, 0, 0, 20], ['b', 22, 4, 0, 14], ['c', 22, -14, 0, 10], ['d', 0, 0, 8, 16],
];

function slab([key, cx, cz, y, s]) {
  const h = s / 2;
  return {
    key,
    positions: [cx - h, y, cz - h, cx + h, y, cz - h, cx + h, y, cz + h, cx - h, y, cz + h],
    indices: [0, 2, 1, 0, 3, 2],
    normals: [0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0],
    aabb: { min: [cx - h, y - 0.1, cz - h], max: [cx + h, y + 3, cz + h] },
  };
}

export async function mount() {
  const rows = LEVEL.map(slab);
  const record = {
    revealed: new Set(['a', 'b']), visitedThisRun: new Set(['a']), entranceDiscovered: true,
    notes: new Map([[1, { position: [3, 0.7, 4], note: 'loot' }]]),
    teleporters: new Map([['t', { entrance: { pos: [-6, 0, -6] }, exit: { pos: [24, 0, 6] } }]]),
  };
  const sheet = createAutomapSheet({
    record: () => record, model: () => ({ rows }), player: () => ({ feet: [4, 0, -3], yaw: 0.7 }),
    startMarker: { x: -6, y: 0, z: 6 }, title: 'Test Keep',
  });
  const cv = document.createElement('canvas');
  cv.width = 960; cv.height = 600;
  document.body.appendChild(cv);
  const ctx = cv.getContext('2d');
  // the held window lays the parchment under the sheet's ink layer (inkMap PARCHMENT); paintStatic clears its own
  cv.style.cssText = 'display:block;background:rgb(238, 222, 190)';
  const size = sheet.size();
  const limits = { mapW: size.width, mapH: size.height, paperW: 960, paperH: 600 };
  const view = sheet.homeView(limits);
  const env = { view, paperW: 960, paperH: 600, dpr: 1, pulse: 0 };
  sheet.paintStatic(ctx, env);
  sheet.paintOverlay(ctx, env);
}
