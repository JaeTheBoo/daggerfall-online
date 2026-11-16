// The timeline under the map: the events of the span counted a bucket and piled by kind. Dragging across it
// narrows the map and the lists to that slice of time; a click on one bucket narrows to that bucket.
import d3 from './d3.js';
import { h, fill } from './dom.js';
import { bucketEvents, fmtClock, fmtCount } from './model.js';
import { KIND_ORDER, kindColour, kindWords } from './kinds.js';
import { timeTicks, countTicks } from './charts.js';

const HEIGHT = 96;
const M = { l: 40, r: 16, t: 6, b: 17 };

/**
 * @param {{ hover: { on: Function, set: Function, get: Function }, onSlice: (slice: [number, number] | null) => void }} deps
 */
export function createTimeline({ hover, onSlice }) {
  const plot = h('div');
  const read = h('div', { class: 'dim', style: { minHeight: '1.4em' } });
  const el = h('div', { class: 'timeline body' }, plot, read);
  let last = null;
  let show = () => {};
  hover.on((i) => show(i));

  function render(state = last) {
    if (!state) return;
    last = state;
    const { events, win, slice, kinds, more } = state;
    const width = Math.max(240, plot.clientWidth || 600);
    const counted = bucketEvents(events, win);
    const { starts } = counted;
    const shown = KIND_ORDER.filter((k) => kinds.has(k));
    const sums = starts.map((_, i) => shown.reduce((a, k) => a + counted.byKind[k][i], 0));
    const x = d3.scaleTime().domain([win.from, win.to]).range([M.l, width - M.r]);
    const y = d3.scaleLinear().domain([0, Math.max(1, ...sums)]).nice(3).range([HEIGHT - M.b, M.t]);
    const svg = d3.create('svg').attr('viewBox', `0 0 ${width} ${HEIGHT}`).attr('height', HEIGHT).attr('role', 'img').attr('aria-label', 'Events over time, by kind');
    svg.append('g').attr('class', 'axis').attr('transform', `translate(0,${HEIGHT - M.b})`).call(d3.axisBottom(x).ticks(Math.max(2, Math.floor(width / 90))).tickSize(3).tickFormat(timeTicks(win)));
    svg.append('g').attr('class', 'axis').attr('transform', `translate(${M.l},0)`).call(d3.axisLeft(y).tickValues(countTicks(y)).tickSize(3).tickFormat(fmtCount));
    const w = Math.max(1, x(starts[0] + win.stepMs) - x(starts[0]) - (starts.length > 120 ? 0 : 1));
    starts.forEach((t, i) => {
      let low = 0;
      for (const k of shown) {
        const n = counted.byKind[k][i];
        if (!n) continue;
        svg.append('rect').attr('x', x(t)).attr('width', w).attr('y', y(low + n)).attr('height', y(low) - y(low + n)).attr('fill', kindColour(k));
        low += n;
      }
    });
    if (!sums.some(Boolean)) svg.append('text').attr('class', 'empty').attr('x', (M.l + width - M.r) / 2).attr('y', HEIGHT / 2).text('No events in this span.');
    const rule = svg.append('line').attr('class', 'rule').attr('y1', M.t).attr('y2', HEIGHT - M.b).attr('visibility', 'hidden');

    const indexAt = (ev) => {
      const i = Math.floor((x.invert(d3.pointer(ev, svg.node())[0]).getTime() - win.from) / win.stepMs);
      return i >= 0 && i < starts.length ? i : null;
    };
    let setting = false;
    const brush = d3
      .brushX()
      .extent([[M.l, M.t], [width - M.r, HEIGHT - M.b]])
      .on('end', (ev) => {
        if (setting || !ev.sourceEvent) return;
        if (ev.selection) {
          const a = Math.floor((x.invert(ev.selection[0]).getTime() - win.from) / win.stepMs);
          const b = Math.ceil((x.invert(ev.selection[1]).getTime() - win.from) / win.stepMs);
          onSlice([win.from + Math.max(0, a) * win.stepMs, win.from + Math.min(starts.length, Math.max(a + 1, b)) * win.stepMs]);
          return;
        }
        // a click, not a drag: the bucket under it, or the whole span again where the bucket is empty
        const i = indexAt(ev.sourceEvent);
        onSlice(i != null && sums[i] ? [starts[i], starts[i] + win.stepMs] : null);
      });
    const g = svg.append('g').attr('class', 'brush').call(brush);
    if (slice && slice[1] > win.from && slice[0] < win.to) {
      setting = true;
      g.call(brush.move, [x(Math.max(win.from, slice[0])), x(Math.min(win.to, slice[1]))]);
      setting = false;
    }
    g.on('pointermove', (ev) => hover.set(indexAt(ev))).on('pointerleave', () => hover.set(null));
    fill(plot, svg.node());

    const all = sums.reduce((a, v) => a + v, 0);
    show = (i) => {
      rule.attr('visibility', i == null ? 'hidden' : 'visible');
      if (i == null) {
        read.textContent = `${fmtCount(all)} events.${more ? ' Only the newest are loaded: narrow the span to see the rest.' : ''} Drag to narrow the time, or click a bar.`;
        return;
      }
      rule.attr('x1', x(starts[i] + win.stepMs / 2)).attr('x2', x(starts[i] + win.stepMs / 2));
      const parts = shown.filter((k) => counted.byKind[k][i]).map((k) => `${fmtCount(counted.byKind[k][i])} ${kindWords(k).toLowerCase()}`);
      read.textContent = `${fmtClock(starts[i], win.to - win.from > 26 * 3_600_000)}: ${parts.length ? parts.join(', ') : 'nothing'}`;
    };
    show(hover.get());
  }
  let width = 0;
  new ResizeObserver(() => {
    if (plot.clientWidth === width) return;
    width = plot.clientWidth;
    render();
  }).observe(plot);
  return { el, render };
}
