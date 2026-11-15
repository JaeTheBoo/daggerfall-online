// @ts-check
// THE TEST GROUND'S PANEL: the dressing and the figures, over the location host's own play (`?testground`). Each
// control asks the test ground (testGroundHost.js), which changes things through the game's own doors. A developer's
// tool: its words are not the game's.
import { TG_WEAPONS, TG_OFF_HANDS, TG_ARMOUR_SETS, TG_CLOTHING, TG_CLOTHING_SLOTS, TG_DYES, TG_RACES, TG_FACES, faceHair } from './testGroundItems.js';
import { FIGURE_MOVES } from './testGroundFigures.js';
import { MOBILE_TYPES } from '../../characters/mobile/mobileTypes.js';

const CSS = `#test-ground { position: fixed; left: 10px; top: 10px; width: min(330px, calc(100vw - 32px)); max-height: calc(100vh - 20px);
  overflow: auto; background: rgba(14, 16, 19, 0.92); color: #e9e4d9; font: 12px system-ui, sans-serif; padding: 10px;
  border: 1px solid #2b323b; z-index: 30; box-sizing: border-box; }
#test-ground.folded > :not(.head) { display: none; }
#test-ground h2 { font: 600 13px system-ui, sans-serif; margin: 0; } #test-ground h3 { font-size: 12px; margin: 10px 0 4px; color: #c08a3e; }
#test-ground select, #test-ground button, #test-ground input { font: inherit; margin: 2px 2px 2px 0; max-width: 100%; }
#test-ground button { background: #2b323b; color: #e9e4d9; border: 1px solid #4a5560; border-radius: 3px; padding: 2px 8px; cursor: pointer; }
#test-ground button:hover { background: #3a4450; }
#test-ground input[type=number] { width: 4.5em; } #test-ground .row { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; }
#test-ground .head { display: flex; justify-content: space-between; align-items: center; }
#test-ground .say { color: #9aa3ad; min-height: 1.2em; } #test-ground ul { margin: 0; padding-left: 16px; }`;

/** The class foes the forge draws, by their game names. */
const FOE_CLASSES = Object.entries(MOBILE_TYPES).filter(([, type]) => type >= 128 && type <= 146);

/**
 * Mount the panel once, over the page.
 * @param {any} ground testGroundHost.js's api @param {Document} [doc]
 */
export function mountTestGroundPanel(ground, doc = document) {
  const make = (/** @type {string} */ tag, attrs = {}, /** @type {any[]} */ ...kids) => {
    const node = doc.createElement(tag);
    Object.assign(node, attrs);
    for (const kid of kids) node.append(kid);
    return node;
  };
  const choose = (/** @type {Array<Array<string | number>>} */ options, value = options[0]?.[0]) => {
    const select = /** @type {HTMLSelectElement} */ (make('select'));
    for (const [key, label] of options) select.append(make('option', { value: String(key), textContent: String(label) }));
    select.value = String(value);
    return select;
  };
  const button = (/** @type {string} */ text, /** @type {() => any} */ act) => make('button', { type: 'button', textContent: text, onclick: act });
  const row = (/** @type {any[]} */ ...kids) => make('div', { className: 'row' }, ...kids);
  const say = make('div', { className: 'say' });
  const tell = (/** @type {string} */ text) => { say.textContent = text; };
  /** Say what was done, then when the look is drawn: a look is composed whole before the sprite shows it. */
  const dressed = (/** @type {string} */ text) => {
    tell(`${text}. Composing the look...`);
    void ground.ready().then((/** @type {{ ok: boolean, why?: string }} */ result) => {
      if (say.textContent?.startsWith(text)) tell(result.ok ? `${text}. Look ready.` : `${text}. ${result.why}`);
    });
  };
  const panel = make('div', { id: 'test-ground' });
  for (const kind of ['keydown', 'keyup', 'mousedown', 'pointerdown', 'wheel']) panel.addEventListener(kind, (event) => event.stopPropagation());

  // me: body, race and face
  const me = ground.myDress();
  const sex = choose([['male', 'Male'], ['female', 'Female']], me.gender === 'female' ? 'female' : 'male');
  const race = choose(TG_RACES.map((one) => [one.name, one.name]), TG_RACES.find((one) => one.name === me.race)?.name ?? TG_RACES[0].name);
  const face = choose([]);
  const faces = () => {
    const forge = TG_RACES.find((one) => one.name === race.value)?.forge ?? 'breton';
    const was = face.value || String(me.face ?? 0);
    face.replaceChildren(...Array.from({ length: TG_FACES }, (_, i) => make('option', { value: String(i), textContent: `${i}: ${faceHair(sex.value, forge, i)}` })));
    face.value = was;
  };
  faces();
  const body = () => {
    faces();
    ground.body({ gender: sex.value, race: race.value, face: Number(face.value) });
    clothes();
    dressed(`${sex.value} ${race.value}, face ${face.value}`);
  };
  for (const select of [sex, race, face]) select.addEventListener('change', body);

  // right hand
  const weapon = choose(TG_WEAPONS.map((one) => [one.templateIndex, one.name]), 120);
  const metal = choose([]);
  const metals = () => {
    const was = metal.value;
    const list = TG_WEAPONS.find((one) => one.templateIndex === Number(weapon.value))?.materials ?? [];
    metal.replaceChildren(...list.map((one) => make('option', { value: String(one.material), textContent: one.name })));
    if (list.some((one) => String(one.material) === was)) metal.value = was;
  };
  metals();
  weapon.addEventListener('change', metals);
  const holdRight = () => (ground.weapon(Number(weapon.value), Number(metal.value)) ? dressed(`Holding ${weapon.selectedOptions[0].textContent}`) : tell('That will not go in the right hand.'));

  // left hand
  const left = choose([['none', 'Nothing'], ...TG_OFF_HANDS.map((one) => [`${one.kind}:${one.templateIndex}`, one.name])]);
  const leftSet = choose(TG_ARMOUR_SETS.map((one) => [one.material, one.name]), 0x0201);
  const holdLeft = () => {
    const [kind, template] = left.value.split(':');
    const material = kind === 'weapon' ? Number(metal.value) : Number(leftSet.value);
    if (ground.left(kind, Number(template ?? 0), material)) dressed(`Left hand: ${left.selectedOptions[0].textContent}`);
    else tell('That will not go in the left hand.');
  };

  // armour and clothes
  const armour = choose([['none', 'No armour'], ...TG_ARMOUR_SETS.map((one) => [one.material, one.name])], 'none');
  const wearArmour = () => (ground.armour(armour.value === 'none' ? null : Number(armour.value)) ? dressed(`Armour: ${armour.selectedOptions[0].textContent}`) : tell('Some armour would not go on.'));
  const clothRows = make('div');
  /** @type {Record<string, { garment: HTMLSelectElement, cut: HTMLInputElement, dye: HTMLSelectElement }>} */
  let cloth = {};
  function clothes() {
    cloth = {};
    clothRows.replaceChildren(...TG_CLOTHING_SLOTS.map((slot) => {
      const list = TG_CLOTHING[sex.value === 'female' ? 'female' : 'male'][slot] ?? [];
      const garment = choose([['none', `No ${slot}`], ...list.map((one) => [one.templateIndex, one.name])], 'none');
      const cut = /** @type {HTMLInputElement} */ (make('input', { type: 'number', min: '0', value: '0', title: 'cut' }));
      const dye = choose(TG_DYES.map((one) => [one.value, one.name]));
      cloth[slot] = { garment, cut, dye };
      return row(garment, cut, dye);
    }));
  }
  clothes();
  const wearClothes = () => {
    for (const [slot, pick] of Object.entries(cloth)) {
      const template = pick.garment.value === 'none' ? null : Number(pick.garment.value);
      const cuts = TG_CLOTHING[sex.value === 'female' ? 'female' : 'male'][slot]?.find((one) => one.templateIndex === template)?.variants ?? 1;
      ground.garment(slot, template, Math.min(Number(pick.cut.value) || 0, cuts - 1), Number(pick.dye.value));
    }
    dressed('Clothes worn');
  };

  // the switches
  const switchButton = (/** @type {string} */ on, /** @type {string} */ off, /** @type {() => boolean} */ now, /** @type {(on: boolean) => any} */ set) => {
    const node = button('', () => { set(!now()); label(); });
    const label = () => { node.textContent = now() ? on : off; };
    label();
    return node;
  };
  let riding = false;
  const switches = row(
    switchButton('Third person', 'First person', ground.isThird, ground.third),
    switchButton('Weapon drawn', 'Weapon sheathed', ground.isDrawn, ground.drawn),
    switchButton('Daggerfall Online art on', 'Daggerfall Online art off', ground.artOn, ground.art),
    switchButton('On a horse', 'On foot', () => riding, (on) => { riding = on && ground.ride(on); if (!on) ground.ride(false); }),
    button('Back to the start', ground.goToStart),
  );

  // figures
  const kind = choose([['foe', 'A forged foe'], ['person', 'A person dressed as me']]);
  const foeClass = choose(FOE_CLASSES.map(([name, type]) => [type, name]), 144);
  const foeSex = choose([['male', 'Male'], ['female', 'Female']]);
  const move = choose(FIGURE_MOVES.map((one) => [one, one]), 'breathe');
  const facing = /** @type {HTMLInputElement} */ (make('input', { type: 'number', value: '180', step: '45', title: 'facing, degrees' }));
  const turn = /** @type {HTMLInputElement} */ (make('input', { type: 'number', value: '0', step: '15', title: 'turn, degrees a second' }));
  const list = make('ul');
  let placed = 0;
  const spec = () => ({ kind: kind.value, mobileType: Number(foeClass.value), gender: kind.value === 'foe' ? foeSex.value : ground.myDress().gender,
    move: move.value, yaw: Number(facing.value) || 0, turn: Number(turn.value) || 0, across: -6 + (placed % 5) * 3, ahead: 2 + Math.floor(placed / 5) * 3 });
  const drawList = () => {
    list.replaceChildren(...ground.figures.list().map((/** @type {any} */ figure) => {
      const moves = choose(figure.moves.map((/** @type {string} */ one) => [one, one]), figure.move);
      moves.addEventListener('change', () => ground.figures.set(figure.id, { move: moves.value }));
      const spin = /** @type {HTMLInputElement} */ (make('input', { type: 'number', value: String(figure.turn), step: '15', title: 'turn, degrees a second' }));
      spin.addEventListener('change', () => ground.figures.set(figure.id, { turn: Number(spin.value) || 0 }));
      const away = button('Remove', () => { ground.figures.remove(figure.id); drawList(); });
      return make('li', {}, `${figure.kind === 'foe' ? 'foe' : 'person'} ${figure.id} `, moves, spin, away);
    }));
  };
  const addFigure = async () => {
    const got = await ground.addFigure(spec());
    if (!got) return tell('The forge has no look of that, or its art is off.');
    placed++;
    drawList();
    const draws = ground.figures.list().find((/** @type {any} */ figure) => figure.id === got.id)?.moves.includes(move.value);
    tell(`Figure ${got.id}: ${move.value}${draws ? '.' : ' is not drawn for it. Pick another move.'}`);
  };
  const fight = async () => {
    const foe = await ground.fight(spec());
    tell(foe ? 'A foe stands to fight you.' : 'No foe could stand there.');
  };

  const folded = button('Hide', () => {
    panel.classList.toggle('folded');
    folded.textContent = panel.classList.contains('folded') ? 'Show' : 'Hide';
  });
  panel.append(
    make('div', { className: 'head' }, make('h2', { textContent: 'Test ground' }), folded),
    make('div', { className: 'say', textContent: 'Esc frees the mouse. Click the world to look again.' }),
    make('h3', { textContent: 'Me' }), row(sex, race, face),
    make('h3', { textContent: 'Right hand' }), row(weapon, metal, button('Hold', holdRight)),
    make('h3', { textContent: 'Left hand' }), row(left, leftSet, button('Hold', holdLeft)),
    make('h3', { textContent: 'Armour' }), row(armour, button('Wear', wearArmour)),
    make('h3', { textContent: 'Clothes' }), clothRows, row(button('Wear clothes', wearClothes)),
    make('h3', { textContent: 'Switches' }), switches,
    make('h3', { textContent: 'Figures' }), row(kind, foeClass, foeSex), row(move, facing, turn),
    row(button('Add figure', addFigure), button('Fight me', fight), button('Clear', () => { ground.figures.clear(); placed = 0; drawList(); })),
    list, say,
  );
  doc.head.append(make('style', { textContent: CSS }));
  doc.body.append(panel);
  return { panel, drawList };
}
