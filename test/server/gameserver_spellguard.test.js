// The server's guard on its spells: the record's book held to what the game sells and the spell maker makes, a frame
// that throws closing one seat and never a thread, a spell carried past the record, the caster's own power, the eye
// held to the body's side of a wall, a Transfer's gain, a reflection sent back, and each effect's kill its caster's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { WebSocket } from 'ws';
import { readGsCast, readGsGain, readGsReflect, carriedPart, encodeFrame, spellKey, GS_SPELL_INDEX_MAX, GS_MENDING_ROUND_MAX } from '../../src/net/gsWire.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { applySpell } from '../../src/systems/effects.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { vampireBookSpell } from '../../src/systems/vampirism.js';
import { lycanthropyBookSpell } from '../../src/systems/lycanthropy.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { recordStats, stockSheet } from '../../game-server/src/character.js';
import { heldBook, storedBook, carriedSpell, bookKey } from '../../game-server/src/spellBook.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { soldInShops } from '../../src/systems/spell/spellMaker.js';
import { REFLECT_WINDOW_MS } from '../../game-server/src/spells.js';
import { seatFrame, CLOSE_BAD_FRAME, THROWN_LOG_MS } from '../../game-server/src/seats.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { ARENA2, skip, CEMETERY, EYE, seeded, room, caster, castOf, unit, fx, ROT, HOLD, clientRig, fly } from './spellRoom.mjs';

const { subtle } = globalThis.crypto;

/** A record's spell that is no spell: the one that took a worker down. */
const BAD = { name: 'Bad', custom: true, rangeType: 1, element: 4, effects: 5 };
/** A made spell past every limit the maker sets: 900 damage held 1000 rounds. */
const FORGED = { name: 'Forged', custom: true, rangeType: 1, element: 4, effects: [fx(4, 0, { durationBase: 1000, magnitudeBaseLow: 900, magnitudeBaseHigh: 900 })] };
/** A made Levitate and Damage Health by touch: Levitate is the caster's alone, so the two share no range and any stands. */
const LEAP = { name: 'Leap and Strike', index: -2, custom: true, rangeType: 1, element: 4, effects: [fx(14, 255), fx(4, 0)] };
/** A made Spell Reflection on its caster, 50 in 100 for 10 rounds. */
const WARD = { name: 'Ward', element: 4, rangeType: 0, custom: true, effects: [fx(21, 255, { chanceBase: 50, chanceMod: 0, durationBase: 10, durationMod: 0 })] };
/** A made drain of Strength by touch, past any foe's Strength. */
const SAP = { name: 'Sap', custom: true, rangeType: 1, element: 4, effects: [fx(7, 0, { magnitudeBaseLow: 100, magnitudeBaseHigh: 100, durationBase: 20 })] };

/** A seat whose sheet is a record's: the server casts its player's own spells from it. */
function recordCaster(pos, spells, rid) {
  const seat = caster(pos, spells, rid);
  Object.assign(seat.sheet, { servedPlayer: true, _online: true });
  return seat;
}

/** A cast frame, as readGsCast hands it on, of the spell at place `k` with key `h`, from the seat's eye at foe `f`'s middle. */
function aimAt(seat, f, k, h, n = 1, extra = {}) {
  const p = seat.shadow.motor.pos;
  const eye = [p[0], p[1] + EYE, p[2]];
  const d = unit([f.ai.feet[0] - eye[0], f.ai.feet[1] + f.ai.height / 2 - eye[1], f.ai.feet[2] - eye[2]]);
  return readGsCast({ t: 'cast', n, k, h, e: eye, d, ...extra });
}

/** A save of a fresh character whose book holds `spells`. */
function saveWith(spells) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.level = 5;
  entity.spells = spells;
  return JSON.stringify(snapshotPlayer(entity));
}

test('book: a record restores to the book the server casts from - no spell that is no spell, and every made one held to the maker', { skip }, async () => {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const shock = spellsByIndex.get(8);
  const rez = resurrectionSpell();
  const vampire = { ...shock, name: 'Vampire Shock', tag: 'vampire', custom: true, minimumCastingCost: true };
  const offRange = { ...ROT, rangeType: 0 };
  const unmade = { ...ROT, effects: [fx(45, 255)] };
  const broken = [BAD, { ...ROT, effects: [null, fx(1, 0)] }, { ...ROT, effects: undefined }, { rangeType: 3, element: 4, effects: {} }, { ...ROT, effects: [fx(1, 0, { magnitudeBaseLow: NaN })] }, null];
  const { book, dropped, held } = heldBook([shock, ...broken, ROT, FORGED, rez, vampire, offRange, unmade], spellsByIndex);
  assert.equal(dropped, broken.length + 2, 'the spells that are none, a range its effect allows not, and an effect the maker offers not');
  assert.equal(held, 1, 'the forged one');
  assert.equal(book[0], shock, 'a stock spell stands as the record keeps it');
  assert.equal(bookKey(book[1]), spellKey(ROT), 'and a made one within the limits does what it did');
  const forged = book[2];
  assert.deepEqual([forged.effects[0].durationBase, forged.effects[0].magnitudeBaseLow, forged.effects[0].magnitudeBaseHigh], [60, 100, 100], 'held to the spinners');
  assert.equal(bookKey(forged), spellKey(FORGED), 'keyed as its record keyed it, so its cast still names it');
  assert.deepEqual(book.slice(3), [rez, { ...shock, name: 'Vampire Shock', custom: true }], 'a ready-made spell stands, and a stock copy keeps its name, not a tag or a price of its own');
  const stats = await recordStats(saveWith([BAD, shock, FORGED]), { arena2: ARENA2 });
  assert.deepEqual(stats.spells, { dropped: 1, held: 1 }, 'the restore counts them');
  assert.equal(stats.sheet.spells.length, 2);
  assert.equal(stats.sheet.servedPlayer, true, 'and the sheet\'s powers are its player\'s own');
  // a stock copy saved with a price of its own casts at its record's, and no spell the shops never sell stands
  const negation = spellsByIndex.get(55);
  const kept = heldBook([{ ...negation, custom: true, pvpKitCost: 1, minimumCastingCost: true }], spellsByIndex, stats.sheet).book[0];
  const cost = (s) => calculateCastCost(s, stats.sheet, { online: true }).sp;
  assert.equal(cost(kept), cost(negation), `${negation.name} at its own price, not 1`);
  const unsold = [...spellsByIndex.values()].filter((s) => !soldInShops(s));
  assert.ok(unsold.length > 10);
  assert.deepEqual([storedBook(unsold, spellsByIndex).length, heldBook(unsold, spellsByIndex, stats.sheet).book.length], [0, 0]);
});

test('book: a made spell whose effects share no range stands in the record\'s book, and the seat casts it as the maker made it', { skip }, async () => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const stats = await recordStats(saveWith([LEAP]), { arena2: ARENA2 });
  assert.deepEqual(stats.spells, { dropped: 0, held: 0 });
  const seat = caster([0, 0, 0], []);
  seat.sheet = stats.sheet;
  seat.sheet.magicka = 1e4;
  const health = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, aimAt(seat, f, 0, spellKey(LEAP)), 1000), { landed: 1 });
  assert.ok(f.entity.health < health, 'its Damage Health landed');
});

test('book: a cast of a dropped spell is refused, and a forged one lands no more than the maker allows', { skip }, async () => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const stats = await recordStats(saveWith([BAD, FORGED]), { arena2: ARENA2 });
  const seat = caster([0, 0, 0], []);
  seat.sheet = stats.sheet;
  seat.sheet.magicka = 1e4;
  assert.deepEqual(foes.spells.cast(seat, aimAt(seat, f, 0, spellKey(BAD)), 1000), { refused: 'not in the book' });
  const health = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, aimAt(seat, f, 0, spellKey(FORGED), 2), 5000), { landed: 1 });
  const dealt = health - f.entity.health;
  assert.ok(dealt > 0 && dealt <= 100 + seat.sheet.level, `it dealt ${dealt}, not 900`);
  const rounds = Math.max(0, ...f.entity.activeEffects.map((a) => a.roundsRemaining ?? 0));
  assert.ok(rounds <= 60 + seat.sheet.level, `it holds ${rounds} rounds, not 999`);
});

test('seats: a frame whose handling throws closes that seat alone, logged once a while', () => {
  const lines = [];
  const closed = [];
  const seat = { name: 'Thrower', roomKey: CEMETERY, left: false, shadow: {}, log: (l) => lines.push(l), close: (code, why) => closed.push([code, why]) };
  const rooms = { get: () => ({ foes: { spells: { cast: () => { throw new TypeError('number 5 is not iterable'); } } } }) };
  const cast = JSON.stringify({ t: 'cast', n: 1, k: 0, h: 1, d: [0, 0, 1] });
  assert.equal(seatFrame(rooms, seat, cast), undefined);
  assert.equal(seatFrame(rooms, seat, cast), undefined, 'and again: the thread goes on');
  assert.deepEqual(closed, [[CLOSE_BAD_FRAME, 'frame threw'], [CLOSE_BAD_FRAME, 'frame threw']]);
  assert.equal(lines.length, 1, `one line in ${THROWN_LOG_MS} ms`);
  assert.match(lines[0], /^frame: 1 threw, the last from Thrower in dungeon:m131233: TypeError: number 5 is not iterable/);
});

const until = async (ok, ms = 15_000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 20))) if (ok()) return true;
  return ok();
};

/** A socket that sends `hello` once open, with every frame it gets, its welcome and the code it closed with. */
function opened(port, hello) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const s = { ws, frames: [], code: null };
  ws.on('error', () => {});
  ws.on('close', (code) => (s.code = code));
  s.welcome = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      s.frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    ws.on('close', (code) => reject(new Error(`closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify(hello)));
  return s;
}

test('game server: a room worker restores a record holding a spell that is none, and its casts take no seat down', { skip }, async (t) => {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url'), { subtle });
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const save = saveWith([BAD, spellsByIndex.get(8)]);
  const service = createServer((req, res) => {
    req.resume();
    req.on('end', () => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ seq: 1, save })));
  });
  await new Promise((resolve) => service.listen(0, '127.0.0.1', resolve));
  t.after(() => service.close());
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, workers: 1, setup: { arena2: ARENA2, accountUrl: `http://127.0.0.1:${service.address().port}` }, foes: true, log: (l) => logs.push(l) });
  t.after(() => gs.close());
  const tokenOf = (s, ci) => mintToken({ s, n: s, k: 'linked', ad: 'gs', rc: 1, ci }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const one = opened(gs.port, { t: 'hello', tok: await tokenOf('acct-one', 'r0123456789abcdef0001'), room: CEMETERY, id: 'relay0001' });
  const two = opened(gs.port, { t: 'hello', tok: await tokenOf('acct-two', 'r0123456789abcdef0002'), room: CEMETERY, id: 'relay0002' });
  await Promise.all([one.welcome, two.welcome]);
  assert.ok(logs.some((l) => l.includes('1 spells dropped')), logs.join('\n'));
  const still = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
  one.ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, still, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
  for (let n = 1; n <= 3; n++) one.ws.send(JSON.stringify({ t: 'cast', n, k: 0, h: spellKey(BAD), d: [0, 0, 1] }));
  await new Promise((r) => setTimeout(r, 500));
  const three = opened(gs.port, { t: 'hello', tok: await tokenOf('acct-three', 'r0123456789abcdef0003'), room: CEMETERY, id: 'relay0003' });
  await three.welcome;
  assert.deepEqual([one.code, two.code], [null, null], 'every seat on the worker stands');
  one.ws.close();
  assert.ok(await until(() => logs.some((l) => l.startsWith('left: acct-one'))), logs.join('\n'));
  two.ws.close();
  three.ws.close();
});

test('cast: the seat casts only what its record\'s book holds, and of the spells a frame carries a curse\'s stock spell alone', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const shock = book.get(8);
  const paralysis = book.get(50);
  const seat = recordCaster([0, 0, 0], []);
  const aim = (spell, n) => aimAt(seat, f, 0, spellKey(spell), n, carriedPart(spell));
  const health = f.entity.health;
  assert.deepEqual(carriedPart(shock), { s: 8 }, 'a stock spell by its index');
  assert.deepEqual(foes.spells.cast(seat, aim(shock, 1), 1000), { refused: 'not in the book' }, 'a stock spell the book lacks');
  const forged = aim(FORGED, 2);
  assert.deepEqual(forged.m.effects.length, 1, 'a made spell by its numbers');
  assert.deepEqual(foes.spells.cast(seat, forged, 5000), { refused: 'not in the book' }, 'and a made one');
  assert.equal(f.entity.health, health, 'neither landed');
  // a vampire's copy of Khulari's Paralysis, as the realm writes it into a book after a curse caught in the room
  assert.deepEqual(foes.spells.cast(seat, aim(vampireBookSpell(paralysis), 3), 9000), { landed: 1 }, 'a curse\'s spell');
  assert.deepEqual(foes.spells.cast(seat, { ...aim(vampireBookSpell(paralysis), 4), h: (spellKey(paralysis) ^ 1) >>> 0 }, 13000), { refused: 'not in the book' }, 'a key the numbers do not make');
  // the frames as the seat reads them (readGsCast), none cast
  assert.equal(carriedSpell(aim(vampireBookSpell(paralysis), 5), spellKey(paralysis), book), paralysis, 'cast as the stock spell');
  assert.equal(carriedSpell({ s: 50 }, spellKey(paralysis), book), null, 'a curse\'s spell rides as the copy the curse gives, never by its index');
  const were = lycanthropyBookSpell(book.get(92));
  assert.equal(carriedSpell(aim(were, 6), spellKey(were), book), null, 'the werebeast\'s own is no spell the shops sell');
  const copy = { ...shock, custom: true };
  assert.equal(carriedSpell(aim(copy, 7), spellKey(copy), book), null, 'a made copy of a stock spell no curse grants');
  const recordless = caster([0, 0, 0], []);
  assert.deepEqual(foes.spells.cast(recordless, aimAt(recordless, f, 0, spellKey(paralysis), 1, carriedPart(vampireBookSpell(paralysis))), 1000), { refused: 'not in the book' }, 'a seat with no record still casts nothing');
  assert.match(foes.spells.summary(seat), /^1 casts, 1 landed, 3 refused, .*1 past the record's book$/);
});

test('gs wire: what a cast carries is bounded, and a gain and a reflect read only whole', () => {
  const base = { t: 'cast', n: 1, k: 0, h: 1, d: [1, 0, 0] };
  const row = new Array(13).fill(1);
  assert.deepEqual(readGsCast({ ...base, m: { r: 1, e: 4, f: [row] } }).m.effects[0].type, 1);
  assert.equal(readGsCast({ ...base, o: 1 }).o, true);
  for (const bad of [{ s: -1 }, { s: GS_SPELL_INDEX_MAX }, { s: 1, m: { r: 1, e: 4, f: [row] } }, { m: { r: 5, e: 4, f: [row] } }, { m: { r: 1, e: 4, f: [] } }, { m: { r: 1, e: 4, f: [row, row, row, row] } }, { m: { r: 1, e: 4, f: [[1, 2]] } }, { m: { r: 1, e: 4, f: [row.map(() => 1e9)] } }, { o: 2 }]) {
    assert.equal(readGsCast({ ...base, ...bad }), null, JSON.stringify(bad).slice(0, 60));
  }
  assert.deepEqual(carriedPart({ ...ROT, effects: [fx(1, 0), fx(2, 0), fx(3, 0), fx(4, 0)] }), {}, 'a spell the frame cannot carry goes with none');
  assert.deepEqual(readGsGain({ t: 'gain', h: 7 }), { h: 7, f: 0, m: 0, r: null, rn: 0, mr: 0 });
  assert.deepEqual(readGsGain({ t: 'gain', m: 3, r: 'battlemage', rn: 40 }), { h: 0, f: 0, m: 3, r: 'battlemage', rn: 40, mr: 0 });
  assert.deepEqual(readGsGain({ t: 'gain', h: 6, mr: 2 }), { h: 6, f: 0, m: 0, r: null, rn: 0, mr: 2 }, 'a round of Titan\'s Mending');
  for (const bad of [{}, { h: -1 }, { f: 0.5 }, { h: 2e6 }, { m: -2 }, { r: 'necromancer' }, { rn: 4 }, { r: 'trickster', rn: 1.5 }, { h: 6, mr: 0 }, { h: 6, mr: GS_MENDING_ROUND_MAX + 1 }, { h: 6, mr: 1.5 }, { m: 6, mr: 1 }]) assert.equal(readGsGain({ t: 'gain', ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsReflect({ t: 'reflect', i: 2, sp: 8 }), { i: 2, sp: 8 });
  assert.deepEqual(readGsReflect({ t: 'reflect', i: 2, sp: 8, xs: 1 }), { i: 2, sp: 8, xs: true });
  for (const bad of [{ i: -1, sp: 8 }, { i: 2 }, { i: 2, sp: GS_SPELL_INDEX_MAX }, { i: 0, sp: 8, xs: 1 }]) assert.equal(readGsReflect({ t: 'reflect', ...bad }), null, JSON.stringify(bad));
});

const D = SKILLS.Destruction;
/** A mage of level 20 whose Destruction is mastered and stands at `raw`, as its client holds it online. */
function mage(raw) {
  const p = structuredClone(playerEntity);
  const stats = { strength: 50, intelligence: 80, willpower: 60, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
  const career = buildCustomCareer({ name: 'Mage', hp: 8, stats, skills: [D, SKILLS.Restoration, SKILLS.Alteration, SKILLS.Mysticism, SKILLS.Illusion, SKILLS.Thaumaturgy, SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking] });
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  p.skills[D] = 100;
  assert.equal(masterSkill(p, D).ok, true);
  p.skills[D] = raw;
  return p;
}

test('power: the server rolls a record\'s spell as its client does on the online lane, past 100 in its school', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const client = mage(180);
  const { sheet } = await recordStats(JSON.stringify(snapshotPlayer(client)), { arena2: ARENA2 });
  const dealt = (casterEntity, spell, online) => {
    const had = Object.hasOwn(globalThis, 'location') ? globalThis.location : undefined;
    globalThis.location = { search: online ? '?online' : '' };
    try {
      f.entity.health = f.entity.maxHealth;
      f.entity.activeEffects = [];
      let n = 0;
      applySpell(spell, 20, f.entity, { hurt: (d) => (n += d) }, seeded(3), { entity: casterEntity, sinks: {} });
      return n;
    } finally {
      if (had === undefined) delete globalThis.location;
      else globalThis.location = had;
    }
  };
  const peer = Object.assign(Object.create(Object.getPrototypeOf(sheet)), sheet, { servedPlayer: false });
  for (const index of [7, 8, 14]) {
    const spell = book.get(index);
    const mine = dealt(client, spell, true);
    assert.equal(dealt(sheet, spell, false), mine, `${spell.name}: the server's roll is the client's`);
    assert.ok(dealt(peer, spell, false) < mine, `${spell.name}: and more than a peer's stand-in rolls`);
  }
  const restored = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  restorePlayer(restored, snapshotPlayer(client), book);
  assert.equal(restored.peer, undefined, 'the client\'s own entity is no peer');
});

test('eye: a cast whose eye stands past a wall leaves from the body\'s own eye, for a touch, an area around it and a missile', { skip }, async () => {
  const { foes, used: [f] } = await room([[3.6, 0, 0]]);
  foes.rolls = () => 0.99;
  const touch = { ...ROT, effects: [fx(4, 0, { durationBase: 0 })] };
  const area = { ...touch, rangeType: 3 };
  const bolt = { ...touch, rangeType: 2, element: 0 };
  const seat = recordCaster([2.5, 0, 0], [touch, area, bolt]);
  const through = [3.4, EYE, 0];
  const at = (spell, n) => ({ ...castOf(seat, spell, f, n), e: through, d: [1, 0, 0] });
  const health = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, at(touch, 1), 1000), { landed: 0 }, 'the touch meets the wall');
  assert.deepEqual(foes.spells.cast(seat, at(area, 2), 5000), { landed: 0 }, 'the area stays on this side');
  assert.deepEqual(foes.spells.cast(seat, at(bolt, 3), 9000), { flew: true });
  fly(foes);
  assert.equal(f.entity.health, health, 'the missile left from this side, and the wall took it');
  seat.shadow.motor.pos.splice(0, 3, 2.9, 0, 3);
  f.ai.feet.splice(0, 3, 3.6, 0, 3);
  f.ai.feet[0] = 2.9;
  f.ai.feet[2] = 4.4;
  assert.deepEqual(foes.spells.cast(seat, { ...castOf(seat, touch, f, 4), e: [2.9, EYE, 3.6] }, 13000), { landed: 1 }, 'an eye near the body with no wall between is the client\'s');
});

test('gain: a Transfer on a foe the server runs gives its caster half to the seat once, and the client lands it on its player', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const leech = book.get(52);
  const seat = recordCaster([0, 0, 0], [leech, book.get(67)]);
  const health = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, leech, f), 1000), { landed: 1 });
  const taken = health - f.entity.health;
  assert.ok(taken > 0, 'the foe was drained');
  assert.deepEqual(seat.sent.filter((m) => m.t === 'gain'), [{ t: 'gain', h: taken }], 'the caster half, once');
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, book.get(67), f, 2), 5000), { landed: 1 });
  assert.ok(seat.sent.filter((m) => m.t === 'gain')[1].f > 0, 'an Energy Leech gives fatigue');
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.update(0.016, [0, 0, -6]);
    rig.host.gain({ t: 'gain', h: 7, f: 64 });
    rig.host.gain({ t: 'gain', h: -1 });
    assert.deepEqual(rig.given, [['health', 7], ['fatigue', 64]], 'through the player\'s own sinks, and a malformed one not at all');
  } finally {
    rig.host.stop();
  }
});

test('reflect: a foe\'s spell the server reflected goes back up once the chain reached it, and the server lands it on that foe once, if it reflected it lately', { skip }, async () => {
  await magicFiles({ arena2: ARENA2 });
  const rig = clientRig({ live: () => true });
  try {
    const foe = { entity: { level: 3 } };
    const verdicts = [];
    const reflected = (_spell, _level, _caster, ctx) => (verdicts.push(ctx?.reflectVerdict), { reflected: true });
    rig.host.landing({ i: 4, dmg: 0, sp: 8, sl: 3, rf: 1 })(foe, { applySpellToPlayer: reflected });
    rig.host.landing({ i: 4, dmg: 0, sp: 8, sl: 3, xs: true, rf: 1 })(foe, { applySpellToPlayer: () => ({ saved: true }) });
    rig.host.landing({ i: 4, dmg: 0, sp: 8, sl: 3, rf: 0 })(foe, { applySpellToPlayer: reflected });
    rig.host.landing({ i: 4, dmg: 0, sp: 8, sl: 3 })(foe, { applySpellToPlayer: reflected });
    assert.deepEqual(verdicts, [true, false, undefined], "the server's verdict stands in the chain's roll, where it rolled one");
    assert.deepEqual(rig.sent, [{ t: 'reflect', i: 4, sp: 8 }], 'a reflection the server rolled goes up; a save, and any the server did not reflect, do not');
    // The book moved since the server sent its reflected `harm`: the key still finds the spell.
    rig.player.spells.unshift({ ...ROT });
    const back = [];
    rig.host.landing({ i: 0, dmg: 0, bk: 0, bh: spellKey(rig.touch), sl: 5 })(null, { applySpellToPlayer: (spell) => back.push(spell) });
    assert.deepEqual(back, [rig.touch]);
  } finally {
    rig.host.stop();
  }
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  foes.rolls = () => 0.99;
  const seat = recordCaster([0, 0, 0], []);
  const shock = book.get(8);
  foes.nowMs = 1000;
  foes.spells._harm(seat, f, shock);
  const health = f.entity.health;
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 3 }), false, 'a spell it did not send');
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }), false, 'no reflection the server sees on the seat');
  assert.equal(f.entity.health, health);
  assert.match(foes.spells.summary(seat), /2 reflections refused$/);
  seat.sheet.activeEffects = [{ kind: 'spellReflection', chance: 50, ended: false, roundsRemaining: 10 }];
  foes.rolls = () => 0;
  foes.spells._harm(seat, f, shock);
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }), false, "a saved reflection its record casts none of: the page's word alone");
  seat.sheet.spells = [WARD];
  foes.spells._harm(seat, f, shock);
  foes.rolls = () => 0.99;
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }), true, 'a reflection in the record\'s saved effects, rolled by the server');
  assert.ok(f.entity.health < health, 'it landed on its caster');
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }), false, 'once');
  foes.spells._harm(seat, f, shock);
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }, 1000 + REFLECT_WINDOW_MS + 1), false, 'nor one sent long ago');
});

test('credit: each effect\'s rounds are its own caster\'s blows, and a drained stat\'s kill the drainer\'s', { skip }, async () => {
  const { foes, used: [f, g] } = await room([[1.2, 0, 0], [-1.2, 0, 0]]);
  foes.rolls = () => 0.99;
  const one = recordCaster([0, 0, 0], [ROT], 'seat0001');
  const two = recordCaster([0, 0, 0.2], [HOLD], 'seat0002');
  const by = [];
  const land = foes._land.bind(foes);
  foes._land = (foe, seat, dmg, nowMs) => (foe === f && dmg > 0 && by.push(seat?.rid ?? null), land(foe, seat, dmg, nowMs));
  foes.nowMs = 1000;
  assert.deepEqual(foes.spells.cast(one, castOf(one, ROT, f), 1000), { landed: 1 });
  assert.deepEqual(foes.spells.cast(two, castOf(two, HOLD, f), 1000), { landed: 1 });
  assert.equal(f.fxBy, two, 'the last spell to stick was the other one');
  by.length = 0;
  for (let t = 1; t <= 200; t++) foes.spells.step(1000 + t * 50, 0.05);
  assert.ok(by.length > 0 && by.every((rid) => rid === 'seat0001'), `each round of the burn is its caster's: ${by}`);
  // A drain leaves a stat at 1 at least; a stat that then reaches nothing kills, and the kill is the drainer's.
  const sapper = recordCaster([0, 0, 0], [SAP], 'seat0003');
  g.entity.stats.strength = 30;
  assert.deepEqual(foes.spells.cast(sapper, castOf(sapper, SAP, g), 20000), { landed: 1 });
  g.entity.stats.strength = 29;
  for (let t = 1; t <= 200 && !g.dead; t++) foes.spells.step(20000 + t * 50, 0.05);
  assert.equal(g.dead, true, 'drained to death');
  assert.equal(g.killedBy, sapper, 'by the seat whose drain took');
});

test('touch: a touch that met a body the server runs not says so, and the server lands it on none of its foes', { skip }, async () => {
  const rig = clientRig({ live: () => true });
  try {
    rig.puppet._ownFrom = 'peer0001';
    rig.magic.readySpell(rig.touch);
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true);
    assert.equal(rig.sent[0].o, 1, 'the cast says it met another\'s body');
    assert.ok(rig.hurt.length > 0, 'which the client lands as it always has');
  } finally {
    rig.host.stop();
  }
  const { foes, used: [f] } = await room([[1.2, 0, 0]]);
  foes.rolls = () => 0.99;
  const seat = recordCaster([0, 0, 0], [ROT]);
  const health = f.entity.health;
  assert.deepEqual(foes.spells.cast(seat, { ...castOf(seat, ROT, f), o: true }, 1000), { landed: 0 });
  assert.equal(f.entity.health, health, 'the foe in reach took nothing');
});

test('stream: a foe a pacify turned names no target, and the game files are the room\'s own, never the process\'s', { skip }, async () => {
  const { foes, used: [f] } = await room([[1.2, 0, 0]]);
  const seat = recordCaster([0, 0, 0], []);
  for (let t = 1; t <= 20; t++) foes.step(t * 50, new Map([['acct', seat]]));
  assert.equal(foes.frame(foes.nowMs, true).f.find((r) => r.i === f.i).g, seat.rid, 'a hostile foe names the seat it hunts');
  f.ai.isHostile = false;
  assert.equal(foes.frame(foes.nowMs, true).f.find((r) => r.i === f.i).g, '', 'a pacified one names none');
  assert.equal(await magicFiles(), null, 'no path given, no files: the room is told its path');
  assert.ok(foes.spells.book?.size > 0, 'the room read them from its level\'s own path');
  assert.equal(stockSheet().servedPlayer, undefined, 'a seat with no record casts as no one\'s own');
});
