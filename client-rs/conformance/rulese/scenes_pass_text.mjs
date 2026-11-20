// ui/passText.js against the Rust: the season's, folios', stages' and challenges' words, the notices, an item's kind
// and name by its grant (the vocabularies' names handed over beside it) and a page's numeral.
import * as P from '../../../src/ui/passText.js';
import { PASS_CHALLENGES, PASS_ALL_GRANTS } from '../../../src/net/battlePassLaw.js';
import { TITLE_TEXT, AURA_TEXT } from '../../../src/ui/playerBadge.js';
import { ICON_TEXT } from '../../../src/ui/profileIcons.js';
import { GLYPH_LABEL } from '../../../src/ui/enhanced/enhancedAccount.js';
import { effectName } from '../../../src/ui/effectText.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
for (const s of ['s1', 's2', '']) {
  add('season', [s], [P.PASS_SEASON_TEXT[s]?.() ?? null, P.PASS_SEASON_LOOK[s]?.() ?? null]);
  for (const tr of ['free', 'premium', 'gold']) add('passFolioName', [s, tr], P.passFolioName(s, tr));
}
for (const st of ['tremor', 'halls', 'heart', 'void']) add('stage', [st], P.PASS_STAGE_TEXT[st]?.() ?? null);
for (const k of [...PASS_CHALLENGES.map((c) => c.key), 'tremor-nothing', 'foes', '', 'x-tremor-foes']) add('passChallengeText', [k], P.passChallengeText(k));
for (const [text, n] of [['Kill 100 foes', 100], ['x', 1], ['y', 12345], ['z', 0], ['w', 1.5]]) add('challenge', [text, n], P.PASS_EVENT_TEXT.challenge(text, n));
add('full', [], P.PASS_EVENT_TEXT.full());
const tables = { title: TITLE_TEXT, aura: AURA_TEXT, icon: ICON_TEXT, glyph: GLYPH_LABEL };
const lookup = (kind, key) => (tables[kind] ? (tables[kind][key] ?? null) : ['kill', 'portal', 'mount'].includes(kind) ? effectName(kind, key) : null);
const grants = [...PASS_ALL_GRANTS, 'title:nobody', 'aura:', 'icon:x:y', 'nocolon', 'kill:none', 'weird:thing', ':', ''];
for (const g of grants) {
  const i = g.indexOf(':');
  // the kind and key as passGrantName reads them, so the Rust's lookup answers what the vocabularies would
  const kind = g.slice(0, i), key = g.slice(i + 1);
  add('grant', [g, lookup(kind, key)], [P.passGrantKind(g), P.passGrantName(g)]);
}
for (const p of [0, 1, 2, 5, 6, 9, -1, 2.5]) for (const arabic of [false, true]) add('passPanelNumeral', [p, arabic], P.passPanelNumeral(p, arabic));
console.log(`rulese scenes_pass_text: ${write('scenes_pass_text.json')} cases`);
