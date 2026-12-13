// The world map: Tamriel as the player's game draws it, the events as dots and the rooms as hotspots laid over it,
// with zoom and pan. The land past the Bay is the game's own trace and the Bay is the game's own data, both read from
// this browser (continent.js, bayLand.js), or made from the ARENA2 folder an Admin chose for this site where the game's
// own copy is not readable; until then the authored shape stands, a sketch. The land is redrawn only when the view
// moves; the dots keep their size on the screen at every zoom, and dots that would sit on one another are gathered into
// one with a count. A tab may lay its own markers and pictures over it and ask where a click on bare map falls (onPlace).
import d3 from './d3.js';
import { h } from './dom.js';
import { PICTURE, worldToPicture, pictureToWorld, bayRect, landRings, borderRuns, mapNames } from './worldFrame.js';
import { bayToPicture } from '../../src/world/tamriel/tamrielFrame.js';
import { bayLandOnce, landPicture } from './bayLand.js';
import { arena2Button } from './arena2Pick.js';
import { continentDrawing, toPicture } from './continent.js';
import { clusterPoints, fanOffsets, FAN_MOST, eventRadius, roomRadius, tickHeat, roomView, roomLate, hasPlace, eventCount, whoWords, fmtCount } from './model.js';
import { kindColour, kindWords, kindGravity, KIND_ORDER } from './kinds.js';

const ZOOM_MOST = 90;
/** Dots nearer than this on the screen are gathered, and a gathering at one place opens as a ring from this zoom. */
const GATHER_PX = 15;
const FAN_FROM = 5;
const LABELS_MOST = 28;
/** How wide the Bay must stand on the screen, pixels, before its regions' names are drawn. */
const REGION_NAMES_FROM_PX = 700;
const LAND_RGB = [35, 44, 54];
const COAST_RGB = [61, 74, 88];

/** A room's colour by its heat, calm to hot. */
export const heatColour = (t) => d3.interpolateRgbBasis(['#3f7f96', '#e8c547', '#f0603a'])(Math.max(0, Math.min(1, t)));

const ringPath = (ring) => `M${ring.map(([x, y]) => `${x},${y}`).join('L')}Z`;
const runPath = (run) => `M${run.map(([x, y]) => `${x},${y}`).join('L')}`;

/** A marker's size on the screen, pixels, and a pending marker's ring. */
const MARKER_RADIUS = 8;
const PENDING_RADIUS = 11;

/**
 * @param {{
 *   onPick: (pick: { type: 'event', e: any } | { type: 'room', room: any } | { type: 'cluster', items: any[] } | { type: 'marker', marker: any }) => void,
 *   onPlace?: ((worldX: number, worldY: number) => void) | null,
 * }} deps `onPlace` hears a click on the map that hits no dot, room or marker, as the world pixel under it
 */
export function createMap({ onPick, onPlace = null }) {
  const tip = h('div', { class: 'tip', hidden: true });
  const note = h('div', { class: 'mapnote' });
  const tools = h('div', { class: 'maptools' });
  const el = h('div', { class: 'map', tabindex: '0', role: 'group', 'aria-label': 'World map. Arrow keys move it. Plus and minus zoom.' }, tools, note, tip);
  const svg = d3.select(el).insert('svg', ':first-child').attr('aria-hidden', 'true');
  const world = svg.append('g');
  const gNames = svg.append('g');
  const gRooms = svg.append('g');
  const gEvents = svg.append('g');
  const gMarkers = svg.append('g');
  const gPending = svg.append('g');
  const gLabels = svg.append('g');
  const gPick = svg.append('g');

  // the land, in picture units: the continent, then the Bay's own ground over the hole it leaves, its regions' borders
  const bay = bayRect();
  const continentLayer = world.append('g');
  for (const p of landRings()) for (const ring of p.rings) continentLayer.append('path').attr('class', 'land').attr('d', ringPath(ring));
  for (const run of borderRuns()) continentLayer.append('path').attr('class', 'border').attr('d', runPath(run));
  world.append('rect').attr('class', 'baysea').attr('x', bay.x0).attr('y', bay.y0).attr('width', bay.x1 - bay.x0).attr('height', bay.y1 - bay.y0);
  const bayImage = world.append('image').attr('x', bay.x0).attr('y', bay.y0).attr('width', bay.x1 - bay.x0).attr('height', bay.y1 - bay.y0).attr('preserveAspectRatio', 'none');
  const bayRegionLayer = world.append('g');
  world.append('rect').attr('class', 'bayframe').attr('x', bay.x0).attr('y', bay.y0).attr('width', bay.x1 - bay.x0).attr('height', bay.y1 - bay.y0);
  const overlayLayer = world.append('g').attr('pointer-events', 'none');
  let names = mapNames();
  let provinces = landRings().map((p) => ({ name: p.name, at: p.label }));
  let regionNames = [];
  let baySketch = false;
  let continentSketch = true;
  bayLandOnce().then((land) => {
    bayImage.attr('href', landPicture(land, LAND_RGB, COAST_RGB));
    baySketch = !land.real;
    if (land.regions) {
      for (const chain of land.regions.borders) bayRegionLayer.append('path').attr('class', 'regionline').attr('d', runPath(toPicture(chain)));
      regionNames = land.regions.names.map((region) => ({ name: region.name, at: bayToPicture(region.x, region.y) }));
    }
    say();
    later();
  });
  continentDrawing()
    .then((ink) => {
      if (!ink) return;
      continentLayer.selectAll('*').remove();
      continentLayer.append('path').attr('class', 'landfill').attr('d', ink.land.map(ringPath).join(''));
      for (const run of ink.coast) continentLayer.append('path').attr('class', 'coastline').attr('d', runPath(run));
      for (const run of ink.borders) continentLayer.append('path').attr('class', 'provinceline').attr('d', runPath(run));
      provinces = ink.provinces;
      names = { cities: ink.cities, seas: ink.seas };
      continentSketch = false;
      say();
      later();
    })
    .catch(() => {
      // the authored shape stays, and the note keeps saying it is a sketch
    });

  let W = 1;
  let H = 1;
  let s0 = 1;
  let ox = 0;
  let oy = 0;
  let T = d3.zoomIdentity;
  let events = [];
  let rooms = [];
  let markers = [];
  /** The province and region names a tab lit, drawn to stand out over its pictures. */
  let litNames = new Set();
  let pending = null;
  let layers = { events: true, rooms: true };
  let picked = null;
  let hint = '';
  let hintTimer = 0;
  let queued = 0;
  let fitted = false;

  const base = ([px, py]) => [px * s0 + ox, py * s0 + oy];
  const screen = (pic) => T.apply(base(pic));
  // the Bay's real land and towns from the ARENA2 folder an Admin chooses; the page loads again to read them
  const picker = arena2Button({ onKept: () => globalThis.location.reload(), say: (words) => hintFor(words) });
  const noteWords = h('span');
  note.append(noteWords, picker);
  const say = () => {
    const sketch =
      baySketch && continentSketch
        ? 'This map is a sketch. Choose your ARENA2 folder to draw the Bay and its towns.'
        : baySketch
          ? 'The coast inside the Bay is a sketch. Choose your ARENA2 folder to draw the real one.'
          : continentSketch
            ? 'The land past the Bay is a sketch. Choose your ARENA2 folder to draw it.'
            : '';
    noteWords.textContent = hint || sketch;
    picker.hidden = !baySketch && !continentSketch;
  };
  const hintFor = (words) => {
    hint = words;
    say();
    clearTimeout(hintTimer);
    hintTimer = setTimeout(() => {
      hint = '';
      say();
    }, 2600);
  };

  const zoom = d3
    .zoom()
    .scaleExtent([1, ZOOM_MOST])
    .filter((ev) => {
      if (ev.type === 'wheel') {
        if (ev.ctrlKey || ev.metaKey) return true;
        hintFor('Hold Ctrl and scroll to zoom the map.');
        return false;
      }
      if (ev.type.startsWith('touch')) {
        if (ev.touches.length > 1) return true;
        if (ev.type === 'touchmove') hintFor('Use two fingers to move the map.');
        return false;
      }
      return !ev.button;
    })
    .on('zoom', (ev) => {
      T = ev.transform;
      later();
    });
  svg.call(zoom).on('dblclick.zoom', null);
  svg.on('dblclick', (ev) => {
    const [x, y] = d3.pointer(ev, svg.node());
    svg.transition().duration(160).call(zoom.scaleBy, 2, [x, y]);
  });

  /** The marker the pointer is on, so a tip it shows keeps its words fresh as the markers are drawn again. */
  let hoveredMarker = null;
  /**
   * The tip beside the pointer: a strong first line, then the rest (one line, or several). It wraps rather than
   * cutting its words, and it is measured so it stays inside the map.
   */
  function tipShow(ev, strong, rest) {
    const [x, y] = d3.pointer(ev, el);
    tipFill(strong, rest);
    tipPlace(x, y);
  }
  function tipFill(strong, rest) {
    const lines = Array.isArray(rest) ? rest.filter(Boolean).map((line) => h('div', { text: line })) : rest ? [` ${rest}`] : [];
    tip.replaceChildren(h('b', { text: strong }), ...lines);
    tip.hidden = false;
  }
  function tipPlace(x, y) {
    const width = tip.offsetWidth || 240;
    const height = tip.offsetHeight || 24;
    tip.style.left = `${Math.max(4, Math.min(x + 12, W - width - 4))}px`;
    tip.style.top = `${Math.max(4, y - 30 + height > H - 4 ? y - height - 10 : y - 30)}px`;
  }
  const tipHide = () => {
    tip.hidden = true;
    hoveredMarker = null;
  };

  const eventTip = (e) => [`${kindWords(e.k)}: ${e.w}`, `${whoWords(e)}${eventCount(e) > 1 ? `, ${fmtCount(eventCount(e))} alike` : ''}`];
  function clusterTip(c) {
    const parts = KIND_ORDER.filter((k) => c.kinds[k]).map((k) => `${fmtCount(c.kinds[k])} ${kindWords(k).toLowerCase()}`);
    return [`${c.items.length} events`, parts.join(', ')];
  }

  function drawOne(g, e, dx = 0, dy = 0) {
    const r = eventRadius(e.sev ?? kindGravity(e.k), eventCount(e));
    const dot = g.append('g').attr('class', 'dot').attr('transform', `translate(${dx},${dy})`);
    if ((e.sev ?? kindGravity(e.k)) >= 3) dot.append('circle').attr('class', 'ring').attr('r', r + 3).attr('stroke', kindColour(e.k));
    dot.append('circle').attr('class', 'core').attr('r', r).attr('fill', kindColour(e.k));
    dot
      .on('click', (ev) => {
        ev.stopPropagation();
        onPick({ type: 'event', e });
      })
      .on('pointermove', (ev) => tipShow(ev, ...eventTip(e)))
      .on('pointerleave', tipHide);
  }

  function drawGathered(g, c) {
    const R = Math.min(22, 8 + 2.2 * Math.log2(c.items.length));
    const dot = g.append('g').attr('class', 'dot');
    const arcs = d3
      .pie()
      .sort(null)
      .value((d) => d[1])(KIND_ORDER.filter((k) => c.kinds[k]).map((k) => [k, c.kinds[k]]));
    const arc = d3.arc().innerRadius(R - 4).outerRadius(R);
    for (const a of arcs) dot.append('path').attr('d', arc(a)).attr('fill', kindColour(a.data[0]));
    dot.append('circle').attr('class', 'hub').attr('r', R - 4);
    dot.append('text').attr('class', 'count').text(c.items.length > 999 ? '999+' : c.items.length);
    dot
      .on('click', (ev) => {
        ev.stopPropagation();
        if (c.same || T.k >= ZOOM_MOST * 0.8) onPick({ type: 'cluster', items: c.items });
        else zoomTo(c.items.map((e) => base(worldToPicture(e.x, e.y))));
      })
      .on('pointermove', (ev) => tipShow(ev, ...clusterTip(c)))
      .on('pointerleave', tipHide);
    return R;
  }

  function drawEvents() {
    gEvents.selectAll('*').remove();
    gLabels.selectAll('*').remove();
    if (!layers.events) return;
    const points = [];
    for (const e of events) {
      const [sx, sy] = screen(e.pic);
      if (sx < -24 || sy < -24 || sx > W + 24 || sy > H + 24) continue;
      points.push({ sx, sy, e });
    }
    const clusters = clusterPoints(points, GATHER_PX);
    const taken = [];
    let labels = 0;
    // drawn gravest last so they lie on top; labelled gravest first so they win the room
    for (const c of [...clusters].reverse()) {
      const g = gEvents.append('g').attr('transform', `translate(${c.sx},${c.sy})`);
      if (c.items.length === 1) {
        drawOne(g, c.items[0]);
        c.r = eventRadius(c.sev, c.n);
      } else if (c.same && c.items.length <= FAN_MOST && T.k >= FAN_FROM) {
        const at = fanOffsets(c.items.length);
        at.forEach(([dx, dy]) => g.append('line').attr('class', 'fanline').attr('x2', dx).attr('y2', dy));
        c.items.forEach((e, i) => drawOne(g, e, at[i][0], at[i][1]));
        c.r = 0;
      } else {
        c.r = drawGathered(g, c);
      }
    }
    for (const c of clusters) {
      if (labels >= LABELS_MOST || !c.r || c.sev < 2) continue;
      const words = c.items.length === 1 ? c.items[0].w : `${c.items[0].w} +${c.items.length - 1}`;
      const box = { x0: c.sx + c.r + 3, y0: c.sy - 7, x1: c.sx + c.r + 5 + words.length * 6.2, y1: c.sy + 7 };
      if (box.x1 > W || taken.some((t) => box.x0 < t.x1 && box.x1 > t.x0 && box.y0 < t.y1 && box.y1 > t.y0)) continue;
      taken.push(box);
      labels += 1;
      gLabels.append('text').attr('x', box.x0).attr('y', c.sy).attr('dominant-baseline', 'central').attr('fill', kindColour(c.kind)).attr('font-size', 10.5).attr('paint-order', 'stroke').attr('stroke', '#0b0e12').attr('stroke-width', 3).text(words);
    }
  }

  function drawRooms() {
    const shown = layers.rooms ? rooms : [];
    const sel = gRooms
      .selectAll('g')
      .data(shown, (d) => d.r)
      .join((enter) => {
        const g = enter.append('g');
        g.append('circle').attr('class', 'room');
        g.append('text').attr('class', 'roomseats');
        g.on('click', (ev, d) => {
          ev.stopPropagation();
          onPick({ type: 'room', room: d });
        })
          .on('pointermove', (ev, d) => tipShow(ev, d.r, `${fmtCount(d.seats)} players, mean step ${fmtCount(d.mean)} ms`))
          .on('pointerleave', tipHide);
        return g;
      });
    sel.attr('transform', (d) => `translate(${screen(d.pic).join(',')})`);
    sel
      .select('circle')
      .attr('r', (d) => roomRadius(d.seats))
      .attr('fill', (d) => heatColour(tickHeat(d.mean)))
      .attr('stroke', (d) => heatColour(tickHeat(d.mean)))
      .classed('hot', roomLate);
    sel.select('text').text((d) => (roomRadius(d.seats) >= 11 ? Math.round(d.seats) : ''));
  }

  function drawNames() {
    gNames.selectAll('*').remove();
    for (const p of provinces) {
      const [x, y] = screen(p.at);
      gNames.append('text').attr('class', 'province').classed('lit', litNames.has(p.name)).attr('x', x).attr('y', y).text(p.name);
    }
    for (const s of names.seas) {
      const [x, y] = screen(s.at);
      gNames.append('text').attr('class', 'seaname').attr('x', x).attr('y', y).text(s.name);
    }
    for (const c of names.cities) {
      if (!(c.capital ? T.k >= 1.4 : T.k >= 3.2)) continue;
      const [x, y] = screen(c.at);
      if (x < -40 || y < -10 || x > W + 10 || y > H + 10) continue;
      gNames.append('circle').attr('class', 'citydot').attr('cx', x).attr('cy', y).attr('r', c.capital ? 2.2 : 1.6);
      gNames.append('text').attr('class', 'city').attr('x', x + 5).attr('y', y + 3.5).text(c.name);
    }
    const [bx, by] = screen([bay.x0, bay.y0]);
    const bayWidthOnScreen = (bay.x1 - bay.x0) * s0 * T.k;
    if (bayWidthOnScreen > 110) gNames.append('text').attr('class', 'bayname').attr('x', bx + 5).attr('y', by + 14).text('Iliac Bay');
    // the Bay's regions are named once the Bay is wide enough to hold them, as the held map names them off the continent
    if (bayWidthOnScreen < REGION_NAMES_FROM_PX) return;
    for (const region of regionNames) {
      const [x, y] = screen(region.at);
      if (x < -60 || y < -10 || x > W + 60 || y > H + 10) continue;
      gNames.append('text').attr('class', 'regionname').classed('lit', litNames.has(region.name)).attr('x', x).attr('y', y).text(region.name);
    }
  }

  function drawPicked() {
    gPick.selectAll('*').remove();
    const at = picked?.type === 'event' ? picked.e : picked?.type === 'room' ? picked.room : picked?.type === 'marker' ? picked.marker : null;
    if (!at || !hasPlace(at)) return;
    const [x, y] = screen(worldToPicture(at.x, at.y));
    const r =
      picked.type === 'room'
        ? roomRadius(at.seats) + 3
        : picked.type === 'marker'
          ? MARKER_RADIUS + 5
          : eventRadius(at.sev ?? kindGravity(at.k), eventCount(at)) + 5;
    gPick.append('circle').attr('class', 'picked').attr('cx', x).attr('cy', y).attr('r', r);
  }

  /**
   * The tab's own markers: a diamond each, coloured as the tab says, its label beside it. Each marker keeps its element
   * from one draw to the next (joined by its id), because the tab draws them every second to move their countdowns:
   * an element made anew each time would lose a click whose press and release fell either side of a draw.
   */
  function drawMarkers() {
    const shown = markers
      .map((marker) => ({ marker, at: screen(marker.pic) }))
      .filter(({ at: [x, y] }) => !(x < -40 || y < -40 || x > W + 40 || y > H + 40));
    gMarkers
      .selectAll('g.marker')
      .data(shown, (entry) => entry.marker.id)
      .join((enter) => {
        const group = enter.append('g');
        group.append('rect').attr('x', -MARKER_RADIUS).attr('y', -MARKER_RADIUS).attr('width', MARKER_RADIUS * 2).attr('height', MARKER_RADIUS * 2).attr('transform', 'rotate(45)');
        group.append('text').attr('class', 'markerlabel').attr('x', MARKER_RADIUS + 6).attr('y', 4);
        return group;
      })
      .attr('class', (entry) => `marker${entry.marker.live ? ' live' : ''}`)
      .attr('transform', (entry) => `translate(${entry.at[0]},${entry.at[1]})`)
      .call((groups) => groups.select('rect').attr('fill', (entry) => entry.marker.colour ?? '#e8c547'))
      .call((groups) => groups.select('text').text((entry) => entry.marker.label ?? ''))
      // the handlers read the bound marker when they fire, so each one answers as the marker stands now
      .on('click', (event, entry) => {
        event.stopPropagation();
        onPick({ type: 'marker', marker: entry.marker });
      })
      .on('pointermove', (event, entry) => {
        hoveredMarker = entry.marker.id;
        tipShow(event, entry.marker.label ?? '', entry.marker.tip ?? '');
      })
      .on('pointerleave', tipHide);
    // a tip left showing reads the marker as it stands now: its countdown moves each time the markers are drawn
    const hovered = hoveredMarker != null && !tip.hidden ? markers.find((marker) => marker.id === hoveredMarker) : null;
    if (hovered) tipFill(hovered.label ?? '', hovered.tip ?? '');
  }

  /** Where the tab is about to place something: a ring and a cross, its label beside it. */
  function drawPending() {
    gPending.selectAll('*').remove();
    if (!pending) return;
    const [x, y] = screen(pending.pic);
    const group = gPending.append('g').attr('class', 'pending').attr('transform', `translate(${x},${y})`);
    group.append('circle').attr('r', PENDING_RADIUS);
    group.append('path').attr('d', `M${-PENDING_RADIUS - 4},0H${PENDING_RADIUS + 4}M0,${-PENDING_RADIUS - 4}V${PENDING_RADIUS + 4}`);
    if (pending.label) group.append('text').attr('class', 'markerlabel').attr('x', PENDING_RADIUS + 6).attr('y', 4).text(pending.label);
  }

  function draw() {
    queued = 0;
    world.attr('transform', `translate(${T.x},${T.y}) scale(${T.k}) translate(${ox},${oy}) scale(${s0})`);
    drawNames();
    drawRooms();
    drawEvents();
    drawMarkers();
    drawPending();
    drawPicked();
  }
  function later() {
    if (!queued) queued = requestAnimationFrame(draw);
  }

  /** Move the view so these base points fill it, never past the zoom's bound. */
  function zoomTo(pts, { most = ZOOM_MOST, quick = false } = {}) {
    if (!pts.length) return;
    const x0 = Math.min(...pts.map((p) => p[0]));
    const x1 = Math.max(...pts.map((p) => p[0]));
    const y0 = Math.min(...pts.map((p) => p[1]));
    const y1 = Math.max(...pts.map((p) => p[1]));
    const k = Math.max(1, Math.min(most, 0.8 / Math.max((x1 - x0) / W, (y1 - y0) / H, 1e-6)));
    const to = d3.zoomIdentity.translate(W / 2, H / 2).scale(k).translate(-(x0 + x1) / 2, -(y0 + y1) / 2);
    if (quick) svg.call(zoom.transform, to);
    else svg.transition().duration(180).call(zoom.transform, to);
  }

  function fit(what, quick = false) {
    const placed = [...events, ...rooms, ...markers].map((d) => base(d.pic));
    if (what === 'data' && placed.length) zoomTo(placed, { most: 24, quick });
    else if (what === 'all') zoomTo([base([0, 0]), base([PICTURE.w, PICTURE.h])], { quick });
    else zoomTo([base([bay.x0, bay.y0]), base([bay.x1, bay.y1])], { quick });
  }

  function resize() {
    const w = el.clientWidth;
    const hgt = el.clientHeight;
    if (!w || !hgt || (w === W && hgt === H)) return;
    W = w;
    H = hgt;
    s0 = Math.min(W / PICTURE.w, H / PICTURE.h);
    ox = (W - PICTURE.w * s0) / 2;
    oy = (H - PICTURE.h * s0) / 2;
    svg.attr('viewBox', `0 0 ${W} ${H}`);
    zoom.extent([[0, 0], [W, H]]).translateExtent([[0, 0], [W, H]]);
    firstFit();
    later();
  }
  /** The first view: what there is to see, once the map has a size and something to show. */
  function firstFit() {
    if (fitted || W <= 1 || !(events.length + rooms.length + markers.length)) return;
    fitted = true;
    fit('data', true);
  }

  const button = (words, label, act) => h('button', { class: 'btn', type: 'button', title: label, 'aria-label': label, onclick: act }, words);
  tools.append(
    button('Fit', 'Fit the map to what is shown', () => fit('data')),
    button('Bay', 'Show the Iliac Bay', () => fit('bay')),
    button('Tamriel', 'Show all Tamriel', () => fit('all')),
    button('+', 'Zoom in', () => svg.transition().duration(140).call(zoom.scaleBy, 1.6)),
    button('−', 'Zoom out', () => svg.transition().duration(140).call(zoom.scaleBy, 1 / 1.6)),
  );
  el.addEventListener('keydown', (ev) => {
    if (ev.target !== el) return;
    const step = 60;
    const moves = { ArrowLeft: [step, 0], ArrowRight: [-step, 0], ArrowUp: [0, step], ArrowDown: [0, -step] };
    if (moves[ev.key]) svg.call(zoom.translateBy, moves[ev.key][0] / T.k, moves[ev.key][1] / T.k);
    else if (ev.key === '+' || ev.key === '=') svg.call(zoom.scaleBy, 1.5);
    else if (ev.key === '-') svg.call(zoom.scaleBy, 1 / 1.5);
    else return;
    ev.preventDefault();
  });
  new ResizeObserver(resize).observe(el);
  // a click on bare map, for a tab that places things; a drag never clicks (d3.zoom swallows it), nor does a dot
  if (onPlace) {
    el.classList.add('placing');
    svg.on('click', (event) => {
      const [screenX, screenY] = d3.pointer(event, svg.node());
      const [baseX, baseY] = T.invert([screenX, screenY]);
      const [worldX, worldY] = pictureToWorld((baseX - ox) / s0, (baseY - oy) / s0);
      onPlace(worldX, worldY);
    });
  }

  return {
    el,
    /** The events and rooms to draw: those with no pixel are the lists' to show, not the map's. */
    setData(next) {
      events = next.events.filter(hasPlace).map((e) => ({ ...e, pic: worldToPicture(e.x, e.y) }));
      rooms = next.rooms
        .filter(hasPlace)
        .map((r) => ({ ...roomView(r), pic: worldToPicture(r.x, r.y) }))
        .sort((a, b) => b.seats - a.seats);
      resize();
      firstFit();
      later();
    },
    setLayers(next) {
      layers = { ...layers, ...next };
      later();
    },
    setPicked(pick) {
      picked = pick;
      later();
    },
    /** The tab's markers: `{ id, x, y, label, colour?, live?, tip? }`, each at its world pixel. */
    setMarkers(next) {
      markers = (next ?? []).filter(hasPlace).map((marker) => ({ ...marker, pic: worldToPicture(marker.x, marker.y) }));
      resize();
      firstFit();
      later();
    },
    /** The tab's own pictures over the land, each `{ href, x0, y0, x1, y1 }` in picture units; none clears them. */
    setOverlays(next) {
      overlayLayer.selectAll('*').remove();
      for (const overlay of next ?? []) {
        overlayLayer
          .append('image')
          .attr('href', overlay.href)
          .attr('x', overlay.x0)
          .attr('y', overlay.y0)
          .attr('width', overlay.x1 - overlay.x0)
          .attr('height', overlay.y1 - overlay.y0)
          .attr('preserveAspectRatio', 'none');
      }
    },
    /** The province and region names to draw lit, over a tab's own pictures; none for none. */
    setLitNames(next) {
      litNames = new Set(next ?? []);
      later();
    },
    /** The place the tab is about to use, `{ x, y, label }`, or null for none. */
    setPending(next) {
      pending = next && hasPlace(next) ? { ...next, pic: worldToPicture(next.x, next.y) } : null;
      later();
    },
    /** Bring a pixel of the world into view, near enough to tell it from its neighbours. */
    focusOn(x, y) {
      const p = base(worldToPicture(x, y));
      const [sx, sy] = T.apply(p);
      const inView = sx > 30 && sy > 30 && sx < W - 30 && sy < H - 30;
      if (inView && T.k >= 4) return;
      const k = Math.max(T.k, 8);
      svg.transition().duration(180).call(zoom.transform, d3.zoomIdentity.translate(W / 2, H / 2).scale(k).translate(-p[0], -p[1]));
    },
  };
}
