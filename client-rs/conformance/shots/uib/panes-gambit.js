// The King's Gambit panel's setup page, from a hand-built model (the panel paints what it is handed; the model's
// builder is the rules crate's). The same model is built in dfo-ui-panes' `panes` example.
import { createGambitTableHud } from '/src/ui/gambitTableHud.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export const MODEL = {
  phase: 'setup', what: 'A war of pieces on a tavern table: your army against a regular\'s.', title: "King's Gambit",
  next: '', message: 'Choose a regular to play against.', tone: '',
  guide: { open: false, head: 'How to play', paras: [] },
  words: { open: false, head: 'Words', items: [] },
  setup: {
    heads: { regulars: 'Regulars', stake: 'Stake', crown: 'Your crown' },
    regulars: [
      { i: 0, name: 'Bram the Wide', tierKey: 'seasoned', step: 2, chosen: true, tier: 'Seasoned',
        fields: 'Plays a wide army.', least: 'Stakes at least 40 gold.', blurb: 'He hums when he is winning.',
        night: 'He can lose 300 gold more tonight.' },
    ],
    stakes: null, stakeLine: null,
    crowns: [{ key: 'daggerfall', i: 0, name: 'Daggerfall', chosen: true }, { key: 'wayrest', i: 1, name: 'Wayrest', chosen: false }],
    kingLine: 'Your King leads your army. If he falls, you lose.',
  },
  army: null, battle: null, result: null,
  actions: [
    { id: 'next', label: 'Next', enabled: true, kind: 'primary' },
    { id: 'holdem', label: "Hold'em", enabled: true },
    { id: 'stand', label: 'Stand up', enabled: true, kind: 'quiet' },
  ],
  log: [], touch: false, more: false,
};

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit the game lays at boot
  const hud = createGambitTableHud({ onPress: () => {} });
  hud.render(MODEL);
  await document.fonts?.ready;
}
