// A character's trend graph: a card with its lines over one time window, drawn as the Metrics tab's graphs are (its
// axes, ticks and colours), for points that come one an hour or one a day rather than one a bucket. A line steps,
// since a reading holds until the next one.
import d3 from './d3.js';
import { h } from './dom.js';
import { timeTicks, countTicks } from './charts.js';
import { PART_COLOURS } from './kinds.js';
import { fmtCount } from './model.js';

const HEIGHT = 118;
const MARGIN = { left: 40, right: 16, top: 6, bottom: 17 };

/**
 * One graph's card. @param {{ title: string, whose: string, lines: { label: string, points: [number, number][] }[] }} graph
 * @param {{ from: number, to: number }} window the span drawn, in ms
 */
export function trendCard(graph, window) {
  const plot = h('div', { class: 'body' });
  const legend = h(
    'div',
    { class: 'rows' },
    ...graph.lines.map((line, index) => {
      const last = line.points.at(-1)?.[1];
      return h('div', { class: 'row' }, h('i', { style: { background: PART_COLOURS[index % PART_COLOURS.length] } }), h('span', { class: 'label', text: line.label }), h('span', { class: 'num', text: last == null ? '-' : fmtCount(last) }));
    }),
  );
  const card = h('section', { class: 'card graph' }, h('header', null, h('h2', { text: graph.title }), h('span', { class: 'dim', text: graph.whose })), plot, legend);
  const draw = () => {
    plot.replaceChildren(drawTrend(graph, window, Math.max(240, plot.clientWidth || 340)));
  };
  // drawn once the card has a width, and again when it changes
  new ResizeObserver(draw).observe(plot);
  return card;
}

/** The graph itself, an SVG `width` wide. */
function drawTrend(graph, window, width) {
  const svg = d3.create('svg').attr('viewBox', `0 0 ${width} ${HEIGHT}`).attr('height', HEIGHT).attr('role', 'img').attr('aria-label', graph.title);
  const values = graph.lines.flatMap((line) => line.points.map((point) => point[1])).filter(Number.isFinite);
  const x = d3.scaleTime().domain([window.from, window.to]).range([MARGIN.left, width - MARGIN.right]);
  const y = d3.scaleLinear().domain([Math.min(0, ...values), Math.max(1, ...values)]).nice(3).range([HEIGHT - MARGIN.bottom, MARGIN.top]);
  svg.append('g').attr('class', 'axis').attr('transform', `translate(0,${HEIGHT - MARGIN.bottom})`)
    .call(d3.axisBottom(x).ticks(Math.max(2, Math.floor(width / 90))).tickSize(3).tickFormat(timeTicks(window)));
  svg.append('g').attr('class', 'axis').attr('transform', `translate(${MARGIN.left},0)`).call(d3.axisLeft(y).tickValues(countTicks(y)).tickSize(3).tickFormat(fmtCount));
  if (!values.length) {
    svg.append('text').attr('class', 'empty').attr('x', width / 2).attr('y', HEIGHT / 2).text('No readings in this window');
    return svg.node();
  }
  const line = d3.line().curve(d3.curveStepAfter).x((point) => x(point[0])).y((point) => y(point[1]));
  graph.lines.forEach((series, index) => {
    const inWindow = series.points.filter((point) => point[0] >= window.from && point[0] <= window.to);
    if (!inWindow.length) return;
    // the last reading holds to the window's end
    const held = [...inWindow, [window.to, inWindow.at(-1)[1]]];
    svg.append('path').attr('fill', 'none').attr('stroke', PART_COLOURS[index % PART_COLOURS.length]).attr('stroke-width', 1.6).attr('d', line(held));
  });
  return svg.node();
}
