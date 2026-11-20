// The foes' and doors' display side against the JS: src/scenes/dragonHost.js (dragonAct, dragonSkyAt, skyWatchAt),
// dragonViewHost.js (the seats), siegeNpcs.js (siegeNpcLook, siegeNpcAct), witchesHost.js (the offering's words),
// newEraHost.js (newEraVoiceOf), instanceDoor.js (INSTANCE_TEXT) and quest/questlineOffers.js (takeWords, letterText).
// Reads no game data. Read by crates/dfo-hosts/tests/scb_foes.rs and crates/dfo-ui-systems/tests/scb_foes.rs.
const D = await import('../../../src/scenes/dragonHost.js');
const V = await import('../../../src/scenes/dragonViewHost.js');
const S = await import('../../../src/scenes/siegeNpcs.js');
const W = await import('../../../src/scenes/witchesHost.js');
const N = await import('../../../src/scenes/newEraHost.js');
const I = await import('../../../src/scenes/instanceDoor.js');
const Q = await import('../../../src/scenes/quest/questlineOffers.js');
const L = await import('../../../src/net/dragon/dragonLaw.js');

const actOut = (a) => ({ act: a.act, record: a.anims[0].record, fps: a.anims[0].fps, frame: a.frame, loop: a.loop, k: a.k ?? null });

function dragon() {
  const states = [
    null,
    { md: 0, ma: 0 },
    { md: 1, ma: 5000 },
    { fell: { at: 1000 }, legs: [{ k: 'line', at: 1200, ms: 1500 }] },
    { fell: { at: 1000 }, legs: [{ k: 'orbit', at: 1200 }] },
    { fell: { at: 1000 }, legs: [] },
  ];
  const blows = [null, { at: 4000, wu: 1200 }, { at: 4000, wu: 0 }];
  const acts = [];
  for (const [si, s] of states.entries())
    for (const [bi, blow] of blows.entries())
      for (const t of [0, 1500, 2900, 3000, 3500, 4100, 4700, 6000, 12345])
        for (const moving of [false, true])
          for (const hurtAt of [-1e9, t - 100])
            acts.push({ si, bi, t, moving, hurtAt, ...actOut(D.dragonAct(s, t, blow, moving, hurtAt)) });
  // omens that bring a dragon, and where an unfought one flies
  const omens = [];
  for (let s = 0; omens.length < 6 && s < 5000; s++) {
    const o = { w: 490000 + (s % 3), s };
    if (L.isDragonOmen(o)) omens.push(o);
  }
  const sky = omens.flatMap((o) => {
    const p = L.dragonTimes(o);
    return [p.landAt, p.landAt + 60000, p.leaveAt - 1, p.leaveAt + 5000, p.leaveAt + 20000].map((t) => ({ o, t, p: D.dragonSkyAt({ ...p, s: o.s }, t) }));
  });
  const watch = [];
  for (const o of omens) {
    const p = L.dragonTimes(o);
    for (const t of [p.landAt - 1, p.landAt, p.leaveAt + 1000, p.leaveAt + L.DRAGON_REMAINS_MS])
      for (const told of [true, false]) {
        const seeds = { [o.w - 1]: told ? 7 : null, [o.w]: o.s, [o.w + 1]: told ? 7 : null };
        watch.push({ t, seeds, out: D.skyWatchAt(t, (w) => seeds[w] ?? null) });
      }
  }
  const seats = [0, -1, 3.5, 12].flatMap((h) => ['', '5', '19#2', '20', '24#1', 'x', ' 21', '-30'].map((r) => ({ h, r, over: V.dragonSeatOver(h), share: V.dragonRiderSeatShare(r), lift: V.dragonAuraLift(h, r) })));
  return { acts, sky, watch, seats };
}

function siege() {
  const looks = [['guard', 'n0'], ['rebel', 'n1'], ['rebel', 'n2'], ['rebel', 'n5'], ['captain', 'n9'], ['bogus', 'x'], ['rebel', 'n-4'], ['rebel', 'n']].map(([kind, id]) => ({ kind, id, ...S.siegeNpcLook({ kind, id }) }));
  const acts = [];
  const base = { id: 'n1', kind: 'rebel', hp: 10, max: 10, x: 0, z: 0, tx: 0, tz: 0, at: 1000, down: false, atk: 0, hurtAt: -1e9 };
  const ns = [
    base,
    { ...base, kind: 'guard', id: 'n0', tx: 50, tz: 10 },
    { ...base, down: true, at: 2000 },
    { ...base, atk: 5000 },
    { ...base, kind: 'captain', id: 'n3', atk: 5000, hurtAt: 4800 },
    { ...base, kind: 'nobody', atk: 5000 },
  ];
  for (const [ni, n] of ns.entries())
    for (const now of [1500, 2100, 2500, 3000, 4200, 4600, 4900, 5100, 5500, 5700, 9000]) {
      const look = S.siegeNpcLook(n);
      acts.push({ ni, now, n, mobile: look.mobile, ...actOut(S.siegeNpcAct(n, now, look)) });
    }
  return { looks, acts };
}

function words() {
  const T = W.OFFERING_TEXT;
  const witches = { key: W.offeringKey(7, 12345), whose: T.whose('Morwen'), take: T.take(), fill: T.fill(), takeIn: T.takeIn(), setOut: T.setOut(), steal: T.steal(), filled: [0, 1, 2, 5].map(T.filled), tookIn: [0, 1, 3].map(T.tookIn) };
  const voices = [
    [['Samantha', 'en-US'], ['Daniel', 'en-GB'], ['Thomas', 'fr-FR']],
    [['Samantha', 'en-US'], ['Karen', 'en_AU']],
    [['Luciana', 'pt-BR'], ['Joana', 'pt-PT']],
    [],
  ];
  const voice = voices.flatMap((vs) => ['en', 'pt-BR', 'fr', '', 'de'].map((lang) => {
    const v = N.newEraVoiceOf(vs.map(([name, lang]) => ({ name, lang })), lang || undefined);
    return { vs, lang, pick: v ? vs.findIndex(([n]) => n === v.name) : null };
  }));
  const X = I.INSTANCE_TEXT;
  const instance = { line: X.line(), holdLine: X.holdLine(), public: X.public(), mine: X.mine(), join: X.join('Ann'), castle: X.castle(), castleLine: X.castleLine(), leave: X.leave(), questHere: X.questHere(), questPublic: X.questPublic(), unavailable: X.unavailable(), refused: X.refused() };
  const take = [[{ ok: true }, 'The Wyrd'], [{ ok: false, reason: 'noplace' }, 'X'], [{ ok: false, reason: 'other' }, 'X'], [null, 'X']].map(([r, title]) => ({ ok: !!r?.ok, reason: r?.reason ?? null, title, out: Q.takeWords(r, title) }));
  const letters = [
    ['Dear friend,', '', 'The road', 'is long.', '', '', '  Come soon.  ', 'Yours'],
    ['', '', 'one'],
    ['a', 'b', 'c'],
    ['a', '', '', '', 'b', ''],
    [],
  ].map((rows) => ({ rows, out: Q.letterText(rows) }));
  return { witches, voice, instance, take, letters };
}

export default async function () {
  return { dragon: dragon(), siege: siege(), words: words() };
}
