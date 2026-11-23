// The Broker's weekly Panoply piece, proved by a character's home (server/src/homeBroker.js) against the account
// service's sale of it (server-account/src/panoplyServed.js): the page's own sale (systems/sigil/sigilBroker.js
// panoplySale) through its pack watch over the real home and the real service, under claims `on`. The piece of the
// week the account bought is taken once, into the first character that proves it. A forged piece, a piece the account
// never bought, a second copy and a week another character claimed are refused.
import { standHome } from '../homeHarness.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sigilStone } from '../../src/systems/gate/gateSpoils.js';
import { panoplySale, _resetOwed } from '../../src/systems/sigil/sigilBroker.js';
import { panoplyPieceById } from '../../src/systems/aetheric.js';
import { EG_PANOPLY_IDS, EG_SINK_EMBERS } from '../../src/net/eliteGates/egPay.js';
import { arenaWeekOf } from '../../src/net/arena/arenaLaw.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { proofTold } from '../../src/systems/proofTold.js';
import { REFUSED_WHY } from '../../src/systems/packRefusals.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { vaultPanoply } from '../../server-account/src/panoplyServed.js';

const UID = /^[0-9a-f]{16}$/;
const [HELM, CUIRASS] = EG_PANOPLY_IDS;
const STONE_KEY = stackKeyOf(sigilStone());
const embersIn = (/** @type {any[]} */ items) => items.filter((it) => stackKeyOf(it) === STONE_KEY).reduce((n, it) => n + (it.stackCount ?? 1), 0);
const settle = () => new Promise((r) => setTimeout(r, 60));
const weekNow = () => arenaWeekOf(Math.floor(Date.now() / 1000));

/** A home under claims `on` with 40 embers, a page over it, its HUD lines, and the account's sink rows. */
async function stood() {
  _resetOwed();
  const H = await standHome('on', { items: [{ ...sigilStone(), stackCount: 40 }] });
  const db = H.S.env.DB;
  const account = (await db.prepare('SELECT player FROM realm_characters WHERE id = ?1').bind(H.a.character).first()).player;
  const entity = { isPlayer: true, items: structuredClone(JSON.parse(H.home.held.save).items), wagonItems: [], bagItems: [] };
  /** @type {string[]} */
  const lines = [];
  _resetNotifyForTests();
  registerPresenter({ hudText: (text) => (lines.push(text), true) });
  let q = 0;
  setPackHome(
    {
      pack: async (/** @type {any} */ asks) => {
        const at = ++q;
        await H.send({ t: 'pack', q: at, ...asks });
        const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === at);
        return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
      },
    },
    entity,
    { later: () => {} },
  );
  /** The account's sale of `piece` in week `wk`, as egSink writes it. */
  const sold = (/** @type {string} */ piece, wk = weekNow(), ci = null) =>
    db.prepare('INSERT INTO eg_sink (account, wk, piece, at, ci) VALUES (?1, ?2, ?3, 0, ?4)').bind(account, wk, piece, ci).run();
  const claim = async (wk = weekNow()) => (await db.prepare('SELECT ci FROM eg_sink WHERE account = ?1 AND wk = ?2').bind(account, wk).first())?.ci ?? null;
  /** Her sale as the page makes it, the service answering it held. */
  const buy = (/** @type {string} */ piece) =>
    panoplySale(piece, { items: entity.items, buy: async () => ({ ok: true, data: { ok: true, piece, week: weekNow() } }), settle: async () => ({ ok: false }), mint: panoplyPieceById, save: () => {}, account: 'the-account' });
  return { ...H, entity, lines, sold, claim, buy };
}

test("panoply: the week's piece the account bought is the server's, claimed by this character, and its save holds it", async () => {
  const H = await stood();
  await H.sold(HELM);
  const r = await H.buy(HELM);
  assert.equal(r.ok, true);
  await settle();
  const piece = H.entity.items.find((it) => it === r.item);
  assert.ok(piece && UID.test(piece.uid), 'the piece stands in the pack under the id its home gave it');
  assert.deepEqual([H.lines, H.home.held.flags ?? null], [[], null], 'nothing taken back, nothing counted');
  assert.equal(await H.claim(), H.a.character, "the week's row is this character's");
  assert.equal(embersIn(H.entity.items), 40 - EG_SINK_EMBERS);
  const saved = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: H.entity.items });
  assert.ok(saved.items.some((/** @type {any} */ it) => it.uid === piece.uid), 'a save holds it');
});

test('panoply: a forged piece, a second copy, a piece never bought and a week another character claimed are refused', async () => {
  const H = await stood();
  await H.sold(HELM);
  // the right id on a piece made stronger: refused by its print, and the week is still nobody's
  const forged = { ...panoplyPieceById(HELM), name: 'The Forged Helm' };
  H.entity.items.push(forged);
  proofTold(forged, 'panoply', { p: HELM });
  assert.equal(await packRead(), 1);
  assert.equal(H.entity.items.includes(forged), false);
  assert.ok(H.lines.splice(0)[0]?.endsWith(REFUSED_WHY.panoply));
  assert.equal(await H.claim(), null, 'a forged piece claims nothing');
  // the honest piece, then a second copy of it
  assert.equal((await H.buy(HELM)).ok, true);
  await settle();
  assert.deepEqual(H.lines.splice(0), []);
  const again = panoplyPieceById(HELM);
  H.entity.items.push(again);
  proofTold(again, 'panoply', { p: HELM });
  await packRead();
  assert.equal(H.entity.items.includes(again), false, 'one piece a week');
  assert.ok(H.lines.splice(0)[0]?.endsWith(REFUSED_WHY.spent));
  // a piece the account never bought, and last week's piece that another character holds
  await H.sold(CUIRASS, weekNow() - 1, 'r0123456789abcdef0123');
  const never = panoplyPieceById(CUIRASS);
  H.entity.items.push(never);
  proofTold(never, 'panoply', { p: CUIRASS });
  await packRead();
  assert.equal(H.entity.items.includes(never), false);
  assert.ok(H.lines.splice(0)[0]?.endsWith(REFUSED_WHY.panoply));
  assert.equal(await H.claim(weekNow() - 1), 'r0123456789abcdef0123', "another character's claim stands");
  assert.deepEqual(H.home.held.flags, { 'item-panoply': 2, 'item-spent': 1 });
});

test("panoply: the service's law - this week's piece or last week's, the newest first, claimed once; a checkout gone or a body it cannot read answers no piece", async () => {
  const H = await stood();
  const db = H.S.env.DB;
  const ctx = { db, nowS: Math.floor(Date.now() / 1000) };
  const me = await db.prepare('SELECT lease, lease_epoch AS epoch FROM realm_characters WHERE id = ?1').bind(H.a.character).first();
  const ask = (/** @type {string} */ p, o = {}) => vaultPanoply(ctx, {}, { id: H.a.character, lease: me.lease, epoch: me.epoch, p, ...o });
  const wk = arenaWeekOf(ctx.nowS);
  assert.deepEqual(await ask(HELM), { none: true }, 'nothing bought');
  await H.sold(HELM, wk - 2);
  assert.deepEqual(await ask(HELM), { none: true }, 'two weeks ago is past the claim');
  await H.sold(HELM, wk - 1);
  await H.sold(HELM, wk);
  assert.deepEqual(await ask(HELM), { wk }, 'the newest');
  assert.deepEqual(await ask(HELM), { wk }, 'asked again, the same claim');
  assert.equal(await H.claim(wk - 1), null, "last week's stays free");
  assert.deepEqual(await ask(HELM, { lease: 'f'.repeat(32) }), { error: 'stale' });
  assert.deepEqual(await ask('panoply-nothing'), { error: 'body' });
  assert.deepEqual(await ask(HELM, { epoch: -1 }), { error: 'body' });
});
