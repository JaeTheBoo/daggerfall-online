// @ts-check
// The grinding of a piece's gems. Each gem starts as a rough stone, and the crafter grinds it to the shape of a cut gem
// on the wheel, one facet at a time. A press lowers the stone to the wheel, and letting go lifts it. The edge being ground
// must stand in the light at that moment: a little high or low, and the facet is spoiled.
//
// This holds the stones, the wheel and the judging, and draws nothing: ui/professions/gemCraft/grindStage.js draws it, and
// net/recipeLaw.js grindStone says how hard each stone is. The player's page runs it, so what it reports moves a craft by
// one quality step at most.

const FULL_TURN = 2 * Math.PI;
/** The drawing's y axis points down, so a quarter turn faces the wheel. */
const DOWN = Math.PI / 2;

/** How far a finished gem's edges lie from its middle, in units of the drawing. */
export const EDGE_FROM_MIDDLE = 42;
/** How far past the light a stone may sink before the wheel lets it go. */
const OVERRUN = 3;
/** The least a stone hangs above the wheel, and the shortest press a facet can take. */
const HOVER = 6;
const SHORTEST_PRESS_S = 0.38;
/** How far above the wheel a new stone comes from, and how far a finished one rises. */
const ARRIVE_FROM = 150;
const SHOWN_RISE = 26;
/** How long each phase takes. */
const ARRIVE_S = 0.35;
const TURN_S = 0.24;
const SHOWN_S = 0.55;
/** How long the line stays that shows where a spoiled facet was let go. */
export const MISS_MARK_S = 0.5;
/** The most a press or a frame counts for, so a page that stalls grinds no stone away. */
const LONGEST_STEP_S = 0.1;
/** The corners of a rough stone, and how uneven its outline is. */
const ROUGH_CORNERS = 26;
const ROUGH_JITTER = 3;

/** @typedef {[number, number]} Point */
/** @typedef {'clean'|'early'|'deep'} Verdict */
/** One rough stone: its gem's kind, and how hard it is (net/recipeLaw.js grindStone).
 *  @typedef {{ kind: string, facets: number, speed: number, light: number, spare: [number, number] }} RoughStone */
/** What the act tells as it goes: a new stone at the wheel, a facet done, the wheel biting or not, and the end.
 *  @typedef {{ stone?: (index: number) => void, facet?: (done: { stone: number, verdict: Verdict }) => void,
 *    grinding?: (isGrinding: boolean) => void, end?: () => void }} GrindTell */

/** An eased share, slow at both ends. @param {number} share 0 to 1 */
const ease = (share) => share * share * (3 - 2 * share);

/** How far a shape reaches from its middle in a direction. @param {readonly Point[]} corners @param {number} angle */
const reachOf = (corners, angle) => Math.max(...corners.map(([x, y]) => x * Math.cos(angle) + y * Math.sin(angle)));

/** The direction, in the stone's own terms, that faces the wheel when it is turned. @param {number} turn */
const facingWheel = (turn) => DOWN - turn;

/** The direction each facet faces; the first faces the wheel. @param {number} facets */
export const facetAngles = (facets) =>
  Array.from({ length: facets }, (_, index) => DOWN + (index * FULL_TURN) / facets);

/** A finished gem's corners, `share` of the way out from its middle. @param {number} facets @param {number} [share] @returns {Point[]} */
export function cutCorners(facets, share = 1) {
  const radius = (share * EDGE_FROM_MIDDLE) / Math.cos(Math.PI / facets);
  return facetAngles(facets).map((angle) => {
    const corner = angle + Math.PI / facets;
    return [radius * Math.cos(corner), radius * Math.sin(corner)];
  });
}

/** A shape with everything past `depth` in a direction ground away. @param {readonly Point[]} corners @param {number} angle @param {number} depth @returns {Point[]} */
function groundAt(corners, angle, depth) {
  const past = corners.map(([x, y]) => x * Math.cos(angle) + y * Math.sin(angle) - depth);
  return corners.flatMap((corner, index) => {
    const next = (index + 1) % corners.length;
    /** @type {Point[]} */
    const kept = past[index] <= 0 ? [corner] : [];
    if (past[index] <= 0 === past[next] <= 0) return kept;
    const share = past[index] / (past[index] - past[next]);
    const [x, y] = corner;
    return [...kept, /** @type {Point} */ ([x + (corners[next][0] - x) * share, y + (corners[next][1] - y) * share])];
  });
}

/** A rough stone that holds the finished gem, with more to grind on some sides than on others. @param {RoughStone} stone @param {() => number} random @returns {Point[]} */
function roughCorners({ facets, spare }, random) {
  const waves = [1, 2, 3].map((times) => ({ times, shift: random() * FULL_TURN }));
  const between = FULL_TURN / facets;
  return Array.from({ length: ROUGH_CORNERS }, (_, index) => {
    const angle = (index * FULL_TURN) / ROUGH_CORNERS;
    const wave = waves.reduce((sum, { times, shift }) => sum + Math.sin(times * angle + shift), 0) / waves.length;
    const extra = spare[0] + (spare[1] - spare[0]) * (0.5 + 0.5 * wave) + ROUGH_JITTER * (random() - 0.5);
    const toCorner = ((((angle - DOWN) % between) + between) % between) - between / 2;
    const inside = EDGE_FROM_MIDDLE / Math.cos(between / 2 - Math.abs(toCorner));
    const radius = Math.max(inside + ROUGH_JITTER, EDGE_FROM_MIDDLE + extra);
    return [radius * Math.cos(angle), radius * Math.sin(angle)];
  });
}

/**
 * The act: one stone after another, to be ticked every frame and pressed.
 * @param {{ stones: readonly RoughStone[], tell?: GrindTell, random?: () => number }} setup
 */
export function createGrindAct({ stones, tell = {}, random = Math.random }) {
  const state = {
    kind: 'grind',
    /** Each finished stone's facets. @type {Verdict[][]} */
    finished: [],
    /** The stone at the wheel: its shape now, how far it is turned, and its facets so far. */
    stone: {
      ...stones[0],
      index: 0,
      corners: /** @type {Point[]} */ ([]),
      verdicts: /** @type {Verdict[]} */ ([]),
      turn: 0,
      turnFrom: 0,
      turnTo: 0,
      hover: 0,
    },
    phase: /** @type {'arrive'|'ready'|'press'|'turn'|'shown'} */ ('arrive'),
    /** How far the phase has come, 0 to 1, and how far a press has lowered the stone. */
    share: 0,
    sunk: 0,
    isHeld: false,
    isGrinding: false,
    /** Where a spoiled facet was let go, above the light's middle, and how long its line still shows. */
    mark: /** @type {{ above: number, leftS: number }|null} */ (null),
    done: false,
    cancelled: false,
  };

  /** How high the stone hangs before a press: enough that no facet is done in a blink. @param {number} turn */
  function hoverAt(turn) {
    const spare = reachOf(state.stone.corners, facingWheel(turn)) - EDGE_FROM_MIDDLE;
    return Math.max(HOVER, SHORTEST_PRESS_S * state.stone.speed - spare);
  }

  /** How far the stone's middle is above the wheel now. */
  function height() {
    const { stone, phase, share, sunk } = state;
    const reach = reachOf(stone.corners, facingWheel(stone.turn));
    if (phase === 'turn') return reach + hoverAt(stone.turnTo) * ease(share);
    if (phase === 'arrive') return reach + stone.hover + ARRIVE_FROM * (1 - ease(share));
    if (phase === 'shown') return reach + SHOWN_RISE * ease(Math.min(1, share * 1.6));
    return reach + stone.hover - sunk;
  }

  /** The stone touches the wheel: a press that never reached it is no facet. */
  const touches = () => height() < reachOf(state.stone.corners, facingWheel(state.stone.turn));

  /** The next rough stone comes to the wheel. */
  function nextStone() {
    const index = state.finished.length;
    const stone = stones[index];
    state.stone = {
      ...stone,
      index,
      corners: roughCorners(stone, random),
      verdicts: [],
      turn: 0,
      turnFrom: 0,
      turnTo: 0,
      hover: 0,
    };
    state.stone.hover = hoverAt(0);
    Object.assign(state, { phase: 'arrive', share: 0, sunk: 0 });
    tell.stone?.(index);
  }

  /** The facet is done: ground to where the stone stood, and the stone turns to the next. */
  function endFacet() {
    const { stone } = state;
    const stood = height();
    const above = stood - EDGE_FROM_MIDDLE;
    const verdict = Math.abs(above) <= stone.light / 2 ? 'clean' : above > 0 ? 'early' : 'deep';
    stone.corners = groundAt(stone.corners, facingWheel(stone.turnTo), verdict === 'clean' ? EDGE_FROM_MIDDLE : stood);
    stone.verdicts.push(verdict);
    const isLast = stone.verdicts.length === stone.facets;
    if (!isLast) {
      stone.turnFrom = stone.turn;
      stone.turnTo = -(stone.verdicts.length * FULL_TURN) / stone.facets;
    }
    state.mark = verdict === 'clean' ? null : { above, leftS: MISS_MARK_S };
    Object.assign(state, { phase: isLast ? 'shown' : 'turn', share: 0, sunk: 0, isHeld: false });
    tell.facet?.({ stone: stone.index, verdict });
  }

  /** The finished stone goes to its socket, and the next comes or the act ends. */
  function putAway() {
    state.finished.push(state.stone.verdicts);
    if (state.finished.length < stones.length) nextStone();
    else state.done = true;
  }

  /** The phase moved on by a share of its time. @param {number} share @param {() => void} after what follows it */
  function moveOn(share, after) {
    state.share = Math.min(1, state.share + share);
    if (state.share === 1) after();
  }

  /** What time does in each phase. @type {Record<string, (seconds: number) => void>} */
  const phases = {
    arrive: (seconds) => moveOn(seconds / ARRIVE_S, () => (state.phase = 'ready')),
    turn: (seconds) => {
      const { stone } = state;
      moveOn(seconds / TURN_S, () => {
        stone.hover = hoverAt(stone.turnTo);
        state.phase = 'ready';
      });
      stone.turn = stone.turnFrom + (stone.turnTo - stone.turnFrom) * ease(state.share);
    },
    ready: () => {
      if (state.isHeld) Object.assign(state, { phase: 'press', sunk: 0 });
    },
    press: (seconds) => {
      state.sunk += state.stone.speed * seconds;
      if (height() < EDGE_FROM_MIDDLE - state.stone.light / 2 - OVERRUN) endFacet();
    },
    shown: (seconds) => moveOn(seconds / SHOWN_S, putAway),
  };

  /** Tells the wheel's bite when it changes. */
  function tellGrinding() {
    const isGrinding = !state.done && state.phase === 'press' && touches();
    if (isGrinding !== state.isGrinding) tell.grinding?.(isGrinding);
    state.isGrinding = isGrinding;
  }

  nextStone();
  return {
    state,
    /** How far the edge being ground is above the middle of the light. */
    get above() {
      return height() - EDGE_FROM_MIDDLE;
    },
    get height() {
      return height();
    },
    /** Moves the act on. @param {number} seconds since the last frame */
    tick(seconds) {
      if (state.done || !(seconds > 0)) return;
      const step = Math.min(LONGEST_STEP_S, seconds);
      phases[state.phase](step);
      if (state.mark) state.mark = state.mark.leftS > step ? { ...state.mark, leftS: state.mark.leftS - step } : null;
      tellGrinding();
      if (state.done) tell.end?.();
    },
    /** The stone is held to the wheel. A press while it still turns counts from when it is ready. */
    press() {
      if (!state.done) state.isHeld = true;
    },
    /** The stone is let go, and its facet judged where it stood. @param {number} [lead] seconds since the last frame */
    release(lead = 0) {
      state.isHeld = false;
      if (state.done || state.phase !== 'press') return;
      state.sunk += state.stone.speed * Math.max(0, Math.min(LONGEST_STEP_S, Number(lead) || 0));
      if (touches()) endFacet();
      else Object.assign(state, { phase: 'ready', sunk: 0 });
      tellGrinding();
    },
    /** The stone is lifted and nothing is judged: the page lost the player's hand. */
    lift() {
      state.isHeld = false;
      if (state.phase === 'press') Object.assign(state, { phase: 'ready', sunk: 0 });
      tellGrinding();
    },
    /** The stones are set down unfinished. */
    cancel() {
      state.done = true;
      state.cancelled = true;
      tellGrinding();
    },
    /** What the act came to: how many facets were ground, how many were spoiled, and whether every one is smooth. */
    report() {
      const verdicts = state.finished.flat();
      const missed = verdicts.filter((verdict) => verdict !== 'clean').length;
      return { facets: verdicts.length, missed, clean: !state.cancelled && state.done && missed === 0 };
    },
  };
}
