// scenes/startsHost.js createStartsHost - the rule inside `begin` (which start, whether the world can stand it, and the
// quest the story begins with) and `open` - against the Rust (crates/dfo-rulesk starts_begin):
// fixtures/dfo-rulesk/c_starts.json. The host's world is a stand-in: the land's trace lands or not, the quest layer finds
// the start's site or not, and the move into it lands or throws; the case records what `then` was handed, what was said,
// and the quests the machine was asked to start.
const src = '../../../src/';
const { createStartsHost } = await import(`${src}scenes/startsHost.js`);
const { STARTS } = await import(`${src}systems/starts/starts.js`);
const { ruleskCases } = await import('./cases.mjs');

const { add, write } = ruleskCases();
console.warn = () => {}; // the failed move's own warning

const keys = [null, 'nope', ...STARTS.map((s) => s.key)];
async function run({ chosen, param, online, classic, pastBay, landed, site, moves, runs }) {
  const said = [];
  const started = [];
  let handed = null;
  const params = new URLSearchParams();
  if (param) params.set('start', param);
  if (online) params.set('online', '1');
  if (classic) params.set('classic', '1');
  const fail = () => Promise.reject(new Error('the move failed'));
  const host = createStartsHost({
    params,
    pastBay,
    quests: () => ({ startSiteOfId: () => (site ? { mapTableData: { longitude: 1000, latitude: 2000 } } : null), respawnLatched: moves ? async () => {} : fail }),
    teleport: moves ? async () => {} : fail,
    landReady: landed ? Promise.resolve() : new Promise(() => {}),
    landWaitMs: 1,
    talk: { say: (t) => said.push(t) },
    machine: () => ({ restores: 0, quests: new Map(runs && handed ? [[1, { questName: handed }]] : []), startQuestByName: (n) => started.push(n) }),
  });
  const open = keys.map((k) => host.open(STARTS.find((s) => s.key === k) ?? null));
  await host.begin((q) => (handed = q), chosen);
  return { start: host.start.key, open, handed, said, started };
}
const bools = [false, true];
for (const chosen of [null, 'nope', 'IliacBay', 'Skyrim', 'Imperial'])
  for (const param of [null, 'Morrowind'])
    for (const online of bools)
      for (const classic of bools)
        for (const pastBay of bools)
          for (const landed of bools)
            for (const site of bools)
              for (const moves of bools)
                for (const runs of bools) {
                  const a = { chosen, param, online, classic, pastBay, landed, site, moves, runs };
                  add('begin', [a], await run(a));
                }
console.log(`c_starts: ${write('c_starts.json')} cases`);
