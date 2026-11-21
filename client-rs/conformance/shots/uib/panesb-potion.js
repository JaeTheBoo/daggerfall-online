// The classic potion maker: ?layer=main (seven ingredients with stacks, three in the cauldron, a recipe name), box (the
// mixed box) or picker (the recipe list in FONT0002). Item icons are not drawn on either side (the JS drawer is
// stubbed, the Rust cells carry no icon): the shot pins the panel, the stack counts, the labels and the boxes.
import { canvasShot } from './canvas.js';
import { PotionMakerWindow, preloadPotionArt } from '/src/ui/potionMakerWindow.js';
import { ListPickerWindow, preloadListPickerArt, listPickerSmallFont, SMALL_FONT_PICKER_ROWS } from '/src/ui/listPicker.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';

export const STACKS = [3, 1, 12, 2, 1, 5, 1];
export const RECIPES = ['Potion of Healing', 'Potion of Stamina', 'Orc Strength', 'Water Walking', 'Free Action',
  'Resist Fire', 'Cure Disease', 'Cure Poison', 'Shadow Form', 'Purification', 'Invisibility', 'Levitation', 'Slow Falling'];

export async function mount(params) {
  const layer = params.layer ?? 'main';
  await canvasShot(async (deps) => {
    await Promise.all([preloadPotionArt(deps), preloadListPickerArt(deps), preloadMessageBoxArt(deps)]);
    const w = new PotionMakerWindow({ gold: () => 850 });
    w._icon = () => false;
    w.ingredients = () => STACKS.map((n, i) => ({ templateIndex: i, stackCount: n }));
    w.cauldron = [{ templateIndex: 20 }, { templateIndex: 21 }, { templateIndex: 22 }];
    w.nameLabel = 'Potion of Healing';
    if (layer === 'box') w.box = { rows: [{ text: 'Your potion has been mixed.', center: true }] };
    if (layer === 'picker') {
      w.picker = new ListPickerWindow({ items: RECIPES, font: listPickerSmallFont(), rowsDisplayed: SMALL_FONT_PICKER_ROWS });
    }
    return w;
  });
}
