// A host's own figures while a bot fleet runs against it: each systemd unit's CPU and memory by its control group
// (so every process and thread of a service is in its sum), the busiest threads of one unit (the game server's room
// workers), the load, the memory left, the bytes over the network and the sockets on a port. One JSON line a sample,
// so a run that dies keeps what it wrote. Linux only: it reads /proc and /sys, and asks systemctl for a unit's group.
//
//   node tools/hostSampler.mjs --out box.jsonl --every 5 --units dfo-beta-gs,dfo-beta-relay@*,caddy --threads dfo-beta-gs
//
// tools/loadReport.mjs turns two hosts' lines and a fleet's steps into one table.
import { readFileSync, readdirSync, appendFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

/** The ticks a second /proc counts CPU time in. Linux has said 100 since 2.6 on every architecture it runs on here. */
export const PROC_HZ = 100;

const read = (path) => {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return null;
  }
};
const sh = (cmd, args) => {
  try {
    return execFileSync(cmd, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return '';
  }
};

/** The units a pattern names: itself, or for a template with a star each of its running instances. */
export function unitsOf(pattern, list = (p) => sh('systemctl', ['list-units', p, '--no-legend', '--plain'])) {
  if (!pattern.includes('*')) return [pattern.endsWith('.service') ? pattern : `${pattern}.service`];
  return list(pattern)
    .split('\n')
    .map((line) => line.trim().split(/\s+/)[0])
    .filter((name) => name && name.endsWith('.service'));
}

/** A control group's CPU seconds and memory, as cgroup v2 keeps them, or null where it has none. */
export function groupOf(text) {
  if (!text?.cpu) return null;
  const usec = /^usage_usec (\d+)/m.exec(text.cpu)?.[1];
  if (usec == null) return null;
  return { cpuS: Number(usec) / 1e6, rssMb: text.memory == null ? null : Math.round(Number(text.memory) / 1048576) };
}

/** One thread's line of /proc/<pid>/task/<tid>/stat as its name and CPU seconds. The name may hold spaces and brackets. */
export function threadOf(stat) {
  const open = stat.indexOf('(');
  const close = stat.lastIndexOf(')');
  if (open < 0 || close < open) return null;
  const rest = stat.slice(close + 2).split(' ');
  // after the name: state is field 3, so utime and stime (fields 14 and 15) are at 11 and 12 here
  const ticks = Number(rest[11]) + Number(rest[12]);
  return Number.isFinite(ticks) ? { name: stat.slice(open + 1, close), cpuS: ticks / PROC_HZ } : null;
}

/** The bytes in and out over every interface but the loopback, from /proc/net/dev. */
export function netOf(text) {
  let rx = 0;
  let tx = 0;
  for (const line of (text ?? '').split('\n').slice(2)) {
    const [name, rest] = line.split(':');
    if (!rest || name.trim() === 'lo') continue;
    const f = rest.trim().split(/\s+/);
    rx += Number(f[0]) || 0;
    tx += Number(f[8]) || 0;
  }
  return { rx, tx };
}

/** MemAvailable and MemTotal in MB. */
export function memOf(text) {
  const kb = (key) => Number(new RegExp(`^${key}:\\s+(\\d+)`, 'm').exec(text ?? '')?.[1] ?? NaN);
  return { availMb: Math.round(kb('MemAvailable') / 1024), totalMb: Math.round(kb('MemTotal') / 1024) };
}

function sample({ units, groups, threadsOf, port }) {
  const out = { at: Date.now(), load: (read('/proc/loadavg') ?? '').split(' ').slice(0, 3).map(Number), mem: memOf(read('/proc/meminfo')), net: netOf(read('/proc/net/dev')), units: {} };
  for (const unit of units) {
    const dir = groups.get(unit);
    const g = dir ? groupOf({ cpu: read(`${dir}/cpu.stat`), memory: read(`${dir}/memory.current`) }) : null;
    if (g) out.units[unit] = g;
  }
  if (threadsOf) {
    const pid = sh('systemctl', ['show', '-p', 'MainPID', '--value', threadsOf]);
    const dir = `/proc/${pid}/task`;
    if (pid && pid !== '0' && existsSync(dir)) {
      out.threads = [];
      for (const tid of readdirSync(dir)) {
        const t = threadOf(read(`${dir}/${tid}/stat`) ?? '');
        if (t) out.threads.push([Number(tid), t.name, t.cpuS]);
      }
    }
  }
  if (port) out.sockets = Number(sh('sh', ['-c', `ss -tn state established '( sport = :${port} )' | tail -n +2 | wc -l`])) || 0;
  return out;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const arg = (name, fallback) => {
    const k = process.argv.indexOf(`--${name}`);
    return k > 0 ? process.argv[k + 1] : fallback;
  };
  const out = arg('out', 'host.jsonl');
  const every = Math.max(1, Number(arg('every', '5'))) * 1000;
  const units = arg('units', '').split(',').filter(Boolean).flatMap((p) => unitsOf(p));
  const groups = new Map();
  for (const unit of units) {
    const group = sh('systemctl', ['show', '-p', 'ControlGroup', '--value', unit]);
    if (group) groups.set(unit, `/sys/fs/cgroup${group}`);
  }
  const threadsOf = arg('threads', '');
  const port = Number(arg('port', '0')) || 0;
  appendFileSync(out, `${JSON.stringify({ at: Date.now(), host: sh('hostname', []), cores: Number(sh('nproc', [])) || null, units: [...groups.keys()], every })}\n`);
  const tick = () => appendFileSync(out, `${JSON.stringify(sample({ units, groups, threadsOf, port }))}\n`);
  tick();
  setInterval(tick, every);
}
