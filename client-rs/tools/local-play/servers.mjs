// Local copies of the three servers the Rust client plays against, on 127.0.0.1 only, for the local play run
// (client-rs/tools/local-play/run.sh). Nothing here reaches a live server or a real account.
//
// - The account service: server-account's Worker over node:sqlite (test/accountDb.mjs standService), behind a plain
//   HTTP door. One throwaway account is registered and seated as a realm character, saved on a town's pixel.
// - The relay: server/src/index.js bundled and run in Cloudflare's local runtime (miniflare), as the private host runs
//   it (app/lib/privateHost.mjs), checking tokens against the local service's key and naming the local game server.
// - The game server: game-server/src/gameServer.js as its own process, on the same key, seating from the local service.
//
// It writes the run's addresses and the account's handle and password as JSON to the path in argv[2], then holds
// until SIGTERM or SIGINT. Miniflare is installed on demand under MINIFLARE_DIR (default: a folder in the OS temp).
import http from 'node:http';
import net from 'node:net';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));
const HOST = '127.0.0.1';
const HANDLE = 'LocalTester';
const PASSWORD = 'a good long one';
// Arkbridge (Daggerfall), a walled town with doors near its centre.
const PIXEL = { x: 255, y: 134 };
// SPELLS.STD indices the save's book holds: 7 Wizard's Fire (a missile, range 2), 5 Light (on the caster).
const SPELLS = [7, 5];
const MINIFLARE = '4.20260730.0';
// The game server runs the open country and the towns too (src/net/gsReach.js), so a town's cell room is seated.
const GS_REACH = 'all';
// LOCAL_PLAY_START=dungeon (local test servers only): the save stands in Privateer's Hold, the start dungeon, so the
// run can fight a foe the game server holds and claim its body's loot. Unset, the save is the town's, as before.
// LOCAL_PLAY_START=hall: the save stands in Daggerfall, a town with guild halls, for the spell maker step // pkg-panels-open
const START = ['dungeon', 'hall'].includes(process.env.LOCAL_PLAY_START) ? process.env.LOCAL_PLAY_START : 'town'; // pkg-panels-open
const DAGGERFALL = { x: 207, y: 213 }; // pkg-panels-open
// the dungeon run's seat is counted and logged, never cut to death (seatVitals.js GS_VITALS=measure), so the fight
// lasts until the claim; the town run keeps the server's default
const SURVIVE = START === 'dungeon' || process.env.LOCAL_PLAY_VITALS === 'measure' ? { GS_VITALS: 'measure' } : {};
const HOLD = { pixel: { x: 109, y: 158 }, mapId: 187853213 };

const out = process.argv[2];
if (!out) throw new Error('usage: node servers.mjs <out.json>');

const { standService } = await import(`${ROOT}test/accountDb.mjs`);
const { recordOf, layRecord } = await import(`${ROOT}test/realmSeat.mjs`);

/** A port the OS says is free now. */
const freePort = () =>
  new Promise((resolve, reject) => {
    const s = net.createServer();
    s.once('error', reject);
    s.listen(0, HOST, () => {
      const { port } = s.address();
      s.close(() => resolve(port));
    });
  });

// 1. the account service and its throwaway account
// the vault's key and the judge's: throwaway, made fresh each run, so the relay's character homes stand (charHomesOn)
const VAULT_KEY = crypto.randomUUID().replace(/-/g, '') + crypto.randomUUID().replace(/-/g, '');
const JUDGE_KEY = crypto.randomUUID().replace(/-/g, '') + crypto.randomUUID().replace(/-/g, '');
const svc = await standService({ VAULT_KEY });
const who = await svc.seated(HANDLE);
// `v: 1` is the save format's version, which the game server's record read checks (save.js)
// The pack: a longsword in the right hand and a steel cuirass on the chest, which the paper doll step draws.
const ITEMS = [
  { id: 9001, group: 'Weapons', templateIndex: 120, material: 3, equipSlot: 19, stackCount: 1, currentCondition: 3000, maxCondition: 3200 },
  { id: 9002, group: 'Armor', templateIndex: 102, material: 0x0201, variant: 1, equipSlot: 18, stackCount: 1, currentCondition: 1000, maxCondition: 1000 },
];
// the hall start's spellbook (spellMaker.js hasSpellbook: MiscItems 132), which the spell maker's Buy asks // pkg-panels-open
if (START === 'hall') ITEMS.push({ id: 9003, group: 'MiscItems', templateIndex: 132, stackCount: 1, currentCondition: 1, maxCondition: 1 }); // pkg-panels-open
const place = START === 'dungeon' ? { locationKey: 'dungeon:5', position: [0, 0, 0], dungeon: HOLD }
  : { position: { mapPixel: START === 'hall' ? DAGGERFALL : PIXEL } }; // pkg-panels-open
layRecord(svc.env, who.character, { ...recordOf(svc.env, who.character), v: 1, ...place, spells: SPELLS, items: ITEMS, goldPieces: 1000 }); // pkg-panels-trade: gold for the Buy step
// a second throwaway account whose character owes a level: its held skill sum past the start, so the home's act
// channel can take one level-up end to end (levelUpAct.js levelOwed) without the first account's run changing
const LEVELER = 'LocalLeveler';
const lv = await svc.seated(LEVELER);
// it wears the same pack, so the peers' run (hosts/peers/local.rs) sees it dressed
layRecord(svc.env, lv.character, { ...recordOf(svc.env, lv.character), v: 1, position: { mapPixel: PIXEL }, currentLevelUpSkillSum: 400,
  // a path held and its reset's price in the purse, so the spec reset's money act can be asked end to end
  arcanePath: 'battlemage', goldPieces: 200000, spells: SPELLS, items: ITEMS });
// a third: a known criminal of every region with a spellbook and a full purse, so the maker's spellMake and the watch's
// surrender to the court (courtActs.js courtArrest's known name) can each be asked end to end
const CRIMINAL = 'LocalCriminal';
const cr = await svc.seated(CRIMINAL);
layRecord(svc.env, cr.character, { ...recordOf(svc.env, cr.character), v: 1, position: { mapPixel: PIXEL }, goldPieces: 200000,
  spells: SPELLS, legalRep: Array(62).fill(-50),
  items: [...ITEMS, { id: 9003, group: 'MiscItems', templateIndex: 132, stackCount: 1, currentCondition: 1, maxCondition: 1 }] });
const publicB64 = Buffer.from(await crypto.subtle.exportKey('raw', svc.identityPublic)).toString('base64url');
// the service checks the seat's token on the game server's record read (/v1/gs/seat) with its own public half
svc.env.IDENTITY_PUBLIC_KEY = publicB64;
// the professions switch, on for every account here, so the run's gather step finds the book open
svc.env.PROFESSIONS_OPEN = 'on';
// the Firmament's switch (firmament.js firmamentOpenFor): unset, /v1/firmament/state answers 403 firm-closed and the
// Growth page's sky window never opens // pkg-panels-open
svc.env.FIRMAMENT_OPEN = 'on'; // pkg-panels-open
// the chapters' switch (gsChapters.js): the game server's judge pulls the sheet a priced act's band is read from // pkg-panels-open
svc.env.CHAPTERS_OPEN = 'on'; // pkg-panels-open
// the game server's grant key: a throwaway Ed25519 pair made fresh each run, never written to a file. With it the
// judge pulls the chapter sheet and a priced act (spellMake) settles; the service checks it with the public half
// (gsGrants.js gsGrantsOn) // pkg-panels-open
const grantPair = await crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']); // pkg-panels-open
const GS_GRANT_KEY = Buffer.from(await crypto.subtle.exportKey('pkcs8', grantPair.privateKey)).toString('base64'); // pkg-panels-open
svc.env.GS_GRANT_PUBLIC_KEY = Buffer.from(await crypto.subtle.exportKey('raw', grantPair.publicKey)).toString('base64url'); // pkg-panels-open
// the client's join is a tab's (it does not check out through the character home yet): the homes' door logs it
// rather than refusing it (vault.js homeDoorOf) // pkg-panels-trade
svc.env.HOME_DOOR = 'measure';
// the market's switches (market.js marketOpenFor), on here so the trade steps read the market and its stalls
// pkg-panels-trade
svc.env.BOARD_OPEN = 'on';
svc.env.MARKS_OPEN = 'on';
// pkg-panels-trade: one listing on the region's board and one at a home's hired trader, put up by a second
// throwaway account through the service's own list route, so the market and vendors steps draw a row and Buy has one
const SELLER = 'LocalSeller';
const { validLootList, generateRandomLoot, LOOT_MATRICES } = await import(`${ROOT}src/systems/loot/loot.js`);
const { ARROW_TEMPLATE } = await import(`${ROOT}src/systems/inventory.js`);
const { seededRng } = await import(`${ROOT}src/systems/wind/wind.js`);
const loot = generateRandomLoot({ ...LOOT_MATRICES['-'], MinGold: 5, MaxGold: 5, WP: 100, AM: 100 }, { level: 10, gender: 'male' }, seededRng(11));
const wares = [loot.find((it) => it.group === 'Weapons' && it.templateIndex !== ARROW_TEMPLATE), loot.find((it) => it.group === 'Armor')]
  .map((it) => JSON.parse(JSON.stringify(it)));
const seller = await svc.seated(SELLER);
layRecord(svc.env, seller.character, { ...recordOf(svc.env, seller.character), v: 1, position: { mapPixel: PIXEL }, items: wares });
const MARKET_REGION = 17, VENDOR = { map: 1001, id: 'trader1' };
const HUBS = { [MARKET_REGION]: [PIXEL.x, PIXEL.y] };
const now = Math.floor(Date.now() / 1000);
svc.env.DB._raw.prepare(`INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at) VALUES (?, 4242, ?, ?, ?, ?, 'public', 1000, ?)`)
  .run(VENDOR.map, seller.id, seller.character, SELLER, MARKET_REGION, now);
svc.env.DB._raw.prepare(`INSERT INTO home_decor (map_id, building_key, id, model, flat_archive, flat_record, place, placed_at, item, paid, yard) VALUES (?, 4242, ?, NULL, 182, 3, ?, ?, NULL, 0, 0)`)
  .run(VENDOR.map, VENDOR.id, JSON.stringify({ pos: [1, 0, 1], rot: [0, 0, 0], scale: 1, light: null, storage: false, paid: 0, station: 'vendor' }), now);
for (const vendor of [VENDOR, null]) {
  const item = recordOf(svc.env, seller.character).items[0];
  const r = await svc.call('/v1/market/list', {
    character: seller.character, region: MARKET_REGION, kind: 'item', item: validLootList([item])?.[0] ?? null, pick: 0, price: 50,
    hubs: HUBS, rid: crypto.randomUUID(), currency: 'gold', realm: seller.at(), ...(vendor ? { vendor } : {}),
  }, seller.secret);
  if (r.status !== 200) throw new Error(`seed listing refused: ${JSON.stringify(r.body)}`);
}
const account = http.createServer(async (req, res) => {
  const chunks = [];
  for await (const c of req) chunks.push(c);
  const body = chunks.length ? Buffer.concat(chunks) : undefined;
  const headers = Object.entries(req.headers).filter(([, v]) => typeof v === 'string');
  try {
    const answer = await svc.fetch(`http://${HOST}${req.url}`, {
      method: req.method,
      headers,
      body: req.method === 'GET' || req.method === 'HEAD' ? undefined : body,
    });
    res.writeHead(answer.status, Object.fromEntries(answer.headers));
    const bytes = Buffer.from(await answer.arrayBuffer());
    // a refused or failed answer is logged, so a run's note ("the account service had a problem") has its door // pkg-panels-open
    if (answer.status >= 400 && !req.url.startsWith('/v1/seats/list')) console.log(`door: ${req.method} ${req.url} ${answer.status} ${bytes.toString('utf8').slice(0, 200)}`); // pkg-panels-open
    res.end(bytes);
  } catch (e) {
    res.writeHead(500, { 'content-type': 'application/json' });
    res.end(JSON.stringify({ error: 'server', why: String(e) }));
  }
});
await new Promise((resolve) => account.listen(0, HOST, resolve));
const accountUrl = `http://${HOST}:${account.address().port}`;

// 2. the game server, on the service's key. It imports the generated src/firstVisitPins.js, which npm's postinstall
// writes; a worktree whose node_modules is a link to another clone's never ran it, so write it here when it is missing.
if (!fs.existsSync(`${ROOT}src/firstVisitPins.js`)) {
  execFileSync(process.execPath, [`${ROOT}scripts/firstVisitPins.mjs`], { cwd: ROOT, stdio: 'inherit' });
}
const gsPort = await freePort();
const judgePort = await freePort();
const gsLog = fs.openSync(path.join(path.dirname(out), 'gs.log'), 'w');
const gs = spawn(process.execPath, [`${ROOT}game-server/src/gameServer.js`], {
  env: { ...process.env, GS_HOST: HOST, GS_PORT: String(gsPort), IDENTITY_PUBLIC_KEY: publicB64, GS_ACCOUNT_URL: accountUrl, GS_FOES: '1', GS_WORKERS: '0', GS_REACH, ...SURVIVE,
    GS_JUDGE_KEY: JUDGE_KEY, GS_JUDGE_PORT: String(judgePort), GS_JUDGE_WORKERS: '1', GS_GRANT_KEY }, // pkg-panels-open: GS_GRANT_KEY
  stdio: ['ignore', gsLog, gsLog],
});
// the runtime's own signal hook may end this process first: the game server goes with it however it ends
process.on('exit', () => gs.kill('SIGKILL'));

// 3. the relay in the local runtime, naming that game server
const mfDir = process.env.MINIFLARE_DIR || path.join(os.tmpdir(), 'dfo-local-miniflare');
const mfReq = createRequire(path.join(mfDir, 'package.json'));
// compatibilityDate: the runtime's newest, as the private host passes it (app/main.cjs); it refuses a later one
let Miniflare, compatibilityDate;
try {
  ({ Miniflare, supportedCompatibilityDate: compatibilityDate } = mfReq('miniflare'));
} catch {
  fs.mkdirSync(mfDir, { recursive: true });
  if (!fs.existsSync(path.join(mfDir, 'package.json'))) fs.writeFileSync(path.join(mfDir, 'package.json'), '{"private":true}');
  execFileSync('npm', ['install', '--no-audit', '--no-fund', `miniflare@${MINIFLARE}`], { cwd: mfDir, stdio: 'inherit' });
  ({ Miniflare, supportedCompatibilityDate: compatibilityDate } = mfReq('miniflare'));
}
const { build } = await import(`${ROOT}node_modules/esbuild/lib/main.js`);
const relayScript = path.join(path.dirname(out), 'relay.mjs');
await build({ entryPoints: [`${ROOT}server/src/index.js`], outfile: relayScript, bundle: true, format: 'esm', platform: 'neutral', logLevel: 'warning' });
const mf = new Miniflare({
  modules: true,
  script: fs.readFileSync(relayScript, 'utf8'),
  compatibilityDate,
  // the character homes (server/src/characterHome.js) beside the rooms: the vault is the local service, the judge the
  // local game server's (game-server/src/actJudge.js)
  durableObjects: { ROOMS: 'Room', CHARACTERS: 'Character', VAULT_LINES: 'VaultLine' },
  bindings: {
    IDENTITY_PUBLIC_KEY: publicB64, IDENTITY_MAX_TTL_S: '300', GAME_SERVER_FOES: `ws://${HOST}:${gsPort}`, GS_REACH,
    CHAR_HOME: 'on', VAULT_KEY, VAULT_URL: accountUrl, GS_JUDGE_URL: `http://${HOST}:${judgePort}`, GS_JUDGE_KEY: JUDGE_KEY,
  },
  host: HOST,
  port: 0,
});
const relayPort = Number(new URL(String(await mf.ready)).port);

const run = { account: accountUrl, relay: `ws://${HOST}:${relayPort}`, gs: `ws://${HOST}:${gsPort}`, handle: HANDLE, password: PASSWORD, character: who.character, pixel: START === 'dungeon' ? HOLD.pixel : PIXEL, start: START,
  leveler: { handle: LEVELER, password: PASSWORD, character: lv.character },
  criminal: { handle: CRIMINAL, password: PASSWORD, character: cr.character } };
fs.writeFileSync(out, JSON.stringify(run, null, 2));
console.log(`local servers up: ${JSON.stringify(run)}`);

const stop = async () => {
  gs.kill('SIGKILL');   // a throwaway server: nothing it owes is kept
  account.close();
  await mf.dispose().catch(() => {});
  process.exit(0);
};
process.once('SIGTERM', stop);
process.once('SIGINT', stop);
