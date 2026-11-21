// The pack picker in the Plus dress (its sheet and fonts, as the game injects them): five pieces that may go (one Rare, one Magic, the third chosen) and one that may
// not, the fold open. No pictures (the frames stand empty), the sift fresh. Drawn at (10,10), 600 wide, as the Rust
// example draws it.
import { PLUS_CSS } from '/src/ui/enhanced/enhancedPlusStyle.js';
import { packPickerNode, freshPackSift } from '/src/ui/packPicker.js';
import { setPref } from '/src/systems/uiPrefs.js';
import { injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount() {
  setPref('lootRarity', true);
  const style = document.createElement('style');
  style.textContent = PLUS_CSS;
  document.head.append(style);
  injectEnhancedFonts(document);
  const item = (name, rarity, magic = false) => ({ name, rarity, magic, itemGroup: 2, templateIndex: 0 });
  const entries = [
    { item: item('Iron Longsword', 'rare'), name: 'Iron Longsword', sub: 'Rare' },
    { item: item('Steel Dagger'), name: 'Steel Dagger', sub: 'Worn' },
    { item: item('Iron Longsword'), name: 'Iron Longsword', sub: 'New' },
    { item: item('Quest Letter'), name: 'Quest Letter', why: 'A quest needs it' },
    { item: item('Leather Boots', null, true), name: 'Leather Boots', sub: 'Magic' },
    { item: item('Silver Ring'), name: 'Silver Ring', sub: null },
  ];
  const sift = { ...freshPackSift(), refusedOpen: true };
  const host = document.createElement('div');
  host.style.cssText = 'position:absolute;left:10px;top:10px;width:600px;color:#e9e4d9;font-size:12px';
  host.append(
    packPickerNode({
      entries,
      chosen: entries[2].item,
      sift,
      pick: () => {},
      label: 'Pack',
      focus: 'pp',
      empty: 'Nothing in your pack can go.',
      refusedWhat: 'Not for the market',
      redraw: () => {},
    }),
  );
  document.body.style.background = '#000';
  document.body.append(host);
}
