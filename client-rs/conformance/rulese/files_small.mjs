// The small uncited files against the Rust (crates/dfo-rulese files): killEffects.js ghostOf, heldOut.js's registry,
// bookActs.js's wait count and words, cardPackAsk.js's buy ask and the cards an opening laid.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { ghostOf } from '../../../src/systems/killEffects.js';
import { holdOut, heldOutOf } from '../../../src/systems/item/heldOut.js';
import { bookAct, bookActWaits, bookWaitText } from '../../../src/systems/spell/bookActs.js';
import { buyPackAsked } from '../../../src/systems/card/cardPackAsk.js';
import * as acts from '../../../src/systems/realmActs.js';
import { setDeathHome } from '../../../src/systems/deathPenalty.js';
import { setHomeClaims } from '../../../src/systems/homeClaims.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
const src = (rel) => readFileSync(fileURLToPath(new URL(`../../../src/${rel}`, import.meta.url)), 'utf8');
/** A private const of a JS file, evaluated from its own text: `const NAME = <expr>;` up to the line's end. */
const privateConst = (rel, name, scope = {}) => {
  const m = new RegExp(`const ${name} = ([\\s\\S]*?);\\n(?=\\n|\\S)`).exec(src(rel));
  if (!m) throw new Error(`${rel}: no const ${name}`);
  return new Function(...Object.keys(scope), `return (${m[1]});`)(...Object.values(scope));
};

// killEffects.js ghostOf
const b = { archive: 210, record: 3, frame: 2, size: { w: 1.5, h: 2, z: 9 }, origin: [1, 2, 3, 4], dye: 'red', tint: [1, 0, 0], extra: 1 };
for (const v of [b, null, 0, {}, { ...b, archive: undefined }, { ...b, archive: null }, { ...b, archive: 0 }, { ...b, frame: undefined },
  { ...b, frame: null }, { ...b, origin: null }, { ...b, origin: 0 }, { ...b, origin: [1] }, { ...b, origin: { 0: 5, 1: 6, 2: 7 } },
  { ...b, origin: 'xyz' }, { ...b, size: {} }, { ...b, size: 0 }, { ...b, size: 'q' }, { ...b, dye: undefined, tint: undefined }, { archive: 1, size: { w: 1 }, origin: [] }])
  add('ghostOf', [v ?? null], ghostOf(v));

// heldOut.js: items are tokens; a window's reader answers a list of tokens, throws, or answers no list
{
  const items = Array.from({ length: 8 }, (_, i) => ({ i }));
  const ents = [{ items: [items[0], items[1]] }, { items: [] }, { items: 'x' }];
  const releases = [];
  const log = [];
  const read = (spec) => () => {
    if (spec === 'throw') throw new Error('x');
    if (spec === 'none') return 'nope';
    return spec.map((k) => (k == null ? null : items[k]));
  };
  const steps = [['hold', 0, [2, 3]], ['of', 0], ['hold', 0, [3, 1, 4, 4, null]], ['of', 0], ['hold', 1, [2]], ['of', 1], ['of', 0],
    ['hold', 0, 'throw'], ['hold', 0, 'none'], ['of', 0], ['release', 0], ['of', 0], ['release', 0], ['of', 0], ['hold', 2, [0, 5]],
    ['of', 2], ['release', 1], ['of', 0], ['of', 1], ['of', null]];
  for (const s of steps) {
    if (s[0] === 'hold') releases.push(holdOut(ents[s[1]], read(s[2])));
    else if (s[0] === 'release') releases[s[1]]();
    else log.push(heldOutOf(s[1] == null ? null : ents[s[1]]).map((it) => it.i));
  }
  add('heldOut', [steps, ents.map((e) => (Array.isArray(e.items) ? e.items.map((it) => it.i) : null))], log);
}

// bookActs.js: the count while a book act waits, against the realm's own wait (actWaiting)
{
  const pend = [];
  const e1 = { _online: true, chargenDone: true, skills: [], gold: 0 };
  const e2 = { _online: false, chargenDone: true, skills: [], gold: 0 };
  acts.setActHome({ act: (k, a, tracked) => new Promise((res) => pend.push({ res, tracked })) }, e1);
  const log = [];
  const look = (step) => log.push([step, acts.actWaiting(), bookActWaits(e1), bookActWaits(e2), bookActWaits(null)]);
  look('idle');
  const p1 = bookAct(e1, 'curseSpells', { x: 1 });
  look('asked');
  const p2 = bookAct(e2, 'curseSpells', { x: 2 });
  look('other');
  await p2;
  look('other answered');
  pend[0].res(pend[0].tracked({ ok: false, why: 'timeout' }, false));
  await p1;
  look('timed out');
  pend[0].tracked({ ok: false, why: 'nope' }, true);
  look('late');
  const p3 = bookAct(e1, 'curseSpells', { x: 3 });
  const p4 = bookAct(e1, 'curseSpells', { x: 3 });
  look('twice');
  pend[1].res(pend[1].tracked({ ok: false, why: 'nope' }, false));
  await p3;
  await p4;
  look('both');
  acts.setActHome(null);
  add('bookWaits', [], log);
  add('bookWaitText', [], bookWaitText());
  add('bookPaid', [], privateConst('systems/spell/bookActs.js', 'PAID'));
}

// cardPackAsk.js (the money act id `i` is realmActs.js doAct's own, random, and left out): the ask a pack's buy sends where the realm holds the purse, and the cards an opening laid
{
  const sent = [];
  acts.setActHome({ act: (k, a, tracked) => { sent.push([k, a]); return tracked({ ok: false, why: 'nope' }, false); } }, {});
  setDeathHome({});
  setHomeClaims({}, 'on');
  for (const quality of [0, 1, 7.4, 7.5, 20, 21, -3, NaN, '9', null, -0.4, -0]) {
    sent.length = 0;
    const r = await buyPackAsked({ chargenDone: true, skills: [], gold: 0 }, { quality, skills: {} });
    add('buyPackAsked', [quality], { sent: sent.map(([k, { i: _i, ...a }]) => [k, a]), ok: r.ok });
  }
  acts.setActHome(null);
  setDeathHome(null);
  setHomeClaims(null, 'off');
  const cardsOf = privateConst('systems/card/cardPackAsk.js', 'cardsOf');
  for (const pc of [null, {}, { n: [{ card: 'a' }, { card: 5 }, null, { x: 1 }], s: [['k', 2, 'i', { card: 'b' }], ['k', 0, 'i', { card: 'c' }], ['k', -1, 'i', { card: 'd' }], ['k', 1, 'i', null], ['k', 3, 'i', { card: 'e' }]] }])
    add('cardsOf', [pc], cardsOf(pc));
  // odd counts: a string or a bool is one card (Array(x) of a non-number), a count no whole number or past 2**32-1 throws
  for (const n of [2.5, '2', '0', true, 1e12, 2 ** 32, 4]) {
    const pc = { s: [['k', n, 'i', { card: 'f' }]] };
    let out;
    try { out = cardsOf(pc); } catch { out = 'throw'; }
    add('cardsOf', [pc], out);
  }
}
console.log(`rulese files_small: ${write('files_small.json')} cases`);
