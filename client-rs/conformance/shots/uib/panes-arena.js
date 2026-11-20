// The arena window's Bouts page, from a hand-built board (the window paints what `board()` hands it; the board's
// builder is systems/arena/arenaBoard.js). The same model is built in dfo-ui-panes' `panes` example.
import { mountArenaWindow } from '/src/ui/arena/arenaWindow.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export const BOARD = {
  header: {
    season: 'Season of the Frost Moon', name: 'Rhea', title: null, banner: 'red', laurel: false,
    rating: null, rank: null, champion: false, purses: 0, record: '3 won, 1 lost',
  },
  bouts: {
    cards: [
      {
        kind: 'exhibition', title: 'Exhibition at 14:00', state: 'Betting open', hour: 14, tier: null,
        fighters: [
          { name: 'Ulfgar', banner: 'red', billing: 'The Hammer of Wayrest', kind: 'Nord warrior', record: '7-2', odds: '2:1', favourite: true },
          { name: 'Sela', banner: 'blue', billing: 'Quick of Sentinel', kind: 'Redguard blade', record: '4-4', odds: '1:2', favourite: false },
        ],
        wager: 'Pick a side and a stake.', stakes: [10, 50, 100],
        acts: [{ act: 'watch', label: 'Watch' }, { act: 'wager', label: 'Wager' }],
      },
      {
        kind: 'ladder', title: 'Your next fight', state: 'Tier 1', hour: 0,
        opponents: 'Two goblins and a rat.', lines: ['Win three to face the champion.'],
        acts: [{ act: 'fight', label: 'Fight' }],
      },
    ],
    owed: 0,
  },
};

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit the game lays at boot
  mountArenaWindow(document.body, { board: () => BOARD, act: () => undefined });
  await document.fonts?.ready;
}
