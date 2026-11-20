// Part c's Mysticism and martial paths (crates/dfo-sysa): Open, Lock, Dispel, a spell ended by hand, the soul gems,
// Silence; and the fifteen martial specialisations' words, forms, choices and refusals, each run on the real JS for
// tests/c_magic.rs. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as my from '../../../src/systems/mysticism.js';
import * as mp from '../../../src/systems/martialPaths.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(2026);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

// ---- mysticism.js
for (const [t, s] of [[6, 0], [6, 1], [6, 3], [12, 255], [12, 511], [17, -1], [43, 255], [44, 255], [5, 255], [19, 255.5], [2, null]])
  add('isMysticism', [t, s], my.isMysticism({ type: t, subType: s }));
for (const it of [null, { artifact: true, worldTextureArchive: 432, worldTextureRecord: 20 }, { artifact: 1, worldTextureArchive: 432, worldTextureRecord: 20 }, { artifact: true, worldTextureArchive: 432, worldTextureRecord: 21 }])
  add('castBySkeletonKey', [it], my.castBySkeletonKey(it));
for (let i = 0; i < 80; i++) {
  const door = { currentLockValue: pick([0, 0, 5, 20, 40, -1]), state: pick(['start', 'end', 'moving']) };
  const lvl = int(0, 40);
  const key = R() < 0.2;
  const d1 = clone(door), d2 = clone(door);
  add('doorSpells', [door, lvl, key], [my.triggerOpen(d1, lvl, { castBySkeletonKey: key }), d1, my.triggerLock(d2, lvl), d2, my.triggerExteriorOpen(door.currentLockValue, lvl)]);
}
const kinds = ['shield', 'regenerate', 'levitate', 'silenced', 'openArmed', 'lockArmed', 'waterWalkingSilent', 'soulTrap', 'damageHealth', 'dishStamina', 'light'];
const effects = () => Array.from({ length: int(0, 7) }, () => {
  const a = { kind: pick(kinds), bundleId: pick([1, 2, 3, null, '2']), bundleName: pick(['!!Haste', 'Shield', '', undefined, '!']), bundleType: pick(['Spell', 'HeldMagicItem', 'Disease', undefined]) };
  if (R() < 0.1) a.ended = true;
  if (R() < 0.1) a.permanent = true;
  if (R() < 0.1) a.bundleDuel = true;
  if (R() < 0.2) a.bundleSelfCast = true;
  if (R() < 0.1) a.bundleAlly = 1;
  if (R() < 0.2) a.bundleIcon = int(1, 30);
  if (R() < 0.2) a.bundleSpellIndex = int(0, 9);
  if (a.kind === 'soulTrap') { a.chance = pick([30, 70, undefined, '50']); if (R() < 0.5) a.by = pick(['peer1', 7]); }
  return a;
});
for (let i = 0; i < 150; i++) {
  const e = { activeEffects: effects() };
  if (R() < 0.1) e.isSilenced = true;
  const live = my.liveBundles(e);
  const bid = pick([1, 2, 3, '2']);
  const e1 = clone(e), e2 = clone(e);
  const roll = R(), chance = int(0, 100), self = R() < 0.3;
  add('bundles', [e, bid, roll, chance, self], {
    live: clone(live),
    dispellable: my.dispellableBundles(live).map((b) => live.indexOf(b)),
    can: live.map((b) => my.canEndBundle(b)),
    dispel: [my.dispelBundle(e1, bid, { selfCast: self, roll01: roll, chance }), e1.activeEffects],
    end: [my.endBundle(e2, bid), e2.activeEffects],
    silenced: [my.isSilenced(e), my.silenceBlocksCast(e), my.silenceBlocksCast(e, { costsSpellPoints: false })],
    peerTrap: my.peerSoulTrapOf(e) ?? null,
  });
}
add('dispelNearby', [], (() => { const d = []; const got = my.dispelNearby([{ a: 1 }, null, { a: 2 }, 0, { a: 3 }], () => { const r = R(); d.push(r); return r < 0.5; }); return [d, got]; })());
const gem = (soul) => ({ group: 'MiscItems', templateIndex: 274, ...(soul === undefined ? {} : { trappedSoulType: soul }) });
const star = (soul) => ({ group: 'Jewellery', templateIndex: 1, enchantments: [{ type: 26, param: 9 }], ...(soul === undefined ? {} : { trappedSoulType: soul }) });
const other = () => ({ group: 'MiscItems', templateIndex: 5, trappedSoulType: 3 });
for (let i = 0; i < 120; i++) {
  const items = Array.from({ length: int(0, 5) }, () => pick([() => gem(pick([undefined, null, 3, 12, 42, 43, 60])), () => star(pick([undefined, null, 3, 60])), other])());
  const id = pick([3, 12, 42, 43, 60, -1, NaN]);
  const soul = pick([3, 7, 512, 60]);
  const only = R() < 0.2;
  const roll = R();
  const target = R() < 0.1 ? null : { activeEffects: R() < 0.8 ? [{ kind: 'soulTrap', chance: pick([40, 90, undefined]), ended: R() < 0.1 }] : [] };
  const i1 = clone(items), i2 = clone(items), i3 = clone(items);
  const removed = my.removeFilledTrap(i1, id);
  const filled = my.fillEmptyTrap(i2, soul, { azurasStarOnly: only });
  const att = my.attemptSoulTrap(target, soul, i3, roll, { azurasStarOnly: only });
  add('souls', [items, id, soul, only, roll, target], {
    found: [...my.enumerateFilledTraps(items)],
    removed: [removed, i1],
    filled: [filled ? i2.indexOf(filled) : null, i2],
    attempt: [{ allowDeath: att.allowDeath, alert: att.alert, filled: att.filled ? i3.indexOf(att.filled) : null }, i3],
    suffix: items.map((it) => my.soulTrapNameSuffix(it, (s) => (s === 12 ? 'Orc' : s === 3 ? '' : null))),
  });
}
add('mysticismText', [], [my.DISPEL_MAGIC_TEXT, my.SOUL_TRAP_TEXT, my.DOOR_SPELL_TEXT, my.silencedText(), my.pressButtonToFireSpellText(), my.endedSpellText('Haste'), [...my.ENDABLE_KINDS]].map(clone));

// ---- martialPaths.js
add('SIGNATURE_TECHNIQUES', [], mp.SIGNATURE_IDS.map((id) => ({ ...mp.SIGNATURE_TECHNIQUES[id] })));
add('MARTIAL_NUMBERS', [], clone(mp.MARTIAL_NUMBERS));
add('MARTIAL_PATHS', [], mp.MARTIAL_PATHS.map((p) => ({ id: p.id, skills: [...p.skills], forms: { ...p.forms }, name: p.name, passive: p.passive, technique: p.technique, rider: p.rider, words: mp.martialWords(p.id), rows: mp.martialPowerRows(p), about: mp.martialAboutRows(p), skillsText: mp.martialSkillsText(p) })));
add('martialWordsNone', [], [mp.martialWords('x'), mp.martialAboutRows(null), mp.signatureById('x'), mp.isSignatureTechnique('cyclone'), mp.isMartialPathId('toString'), mp.martialDeclinedText(), mp.martialDeclinedGrowthText()]);
const W = [29, 28, 31, 32, 33, 30];
for (let a = 25; a < 36; a++) for (let b = 27; b < 36; b++) if (R() < 0.3) add('martialOfPair', [a, b], mp.martialOfPair(a, b)?.id ?? null);
const others = [0, 1, 2, 3, 14, 16, 17, 18, 19, 20, 21, 22, 23];
for (let i = 0; i < 200; i++) {
  const pool = [...W, ...others].sort(() => R() - 0.5);
  const career = { primarySkills: pool.slice(0, 3), majorSkills: pool.slice(3, 6), minorSkills: pool.slice(6, 12) };
  const e = { isPlayer: R() < 0.9, career };
  if (R() < 0.15) e.peer = true;
  if (R() < 0.3) e.servedPlayer = true;
  if (R() < 0.6) e._online = true;
  else if (R() < 0.5) e.masterSkills = true;
  e.masteredSkills = [...new Set(Array.from({ length: int(0, 5) }, () => pick([...W, ...W, 0, 22])))];
  if (R() < 0.3) e.martialPath = pick([...mp.MARTIAL_PATHS.map((p) => p.id), 'bogus']);
  if (R() < 0.2) e.martialPrompted = true;
  const id = pick([...mp.MARTIAL_PATHS.map((p) => p.id), 'nope']);
  const fam = pick(['longBlade', 'archery', 'axe', 'blunt', 'handToHand', 'shortBlade', 'gun']);
  const c = { ...e };
  const choice = mp.chooseMartialPath(c, id);
  const open = mp.martialChoices(e);
  add('martialEntity', [e, id, fam], {
    possible: mp.martialPossible(e),
    mastered: mp.masteredWeapons(e),
    pathOf: mp.martialPathOf(e)?.id ?? null,
    choices: open.map((p) => p.id),
    refusal: mp.martialRefusal(e, id),
    choose: [choice, c.martialPath ?? null],
    next: mp.nextMartialChoice(e)?.id ?? null,
    choiceRows: mp.martialChoiceRows(e, id),
    choiceRowsAlone: mp.martialChoiceRows(e, id, { others: false }),
    openRows: [mp.martialOpenRows(open), mp.martialOpenRows(open, { growth: true })],
    held: mp.martialHeld(e)?.id ?? null,
    signature: mp.signatureFor(e, fam)?.id ?? null,
  });
}

console.log(`sysa c_magic: ${write('c_magic.json')} cases`);
