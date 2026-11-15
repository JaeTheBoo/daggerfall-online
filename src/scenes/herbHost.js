// @ts-check
// HERBALISM'S KIND in the gathering host (scenes/gatherHost.js). Each built wilderness pixel stands its day's herb
// patches (net/nodeLaw.js, the same for every client) where Daggerfall's own nature would stand on that tile
// (world/terrain/terrainNature.js natureStandsAt), each a small cluster of the herb's own world picture; a patch is
// gone for the day once its herbs and its food both are. E at a patch asks the herbs while they stand, the Basket's
// food by the act choice key; a tool's Use asks its own. The act is systems/herbAct.js: the Sickle reaps the plant the
// look is on, the Basket's finds lie on the ground as pictures, taken by the hand.
import { fallingWeather } from '../systems/weather/weatherSim.js'; // AUDIT GATHER F7: rain wets the herbs
import { t } from '../systems/textManager.js';
import { basketHand, sickleHandFrame } from '../combat/toolForge.js'; // the Sickle's reap and the Basket's search in the hand
import { onGround, markAt } from './gatherMarks.js'; // the Basket's finds on the patch's ground
import { groundPoint } from './gatherContact.js'; // where the look meets the patch's ground
import { GATHER_ART_ARCHIVE, GATHER_ART, GATHER_ART_SIZE, FIND_RECORDS } from '../systems/gatherDebrisArt.js';
import { herbPatches, nodeKey, HERB_TABLES } from '../net/nodeLaw.js';
import {
  tierOpen,
  TIER_RANKS,
  actBand,
  PROF_RANK_MAX,
  herbKey,
  storesFullIn,
  goneIn,
  fullWordsIn,
  GROUND_WHERE,
  GROUND_WHERE_WORDS,
} from '../net/professionLaw.js';
import { natureStandsAt, insideRocks, groundAt } from '../world/terrain/terrainNature.js';
import { createHerbAct } from '../systems/herbAct.js';
import { FT } from '../systems/foraging/foragingLaw.js';
import { foragingActRefusal, foragingToolIn, actChecksRefusal } from '../systems/foraging/foragingInstall.js';
import { materialLabel } from '../systems/professions/profItems.js';
import { templateByIndex } from '../systems/item/itemTemplates.js';
import { liveStat } from '../systems/statMods.js';
import { getPref } from '../systems/uiPrefs.js';
import { WORLD_MAP_TILE_DIM } from '../world/terrain/terrainTiles.js';
import { noteAct } from '../systems/questlines/qlActs.js'; // QL11: the features' acts, heard by the running quests

/** The item flats' archive - every plant's world picture is in it (its template's worldTextureRecord). */
export const HERB_FLAT_ARCHIVE = 254;
/** A patch is this many of its herb's flats, spread this far (m) about its point, at this times the item's own size. */
export const PATCH_FLATS = 5;
export const PATCH_SPREAD = 0.7;
export const PATCH_SCALE = 1.6;
/** NODE-MARKS: a patch's glow about its point - its flats' ring and their height (m). */
export const PATCH_MARK = Object.freeze({ w: 2.2, h: 1.3 });

/**
 * A PIXEL'S PATCHES AS THE CLIENT STANDS THEM: the law's patches of the day, each at the tile its (u, v) falls on,
 * where DFU's nature would stand there - `{ key, slot, herb, tier, offSeason, local }`, `local` pixel-local metres.
 * NODE-CLEAR (AUDIT 2026-10-01 part four): never inside a rock piece (`rocks`, the pixel's) - one stood there, on the compass
 * and glowing, and no look reached it; it stands nowhere, as VEIN-CLEAR's last vein does.
 * VERGE1: `verge` (`(x, z, reach) => boolean`, the pixel's - world/road/roadVerge.js vergeClear), when handed, keeps a patch's
 * glow off the roads: a patch whose ring (PATCH_MARK's width) would reach one stands nowhere that day.
 * WW-C1: `region` - the pixel's, an herb-rich province's richness on confirmed ground (net/nodeLaw.js nodeSlots).
 * @param {{ px: number, py: number, day: number, climate: number, region?: number|null, confirmed?: boolean, seasonalEye?: boolean,
 *   samples: Float32Array, tilemap: Uint8Array, locationRect?: any, rocks?: number[][],
 *   verge?: ((x: number, z: number, reach: number) => boolean)|null, beach?: ?Float32Array }} p
 */
export function standPatches({
  px,
  py,
  day,
  climate,
  region = null,
  confirmed = false,
  seasonalEye = false,
  samples,
  tilemap,
  locationRect = null,
  rocks = [],
  verge = null,
  beach = null,
}) {
  const out = [];
  if (!HERB_TABLES[climate]) return out;
  const clear = verge ? (x, z) => verge(x, z, PATCH_MARK.w / 2) : null;
  for (const p of herbPatches({ x: px, y: py, day, climate, region, confirmed, seasonalEye })) {
    const tx = Math.min(WORLD_MAP_TILE_DIM - 1, Math.floor(p.u * WORLD_MAP_TILE_DIM));
    const ty = Math.min(WORLD_MAP_TILE_DIM - 1, Math.floor(p.v * WORLD_MAP_TILE_DIM));
    const base = natureStandsAt(samples, tilemap, locationRect, tx, ty, clear, beach); // AUDIT LANDFORMS II H2
    if (!base || insideRocks(rocks, base.x, base.z)) continue; // NODE-CLEAR
    out.push({
      key: nodeKey({ kind: 'herb', x: px, y: py, day, slot: p.slot }),
      slot: p.slot,
      herb: p.herb,
      tier: p.tier,
      offSeason: p.offSeason,
      local: [base.x, base.y, base.z],
    });
  }
  return out;
}
/** Where the Sickle cuts a plant, a share of its height up its stems; and the stems' half-width, a share of its width. */
export const REAP_AT = Object.freeze({ up: 0.3, across: 0.18 });
/** The Reap frame whose hook is seated round the stems: the rest hook in and draw back from there. */
export const REAP_SEAT = 1;
/** A plant's flat where none has stood yet (archive 254's herbs, at PATCH_SCALE), metres. */
const PLANT_SIZE = Object.freeze({ w: 0.9, h: 0.9 });

/**
 * A patch's plants as the Sickle takes them: each its offset from the act's centre (`lift` over the patch's point) and
 * its index among the patch's flats, `[dx, dy, dz, i]`, the nearest the eye first.
 * @param {any} patch @param {number[]} eye @param {number[]} centre @param {number} [lift]
 */
export function plantsOf(patch, eye, centre, lift = 0.3) {
  const [x0, , z0] = patch.local;
  return patchFlats(patch)
    .map(([x, , z], i) => [x - x0, -lift, z - z0, i])
    .sort(
      (a, b) =>
        Math.hypot(centre[0] + a[0] - eye[0], centre[2] + a[2] - eye[2]) -
        Math.hypot(centre[0] + b[0] - eye[0], centre[2] + b[2] - eye[2]),
    );
}

/** The Sickle's mark on the plant it reaps: up its stems, as wide as they are. */
export function reapMark(a, plant) {
  const mark = a.marks?.[plant];
  const size = a.plantSize ?? PLANT_SIZE;
  const at = mark ? markAt(a.world, mark) : null;
  return at ? { at: [at[0], at[1] + size.h * REAP_AT.up, at[2]], r: size.w * REAP_AT.across } : null;
}

/** A patch's flats: PATCH_FLATS base positions, one at its point and the rest in a ring turned by its slot. */
export function patchFlats(patch) {
  const [x, y, z] = patch.local;
  const out = [[x, y, z]];
  for (let i = 1; i < PATCH_FLATS; i++) {
    const a = patch.slot * 1.3 + (i * 2 * Math.PI) / (PATCH_FLATS - 1);
    const r = PATCH_SPREAD * (i % 2 ? 1 : 0.6);
    out.push([x + Math.cos(a) * r, y, z + Math.sin(a) * r]);
  }
  return out;
}

/**
 * WHAT E DOES AT A PATCH, and the prompt that says it: `{ kind, verb, rest, ready, needsRank? }` - `kind` 'herbs' or 'food'
 * (the choice key's pick, the herbs first while untaken); `ready` false with `rest` naming what is missing, and a rank
 * short the rank it needs (VEIN-NEED). TOOL-USE: `only` - a tool's Use asks `basket`'s harvest alone (the Sickle the
 * herbs, the Basket the food): taken, it says so, never the other harvest's act. CAP-OFF: no day's cap.
 * @param {{ patch: any, taken: (k: string) => boolean, counting: (k: string) => boolean, basket: boolean, rank: number,
 *   sickle: boolean, basketTool: boolean, storesFull: (key: string) => boolean, herbKeyOf: (t: number) => string,
 *   only?: boolean, fullWords?: string }} o
 */
export function patchPlan({
  patch,
  taken,
  counting,
  basket,
  rank,
  sickle,
  basketTool,
  storesFull,
  herbKeyOf,
  only = false,
  fullWords = 'Stores full',
}) {
  // BAG1: `fullWords` the book's
  const herbsLeft = !taken('herbs') && !counting('herbs');
  const foodLeft = !taken('food') && !counting('food');
  let kind = basket ? 'food' : 'herbs';
  if (!only && kind === 'herbs' && !herbsLeft && foodLeft) kind = 'food';
  if (!only && kind === 'food' && !foodLeft && herbsLeft) kind = 'herbs';
  const both = herbsLeft && foodLeft;
  const name = templateByIndex(patch.herb)?.name ?? 'the herb';
  const rankWord = `Herbalism ${rank}`;
  if (!herbsLeft && !foodLeft)
    return {
      kind,
      verb: `${name} - gathered today`,
      rest: counting('herbs') || counting('food') ? 'being counted' : '',
      ready: false,
      both: false,
    };
  // TOOL-USE: the tool's own harvest gone, the other left
  if (!(kind === 'food' ? foodLeft : herbsLeft))
    return {
      kind,
      verb: kind === 'food' ? 'Search with the Basket' : `Pick ${name}`,
      rest: counting(kind) ? 'being counted' : 'gathered today',
      ready: false,
      both,
    };
  if (kind === 'food') {
    if (!basketTool) return { kind, verb: 'Search with the Basket', rest: 'needs a Basket', ready: false, both };
    return { kind, verb: 'Search with the Basket', rest: rankWord, ready: true, both };
  }
  if (!tierOpen(rank, patch.tier))
    return {
      kind,
      verb: `Pick ${name}`,
      rest: `needs Herbalism ${TIER_RANKS[patch.tier - 1]}`,
      ready: false,
      both,
      needsRank: TIER_RANKS[patch.tier - 1],
    };
  if (patch.tier > 1 && !sickle) return { kind, verb: `Pick ${name}`, rest: 'needs a Sickle', ready: false, both };
  const key = herbKeyOf(patch.herb);
  if (key && storesFull(key))
    return { kind, verb: `Pick ${name}`, rest: `${fullWords} - ${materialLabel(key)}`, ready: false, both };
  return { kind, verb: `Pick ${name}`, rest: rankWord, ready: true, both };
}

/** The Sickle in the hand for the steady hand's length (FORAGE0 14.2): DFU's own Tanto, its idle frame. */
export const SICKLE_HAND = Object.freeze({ group: 'Weapons', templateIndex: 114, material: 0, tool: 'sickle' }); // the tanto's, till the Sickle's own frames are in (combat/toolForge.js)

/** Rain wets the herbs: rain or thunder falling on the player (systems/weather/weatherSim.js fallingWeather: the street's
 *  word, never the sim's over a dry spell) spreads a careless foot's harm among the plants (HERB_ACT.wet). */
export const herbsWet = (weather = fallingWeather().word) => weather === 'rain' || weather === 'thunder';

/** The words a harvest's XP line ends with, in the player's language. */
const NOTES = Object.freeze({
  everyFind: () => t('gather.note.everyFind', ' (every find)'),
  unbruised: () => t('gather.note.unbruised', ' (unbruised)'),
  bruised: () => t('gather.note.bruised', ' (bruised underfoot)'),
});

/** How far through its reach the gathering hand closes on a find, the reach's share left (1 as it begins): the find leaves
 *  the ground then. */
export const FIND_TAKEN_AT = 0.66;

/** The picture of the find lying at a Basket's spot: a mushroom, a clutch of eggs or a sprig of berries, by the patch
 *  and the spot. Pure. */
export function findRecordAt(key, spot) {
  let hash = 2166136261;
  for (const letter of `${key}:${spot}`) hash = Math.imul(hash ^ letter.charCodeAt(0), 16777619);
  return FIND_RECORDS[(hash >>> 0) % FIND_RECORDS.length];
}

/**
 * HERBALISM'S KIND in the gathering host (scenes/gatherHost.js): its patches, their pictures, the plan, the act.
 * @param {{ book: any, renderer?: any, getTexture?: ((a: number) => Promise<any>) | null, uploadRecord?: ((a: number, r: number) => void) | null }} deps
 * @returns {import('./gatherHost.js').GatherKind}
 */
export function herbKind({ book, renderer = null, getTexture = null, uploadRecord = null }) {
  /** The finds lying on a patch's ground for the Basket: a batch of pictures per find, its pixel's own, while the search
   *  plays. Each goes as the gathering hand closes on it. */
  function standFinds(a, entry) {
    const state = a.act?.state;
    if (!renderer || !getTexture || !entry || !state?.lying?.length || a.finds) return;
    a.finds = { entry, batches: state.lying.map(() => null), gone: false };
    const centre = a.node.local;
    getTexture(GATHER_ART_ARCHIVE).then(
      (texture) => {
        const finds = a.finds;
        if (!finds || finds.gone || !texture) return;
        state.lying.forEach((spot, i) => {
          const mark = a.marks?.[spot];
          const record = findRecordAt(a.node.key, spot);
          if (!mark || record >= texture.recordCount || state.taken[i]) return;
          uploadRecord?.(GATHER_ART_ARCHIVE, record);
          const kind = record === FIND_RECORDS[0] ? 'mushrooms' : record === FIND_RECORDS[1] ? 'eggs' : 'berries';
          const at = [centre[0] + mark[0], centre[1], centre[2] + mark[2]];
          const b = renderer.createBillboardBatch(GATHER_ART_ARCHIVE, record, { ...GATHER_ART_SIZE[kind] }, [at], {
            dynamic: true,
          });
          b._box = [at[0] - 1, at[1] - 1, at[2] - 1, at[0] + 1, at[1] + 1, at[2] + 1];
          b.noShadow = true;
          entry.batches.push(b);
          finds.batches[i] = b;
        });
      },
      () => {},
    );
  }
  function dropFind(finds, i) {
    const b = finds?.batches?.[i];
    if (!b) return;
    finds.batches[i] = null;
    const k = finds.entry.batches.indexOf(b);
    if (k >= 0) finds.entry.batches.splice(k, 1);
    renderer?.destroyBatch?.(b);
  }
  /** The search's last find, still on the ground as the hand reaches for it once its act has ended, and the reach's
   *  seconds left: a swing no longer stepped (the professions shut mid-reach) still takes it up when they run out. */
  let closing = /** @type {Array<{ finds: any, i: number, act: any, left: number }>} */ ([]);
  const gone = (p) => goneIn(book, p.key, 'herbs') && goneIn(book, p.key, 'food'); // GATHER-SPEED: or being counted
  /** The patch's plan for its herbs (`basket` false) or its food, `only` that harvest (a tool's Use, a menu's row). */
  const planOf = (p, { entity, info, rank }, basket, only) => {
    const plan = patchPlan({
      patch: p,
      taken: (k) => book.taken(p.key, k),
      counting: (k) => book.counting(p.key, k),
      basket,
      only,
      rank: rank('herbalism'),
      sickle: !!foragingToolIn(entity, FT.Sickle),
      basketTool: !!foragingToolIn(entity, FT.Basket),
      storesFull: (key) => storesFullIn(book, key),
      fullWords: fullWordsIn(book),
      herbKeyOf: (h) => herbKey(h, info?.region ?? 0), // STORES-ROOM: every origin, as the service counts
    });
    return { ...plan, harvest: plan.kind, profession: 'herbalism' };
  };
  return {
    id: 'herb',
    professions: Object.freeze(['herbalism']),
    nodesOf({ px, py, day, info, confirmed, specs, entry, near }) {
      if (!HERB_TABLES[info.climate]) return [];
      return standPatches({
        px,
        py,
        day,
        climate: info.climate,
        region: info.region,
        confirmed,
        seasonalEye: specs('herbalism')[100] === 'seasonal-eye',
        samples: entry.samples,
        tilemap: entry.tilemap,
        locationRect: entry.locationRect ?? entry.wodSite ?? null, // AUDIT 29 C8: a WoD site's rect, as nature keeps off it (terrainGen.js)
        rocks: [...(entry.rocks ?? []), ...(near ?? [])], // NODE-CLEAR: and never inside a rock piece; ROCK-NEAR: a neighbour's reaching in too
        verge: entry.verge ?? null, // VERGE1: nor over a road
        beach: entry.beach ?? null, // AUDIT LANDFORMS II H2: the beach line DFU's own blend draws in a town's pixel
      });
    },
    flatsOf(p) {
      const record = templateByIndex(p.herb)?.worldTextureRecord;
      return Number.isInteger(record)
        ? [{ archive: HERB_FLAT_ARCHIVE, record, scale: PATCH_SCALE, centers: patchFlats(p) }]
        : [];
    },
    gone,
    mark: (p) => (gone(p) ? null : PATCH_MARK), // NODE-MARKS: on the compass and lit while either harvest stands
    tools: Object.freeze([FT.Sickle, FT.Basket]), // TOOL-USE
    cuts: true, // the Sickle's plants come down as it reaps (scenes/plantCut.js)
    chips: true, // and each reap throws the cut plant's leaves from where it stood
    chunkOf: (patch, entry = null) => ({
      archive: GATHER_ART_ARCHIVE,
      record: GATHER_ART.herbBits,
      size: GATHER_ART_SIZE.herbBits,
      floor: patch.local[1] - (patch.lift ?? 0.3),
      ground: entry?.samples ? (x, z) => groundAt(entry.samples, x, z) : null,
    }),
    /** Where the look meets the patch's ground, its plants' or its finds' places in the world, and the player's feet. */
    contact(a, eye, dir, feet) {
      const ground = a.world[1] - (a.node.lift ?? 0.3);
      return {
        look: groundPoint(eye, dir, ground, 6),
        places: (a.marks ?? []).map((mark) => markAt(a.world, mark)),
        feet: feet ? [feet[0], feet[1], feet[2]] : null,
      };
    },
    /** The Basket's finds stood on the ground as its search begins, each taken up as the hand closes on it. */
    actFrame(a, _dt, { entry }) {
      if (a.harvest !== 'food') return;
      standFinds(a, entry);
      const state = a.act?.state;
      // a find goes from the ground as the hand closes on it: past the reach's first third
      state?.taken?.forEach((taken, i) => {
        if (taken && (state.reachSpot !== state.lying[i] || a.act.swing < FIND_TAKEN_AT)) dropFind(a.finds, i);
      });
      // and a find a step crushed goes at once
      state?.crushed?.forEach((crushed, i) => {
        if (crushed) dropFind(a.finds, i);
      });
    },
    /** The search let go or done: what is left of its finds taken off the ground. */
    actEnded(a, done) {
      const finds = a.finds;
      if (!finds) return;
      finds.gone = true;
      // a search done on its last find: that one stays till the hand closes on it, as every find before it did
      const state = a.act?.state;
      const reaching =
        done && Number(a.act?.swing) >= FIND_TAKEN_AT ? (state?.lying?.indexOf(state.reachSpot) ?? -1) : -1;
      finds.batches.forEach((_, i) => {
        if (i !== reaching) dropFind(finds, i);
      });
      if (reaching >= 0) closing.push({ finds, i: reaching, act: a.act, left: Number(state?.reach) || 0 });
      a.finds = null;
    },
    /** Every frame: the last find goes as the hand closes on it (its act still stepped till its swing runs out). */
    frame(dt) {
      if (!closing.length) return;
      const step = Math.max(0, Number(dt) || 0);
      closing = closing.filter((close) => {
        close.left -= step;
        if (Number(close.act.swing) >= FIND_TAKEN_AT && close.left > 0) return true;
        dropFind(close.finds, close.i);
        return false;
      });
    },
    where: () => actChecksRefusal(GROUND_WHERE, GROUND_WHERE_WORDS), // SETTLE-SAID
    /** PROF-MENU: the menu's title - the patch's herb. */
    nodeName: (p) => templateByIndex(p.herb)?.name ?? 'Herbs',
    plan(p, { entity, info, rank, tool = null }) {
      // TOOL-USE: the Sickle's Use asks the herbs and the Basket's the food; E (no tool) the herbs first while untaken
      const only = tool === FT.Sickle ? 'herbs' : tool === FT.Basket ? 'food' : null;
      return planOf(p, { entity, info, rank }, only ? only === 'food' : false, !!only);
    },
    /** PROF-MENU (2026-10-01, Mac: "use the same menu the loot menu uses"): THE PATCH'S TWO HARVESTS AS THE MENU'S ROWS -
     *  its herbs and its food (the act choice key's toggle, retired), each its own refusal; gathered whole, its one row. */
    rows(p, ctx) {
      const herbs = planOf(p, ctx, false, true),
        food = planOf(p, ctx, true, true);
      if (!herbs.both && !herbs.ready && !food.ready && herbs.verb === food.verb) return [{ ...herbs, id: 'herbs' }];
      return [
        { ...herbs, id: 'herbs' },
        { ...food, id: 'food' },
      ];
    },
    start(p, plan, { entity, rank, keyLabel = () => 'E', tool: usedTool = null, byPress = false }) {
      const used = usedTool ?? (byPress || null); // PROF-MENU: a click's or a list's press holds the act as a tool's Use does
      const common = plan.harvest === 'herbs' && p.tier === 1;
      const refusal = foragingActRefusal(plan.harvest === 'food' ? FT.Basket : FT.Sickle);
      if (refusal) return { refused: refusal };
      const kind = plan.harvest === 'food' ? 'basket' : common ? 'hand' : 'steady';
      const tool =
        plan.harvest === 'food' ? foragingToolIn(entity, FT.Basket) : common ? null : foragingToolIn(entity, FT.Sickle);
      const r = rank('herbalism');
      return {
        act: createHerbAct({
          kind,
          band: actBand(liveStat(entity, 'intelligence')),
          botanist: book.track('herbalism').specs?.[50] === 'botanist',
          apothecary: book.track('herbalism').specs?.[100] === 'apothecarys-friend', // the service's own rule: never bruised
          master: r >= PROF_RANK_MAX,
          gentle: getPref('gentleActs') === true,
          wet: herbsWet(),
          plants: patchFlats(p).length,
        }),
        harvest: plan.harvest,
        tool,
        profession: 'herbalism',
        label: kind === 'hand' || used ? '' : keyLabel('Interact'), // the key the hint names to reap or search with; a Use holds it itself
        // the Sickle's plants (each reaped in turn), or the Basket's finds on the ground
        marks: (eye, centre) => (plan.harvest === 'food' ? onGround(eye, centre, 0.3) : plantsOf(p, eye, centre)),
        hand: (a) => {
          if (!a.tool) return null;
          if (a.harvest !== 'herbs') return basketHand(a.act?.state, (i) => markAt(a.world, a.marks?.[i]));
          // the Sickle's swing over the plant it reaps, its hook seated round the stems and drawn back
          const state = a.act?.state;
          const swing = Number(a.act?.swing) || 0;
          const target = swing > 0 && state?.reaping >= 0 ? reapMark(a, state.reaping) : null;
          const frame = swing > 0 ? sickleHandFrame(1 - swing, 1) : { state: 'Idle', frame: 0 };
          return {
            ...SICKLE_HAND,
            state: frame.state,
            frame: frame.frame,
            ...(target ? { target, onto: REAP_SEAT } : {}),
          };
        },
        heldByUse: !!used && kind !== 'hand', // a tool's Use holds the act: the Sickle reaps, the hand takes, no key held
        // AUDIT BAG1 B4: the material the herbs are, by the region the harvest names (the service's own key) - the Basket's
        // food is the service's roll, named nowhere
        ...(plan.harvest === 'herbs' ? { material: (info) => herbKey(p.herb, info?.region ?? 0) } : {}),
      };
    },
    cleanNote: (a) => (a.harvest === 'food' ? NOTES.everyFind() : NOTES.unbruised()),
    /** What the act's report says beside the XP: a bruised patch's word too. */
    actNote: (rep) =>
      rep?.bruised ? NOTES.bruised() : rep?.clean ? NOTES.unbruised() : rep?.finds >= 3 ? NOTES.everyFind() : '',
    /** QL11: a harvest the service answered - its herbs or the Basket's food, in the Stores or the bag (the host's one
     *  answer to it: the act's own, or a kept one's through the pump). */
    answered() {
      noteAct('herb-gathered');
    }, // QL11: a plant gathered
    title: () => 'Herbalist',
  };
}
