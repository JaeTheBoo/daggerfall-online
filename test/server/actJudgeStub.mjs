// A judge's thread for the door's tests (game-server/src/actPool.js): it loads nothing and answers each act with what
// its body says. `wait` holds the answer that many ms, `hang` never answers, and the set names the act's kind. A post
// from the main thread is held, and the set names the chapter sheet's revision it holds, if any, and the day's roll
// handed beside the body, if any.
import { parentPort } from 'node:worker_threads';

const told = new Map();
parentPort.on('message', (msg) => {
  if (typeof msg?.post === 'string') return void told.set(msg.post, msg.value);
  const { n, bytes, dayRoll } = msg;
  const m = JSON.parse(new TextDecoder().decode(bytes));
  if (m.hang) for (;;);
  const sheet = told.has('chapters') ? { sheet: told.get('chapters')?.rev ?? null } : {};
  const handed = dayRoll ? { dayRoll } : {};
  // `trip` answers a journey's trip for the character it names, as the judge's journey does (actVerdict.js)
  const trip = m.trip ? { id: m.trip.id, trip: { minutes: m.trip.minutes, cautious: m.trip.cautious } } : { id: '-' };
  // `gift` a session's hours for the character it names, as the judge's session answers them (actVerdict.js), `no` a refusal
  const gift = m.gift ? { id: m.gift.id, gift: { minutes: m.gift.minutes } } : {};
  setTimeout(() => parentPort.postMessage({ n, status: 200, body: { ok: !m.no, set: { heard: m.k ?? null, ...sheet, ...handed } }, k: m.k ?? '?', ...trip, ...gift }), m.wait ?? 0);
});
parentPort.postMessage({ ready: true });
