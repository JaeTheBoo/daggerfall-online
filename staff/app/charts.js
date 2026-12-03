// The graphs: one card a graph, all on one time axis, with one hover shared between them so a spike in one is
// read against the others at the same moment. A card's list of rows is its legend and its readout both.
import d3 from './d3.js';
import { h, fill } from './dom.js';
import { GRAPHS, otherGraphs, graphData, graphEmpty } from './graphs.js';
import { bucketStarts, fmtCount, fmtKeyValue, fmtClock } from './model.js';
import { PART_COLOURS, OTHER_COLOUR } from './kinds.js';

const HEIGHT = 118;
const M = { l: 40, r: 16, t: 6, b: 17 };

/** One hover for every graph and the timeline: `set(i)` names the bucket under the pointer, or null. */
export function createHover() {
  const ears = new Set();
  let at = null;
  return {
    on: (ear) => ears.add(ear),
    get: () => at,
    set(i) {
      if (i === at) return;
      at = i;
      for (const ear of ears) ear(i);
    },
  };
}

/** The time axis' ticks in the words a span of this length wants. */
export const timeTicks = (win) => (win.to - win.from > 26 * 3_600_000 ? d3.timeFormat('%b %d') : d3.timeFormat('%H:%M'));

/** A few ticks for a scale of counts: never a fraction where the counts are too small to have one. */
export const countTicks = (y) => y.ticks(3).filter((t) => y.domain()[1] > 3 || Number.isInteger(t));

/** A stepped band between two rows of heights: flat across each bucket, as the counts are. */
function stepBand(x, y, starts, stepMs, low, high) {
  let d = '';
  starts.forEach((t, i) => {
    d += `${i ? 'L' : 'M'}${x(t)},${y(high[i])}L${x(t + stepMs)},${y(high[i])}`;
  });
  for (let i = starts.length - 1; i >= 0; i--) d += `L${x(starts[i] + stepMs)},${y(low[i])}L${x(starts[i])},${y(low[i])}`;
  return `${d}Z`;
}

const colourOf = (row, i) => (row.key === 'other' ? OTHER_COLOUR : PART_COLOURS[i % PART_COLOURS.length]);
const latest = (vals) => {
  for (let i = vals.length - 1; i >= 0; i--) if (vals[i] != null) return vals[i];
  return null;
};

function drawGraph(card, graph, data, win, slice, hover) {
  const width = Math.max(240, card.plot.clientWidth || 340);
  const starts = bucketStarts(win);
  const svg = d3.create('svg').attr('viewBox', `0 0 ${width} ${HEIGHT}`).attr('height', HEIGHT).attr('role', 'img').attr('aria-label', graph.title);
  const x = d3.scaleTime().domain([win.from, win.to]).range([M.l, width - M.r]);
  const rows = data.rows;
  const empty = graphEmpty(data);

  let lo = 0;
  let hi = 1;
  if (graph.draw === 'stack') hi = Math.max(1, ...starts.map((_, i) => rows.reduce((a, r) => a + (r.vals[i] ?? 0), 0)));
  else {
    const all = rows.flatMap((r) => [...r.vals, ...(graph.most ? r.most : [])]).filter((v) => v != null);
    hi = Math.max(1, ...all);
    lo = Math.min(0, ...all);
    if (graph.limit && hi >= graph.limit * 0.6) hi = Math.max(hi, graph.limit * 1.05);
  }
  const y = d3.scaleLinear().domain([lo, hi]).nice(3).range([HEIGHT - M.b, M.t]);

  svg.append('g').attr('class', 'axis').attr('transform', `translate(0,${HEIGHT - M.b})`).call(d3.axisBottom(x).ticks(Math.max(2, Math.floor(width / 90))).tickSize(3).tickFormat(timeTicks(win)));
  svg.append('g').attr('class', 'axis').attr('transform', `translate(${M.l},0)`).call(d3.axisLeft(y).tickValues(countTicks(y)).tickSize(3).tickFormat(fmtCount));

  if (empty) {
    svg.append('text').attr('class', 'empty').attr('x', (M.l + width - M.r) / 2).attr('y', HEIGHT / 2).text('Nothing told in this span.');
  } else if (graph.draw === 'stack') {
    const low = starts.map(() => 0);
    rows.forEach((r, i) => {
      const high = low.map((v, j) => v + (r.vals[j] ?? 0));
      svg.append('path').attr('d', stepBand(x, y, starts, win.stepMs, low, high)).attr('fill', colourOf(r, i));
      high.forEach((v, j) => (low[j] = v));
    });
  } else if (graph.draw === 'net') {
    const vals = rows[0].vals;
    const w = Math.max(1, x(starts[0] + win.stepMs) - x(starts[0]) - 0.5);
    starts.forEach((t, i) => {
      if (!vals[i]) return;
      svg.append('rect').attr('x', x(t)).attr('width', w).attr('y', y(Math.max(0, vals[i]))).attr('height', Math.max(1, Math.abs(y(vals[i]) - y(0)))).attr('fill', PART_COLOURS[vals[i] < 0 ? 1 : 0]);
    });
    svg.append('line').attr('class', 'axis').attr('x1', M.l).attr('x2', width - M.r).attr('y1', y(0)).attr('y2', y(0)).attr('stroke', '#55616f');
  } else {
    const mid = (i) => x(starts[i] + win.stepMs / 2);
    const line = (vals) => d3.line().defined((v) => v != null).x((_, i) => mid(i)).y((v) => y(v))(vals);
    rows.forEach((r, i) => {
      if (graph.most) svg.append('path').attr('d', line(r.most)).attr('fill', 'none').attr('stroke', colourOf(r, i)).attr('stroke-opacity', 0.45).attr('stroke-dasharray', '2 3');
      svg.append('path').attr('d', line(r.vals)).attr('fill', 'none').attr('stroke', colourOf(r, i)).attr('stroke-width', 1.5);
      // a reading with no neighbour makes no line: mark it, or a lone minute would not show at all
      r.vals.forEach((v, j) => {
        if (v != null && r.vals[j - 1] == null && r.vals[j + 1] == null) svg.append('circle').attr('cx', mid(j)).attr('cy', y(v)).attr('r', 1.8).attr('fill', colourOf(r, i));
      });
    });
  }
  if (!empty && graph.limit && graph.limit <= y.domain()[1]) svg.append('line').attr('class', 'limit').attr('x1', M.l).attr('x2', width - M.r).attr('y1', y(graph.limit)).attr('y2', y(graph.limit));
  if (slice) svg.append('rect').attr('class', 'band').attr('x', x(Math.max(win.from, slice[0]))).attr('width', Math.max(0, x(Math.min(win.to, slice[1])) - x(Math.max(win.from, slice[0])))).attr('y', M.t).attr('height', HEIGHT - M.b - M.t);
  const rule = svg.append('line').attr('class', 'rule').attr('y1', M.t).attr('y2', HEIGHT - M.b).attr('visibility', 'hidden');
  svg
    .append('rect')
    .attr('x', M.l)
    .attr('y', 0)
    .attr('width', Math.max(0, width - M.l - M.r))
    .attr('height', HEIGHT - M.b)
    .attr('fill', 'transparent')
    .on('pointermove', (ev) => {
      const i = Math.floor((x.invert(d3.pointer(ev)[0]).getTime() - win.from) / win.stepMs);
      hover.set(i >= 0 && i < starts.length ? i : null);
    })
    .on('pointerleave', () => hover.set(null));
  fill(card.plot, svg.node());

  const gauge = rows.some((r) => r.join === 'gauge');
  const valueOf = (r, i) => (i == null ? (r.join === 'gauge' ? latest(r.vals) : r.total) : r.vals[i]);
  const rowEl = (r, colour, extra = '') => {
    const num = h('span', { class: 'num' });
    return { r, num, el: h('div', { class: `row ${extra}` }, colour ? h('i', { style: { background: colour } }) : null, h('span', { class: 'label', text: r.label, title: r.key }), num) };
  };
  const shown = [...rows.map((r, i) => rowEl(r, colourOf(r, i))), ...data.beside.map((r) => rowEl(r, null))];
  if (graph.most && rows.length === 1) shown.push(rowEl({ ...rows[0], label: 'most', vals: rows[0].most, join: 'gauge' }, null));
  let whole = null;
  if (graph.draw === 'stack' && rows.length > 1) {
    const vals = starts.map((_, i) => rows.reduce((a, r) => a + (r.vals[i] ?? 0), 0));
    whole = rowEl({ key: 'total', label: 'total', join: 'sum', vals, total: vals.reduce((a, v) => a + v, 0) }, null, 'sum');
    shown.push(whole);
  }
  fill(card.rows, ...shown.map((s) => s.el));

  card.show = (i) => {
    rule.attr('visibility', i == null ? 'hidden' : 'visible');
    if (i != null) rule.attr('x1', x(starts[i] + win.stepMs / 2)).attr('x2', x(starts[i] + win.stepMs / 2));
    card.at.textContent = empty ? '' : i == null ? (gauge ? 'latest' : 'whole span') : fmtClock(starts[i], win.to - win.from > 26 * 3_600_000);
    for (const s of shown) s.num.textContent = fmtKeyValue(s.r.key, valueOf(s.r, i));
  };
  card.show(hover.get());
}

/** The graphs' grid. `render` draws every graph for a window; the shared `hover` moves every readout at once. */
export function createGraphs({ hover }) {
  const el = h('section', { class: 'graphs', 'aria-label': 'Graphs' });
  /** @type {Map<string, any>} */
  const cards = new Map();
  let last = null;
  hover.on((i) => {
    for (const card of cards.values()) card.show?.(i);
  });
  function cardOf(graph) {
    let card = cards.get(graph.id);
    if (!card) {
      const at = h('span', { class: 'at' });
      const plot = h('div');
      const rows = h('div', { class: 'rows' });
      card = { at, plot, rows, el: h('article', { class: 'card graph' }, h('header', null, h('h2', { text: graph.unit ? `${graph.title} (${graph.unit})` : graph.title }), at), h('div', { class: 'body' }, plot, rows)) };
      cards.set(graph.id, card);
    }
    return card;
  }
  function render(state = last) {
    if (!state) return;
    last = state;
    const graphs = [...GRAPHS, ...otherGraphs(state.keys)];
    const wanted = graphs.map((g) => cardOf(g));
    if (wanted.length !== el.children.length || wanted.some((c, i) => el.children[i] !== c.el)) fill(el, ...wanted.map((c) => c.el));
    graphs.forEach((g, i) => drawGraph(wanted[i], g, graphData(g, state.keys, state.win), state.win, state.slice, hover));
  }
  let width = 0;
  new ResizeObserver(() => {
    if (el.clientWidth === width) return;
    width = el.clientWidth;
    render();
  }).observe(el);
  return { el, render };
}
