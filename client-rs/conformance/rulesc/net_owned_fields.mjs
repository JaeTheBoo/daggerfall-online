// A realm character's owned copy (net/realm/ownedFields.js) against crates/dfo-rulesc/src/net/realm/owned_fields.rs:
// fixtures/rulesc/net_owned_fields.json. Seeded saves read into copies, shifted and compared, the events' shapes, and
// the relay's mode words.
import * as O from '../../../src/net/realm/ownedFields.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [O.OWN_V, O.OWN_GROUPS, O.OWN_MODES, O.OWN_SERVER_GROUPS, O.OWN_EVENT_KINDS, O.OWN_DIFF_MAX, O.OWN_UNMEASURED_USES, O.OWN_SKILL_SLOTS, O.OWN_USES_MAX]);
const uid = (n) => n.toString(16).padStart(16, '0');
const saveOf = (seed) => {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const piece = () =>
    pick([
      () => ({ group: 'Currency', templateIndex: 276, stackCount: pick([1, 5, 40]) }),
      () => ({ group: 'MiscItems', templateIndex: 275, value: pick([10, 100]), stackCount: 1 }),
      () => ({ group: 'Weapons', templateIndex: pick([113, 114]), material: pick([0, 2, undefined]), stackCount: pick([1, 3, 0]) }),
      () => ({ group: 'Armor', templateIndex: 102, rarity: 'legendary', uid: uid(Math.floor(rnd() * 6)) }),
      () => null,
    ])();
  const list = () => Array.from({ length: Math.floor(rnd() * 6) }, piece);
  return {
    goldPieces: pick([0, 10, 500]),
    items: list(),
    ...(rnd() < 0.5 ? { wagonItems: list() } : {}),
    skills: Array.from({ length: 35 }, () => pick([5, 50, 100, 150])),
    skillUses: Array.from({ length: pick([0, 20, 35]) }, () => pick([0, 10, 3, 'x'])),
    masteredSkills: [pick([0, 3, 40, -1]), pick([4, 3, 1.5]), 2],
    level: pick([1, 20, 2.5]),
    maxHealth: pick([30, 100]),
    stats: { strength: pick([40, 50]), luck: pick([40, 60]), speed: '7' },
    spells: [pick([1, 2, 3]), pick([1, 4]), { name: pick(['Fire', 'Frost', 'Fé😀']), effects: [1, 2] }, 'x', null],
    factionRep: { ids: [1, pick([2, 3]), 'x', 40], rep: [pick([0, 5, -10]), 3, 9] },
  };
};
const saves = Array.from({ length: 60 }, (_, i) => saveOf(i + 1));
for (const s of saves.slice(0, 30)) add('ownOf', [s], O.ownOf(s));
for (let i = 0; i < 59; i++) {
  const own = O.ownOf(saves[i]);
  const { diffs, more } = O.ownDiff(own, saves[i + 1]);
  add('ownDiff', [own, saves[i + 1]], { diffs, more });
  add('ownGroupsApart', [saves[i], saves[(i * 7) % 60]], O.ownGroupsApart(saves[i], saves[(i * 7) % 60]));
  if (i % 2 === 0) {
    const before = O.ownOf(saves[(i + 3) % 60]),
      after = O.ownOf(saves[(i + 5) % 60]);
    const o = O.ownOf(saves[i]);
    const args = [structuredClone(o), before, after];
    O.ownShift(o, before, after);
    add('ownShift', args, o);
  }
}
// a copy with more differences than the cap
const big = { items: Array.from({ length: 70 }, (_, i) => ({ templateIndex: i, stackCount: 1 })) };
add('ownDiff', [O.ownOf({}), big], O.ownDiff(O.ownOf({}), big));
for (const m of mutants(O.ownOf(saves[0]), [null, 0, 2, [], {}, 'x'], 1)) add('ownValid', [m], O.ownValid(m));
const events = [
  { k: 'loot', gold: 5 },
  { k: 'loot', item: { templateIndex: 1 }, gold: 0 },
  { k: 'use', u: { 3: 4, 10: 2 } },
  { k: 'kill', t: 5, l: 3, hm: 1, tg: 4 },
  { k: 'beside', t: 5, l: 3 },
  { k: 'death' },
  { k: 'join', n: 'abcdef12' },
  { k: 'wear', worn: [uid(1)], n: 'abcdef12' },
  { k: 'spent', u: uid(5), c: 9, w: 3 },
  { k: 'crime', c: 1, w: 1 },
  { k: 'soul', u: uid(2) },
  { k: 'raised' },
];
for (const ev of events) for (const m of mutants(ev, [null, 0, 1, -1, 1.5, 2, 1e5, '', 'x', true, [], {}], 2)) add('ownEventValid', [m], O.ownEventValid(m));
add('ownEventValid', [null], O.ownEventValid(null));
const texts = [undefined, null, '', 'page', 'measure', 'server', 'skills:server', 'gold:server', 'gold:measure, items : page', 'fleet:server', 'fleet:server,guilds:page', 'fleet:server,gold:measure', 'gold', 'gold:measure:x', ' measure ', 'law:server, standing:server', 'x:y', ',', 'fleet:nope', 7, ['gold:measure', 'items:page']];
for (const t of texts) {
  add('ownModeRefusal', [t], O.ownModeRefusal(t));
  add('ownModesOf', [t], O.ownModesOf(t));
  add('heldGroupsOf', [t], O.heldGroupsOf(t));
}
for (const it of [{}, { templateIndex: 3 }, { templateIndex: 3, material: 2 }, { templateIndex: 1.5 }, { rarity: 'legendary', uid: uid(9) }, { stackCount: 4 }, { stackCount: -1 }, []])
  add('piece', [it], [O.pieceKeyOf(it), O.pieceCountOf(it)]);
console.log(`net_owned_fields: ${write('net_owned_fields.json')} cases`);
