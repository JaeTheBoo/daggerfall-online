// src/systems/questlines/qlActs.js noteAct, setActSink and hearActs against the Rust (crates/dfo-rulesq acts).
//
// Each case is a script: hearers come and go, the sink is set or taken away, acts are said; each step answers
// noteAct's count and what each hearer and the sink heard.
const src = '../../../src/';
const { noteAct, setActSink, hearActs, ACT_IDS } = await import(`${src}systems/questlines/qlActs.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

console.warn = () => {};   // a refused kind's warning is not an answer
const { add, write } = rulesqCases();
for (let seed = 1; seed <= 60; seed++) {
  const rng = mulberry32(seed * 13);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const ops = [];
  const out = [];
  let heard = [];
  for (const n of ['a', 'b', 'c']) hearActs(n, null);
  setActSink(null);
  for (let s = 0; s < 25; s++) {
    const w = rng();
    if (w < 0.2) {
      const name = pick(['a', 'b', 'c']);
      const on = rng() < 0.7;
      ops.push(['hear', name, on]);
      hearActs(name, on ? (k, c) => heard.push([name, k, c]) : null);
      out.push(null);
    } else if (w < 0.35) {
      const ret = pick([null, 2, 0, 3.7, -1, 4294967297]);
      ops.push(['sink', ret]);
      setActSink(ret == null ? null : (k, c) => { heard.push(['sink', k, c]); return ret; });
      out.push(null);
    } else {
      const kind = rng() < 0.15 ? pick(['nope', 'Fish-caught', '']) : pick(ACT_IDS);
      const n = pick([1, 1, 2, 0, -1, 2.7, NaN, 0.5]);
      ops.push(['act', kind, n]);
      heard = [];
      out.push([noteAct(kind, n), heard]);
    }
  }
  add('script', [ops], out);
}
console.log(`c_acts: ${write('c_acts.json')} cases`);
