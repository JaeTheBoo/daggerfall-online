// Made-up answers for the Events tab, in the shapes /v1/staff/events and /v1/staff/event answer, for a page asked to
// show made-up numbers. It keeps its own list for the tab's life, so a start, an end and a boss call show as they would.

const MINUTE = 60_000;

/** A staff event's row as the service shows it. */
function row(id, nowMs, ev, more = {}) {
  return {
    id,
    at: Math.floor((ev.at ?? nowMs) / 1000),
    staff: { id: 'mock000009', name: 'Mock Admin' },
    ev: { fb: 0, by: 'Mock Admin', ...ev },
    state: 'live',
    endedAt: null,
    endedBy: null,
    kills: 0,
    boss: 'none',
    fighters: 0,
    live: true,
    top: [],
    ...more,
  };
}

/** A made-up world of other events around `started`, in the hub's look's shape (server/src/staffWorld.js). */
export function mockWorld(started) {
  const lanes = [0, 1, 2, 3, 4, 5, 6, 7, 8];
  return {
    at: started,
    gates: lanes.map((lane) => {
      const omenAt = started + (lane === 0 ? -30 : 20 + lane * 12) * MINUTE;
      return { lane, n: 900 + lane, omenAt, riseAt: omenAt + 10 * MINUTE, openAt: omenAt + 15 * MINUTE, sealAt: omenAt + 25 * MINUTE, wrathAt: omenAt + 35 * MINUTE,
        site: lane === 0 ? { px: 189, py: 196, nm: 'Glenpoint' } : null, fell: false };
    }),
    serpent: { n: 451, omenAt: started + 50 * MINUTE, riseAt: started + 65 * MINUTE, sealAt: started + 80 * MINUTE, soundAt: started + 90 * MINUTE, site: null, fell: false },
    ketches: [
      { lane: 0, n: 80, phase: 'docked', sightAt: started - 3 * 60 * MINUTE, at: started - 2 * 60 * MINUTE, departAt: started + 5 * 60 * MINUTE, endAt: started + 5 * 60 * MINUTE + 45 * MINUTE, city: 'Daggerfall' },
      { lane: 2, n: 200000080, phase: 'away', sightAt: started + 40 * MINUTE, at: started + 100 * MINUTE, departAt: started + 520 * MINUTE, endAt: started + 565 * MINUTE, city: 'Sentinel' },
    ],
    starfall: { runs: false, festival: null, stars: [] },
    abyss: lanes.map((lane) =>
      lane === 0
        ? { lane, s: 14, phase: 'found', r: 17, at: started - 5 * 60 * MINUTE, until: started + 43 * 60 * MINUTE, foundAt: started - 60 * MINUTE, finder: 'Sela the Quick', fellAt: null, top: null, nextAt: null }
        : { lane, s: 0, phase: 'gone', r: -1, at: started, until: started, foundAt: null, finder: null, fellAt: null, top: null, nextAt: started + lane * 30 * MINUTE },
    ),
    dragons: [{ w: 1, landAt: started - 8 * MINUTE, leaveAt: started + 32 * MINUTE, px: 600, py: 140, cell: 16, shiny: false }],
    raids: null,
    elite: { live: 2, between: false, until: started + 2 * 60 * MINUTE },
  };
}

/** A list of made-up events that answers the tab's requests. @param {() => number} now */
export function createEventsMock(now = () => Date.now()) {
  const started = now();
  let made = 0;
  const rows = [
    row('mockevent1', started, { id: 'mockevent1', rg: 17, loc: 1231, px: 207, py: 213, nm: 'Daggerfall', ct: 1, mt: [7, 12, 21], n: 40, m: 16, b: 24, bs: 220, bh: 10, hp: 0, at: started - 20 * MINUTE, ue: started + 40 * MINUTE, eb: 1 }, { kills: 9, fighters: 4, top: [['Grimbold', 5, 1], ['Sela the Quick', 3, 0]] }),
    row('mockevent2', started, { id: 'mockevent2', rg: 23, loc: 601, px: 859, py: 244, nm: 'Wayrest', ct: 1, mt: [25, 26, 27], n: 500, m: 105, b: 31, bs: 300, bh: 10, hp: 60000, at: started - 4 * MINUTE, ue: started + 126 * MINUTE, eb: 1, tb: 1, fm: 0, go: started + 6 * MINUTE }),
    row('mockevent3', started, { id: 'mockevent3', rg: 20, loc: 6, px: 397, py: 343, nm: 'Sentinel', ct: 1, mt: [1], n: 20, m: 10, b: 1, bs: 150, bh: 10, hp: 0, at: started - 90 * MINUTE, ue: started - 30 * MINUTE, eb: 0 }, { state: 'ended', live: false, endedBy: 'game', endedAt: Math.floor((started - 30 * MINUTE) / 1000), kills: 20, boss: 'fallen' }),
  ];
  const world = mockWorld(started);
  const seats = [{ key: 7101, kind: 'siege', tier: 'palace', startsAt: Math.floor(started / 1000) + 3 * 3600, endsAt: Math.floor(started / 1000) + 3 * 3600 + 1800, name: 'Wayrest', region: 23, px: 859, py: 244 }];
  const ok = (data) => ({ ok: true, data, status: 200 });
  const refuse = (error, status) => ({ ok: false, error, status });

  /** The answer a route would give. @param {string} path @param {any} body */
  function answer(path, body = {}) {
    if (path === '/v1/staff/events') return ok({ events: rows.map((item) => ({ ...item })), next: null, relay: true, max: 4, world, seats });
    if (path !== '/v1/staff/event') return null;
    const nowMs = now();
    if (body.op === 'abyss') {
      const lane = world.abyss.find((abyss) => abyss.lane === body.lane);
      if (!lane) return refuse('event-abyss-lane', 400);
      if (lane.phase !== 'gone') return refuse('event-abyss-standing', 409);
      Object.assign(lane, { s: lane.lane * 1000 + 1, phase: 'risen', r: body.region >= 0 ? body.region : -1, at: nowMs, until: nowMs + 48 * 60 * MINUTE, nextAt: null });
      return ok({ ok: true, world });
    }
    if (body.op === 'start' || body.op === 'toybox') {
      if (rows.filter((item) => item.state === 'live').length >= 4) return refuse('event-full', 409);
      made += 1;
      const id = `mocknew${made}`;
      const ev = body.op === 'start'
        ? { ...body.ev, id, at: nowMs, ue: body.ev.mins ? nowMs + body.ev.mins * MINUTE : 0 }
        : { ...body.city, id, ct: 1, mt: body.kind === 'dragon' ? [512] : [25], n: body.kind === 'dragon' ? 1 : 500, m: body.kind === 'dragon' ? 1 : 105, b: body.kind === 'dragon' ? 512 : 31, bs: 300, bh: 10, hp: 0, at: nowMs, ue: nowMs + 130 * MINUTE, eb: 1, tb: body.kind === 'dragon' ? 2 : 1, fm: 0, go: nowMs + 10 * MINUTE };
      const startedRow = row(id, nowMs, ev);
      rows.unshift(startedRow);
      return ok({ ok: true, event: { ...startedRow } });
    }
    const found = rows.find((item) => item.id === body.id);
    if (!found || found.state !== 'live') return refuse('event-gone', 404);
    if (body.op === 'end') Object.assign(found, { state: 'ended', live: false, endedBy: 'staff', endedAt: Math.floor(nowMs / 1000) });
    else if (body.op === 'boss') Object.assign(found, { boss: 'due', ev: { ...found.ev, fb: (found.ev.fb ?? 0) + 1 } });
    else return refuse('body', 400);
    return ok({ ok: true, event: { ...found } });
  }
  return { answer };
}
