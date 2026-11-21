// ui/deathScreen.js's sequence and keys (crates/dfo-rulesv death_screen): fallCurve, riseHint, and DeathScreen run
// over scripted frames - ticks against a wall clock, Enter, the fall's tilt - on both skins, online and offline, a
// Legacy rise, a wild death with time served. Each step records what the hosts read: drop, fade, the reset, the clock,
// whether Enter rises, the seconds left, the hint the classic face says, and the tilted pitch.
const src = '../../../src/';
globalThis.localStorage ??= { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const ds = await import(`${src}ui/deathScreen.js`);
const { setUiSkin, isEnhanced } = await import(`${src}systems/uiSkin.js`);
const { setWildDeath } = await import(`${src}systems/wild/wildZone.js`);
const { t } = await import(`${src}systems/textManager.js`);
const { rulesvCases, mulberry32 } = await import('./cases.mjs');
const c = rulesvCases();

for (let i = 0; i <= 400; i++) {
  const e = i * 0.0125 - 0.5;
  c.add('fallCurve', [e], ds.fallCurve(e));
}
for (const h of ['ENTER end   F11 load', 'ENTER end', 'nothing', '', null, 'ENTER end ENTER end']) c.add('riseHint', [h], ds.riseHint(h));

/** The hint the classic face draws, as draw() picks it. */
const hintOf = (s) =>
  s.online
    ? !s.canRise
      ? t('death.risingInWild', 'RISING IN {n}', { n: s.respawnIn })
      : t('death.risingIn', 'RISING IN {n}   ENTER now', { n: s.respawnIn })
    : s.rises
      ? ds.riseHint(s.hint)
      : s.hint;

const rnd = mulberry32(0x0dead);
const pick = (a) => a[Math.floor(rnd() * a.length)];
for (let n = 0; n < 120; n++) {
  const o = {
    enhanced: pick([false, true]),
    online: pick([false, true]),
    rises: pick([false, true]),
    penalty: pick([true, false]),
    gold: pick([0, 9, 10, 1234, 99999]),
    eye: pick([null, 1.7, 2.51, 0.8]),
    capsule: pick([null, 1.8, 2.6]),
    hint: pick(['ENTER end   F11 load', 'ENTER end']),
    wild: pick([null, null, { killer: 'Rat', served: 0 }, { served: 4.5 }, { served: 30 }]),
  };
  setUiSkin(o.enhanced ? 'enhanced' : 'classic');
  setWildDeath(o.wild);
  let now = 1_000_000;
  const s = new ds.DeathScreen({
    ...(o.eye === null ? {} : { eyeHeight: o.eye }),
    ...(o.capsule === null ? {} : { capsuleHeight: o.capsule }),
    hint: o.hint,
    online: o.online,
    rises: () => o.rises,
    penalty: o.penalty,
    entity: { goldPieces: o.gold, raceId: 1, gender: 'male' },
    wall: () => now,
  });
  const pitch0 = pick([0, -0.4, 0.9]);
  const cam = { pitch: pitch0 };
  const steps = [];
  const look = () => ({
    drop: s.drop,
    fade: s.sequence.fade,
    elapsed: s.sequence.elapsed,
    reset: s.sequence.reset,
    clock: s.clock,
    canRise: s.canRise,
    respawnIn: s.respawnIn,
    hold: s.online ? s.holdSeconds : null,
    hint: hintOf(s),
    pitch: cam.pitch,
    goldLoss: s.goldLoss,
  });
  const ops = [];
  for (let k = 0; k < 40; k++) {
    const r = rnd();
    if (r < 0.7) ops.push(['tick', pick([0, 0.016, 0.1, 0.1, 0.5, 2, -1]), pick([0, 16, 100, 100, 900, 4000])]);
    else if (r < 0.85) ops.push(['tilt']);
    else if (r < 0.95) ops.push(['enter']);
    else ops.push(['restore']);
  }
  for (const op of ops) {
    if (op[0] === 'tick') {
      now += op[2];
      s.tick(op[1]);
    } else if (op[0] === 'tilt') s.tiltView(cam);
    else if (op[0] === 'enter') s.input('confirm');
    else s.restoreView();
    steps.push(look());
  }
  c.add('screen', [o, pitch0, ops], { enhanced: isEnhanced(), steps });
}
setWildDeath(null);
console.log(`b_death_screen.json: ${c.write('b_death_screen.json')} cases`);
