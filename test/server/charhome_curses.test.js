// The curses held by the home under `ownMode` `curses:server`, with claims `on` (net/realm/curseBook.js): an infection
// the game server rolled is laid on the save the home holds; the page's effects pass but for the curses, so a curse
// or an infection no foe gave is dropped and one the home holds cannot be cured for free; a curse turns by the
// `curseTurn` act on the held clock's four days, judged by the game server's own judge. Without the word the page's
// effects pass as they always have.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { standHome, skew } from '../homeHarness.mjs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { CURSE_INFECTIONS, CURSE_KEYS, CURSE_TURN_HELD_MINUTES, cursesOver } from '../../src/net/realm/curseBook.js';
import { INFECTION, createInfection } from '../../src/systems/infection.js';
import { LYCANTHROPY_CURSE_KEY } from '../../src/systems/lycanthropy.js';
import { VAMPIRISM_CURSE_KEY } from '../../src/systems/vampirism.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { HELD_SETTERS } from '../../src/systems/heldFieldSetters.js';

const P = '0011223344556677';
const JUDGE_KEY = 'judge-key-for-the-curse-pins';
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
// the turn gives the curse's spell, which the judge reads off the game's files
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const WOLF = INFECTION.Werewolf;
/** A buff the page runs, which is the page's whatever the home holds. */
const BUFF = { kind: 'fortify', key: 'Fortify-Strength', magnitude: 10, roundsLeft: 30 };
const curses = (save) => (save.activeEffects ?? []).filter((a) => a.infection || a.kind === 'racialOverride');

/** A home holding the curses, its judge the game server's own, for a character of level 5. */
async function stood({ held = true } = {}) {
  const H = await standHome('on', { level: 5, activeEffects: [] });
  H.env.OWN_MODE = held ? 'curses:server' : '';
  H.env.GS_JUDGE_KEY = JUDGE_KEY;
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
      const body = await req.json();
      return Response.json(body.k === 'boot' ? { ok: true, set: {} } : judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx).body);
    },
  };
  let s = 0;
  const caught = (i = WOLF) => H.home._events(P, [{ s: ++s, ci: H.a.character, k: 'curse', i, r: -1 }]);
  let n = 100;
  const act = async (k, a = {}) => {
    await H.send({ t: 'do', n: ++n, k, a });
    return H.ws.all('did').at(-1);
  };
  return { ...H, caught, act };
}

test('curse book: the keys are the systems\' own', () => {
  assert.deepEqual([...CURSE_INFECTIONS].sort(), Object.values(INFECTION).sort());
  assert.deepEqual([...CURSE_KEYS].sort(), [LYCANTHROPY_CURSE_KEY, VAMPIRISM_CURSE_KEY].sort());
});

test('curses held: a foe\'s infection the server rolled is the home\'s, and the page shows it as it plays it (mutants: the event not laid; the page\'s view dropped; the home\'s word not kept)', async () => {
  const H = await stood();
  const was = H.kept();
  await H.caught();
  const kept = H.kept();
  const [inf] = curses(kept);
  assert.equal(inf?.infection, WOLF, 'the home laid the werewolf\'s infection');
  const { hm, ...plain } = inf;
  assert.ok(Number.isSafeInteger(hm), 'caught at a held minute');
  assert.deepEqual(plain, createInfection(WOLF, { day: Math.floor((was.classicMinutes ?? 0) / 1440), regionIndex: -1 }), 'as the page makes one');
  // the page has not heard yet: its save without it keeps it, and the page is told
  await H.checkpoint({ ...was, activeEffects: [BUFF] });
  assert.deepEqual(curses(H.kept()).map((a) => a.infection), [WOLF]);
  assert.ok(H.ws.all('ckd').at(-1).set?.activeEffects, 'the page is told its effects');
  // the page plays it: its dream, its buff; a page that moved the day it was caught keeps the home's day
  const played = { ...inf, dreamScheduled: true, dreamPlayed: true, startingDay: -40 };
  await H.checkpoint({ ...was, activeEffects: [BUFF, played] });
  const after = H.kept();
  assert.deepEqual(after.activeEffects[0], BUFF, 'the page\'s buff stands');
  const [now] = curses(after);
  assert.equal(now.dreamPlayed, true, 'the page\'s view of the dream stands');
  assert.equal(now.startingDay, inf.startingDay, 'the day it was caught is the home\'s');
  assert.equal(now.hm, hm);
});

test('curses held: a page that claims a curse or an infection no foe gave keeps neither, and its other effects pass (mutants: the curses not held; the page\'s curse kept)', async () => {
  const H = await stood();
  const was = H.kept();
  const wolf = { kind: 'racialOverride', permanent: true, racial: 'lycanthropy', key: LYCANTHROPY_CURSE_KEY, infectionType: 1, isTransformed: false, statMods: {}, skillMods: {} };
  await H.checkpoint({ ...was, activeEffects: [BUFF, wolf, createInfection(INFECTION.Vampirism, { day: 0 })], racialOverridePending: { key: WOLF, lycanthropy: 1, clan: 'none' } });
  const kept = H.kept();
  assert.deepEqual(kept.activeEffects, [BUFF], 'only the buff stands');
  assert.equal(kept.racialOverridePending ?? null, null, 'nor a turn the page marked');
});

test('curses held: a page that lifts a curse the home holds without the temple\'s rite keeps it (mutants: the home\'s ended word not kept; a held curse the page leaves out let go)', async () => {
  const H = await stood();
  await H.caught();
  const was = H.kept();
  const [inf] = curses(was);
  await H.checkpoint({ ...was, activeEffects: [{ ...inf, ended: true }] });
  assert.deepEqual(curses(H.kept()).map((a) => [a.infection, a.ended ?? false]), [[WOLF, false]], 'an ended word of the page\'s is not the home\'s');
  await H.checkpoint({ ...was, activeEffects: [] });
  assert.deepEqual(curses(H.kept()).map((a) => a.infection), [WOLF], 'nor is one the page leaves out');
});

test('curses held: a level 1 character, a cursed one, or one infected by the other beast catches nothing more (mutants: the level gate; the other strain\'s gate)', async () => {
  const low = await standHome('on', { level: 1, activeEffects: [] });
  low.env.OWN_MODE = 'curses:server';
  await low.home._events(P, [{ s: 1, ci: low.a.character, k: 'curse', i: WOLF, r: -1 }]);
  assert.deepEqual(curses(low.kept()), [], 'level 1 catches nothing');
  const H = await stood();
  await H.caught(INFECTION.Wereboar);
  await H.caught(WOLF);
  await H.caught(INFECTION.Vampirism);
  assert.deepEqual(curses(H.kept()).map((a) => a.infection), [INFECTION.Wereboar, INFECTION.Vampirism], 'the boar\'s bars the wolf\'s, not the vampire\'s');
});

test('curses not held: the page\'s effects pass whole and a foe\'s infection lays nothing, as before', { skip }, async () => {
  const H = await stood({ held: false });
  await H.caught();
  assert.deepEqual(curses(H.kept()), [], 'the event lays nothing');
  const was = H.kept();
  const mine = { ...createInfection(WOLF, { day: 3 }), hm: 0 };
  await H.checkpoint({ ...was, activeEffects: [BUFF, mine] });
  assert.deepEqual(H.kept().activeEffects, [BUFF, mine]);
  // the page's own infection, four days old on the held clock: the server turns no curse it does not hold
  skew.ms += ((CURSE_TURN_HELD_MINUTES + 60) * 5) * 1000;
  const no = await H.act('curseTurn');
  assert.equal(no?.ok, false, 'and no turn is asked of the server');
});

test('curses held: the turn waits out four days on the held clock, then turns the infection into its curse once; a page that turns itself turns nothing (mutants: the held minute not the home\'s; the days not counted; the turn kept twice)', { skip }, async () => {
  const H = await stood();
  await H.caught();
  const was = H.kept();
  // a page that turned on its own: its curse is dropped and the infection stands
  const self = { kind: 'racialOverride', permanent: true, racial: 'lycanthropy', key: LYCANTHROPY_CURSE_KEY, infectionType: 1, statMods: {}, skillMods: {} };
  const [inf] = curses(was);
  await H.checkpoint({ ...was, activeEffects: [{ ...inf, deployed: true, ended: true }, self] });
  assert.deepEqual(curses(H.kept()).map((a) => [a.kind, a.ended ?? false]), [['disease', false]], 'the page\'s own turn is not kept');
  // the page names a held minute of its own: the home's is read
  const soon = await H.act('curseTurn', { h: 10_000_000 });
  assert.equal(soon?.ok, false, `too soon on the held clock: ${JSON.stringify(soon)}`);
  skew.ms += ((CURSE_TURN_HELD_MINUTES + 60) * 5) * 1000;
  const did = await H.act('curseTurn');
  assert.equal(did?.ok, true, JSON.stringify(did));
  const turned = H.kept();
  const live = curses(turned).filter((a) => !a.ended);
  assert.deepEqual(live.map((a) => a.key), [LYCANTHROPY_CURSE_KEY], 'the curse is the home\'s');
  assert.deepEqual(curses(turned).filter((a) => a.infection === WOLF && !a.ended), [], 'and the infection is gone');
  const again = await H.act('curseTurn');
  assert.equal(again?.ok, false, 'a turn turns once');
});

test('curse book: cursesOver keeps the page\'s order and its own list when nothing moved', () => {
  holdGroups([]);
  const inf = { ...createInfection(WOLF, { day: 2 }), hm: 5 };
  const page = [BUFF, inf];
  assert.equal(cursesOver(page, [inf]), page, 'the page\'s own list');
  assert.deepEqual(cursesOver([inf, BUFF], [inf]), [inf, BUFF]);
  assert.deepEqual(cursesOver([BUFF], [inf]), [BUFF, inf]);
});

test('curses held: the page writes the effects it is told as its own live ones with the told curses laid in, and its curse marker with them (mutants: the told list written whole)', () => {
  const inf = { ...createInfection(WOLF, { day: 2 }), hm: 5 };
  const wolf = { kind: 'racialOverride', permanent: true, racial: 'lycanthropy', key: LYCANTHROPY_CURSE_KEY, infectionType: 1, statMods: {}, skillMods: {} };
  const entity = { activeEffects: [BUFF, inf] };
  HELD_SETTERS.activeEffects(entity, [wolf]);
  assert.deepEqual(entity.activeEffects, [BUFF, wolf], 'the live buff stands, the infection the home no longer holds goes');
  assert.deepEqual(entity.racialOverride, wolf, 'the marker the restore rebuilds');
  HELD_SETTERS.racialOverridePending(entity, null);
  assert.equal(entity.racialOverridePending, null);
});
