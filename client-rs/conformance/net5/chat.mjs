// The chat's book off the real JS (net/chat.js ChatLog): a scripted session of lines said on tabs, the game's lines on
// every tab, a mention, an aside, an action, roleplay, rolls good and bad, tabs shown and hidden, the panel opened and
// closed, a blocked speaker and the keep's cap, with the log's state after each step and the peek at three clocks.
// crates/dfo-net/tests/net5_chat.rs drives dfo-net's ChatLog through the same steps.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function (dir) {
  const { ChatLog } = await import('../../../src/net/chat.js');
  let now = 1_000_000;
  const log = new ChatLog({ keep: 6, now: () => now });
  log.self = 'Ada';
  const steps = [
    { op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: 'hail all', at: 5_000_000, sub: 's2' } },
    { op: 'push', tab: 'world', f: { id: 'p1', name: 'Ada', text: 'hi @Bran', mine: true, sub: 's1' } },
    { op: 'push', tab: 'region', f: { id: 'p2', name: 'Bran', text: 'hey @ada, there?', sub: 's2' } },
    { op: 'push', tab: 'region', f: { id: 'p3', name: 'Cy', text: 'mail@adam.com', sub: 's3' } },
    { op: 'push', tab: 'local', f: { id: 'p3', name: 'Cy', text: '  ((afk))', sub: 's3' } },
    { op: 'push', tab: 'local', f: { id: 'p3', name: 'Cy', text: '*bows*', sub: 's3' } },
    { op: 'push', tab: 'local', f: { id: 'p3', name: 'Cy', text: 'waves', me: true, sub: 's3' } },
    { op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: 'ignored', roll: { n: 2, m: 6, k: -1, dice: [3, 4], total: 6 } } },
    { op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: 'x', roll: { n: 1, m: 20, k: 0, dice: [7], total: 7 } } },
    { op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: 'x', roll: { n: 1, m: 20, k: 0, dice: [7], total: 8 } } },
    { op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: '' } },
    { op: 'push', tab: 'nowhere', f: { id: 'p2', name: 'Bran', text: 'lost' } },
    { op: 'clock', at: 1_005_000 },
    { op: 'pushAll', f: { text: 'The server restarts soon.', red: true } },
    { op: 'shown', tab: 'party', shown: true },
    { op: 'push', tab: 'party', f: { id: 'p4', name: 'Dee', text: 'on my way', sub: 's4' } },
    { op: 'select', tab: 'region' },
    { op: 'open', open: true },
    { op: 'push', tab: 'region', f: { id: 'p2', name: 'Bran', text: 'read at once', sub: 's2' } },
    { op: 'select', tab: 'lang' },
    { op: 'open', open: false },
    { op: 'shown', tab: 'region', shown: false },
    { op: 'forget', sub: 's3' },
    { op: 'block', sub: 's9' },
    { op: 'push', tab: 'world', f: { id: 'p9', name: 'Pest', text: 'spam', sub: 's9' } },
    { op: 'push', tab: 'world', f: { id: 'p9', name: 'Pest', text: 'my own', mine: true, sub: 's9' } },
    { op: 'clock', at: 1_016_000 },
    ...Array.from({ length: 5 }, (_, i) => ({ op: 'push', tab: 'world', f: { id: 'p2', name: 'Bran', text: `line ${i}`, sub: 's2' } })),
    { op: 'clock', at: 1_022_000 },
  ];
  const state = () => ({
    tabs: log.tabs.map((t) => ({ id: t.id, label: t.label, hint: t.hint, place: t.place, unread: t.unread, pings: t.pings, shown: t.shown })),
    active: log.active,
    lines: Object.fromEntries(log.tabs.map((t) => [t.id, t.messages.map((l) => ({ seq: l.seq, tab: l.tab ?? '', id: l.id, name: l.name, text: l.text, at: l.at, mine: l.mine, system: l.system, red: l.red, dm: !!l.dm, kind: l.kind, ping: !!l.ping }))])),
    peek: log.peek().map((p) => ({ seq: p.line.seq, alpha: p.alpha })),
    unread: log.unreadTotal(),
  });
  const out = [];
  for (const s of steps) {
    let r = null;
    if (s.op === 'push') r = log.push(s.tab, s.f)?.seq ?? null;
    else if (s.op === 'pushAll') r = log.pushAll(s.f)?.seq ?? null;
    else if (s.op === 'shown') r = log.setShown(s.tab, s.shown);
    else if (s.op === 'select') r = log.select(s.tab);
    else if (s.op === 'open') log.setOpen(s.open);
    else if (s.op === 'forget') r = log.forgetSpeaker(s.sub);
    else if (s.op === 'block') { const b = s.sub; log.hears = (sub) => sub !== b; }
    else if (s.op === 'clock') now = s.at;
    out.push({ step: s, now, r, state: state() });
  }
  writeFileSync(join(dir, 'chat.json'), JSON.stringify({ start: 1_000_000, steps: out }));
}
