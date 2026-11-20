// The Iliac Hand panel mid-game, from a fixed model (no card ids, so both sides draw the cards' names).
import { createIliacTableHud } from '/src/ui/iliacTableHud.js';
import { plusHost } from './desk-plus.js';

export const ILIAC_MODEL = {
  phase: 'playing', title: 'Card table: Iliac Hand', note: 'A game against another player in the room.',
  holdings: [
    { h: 0, id: null, name: 'Wayrest Docks', text: 'Units here have +1 power.', power: [5, 3], lead: 'mine', open: [2, 3], target: true,
      mine: [{ id: null, name: 'Dock Hand' }, { id: null, name: 'Bosun' }], theirs: [{ id: null, name: 'Smuggler' }], staged: [] },
    { h: 1, id: null, name: 'Daggerfall Keep', text: 'Spells cannot be played here.', power: [2, 6], lead: 'theirs', open: [3, 2], target: false,
      mine: [{ id: null, name: 'Squire' }], theirs: [{ id: null, name: 'Knight' }, { id: null, name: 'Archer' }], staged: [{ id: null, name: 'Guard', staged: 0 }] },
    { h: 2, id: null, name: 'Sentinel Market', text: 'Nothing special.', power: [0, 0], lead: null, open: [4, 4], target: true,
      mine: [], theirs: [], staged: [] },
  ],
  hand: [
    { id: null, name: 'Fire Bolt', i: 0, picked: true, staged: false, playable: true },
    { id: null, name: 'Guard', i: 1, picked: false, staged: true, playable: false },
    { id: null, name: 'Mage', i: 2, picked: false, staged: false, playable: true },
    { id: null, name: 'Giant', i: 3, picked: false, staged: false, playable: false },
  ],
  tone: 'turn', outcome: null, dealt: true, spectator: false,
  them: { name: 'Ysolda', hand: 4, deck: 11, committed: true },
  me: { deck: 10, magicka: 4, spend: 1 }, turn: 3, turns: 6, sides: ['you', 'them'],
  actions: [
    { id: 'commit', label: 'Commit 1 play', enabled: true, kind: 'primary' },
    { id: 'clear', label: 'Clear', enabled: true },
    { id: 'stand', label: 'Stand up', enabled: true, kind: 'quiet' },
  ],
  message: 'Turn 3 of 6 - your magicka 3 of 4.',
  log: ['Ysolda plays a card face down.', 'You stage Guard at Daggerfall Keep.'],
};

export async function mount() {
  plusHost(); // the Plus sheet and fonts: the panel as Enhanced Plus dresses it
  document.body.style.background = '#2a2f24';
  const hud = createIliacTableHud({ onPress: () => {}, doc: document });
  hud.render(ILIAC_MODEL);
  await document.fonts?.ready;
}
