// The game server's wire (src/net/gsWire.js and the gs* laws in src/net), as fixtures for crates/dfo-wire/src/gs.rs.
// Writes fixtures/gs/: kinds.json (every frame kind, its direction, where it is sent and read, whether the game reaches
// the sender), constants.json (every limit the Rust side holds), cases.json (frames and the JS verdict on each: the
// samples the JS builders make, and mutants of them) and vectors.json (the pure functions the client computes).
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import * as W from '../../src/net/gsWire.js';
import { readGsDeed, readGsDeedAnswer, readGsTongueAnswer, deedMarkOf, DEED_IDENTIFY_MOST, DEED_TONES, DEED_SNAPS_MAX, DEED_SKILL_SLOTS } from '../../src/net/gsDeedLaw.js';
import { readGsBashAnswer, DEED_LOCK_MOST } from '../../src/net/gsBashLaw.js';
import { readGsTrip, TRIP_POINTS_MAX } from '../../src/net/gsTripLaw.js';
import { readGsWear, readGsWorn, readGsKit, GS_WEAR_WHY, GS_WEAR_N_MAX, GS_KITS_MAX } from '../../src/net/gsWear.js';
import { gsSwingTerms, gsShaftTerms } from '../../src/net/gsSwingTerms.js';
import { readGsSheet, GS_SHEET_SKILLS, GS_SHEET_MATERIAL_MAX } from '../../src/net/gsSheet.js';
import { gsAddressOf, GS_ADDRESS_MAX } from '../../src/net/gsAddress.js';
import { gsReachOf, GS_REACHES } from '../../src/net/gsReach.js';
import { GS_VIT_ITEMS } from '../../src/net/gsItemUses.js';
import { GS_VIT_PLACES } from '../../src/net/gsPlaceUses.js';
import { GS_PASS_FIELD, GS_PASS_MAX, GS_PASS_TTL_S, GS_PASS_RENEW_S, GS_PASS_ASK_MS, gsPassExpiry } from '../../src/net/gsPass.js';
import { createGsRenownUp } from '../../src/net/gsRenownUp.js';
import { whoIdOf, FOE_SEQ_MAX, FOE_LEVEL_MAX, FOE_TYPE_MAX, HIT_POISON_MIN, HIT_POISON_MAX, DUEL_TEMPLATE_MAX, MAX_LOOK_ITEMS } from '../../src/net/wire.js';
import { DECLARE, DECLARES_PER_REPORT } from '../../src/net/wild/pvpVitals.js';
import { NUMBER_BODY_PARTS } from '../../src/systems/armorMaterials.js';
import { ROOM_CLAIMS_MAX, ROOM_LEVEL_MAX, ROOM_BASE_MAX, ROOM_ANSWERS_KEPT } from '../../src/systems/roomLoot.js';
import { LOOT_LIST_MAX, LOOT_STACK_MAX, validLootList, createRandomWeapon, createRandomClothing } from '../../src/systems/loot/loot.js';
import '../../src/systems/item/itemLaw.js';   // the item law registers itself with the wire, as the game's boot does
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { readStandGrant } from '../../src/net/standGrant.js';
import { GRANT_KINDS, GRANT_CHAMPION_TRAITS } from '../../src/net/grantLaw.js';
import { WORLD_PIXEL_BOUND } from '../../src/net/wire.js';
import { CHARACTER_LEVEL_MIN, CHARACTER_LEVEL_MAX, RENOWN_MAX } from '../../src/net/identityToken.js';
import { validActionRecord, ACTION_STATES, ACTION_LOCK_MAX } from '../../src/world/actionSystem.js';
import { CREATE_ITEM_ROWS } from '../../src/systems/createItemRows.js';
import { PACE_STEPS } from '../../src/systems/travel/travelPace.js';
import { JOURNEY_FOE_PACE } from '../../src/systems/travel/travelThreat.js';
import { REST_ASK_BAND_MAX, REST_ASK_POS_MAX } from '../../src/systems/dungeon/roomEncounters.js';
import { SHEET_WORN_MAX, SLOT_MAX } from '../../src/net/realm/sheetSlice.js';
import { SKILL_HARD_CAP } from '../../src/systems/skillSoftcap.js';
import { MAX_STAT_VALUE } from '../../src/systems/statMods.js';
import { CLOSE_OLD_PAGE, OLD_PAGE_WORD } from '../../src/net/pageBuild.js';
import { gsShotOf } from '../../src/scenes/gsShots.js';
import { gsAllyOf } from '../../src/scenes/gsFoesHost.js';
import { gsPullFrame } from '../../src/scenes/gsStaffPull.js';
import { CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from '../../game-server/src/seats.js';
import { CLOSE_BAD_ROOM, FRAME_BYTES_MAX, HELLO_DEADLINE_MS } from '../../game-server/src/gameServer.js';
import { CLOSE_REPLACED, CLOSE_ROOM_FAILED } from '../../game-server/src/rooms.js';
import { CLOSE_FAULT } from '../../game-server/src/threadFaults.js';
import { RENOWN_HEAD, RENOWN_FRAME_MAX } from '../../game-server/src/seatRenown.js';
import { roundTripAnswer } from '../../game-server/src/seatFeel.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '../..');
const out = join(here, 'fixtures/gs');
mkdirSync(out, { recursive: true });

// ---------------------------------------------------------------- the kinds

/** Each frame kind: who sends it (file:line) and who reads it (file:line, the reader). */
const UP = [
  ['hello', 'src/scenes/gsShadowHost.js:267', 'game-server/src/gameServer.js:217', 'tok and room strings (gameServer.js); stats readStats, sheet readGsSheet'],
  ['in', 'src/scenes/gsShadowHost.js:411', 'game-server/src/seats.js:432', 'readInputBatch'],
  ['act', 'src/scenes/gsShadowHost.js:208', 'game-server/src/seats.js:274', 'a list of at most ACT_RECORDS_MAX door and platform records, each read by actionSystem.js validActionRecord (case `records`)'],
  ['id', 'src/scenes/gsShadowHost.js:379', 'game-server/src/seats.js:283', 'whoIdOf'],
  ['staff', 'src/scenes/gsShadowHost.js:192', 'game-server/src/seats.js:398', 'readGsStaff'],
  ['pick', 'src/net/gsWire.js:1163', 'game-server/src/seats.js:278', 'readGsPick (built by pickFrameOf)'],
  ['hit', 'src/scenes/gsFoesHost.js:76', 'game-server/src/seats.js:288', 'readGsHit (also gsBlowHost.js:102, gsToldHost.js:73, gsLedHost.js:234)'],
  ['ally', 'src/scenes/gsFoesHost.js:68', 'game-server/src/seats.js:294', 'readGsAllyBlow (also gsFoeCasts.js:43, gsToldHost.js:67)'],
  ['fcast', 'src/scenes/gsFoeCasts.js:73', 'game-server/src/seats.js:300', 'readGsFoeCast'],
  ['charge', 'src/scenes/gsToldHost.js:57', 'game-server/src/seats.js:306', 'readGsCharge'],
  ['cast', 'src/scenes/gsMagicHost.js:115', 'game-server/src/seats.js:312', 'readGsCast'],
  ['gift', 'src/scenes/gsMagicHost.js:151', 'game-server/src/seats.js:318', 'readGsGift'],
  ['reflect', 'src/scenes/gsMagicHost.js:214', 'game-server/src/seats.js:324', 'readGsReflect'],
  ['shot', 'src/scenes/gsShots.js:68', 'game-server/src/seats.js:330', 'readGsShot (built by gsShotOf)'],
  ['rest', 'src/scenes/gsFoesHost.js:172', 'game-server/src/seats.js:336', 'readGsRest (roomEncounters.js readRestAsk)'],
  ['stand', 'src/scenes/gsLedHost.js:218', 'game-server/src/seats.js:342', 'readGsStand; `gr`/`gi` read by standGrant.js readStandGrant (case `grant`), a bad grant is ignored'],
  ['led', 'src/scenes/gsLedHost.js:518', 'game-server/src/seats.js:351', 'readGsLed (also gsToldHost.js:71)'],
  ['gone', 'src/scenes/gsLedHost.js:491', 'game-server/src/seats.js:357', 'readGsGone'],
  ['fate', 'src/scenes/gsLedHost.js:187', 'game-server/src/seats.js:363', 'readGsFate'],
  ['named', 'src/scenes/gsLedHost.js:514', 'game-server/src/seats.js:369', 'readGsNamed'],
  ['swing', 'src/scenes/gsMaulHost.js:50', 'game-server/src/seats.js:375', 'readGsSwing'],
  ['sneak', 'src/scenes/gsFoesHost.js:126', 'game-server/src/seats.js:381', 'no fields'],
  ['deed', 'src/systems/deedDoor.js:67', 'game-server/src/seats.js:386', 'gsDeedLaw.js readGsDeed (bs: gsBashLaw.js readGsBash)'],
  ['claim', 'src/scenes/gsBodyHost.js:109', 'game-server/src/seats.js:391', 'readGsClaim with roomLoot.js validRoomWord; each piece judged by the item law (items.json)'],
  ['pull', 'src/scenes/gsStaffPull.js:16', 'game-server/src/seats.js:404', 'readGsPull'],
  ['mark', 'src/scenes/gsMarkTell.js:24', 'game-server/src/seats.js:411', 'no fields'],
  ['vit', 'src/scenes/gsVitalsHost.js:143', 'game-server/src/seats.js:412', 'readGsVit'],
  ['wear', 'src/scenes/gsWearHost.js:70', 'game-server/src/seats.js:418', 'gsWear.js readGsWear'],
  ['gfx', 'src/scenes/gsFileCheck.js:51', 'game-server/src/seats.js:424', 'readGsFilesDiffer'],
  ['trip', 'src/scenes/gsTripTell.js:59', 'game-server/src/seats.js:273', 'gsTripLaw.js readGsTrip'],
  ['renown', 'src/net/gsRenownUp.js:24', 'game-server/src/gameServer.js:210', 'seatRenown.js renownHearer: text starts RENOWN_HEAD, at most RENOWN_FRAME_MAX, order signed by the account service'],
  ['rt', 'src/net/combatFeel.js:348', 'game-server/src/gameServer.js:207', 'seatFeel.js roundTripAnswer: text exactly {"t":"rt","n":N}, N <= 65535'],
];
const DOWN = [
  ['welcome', 'game-server/src/seats.js:167', 'src/scenes/gsShadowHost.js:274', 'read field by field'],
  ['files', 'game-server/src/seats.js:181', 'src/scenes/gsShadowHost.js:313', 'readGsFiles (gsFileCheck.js)'],
  ['id', 'game-server/src/seats.js:215', 'src/scenes/gsShadowHost.js:326', 'read field by field'],
  ['flag', 'game-server/src/seats.js:109', 'src/scenes/gsShadowHost.js:323', 'logged only'],
  ['fix', 'game-server/src/shadow.js:262', 'src/scenes/gsShadowHost.js:330', 'readFix'],
  ['state', 'game-server/src/shadow.js:219', 'src/scenes/gsShadowHost.js:331', 'door records, each read by actionSystem.js validActionRecord (case `records`)'],
  ['foes', 'game-server/src/rooms.js:134', 'src/scenes/gsShadowHost.js:299', '`data` is the relay wire\'s foes frame (src/net/wire.js), modelled by the relay crate'],
  ['stood', 'game-server/src/foes.js:829', 'src/scenes/gsShadowHost.js:304', 'gsLedHost.js stood'],
  ['loot', 'game-server/src/loot.js:107', 'src/scenes/gsShadowHost.js:305', 'readGsLoot; pieces are loot.js validLootList\'s'],
  ['blow', 'game-server/src/foes.js:596', 'src/scenes/gsShadowHost.js:309', 'readGsBlow (also shots.js:347, spells.js:534, seatOut.js:30)'],
  ['maul', 'game-server/src/heldBlows.js:85', 'src/scenes/gsShadowHost.js:310', 'readGsMaul (also allyHunt.js:113)'],
  ['fu', 'game-server/src/seatPowers.js:32', 'src/scenes/gsShadowHost.js:312', 'readGsFollowUp'],
  ['harm', 'game-server/src/foes.js:512', 'src/scenes/gsShadowHost.js:314', 'readGsHarm (also shots.js:605, spells.js:530/776/791)'],
  ['vit', 'game-server/src/seatVitals.js:763', 'src/scenes/gsShadowHost.js:315', 'readGsVitDown (also seatVitals.js:512/580/1320)'],
  ['gain', 'game-server/src/spells.js:571', 'src/scenes/gsShadowHost.js:316', 'readGsGain (also judgedGifts.js:91)'],
  ['fx', 'game-server/src/seatMagic.js:433', 'src/scenes/gsShadowHost.js:317', 'readGsFx'],
  ['spell', 'game-server/src/spells.js:240', 'src/scenes/gsShadowHost.js:318', 'readGsSpell (also seatOut.js:39)'],
  ['calm', 'game-server/src/seatSenses.js:66', 'src/scenes/gsShadowHost.js:319', 'readGsCalm'],
  ['worn', 'game-server/src/seatWear.js:110', 'src/scenes/gsShadowHost.js:320', 'gsWear.js readGsWorn'],
  ['kit', 'game-server/src/seatWear.js:165', 'src/scenes/gsShadowHost.js:321', 'gsWear.js readGsKit; rows are wire.js validLookItem\'s'],
  ['deed', 'game-server/src/seatDeeds.js:133', 'src/scenes/gsShadowHost.js:322', 'by k: pp readGsDeedAnswer, tg readGsTongueAnswer, bs readGsBashAnswer (seatDeeds.js:159, seatBash.js:31)'],
  ['stats', 'game-server/src/seatUnread.js:65', 'src/scenes/gsShadowHost.js:325', 'read field by field'],
  ['rt', 'game-server/src/seatFeel.js:163', 'src/net/combatFeel.js:330', 'the round trip\'s answer'],
];
/** The gs* laws that are server to server, not the game client's wire: listed, not modelled here. */
const SERVER_TO_SERVER = {
  'src/net/gsGrantLaw.js': 'grants the game server signs for the relay',
  'src/net/gsStoreLaw.js': 'the game server\'s requests to the store door',
  'src/net/gsEvLaw.js': 'events for the characters\' homes, /v1/gs/ev on the relay',
  'src/net/gsKinLaw.js': '/v1/gs/kin, the game server asks the relay',
  'src/net/gsRecLaw.js': 'a signed record read between the servers',
  'src/net/gsChaptersLaw.js': '/v1/gs/chapters',
  'src/net/gsMetricsLaw.js': '/v1/gs/metrics',
  'src/net/gsPass.js': 'sealed by the relay, opened by the game server; the client only carries it (hello `pass`, `id` `pass`) and reads its expiry',
};

/** Whether `file` is in the game's bundle from src/main.js (the esbuild trace the phase 1 plan used). */
async function gameReach() {
  const esbuild = await import('esbuild');
  const empty = Object.fromEntries(['.png', '.wasm', '.svg', '.css', '.woff2', '.ttf', '.mp3', '.ogg', '.wav'].map((e) => [e, 'empty']));
  const r = await esbuild.build({
    absWorkingDir: root, entryPoints: ['src/main.js'], bundle: true, write: false, metafile: true, platform: 'neutral', format: 'esm',
    logLevel: 'silent', outdir: '/tmp/gs-fixture-reach', splitting: true, loader: { ...empty, '.json': 'json', '.glsl': 'text', '.txt': 'text' },
    external: ['node:*', 'fs', 'path', 'url', 'crypto', 'os', 'http', 'https', 'zlib', 'ws', 'pg', 'worker_threads', 'child_process', 'stream', 'events', 'util', 'net', 'tls', 'dns', 'buffer', 'electron'],
  });
  return new Set(Object.keys(r.metafile.inputs));
}
const reach = await gameReach();
const reached = (at) => reach.has(at.split(':')[0]);
const kind = (dir) => ([t, sent, read, reader]) => ({ t, dir, sent, read, reader, game_reached: dir === 'up' ? reached(sent) : reached(read) });
const kinds = {
  kinds: [...UP.map(kind('up')), ...DOWN.map(kind('down'))],
  close: { CLOSE_BAD_HELLO, CLOSE_BAD_FRAME, CLOSE_BAD_ROOM, CLOSE_NO_WALLS: W.CLOSE_NO_WALLS, CLOSE_OLD_PAGE, CLOSE_REPLACED, CLOSE_FAULT, CLOSE_ROOM_FAILED, CLOSE_LEAVING: 1000 },
  close_reasons: { OLD_PAGE_WORD },
  server_to_server: SERVER_TO_SERVER,
  /** Frames where the page tells the server an outcome it decided, not only an intent (the server-authority rules). */
  client_decides: {
    'up:hit': 'dmg of a told blow (wy: a spell round, a mate, another foe, the world, a power): gsToldHost.js:73',
    'up:vit': 'health, magicka and fatigue, the potions drunk, and the damage door\'s claims (a guard\'s points kept off, an evasion, a death save): gsVitalsHost.js:143',
    'up:stand': 'what stands and where, its marks, level (lv) and a mini boss\'s health (hp): gsLedHost.js:218',
    'up:led': 'where the led foes stand: gsLedHost.js:518, gsToldHost.js:71',
    'up:swing': 'that a led foe\'s blow came due, and at whom: gsMaulHost.js:50',
    'up:fate': 'a held revenant rose or knelt, and its rank: gsLedHost.js:187',
    'up:named': 'a held foe took a revenant\'s name: gsLedHost.js:514',
    'up:gone': 'the page took down its led foe: gsLedHost.js:491',
    'up:fcast': 'a held foe\'s spell, whom its area met (on), a reflection (rf) or an absorption (ab) on this player: gsFoeCasts.js:73',
    'up:reflect': 'this player\'s Spell Reflection turned a foe\'s spell back: gsMagicHost.js:214',
    'up:cast': 'on: the held foes a missile reached where the server has no ground: gsMagicHost.js:115',
    'up:shot': 'on: the held foe a shaft met where the server has no ground; dr the draw time (held to the server\'s clock): gsShots.js:68',
    'up:gift': 'as: the mates a release reached: gsMagicHost.js:151',
    'up:pick': 'sn: the picks that snapped, and that the lock opened at all: gsWire.js:1163 via lockpickHost.js',
    'up:deed': 'dr: a front door\'s lock opened and its snaps; bs: o (door stood open) and lv (the page\'s lock): deedDoor.js:67, doorBash.js',
    'up:in': 'free: the page says it moved in a way the server does not model, which the server then holds only to a speed and the walls: gsShadowHost.js:411',
    'up:hello': 'stats and sheet claims (held to the record where the server has one, and only ever weaker): gsShadowHost.js:267',
  },
};

// ---------------------------------------------------------------- the constants

const constants = {
  IN_FRAMES_MAX: W.IN_FRAMES_MAX, IN_DT_MAX: W.IN_DT_MAX, COORD_MAX: W.COORD_MAX, ACT_RECORDS_MAX: W.ACT_RECORDS_MAX, GS_PICK_SNAPS_MAX: W.GS_PICK_SNAPS_MAX,
  CLOSE_NO_WALLS: W.CLOSE_NO_WALLS, JUMP_BOOST_MAX: W.JUMP_BOOST_MAX, GS_FOES_MS: W.GS_FOES_MS, GS_FOE_OWNER: W.GS_FOE_OWNER, GS_FOES_MAX: W.GS_FOES_MAX,
  GS_HIT_DMG_MAX: W.GS_HIT_DMG_MAX, GS_HIT_KINDS: W.GS_HIT_KINDS, GS_HARM_HITS_MAX: W.GS_HARM_HITS_MAX, GS_CAST_ON_MAX: W.GS_CAST_ON_MAX, GS_CAST_N_MAX: W.GS_CAST_N_MAX,
  GS_BOOK_MAX: W.GS_BOOK_MAX, GS_GIFT_MATES_MAX: W.GS_GIFT_MATES_MAX, GS_SPELL_INDEX_MAX: W.GS_SPELL_INDEX_MAX, GS_SHOT_ID_MAX: W.GS_SHOT_ID_MAX,
  GS_SHOT_DRAW_MS_MAX: W.GS_SHOT_DRAW_MS_MAX, GS_SHOT_SHAFTS_MAX: W.GS_SHOT_SHAFTS_MAX, GS_VIT_REPORT_MS: W.GS_VIT_REPORT_MS, GS_RISE_SAY_MS: W.GS_RISE_SAY_MS,
  GS_VIT_MOST: W.GS_VIT_MOST, GS_GUARD_REGISTRIES: W.GS_GUARD_REGISTRIES, GS_DOOR_STEP: W.GS_DOOR_STEP, GS_VIT_CLAIMS_MAX: W.GS_VIT_CLAIMS_MAX,
  GS_SWING_WAYS: W.GS_SWING_WAYS, GS_PRESS_MAX: W.GS_PRESS_MAX, GS_TOLD_WHY: W.GS_TOLD_WHY, GS_STAND_NUMBER_MAX: W.GS_STAND_NUMBER_MAX,
  GS_STAND_SPECIES_MAX: W.GS_STAND_SPECIES_MAX, GS_STAND_MARK_MAX: W.GS_STAND_MARK_MAX, GS_STAND_SIDES: W.GS_STAND_SIDES, GS_STAND_SIDE_ALLY: W.GS_STAND_SIDE_ALLY,
  GS_STAND_BOSS_HP_MAX: W.GS_STAND_BOSS_HP_MAX, GS_REV_ID_MAX: W.GS_REV_ID_MAX, GS_REV_RANK_MAX: W.GS_REV_RANK_MAX, GS_REV_WRATH_MAX: W.GS_REV_WRATH_MAX,
  GS_REV_WOUNDS_MASK: W.GS_REV_WOUNDS_MASK, GS_REV_LESSONS_MASK: W.GS_REV_LESSONS_MASK, GS_REV_KEPT_MAX: W.GS_REV_KEPT_MAX, GS_REV_WEAK_MAX: W.GS_REV_WEAK_MAX,
  GS_LED_MAX: W.GS_LED_MAX, GS_PULL_NAME_MAX: W.GS_PULL_NAME_MAX, GS_FOLLOW_UP_WORD_MAX: W.GS_FOLLOW_UP_WORD_MAX, GS_MARKED_FILES: W.GS_MARKED_FILES,
  GS_SKILL_IDS: W.GS_SKILL_IDS, GS_FOE_CAST_ON_MAX: W.GS_FOE_CAST_ON_MAX, SPELL_EFFECT_KEYS: W.SPELL_EFFECT_KEYS, GS_CARRIED_EFFECTS_MAX: W.GS_CARRIED_EFFECTS_MAX,
  GS_GAIN_MAX: W.GS_GAIN_MAX, GS_LINGER: W.GS_LINGER, GS_SPELL_WORD: W.GS_SPELL_WORD, GS_FX_ROUNDS_MAX: W.GS_FX_ROUNDS_MAX, GS_FX_POOL_MAX: W.GS_FX_POOL_MAX,
  GS_PACK_MAX: W.GS_PACK_MAX, GS_RIDERS: W.GS_RIDERS, GS_LOOT_NUMBER_MAX: W.GS_LOOT_NUMBER_MAX, GS_LOOT_WORDS_MAX: W.GS_LOOT_WORDS_MAX,
  GS_LOOT_BASES_A_FRAME: W.GS_LOOT_BASES_A_FRAME,
  // the laws gsWire.js reads from other files
  FOE_SEQ_MAX, FOE_LEVEL_MAX, FOE_TYPE_MAX, HIT_POISON_MIN, HIT_POISON_MAX, DUEL_TEMPLATE_MAX, MAX_LOOK_ITEMS, DECLARE, DECLARES_PER_REPORT,
  NUMBER_BODY_PARTS, ROOM_CLAIMS_MAX, LOOT_LIST_MAX, LOOT_STACK_MAX, CREATE_ITEM_ROWS_LEN: CREATE_ITEM_ROWS.length, PACE_STEPS, JOURNEY_FOE_PACE,
  REST_ASK_BAND_MAX, REST_ASK_POS_MAX, SHEET_WORN_MAX, SLOT_MAX, SKILL_HARD_CAP, MAX_STAT_VALUE, GS_VIT_ITEMS, GS_VIT_PLACES,
  // the other gs laws
  DEED_IDENTIFY_MOST, DEED_TONES, DEED_SNAPS_MAX, DEED_SKILL_SLOTS, DEED_LOCK_MOST, TRIP_POINTS_MAX, GS_WEAR_WHY, GS_WEAR_N_MAX, GS_KITS_MAX,
  GS_SHEET_SKILLS, GS_SHEET_MATERIAL_MAX, GS_ADDRESS_MAX, GS_REACHES, GS_PASS_FIELD, GS_PASS_MAX, GS_PASS_TTL_S, GS_PASS_RENEW_S, GS_PASS_ASK_MS,
  // the game server's door
  FRAME_BYTES_MAX, HELLO_DEADLINE_MS, RENOWN_HEAD, RENOWN_FRAME_MAX,
  // a claim's room word, a stand's grant, an act's records
  ROOM_LEVEL_MAX, ROOM_BASE_MAX, ROOM_ANSWERS_KEPT, GRANT_KINDS: Object.fromEntries(Object.entries(GRANT_KINDS).map(([k, v]) => [k, v.max])),
  GRANT_CHAMPION_TRAITS, WORLD_PIXEL_BOUND, CHARACTER_LEVEL_MIN, CHARACTER_LEVEL_MAX, RENOWN_MAX, ACTION_STATES, ACTION_LOCK_MAX,
};

// ---------------------------------------------------------------- the readers, as the two ends dispatch them

const object = (m) => !!m && typeof m === 'object';
/** The server's verdict on a client frame (game-server/src/gameServer.js and seats.js readFrame): false where it closes the socket. */
const UP_READERS = {
  hello: (m) => m.t === 'hello' && typeof m.tok === 'string' && typeof m.room === 'string',
  in: W.readInputBatch,
  act: (m) => Array.isArray(m.a) && m.a.length <= W.ACT_RECORDS_MAX,
  id: whoIdOf,
  staff: W.readGsStaff,
  pick: W.readGsPick,
  hit: W.readGsHit,
  ally: W.readGsAllyBlow,
  fcast: W.readGsFoeCast,
  charge: W.readGsCharge,
  cast: W.readGsCast,
  gift: W.readGsGift,
  reflect: W.readGsReflect,
  shot: W.readGsShot,
  rest: W.readGsRest,
  stand: W.readGsStand,
  led: W.readGsLed,
  gone: W.readGsGone,
  fate: W.readGsFate,
  named: W.readGsNamed,
  swing: W.readGsSwing,
  sneak: () => true,
  deed: readGsDeed,
  claim: W.readGsClaim,
  pull: W.readGsPull,
  mark: () => true,
  vit: W.readGsVit,
  wear: readGsWear,
  gfx: W.readGsFilesDiffer,
  trip: readGsTrip,
  renown: () => true,
  rt: () => true,
};
/** The client's verdict on a server frame (src/scenes/gsShadowHost.js and its hosts): false where its reader answers null. */
const DOWN_READERS = {
  files: W.readGsFiles,
  fix: W.readFix,
  loot: W.readGsLoot,
  blow: W.readGsBlow,
  maul: W.readGsMaul,
  fu: W.readGsFollowUp,
  harm: W.readGsHarm,
  vit: W.readGsVitDown,
  gain: W.readGsGain,
  fx: W.readGsFx,
  spell: W.readGsSpell,
  calm: W.readGsCalm,
  worn: readGsWorn,
  kit: readGsKit,
  deed: (m) => (m.k === 'pp' ? readGsDeedAnswer(m) : m.k === 'tg' ? readGsTongueAnswer(m) : m.k === 'bs' ? readGsBashAnswer(m) : null),
};

// ---------------------------------------------------------------- the samples, built as the senders build them

const ID = 'peerA1b2';
const UID = '0123456789abcdef';
const UID2 = 'fedcba9876543210';
/** Samples whose mutants another sample's already cover: kept whole, to hold the fixture's size. */
const SAMPLE_ONLY = new WeakSet();
const sampleOnly = (frame) => { SAMPLE_ONLY.add(frame); return frame; };
// Pieces as the game mints them (loot.js GenerateRandomLoot's own mint), from a seeded stream: what a room word carries.
const rolls = ((seed) => () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 4294967296; })(7);
const SWORD = mintCondition(setItemFields(createRandomWeapon(20, rolls)));
const SHIRT = mintCondition(setItemFields(createRandomClothing('male', rolls)));
// A spawn grant as the relay signs it (grantLaw.js validGrant): three members, the first an elite, the second a champion.
const GRANT = { g: 4, o: ID, q: 'cell:12:34', a: '', k: 'band', p: [-4100, 260], m: 2, l: 12, r: 0, n: 3, s: 99, e: 1, c: [-1, 2, -1], h: -1, x: 1758400000000, sg: 'A'.repeat(86) };
const sword = { templateIndex: 120, material: 3, uid: UID };
const swing = { machine: { state: 'StrikeDownLeft' }, techniqueBlow: null, offStrike: true };
const technique = { machine: { state: 'StrikeUp' }, techniqueBlow: { id: 'whirlwind', use: {} } };
const stockSpell = { index: 12, rangeType: 2, element: 0, effects: [{ type: 3, subType: 0, durationBase: 1, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 5, magnitudeBaseHigh: 10, magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1 }] };
const madeSpell = { ...stockSpell, index: -1, custom: true, rangeType: 3, element: 2 };
const shaft = { dir: [0.3, -0.1, 0.9], pos: [1.2345, 2.5, -3.75], weapon: { templateIndex: 136, material: 2 } };
const renown = [];
const up = createGsRenownUp();
up.pump({ order: 'b64order.sig', lv: 3 }, (f) => renown.push(f));

const upSamples = [
  { t: 'hello', tok: 'tok.sig', room: 'dungeon:12:345', id: ID, pass: 'body.sig', stats: { speed: 55, running: 40, swimming: 30, jump: 1.25 }, sheet: { sk: [40, 30, 20, 10], st: [60, 55, 50], w: [120, 3] }, vt: 1, bt: '1a1b7d10' },
  { t: 'hello', tok: 'tok.sig', room: 'interior:9:8:7', stats: { speed: 50, running: 30, swimming: 30, jump: 1 }, bt: 'abcdef0' },
  { t: 'in', f: [W.encodeFrame(1 / 60, { forward: 1, run: true }, 1.5, -0.2), W.encodeFrame(0.3, { strafe: -1, jump: true, crouch: true }, 0, 0)], j: [1], p: [10.5, -2, 300.25], w: null, free: false, anchor: false },
  { t: 'in', f: [], j: [], p: [0, 0, 0], w: 1.5, free: true, anchor: true, a: 0.25, h: 1, n: 7, o: [1, 0, 0, 1] },
  { t: 'act', a: [{ key: 'act:1:2', state: 1 }] },
  { t: 'act', a: [{ key: 'act:1:2', state: 'forward', t: 0.5 }, { key: 'act:1:3', state: 'end', t: 1, lock: 3, moveState: 'reverse', moveT: 0.25 }, { key: '', state: 'start', t: 0 }] },
  { t: 'id', id: ID, pass: 'body.sig' },
  { t: 'id', id: ID },
  { t: 'staff', k: 'heal' },
  { t: 'staff', k: 'god', on: 1 },
  W.pickFrameOf('door:3:act:12:345', 2),
  W.pickFrameOf('d7|12:3456', 0),
  W.pickFrameOf('inner:-4:door:17', 300),
  { t: 'hit', i: 5, kind: 'melee' },
  { t: 'hit', i: 5, kind: 'melee', q: 9, ...W.hitHand(sword), ...gsSwingTerms(swing) },
  { t: 'hit', i: 3, xs: 1, kind: 'melee', dmg: 0, q: 10, ...W.hitHand(null), ...gsSwingTerms(technique) },
  { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 12.5, ...W.gsToldWhyPart('spell', { round: true }) },
  { t: 'hit', i: 4, xs: 1, kind: 'arrow', dmg: 30, ...W.gsToldWhyPart('arrow', null, null), fl: 1 },
  { t: 'hit', i: 2, kind: 'arrow', dmg: 7 },
  gsAllyOf({ i: 6, ac: 2 }, { ai: { feet: [1.234, 0, -5.678] }, mobileType: 21 }),
  { t: 'ally', i: 2, xs: 1, n: 3, m: 9, f: [1, 2, 3], sh: 1 },
  { t: 'ally', i: 2, xs: 1, n: 3, m: 9, f: [1, 2, 3], sp: 44 },
  { t: 'fcast', i: 3, sp: 12, on: [4, 5] },
  { t: 'fcast', i: 3, sp: 12, on: [], me: 1 },
  { t: 'fcast', i: 3, sp: 12, on: [], rf: 1 },
  { t: 'fcast', i: 3, sp: 12, on: [7], ab: 1 },
  { t: 'charge', i: 8 },
  { t: 'cast', n: 1, k: 2, h: W.spellKey(stockSpell), e: [0, 1.7, 0], d: [0, 0, 1], ...W.carriedPart(stockSpell) },
  { t: 'cast', n: 2, k: 0, h: W.spellKey(madeSpell), e: null, d: [0.6, 0, 0.8], ...W.carriedPart(madeSpell), o: 1 },
  { t: 'cast', n: 3, h: W.spellKey(stockSpell), d: [0, 0, 1], it: W.usedPart([sword], sword, stockSpell) },
  { t: 'cast', n: 4, h: W.spellKey(stockSpell), d: [0, 0, 1], on: [3, 4], it: W.usedPart([{ templateIndex: 1 }], [{ templateIndex: 1 }][0], stockSpell) ?? { p: 0, s: 12 } },
  { t: 'cast', n: 5, k: 1, h: 7, d: [0, 0, 1], on: [1, 2, 3] },
  { t: 'cast', n: 6, k: 1, h: 7, d: [0, 1, 0], a: ID, rz: 1 },
  { t: 'gift', n: 4, as: [ID, 'peerB2c3'] },
  { t: 'reflect', i: 3, sp: 40 },
  { t: 'reflect', i: 3, sp: 40, xs: 1 },
  gsShotOf(shaft, 450, 1),
  gsShotOf({ ...shaft, technique: { id: 'volley', place: 1 } }, 900, 70000, true, null),
  { ...gsShotOf(shaft, 450, 2, false, 17), tc: { i: 'volley', v: 3, k: 1, n: 3, m: 5 } },
  { t: 'shot', n: 9, o: [0, 0, 0], d: [0, 0, 1], dr: 100, w: [136, 2], s: 1, tc: { i: 'volley', c: [1, 2, 3], n: 4, r: 0.5, m: 3 } },
  { t: 'rest', rs: { t: 7, lo: 2, hi: 6, v: 1, f: [1, 2, 3], y: 0.5, s: [2, 2, 3] } },
  { t: 'rest', rs: { t: 7, lo: 2, hi: 6, f: [1, 2, 3] } },
  { t: 'stand', n: 1, m: 21, p: [1, 2, 3], y: 0.5, g: 1, ld: 1 },
  { t: 'stand', n: 2, m: 21, p: [1, 2, 3], y: 0, g: 0, ld: 1, z: 1, bt: 5, rl: 1, hm: 1, ek: 'event:ash', er: 1, sd: 4 },
  { t: 'stand', n: 3, m: 21, p: [1, 2, 3], y: 0, g: 0, ld: 1, cp: 2, rv: { id: 'rev1', rk: 3, wr: 2, wd: 5, ad: 3, wq: 4 } },
  { t: 'stand', n: 4, m: 30, p: [1, 2, 3], y: 0, g: 0, ld: 1, sb: 1, hp: 5000, q: 1, wl: 1 },
  { t: 'stand', n: 5, m: 30, p: [1, 2, 3], y: 0, g: 0, ld: 1, bt: 6, lv: 12 },
  { t: 'stand', n: 6, m: 30, p: [1, 2, 3], ld: 1, cy: 1 },
  { t: 'stand', n: 7, m: 30, p: [1, 2, 3], y: 0, g: 0, pc: 1, ld: 1, al: 1, lv: 8, q: 1 },
  { t: 'stand', n: 8, m: 30, p: [1, 2, 3], y: 0, g: 0, ld: 1, z: 1, rv: { id: 'rev2', rk: 5, dr: 1 } },
  { t: 'stand', n: 10, m: 30, p: [1, 2, 3], z: 1, gr: GRANT, gi: 0 },
  sampleOnly({ t: 'stand', n: 11, m: 30, p: [1, 2, 3], cp: 2, gr: { ...GRANT, k: 'delve', h: 1, l: 0, r: 7 }, gi: 1 }),
  { t: 'stand', n: 9, m: 30, p: [1, 2, 3], y: 0, g: 0, ld: 1, rv: { id: 'rev3', rk: 2, ad: 1, nm: 1 } },
  { t: 'led', f: [[1, 1, 2, 3, 0.5], [2, -1, 0, 4, 0]] },
  { t: 'gone', i: 3 },
  { t: 'fate', i: 3, k: 1, rk: 4 },
  { t: 'fate', i: 3, k: 2 },
  { t: 'named', i: 3, rv: { id: 'rev3', rk: 2, nm: 1 } },
  { t: 'swing', i: 3 },
  { t: 'swing', i: 3, at: 4, sh: 1 },
  { t: 'swing', i: 3, fo: 12, xs: 1 },
  { t: 'sneak' },
  { t: 'deed', k: 'pp', q: 1, m: deedMarkOf('p77.3'), c: 1 },
  { t: 'deed', k: 'pp', q: 2, i: 5, xs: 1, c: 2 },
  { t: 'deed', k: 'tk', m: 'p77.3', c: 3, o: 2 },
  { t: 'deed', k: 'pl', c: 4, o: 0 },
  { t: 'deed', k: 'dr', m: deedMarkOf('door:a b'), sn: 2, c: 5 },
  { t: 'deed', k: 'tg', q: 3, i: 5, c: 6 },
  { t: 'deed', k: 'bs', q: 4, m: 'b:12,3', o: 0, lv: 10, g: 1, c: 7 },
  { t: 'deed', k: 'ci', x: 2, c: 8 },
  { t: 'deed', k: 'id', u: [UID, UID2], c: 9 },
  { t: 'claim', w: { k: 'loot:12', g: 1, lv: 3, tm: 0, h: 'abc', bq: [{ id: `${ID}:s1:1`, n: 1, tm: 0, bp: 2, bh: 'abc' }] } },
  { t: 'claim', w: { k: 'corpse:3', g: 2, lv: 3, n: 2, tm: 0, h: 'abc', q: [{ id: `${ID}:s1:2`, n: 1, tm: 0, p: 0 }] } },
  { t: 'claim', w: { k: 'enc:7', g: 3, lv: 9, tm: 5, h: 'a1', b: [SWORD, SHIRT], x: [1], c: [[0, 2]], s: [SHIRT], si: [`${ID}:s2:1`],
    q: [{ id: `${ID}:s2:2`, n: 1, sp: `${ID}:s2:1` }], a: [{ id: `${ID}:s2:3`, it: SWORD, tm: 2 }], y: [[`${ID}:s1:2`, 1]] } },
  sampleOnly({ t: 'claim', w: { k: 'loot:0', g: 0, lv: 1, s: [SWORD, { ...SWORD, material: 99 }], a: [{ id: `${ID}:s2:4`, it: { ...SHIRT, value: 1e12 } }] } }),
  gsPullFrame({ id: ID }),
  gsPullFrame({ acct: 'acct-1' }),
  gsPullFrame({ name: 'Sir Someone' }),
  { t: 'mark' },
  { t: 'vit', n: 1, w: 0, h: 90, hm: 100, m: 20, mm: 50, f: 30, fm: 60, cv: 3 },
  { t: 'vit', n: 2, w: 4, h: 0.5, hm: 100, cv: 0, u: [DECLARE.hpPotion, DECLARE.otherPotion], p: [-5, 221871], g: [[3, 1, 12.5], [3, W.GS_DOOR_STEP.evade, 2], [4, W.GS_DOOR_STEP.mercy, 0]], rz: 1, it: [GS_VIT_ITEMS[0]], pl: [GS_VIT_PLACES.drink], x: 1 },
  { t: 'wear', q: 1, worn: [[UID, 0], [UID2, 5]] },
  { t: 'wear', q: 2, worn: [], x: [3, 4] },
  { t: 'gfx', f: ['MAPS.BSA', 'SPELLS.STD'] },
  { t: 'trip' },
  { t: 'trip', w: [[100, 200], [150.5, 260]], f: 10 },
  ...renown,
  { t: 'rt', n: 17 },
];

/** The records of an `act` or a `state` the reader takes (actionSystem.js validActionRecord): one verdict each. */
const recordsOf = (frame) => (Array.isArray(frame?.a) ? { records: frame.a.map((r) => !!validActionRecord(r)) } : {});
const upCaseOf = (frame) => ({
  t: frame.t, ok: object(frame) && !!(UP_READERS[frame.t] ?? (() => true))(frame),
  ...(frame?.t === 'stand' && readStandGrant(frame) ? { grant: true } : {}),
  ...(frame?.t === 'act' ? recordsOf(frame) : {}),
});

const downSamples = [
  { t: 'welcome', room: 'dungeon:12:345', id: ID, hz: 20, tick: 123, built: true, stats: { speed: 50, running: 30, swimming: 30 }, rt: 1, led: 1, enforce: true, foes: true, loot: 'dungeon:12:345', lb: 1, vt: 1 },
  { t: 'welcome', room: 'interior:9:8:7', id: null, hz: 20, tick: 0, built: true, stats: { speed: 50, running: 30, swimming: 30, jump: 1 }, rt: 1 },
  { t: 'files', gf: [['MAPS.BSA', '0123456789abcdef'], ['MAGIC.DEF', 'fedcba9876543210']] },
  { t: 'id', id: ID, ok: 1 },
  { t: 'id', id: null, ok: 0 },
  { t: 'flag', why: 'ahead', metres: 2.5, shortS: 0.1, at: [1, 2, 3] },
  { t: 'fix', n: 3, p: [1.5, 0, -2], why: 'ahead' },
  { t: 'state', a: [{ key: 'act:1:2', state: 0 }] },
  { t: 'state', a: [{ key: 'act:1:2', state: 'start', t: 0, moveState: 'end' }] },
  { t: 'foes', data: { o: W.GS_FOE_OWNER, s: 1, f: [] } },
  { t: 'stood', n: 1, i: 12 },
  { t: 'stood', n: 2, no: 1 },
  { t: 'loot', l: [{ k: 'loot:12', g: 1 }], b: [['loot:12', 1, [], 'abc']], u: [[`${ID}:s1:1`, UID]], s: [['loot:12', 1, [], 'abc']], n: [[`${ID}:s1:2`, 'far']] },
  { t: 'loot', l: [] },
  { t: 'blow', i: 5, d: 12.5, q: 9 },
  { t: 'blow', i: 5, xs: 1, d: 0, no: 1, pz: 1, q: 9 },
  { t: 'blow', i: 5, d: 4, sh: 3 },
  { t: 'blow', i: 5, d: 4, sp: 0, no: 1 },
  { t: 'maul', i: 3, at: 4, d: 7, far: 1 },
  { t: 'maul', fo: 12, xs: 1, at: 4, d: 0 },
  { t: 'maul', i: 3, fo: 12, d: 2 },
  { t: 'fu', i: 5, xs: 1, d: 3.25, w: 'Lightning Strike' },
  { t: 'harm', i: 5, dmg: 7.5, mh: [3], pt: 130, bp: 2, w: 4, ev: 123456 },
  { t: 'harm', i: 5, xs: 1, dmg: 0, k: 'arrow', ra: 1, far: 1 },
  { t: 'harm', i: 5, dmg: 0, sp: 12, sl: 4, rf: 0 },
  { t: 'harm', i: 5, dmg: 0, sp: 12, sl: 4, sv: { o: W.GS_SPELL_WORD.saved | W.GS_SPELL_WORD.held, m: 5, fx: [[W.GS_LINGER.paralyze, 3]] } },
  { t: 'harm', i: 5, dmg: 0, bk: 2, bh: 99, sl: 3 },
  { t: 'vit', w: 4, c: 12.5 },
  { t: 'vit', w: 5, d: 1 },
  { t: 'vit', w: 6, cm: 3 },
  { t: 'gain', h: 5, m: 3 },
  { t: 'gain', r: 'battlemage', rn: 4 },
  { t: 'fx', l: [[W.GS_LINGER.silenced, 2]], f: 3, m: 1, dmg: 4, w: 7, ev: 99 },
  { t: 'fx', l: [] },
  { t: 'spell', n: 4, c: 12, m: 30 },
  { t: 'spell', n: 4, c: 0, no: 1 },
  { t: 'calm', i: 5, m: 21, s: 20 },
  { t: 'calm', i: 5, m: 21, s: 20, xs: 1 },
  { t: 'worn', q: 1, ok: 1 },
  { t: 'worn', q: 1, ok: 0, why: 2, worn: [[UID, 1]] },
  { t: 'kit', k: [[ID, null], ['peerB2c3', []]] },
  { t: 'deed', k: 'pp', q: 1, ok: 1, g: 3 },
  { t: 'deed', k: 'pp', q: 1, ok: 0, g: 0, no: 1 },
  { t: 'deed', k: 'tg', q: 2, ok: 1, s: 20 },
  { t: 'deed', k: 'tg', q: 2, ok: 0, no: 1 },
  { t: 'deed', k: 'bs', q: 3, ok: 1, n: 0 },
  { t: 'deed', k: 'bs', q: 3, ok: 0, n: 0, no: 1 },
  { t: 'stats', stats: { speed: 60, running: 40, swimming: 30, jump: 1 } },
  JSON.parse(roundTripAnswer('{"t":"rt","n":17}')),
];

const downCaseOf = (frame) => {
  const reader = DOWN_READERS[frame.t];
  return { t: frame.t, ok: reader ? !!(object(frame) && reader(frame)) : null, ...(frame?.t === 'state' ? recordsOf(frame) : {}) };
};

// ---------------------------------------------------------------- mutants

/** Values a field is set to, the commonest ways a frame goes wrong at a bound. */
const ODD = [null, 'x', -1, 0, 1, 1.5, 1e12, true, [], {}, 2 ** 32];
const clone = (v) => JSON.parse(JSON.stringify(v));
function* mutants(frame) {
  const fields = (obj, path) => Object.keys(obj).filter((k) => !(path === '' && k === 't')).map((k) => (path ? `${path}.${k}` : k));
  const at = (obj, path) => path.split('.').reduce((o, k) => o?.[k], obj);
  const set = (obj, path, value) => {
    const keys = path.split('.');
    const parent = keys.slice(0, -1).reduce((o, k) => o[k], obj);
    if (value === undefined) delete parent[keys.at(-1)];
    else parent[keys.at(-1)] = value;
    return obj;
  };
  const paths = [];
  const walk = (obj, path, depth) => {
    for (const p of fields(obj, path)) {
      paths.push(p);
      const v = at(frame, p);
      if (depth < 2 && v && typeof v === 'object') walk(v, p, depth + 1);
    }
  };
  walk(frame, '', 0);
  for (const p of paths) {
    const v = at(frame, p);
    yield set(clone(frame), p, undefined);
    for (const odd of ODD) yield set(clone(frame), p, clone(odd));
    if (Array.isArray(v) && v.length) {
      yield set(clone(frame), p, v.slice(0, -1));
      yield set(clone(frame), p, [...v, v.at(-1)]);
      yield set(clone(frame), p, Array.from({ length: 70 }, () => (typeof v[0] === 'object' ? null : v[0])));
    }
    if (typeof v === 'number') for (const d of [-1, 1]) yield set(clone(frame), p, v + d);
    // a string at its bounds: longer by digits (a key's number), and many times as long (a name's limit)
    // the string twenty times, or a long one to some 130 characters: past every bound a reader holds a string to
  if (typeof v === 'string') for (const s of [`${v}000000`, v.repeat(Math.max(2, Math.min(20, Math.ceil(130 / (v.length || 1))))), v.toUpperCase()]) yield set(clone(frame), p, s);
  }
  // fields the frame leaves out, set to 1: an extra mark is the commonest way an ask goes wrong
  for (const extra of ['xs', 'sh', 'sp', 'rf', 'me', 'ab', 'z', 'al', 'cp', 'bt', 'rl', 'sb', 'hp', 'lv', 'sd', 'q', 'k', 'it', 'on', 'a', 'o', 'fo', 'at', 'bh', 'bk', 'sl', 'd', 'c', 'cm', 'cf', 'r', 'rn'])
    if (!(extra in frame)) yield { ...clone(frame), [extra]: 1 };
}

const cases = [];
const seen = new Set();
// A frame is judged as its reader meets it: parsed from its text, so a hole a mutant left in a list is a null.
const push = (dir, raw, sample, judge) => {
  const frame = clone(raw);
  const key = `${dir}:${JSON.stringify(frame)}`;
  if (seen.has(key)) return;
  seen.add(key);
  const verdict = judge(frame);
  if (sample && verdict.ok === false) throw new Error(`a sample the JS refuses: ${key}`);
  const { t: _t, ok, ...more } = verdict;
  // `dir` is written only for a frame down, `sample` and `grant` only where true, to hold the fixture's size
  cases.push({ ...(dir === 'down' ? { dir } : {}), ...(sample ? { sample } : {}), frame, ok, ...more });
};
for (const frame of upSamples) {
  push('up', frame, true, upCaseOf);
  if (['sneak', 'mark', 'renown', 'rt'].includes(frame.t) || SAMPLE_ONLY.has(frame)) continue;
  for (const m of mutants(frame)) push('up', m, false, upCaseOf);
}
// Each bound the room word, the grant and an act's records hold, met on both sides: a mutant moves a field by one,
// never a list's element or a string to its bound.
const word = upSamples.find((f) => f.t === 'claim' && f.w.b).w;
const granted = upSamples.find((f) => f.t === 'stand' && f.gr);
const both = (lo, hi, at) => [at(lo), at(hi)];
const edges = [
  { x: [1, 1] }, ...both(ROOM_BASE_MAX - 1, ROOM_BASE_MAX, (i) => ({ x: [i] })), ...both(ROOM_BASE_MAX - 1, ROOM_BASE_MAX, (i) => ({ c: [[i, 1]] })),
  ...both(LOOT_STACK_MAX, LOOT_STACK_MAX + 1, (n) => ({ c: [[0, n]] })), ...both(1, 0, (n) => ({ c: [[0, n]] })),
  ...both(ROOM_BASE_MAX - 1, ROOM_BASE_MAX, (p) => ({ q: [{ id: 'abc', n: 1, p }] })), { q: [{ id: 'abc', n: 1, p: 0, sp: 'abc' }] }, { q: [{ id: 'abc', n: 1 }] },
  ...both(ROOM_LEVEL_MAX, ROOM_LEVEL_MAX + 1, (lv) => ({ lv })), ...both(8, 9, (n) => ({ n })), { n: null }, { tm: null }, { g: -1 }, { g: 2 ** 53 },
  ...both('a'.repeat(16), 'a'.repeat(17), (h) => ({ h })), { h: 'A' },
  ...both(ROOM_ANSWERS_KEPT, ROOM_ANSWERS_KEPT + 1, (n) => ({ y: Array.from({ length: n }, (_, i) => [`abc${i}`, 0]) })),
  ...both(ROOM_CLAIMS_MAX, ROOM_CLAIMS_MAX + 1, (n) => ({ q: Array.from({ length: n }, (_, i) => ({ id: `abc${i}`, n: 1, p: 0 })) })),
  ...both(80, 81, (n) => ({ si: ['a'.repeat(n)] })), ...both(3, 2, (n) => ({ si: ['a'.repeat(n)] })), { s: [SHIRT, SHIRT], si: ['abc', 'abc'] },
  { s: [SHIRT, SHIRT] }, { s: [SHIRT, SHIRT], si: ['abc'] }, { s: [{ ...SWORD, material: 99 }] }, { b: [{ ...SWORD, material: 99 }] },
  { a: [{ id: 'abc', it: { ...SWORD, material: 99 } }] }, { a: [{ id: 'abc' }] }, { a: [{ id: 'abc', it: SWORD, tm: null }] },
  ...both(LOOT_LIST_MAX, LOOT_LIST_MAX + 1, (n) => ({ b: Array.from({ length: n }, () => SHIRT) })),
].map((w) => ({ t: 'claim', w: { ...word, ...w } }));
const gr = granted.gr;
for (const g of [
  ...both(GRANT_CHAMPION_TRAITS - 1, GRANT_CHAMPION_TRAITS, (c) => ({ c: [-1, c, -1] })), { c: [-2, 2, -1] }, { c: [-1, 2] },
  ...both(24, 25, (n) => ({ n, e: 0, c: Array(n).fill(-1), h: -1 })), ...both(2 ** 3 - 1, 2 ** 3, (e) => ({ e, c: [-1, -1, -1] })),
  ...both(2, 3, (h) => ({ h })), { h: -2 }, ...both(0x7fffffff, 0x80000000, (g) => ({ g })), ...both(0xffffffff, 2 ** 32, (s) => ({ s })),
  ...both(CHARACTER_LEVEL_MAX, CHARACTER_LEVEL_MAX + 1, (l) => ({ l })), ...both(RENOWN_MAX, RENOWN_MAX + 1, (r) => ({ r })),
  ...both(WORLD_PIXEL_BOUND - 1, WORLD_PIXEL_BOUND, (x) => ({ p: [x, -x] })), { p: [1.5, 0] },
  ...both('a'.repeat(40), 'a'.repeat(41), (o) => ({ o })), ...both('abcd', 'abc', (a) => ({ a })), { a: 'ab$d' },
  ...both('a'.repeat(80), 'a'.repeat(81), (q) => ({ q })), { q: 'a/b' }, { q: 'a,b+c' },
  ...both('A'.repeat(86), 'A'.repeat(85), (sg) => ({ sg })), { sg: `${'A'.repeat(85)}=` }, { k: 'toString' }, { k: 'encr', n: 5, e: 0, c: [-1, -1, -1, -1, -1] }, { m: -1 }, { x: 0 },
]) edges.push({ ...granted, gr: { ...gr, ...g } });
edges.push({ ...granted, gi: -1 }, { ...granted, gi: 1.5 }, { ...granted, gi: undefined });
const record = { key: 'act:1:2', state: 'end', t: 1, lock: 0, moveState: 'start', moveT: 0 };
edges.push({ t: 'act', a: [
  record, { ...record, key: 'k'.repeat(128) }, { ...record, key: 'k'.repeat(129) }, { ...record, key: 'ü'.repeat(128) }, { ...record, lock: -1 }, { ...record, lock: ACTION_LOCK_MAX },
  { ...record, lock: ACTION_LOCK_MAX + 1 }, { ...record, lock: 1.5 }, { ...record, lock: null }, { ...record, t: 1.0001 }, { ...record, t: -0.0001 }, { ...record, t: '1' },
  { ...record, moveT: 1.5 }, { ...record, moveT: null }, { ...record, moveState: 'up' }, { ...record, state: 'START' }, [], null, 'x',
] });
for (const frame of edges) push('up', frame, false, upCaseOf);
for (const frame of downSamples) {
  push('down', frame, true, downCaseOf);
  if (!DOWN_READERS[frame.t]) continue;
  for (const m of mutants(frame)) push('down', m, false, downCaseOf);
}

// The item law's verdict on every piece a claim's room word carries (loot.js validLootList([piece])), by the piece's
// JSON text: the Rust reader asks it of the pieces, the law itself staying the JS's.
const items = {};
const lawOn = (it) => { if (it && typeof it === 'object' && !Array.isArray(it)) { const one = validLootList([it]); items[JSON.stringify(it)] = !one ? 'none' : one.length ? 'item' : 'refused'; } };
for (const c of cases) {
  const w = c.dir !== 'down' && c.frame.t === 'claim' ? c.frame.w : null;
  if (!w || typeof w !== 'object') continue;
  for (const k of ['b', 's']) if (Array.isArray(w[k])) w[k].forEach(lawOn);
  if (Array.isArray(w.a)) for (const p of w.a) lawOn(p?.it);
}

// The batch the server replays: the reader's own output, for the Rust reader to match field for field.
const batches = cases.filter((c) => c.dir !== 'down' && c.frame.t === 'in' && c.ok).map((c) => ({ frame: c.frame, read: W.readInputBatch(c.frame) }));

// ---------------------------------------------------------------- the client's own pure functions

const vectors = {
  door_roll: [0, 1, 0x7fffffff, 0xffffffff, 123456789].flatMap((seed) => [1, 2, 5, 6, 7, 8, 9].map((code) => ({ seed, code, roll: W.gsDoorRoll(seed, code) }))),
  roll_code: ['lootPowers', 'sigilSets', 'martialPowers', 'firmament', 'arcanePowers', 'mercy', 'unknown'].map((name) => ({ name, code: W.gsRollCode(name) })),
  spell_key: [stockSpell, madeSpell, { rangeType: 0, element: 1, effects: [] }, { effects: [{ type: -1 }, { type: 0 }] }, {}].map((spell) => ({ spell, key: W.spellKey(spell) })),
  encode_frame: [[0.016, { forward: 1 }, 0, 0], [0.5, { run: 1, autoRun: 1, back: 1, sneak: 1, jump: 1, up: 1, down: 1, crouch: 1, forward: -1, strafe: 0.5 }, -3.1, 1.2], [0.1, {}, 1, 1]].map(([dt, input, yaw, pitch]) => ({ dt, input, yaw, pitch, frame: W.encodeFrame(dt, input, yaw, pitch) })),
  pick_frame: [['door:3:act:12:345', 2], ['door:-3:door:17', 1.7], ['d7|12:3456', -4], ['d-1|1:2', 999], ['front:abc', 1], ['door:3:nope', 1], ['inner:2:act:1:2', 'x']].map(([key, snaps]) => ({ key, snaps, frame: W.pickFrameOf(key, snaps) })),
  told_why: [['arrow', null, null], ['arrow', { fromPlayer: true }, null], ['melee', { fromPlayer: true }, null], ['spell', { round: true }, null], ['melee', { peer: true }, null], ['melee', null, { id: 1 }]].map(([k, how, striker]) => ({ kind: k, how, striker, why: W.gsToldWhy(k, how, striker) })),
  deed_mark: ['p77.3', 'door:a b', '', 'x'.repeat(120), 'ünï'].map((s) => ({ s, mark: deedMarkOf(s) })),
  address: ['wss://gs.example.com', 'ws://localhost:8790', 'wss://gs.example.com/', 'wss://gs.example.com/play', 'https://gs.example.com', 'wss://u:p@gs.example.com', 'wss://gs.example.com?x=1', '', 'wss://' + 'a'.repeat(200)].map((v) => ({ v, address: gsAddressOf(v) })),
  reach: ['bay', 'Dungeons', ' indoors ', 'all', 'nope', null].map((v) => ({ v, reach: gsReachOf(v) })),
  read_stats: [{ speed: 55, running: 40, swimming: 30, jump: 1.25 }, { speed: -5, running: 2000, jump: 9 }, null, { jump: 0 }].map((stats) => ({ stats, read: W.readStats(stats) })),
  read_sheet: [{ sk: [40, 30, 20, 10], st: [60, 55, 50], w: [120, 3] }, { sk: [40, 30, 20, 10], st: [60, 55, 50] }, { sk: [40, 30, 20], st: [60, 55, 50] }, { sk: [40, 30, 20, 10], st: [60, 55, 50], w: [120, 99] }, null].map((sheet) => ({ sheet, read: readGsSheet(sheet) })),
  pass_expiry: [`${Buffer.from(JSON.stringify(['s', null, 'room', ID, 1758400000])).toString('base64url')}.sig`, 'nodot', '!!.x', ''].map((pass) => ({ pass, e: gsPassExpiry(pass) })),
  shaft_terms: [null, { id: 'volley', use: {} }].map((t) => ({ t: gsShaftTerms(t) })),
};

const write = (name, value) => writeFileSync(join(out, name), `${JSON.stringify(value, null, 1)}\n`);
/** A long list one entry a line: small, and a diff names the entry that moved. */
const writeLines = (name, list) => writeFileSync(join(out, name), `[\n${list.map((v) => JSON.stringify(v)).join(',\n')}\n]\n`);
write('kinds.json', kinds);
write('constants.json', constants);
writeLines('cases.json', cases);
write('items.json', items);
writeLines('batches.json', batches);
write('vectors.json', vectors);
console.log(`gs: ${kinds.kinds.length} kinds, ${cases.length} cases (${cases.filter((c) => c.sample).length} samples, ${cases.filter((c) => c.ok === false).length} refused)`);
