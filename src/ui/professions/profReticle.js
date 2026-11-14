// @ts-check
// THE ACT ON THE CROSSHAIR: no box, no title - each act's work drawn about the reticle (ui/worldPlaque.js
// reticleAnchor: its middle and the lens's focal length, so an angle off the look stands `focal * tan(angle)` from it).
// The tools work on the world itself, so the marks only say what the hands are doing: the count's pips and a flash as
// each blow lands, the aim's ring lit on the cut or the crack (chop, mine); the kneel's arc; the plants as pips, turned
// by a bruise (the Sickle); the finds as pips and a mark on the one looked at (the Basket); the knife's line and its
// place along it; the cast's arc, the float, the bite's ring, and in the fight the catch zone, the fish with its
// strength and the line's strain. One line of hint under them fades once it has stood HINT_MS. Built once an act, moved
// every frame.
import { BASKET_SPOTS } from '../../systems/herbAct.js';
import { FISH_ACT, throwM } from '../../net/professionLaw.js';
import { t } from '../../systems/textManager.js'; // L10N4: the hint under the crosshair in the player's language

const NS = 'http://www.w3.org/2000/svg';
const clamp01 = (v) => Math.max(0, Math.min(1, Number(v) || 0));
const pc = (v) => `${Math.round(clamp01(v) * 1000) / 10}%`;
const r1 = (v) => Math.round(v * 10) / 10;

/** How long a flash (a blow, a chop, a find, a slip) stands, ms. */
export const BURST_MS = 420;
/** How long the hint stands unchanged before it fades, ms. */
export const HINT_MS = 2500;
/** The lens's focal length in CSS pixels when the host gives none (a 70 degree view over 700 pixels). */
export const FOCAL_FALLBACK = 500;
/** The aim's ring round the crosshair, CSS pixels at HUD scale 1: lit while a blow now would land in the cut. */
export const NOTCH_PX = 12;
/** The fight's water about the crosshair: how far from it the fish is drawn at most, CSS pixels. The catch zone and the
 *  fish are drawn on one scale - the lens's, shrunk alike when the zone would pass ZONE_SHARE of it - so the fish shows
 *  in the zone exactly when the act counts it on the fish. */
export const WATER_PX = 130;
export const ZONE_SHARE = 0.8;
/** The hold's arc round the crosshair, CSS pixels at HUD scale 1. */
export const ARC_PX = 17;
/** The Basket's spots spread about the crosshair, CSS pixels at HUD scale 1 (BASKET_SPOTS' unit square), its middle
 *  lifted `BASKET_SPREAD[2]` so the lowest glint stands clear of the pips under the crosshair. */
export const BASKET_SPREAD = Object.freeze([110, 60, 10]);

/**
 * Where an angle off the look stands from the crosshair, CSS pixels - `[x right, y down]`: a point `p` (`[yaw, pitch]`,
 * degrees, on the node's face) against the crosshair's `aim` on it, through the lens's `focal`. Pure.
 * @param {readonly number[]} p @param {{ yaw: number, pitch: number }|null} aim @param {number} focal
 */
export function offsetOf(p, aim, focal) {
  const rad = Math.PI / 180;
  const dy = (p[0] - (aim?.yaw ?? 0)) * rad,
    dp = (p[1] - (aim?.pitch ?? 0)) * rad;
  const lim = 1.4; // past 80 degrees off the look a mark is off the screen anyway
  return [focal * Math.tan(Math.max(-lim, Math.min(lim, dy))), -focal * Math.tan(Math.max(-lim, Math.min(lim, dp)))];
}
/** An angle's reach on the screen, CSS pixels: a radius of `deg` round the crosshair. */
export const reachPx = (deg, focal) => focal * Math.tan((Math.max(0, Number(deg) || 0) * Math.PI) / 180);
/** The hold's key where the host names none, as a hint says it. */
const useKey = () => t('prof.reticle.useKey', 'the use key');

function kit(doc) {
  const div = (cls, parent = null) => {
    const n = doc.createElement('div');
    n.className = cls;
    parent?.append(n);
    return n;
  };
  /** An SVG element - its class by attribute (an SVG element's className is not a string). */
  const svg = (tag, attrs = {}, parent = null) => {
    const n = typeof doc.createElementNS === 'function' ? doc.createElementNS(NS, tag) : doc.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    parent?.append(n);
    return n;
  };
  return { div, svg };
}
/** An SVG element's class, set whole. */
const setSvgClass = (n, c) => {
  if (n.getAttribute?.('class') !== c) n.setAttribute('class', c);
};
/** A node's class, set whole only when it changes (a write a frame is a style recalculation a frame). */
const setClass = (n, c) => {
  if (n.className !== c) n.className = c;
};
const show = (n, on) => {
  const d = on ? '' : 'none';
  if (n.style.display !== d) n.style.display = d;
};
/** A mark at a screen offset from the crosshair, CSS pixels. */
/** @param {any} n @param {readonly number[]} at */
const place = (n, at) => {
  const l = `${r1(at[0])}px`,
    t = `${r1(at[1])}px`;
  if (n.style.left !== l) n.style.left = l;
  if (n.style.top !== t) n.style.top = t;
};
/** A mark at an offset in HUD-scaled pixels. */
const placeScaled = (n, x, y) => {
  n.style.left = `calc(${r1(x)}px * var(--hud-scale, 1))`;
  n.style.top = `calc(${r1(y)}px * var(--hud-scale, 1))`;
};

/** The pips of a count under the crosshair: `on` of `n` lit (the strikes, the chops). */
function pips(k, parent, n) {
  const row = k.div('prof-pips', parent);
  const each = Array.from({ length: Math.max(1, n) }, () => k.div('prof-pip', row));
  return (on) => each.forEach((p, i) => setClass(p, i < on ? 'prof-pip on' : 'prof-pip'));
}
/** A flash at a place: restarted by alternating its animation's name, never by a rebuild. */
function burst(k, parent, base) {
  const n = k.div(base, parent);
  let flip = false,
    until = 0;
  return {
    el: n,
    /** @param {number[]|null} at an offset in CSS pixels, or null where it was placed already */
    fire(at = [0, 0], tone = '') {
      flip = !flip;
      if (at) place(n, at);
      setClass(n, `${base} on ${flip ? 'a' : 'b'}${tone ? ` ${tone}` : ''}`);
      until = Date.now() + BURST_MS;
    },
    frame() {
      if (until && Date.now() > until) {
        until = 0;
        setClass(n, base);
      }
    },
  };
}
/** An arc round the crosshair, `r` HUD pixels: `set(share)` fills it from the top, clockwise. */
function arc(k, parent, cls, r = ARC_PX) {
  const box = r + 4;
  const s = k.svg(
    'svg',
    { class: `prof-arc ${cls}`, viewBox: `${-box} ${-box} ${2 * box} ${2 * box}`, 'aria-hidden': 'true' },
    parent,
  );
  s.style.width = `calc(${2 * box}px * var(--hud-scale, 1))`;
  k.svg('circle', { class: 'arc-track', cx: 0, cy: 0, r }, s);
  const fill = k.svg(
    'circle',
    { class: 'arc-fill', cx: 0, cy: 0, r, pathLength: 100, 'stroke-dasharray': '0 100', transform: 'rotate(-90)' },
    s,
  );
  let last = '';
  return {
    el: s,
    set(share) {
      const d = `${Math.round(clamp01(share) * 1000) / 10} 100`;
      if (d !== last) {
        last = d;
        fill.setAttribute('stroke-dasharray', d);
      }
    },
    fill,
  };
}

// ─── THE MARKS ───────────────────────────────────────────────────────

/** A tool's blows on the wood or the rock: the count's pips, a flash at the crosshair for each blow (gold in the cut or
 *  the crack, dim at the air), and a ring that lights while a blow now would land in the cut. */
function blowMarks(k, rc, under, act) {
  const ring = k.div('prof-aimring', rc);
  const flash = burst(k, rc, 'prof-burst prof-strike');
  let setPips = pips(k, under, act.state.need),
    need = act.state.need,
    seen = 0;
  const swung = (st) => (st.kind === 'chop' ? st.chops : st.strikes) + (st.misses ?? 0);
  return {
    update(a, st) {
      if (st.need !== need) {
        need = st.need;
        under.replaceChildren();
        setPips = pips(k, under, need);
      }
      setClass(ring, a.inBand ? 'prof-aimring on' : st.contact?.on ? 'prof-aimring wood' : 'prof-aimring');
      setPips(Math.min(st.points, st.need));
      const n = st.landed ?? swung(st); // as the blow lands, with its sound and its chips - never on the press
      if (n > seen) {
        seen = n;
        flash.fire([0, 0], st.last === 'clean' || st.last === 'glint' ? 'gold' : st.last === 'miss' ? 'dim' : '');
      }
      flash.frame();
    },
    hint: (st, label) => {
      const astray = st.last === 'miss' && !st.contact?.on; // said while the look is still off the work
      if (st.kind === 'chop') {
        if (astray) return t('prof.reticle.chop.miss', 'aim the axe at the trunk');
        if (st.creaked) return t('prof.reticle.chop.creaks', 'it creaks - keep chopping');
        if (st.gentle) return label || t('prof.reticle.chop.chop', 'click to chop');
        return st.notch
          ? t('prof.reticle.chop.cut', 'chop into the same cut for a clean fell')
          : label || t('prof.reticle.chop.start', 'click to chop where you aim');
      }
      if (astray) return t('prof.reticle.mine.miss', 'aim the pick at the rock');
      if (st.gentle) return label || t('prof.reticle.mine.strike', 'click to strike');
      return st.strikes > 0
        ? t('prof.reticle.mine.crack', 'strike the crack to split the rock')
        : label || t('prof.reticle.mine.heart', 'strike the heart of the rock');
    },
  };
}

/** The hold, an arc round the crosshair - the kneel's, and Gentle acts' knife. */
function holdMarks(k, rc) {
  const hold = arc(k, rc, 'prof-hold');
  return {
    update(a) {
      hold.set(a.progress);
    },
    hint: (st, label, byUse) =>
      st.kind === 'trace'
        ? byUse
          ? t('prof.reticle.hold.skinning', 'skinning...')
          : t('prof.reticle.hold.hold', 'hold {key}', { key: label || useKey() })
        : label || t('prof.reticle.hold.kneeling', 'kneeling...'),
  };
}

/** The Sickle's reap: the patch's plants as pips, each lit as it is reaped; a bruise turns them. */
function reapMarks(k, rc, under, act) {
  const setPips = pips(k, under, act.state.plants);
  const flash = burst(k, rc, 'prof-burst prof-strike');
  let seen = 0;
  return {
    update(a, st) {
      setPips(st.reaped.length);
      if (st.reaped.length > seen) {
        seen = st.reaped.length;
        flash.fire([0, 0], st.bruised ? '' : 'gold');
      }
      flash.frame();
    },
    hint: (st, label, byUse) =>
      st.bruised
        ? t('prof.reticle.reap.bruised', 'bruised underfoot. Stand clear of the plants')
        : byUse || !label
          ? t('prof.reticle.reap.look', 'the Sickle reaps the plant you look at')
          : t('prof.reticle.reap.key', 'click, or hold {key}, to reap the plant you look at', { key: label }),
  };
}

/** The Basket's search: its finds as pips, and a mark over the find the look is on, where it lies on the ground. */
function basketMarks(k, rc, under, act) {
  const over = k.div('prof-findmark', rc);
  const flash = burst(k, rc, 'prof-burst prof-strike');
  const finds = k.div('prof-pips prof-finds', under);
  const slots = act.state.lying.map(() => k.div('prof-slot', finds));
  let seen = 0;
  const spot = (i) => {
    const [x, y] = BASKET_SPOTS[i];
    return [(x - 0.5) * BASKET_SPREAD[0], (y - 0.5) * BASKET_SPREAD[1] - BASKET_SPREAD[2]];
  };
  /** A spot where it lies on the patch's ground (scenes/gatherMarks.js onGround), or about the crosshair with none. */
  const put = (element, state, i, ctx) => {
    if (state.points?.[i] && state.aim) place(element, offsetOf(state.points[i], state.aim, ctx.focal));
    else placeScaled(element, ...spot(i));
  };
  return {
    update(a, st, ctx) {
      show(over, st.looking >= 0);
      if (st.looking >= 0) put(over, st, st.looking, ctx);
      slots.forEach((s, i) =>
        setClass(s, st.taken[i] ? 'prof-slot found' : st.crushed?.[i] ? 'prof-slot crushed' : 'prof-slot'),
      );
      if (st.finds > seen) {
        seen = st.finds;
        put(flash.el, st, st.reachSpot, ctx);
        flash.fire(null, 'gold');
      }
      flash.frame();
    },
    hint: (st, label, byUse) =>
      st.gentle
        ? t('prof.reticle.basket.searching', 'searching...')
        : st.looking >= 0
          ? t('prof.reticle.basket.take', 'click to take it')
          : st.crushed?.some(Boolean)
            ? t('prof.reticle.basket.crushed', 'a find crushed underfoot. Mind your feet')
            : byUse
              ? t('prof.reticle.basket.searching', 'searching...')
              : label
                ? t('prof.reticle.basket.find', 'look for the finds among the leaves, or hold {key}', { key: label })
                : t('prof.reticle.basket.look', 'look for the finds among the leaves'),
  };
}

/** The knife's cut: its line laid on the body, the knife's place along it, the line behind it opened; a tear said. */
function traceMarks(k, rc, under) {
  const face = k.div('prof-face prof-traceface', rc);
  const art = k.svg('svg', { class: 'prof-line', width: 1, height: 1, 'aria-hidden': 'true' }, face);
  const guide = k.svg('polyline', { class: 'trace-guide', points: '' }, art);
  const drawn = k.svg('polyline', { class: 'trace-drawn', points: '' }, art);
  const knife = k.div('prof-aim prof-knife', face);
  const nick = burst(k, rc, 'prof-burst prof-nick');
  const tear = k.div('prof-slips', under);
  let torn = false;
  return {
    update(a, st, ctx) {
      const laid = st.points.map((p) => offsetOf(p, st.aim, ctx.focal));
      const line = laid.map(([x, y]) => `${r1(x)},${r1(y)}`).join(' ');
      guide.setAttribute('points', line);
      const at = Math.min(laid.length - 1, Math.floor(st.along));
      const f = st.along - at;
      const next = laid[Math.min(laid.length - 1, at + 1)];
      const tip = [laid[at][0] + (next[0] - laid[at][0]) * f, laid[at][1] + (next[1] - laid[at][1]) * f];
      drawn.setAttribute('points', [...laid.slice(0, at + 1), tip].map(([x, y]) => `${r1(x)},${r1(y)}`).join(' '));
      place(knife, tip);
      if (st.torn && !torn) {
        torn = true;
        nick.fire(tip);
      }
      nick.frame();
      const s = st.torn ? t('prof.reticle.trace.torn', 'torn') : '';
      if (tear.textContent !== s) tear.textContent = s;
    },
    hint: (s, label, byUse) => {
      const key = label || useKey();
      if (s.torn) return t('prof.reticle.trace.tornHint', 'the pelt tore when you moved. Finish the cut');
      return s.tracing || byUse
        ? t('prof.reticle.trace.still', 'skinning... keep your feet still')
        : t('prof.reticle.trace.holdKey', 'hold {key} to skin the body', { key });
    },
  };
}

/** The cast, the float, the bite, and the fight on the water: the catch zone about the look, the fish where it runs with
 *  its strength a ring round it, the line's strain a bar beside the crosshair, and the reel-in's arc. */
function fishMarks(k, rc) {
  const wind = arc(k, rc, 'prof-wind');
  const metres = k.div('prof-rlabel', rc);
  const float = k.div('prof-float', rc);
  const flashRing = k.div('prof-tugring', rc);
  const water = k.div('prof-water', rc);
  const zone = k.div('prof-fishzone', water);
  const fish = k.div('prof-fish', water);
  const strength = arc(k, fish, 'prof-fishstam', 8);
  const strain = k.div('prof-strain', rc);
  const strainFill = k.div('prof-strainfill', strain);
  const reel = arc(k, rc, 'prof-netfill');
  const span = FISH_ACT.throwMaxM - FISH_ACT.throwMinM;
  return {
    update(a, st, ctx) {
      const phase = st.phase;
      show(wind.el, phase === 'wind');
      show(metres, phase === 'wind');
      if (phase === 'wind') {
        const m = throwM(st.windS);
        wind.set((m - FISH_ACT.throwMinM) / span);
        const said = t('prof.reticle.fish.metres', '{m} m', { m: Math.round(m) });
        if (metres.textContent !== said) metres.textContent = said;
      }
      const afloat = phase === 'wait' || phase === 'tug';
      show(float, afloat);
      setClass(
        float,
        `prof-float${phase === 'tug' || st.nibble > 0.3 ? ' dip' : ''}${st.school !== null ? ' school' : ''}`,
      );
      show(flashRing, phase === 'tug');
      const fighting = phase === 'haul' && st.fighting;
      show(water, fighting);
      show(strain, fighting);
      show(reel.el, phase === 'haul' && !st.fighting);
      if (fighting) {
        const half = reachPx(st.zone, ctx.focal);
        const shrink = Math.min(1, (ZONE_SHARE * WATER_PX) / Math.max(1e-6, half));
        const width = `${r1(2 * half * shrink)}px`;
        if (zone.style.width !== width) zone.style.width = width;
        const off = offsetOf([st.fishDeg - st.look, 0], { yaw: 0, pitch: 0 }, ctx.focal)[0] * shrink;
        const left = `${r1(Math.max(-WATER_PX, Math.min(WATER_PX, off)))}px`;
        if (fish.style.left !== left) fish.style.left = left;
        setClass(fish, st.onFish ? 'prof-fish on' : 'prof-fish');
        setClass(zone, st.onFish ? 'prof-fishzone on' : 'prof-fishzone');
        strength.set(st.stamina);
        const height = pc(st.tension);
        if (strainFill.style.height !== height) strainFill.style.height = height;
        setClass(strain, st.tension > 0.7 ? 'prof-strain hot' : 'prof-strain');
      } else if (phase === 'haul') reel.set(st.fill);
    },
    hint: (st, label) => {
      const key = label || 'E'; // a key's own name, as the keyboard prints it
      if (st.phase === 'haul') {
        if (!st.fighting) return t('prof.reticle.fish.reel', 'reeling it in...');
        return st.tension > 0.7
          ? t('prof.reticle.fish.strain', 'the line strains. Let go of {key}', { key })
          : t('prof.reticle.fish.fight', 'keep the fish in your sights and hold {key} to reel', { key });
      }
      return st.phase === 'wind'
        ? t('prof.reticle.fish.wind', 'hold {key} to draw the rod back, let go to cast ({m} m)', {
            key,
            m: Math.round(throwM(st.windS)),
          })
        : st.phase === 'fly'
          ? t('prof.reticle.fish.fly', 'the line flies...')
          : st.phase === 'wait'
            ? st.gentle
              ? t('prof.reticle.fish.waitGentle', 'waiting for the line to come in...')
              : st.spooks > 0
                ? t('prof.reticle.fish.spooked', 'too soon - the fish took fright. Wait for the bite')
                : st.school !== null
                  ? t('prof.reticle.fish.waitSchool', 'waiting for a bite, over a school...')
                  : t('prof.reticle.fish.wait2', 'wait for the float to go under...')
            : t('prof.reticle.fish.bite', 'a bite! Strike now ({key})', { key });
    },
  };
}

// ─── THE RETICLE ─────────────────────────────────────────────────────

/** Which marks an act wears - Gentle acts' knife and the kneel wear the hold's arc, the Sickle its reap. */
export const marksOf = (act) => {
  const st = act?.state;
  if (!st) return null;
  if (st.kind === 'trace' && st.gentle) return 'hold';
  if (st.kind === 'hand') return 'hold';
  if (st.kind === 'steady') return 'reap';
  return st.kind;
};
const MARKS = {
  mine: blowMarks,
  chop: blowMarks,
  hold: holdMarks,
  reap: reapMarks,
  basket: basketMarks,
  trace: traceMarks,
  fish: fishMarks,
};

/**
 * Build an act's marks into `root` (emptied first): the marks about the crosshair's middle, the count and the hint
 * under it. Answers `update(act, { label, byUse, reduced, focal, now })` for every frame of it - the marks moved, the
 * hint said, and faded once it has stood HINT_MS unchanged.
 * @param {Document} doc @param {HTMLElement} root @param {any} act
 */
export function buildActReticle(doc, root, act) {
  const k = kit(doc);
  root.replaceChildren();
  const rc = k.div('prof-rc', root);
  const under = k.div('prof-under', rc);
  const hint = k.div('prof-hint', rc);
  const which = marksOf(act);
  const m = MARKS[which](k, rc, under, act);
  let said = null,
    saidAt = 0;
  return {
    which,
    update(a, { label = '', byUse = false, reduced = false, focal = FOCAL_FALLBACK, now = Date.now() } = {}) {
      m.update(a, a.state, { reduced, focal: Number(focal) > 0 ? focal : FOCAL_FALLBACK });
      const h = m.hint(a.state, label, byUse);
      if (hint.textContent !== h) hint.textContent = h;
      const key = h.replace(/[\d.]+/g, '#'); // a number moving in the line is the mark's to show, not a new line
      if (key !== said) {
        said = key;
        saidAt = now;
      }
      setClass(hint, now - saidAt > HINT_MS ? 'prof-hint faded' : 'prof-hint');
    },
  };
}
