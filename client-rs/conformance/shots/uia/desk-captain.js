// The captain's stars for a level-4 captain: 1,234 of 2,500 XP, three points, the Helm and Trimmed Sheets held.
import { plusHost } from './desk-plus.js';
import { mountCaptainTreeWindow } from '/src/ui/captainTreeWindow.js';

export async function mount() {
  const host = plusHost();
  const ledger = {
    captain: () => ({ xp: 1234, level: 4, points: 3, next: 2500 }),
    tree: () => ['helm', 'm_way1'],
    setTree: (ids) => ids,
  };
  mountCaptainTreeWindow(host, { ledger });
  await document.fonts?.ready;
}
