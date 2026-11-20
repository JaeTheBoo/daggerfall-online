// The Wyrd Sister's window at night: 12 Soul Cakes, no wares held, 3 cakes given and 1 taken, no pictures minted.
import { plusHost } from './desk-plus.js';
import { mountWyrdWindow } from '/src/ui/wyrdWindow.js';

export async function mount() {
  const host = plusHost();
  mountWyrdWindow(host, {
    state: () => ({ cakes: 12, wares: [], given: 3, taken: 1 }),
    worn: () => ({ title: null, aura: null, icon: null, titles: [] }),
    shut: () => null,
    lastDay: () => 'the 2nd of Evening Star',
    night: () => true,
    itemOf: () => null,
    nameOf: () => '',
    buy: async () => ({ ok: true, text: '' }),
    wear: async () => ({ ok: true, text: '' }),
  });
  await document.fonts?.ready;
}
