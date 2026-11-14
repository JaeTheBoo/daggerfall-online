// @ts-check
// THE TEST GROUND IN THE LOCATION HOST (scenes/exterior.js, `?testground`): the module the host wires. It lays the
// course on the place's open ground and stands the player before it, keeps the figures, and opens the panel
// (testGroundPanel.js). Everything it changes it changes through the game's own doors: the equip table, the mount's
// one mode door, the weapon rig's sheathe, the view's toggle and the art switch's pref. Offline only: a link that is
// not a test ground, or an online page, gets a ground that does nothing.
import { readTestGround, courseModel, clearStand, COURSE_TEXTURE, COURSE_BUCKET } from './testGroundCourse.js';
import { createFigures } from './testGroundFigures.js';
import { personArchive } from '../../systems/studioArt/forgePeople.js';
import {
  mintWeapon, mintAmmo, mintArmour, mintGarment, mintTorch, wearItem, bareSlot, wornIn, TG_ARMOUR,
} from './testGroundItems.js';
import { EQUIP_SLOTS, equipTableOf } from '../../systems/equip.js';
import { setLightSource } from '../../systems/lightSource.js';
import { TRANSPORT_MODES, hasHorse } from '../../systems/transport.js';
import { seedTestMount } from '../../systems/testRoom.js';
import { getPref, setPref } from '../../systems/uiPrefs.js';
import { isOnlinePage } from '../../systems/online/onlineLane.js';
import { mwViewTogglePerspective, mwViewThirdPerson, mwViewCanTogglePerspective } from '../../player/mwView.js';

/** A ground that does nothing: what the host wires when the link asks for none. */
const NO_GROUND = Object.freeze({ draw: () => {}, batches: () => [], api: null });
const IDENTITY = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
const ARMOUR_SLOTS = Object.freeze(['Head', 'ChestArmor', 'RightArm', 'LeftArm', 'Gloves', 'LegsArmor', 'Feet']);
/** The game's own switches the test ground turns off while it stands, so nothing speaks over the sprites: survival
 *  (its cold, hunger and thirst, and their messages), the quest herald's cards, and the tutorial's pages. */
export const QUIET_PREFS = Object.freeze({ survival: false, questHerald: false, tutorialPopups: false });

/** Turn the quiet switches off, and give the player's own values back when the page goes. @param {any} [target] */
export function quietWhileHere(target = globalThis) {
  const kept = Object.fromEntries(Object.keys(QUIET_PREFS).map((key) => [key, getPref(key)]));
  for (const [key, value] of Object.entries(QUIET_PREFS)) setPref(key, value);
  target?.addEventListener?.('pagehide', () => { for (const [key, value] of Object.entries(kept)) setPref(key, value); });
  return kept;
}

/**
 * The test ground for `params`, or a ground that does nothing. `draw(renderer)` draws the course among the opaque
 * meshes; `batches(dt, eye)` poses the figures and hands their billboards to the person pass. @param {URLSearchParams} params
 * @param {{ renderer: any, collider: any, getTexture: (archive: number) => Promise<any>, uploadRecord: Function,
 *   uploadRecordFrame: (archive: number, record: number, frame: number) => void, player: any, entity: any, ground: number,
 *   extent: { min: number[], max: number[] }, look: (yaw: number) => void, rig: () => any, setMount: (mode: string) => void,
 *   spawnFoe: (mobileType: number, feet: number[], opts: any) => Promise<any>, doc?: Document }} deps
 */
export function mountTestGround(params, deps) {
  const asked = readTestGround(params);
  if (!asked || isOnlinePage()) return NO_GROUND;
  const { renderer, collider, player, entity } = deps;
  const figures = createFigures(deps);
  /** @type {any} */
  let course = null;
  const ground = deps.ground;
  let stand = [player.pos[0], ground, player.pos[2]];
  if (asked.art != null && (getPref('forgeArt') !== false) !== asked.art) setPref('forgeArt', asked.art);
  quietWhileHere();

  async function layCourse() {
    stand = clearStand((origin, dir, max) => collider.raycast(origin, dir, max), deps.extent, ground) ?? stand;
    const model = courseModel(stand, 0);
    await deps.getTexture(COURSE_TEXTURE.archive);
    deps.uploadRecord(COURSE_TEXTURE.archive, COURSE_TEXTURE.record, { opaque: true });
    collider.addMesh(COURSE_BUCKET, model.positions, model.indices, IDENTITY);
    course = renderer.createMesh(model);
    goToStart();
  }
  function goToStart() {
    player.spawn(stand[0], stand[1], stand[2]);
    deps.look(0);
  }
  const feetAhead = (/** @type {number} */ across, /** @type {number} */ ahead) => [stand[0] + across, stand[1], stand[2] + ahead];

  /** Me as the forge dresses a person: my body, race, face and what I wear now. */
  const myDress = () => ({ gender: entity.gender, race: entity.race, face: entity.faceIndex ?? 0, slots: [...equipTableOf(entity)] });
  const api = {
    asked,
    stand: () => [...stand],
    goToStart,
    /** Hold `template` in `material` in the right hand, with its ammunition in the pack. */
    weapon(/** @type {number} */ template, /** @type {number} */ material) {
      const item = mintWeapon(template, material);
      if (!item) return false;
      const ammo = mintAmmo(template);
      if (ammo) wearItem(entity, ammo);
      return wearItem(entity, item, EQUIP_SLOTS.RightHand);
    },
    /** The left hand: nothing, a shield in an armour set, a lit torch, or a one-handed weapon in a metal. */
    left(/** @type {string} */ kind, /** @type {number} */ template = 0, /** @type {number} */ material = 0) {
      setLightSource(entity, null);
      bareSlot(entity, 'LeftHand');
      if (kind === 'shield') return wearItem(entity, mintArmour(template, material), EQUIP_SLOTS.LeftHand);
      if (kind === 'weapon') return wearItem(entity, mintWeapon(template, material), EQUIP_SLOTS.LeftHand);
      if (kind === 'torch') {
        const torch = mintTorch();
        entity.items.push(torch);
        setLightSource(entity, torch);
        return true;
      }
      return true;
    },
    /** Every armour piece in one set, or none (material null). */
    armour(/** @type {number | null} */ material) {
      for (const slot of ARMOUR_SLOTS) if (wornIn(entity, /** @type {any} */ (slot))?.group === 'Armor') bareSlot(entity, /** @type {any} */ (slot));
      if (material == null) return true;
      return TG_ARMOUR.every((piece) => wearItem(entity, mintArmour(piece.templateIndex, material)));
    },
    /** A garment in a clothing slot, in a cut and a dye; template null takes it off. */
    garment(/** @type {string} */ slot, /** @type {number | null} */ template, variant = 0, dye = 0) {
      if (wornIn(entity, /** @type {any} */ (slot))?.group !== 'Armor') bareSlot(entity, /** @type {any} */ (slot));
      return template == null ? true : wearItem(entity, mintGarment(template, variant, dye));
    },
    /** My body: sex, race (the game's name) and face, each left as it is when not given. */
    body(/** @type {{ gender?: string, race?: string, face?: number }} */ change) {
      if (change.gender) entity.gender = change.gender;
      if (change.race) entity.race = change.race;
      if (change.face != null) entity.faceIndex = change.face;
    },
    /** On a horse or on foot, through the mount's one door. */
    ride(/** @type {boolean} */ on) {
      if (on && !hasHorse(entity.items ?? [])) seedTestMount(entity);
      deps.setMount(on ? TRANSPORT_MODES.Horse : TRANSPORT_MODES.Foot);
      return !!player.riding === on;
    },
    /** The DFO Online art on or off: the forge's switch. */
    art(/** @type {boolean} */ on) { setPref('forgeArt', on); },
    artOn: () => getPref('forgeArt') !== false,
    /** Third person or first. */
    third(/** @type {boolean} */ on) {
      if (mwViewThirdPerson() !== on && mwViewCanTogglePerspective()) mwViewTogglePerspective();
      return mwViewThirdPerson() === on;
    },
    isThird: () => !!mwViewThirdPerson(),
    /** The weapon drawn or put away, through the rig's own sheathe. */
    drawn(/** @type {boolean} */ on) {
      const rig = deps.rig();
      if (rig && !!rig.playerWeapon?.sheathed === on) rig.toggleSheath();
      return !rig?.playerWeapon?.sheathed === on;
    },
    isDrawn: () => !deps.rig()?.playerWeapon?.sheathed,
    /** Wait until my sprite really draws the look I wear now: a picture of its archive put up under the sprite's own
     *  key (`<archive>_<record>-<frame>`, eotbDressed.js), as the body does once the look is whole and shown. A look
     *  whose pictures were up already (one worn a moment ago) answers `cached` once its frames have had time to turn.
     *  Answers `{ ok, seconds, archive, cached }`, or `{ ok: false, why }` for no look or none shown in time. */
    async ready(limit = 150) {
      const began = performance.now();
      const got = personArchive({ ...myDress(), lead: 'R' });
      if (!got) return { ok: false, why: 'The forge has no whole look of this dress, so the sprite shows its skin.' };
      const drawn = new RegExp(`^(${got.archive}|${got.archive + 1})_\\d+-\\d+`);
      const keys = () => [...renderer.textures.keys()].filter((key) => drawn.test(key));
      const before = new Set(keys());
      const seconds = () => (performance.now() - began) / 1000;
      for (;;) {
        if (keys().some((key) => !before.has(key))) return { ok: true, archive: got.archive, seconds: seconds(), cached: false };
        if (before.size && seconds() > 3) return { ok: true, archive: got.archive, seconds: seconds(), cached: true };
        if (seconds() > limit) return { ok: false, archive: got.archive, why: `The sprite did not show look ${got.archive} within ${limit} s.` };
        await new Promise((resolve) => setTimeout(resolve, 400));
      }
    },
    myDress,
    /** Stand a figure `ahead` metres before the start and `across` to the right: a forged foe of a class, or a person
     *  dressed as I am now. */
    addFigure(/** @type {any} */ spec) {
      const person = spec.kind === 'person' ? myDress() : null;
      return figures.add({ ...spec, person, feet: feetAhead(spec.across ?? 0, spec.ahead ?? 3) });
    },
    figures,
    /** A real foe of the location host, which fights as any foe does. */
    fight(/** @type {any} */ spec) {
      const kit = spec.kind === 'person' ? (/** @type {any} */ foe) => {
        for (const item of equipTableOf(entity)) if (item) wearItem(foe, { ...item, equipSlot: undefined });
      } : undefined;
      return deps.spawnFoe(spec.mobileType, feetAhead(spec.across ?? 0, spec.ahead ?? 6), { yaw: Math.PI, gender: spec.gender, placed: true, kit });
    },
  };
  void layCourse()
    .then(() => {
      if (asked.view === 'third') api.third(true);
      return import('./testGroundPanel.js');
    })
    .then(({ mountTestGroundPanel }) => mountTestGroundPanel(api, deps.doc));
  if (params.has('shot')) /** @type {any} */ (globalThis).__testGround = api;   // the probe's door, behind the shot gate as every host's is
  return {
    api,
    draw(/** @type {any} */ target = renderer) {
      if (course) target.drawMesh(course, IDENTITY, null);
    },
    batches(/** @type {number} */ dt, /** @type {number[]} */ eye) {
      figures.frame(dt, eye);
      return figures.batches();
    },
  };
}
