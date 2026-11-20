// net/royalSession.js against the Rust (crates/dfo-rulese files::royal_session): the session's words, the pass asked
// again on a ring still settling, and what an entered contender sends and keeps to (the challenge or its accept, the
// foes a blow may reach, the blow's frame, the ring). The online session, the pass and the clock are fakes.
import { createRoyalSession, ROYAL_SESSION_TEXT as T, ROYAL_PASS_RETRY_MS } from '../../../src/net/royalSession.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
add('text', [], [T.notHere('Daggerfall'), T.old, T.entered('watch'), T.entered('a'), T.left, T.refused('why'), T.asked('Bob'), T.sent('Bob'), T.away('Wayrest'), T.closed, ROYAL_PASS_RETRY_MS]);

const flush = () => new Promise((r) => setTimeout(r, 0));
const make = (answers, side = 'a', here = () => true) => {
  let now = 1_000_000;
  const said = [];
  const frames = [];
  const asks = [];
  const online = { id: 'me', room: '', status: 'open', terminal: false, sendSiege: (f) => { frames.push(f); return true; } };
  const pass = async () => { asks.push(now); const r = answers.shift() ?? { ok: true, side, endsAt: 9e9, week: 3, pass: 'p' }; return r; };
  const s = createRoyalSession({ online, pass, nowMs: () => now, say: (t) => said.push(t), name: (id) => (id === 'bob' ? 'Bob' : ''), here });
  return { s, online, said, frames, asks, at: (t) => { now = t; }, now: () => now };
};

// the pass asked again on a backing-off wait while the ring settles; said once
{
  const unsettled = { ok: false, error: 'ring-unsettled', text: 'The ring is not settled yet.' };
  const w = make([unsettled, unsettled, unsettled, unsettled]);
  w.s.enter({ key: 'k1', name: 'Daggerfall' }, { prize: 5 }, [[10, 0, 20]]);
  await flush();
  for (let t = 1_000_000; t <= 1_100_000; t += 1000) {
    w.at(t);
    w.s.tick();
    await flush();
  }
  add('retry', [1_000_000, 1000, 100], { asks: w.asks, said: w.said, room: w.s.room() });
}

// an entered contender: the words folded, then each frame's foes, challenge, blow and ring at chosen times
{
  for (const side of ['a', 'watch']) {
    const w = make([], side);
    w.s.enter({ key: 'k1', name: 'Daggerfall' }, { prize: 5 }, [[10, 0, 20]]);
    await flush();
    w.online.room = w.s.room();
    const words = [
      [1_000_100, { k: 'ask', id: 'bob' }],
      [1_000_200, { k: 'ask', id: 'cat' }],
      [1_040_000, { k: 'bout', a: 'me', b: 'cat', n: 1, s: 1_043_000, e: 1_100_000 }],
      [1_120_000, { k: 'bend', n: 1, w: 'me', l: 'cat', c: 1 }],
      [1_121_000, { k: 'bout', a: 'bob', b: 'dan', n: 2, s: 1_124_000, e: 1_200_000 }],
      [1_130_000, { k: 'ask', id: 'bob' }],
    ];
    const log = [];
    const probe = (t) => {
      w.at(t);
      w.frames.length = 0;
      const r = {
        t,
        foes: w.s.foes(),
        ch: [w.s.challenge('bob'), w.s.challenge('cat'), w.s.challenge('me'), w.s.challenge(null)],
        blow: [w.s.blow('cat', { w: 1, m: 2, d: 3, r: 4 }), w.s.blow('bob', { w: 1, m: 2, d: 3, r: 4 })],
        frames: w.frames.slice(),
        ring: w.s.ring() ? { radius: w.s.ring().radius } : null,
        said: w.said.splice(0),
      };
      log.push(r);
    };
    for (const [t, g] of words) {
      w.at(t);
      w.s.onSiege(g, w.s.room());
      for (const dt of [0, 2999, 3000, 30_000, 30_001]) probe(t + dt);
    }
    add('entered', [side, words], log);
  }
}
// away from the crown's city: left once away BATTLE_AWAY_MS
{
  let away = false;
  const w = make([], 'a', () => !away);
  w.s.enter({ key: 'k1', name: 'Daggerfall' }, { prize: 5 }, [[10, 0, 20]]);
  await flush();
  w.online.room = w.s.room();
  const log = [];
  for (const [t, a] of [[1_000_000, false], [1_001_000, true], [1_003_000, true], [1_004_000, false], [1_005_000, true], [1_009_999, true], [1_010_000, true], [1_011_000, true]]) {
    w.at(t);
    away = a;
    w.s.tick();
    log.push([t, a, w.s.active(), w.said.splice(0)]);
  }
  add('away', [], log);
}
console.log(`rulese files_royal_session: ${write('files_royal_session.json')} cases`);
