// A Soul Trap on a foe the game server holds, played through the trapper's home with `claims` on. The game server rolls
// the trap as the foe falls and tells the trapper's home a `soul` event; the home fills the first empty gem, Azura's
// Star first, tells it as a numbered change, and the page lays it and says the home's word. An honest trapper keeps
// the soul through a checkpoint, even one the page took before it heard the change; a roll that misses fills nothing.
// A cheating page that fills its own gem, changes the soul's kind, or a batch that names another character or a
// soulless clockwork, keeps nothing. Over the real game server's foes and spells, the real home and vault.
import '../modsOff.js';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room, caster, castOf, ARENA2 } from './spellRoom.mjs';
import { liveTrap } from '../../game-server/src/itemSpells.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { openRealm, closeJudges } from '../../tools/lib/redHome.mjs';
import { createEmptySoulTrap } from '../../src/systems/shopStock.js';
import { createArtifact } from '../../src/systems/loot/loot.js';
import { readMagicDef } from '../../src/formats/magicDef.js';
import { placePieces } from '../../src/net/realm/pieceBook.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { soulTold, soulLeftToHome, setSoulHome } from '../../src/systems/soulHome.js';
import { SOUL_TRAP_TEXT } from '../../src/systems/mysticism.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { soulsLaid } from '../../server/src/homeServedPieces.js';
import { DFU_MAGIC_ITEMS } from '../dfuMagicItems.mjs';
import { pageOver } from '../pageOverHome.mjs';

const SOUL_TRAP = 62;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');

/** DFU's MAGIC.DEF, for Azura's Star (createArtifact's table). */
function dfuMagicDef() {
  const SIZE = 62;
  const buf = new Uint8Array(4 + DFU_MAGIC_ITEMS.length * SIZE);
  const v = new DataView(buf.buffer);
  v.setInt32(0, DFU_MAGIC_ITEMS.length, true);
  let o = 4;
  for (const r of DFU_MAGIC_ITEMS) {
    for (let i = 0; i < r.name.length && i < 31; i++) buf[o + i] = r.name.charCodeAt(i);
    o += 32;
    buf[o++] = r.type;
    buf[o++] = r.group;
    buf[o++] = r.groupIndex;
    for (let i = 0; i < 10; i++) {
      v.setInt8(o++, r.ench[i]?.[0] ?? -1);
      v.setInt8(o++, r.ench[i]?.[1] ?? -1);
    }
    v.setInt16(o, r.uses, true);
    o += 2;
    v.setInt32(o, r.value, true);
    o += 4;
    buf[o++] = r.material;
  }
  return buf;
}
const star = () => Object.assign(createArtifact(readMagicDef(dfuMagicDef()), 9), { uid: U(0x5a) });
const gem = (/** @type {number} */ n) => Object.assign(createEmptySoulTrap(), { uid: U(0x50 + n) });

const realm = skip ? null : await openRealm({ arena2: ARENA2 });
after(async () => {
  realm?.release();
  await closeJudges();
});

/**
 * A trapper on a real character home: its seat on the game server's room, whose events go to the home as the relay's
 * door hands them on. `kill(roll)` casts the trap on a held foe (its chance set to 50) and fells it with the room's dice
 * at `roll`; answers the events the seat was told.
 */
async function trapperWith(/** @type {any[]} */ items) {
  const c = await realm.character({ items });
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const seat = Object.assign(caster([0, 0, 0], [book.get(SOUL_TRAP)], 'trapper1'), { ci: c.id });
  /** @type {any[]} */
  const heard = [];
  openSeatEvents(seat, (/** @type {any} */ ev) => heard.push(ev));
  let at = 0;
  const kill = async (/** @type {number} */ roll, mobile = null) => {
    at += 10_000;
    f.dead = false;
    f.entity.health = f.entity.maxHealth;
    foes.rolls = () => 0.99;
    assert.deepEqual(foes.spells.cast(seat, castOf(seat, book.get(SOUL_TRAP), f, at / 10_000), at), { landed: 1 });
    liveTrap(f.entity).chance = 50;
    if (mobile != null) f.t = mobile;
    foes.rolls = () => roll;
    const from = heard.length;
    foes._land(f, seat, 1e9, at + 1000);
    return { evs: heard.slice(from).filter((ev) => ev.k === 'soul'), record: foes._record(f, at + 1000, true), f };
  };
  return { c, kill, heard };
}
const ownFrames = (/** @type {any} */ c) => c.H.ws.all('own');
const words = (/** @type {any} */ c) => c.H.ws.all('served').map((f) => f.a);
const soulIn = (/** @type {any} */ save, /** @type {string} */ uid) => (save.items ?? []).find((it) => it.uid === uid)?.trappedSoulType ?? null;

test('honest: a trap the roll takes fills the home\'s first empty gem, Azura\'s Star first, as a numbered change the page lays and a checkpoint keeps', { skip }, async () => {
  const { c, kill } = await trapperWith([gem(1), star()]);
  const { evs, record, f } = await kill(0.1);
  assert.deepEqual(evs.map(({ k, t, ok }) => ({ k, t, ok })), [{ k: 'soul', t: f.t, ok: 1 }], 'the game server rolled it and told the trapper');
  assert.equal(record.q, 100, 'the record carries the roll settled, so a page with no home fills by it');
  const page = c.save();
  await c.told(evs.map(({ k, t, ok }) => ({ k, t, ok })));
  assert.equal(soulIn(c.save(), U(0x5a)), f.t, 'the Star took the soul, first');
  assert.equal(soulIn(c.save(), U(0x51)), null, 'the gem waits empty');
  const ch = ownFrames(c).at(-1);
  assert.equal(ch.sp, 1);
  assert.deepEqual(ch.b.map((it) => it.uid), [U(0x5a)]);
  assert.deepEqual(words(c), ['trapSuccess']);
  // the page lays the change as its session lays every change, and its next checkpoint keeps the soul
  assert.equal(placePieces(page, ch), 1);
  const kept = await c.checkpoint(page);
  assert.equal(soulIn(kept, U(0x5a)), f.t, 'kept through the checkpoint');
  // a second soul goes in the gem
  const second = await kill(0.1);
  await c.told(second.evs.map(({ k, t, ok }) => ({ k, t, ok })));
  assert.equal(soulIn(c.save(), U(0x51)), f.t);
});

test('honest: a checkpoint the page took before it heard the change does not spend the soul', { skip }, async () => {
  const { c, kill } = await trapperWith([gem(1)]);
  const { evs, f } = await kill(0.1);
  const before = c.H.home.held.owned.tn;
  const page = c.save();
  await c.told(evs.map(({ k, t, ok }) => ({ k, t, ok })));
  const kept = await c.H.checkpoint(page, before);
  assert.equal(soulIn(kept, U(0x51)), f.t, 'the empty gem it sent is no soul spent');
});

test('honest: a roll that misses fills nothing and says so; with no empty gem the soul is said lost', { skip }, async () => {
  const { c, kill } = await trapperWith([gem(1)]);
  const missed = await kill(0.9);
  assert.deepEqual(missed.evs.map((ev) => ev.ok), [0]);
  assert.equal(missed.record.q, 0);
  await c.told(missed.evs.map(({ k, t, ok }) => ({ k, t, ok })));
  assert.equal(soulIn(c.save(), U(0x51)), null);
  assert.deepEqual(words(c), ['trapFail']);
  const none = await trapperWith([]);
  const taken = await none.kill(0.1);
  await none.c.told(taken.evs.map(({ k, t, ok }) => ({ k, t, ok })));
  assert.deepEqual(words(none.c), ['trapNoneEmpty']);
  assert.equal(ownFrames(none.c).filter((ch) => ch.sp).length, 0);
});

test('cheat: a gem the page fills with no event is put back empty', { skip }, async () => {
  const { c } = await trapperWith([gem(1)]);
  const page = c.save();
  page.items.find((it) => it.uid === U(0x51)).trappedSoulType = 25;
  const kept = await c.checkpoint(page);
  assert.equal(soulIn(kept, U(0x51)), null);
});

test('cheat: a soul the page turns to another kind is put back to the one the server rolled', { skip }, async () => {
  const { c, kill } = await trapperWith([gem(1)]);
  const { evs, f } = await kill(0.1);
  await c.told(evs.map(({ k, t, ok }) => ({ k, t, ok })));
  const page = c.save();
  page.items.find((it) => it.uid === U(0x51)).trappedSoulType = f.t === 30 ? 31 : 30;
  const kept = await c.checkpoint(page);
  assert.equal(soulIn(kept, U(0x51)), f.t);
});

test('cheat: an event naming another character fills nothing; a clockwork has no soul', { skip }, async () => {
  const { c, kill } = await trapperWith([gem(1)]);
  const other = await realm.character({ items: [gem(2)] });
  await c.H.home._events('aa00bb11cc22dd44', [{ s: 1, ci: other.id, k: 'soul', t: 25, ok: 1 }]);
  assert.equal(soulIn(c.save(), U(0x51)), null, 'the home takes only its own character\'s events');
  const dragon = await kill(0.1, DWARVEN_DRAGON_ID);
  assert.deepEqual(dragon.evs.map((ev) => ev.ok), [0], 'the game server takes no soul from a clockwork');
  await c.told([{ k: 'soul', t: DWARVEN_DRAGON_ID, ok: 1 }]);
  assert.equal(soulIn(c.save(), U(0x51)), null, 'and a dragon\'s soul said taken fills nothing');
  assert.deepEqual(words(c), []);
});

test('the law: a soul is laid only in an empty gem with an id, and the page says only the home\'s words', () => {
  const save = { items: [Object.assign(createEmptySoulTrap(), { uid: U(1), trappedSoulType: 7 }), createEmptySoulTrap(), Object.assign(createEmptySoulTrap(), { uid: U(2) })] };
  const { b, words: w } = soulsLaid(save, [{ k: 'soul', t: 9, ok: 1 }, { k: 'soul', t: 9, ok: 1 }, { k: 'soul', t: 9, ok: 0 }]);
  assert.deepEqual(b.map((it) => it.uid), [U(2)]);
  assert.deepEqual(w, ['trapSuccess', 'trapNoneEmpty', 'trapFail']);
  const said = [];
  const off = registerPresenter({ hudText: (t) => (said.push(String(t)), true) });
  try {
    assert.equal(soulTold({ w: 'soul', a: 'trapSuccess' }), true);
    assert.equal(soulTold({ w: 'soul', a: 'toString' }), false);
    assert.equal(soulTold({ w: 'gold', a: 'trapSuccess' }), false);
    assert.deepEqual(said, [SOUL_TRAP_TEXT.trapSuccess]);
  } finally {
    off?.();
  }
  setSoulHome(true);
  assert.equal(soulLeftToHome(true), true);
  assert.equal(soulLeftToHome(false), false, 'a peer\'s foe is still the page\'s to roll');
  setSoulHome(false);
  assert.equal(soulLeftToHome(true), false);
});

test('honest, the page over its home: the gem the home filled is laid in the page\'s pack, the home\'s word is said, and the page fills none of its own for a held foe', { skip }, async (t) => {
  const said = [];
  const off = registerPresenter({ hudText: (line) => (said.push(String(line)), true) });
  t.after(() => off?.());
  const { entity, told } = await pageOver(t, 'on', { items: [gem(1)] });
  assert.equal(soulLeftToHome(true), true, 'a home that holds the rules fills the gem');
  await told([{ k: 'soul', t: 9, ok: 1 }]);
  assert.equal(entity.items.find((it) => it.uid === U(0x51))?.trappedSoulType, 9);
  await told([{ k: 'soul', t: 9, ok: 0 }]);
  assert.deepEqual(said, [SOUL_TRAP_TEXT.trapSuccess, SOUL_TRAP_TEXT.trapFail]);
});
