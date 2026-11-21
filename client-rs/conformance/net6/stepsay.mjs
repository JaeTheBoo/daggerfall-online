// dfo-net step_say: net/stepSay.js's step words (`jp` a placement's count, `tv` a journey's top pace) over a script of
// placements, time scales and poses said, each word's answer kept. Writes stepsay/steps.json, read by
// crates/dfo-net/tests/net6_stepsay.rs.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function stepsay(dir) {
  const { bodyPlaced, stepWords, _resetStepSay } = await import('../../../src/net/stepSay.js');
  const { setTimeScale } = await import('../../../src/systems/timeScale.js');
  const { STEP_SAY_MS, STEP_PLACED_MAX } = await import('../../../src/net/realm/stepLaw.js');
  _resetStepSay();
  setTimeScale(1);
  const steps = [];
  const words = (now) => steps.push({ op: 'words', now, out: stepWords(now) });
  const placed = (now) => { bodyPlaced(now); steps.push({ op: 'placed', now }); };
  const scale = (n) => { const v = setTimeScale(n); steps.push({ op: 'scale', n: v }); };
  words(1000);
  placed(2000);
  words(2000);
  words(2000 + STEP_SAY_MS - 1);
  words(2000 + STEP_SAY_MS);
  placed(70_000);
  placed(70_001);
  words(70_002);
  scale(37.2);
  words(80_000);
  scale(5);
  words(90_000);
  words(80_000 + STEP_SAY_MS - 1);
  words(80_000 + STEP_SAY_MS);
  scale(100);
  words(200_000);
  scale(1);
  words(200_000 + STEP_SAY_MS);
  // the count goes round past its top, never to nothing
  for (let i = 0; i < STEP_PLACED_MAX + 2; i++) placed(300_000 + i);
  words(300_500);
  setTimeScale(1);
  _resetStepSay();
  writeFileSync(join(dir, 'steps.json'), JSON.stringify({ steps }));
}
