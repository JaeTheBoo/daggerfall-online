// The staff page's Trade holds card: its view models (staff/app/tradeHoldsModel.js), the card itself over a small DOM
// (staff/app/tradeHoldsCard.js), and its made-up answer (staff/app/actionsMock.js). The service's side is
// test/server/staffpanel3realm.test.js.
import '../chargenDom.mjs';
import '../../server-account/src/staff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  HOLDS_PAGE, FOUND_SHOWN, STRIKE_BAN_DAYS, foundWords, holdExplained, heldLine, strikeStep, heldActs, pageWords, lastPageFrom,
} from '../../staff/app/tradeHoldsModel.js';
import { createTradeHoldsCard } from '../../staff/app/tradeHoldsCard.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { whenWords } from '../../staff/app/actionsModel.js';
import { characterFindings } from '../../server-account/src/judge.js';
import { REALM_PAGE } from '../../server-account/src/staffRealm.js';
import { nextStrikeOf } from '../../server-account/src/sanctions.js';
import { BAN_DAYS_DEFAULT, LADDER_BAN_AT } from '../../src/net/safety/safetyLaw.js';

const NOW_SECONDS = 1_800_000_000;
const DAY = 86_400;
const LOCALE = 'en-US';
const everyGrant = () => true;
const standingOf = (strikes = 0, more = {}) => ({ strikes, next: nextStrikeOf(strikes), mutedUntil: 0, bannedUntil: 0, banForever: false, ...more });
const rowOf = (more = {}) => ({
  id: 'char-1', name: 'Brenna', account: { id: 'acc-1', name: 'Bo' }, held: 'law', since: NOW_SECONDS - DAY, until: null, allowance: 10, playing: false, dead: false, found: [], staffNote: null,
  standing: standingOf(), ...more,
});

test("the page's bounds are the service's own", () => {
  assert.ok(HOLDS_PAGE <= REALM_PAGE, 'the service gives a page as long as the card asks');
  assert.equal(STRIKE_BAN_DAYS, BAN_DAYS_DEFAULT);
});

test('each hold explains why it stands and what ends it', () => {
  const said = (more) => holdExplained(rowOf(more), NOW_SECONDS, LOCALE);
  assert.equal(said({ held: 'staff', staffNote: { by: 'Chief', note: 'asked about it' } }), 'Held by Chief: "asked about it". It ends when staff lift it.');
  assert.equal(said({ held: 'staff', staffNote: null }), 'Held by staff. It ends when staff lift it.');
  assert.equal(said({ held: 'budget', allowance: -1250 }), 'It gained more than its allowance, by 1,250 gold. It ends when play refills the allowance, or when staff lift it.');
  assert.equal(said({ held: 'budget', allowance: 5 }), 'It gained more than its allowance. It ends when play refills the allowance, or when staff lift it.');
  const found = [{ code: 'provenance', piece: 'Dagger', count: 2 }];
  assert.equal(said({ found }), 'The server found something no honest game makes: Dagger (provenance) x2. It ends at its first clean save, or when staff lift it.');
  assert.match(said({ until: NOW_SECONDS + DAY }), new RegExp(`first clean save after ${whenWords(NOW_SECONDS + DAY, LOCALE)}, or when`));
  assert.match(said({ until: NOW_SECONDS - 1 }), /first clean save, or when/, 'a timed hold that ran out names no date');
});

test("a held character's line: its hold's name, its account, since and until when, and how the account stands", () => {
  const line = heldLine(rowOf({ playing: true, until: NOW_SECONDS + DAY, standing: standingOf(1, { mutedUntil: NOW_SECONDS + 60 }) }), NOW_SECONDS, LOCALE);
  assert.deepEqual([line.title, line.hold], ['Brenna', 'Law hold']);
  assert.equal(line.facts, ['account Bo', 'playing now', `since ${whenWords(NOW_SECONDS - DAY, LOCALE)}`, `until ${whenWords(NOW_SECONDS + DAY, LOCALE)}`, '1 strike', `muted until ${whenWords(NOW_SECONDS + 60, LOCALE)}`].join(' · '));
  assert.deepEqual(['budget', 'staff', 'new-kind'].map((held) => heldLine(rowOf({ held }), NOW_SECONDS).hold), ['Allowance hold', 'Staff hold', 'new-kind']);
});

test('what was found: every finding on the character in words, a piece by its name, and a long list cut and counted', () => {
  const broken = { level: 5, goldPieces: -1, bankAccounts: [{ accountGold: -1 }], stats: { strength: -1 }, skills: [-1], startingLevelUpSkillSum: -1, currentLevelUpSkillSum: -1 };
  const codes = [...new Set([...characterFindings(broken, { level: 4 }), ...characterFindings({ level: 0 }, null), { code: 'save' }].map((finding) => finding.code))];
  assert.ok(codes.includes('gold') && codes.includes('level') && codes.includes('level-claim'), codes.join());
  for (const code of codes) assert.notEqual(foundWords([{ code, piece: null, count: 1 }]), code, `${code} has words`);
  assert.equal(foundWords([{ code: 'made-up', piece: null, count: 1 }]), 'made-up', 'an unknown code as the service wrote it');
  const many = Array.from({ length: FOUND_SHOWN + 2 }, (_, index) => ({ code: 'stack', piece: `Piece ${index}`, count: 1 }));
  assert.match(foundWords(many), /Piece 2 \(stack\), 2 more$/);
  assert.equal(foundWords(null), '');
});

test('Strike is the next rung of the ladder: a mute that says its length, and a ban past the last mute', () => {
  const first = strikeStep(rowOf());
  assert.deepEqual([first.grant, first.path, first.body], ['mute', '/v1/staff/mute', { minutes: 30, keepLonger: true }]);
  assert.equal(first.words, 'Bo has no strike. This one mutes the account for 30 min.');
  assert.equal(strikeStep(rowOf({ standing: standingOf(1) })).words, 'Bo has 1 strike. This one mutes the account for 1 day.');
  const last = strikeStep(rowOf({ standing: standingOf(LADDER_BAN_AT) }));
  assert.deepEqual([last.grant, last.path, last.body], ['ban', '/v1/staff/ban', { days: STRIKE_BAN_DAYS, keepLonger: true }]);
  assert.match(last.words, /bans the account for 30 days\.$/);
});

test('a row offers only what the member may do, and no Strike or Ban on an account banned already', () => {
  assert.deepEqual(heldActs(rowOf(), NOW_SECONDS, everyGrant), ['lift', 'strike', 'ban']);
  assert.deepEqual(heldActs(rowOf(), NOW_SECONDS, (grant) => grant === 'mute'), ['lift', 'strike']);
  assert.deepEqual(heldActs(rowOf({ standing: standingOf(LADDER_BAN_AT) }), NOW_SECONDS, (grant) => grant === 'mute'), ['lift'], 'a strike that bans is a ban');
  assert.deepEqual(heldActs(rowOf({ standing: standingOf(1, { bannedUntil: NOW_SECONDS + 1 }) }), NOW_SECONDS, everyGrant), ['lift']);
});

test("the page's place in the list, and the last page", () => {
  assert.equal(pageWords(10, 10, 1063), '11 to 20 of 1,063');
  assert.deepEqual([0, 1, HOLDS_PAGE, HOLDS_PAGE + 1, 3 * HOLDS_PAGE].map(lastPageFrom), [0, 0, 0, HOLDS_PAGE, 2 * HOLDS_PAGE]);
});

/** Every element under `node` that `wanted` names, in order. */
const within = (node, wanted) => (node.children ?? []).flatMap((kid) => [...(kid.tagName && wanted(kid) ? [kid] : []), ...within(kid, wanted)]);
const wordsOf = (node) => (node.children?.length ? node.children.map(wordsOf).join('') : node.textContent ?? '');
const buttons = (node, words) => within(node, (kid) => kid.tagName === 'BUTTON' && wordsOf(kid) === words);
/** Lets the answers the card waits for come in. */
const settled = () => new Promise((done) => setTimeout(done, 0));

/** The card over a made-up service that keeps `held` rows, and everything it was asked and told. */
function cardOver(held) {
  const seen = { asked: [], opened: [], status: [], toasts: [], acted: 0 };
  const staff = {
    call: async (path, body) => {
      seen.asked.push([path, body]);
      if (path !== '/v1/staff/trade-holds') return { ok: true, data: { ok: true } };
      const next = body.from + body.size;
      return { ok: true, data: { characters: held.slice(body.from, next), next: next < held.length ? next : null, total: held.length } };
    },
  };
  const card = createTradeHoldsCard({
    staff, may: everyGrant, now: () => NOW_SECONDS * 1000, onOpen: (id) => seen.opened.push(id), onActed: () => { seen.acted += 1; },
    setStatus: (words) => seen.status.push(words), toast: (words) => seen.toasts.push(words),
  });
  const names = () => within(card.el, (kid) => kid.className === 'linkish').map(wordsOf);
  return { card, seen, names };
}
const manyHeld = (count) => Array.from({ length: count }, (_, index) => rowOf({ id: `char-${index}`, name: `Held ${index}`, account: { id: `acc-${index}`, name: `Holder ${index}` } }));

test('the card lists a page of the holds, turns to the next and back, and steps back when its last page empties', async () => {
  const held = manyHeld(HOLDS_PAGE + 1);
  const { card, seen, names } = cardOver(held);
  await card.load();
  assert.deepEqual(seen.asked[0], ['/v1/staff/trade-holds', { held: true, sort: 'newest', size: HOLDS_PAGE, from: 0 }]);
  const [previous] = buttons(card.el, 'Previous');
  const [next] = buttons(card.el, 'Next');
  assert.deepEqual([names().length, previous.disabled, next.disabled], [HOLDS_PAGE, true, false]);
  next.click();
  await settled();
  assert.deepEqual([names(), previous.disabled, next.disabled], [[`Held ${HOLDS_PAGE}`], false, true]);
  held.pop();
  await card.load();
  assert.deepEqual([names().length, names()[0]], [HOLDS_PAGE, 'Held 0'], 'the page before, not an empty one');
});

test("a name opens the character's page, the hold says why on hover, and a confirmed act is sent and the lists read again", async () => {
  const { card, seen } = cardOver([rowOf({ held: 'staff', staffNote: { by: 'Chief', note: null }, standing: standingOf(1) })]);
  await card.load();
  buttons(card.el, 'Brenna')[0].click();
  assert.deepEqual(seen.opened, ['char-1']);
  assert.equal(within(card.el, (kid) => kid.className === 'holdname')[0].dataset.hint, 'Held by Chief. It ends when staff lift it.');

  /** Presses a row's button, then its form's confirm, and answers what was sent. */
  const confirm = async (act) => {
    const before = seen.asked.length;
    buttons(card.el, act)[0].click();
    const [form] = within(card.el, (kid) => kid.tagName === 'FORM');
    assert.equal(seen.asked.length, before, `${act} sends nothing before it is confirmed`);
    form.dispatch('submit', { preventDefault() {} });
    await settled();
    const [sent, readAgain] = seen.asked.slice(before);
    assert.equal(readAgain[0], '/v1/staff/trade-holds', `${act}: the holds read again`);
    return sent;
  };
  assert.deepEqual(await confirm('Lift hold'), ['/v1/staff/trade-unhold', { id: 'char-1', note: undefined }]);
  const [strikePath, strike] = await confirm('Strike');
  assert.equal(strikePath, '/v1/staff/mute');
  assert.match(strike.click, /^[A-Za-z0-9_-]{8,64}$/);
  assert.deepEqual([strike.target, strike.minutes, strike.keepLonger], ['acc-1', 1440, true]);
  const [banPath, ban] = await confirm('Ban');
  assert.deepEqual([banPath, ban.target], ['/v1/staff/ban', 'acc-1']);
  assert.deepEqual(seen.toasts, ['Brenna may trade again.', 'Struck Bo.', 'Banned Bo.']);
  assert.equal(seen.acted, 3);
});

test('the made-up answer fills more than one page with each kind of hold, and each character opens as itself', () => {
  const answer = (path, body) => actionsMockAnswer(path, body, NOW_SECONDS * 1000).data;
  const first = answer('/v1/staff/trade-holds', { held: true, size: HOLDS_PAGE, from: 0 });
  assert.equal(first.characters.length, HOLDS_PAGE);
  assert.ok(first.next === HOLDS_PAGE && first.total > HOLDS_PAGE);
  assert.deepEqual([...new Set(first.characters.map((row) => row.held))].sort(), ['budget', 'law', 'staff']);
  for (const row of first.characters) {
    assert.ok(heldLine(row, NOW_SECONDS).facts && strikeStep(row).words);
    assert.equal(answer('/v1/staff/character', { id: row.id }).character.name, row.name);
  }
});
