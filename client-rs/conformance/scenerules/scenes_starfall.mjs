// The star's grant, its spoils' level and the Renown a star's record adopts (starfall.rs). starRewards.js keeps grant
// and adopt inside createStarRewards over its host; the cases below take its lines over the JS's own parts.
import { mintStarReceipt, readStarReceipt } from '../../../src/net/starfall/starReceipt.js';
import { starOk } from '../../../src/net/starfall/starfallLaw.js';
import { starSpoilsDay, STAR_SPOILS_TEXT } from '../../../src/systems/starfall/starSpoils.js';
import { spoilsLevel } from '../../../src/scenes/spoilsPool.js';
import { renownAnswer } from '../../../src/net/renownTracker.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const p of [0, 1, 5, 7.9, -3, NaN, '6', 2 ** 32 + 3, 1e10]) for (const cl of [undefined, 0, 1, 4, 5.5, 60, NaN])
  c.add('spoilsLevel', [p, cl ?? null], spoilsLevel(p, cl));

// starRewards.js grant's lines (who() the standing character, playerEntity.level its level)
const grant = (entry, who, myLevel) => {
  const rc = readStarReceipt(entry?.r);
  if (!rc) return undefined;
  const level = spoilsLevel(entry.ch === who ? (myLevel ?? 1) : Number(entry.lv) || rc.l || 1, rc.l);
  return { day: starSpoilsDay(rc.night, rc.star), acct: rc.s, seed: rc.c, night: rc.night, star: rc.star, level,
    text: STAR_SPOILS_TEXT.granted(), owner: entry.ch ?? null, kept: STAR_SPOILS_TEXT.kept(entry.nm) };
};
const valid = [];
for (let n = 20000; n < 20400 && valid.length < 3; n++) for (const k of [0, 1, 2, 3]) if (starOk(n, k) && valid.length < 3) valid.push([n, k]);
if (!valid.length) throw new Error('no star');
const subtle = globalThis.crypto.subtle;
const receipts = [];
for (const [n, k] of valid) for (const l of [1, 12, 40]) receipts.push(await mintStarReceipt({ n, k, s: 'acct_9', c: 123456 + l, l }, null, { subtle, nowS: 1_800_000_000 }));
receipts.push('j1.xx.', 'nope', null);
for (const r of receipts) for (const [ch, who] of [['ch1', 'ch1'], ['ch1', 'ch2'], [null, null], [undefined, null]])
  for (const lv of [undefined, 9, '3', 0]) for (const nm of [undefined, 'Ann']) {
    const entry = { r, ...(ch !== undefined ? { ch } : {}), ...(lv !== undefined ? { lv } : {}), ...(nm ? { nm } : {}) };
    c.add('starGrant', [entry, who, 20], grant(entry, who, 20) ?? null);
  }
// adopt's renown: the character that held the star's alone
const adopt = (data, who, said) => {
  if (data?.renown?.character !== who) return null;
  return renownAnswer({ ...data.renown, order: data.order ?? null }, data.renown.credited ?? 0, said);
};
const datas = [{}, { renown: { character: 'ch1', level: 5, rose: true, xp: 900, credited: 3, room: 40 }, order: 'sig' },
  { renown: { character: 'ch2', level: 5 } }, { renown: { character: 'ch1', level: 0.5, credited: -1, max: 1 } }, { renown: { character: null, level: 3, rose: true } }];
for (const d of datas) for (const who of ['ch1', null]) for (const said of [null, 4, 5]) c.add('starRenown', [d, who, said], adopt(d, who, said));
console.log(`scenerules scenes_starfall: ${c.write('scenes_starfall.json')} cases`);
