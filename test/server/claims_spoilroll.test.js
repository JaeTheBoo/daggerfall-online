// A receipt's roll, asked through the home's own spoils door under `claims on` (server/src/homeSpoils.js spoilAsked):
// the home keeps the roll the game server answered, so a piece of it arrives as the roll made it. A page that calls the
// piece known is answered with the rolled record, and the save holds that record, never the page's word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome } from '../homeHarness.mjs';
import { mintDelveReceipt } from '../../src/net/delve/delveReceipt.js';
import { stacks } from '../../src/net/realm/pieceBook.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const { subtle } = globalThis.crypto;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const RELAY_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
const nowS = () => Math.floor(Date.now() / 1000);
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');

test('arrival power, a receipt asked of the home: a rolled piece called known arrives as rolled (mutants: the roll not kept)', { skip }, async () => {
  const H = await standHome('on', { items: [], goldPieces: 100 });
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const r = await mintDelveReceipt({ w: 'dungeon:m187853213', h: 0x1234abcd, n: 3, s: H.home.held.player, c: 0x5eed0d, t: 0 }, pair.privateKey, { subtle, nowS: nowS() });
  await H.send({ t: 'spoil', q: 1, p: 'delve', r });
  const spoiled = H.ws.last('spoiled');
  assert.equal(spoiled?.ok, true, JSON.stringify(spoiled));
  const piece = spoiled.ls.find((/** @type {any} */ p) => p.kind === 'item' && !stacks(p.item) && p.item.isIdentified !== true)?.item;
  assert.ok(piece, 'the roll holds a single piece not known');
  await H.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...piece, isIdentified: true } }] });
  const a = H.ws.last('packed').rs[0];
  assert.match(a.uid, /^[0-9a-f]{16}$/, JSON.stringify(a));
  const laid = H.kept().items.find((/** @type {any} */ x) => x.uid === a.uid);
  assert.equal(laid.isIdentified === true, false, 'as the roll made it');
  assert.equal(a.it?.isIdentified, false, 'told back as rolled');
});

test('arrival power, a receipt asked of the home, the home started again before the pack: the rolled piece called known and whole arrives as rolled (mutants: the roll not kept)', { skip }, async () => {
  const H = await standHome('on', { items: [], goldPieces: 100 });
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const r = await mintDelveReceipt({ w: 'dungeon:m187853213', h: 0x1234abcd, n: 3, s: H.home.held.player, c: 0x5eed0d, t: 0 }, pair.privateKey, { subtle, nowS: nowS() });
  await H.send({ t: 'spoil', q: 1, p: 'delve', r });
  const piece = H.ws.last('spoiled').ls.find((/** @type {any} */ p) => p.kind === 'item' && !stacks(p.item) && p.item.isIdentified !== true)?.item;
  assert.ok(piece, 'the roll holds a single piece not known');
  const R = await H.restart();
  H.homes.set(H.a.character, R.home);
  await H.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...piece, isIdentified: true, currentCondition: piece.maxCondition ?? piece.currentCondition } }] }, R.ws, R.home);
  const a = R.ws.last('packed').rs[0];
  assert.match(a.uid, /^[0-9a-f]{16}$/, JSON.stringify(a));
  const laid = JSON.parse(R.home.held.save).items.find((/** @type {any} */ x) => x.uid === a.uid);
  assert.deepEqual([laid.isIdentified === true, laid.currentCondition], [false, piece.currentCondition], 'as the roll made it');
});
