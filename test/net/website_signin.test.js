// Signing the game in from the website: the code the game shows, the session it is handed once its player approves
// the code on the website, and the button the account window gains only where the service has this on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { websiteSignIn, DEVICE_ASK_MS, learnWebsiteSignIn, websiteSignInOffered, websiteSignInAsked, websiteDeviceUrl, _resetWebsiteSignInForTests } from '../../src/net/websiteSignIn.js';
import { websiteSignInBox } from '../../src/ui/enhanced/websiteSignInBox.js';
import { accountCard } from '../../src/ui/enhanced/enhancedAccount.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { storedSession } from '../../src/net/accountClient.js';
import { TERMS_URL } from '../../src/net/legalLaw.js';
import { DEVICE_APPROVE_PATH } from '../../src/net/sitePaths.js';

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
  const flow = AccountFlow({ io: ioOf(stood), storage });
  await flow.start();
  flow.go('login');
  const card = accountCard(fakeDoc(), flow);
  assert.equal(buttonOf(card.root, 'Sign in with the website'), undefined, 'not offered before the service is asked');
  for (let i = 0; i < 10 && !websiteSignInOffered(); i++) await tick();
  await tick();
  const press = buttonOf(card.root, 'Sign in with the website');
  assert.ok(press, 'the login form gains the button');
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

test('WEBSITE-SIGNIN the box says why it failed on the sign-in form, and leaving the form or the window ends it', async () => {
  const stood = await standService({ DEVICE_SIGN_IN: 'on' });
  _resetWebsiteSignInForTests();
  const flow = AccountFlow({ io: ioOf(stood), storage: memory() });
  await flow.start();
  flow.go('login');
  flow.sayAtDoor('The code ran out. Try again.', true);
  assert.equal(flow.error, 'The code ran out. Try again.', 'a failure is said where the box lives');
  flow.say('Copied.', false);
  assert.equal(flow.note, '', 'the codes\' own line is still said only over the codes');
  let cancelled = 0;
  flow.websiteBox = { root: fakeDoc().createElement('div'), cancel: () => { cancelled += 1; } };
  flow.go('register');
  accountCard(fakeDoc(), flow);
  assert.equal(cancelled, 1, 'off the sign-in form the box is cancelled');
  assert.equal(flow.websiteBox, null);
  assert.equal(websiteSignInAsked(), false);
  await learnWebsiteSignIn(ioOf(stood));
  assert.equal(websiteSignInAsked(), true, 'the service is asked once a page, however often the window is drawn');
});
