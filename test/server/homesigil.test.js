// A sigil's growth, proved by a character's home (server/src/homeSigil.js): a worn set piece drinks the Renown XP of a
// kill (systems/sigil/sigil.js drinkSigil) and its pack watch tells the rise under the kind `sigil`, over the real home,
// under claims `on`. A rise is kept to what held time earns at the account service's own bounds, times the catch-up
// for a piece behind its set: a report's worth banked, an hour's worth an hour. A rise past it, and any other change
// told with it, is put back. A drink while its rise is on the wire is asked again, and a save keeps what was proved.
import { standHome, skew } from '../homeHarness.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { brokerStock, brokerDay } from '../../src/systems/sigil/sigilBroker.js';
import { drinkSigil, setSigilOnline, setSigilRenown, SIGIL_XP_MAX } from '../../src/systems/sigil/sigil.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { PROVERS } from '../../server/src/homeProofs.js';
import { sigilProver, sigilEarnable, SIGIL_BOOK_PIECES } from '../../server/src/homeSigil.js';
import { RENOWN_XP_HOUR_MAX, RENOWN_XP_REPORT_MAX } from '../../src/net/renown.js';
import { CATCH_UP_MULT } from '../../src/systems/sigil/setReach.js';

const UID = /^[0-9a-f]{16}$/;

/** A home under claims `on` holding one set piece, a page over it with its Renown known, and the piece. */
async function stood() {
  const H = await standHome('on', { items: [brokerStock(brokerDay(Date.now()))[0].item] });
  const entity = { isPlayer: true, items: structuredClone(JSON.parse(H.home.held.save).items), wagonItems: [], bagItems: [] };
  setSigilOnline(true);
  setSigilRenown(20);
  /** @type {(() => void) | null} what happens while a frame is on the wire */
  let midFlight = null;
  let q = 0;
  setPackHome(
    {
      pack: async (/** @type {any} */ asks) => {
        const at = ++q;
        await H.send({ t: 'pack', q: at, ...structuredClone(asks) });
        midFlight?.();
        midFlight = null;
        const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === at);
        return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
      },
    },
    entity,
    { later: () => {} },
  );
  const piece = entity.items.find((it) => it.sigil);
  assert.ok(piece && UID.test(piece.uid), 'the piece stands under its id');
  const held = () => H.home.arrived.get(piece.uid)?.sigil?.xp ?? JSON.parse(H.home.held.save).items.find((/** @type {any} */ it) => it.uid === piece.uid)?.sigil?.xp;
  return { ...H, entity, piece, held, flying: (/** @type {() => void} */ fn) => (midFlight = fn) };
}

test("sigil: a worn piece's drink is the server's, a rise past what held time earns is put back, and held time earns it again", async () => {
  const H = await stood();
  drinkSigil(H.piece, 100);
  assert.equal(await packRead(), 1, 'asked at once');
  assert.deepEqual([H.held(), H.home.held.flags ?? null], [100, null], 'kept, nothing counted');
  // a report's worth at the catch-up's pace is what a fresh hour banks: past it, put back
  drinkSigil(H.piece, CATCH_UP_MULT * RENOWN_XP_REPORT_MAX + 3);
  await packRead();
  assert.deepEqual([H.piece.sigil.xp, H.held(), H.home.held.flags], [100, 100, { 'item-sigil': 1 }], 'put back to what the home holds');
  // an hour held: the bank is whole again, and no more than whole
  skew.ms += 3600_000;
  drinkSigil(H.piece, CATCH_UP_MULT * RENOWN_XP_REPORT_MAX);
  await packRead();
  assert.equal(H.held(), 100 + CATCH_UP_MULT * RENOWN_XP_REPORT_MAX);
  drinkSigil(H.piece, 300);
  await packRead();
  assert.deepEqual([H.piece.sigil.xp, H.home.held.flags], [100 + CATCH_UP_MULT * RENOWN_XP_REPORT_MAX, { 'item-sigil': 2 }], 'the bank spent');
});

test('sigil: a drink while its rise is on the wire is asked again under its proof, and a save keeps the last; another change told with it is put back', async () => {
  const H = await stood();
  skew.ms += 60_000;
  drinkSigil(H.piece, 40);
  H.flying(() => drinkSigil(H.piece, 50));
  assert.equal(await packRead(), 1);
  assert.deepEqual([H.piece.sigil.xp, H.held()], [90, 40], 'the home took the rise it was asked');
  assert.equal(await packRead(), 1, 'the second drink is asked at once');
  assert.equal(H.held(), 90);
  const saved = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: H.entity.items });
  assert.equal(saved.items.find((/** @type {any} */ it) => it.uid === H.piece.uid)?.sigil?.xp, 90, 'a save keeps it');
  // a name of the page's own with a drink: no sigil's rise alone, judged as any change of power is
  H.piece.name = 'My Own Helm';
  drinkSigil(H.piece, 10);
  await packRead();
  assert.deepEqual([H.piece.sigil.xp, H.piece.name === 'My Own Helm', H.home.held.flags], [90, false, { 'item-source': 1 }], 'refused as an unproved change is');
});

test("sigil: the prover's law - a rise alone, within the bank and the hour, each spent by the piece and its XP; a book of the newest pieces", () => {
  assert.equal(PROVERS.sigil, sigilProver);
  assert.equal(sigilEarnable(3600), RENOWN_XP_HOUR_MAX);
  assert.equal(sigilEarnable(-5), 0);
  const was = { ...structuredClone(brokerStock(brokerDay(Date.now()))[0].item), uid: '00000000000000a1' };
  const rose = (/** @type {number} */ xp, more = {}) => ({ it: { ...was, ...more, sigil: { ...was.sigil, xp } } });
  const at = (/** @type {number} */ seconds, book = null) => /** @type {any} */ ({ seconds, book });
  const t = 7200;
  const now = sigilEarnable(t);
  // a fresh piece banks a report's worth: its rise to the catch-up's pace of it
  const full = CATCH_UP_MULT * RENOWN_XP_REPORT_MAX;
  assert.deepEqual(sigilProver.power(at(t), rose(full), was), { id: `${was.uid}:${full}`, b: { p: [[was.uid, now]] } });
  assert.deepEqual(sigilProver.power(at(t), rose(full + 1), was), { no: 'sigil' });
  // a piece that drank to the mark has nothing left until time passes
  assert.deepEqual(sigilProver.power(at(t, { p: [[was.uid, now]] }), rose(1), was), { no: 'sigil' });
  assert.equal(sigilProver.power(at(t + 1, { p: [[was.uid, now]] }), rose(3), was)?.id, `${was.uid}:3`);
  // what is no rise of the sigil's alone is no word of this prover
  for (const [u, w] of /** @type {any[]} */ ([
    [rose(5, { name: 'Mine' }), was],
    [rose(0), was],
    [rose(SIGIL_XP_MAX + 1), was],
    [rose(5), null],
    [{ it: { ...rose(5).it, uid: 'nope' } }, was],
    [rose(5), { ...was, sigil: null }],
  ]))
    assert.equal(sigilProver.power(at(t), u, w), null);
  // the book keeps the newest pieces, each once
  const many = Array.from({ length: SIGIL_BOOK_PIECES }, (_, i) => [`${String(i).padStart(16, '0')}`, 0]);
  const p = /** @type {any} */ (sigilProver.power(at(t, { p: many }), rose(3), was))?.b?.p;
  assert.deepEqual([p.length, p.at(-1)[0], p[0][0]], [SIGIL_BOOK_PIECES, was.uid, many[1][0]]);
});
