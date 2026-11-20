// The shipyard on its Ships page: a cutter and a galleon for sale, 5000 gold, no pictures.
import { plusHost } from './desk-plus.js';
import { mountShipyardWindow } from '/src/ui/shipyardWindow.js';

const SHIPS = [
  { hull: 0, name: 'Cutter', line: 'Quick and light.', length: 14, beam: 4, crew: 0, hands: 0, guns: 0, barrels: false,
    ram: false, hullHp: 400, sailHp: 200, docks: true, asked: 4000, why: null },
  { hull: 2, name: 'Galleon', line: 'A floating fort.', length: 42, beam: 11, crew: 12, hands: 4, guns: 8, barrels: true,
    ram: true, hullHp: 2400, sailHp: 900, docks: false, asked: 60000, why: 'You need 55,000 more gold.' },
];

export async function mount() {
  const host = plusHost();
  mountShipyardWindow(host, {
    model: () => ({ page: 'ships', uid: null, title: 'Shipyard', keeper: 'Halvor', gold: 5000, ships: SHIPS, fleet: [] }),
    act: () => null,
    page: 'ships',
    picture: null,
  });
  await document.fonts?.ready;
}
