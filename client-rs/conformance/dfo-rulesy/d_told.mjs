// gsToldHost.js (what the page does with damage it resolved on a held foe) against the Rust (crates/dfo-rulesy
// gs_told): the causes a pool names and takes once, and tell over every branch - a mate's blow, a charge, a power's
// blow, the player's own shaft or spell, an own companion's swing or shaft (asked or not, with a number or none, in
// the room or out), another page's companion, a fall with and without where the foe came down, a quest's kill, and a
// socket that refuses the frame.
const src = '../../../src/';
const T = await import(`${src}scenes/gsToldHost.js`);
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const cases = [];
const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);

// the causes: each named per foe, taken once, the last naming winning
{
  const a = {};
  const b = {};
  const got = [];
  T.toldFall(a);
  T.toldCharge(b);
  got.push(T.toldCause(a), T.toldCause(a), T.toldCause(b));
  T.toldQuestKill(a);
  T.toldPower(a);
  got.push(T.toldCause(a), T.toldCause(null));
  add('causes', [], got);
}

// a point in the room: out of it where x is below zero, else shifted into the room's frame
const inRoom = (p) => (p[0] < 0 ? null : [p[0] - 10, p[1], p[2] + 5]);

const STRIKERS = {
  none: null,
  foe: { mobileType: 7, ai: { feet: [1, 2, 3] } },
  own: { companion: {}, seq: 2, mobileType: 141, ai: { feet: [12.345678, 0.5, -3.333333] } },
  ownSeq: { companion: {}, _ownSeq: 3, mobileType: 24, ai: { feet: [20, 1, 4.005] } },
  noNumber: { companion: {}, seq: 0, mobileType: 24, ai: { feet: [20, 1, 4] } },
  noSpecies: { companion: {}, seq: 1, mobileType: 'x', ai: { feet: [20, 1, 4] } },
  outOfRoom: { companion: {}, seq: 1, mobileType: 24, ai: { feet: [-5, 1, 4] } },
  noFeet: { companion: {}, seq: 1, mobileType: 24 },
  puppet: { companion: {}, seq: 1, mobileType: 24, puppet: true, ai: { feet: [1, 1, 1] } },
  others: { companion: {}, seq: 1, mobileType: 24, _ownFrom: 'peer', ai: { feet: [1, 1, 1] } },
  dead: { companion: {}, seq: 1, mobileType: 24, dead: true, ai: { feet: [1, 1, 1] } },
};
const FOES = [
  { _gs: 4, ai: { feet: [30.123, 2, 7.777], yaw: 1.25 } },
  { _gs: 9, ai: { feet: [-1, 2, 7] } },
  { _gs: 11 },
];
const HOWS = [null, { fromPlayer: true }, { peer: true }, { round: true }, { round: true, fromPlayer: true }];
const KINDS = ['melee', 'arrow', 'spell', 'fall'];
const CAUSES = [null, 'fall', 'quest', 'charge', 'power'];
// the strikers and foes once, with where inRoom puts their feet; each tell names them by key and index
const room = (o) => (o?.ai?.feet ? inRoom(o.ai.feet) : null);
add('state', [], {
  strikers: Object.fromEntries(Object.entries(STRIKERS).map(([k, s]) => [k, s && { ...s, at: room(s) }])),
  foes: FOES.map((f) => ({ ...f, at: room(f) })),
});

for (const [sk, striker] of Object.entries(STRIKERS)) {
  for (const [fi, f] of FOES.entries()) {
    for (const how of HOWS) {
      for (const kind of KINDS) {
        for (const cause of CAUSES) {
          for (const [asked, ok] of [[false, true], [true, true], [false, false]]) {
            const frames = [];
            const told = T.createGsTold({ send: (fr) => (frames.push(fr), ok), inRoom, asked: () => asked });
            const dmg = 3.5 + f._gs;
            const answer = told.tell(f, kind, dmg, striker, how, cause);
            add('tell', [sk, fi, kind, dmg, how, cause, asked, ok], frames.length ? { answer, frames } : answer);
          }
        }
      }
    }
  }
}

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'dfo-rulesy');
mkdirSync(out, { recursive: true });
const text = JSON.stringify(cases);
if (text.length >= 1_500_000) throw new Error(`d_told.json: ${text.length} bytes, over 1.5 MB`);
writeFileSync(join(out, 'd_told.json'), text);
console.log(`d_told: ${cases.length} cases, ${text.length} bytes`);
