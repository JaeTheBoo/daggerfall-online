// The spell maker on the classic skin: ?layer=main (one effect set, a tip, a name), editor (the settings editor over
// it) or picker (the effect group list). The numbers are pinned, as the Rust example's MakerView pins them.
import { canvasShot } from './canvas.js';
import { SpellMakerWindow, EffectSettingsEditorWindow, preloadSpellMakerArt } from '/src/ui/spell/spellMakerWindow.js';
import { ListPickerWindow, preloadListPickerArt } from '/src/ui/listPicker.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { preloadSpellIcons } from '/src/ui/spell/spellIcons.js';
import { preloadLargeFont } from '/src/ui/quest/questJournal.js';

export const PICKER_ITEMS = ['Continuous Damage', 'Cure', 'Damage', 'Detect', 'Dispel', 'Drain', 'Elemental Resistance',
  'Fortify Attribute', 'Heal', 'Invisibility', 'Levitate', 'Light'];

export async function mount(params) {
  const layer = params.layer ?? 'main';
  await canvasShot(async (deps) => {
    await preloadSpellMakerArt(deps);
    await Promise.all([preloadListPickerArt(deps), preloadMessageBoxArt(deps), preloadSpellIcons(deps), preloadLargeFont(deps)]);
    const w = new SpellMakerWindow({ entity: { name: 'Mage', maxMagicka: 120, items: [] } });
    w.slots[0] = { key: 'pinned' };
    w.effectOf = (s) => (s ? { name: 'Heal Health' } : null);
    w.labels = () => ({ maxSpellPoints: '120', money: '850', goldCost: '312', spellPointCost: '24', spellName: 'Mend' });
    w.rangeType = 2;
    w.element = 4;
    w.icon = 12;
    w.tip = 'Add effect (KeyA)';
    if (layer === 'editor') {
      w.tip = '';
      w.editor = new EffectSettingsEditorWindow({
        slot: { settings: { durationBase: 3, durationMod: 1, durationPerLevel: 2, magnitudeBaseLow: 5, magnitudeBaseHigh: 10,
          magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1 } },
        effect: { key: 'pinned', duration: true, chance: false, magnitude: true },
        entity: {},
      });
      w.editor.cost = () => 42;
      w.editor.descriptionRows = () => [{ text: 'Restores the health of the target.', center: true }];
    }
    if (layer === 'picker') {
      w.tip = '';
      w.picker = new ListPickerWindow({ items: PICKER_ITEMS, selectedIndex: 2 });
    }
    return w;
  });
}
