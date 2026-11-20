// The automaps' button tips (crates/dfo-scenerules src/ui/automap): each {n} filled with its button's hotkey.
import { automapTooltipFor, exteriorAutomapTooltipFor, AUTOMAP_TOOLTIPS, EXTERIOR_AUTOMAP_TOOLTIPS, shortcutOrFallback, automapText } from '../../../src/ui/automap/automapText.js';
import { sequenceString } from '../../../src/systems/dialogShortcuts.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const bindings = [null, 'KeyM', 'Insert', 'PageUp', 'NumpadAdd'];
for (const b of bindings) {
  for (const r of [...Object.keys(AUTOMAP_TOOLTIPS), 'nope']) c.add('tip', [r, b], automapTooltipFor(r, b));
  for (const r of [...Object.keys(EXTERIOR_AUTOMAP_TOOLTIPS), 'nope']) c.add('extTip', [r, b], exteriorAutomapTooltipFor(r, b));
  for (const btn of ['AutomapMoveForward', 'AutomapRotateLeft', 'ExtAutomapZoomIn', 'NoSuchButton'])
    c.add('fallback', [btn, b], sequenceString(shortcutOrFallback(btn, b)));
}
c.add('text', ['automapToolTipForwardButton', ['AutomapMoveForward']], automapText('automapToolTipForwardButton', ['AutomapMoveForward']));
c.add('text', ['automapToolTipForwardButton', []], automapText('automapToolTipForwardButton', []));
c.add('text', ['youNote', []], automapText('youNote', []));
c.add('text', ['missing', []], automapText('missing', []));
console.log(`scenerules ui_automap: ${c.write('ui_automap.json')} cases`);
