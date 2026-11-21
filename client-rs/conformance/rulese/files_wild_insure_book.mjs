// net/wild/wildInsureBook.js against the Rust (crates/dfo-rulese files::wild_insure_book): the book's read of the
// policies, the card's line and offer, the Insure refusal, the act it sends and its answer, and the fall's spend. The
// door, realm and wallet are fakes; the item law's answers (insureKeyOf, wildInsurable, wildPremium) are recorded per
// piece as the Rust's inputs, since that law is not this file's.
import { createWildInsureBook } from '../../../src/net/wild/wildInsureBook.js';
import { insureKeyOf, wildInsurable, wildPremium } from '../../../src/systems/wild/wildInsureLaw.js';
import { REFUSALS } from '../../../src/net/accountClient.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
const u = (n) => n.toString(16).padStart(16, '0');
const items = [
  { group: 'Weapons', templateIndex: 113, material: 3, uid: u(1), value: 400 },
  { group: 'Armor', templateIndex: 102, material: 0, uid: u(2), value: 90 },
  { group: 'Weapons', templateIndex: 120, uid: u(3), stackCount: 2 },
  { group: 'Ingredients', templateIndex: 3, uid: u(4) },
  { group: 'Jewellery', templateIndex: 133, uid: u(5), value: 2000 },
  { group: 'Armor', templateIndex: 104 },
];
const law = items.map((it) => [insureKeyOf(it), wildInsurable(it), wildPremium(it)]);

let now = 1_800_000_000_000;
let character = 'c1';
let inZone = false;
let gold = 1000;
let realmOn = true;
let reads = 0;
let readAnswer = null;
let insureAnswer = null;
const sentBodies = [];
const door = {
  policies: async (body) => { reads++; sentBodies.push(['policies', body]); return readAnswer; },
  insure: async (body) => { sentBodies.push(['insure', body]); return insureAnswer; },
};
const wallet = (region) => ({ gold: () => gold, pay: (n) => { gold -= n; return () => { gold += n; }; }, region });
const realm = { act: async ({ reserve, call }) => { const back = reserve(); const r = await call('realm-1'); if (!r?.ok) back(); return r; } };
const book = createWildInsureBook({
  door, realm: { act: (o) => (realmOn ? realm.act(o) : Promise.resolve({ ok: false, error: 'server' })) }, wallet: (r) => wallet(r),
  character: () => character, region: () => 17, inZone: () => inZone, now: () => now,
});
const flush = () => new Promise((r) => setTimeout(r, 0));
const look = () => items.map((it) => [book.policyOf(it), book.offers(it), book.refusal(it)]);
const steps = [];
const step = async (name, args, run) => {
  reads = 0;
  sentBodies.length = 0;
  const out = await run();
  await flush();
  steps.push([name, args, { out: out ?? null, reads, sent: sentBodies.map((x) => x), look: look(), now, gold }]);
};

const P = (key, extra = {}) => ({ key, premium: 30, at: 1_799_999_900, ...extra });
readAnswer = { ok: true, data: { policies: [P(u(1)), P(u(5), { live: 1_800_000_500, premium: '7' }), P(u(9)), { key: 5, at: 1 }, { key: u(2), at: 1.5 }, null, P(u(2), { premium: 'x', live: 2.5 })] } };
await step('read', [character, readAnswer], () => book.read());
await step('read', [character, readAnswer], () => book.read());
for (const t of [0, 60_000, 400_000, 600_001, 700_000]) {
  now = 1_800_000_000_000 + t;
  await step('lines', [now], () => items.map((it) => book.lineOf(it)));
}
readAnswer = { ok: true, data: { policies: [P(u(1))] } };
now += 11 * 60_000;
await step('fresh', [now, readAnswer], () => book.fresh());
await step('spent', [[u(1), 5, u(7)]], () => book.spent([u(1), 5, u(7)]));
await step('spent', ['x'], () => book.spent('x'));
character = 'c2';
readAnswer = { ok: false };
await step('fresh', [character, readAnswer], () => book.fresh());
readAnswer = { ok: true, data: { policies: [P(u(2))] } };
now += 11 * 60_000;
await step('fresh', [now, readAnswer], () => book.fresh());
// the Insure act
inZone = true;
await step('insure', [0, 'zone'], () => book.insure(items[0]));
inZone = false;
gold = 5;
await step('insure', [0, 'poor'], () => book.insure(items[0]));
gold = 1000;
insureAnswer = { ok: true, data: { policies: [P(u(2)), P(u(1), { at: 1_800_001_000 })] } };
await step('insure', [0, insureAnswer], () => book.insure(items[0]));
insureAnswer = { ok: true, data: {} };
readAnswer = { ok: true, data: { policies: [P(u(2)), P(u(1)), P(u(5))] } };
await step('insure', [4, insureAnswer, readAnswer], () => book.insure(items[4]));
await step('spent', [[u(2)]], () => book.spent([u(2)]));
for (const error of ['insure-full', 'realm-gold', 'nope', undefined]) {
  insureAnswer = { ok: false, error };
  await step('insure', [1, insureAnswer], () => book.insure(items[1]));
}
await step('insure', [2, 'piece'], () => book.insure(items[2]));
realmOn = false;
character = null;
await step('offline', [], () => book.insure(items[0]));

const words = Object.fromEntries(['insure-piece', 'insure-held', 'insure-full', 'busy', 'realm-gold', 'server'].map((k) => [k, REFUSALS[k]]));
add('scenario', [items, law, words], steps);
console.log(`rulese files_wild_insure_book: ${write('files_wild_insure_book.json')} cases`);
