// The deck plan window over a hand-built deck (a hull 4 m wide and 12 m long in 0.5 m cells, rising to her bow), three
// fittings on it, the middle one taken up. The same deck is built in dfo-ui-panes' `panes` example.
import { mountDeckPlanWindow } from '/src/ui/deckPlanWindow.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export function deck() {
  const nx = 8,
    nz = 24,
    cell = 0.5,
    minX = -2,
    minZ = -6;
  const y = new Float64Array(nx * nz);
  for (let k = 0; k < nz; k++)
    for (let i = 0; i < nx; i++) {
      // her beam narrows toward the bow: the last six rows lose a cell each side every two rows
      const lost = k >= 18 ? Math.floor((k - 18) / 2) + 1 : 0;
      y[k * nx + i] = i < lost || i >= nx - lost ? NaN : 1 + k * 0.05 + (i === 0 || i === nx - 1 ? 0.2 : 0);
    }
  const walkable = (x, z) => {
    const i = Math.floor((x - minX) / cell),
      k = Math.floor((z - minZ) / cell);
    return i >= 0 && i < nx && k >= 0 && k < nz && !Number.isNaN(y[k * nx + i]);
  };
  return { nx, nz, cell, minX, minZ, y, walkable };
}

export const FITTINGS = [
  { m: 41815, x: -1, z: -3, yaw: 0 },
  { m: 41811, x: 0.5, z: 0, yaw: 2 },
  { m: 41816, x: 1, z: 3.5, yaw: 4 },
];

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit the game lays at boot
  const w = mountDeckPlanWindow(document.body, {
    name: 'Sea Wren',
    deck: deck(),
    fittings: FITTINGS,
    footprint: (m) => (m === 41811 ? [1.0, 0.6] : [0.8, 0.8]),
    save: () => ({ ok: true, text: '' }),
  });
  w.clickAt(0.5, 0);
  await document.fonts?.ready;
}
