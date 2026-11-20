// Small window rules (crates/dfo-scenerules): the trader waypoint's mark, the guild powers a save sends, the chapter
// roll's tokens and a cutscene's lines.
import { readVendorMarkIn } from '../../../src/ui/vendor/vendorMapMark.js';
import { guildPowersChanged } from '../../../src/ui/guild/guildRanksPage.js';
import { GUILD_POWERS_EDITABLE, guildPowersOf } from '../../../src/net/guild/guildLaw.js';
import { chapterRollTokens } from '../../../src/ui/chapterRoll.js';
import { tokensToLines } from '../../../src/ui/daedraSummonedWindow.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const long = 'L'.repeat(60);
for (const m of [null, 5, {}, { px: 10, py: 20 }, { px: 10, py: 20, label: 'Ebonheart traders', town: 'Ebonheart' }, { px: 3100, py: 2400, label: long, town: long }, { px: 1.5, py: 2 }, { px: -1, py: 0 }, { px: 10, py: 20, label: null, town: 7 }])
  for (const box of [{ x0: 0, y0: 0, w: 1000, h: 500 }, { x0: 3000, y0: 2000, w: 500, h: 500 }]) c.add('vendorMark', [m, box], readVendorMarkIn(() => m, box));
for (const n of [4, 6, 8]) {
  const def = guildPowersOf(null, n);
  const same = Object.fromEntries(GUILD_POWERS_EDITABLE.map((p) => [p, def[p]]));
  c.add('powersChanged', [same, n], guildPowersChanged(same, n));
  const edited = { ...same, [GUILD_POWERS_EDITABLE[0]]: [1, 2, 9], [GUILD_POWERS_EDITABLE[3]]: [], [GUILD_POWERS_EDITABLE[5]]: [0, 3] };
  c.add('powersChanged', [edited, n], guildPowersChanged(edited, n));
  c.add('powersChanged', [{}, n], guildPowersChanged({}, n));
}
for (const roll of [{ title: 'The Roll', lines: [] }, { title: 'Chapter of the Rose', lines: ['One.', 'Two lines here.'] }]) c.add('chapterRoll', [roll.title, roll.lines], chapterRollTokens(roll));
const toks = [[], [{ formatting: 'text', text: 'a' }], [{ formatting: 'text', text: 'a' }, { formatting: 'text', text: 'b' }, { formatting: 0 }, { formatting: 'text', text: 'c' }], [{ formatting: 0 }, { formatting: 0 }], [{ formatting: 'text' }, { formatting: 253 }]];
for (const ts of toks) c.add('tokensToLines', [ts], tokensToLines(ts));
console.log(`scenerules ui_misc: ${c.write('ui_misc.json')} cases`);
