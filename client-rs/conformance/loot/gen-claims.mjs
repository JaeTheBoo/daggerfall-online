// The claimer's ledger (src/systems/loot/claimLedger.js): scripted takes, verdicts, the clock, the teardown and the
// legacy ask, each step's answer and the lines said. The player's hands are real (roomLoot.js liftPiece/givePiece).
import { lootCases } from './cases.mjs';

const src = '../../../src/';
await import('../items/boot.mjs');
const { createClaimLedger } = await import(`${src}systems/loot/claimLedger.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

const c = lootCases();
const view = (k) =>
  k && {
    id: k.id, container: k.container, p: k.p ?? null, sp: k.sp ?? null, n: k.n, give: k.give, at: k.at, lapsed: k.lapsed,
    done: k.done, wait: k.wait, nextAt: k.nextAt, by: k.by ?? null, meta: k.meta,
  };

for (let s = 0; s < 120; s++) {
  const r = seededRolls(`cl${s}`);
  const pick = (l) => l[Math.floor(r() * l.length)];
  const said = [];
  let n = 0;
  const entity = { items: [], goldPieces: 50 };
  const led = createClaimLedger({ entity, say: (l) => said.push(l), newId: () => `me:st:${n++}`, keepMs: 20000, lapseMs: 4000 });
  const steps = [];
  let now = 0;
  const conts = ['b1', 'b2'];
  for (let k = 0; k < 60; k++) {
    now += Math.floor(r() * 2500);
    const op = Math.floor(r() * 9);
    if (op <= 2) {
      const gold = r() < 0.2;
      const item = gold ? { group: 'Currency', templateIndex: 276, stackCount: 10 } : { group: 'Weapons', templateIndex: 131, stackCount: 1 + Math.floor(r() * 5), uid: `u${k}` };
      if (!gold && r() < 0.8) entity.items.push(item);
      const ref = r() < 0.7 ? { p: Math.floor(r() * 4) } : { sp: pick(['peer:st:3', 'x.r0123456789abcdef0123:7', 'y.r0123:7']) };
      const meta = r() < 0.5 ? { by: pick(['o1', 'o2']), cell: k } : { cell: k };
      const want = 1 + Math.floor(r() * 6);
      const cont = pick(conts);
      const cl = led.take(cont, ref, item, want, meta, now);
      steps.push(['take', cont, ref, item, want, meta, now, view(cl)]);
    } else if (op <= 4) {
      const id = `me:st:${Math.floor(r() * (n + 1))}`;
      const g = pick([0, 0, 1, 3, 10]);
      const opt = { ...(r() < 0.5 ? { from: pick(['o1', 'o2']) } : {}), ...(r() < 0.2 ? { withdrawn: true } : {}) };
      steps.push(['resolve', id, g, opt, view(led.resolve(id, g, opt)), [...said]]);
    } else if (op === 5) {
      const d = led.due(now);
      steps.push(['due', now, { lapsed: d.lapsed.map(view), resay: d.resay.map(view), expired: d.expired.map(view) }]);
    } else if (op === 6) {
      const cont = pick([...conts, null]);
      const at = r() < 0.5 ? now : null;
      steps.push(['keep', cont, at, led.keep(cont ? (cl) => cl.container === cont : undefined, at).map(view)]);
    } else if (op === 7) {
      const key = pick(['k1', 'k2', 'k3']);
      const sub = Math.floor(r() * 3);
      if (sub === 0) {
        led.ask(key, now);
        steps.push(['ask', key, now]);
      } else if (sub === 1) steps.push(['askedWithin', key, now, led.askedWithin(key, now, 3000)]);
      else steps.push(['landAsk', key, now, led.landAsk(key, now, 9000)]);
    } else {
      const cont = pick(conts);
      const p = led.pending(cont);
      steps.push(['pending', cont, { places: [...p.places], stored: [...p.stored], open: led.open(cont).map((x) => x.id), size: led.size }]);
    }
  }
  c.add('ledger', [`cl${s}`], steps);
}
console.log(`loot gen-claims: ${c.write('gen-claims.json')} cases`);
