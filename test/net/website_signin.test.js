// Signing the game in from the website: the code the game shows, the session it is handed once its player approves
// the code on the website, and the button the account window gains only where the service has this on.
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { websiteSignIn, DEVICE_ASK_MS, learnWebsiteSignIn, websiteSignInOffered, websiteSignInAsked, websiteDeviceUrl, _resetWebsiteSignInForTests } from '../../src/net/websiteSignIn.js';
import { websiteSignInBox } from '../../src/ui/enhanced/websiteSignInBox.js';
import { accountCard } from '../../src/ui/enhanced/enhancedAccount.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { storedSession, accountRefusalText } from '../../src/net/accountClient.js';
import { TERMS_URL } from '../../src/net/legalLaw.js';
import { DEVICE_APPROVE_PATH, SITE_CONFIG_PATH } from '../../src/net/sitePaths.js';

const ioOf = (stood) => ({ fetch: (url, init) => stood.fetch(url, init), base: 'https://accounts.invalid' });
const tick = () => new Promise((go) => setTimeout(go, 5));
const memory = () => {
  const kept = new Map();
  return { getItem: (key) => (kept.has(key) ? kept.get(key) : null), setItem: (key, value) => void kept.set(key, String(value)), removeItem: (key) => void kept.delete(key) };
};
/** The smallest document the window's parts need (test/ui/enhanced/enhancedaccount.test.js's shape). */
function fakeDoc() {
  const make = (tag) => {
    const node = {
      tag, className: '', type: null, value: '', disabled: false, children: [], attrs: {},
      append: (...kids) => node.children.push(...kids.filter(Boolean)),
      setAttribute: (key, value) => { node.attrs[key] = String(value); },
      get text() { return [node.textContent, ...node.children.map((child) => child.text)].filter(Boolean).join(' '); },
      get all() { return [node, ...node.children.flatMap((child) => child.all)]; },
    };
    Object.defineProperty(node, 'textContent', { get() { return node.kept ?? null; }, set(value) { node.kept = value; if (value === '') node.children.length = 0; } });
    return node;
  };
  return { createElement: make };
}
const buttonOf = (root, words) => root.all.find((node) => node.tag === 'button' && node.textContent === words);

test('WEBSITE-SIGNIN the game is handed a session once its code is approved on the website', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  _resetWebsiteSignInForTests();
  const owner = await stood.registered('Owner');
  assert.equal(websiteSignInOffered(), false, 'not offered until the service says so');
  assert.equal(await learnWebsiteSignIn(ioOf(stood)), true);
  assert.equal(websiteSignInOffered(), true);

  const waits = [];
  const flow = websiteSignIn({ io: ioOf(stood), label: 'Desktop app', wait: async (ms) => { waits.push(ms); await tick(); } });
  const started = await flow.start();
  assert.match(started.code, /^[A-Z2-9]{4}-[A-Z2-9]{4}$/);
  assert.equal(started.url, new URL(`../account/#device=${started.code}`, TERMS_URL).href);
  assert.equal(websiteDeviceUrl('ABCD-EFGH').endsWith('/account/#device=ABCD-EFGH'), true);
  const waiting = flow.until();
  await tick();
  assert.equal((await stood.call(DEVICE_APPROVE_PATH, { code: started.code, password: 'a good long one' }, owner.secret)).status, 200);
  const answer = await waiting;
  assert.equal(answer.ok, true);
  assert.deepEqual([answer.data.id, answer.data.kind], [owner.id, 'linked']);
  assert.ok(waits.every((ms) => ms === 4000), 'it asks as often as the service says');
  assert.equal(stood.env.DB._raw.prepare('SELECT device_label FROM sessions WHERE id = ?').get(answer.data.sessionId).device_label, 'Desktop app');

  // a device whose clock runs an hour ahead of the service's still asks: the code's end is the service's to say
  const ahead = Date.now() + 3600_000;
  const fast = websiteSignIn({ io: ioOf(stood), wait: tick, now: () => ahead });
  const code = (await fast.start()).code;
  const asking = fast.until();
  await tick();
  assert.equal((await stood.call(DEVICE_APPROVE_PATH, { code, password: 'a good long one' }, owner.secret)).status, 200);
  assert.equal((await asking).ok, true);
  assert.ok(DEVICE_ASK_MS > 600_000, 'this side stops asking only after any code has lapsed');
});

test('WEBSITE-SIGNIN a code that lapses, a press of Cancel and a service with this off each end it plainly', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  let clock = Date.now();
  const lapsing = websiteSignIn({ io: ioOf(stood), wait: async () => { clock += 700_000; }, now: () => clock });
  await lapsing.start();
  assert.deepEqual(await lapsing.until(), { ok: false, error: 'device-gone' });
  const stopped = websiteSignIn({ io: ioOf(stood), wait: tick });
  await stopped.start();
  const waiting = stopped.until();
  stopped.cancel();
  assert.deepEqual(await waiting, { ok: false, error: 'cancelled' });
  const off = await standService();
  _resetWebsiteSignInForTests();
  assert.equal(await learnWebsiteSignIn(ioOf(off)), false);
  assert.equal((await websiteSignIn({ io: ioOf(off) }).start()).error, 'device-off');
  assert.equal(await learnWebsiteSignIn({ fetch: async () => Promise.reject(new Error('down')), base: 'https://x.invalid' }), false);
});

test('WEBSITE-SIGNIN the box shows the code, opens the website on it, and says why when it ends', async () => {
  const opened = [];
  const said = [];
  const done = [];
  const sign = (answer) => () => ({ start: async () => ({ ok: true, code: 'ABCD-EFGH', url: 'https://site.example/account/#device=ABCD-EFGH', expires: 1 }), until: async () => answer, cancel() {} });
  const box = websiteSignInBox(fakeDoc(), { io: {}, open: (url) => opened.push(url), onSay: (sentence, bad) => said.push([sentence, bad]), onDone: (session) => done.push(session), sign: sign({ ok: true, data: { id: 'p1' } }) });
  assert.equal(buttonOf(box.root, 'Open the website').disabled, true, 'nothing to open until the code is here');
  await tick();
  assert.ok(box.root.text.includes('ABCD-EFGH'));
  buttonOf(box.root, 'Open the website').onclick();
  assert.deepEqual(opened, ['https://site.example/account/#device=ABCD-EFGH']);
  assert.deepEqual(done, [{ id: 'p1' }]);

  const gone = [];
  websiteSignInBox(fakeDoc(), { io: {}, open() {}, onSay: (sentence, bad) => said.push([sentence, bad]), onDone: (session) => gone.push(session), sign: sign({ ok: false, error: 'device-gone' }) });
  await tick();
  assert.deepEqual(gone, [null]);
  assert.deepEqual(said.at(-1), ['The code ran out. Try again.', true]);
  const cancelled = [];
  const third = websiteSignInBox(fakeDoc(), { io: {}, open() {}, onSay() {}, onDone: (session) => cancelled.push(session), sign: () => ({ start: async () => new Promise(() => {}), until: async () => ({ ok: false, error: 'cancelled' }), cancel() {} }) });
  buttonOf(third.root, 'Cancel').onclick();
  buttonOf(third.root, 'Cancel').onclick();
  assert.deepEqual(cancelled, [null], 'done once');
});

test('WEBSITE-SIGNIN the account window gains its button only where the service has this on, and a session handed to it signs it in', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  const owner = await stood.registered('Owner');
  _resetWebsiteSignInForTests();
  const storage = memory();
  // the window is drawn again whenever its flow says it changed, as the menu draws it: each drawing is a new card
  let card = null;
  const flow = AccountFlow({ io: ioOf(stood), storage, onChange: () => { card = accountCard(fakeDoc(), flow); } });
  await flow.start();
  flow.go('out');
  const first = card;
  assert.equal(buttonOf(card.root, 'Sign in with the website'), undefined, 'not offered before the service is asked');
  for (let i = 0; i < 10 && !websiteSignInOffered(); i++) await tick();
  await tick();
  assert.notEqual(card, first, 'the answer asks the window to be drawn again, whichever card is on screen by then');
  const press = buttonOf(card.root, 'Sign in with the website');
  assert.ok(press, 'the signed-out card gains the button');
  press.onclick();
  for (let i = 0; i < 20 && !/[A-Z2-9]{4}-[A-Z2-9]{4}/.test(card.root.text); i++) await tick();
  const code = /[A-Z2-9]{4}-[A-Z2-9]{4}/.exec(card.root.text)[0];
  assert.equal(buttonOf(card.root, 'Sign in with the website'), undefined, 'one box at a time');
  // the window is drawn again and again: the box is the flow's, so a new drawing shows the same box and code
  const redrawn = accountCard(fakeDoc(), flow);
  assert.ok(redrawn.root.text.includes(code), 'a new drawing of the window still shows the code');
  assert.equal(buttonOf(redrawn.root, 'Sign in with the website'), undefined, 'and offers no second box');
  assert.equal(typeof flow.websiteBox?.cancel, 'function');
  assert.equal((await stood.call(DEVICE_APPROVE_PATH, { code, password: 'a good long one' }, owner.secret)).status, 200);
  assert.equal(typeof flow.adopt, 'function');
  await flow.adopt((await stood.call('/v1/auth/login', { handle: 'Owner', password: 'a good long one' })).body);
  assert.equal(flow.stage, 'in');
  assert.equal(storedSession(storage).id, owner.id);
  flow.websiteBox?.cancel();
});

test('WEBSITE-SIGNIN a box that fails says why on the window that is on screen, and the button comes back', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  _resetWebsiteSignInForTests();
  let down = false;
  const io = { base: 'https://accounts.invalid', fetch: (url, init) => (down && String(url).includes('/v1/auth/device/') ? Promise.reject(new Error('no network')) : stood.fetch(url, init)) };
  let card = null;
  const flow = AccountFlow({ io, storage: memory(), onChange: () => { card = accountCard(fakeDoc(), flow); } });
  await flow.start();
  flow.go('out');
  for (let i = 0; i < 10 && !websiteSignInOffered(); i++) await tick();
  await tick();
  down = true;
  buttonOf(card.root, 'Sign in with the website').onclick();
  for (let i = 0; i < 20 && flow.websiteBox; i++) await tick();
  assert.equal(flow.websiteBox, null, 'the box is gone');
  assert.equal(flow.error, accountRefusalText('offline'), 'and the flow holds why, where the signed-out card says it');
  assert.ok(card.root.text.includes(accountRefusalText('offline')), 'the card on screen shows it');
  assert.ok(buttonOf(card.root, 'Sign in with the website'), 'and offers the button again');
});

test('WEBSITE-SIGNIN a first ask that never reached the service is asked again; an answer is asked for once', async () => {
  const stood = await standService();
  _resetWebsiteSignInForTests();
  assert.equal(await learnWebsiteSignIn({ fetch: async () => Promise.reject(new Error('down')), base: 'https://x.invalid' }), false);
  assert.equal(websiteSignInAsked(), false, 'a blip is no answer: the next drawing asks again');
  assert.equal(await learnWebsiteSignIn(ioOf(stood)), false);
  assert.equal(websiteSignInAsked(), true, 'the service said it is off: that is an answer, and it is not asked again');
  // the menu gives a code up with its window, on each of the three ways the window goes away
  const menu = readFileSync(new URL('../../src/ui/enhanced/enhancedMenu.js', import.meta.url), 'utf8');
  assert.equal((menu.match(/acctFlow\?\.websiteBox\?\.cancel\(\)/g) ?? []).length, 3, 'closed, mounted afresh, and unmounted');
});

test('WEBSITE-SIGNIN the box says why it failed on the signed-out card, and leaving the card or the window ends it', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  _resetWebsiteSignInForTests();
  const flow = AccountFlow({ io: ioOf(stood), storage: memory() });
  await flow.start();
  flow.go('out');
  flow.sayAtDoor('The code ran out. Try again.', true);
  assert.equal(flow.error, 'The code ran out. Try again.', 'a failure is said where the box lives');
  flow.say('Copied.', false);
  assert.equal(flow.note, '', 'the codes\' own line is still said only over the codes');
  let cancelled = 0;
  flow.websiteBox = { root: fakeDoc().createElement('div'), cancel: () => { cancelled += 1; } };
  flow.go('register');
  accountCard(fakeDoc(), flow);
  assert.equal(cancelled, 1, 'off the signed-out card the box is cancelled');
  assert.equal(flow.websiteBox, null);
  assert.equal(websiteSignInAsked(), false);
  await learnWebsiteSignIn(ioOf(stood));
  assert.equal(websiteSignInAsked(), true, 'the service is asked once a page, however often the window is drawn');
});

test('WEBSITE-SIGNIN the window asks the service once, however often it is drawn, and draws itself again through its flow', async () => {
  const stood = await standService();
  _resetWebsiteSignInForTests();
  let asks = 0;
  const io = { base: 'https://accounts.invalid', fetch: (url, init) => { if (String(url).endsWith(SITE_CONFIG_PATH)) asks += 1; return stood.fetch(url, init); } };
  const flow = AccountFlow({ io, storage: memory() });
  await flow.start();
  flow.go('out');
  accountCard(fakeDoc(), flow);
  for (let i = 0; i < 10; i++) await tick();
  for (let i = 0; i < 5; i++) accountCard(fakeDoc(), flow);
  for (let i = 0; i < 5; i++) await tick();
  assert.equal(asks, 1, 'the service said it is off: no later drawing asks again');

  // where the service has it on, the answer draws the window again by the flow's own redraw: the card that asked
  // may be off the screen by then, and it paints nothing itself
  const on = await standService({ DEVICE_SIGN_IN: 'on' });
  _resetWebsiteSignInForTests();
  let redraws = 0;
  const shown = AccountFlow({ io: ioOf(on), storage: memory() });
  await shown.start();
  shown.go('out');
  const real = shown.redraw;
  shown.redraw = () => { redraws += 1; return real(); };
  const asking = accountCard(fakeDoc(), shown);
  const before = asking.root.all.length;
  for (let i = 0; i < 10 && !websiteSignInOffered(); i++) await tick();
  await tick();
  assert.equal(redraws, 1);
  assert.equal(asking.root.all.length, before, 'the card that asked is left as it was');
});
