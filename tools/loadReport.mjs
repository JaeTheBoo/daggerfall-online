// One table a step from everything a fleet run leaves: the fleet's own figures (tools/loadFleet.mjs --json), each
// host's samples (tools/hostSampler.mjs) and the game server's journal, each cut to the seconds the step played.
// It answers what a load test is for: at each size, what the players felt, what each service cost, which worker
// was the busiest and what the server refused.
//
//   node tools/loadReport.mjs --fleet fleet.json --box box.jsonl --vps vps.jsonl --journal gs.log [--json out.json]
//
// `--journal` is `journalctl -u <the game server> -o short-unix`: a line starts with its time in seconds.
import { lifeLine } from './lib/botLife.mjs';
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { readGsLine } from './lib/gsJournal.mjs';

const num = (v) => (Number.isFinite(Number(v)) ? Number(v) : null);
const max = (list) => (list.length ? Math.max(...list) : null);
const round = (v, places = 2) => (v == null ? null : Math.round(v * 10 ** places) / 10 ** places);

/** The game server's own line about its main loop, as its figures, or null for any other line. */
export function mainLine(text) {
  const m = /^main: seats (\d+) workers (\d+)\/(\d+) loop p50 ([\d.]+) ms p99 ([\d.]+) ms max ([\d.]+) ms busy (\d+)% rss (\d+) MB/.exec(text);
  return m ? { seats: +m[1], workers: +m[2], of: +m[3], p50: +m[4], p99: +m[5], max: +m[6], busy: +m[7], rssMb: +m[8] } : null;
}

/** A room worker's own line, as its figures, or null. */
export function workerLine(text) {
  const m = /^worker (\d+): rooms (\d+) seats (\d+) ticks (\d+) p50 ([\d.]+) ms p99 ([\d.]+) ms late p99 ([\d.]+) ms busy (\d+)% heap (\d+) MB builds waiting (\d+) lines dropped (\d+)/.exec(text);
  return m ? { worker: +m[1], rooms: +m[2], seats: +m[3], ticks: +m[4], p50: +m[5], p99: +m[6], late: +m[7], busy: +m[8], heapMb: +m[9], builds: +m[10], dropped: +m[11] } : null;
}

/** A journal's lines as `[ms, text]`, from `-o short-unix`: the time, the host, the unit and its pid, then the line. */
export function journalOf(text) {
  const out = [];
  for (const line of text.split('\n')) {
    const m = /^(\d+(?:\.\d+)?) \S+ \S+: (.*)$/.exec(line);
    if (m) out.push([Math.round(Number(m[1]) * 1000), m[2]]);
  }
  return out;
}

/**
 * What the game server said of itself and of its seats between `from` and `to`: the main loop at its worst, each
 * worker at its worst and the busiest one, every seat line by its kind, the refusals by their reason and the lines
 * no pattern knows that look like a fault.
 */
export function gsOf(lines, from, to) {
  const main = [];
  const workers = new Map();
  const kinds = {};
  const refusals = {};
  const faults = [];
  for (const [at, text] of lines) {
    if (at < from || at > to) continue;
    const m = mainLine(text);
    if (m) {
      main.push(m);
      continue;
    }
    const w = workerLine(text);
    if (w) {
      const was = workers.get(w.worker) ?? { worker: w.worker, rooms: 0, seats: 0, p99: 0, late: 0, busy: 0, heapMb: 0, builds: 0, dropped: 0 };
      for (const k of ['rooms', 'seats', 'p99', 'late', 'busy', 'heapMb', 'builds']) was[k] = Math.max(was[k], w[k]);
      was.dropped += w.dropped;
      workers.set(w.worker, was);
      continue;
    }
    const refused = /^(\w+): .* asked for .*: refused, (.*)$/.exec(text);
    if (refused) refusals[`${refused[1]}: ${refused[2]}`] = (refusals[`${refused[1]}: ${refused[2]}`] ?? 0) + 1;
    const read = readGsLine(text);
    if (read && read.kind !== 'unread' && read.kind !== 'server') kinds[read.kind] = (kinds[read.kind] ?? 0) + 1;
    else if (/error|threw|unhandled|rejection/i.test(text)) faults.push(text.slice(0, 200));
  }
  const all = [...workers.values()];
  const busiest = all.sort((a, b) => b.busy - a.busy || b.p99 - a.p99)[0] ?? null;
  return {
    main: main.length ? { samples: main.length, seats: max(main.map((m) => m.seats)), p99: max(main.map((m) => m.p99)), max: max(main.map((m) => m.max)), busy: max(main.map((m) => m.busy)), rssMb: max(main.map((m) => m.rssMb)) } : null,
    workers: all.length ? { n: all.length, withSeats: all.filter((w) => w.seats > 0).length, seatsMost: max(all.map((w) => w.seats)), roomsMost: max(all.map((w) => w.rooms)), p99: max(all.map((w) => w.p99)), late: max(all.map((w) => w.late)), busy: max(all.map((w) => w.busy)), heapMb: max(all.map((w) => w.heapMb)), builds: max(all.map((w) => w.builds)), dropped: all.reduce((s, w) => s + w.dropped, 0), busiest } : null,
    kinds,
    refusals,
    faults: faults.slice(0, 20),
    faultCount: faults.length,
  };
}

/** A host's sampler lines: its first line says the host, each other one is a sample. */
export function samplesOf(text) {
  const rows = text.split('\n').filter(Boolean).map((l) => JSON.parse(l));
  return { head: rows.find((r) => r.host !== undefined) ?? null, samples: rows.filter((r) => r.units !== undefined && !Array.isArray(r.units)) };
}

/**
 * What a host cost between `from` and `to`: each unit's cores (its CPU seconds over the time between samples) at
 * the mean and at the worst, its memory at the most, the busiest threads of the sampled unit, the load, the memory
 * left at its least, the network's rate and the sockets at their most. `group(unit)` names the row a unit is summed
 * into: sixteen relays are one row.
 */
export function hostOf(samples, from, to, group = (unit) => unit.replace(/@\d+/, '@*').replace(/\.service$/, '')) {
  const win = samples.filter((s) => s.at >= from && s.at <= to);
  if (win.length < 2) return null;
  const first = win[0];
  const last = win.at(-1);
  const seconds = (last.at - first.at) / 1000;
  const units = {};
  for (const unit of Object.keys(last.units)) {
    const name = group(unit);
    const row = (units[name] ??= { n: 0, cores: 0, coresWorst: 0, oneWorst: 0, rssMb: 0 });
    row.n += 1;
    row.cores += ((last.units[unit]?.cpuS ?? 0) - (first.units[unit]?.cpuS ?? 0)) / seconds;
    row.rssMb += max(win.map((s) => s.units[unit]?.rssMb ?? 0));
  }
  // the worst span between two samples, for a row as a whole and for its one busiest unit
  for (let k = 1; k < win.length; k++) {
    const dt = (win[k].at - win[k - 1].at) / 1000;
    if (!(dt > 0)) continue;
    const span = {};
    for (const unit of Object.keys(win[k].units)) {
      const cores = ((win[k].units[unit]?.cpuS ?? 0) - (win[k - 1].units[unit]?.cpuS ?? 0)) / dt;
      const name = group(unit);
      span[name] = (span[name] ?? 0) + cores;
      if (units[name]) units[name].oneWorst = Math.max(units[name].oneWorst, cores);
    }
    for (const [name, cores] of Object.entries(span)) if (units[name]) units[name].coresWorst = Math.max(units[name].coresWorst, cores);
  }
  for (const row of Object.values(units)) for (const k of ['cores', 'coresWorst', 'oneWorst']) row[k] = round(row[k]);
  let threads = null;
  if (first.threads && last.threads) {
    const was = new Map(first.threads.map(([tid, , cpu]) => [tid, cpu]));
    const used = last.threads.map(([tid, name, cpu]) => ({ name, cores: (cpu - (was.get(tid) ?? cpu)) / seconds })).sort((a, b) => b.cores - a.cores);
    threads = { n: used.length, busiest: used.slice(0, 5).map((t) => `${t.name} ${round(t.cores)}`), over80: used.filter((t) => t.cores >= 0.8).length, over50: used.filter((t) => t.cores >= 0.5).length };
  }
  return {
    samples: win.length,
    seconds: round(seconds, 0),
    units,
    threads,
    load: max(win.map((s) => s.load?.[0] ?? 0)),
    memLeastMb: Math.min(...win.map((s) => s.mem?.availMb ?? Infinity)),
    netMbS: { rx: round((last.net.rx - first.net.rx) / seconds / 1e6), tx: round((last.net.tx - first.net.tx) / seconds / 1e6) },
    sockets: max(win.map((s) => s.sockets ?? 0)),
  };
}

/** A fleet's row as the report reads it. */
const fleetOf = (row) => ({ bots: row.bots, late: row.late ?? 0, relay: row.relay, gs: row.gs, pose: row.pose, account: row.account, cpu: row.cpu, led: row.led ?? null, life: row.life ?? null, feel: row.feel ?? null });

/**
 * One step of a run as its report: the bots' own row, the game server's word and each host's cost. `others` are the
 * same step's rows from the fleet's other parts, each `{ name, row }`: a fleet run from two machines. The hosts are
 * cut to the time every part played.
 */
export function stepOf(row, { journal = [], box = [], vps = [] } = {}, others = []) {
  const spans = [row, ...others.map((o) => o.row)].map((r) => r.played).filter((p) => Number.isFinite(p?.from) && Number.isFinite(p?.to));
  const from = spans.length ? Math.max(...spans.map((p) => p.from)) : NaN;
  const to = spans.length ? Math.min(...spans.map((p) => p.to)) : NaN;
  const timed = Number.isFinite(from) && Number.isFinite(to) && to > from;
  return {
    bots: row.bots + others.reduce((s, o) => s + (o.row.bots ?? 0), 0),
    played: timed ? { from, to } : (row.played ?? null),
    fleet: fleetOf(row),
    others: others.map((o) => ({ name: o.name, fleet: fleetOf(o.row) })),
    gs: timed ? gsOf(journal, from, to) : null,
    box: timed ? hostOf(box, from, to) : null,
    vps: timed ? hostOf(vps, from, to) : null,
  };
}

const unitsText = (h) => (h ? Object.entries(h.units).map(([name, u]) => `${name}${u.n > 1 ? ` x${u.n}` : ''} ${u.cores} cores (worst ${u.coresWorst}${u.n > 1 ? `, one ${u.oneWorst}` : ''}), ${u.rssMb} MB`).join('; ') : 'no samples');

/** One part of a fleet at a step, in lines a person reads. */
function fleetText(f) {
  const out = [];
  out.push(`  joined: relay ${f.relay?.welcomed}/${f.relay?.of} (p50 ${f.relay?.p50} ms, p99 ${f.relay?.p99} ms), game server ${f.gs?.welcomed}/${f.gs?.of} (p50 ${f.gs?.p50} ms, p99 ${f.gs?.p99} ms); still in ${f.relay?.held}, on the game server ${f.gs?.held}/${f.gs?.want}`);
  out.push(`  felt: pose age p50 ${f.pose?.p50} ms, p99 ${f.pose?.p99} ms; flags ${f.gs?.flags}, fixes ${f.gs?.fixes}; closes relay ${JSON.stringify(f.relay?.closes ?? {})}, game server ${JSON.stringify(f.gs?.closes ?? {})}`);
  out.push(`  accounts: ${f.account?.calls} calls, errors ${JSON.stringify(f.account?.errors ?? {})}`);
  out.push(`  the bots' own machine: thread at most ${round(f.cpu?.threadMax)} of a core, loop p99 ${round(f.cpu?.loopP99Ms, 0)} ms${f.cpu?.saturated ? ' - SATURATED: the bots were a limit here' : ''}`);
  if (f.led) {
    const w = f.led.waits ?? {};
    out.push(`  held foes: ${f.led.field} bodies in cells, ${f.led.crossings} crossings; ${f.led.asks} asked, ${f.led.stood} stood, ${f.led.refused} refused; ${f.led.swings} swings (${f.led.landed} landed, ${f.led.blowsRefused} refused by the server), verdict wait p50 ${w.verdict?.p50} ms p99 ${w.verdict?.p99} ms; ${f.led.kills} kills, ${f.led.claims} claims, ${f.led.granted} granted (wait p50 ${w.claim?.p50} ms p99 ${w.claim?.p99} ms); carried ${f.led.carried}: kept ${f.led.carryKept}, lost ${f.led.carryLost}; ${f.led.deaths} deaths`);
  }
  if (f.life) out.push(`  lives: ${lifeLine(f.life)}`);
  if (f.feel?.measures) {
    const m = f.feel.measures;
    const one = (k) => (m[k]?.n ? `${k} ${m[k].p50}/${m[k].p95}/${m[k].p99} ${m[k].unit ?? ''} (${m[k].n})` : `${k} -`);
    out.push(`  feel, ${f.feel.bots} bots, p50/p95/p99: ${['roundTrip', 'blow', 'take', 'foeGap'].map(one).join('; ')}; blows ${f.feel.counts?.blows ?? 0}, no answer ${f.feel.counts?.unanswered ?? 0}`);
  }
  return out;
}

/** A step's report in lines a person reads. */
export function stepText(s, name = 'the bots') {
  const out = [`== ${s.bots} bots`];
  for (const part of [{ name, fleet: s.fleet }, ...(s.others ?? [])]) {
    if (s.others?.length) out.push(` ${part.name}: ${part.fleet.bots} bots${part.fleet.late ? `, joined ${part.fleet.late} s late` : ''}`);
    out.push(...fleetText(part.fleet));
  }
  if (s.gs?.main) out.push(`  game server main: ${s.gs.main.seats} seats, loop p99 ${s.gs.main.p99} ms, worst step ${s.gs.main.max} ms, busy ${s.gs.main.busy}%, ${s.gs.main.rssMb} MB`);
  if (s.gs?.workers) {
    const w = s.gs.workers;
    out.push(`  workers: ${w.withSeats} of ${w.n} with seats, most on one ${w.seatsMost} seats in ${w.roomsMost} rooms; tick p99 ${w.p99} ms, late p99 ${w.late} ms, busiest ${w.busy}% (worker ${w.busiest?.worker}), heap ${w.heapMb} MB, builds waiting ${w.builds}, lines dropped ${w.dropped}`);
  }
  if (s.gs) out.push(`  the server said: ${JSON.stringify(s.gs.kinds)}; refused ${JSON.stringify(s.gs.refusals)}; fault lines ${s.gs.faultCount}`);
  out.push(`  the box: ${unitsText(s.box)}${s.box ? `; load ${s.box.load}, memory left ${s.box.memLeastMb} MB, net ${s.box.netMbS.rx}/${s.box.netMbS.tx} MB/s in/out, sockets ${s.box.sockets}` : ''}`);
  if (s.box?.threads) out.push(`  game server threads: ${s.box.threads.over80} at 0.8 of a core or more, ${s.box.threads.over50} at 0.5 or more; busiest ${s.box.threads.busiest.join(', ')}`);
  out.push(`  the VPS: ${unitsText(s.vps)}${s.vps ? `; load ${s.vps.load}, memory left ${s.vps.memLeastMb} MB` : ''}`);
  return out;
}

if (isMain(import.meta.url)) {
  const arg = (name) => {
    const k = process.argv.indexOf(`--${name}`);
    return k > 0 ? process.argv[k + 1] : null;
  };
  const text = (name) => (arg(name) ? readFileSync(arg(name), 'utf8') : '');
  const fleet = JSON.parse(text('fleet'));
  // a fleet run in parts: --fleet2, --fleet3 and so on are its other parts' files, --name and --name2... their names
  const more = [];
  for (let k = 2; arg(`fleet${k}`); k++) more.push({ name: arg(`name${k}`) ?? `part ${k}`, steps: JSON.parse(text(`fleet${k}`)).steps ?? [] });
  const sources = { journal: journalOf(text('journal')), box: samplesOf(text('box')).samples, vps: samplesOf(text('vps')).samples };
  const steps = (fleet.steps ?? []).map((row, k) => stepOf(row, sources, more.filter((m) => m.steps[k]).map((m) => ({ name: m.name, row: m.steps[k] }))));
  for (const s of steps) for (const line of stepText(s, arg('name') ?? 'the bots')) console.log(line);
  if (arg('json')) writeFileSync(arg('json'), JSON.stringify({ knobs: fleet.knobs, steps }, null, 2));
}
