// The staff flat map: a 40x30 region box, own land a disc in the middle with sea to the west, three players (one
// high flag, one low, one none) and the staff member's ring.
import { createStaffFlatMap } from '/src/ui/staffFlatMap.js';

export const VIEW = {
  region: 17, name: 'Daggerfall', hint: 'Press a dot to open the player', box: { x0: 100, y0: 200, x1: 139, y1: 229 },
  landAt: (x, y) => (x < 108 ? 'sea' : Math.hypot(x - 122, y - 215) < 11 ? 'own' : 'other'),
  players: [
    { id: 'a', name: 'Brenna', line: 'gold for nothing', level: 'high', px: 120, py: 212 },
    { id: 'b', name: 'Tor', line: 'node farming', level: 'low', px: 128, py: 220 },
    { id: 'c', name: 'Ysolde', line: '', level: null, px: 115, py: 208 },
  ],
  me: { x: 124, y: 216 },
};

export async function mount() {
  const map = createStaffFlatMap({ onPick() {}, onRegion() {}, onClose() {} });
  map.show(VIEW);
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  map.show({ ...VIEW });
}
