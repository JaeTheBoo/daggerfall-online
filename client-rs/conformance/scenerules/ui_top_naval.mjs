// The captain's page and sky words, the deck plan's refusals and the armour card's sums (crates/dfo-scenerules
// src/ui/top/captain_page.rs, deck_plan_window.rs, armour_card.rs).
import { perkWords, standingMeter, levelMeter } from '../../../src/ui/captainPage.js';
import { starKindWords, starStatWords, skySummary } from '../../../src/ui/captainTreeWindow.js';
import { fittingName, fittingCorners, placeRefusal } from '../../../src/ui/deckPlanWindow.js';
import { DECK_FITTINGS } from '../../../src/systems/naval/deckFittings.js';
import { CROWN_RANKS, crownRankOf } from '../../../src/systems/naval/captainLedger.js';
import { CAPTAIN_STARS, CAPTAIN_STATS } from '../../../src/systems/naval/captainTree.js';
import { PART_NAMES, struckCounts, overallArmour, tenth } from '../../../src/ui/armourCard.js';
import { STRUCK_BODY_PARTS } from '../../../src/combat/formulas.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const p of [null, {}, { yard: 0.1 }, { pay: 0.15 }, { offers: 1 }, { pay: 0.2, offers: 3, marque: true, admiralty: 1, seasoned: true, relief: true }, { yard: 0.125, pay: 0.05, offers: 2 }])
  c.add('perkWords', [p], perkWords(p));
for (const s of [-50, -1, 0, 10, 15, 49.5, 50, 119, 120, 249, 250, 999]) {
  const r = crownRankOf(s);
  c.add('standingMeter', [s, r.rank, Number.isFinite(r.at) ? r.at : null], standingMeter(s, r));
}
for (const st of [null, { level: 1, xp: 0, next: 1000 }, { level: 5, xp: 12345, next: 20000 }, { level: 30, xp: 5e6, next: null }, { level: 2, xp: 50, next: 40 }])
  c.add('levelMeter', [st], levelMeter(st));
for (const s of CAPTAIN_STARS) c.add('starKindWords', [s.kind, s.sec], starKindWords(s));
for (const k of [...CAPTAIN_STATS, 'odd']) for (const v of [-0.25, -0.005, 0, 0.06, 0.125, 2.5]) c.add('starStatWords', [k, v], starStatWords(k, v));
const ids = CAPTAIN_STARS.map((s) => s.id);
for (const held of [[], ids.slice(0, 5), ids.slice(5, 20), ids, ['helm', 'nope']]) c.add('skySummary', [held], skySummary(held));

const fits = DECK_FITTINGS.map(([m, k]) => [m, k]);
c.add('fittings', [fits], null);
for (const [m] of fits.concat([[1, 'x']])) c.add('fittingName', [m], fittingName(m));
for (const [x, z, yaw, fp] of [[0, 0, 0, [1, 1]], [2.5, -1, 3, [1.2, 0.8]], [1, 1, 'x', [0.05, 0.05]], [0, 0, 8, [2, 0.5]]]) c.add('fittingCorners', [x, z, yaw, fp], fittingCorners(x, z, yaw, fp));
const deck = { walkable: (x, z) => Math.abs(x) <= 2 && z >= -5 && z <= 5 };
const footprint = (m) => (m === 41815 ? [1, 0.6] : m === 41816 ? [0.4, 0.4] : null);
const others = [{ m: 41815, x: 0, z: 0, yaw: 0 }, { m: 41816, x: 1.5, z: 3, yaw: 4 }];
for (const at of [[3, 0], [0.3, 0.2], [0, 1.2], [1.8, 0.9], [1.5, 2.2], [0, -4], [-1.9, 4.9]])
  for (const me of [null, { m: 41815, yaw: 0 }, { m: 41815, yaw: 4 }, { m: 41816, yaw: 2 }, { m: 9, yaw: 0 }])
    c.add('placeRefusal', [at, me], placeRefusal(deck, at, others, me, footprint));

c.add('partNames', [], PART_NAMES);
c.add('struckCounts', [STRUCK_BODY_PARTS], struckCounts(STRUCK_BODY_PARTS));
for (const parts of [[0, 0, 0, 0, 0, 0, 0], [10, 20, 20, 35, 5, 30, 8], [1.5, 2, 3, 4, 5, 6, 7.25]])
  c.add('overallArmour', [parts, STRUCK_BODY_PARTS], overallArmour(parts, STRUCK_BODY_PARTS));
for (const x of [0, 1.25, 1.35, -1.25, 12.349, 1e-9]) c.add('tenth', [x], tenth(x));
console.log(`scenerules ui_top_naval: ${c.write('ui_top_naval.json')} cases`);
