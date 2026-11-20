// The revenant's stars for a sworn level-4 revenant, Mara: the Oath and one Blade star taken, three points.
import { plusHost } from './desk-plus.js';
import { mountRevenantStarsWindow } from '/src/ui/revenantStarsWindow.js';

export async function mount() {
  const host = plusHost();
  const book = {
    record: () => ({ sworn: true, name: 'Mara' }),
    stars: () => ({ points: 3, level: 4, xp: 1200, next: 2000 }),
    tree: () => ['oath', 'b_hp1'],
    setTree: (ids) => ids,
    refusal: () => null,
  };
  mountRevenantStarsWindow(host, { id: 'r1', book });
  await document.fonts?.ready;
}
