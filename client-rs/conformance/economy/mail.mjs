// The letterbox (src/net/mail.js) for crates/dfo-economy/src/mail.rs: the letter shapes and words over sweeps, and
// the MailBox driven through looks, opens and removals against a fake service; each step's box is recorded.
import * as M from '../../../src/net/mail.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
const add = (name, args, fn) => c.add(name, args, fn(...args));

const ID = (n) => `letter${String(n).padStart(10, '0')}`;
const head = (n, extra = {}) => ({ id: ID(n), from: `Eve${n}`, title: null, glyphs: ['a', 'b'], subject: `About ${n}`, sentAt: 1_700_000_000 + n, read: false, ...extra });
const shapes = [
  head(1), head(2, { read: true }), head(3, { title: 'Knight' }), head(4, { glyphs: Array.from({ length: 40 }, (_, i) => `g${i}`) }),
  head(5, { glyphs: ['x', 7, null, 'y'] }), head(6, { glyphs: 'no' }), head(7, { id: 'short' }), head(8, { id: 'x'.repeat(41) }),
  head(9, { id: 'bad id with spaces' }), head(10, { from: '' }), head(11, { from: 'x'.repeat(65) }), head(12, { from: 'x'.repeat(64) }),
  head(13, { subject: '' }), head(14, { subject: 's'.repeat(61) }), head(15, { subject: 'é'.repeat(60) }), head(16, { sentAt: 0 }),
  head(17, { sentAt: 1.5 }), head(18, { sentAt: '5' }), head(19, { read: 'true' }), head(20, { title: 'x'.repeat(65) }),
  head(21, { body: 'Hello' }), head(22, { body: '' }), head(23, { body: 'b'.repeat(801) }), head(24, { body: 'b'.repeat(800), read: false }),
  null, 'x', [], { id: 5 },
];
for (const l of shapes) {
  add('letterHead', [l], M.letterHead);
  add('letterWhole', [l], M.letterWhole);
}
for (const ago of [-5, 0, 59_999, 60_000, 3_599_999, 3_600_000, 86_399_999, 86_400_000, 172_799_999, 172_800_000, 1_209_599_999, 1_209_600_000, 31_535_999_999, 31_536_000_000, 1e13])
  add('letterAgeText', [1000, 1_000_000 + ago], M.letterAgeText);
for (const s of ['Hello', 'Re: Hello', 're:re: RE:  Hello', 'Re:', 'Reply', 'x'.repeat(60), 'x'.repeat(57), 'Re: ' + 'y'.repeat(70), '', null, ' re: x', 'RE:\tRE:\nx', 'é'.repeat(58)])
  add('replySubject', [s], M.replySubject);
for (const ev of [{ kind: 'new', letters: [head(1)] }, { kind: 'new', letters: [head(1), head(2)] }, { kind: 'new', letters: [] }, { kind: 'waiting', count: 1 }, { kind: 'waiting', count: 3 }, { kind: 'waiting', count: 0 }])
  add('mailNoticeText', [ev], M.mailNoticeText);
c.add('constants', [], { MAIL_POLL_MS: M.MAIL_POLL_MS });

// the box, step by step
let signed = true;
let clock = 1_000_000;
let reply = null;
const storage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const io = {
  fetch: async () => ({ ok: reply.status < 300, status: reply.status, headers: { get: () => null }, json: async () => reply.body }),
  base: '',
  secret: 'tok',
  storage,
};
const answerOf = (rp) => (rp.status < 300 ? { ok: true, data: rp.body } : { ok: false, error: rp.body?.error ?? 'server' });
const events = [];
const box = new M.MailBox({ ioOf: () => (signed ? io : null), now: () => clock, onLetter: (e) => events.push(e) });
const snap = () => JSON.parse(JSON.stringify({
  state: box.state, error: box.error, letters: box.letters, unread: box.unread, max: box.max, version: box.version, at: box.at,
  opened: [...box.opened.keys()].sort(), known: box._known ? [...box._known].sort() : null,
}));
const ok = (body) => ({ status: 200, body });
const no = (error, status = 400) => ({ status, body: { error } });
const steps = [];
async function step(op) {
  events.length = 0;
  let result = null;
  if (op.signed != null) signed = op.signed;
  if (op.now != null) clock = op.now;
  if (op.reply) reply = op.reply;
  if (op.kind === 'look') result = await box.refresh();
  if (op.kind === 'open') result = await box.open(op.id);
  if (op.kind === 'remove') result = await box.remove(op.id);
  if (op.kind === 'due') result = box.due(op.at);
  steps.push(JSON.parse(JSON.stringify({ op: { ...op, reply: undefined, answer: op.reply ? answerOf(op.reply) : null }, result, events, box: snap() })));
}
const inbox = (...ls) => ok({ letters: ls, unread: ls.filter((l) => !l.read).length, max: 50 });
const seq = [
  { kind: 'due', at: 0 },
  { kind: 'look', signed: false, now: 1_000_000 },
  { kind: 'look', signed: true, now: 1_000_100, reply: no('mail-needs-account') },
  { kind: 'look', now: 1_000_200, reply: inbox(head(1), head(2, { read: true })) },
  { kind: 'look', now: 1_000_300, reply: inbox(head(1), head(2, { read: true })) },
  { kind: 'due', at: 1_000_300 + 179_999 },
  { kind: 'due', at: 1_000_300 + 180_000 },
  { kind: 'look', now: 1_200_000, reply: inbox(head(3), head(1), head(2, { read: true }), { junk: 1 }) },
  { kind: 'look', now: 1_400_000, reply: inbox(head(4), head(5), head(3), head(1)) },
  { kind: 'open', id: ID(3), reply: ok({ letter: head(3, { body: 'Hi there' }) }) },
  { kind: 'open', id: ID(3), reply: no('bad') },
  { kind: 'open', id: ID(4), reply: no('no-letter') },
  { kind: 'open', id: ID(5), reply: ok({ letter: head(9, { body: 'wrong one' }) }) },
  { kind: 'open', id: ID(5), reply: ok({ letter: head(5) }) },
  { kind: 'open', id: ID(5), reply: no('slow') },
  { kind: 'remove', id: ID(1), reply: ok({ ok: true, id: ID(1) }) },
  { kind: 'remove', id: ID(77), reply: no('no-letter') },
  { kind: 'remove', id: ID(5), reply: no('bad') },
  { kind: 'look', now: 1_600_000, reply: { status: 200, body: { letters: 'no', max: 7.5 } } },
  { kind: 'look', now: 1_700_000, reply: { status: 200, body: { letters: [head(6), head(3)], max: 40 } } },
  { kind: 'look', now: 1_800_000, reply: no('broken') },
  { kind: 'look', now: 1_900_000, reply: { status: 200, body: null } },
  { kind: 'open', id: ID(6), reply: no('auth', 401) },
  { kind: 'look', signed: true, now: 2_000_000, reply: inbox(head(7, { id: ID(70) }), head(8, { id: ID(80) })) },
  { kind: 'look', now: 2_100_000, reply: inbox(head(9, { id: ID(90) })) },
  { kind: 'open', id: ID(90), signed: false, reply: ok({ letter: head(9, { id: ID(90), body: 'x' }) }) },
  { kind: 'remove', id: ID(90), signed: false },
];
for (const op of seq) await step(op);
const b = economyCases();
b.add('box', [], steps);
b.write('mail_box.json');

process.stdout.write(`economy/mail: ${c.write('mail.json')} cases, ${steps.length} box steps\n`);
