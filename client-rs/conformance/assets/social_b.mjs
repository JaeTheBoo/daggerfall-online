// The online overlays and the notice board, run through the JS that owns each rule: the title and glyph tables
// (src/ui/playerBadge.js), the profile icons' words, fields and bezels (src/ui/profileIcons.js), the bubble and cone
// laws (src/ui/nameLayer.js, nameCone.js), the pickup feed's and the loot banners' queues and layouts
// (src/ui/pickupFeed.js, lootBanner.js) and the notice board's words and card order (src/ui/noticeWindow.js). The crate
// dfo-ui-social's tests/social_b.rs matches them. Our own words and numbers only; no game data is read.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const src = (p) => import(new URL(`../../../src/${p}`, import.meta.url).href);

async function badges() {
  const pb = await src('ui/playerBadge.js');
  const id = await src('net/identityToken.js');
  return {
    titles: id.TITLES.map((k) => {
      const b = pb.titleBadge({ title: k });
      return b ? [k, b.text, b.rgba, b.gradient ?? [], b.edge] : [k, null];
    }),
    glyphs: id.GLYPHS.map((k) => {
      const [g] = pb.glyphBadges({ glyphs: [k] });
      return [k, g.mark, g.rgba];
    }),
    order: pb.glyphMarks({ glyphs: [...id.GLYPHS].reverse() }),
    auras: Object.keys(pb.AURA_TEXT).map((k) => [k, pb.AURA_TEXT[k], pb.AURA_PAINT[k] ?? '']),
    gradient: [0, 0.2, 0.5, 0.77, 1].map((t) => [t, pb.gradientAt(pb.TITLE_GRADIENT.penitent, t)]),
  };
}

async function icons() {
  const pi = await src('ui/profileIcons.js');
  const id = await src('net/identityToken.js');
  return id.ICONS.map((k) => [k, pi.ICON_TEXT[k], pi.ICON_ART[k]?.field ?? null, pi.ICON_ART[k]?.bezel ?? null]);
}

async function names() {
  const nl = await src('ui/nameLayer.js');
  const nc = await src('ui/nameCone.js');
  return {
    consts: [nl.BUBBLE_MS, nl.BUBBLE_HOLD, nl.BUBBLE_MAX, nl.BUBBLE_CHARS, nl.PVP_BAR_LOW],
    alpha: [-1, 0, 2000, 4500, 4600, 5250, 5999, 6000].map((a) => [a, nl.bubbleAlpha(a)]),
    text: ['hi', '   ', 'word '.repeat(30), 'x'.repeat(100), 'x'.repeat(101)].map((s) => [s, nl.bubbleSaid(s)]),
    cone: [null, 0, 17, 18, 20, 22.9, 23, 40].map((o) => [o, nc.nameConeTarget(o == null ? {} : { off: o })]),
    step: [[1, 0, 125], [0, 1, 1000], [0.5, 0.5, 10]].map(([w, t, dt]) => [w, t, dt, nc.nameConeStep(w, t, dt)]),
  };
}

async function pickups() {
  const pf = await src('ui/pickupFeed.js');
  const q = pf.createPickupQueue();
  const e = (key, count) => ({ key, name: key, count });
  const steps = [
    ['push', 0, [e('gold', 5), e('arrow', 2), e('gold', 3)]],
    ['push', 1000, [e('arrow', 1)]],
    ['tick', 2600],
    ['tick', 2900],
    ['push', 3000, ['a', 'b', 'c', 'd', 'f'].map((k) => e(k, 1))],
    ['push', 3100, [e('c', 4)]],
    ['tick', 5700],
  ];
  const out = [];
  for (const [verb, now, list] of steps) {
    if (verb === 'push') q.push(list, now);
    else q.tick(now);
    out.push([verb, now, list ?? null, q.standing(now).map((c) => [c.key, c.count, c.bumps, c.fading])]);
  }
  const layouts = [
    [100, 50, Infinity, [28, 28, 28], 3],
    [100, 50, 150, [28, 28, 28], 3],
    [100, 50, 100, [28, 28, 28], 3],
    [100, 120, 400, [28, 46], 3],
    [NaN, 40, Infinity, [], 3],
  ].map(([base, upper, lower, heights, cardGap]) => [
    base,
    upper,
    lower,
    heights,
    cardGap,
    pf.pickupFeedLayout({ base, upper, lower, heights, cardGap, count: heights.length }),
  ]);
  return {
    consts: [pf.PICKUP_FEED_MAX, pf.PICKUP_FEED_HOLD_MS, pf.PICKUP_FEED_FADE_MS, pf.PICKUP_FEED_GAP, pf.PICKUP_CARD_GAP],
    words: [
      [true, 'Gold', 40],
      [false, 'Iron Dagger', 3],
      [false, 'Arrow', 1],
    ].map(([gold, name, count]) => [gold, name, count, pf.pickupCardText({ gold, name, count }), pf.pickupCountText({ gold, name, count })]),
    steps: out,
    layouts: layouts.map((l) => l.map((v) => (Number.isFinite(v) || typeof v !== 'number' ? v : null))),
  };
}

async function banners() {
  const lb = await src('ui/lootBanner.js');
  const q = lb.createBannerQueue();
  const e = (key, tier, big = false, count = 1) => ({ key, tier, big, count });
  const shot = () => [
    q.standing().map((c) => [c.key, c.count, c.bumps, c.outMs]),
    q.pending().map((c) => [c.key, c.count]),
  ];
  const steps = [];
  const run = (verb, arg, held = true) => {
    if (verb === 'push') q.push(arg);
    else q.tick(arg, { canEnter: () => held });
    steps.push([verb, verb === 'push' ? arg : [arg, held], ...shot()]);
  };
  run('push', [e('a', 'rare'), e('b', 'legendary'), e('c', 'rare')]);
  run('push', [e('d', 'gilded', true), e('a', 'rare')]);
  run('tick', 0);
  run('push', [e('b', 'legendary')]);
  run('tick', 4500);
  run('tick', 260);
  run('push', [e('x', 'magic'), e('y', 'aetheric', true)]);
  run('tick', 100, false);
  run('tick', 7000);
  const layouts = [
    [100, null, Infinity, [50, 50]],
    [100, { top: 80, bottom: 140 }, Infinity, [50]],
    [100, null, 160, [50, 50]],
    [300, { top: 80, bottom: 140 }, 500, [62, 50]],
  ].map(([base, notice, lower, heights]) => [
    base,
    notice ? [notice.top, notice.bottom] : null,
    Number.isFinite(lower) ? lower : null,
    heights,
    lb.bannerLayout({ base, notice, lower, heights, cardGap: 8 }),
  ]);
  const honours = [
    ['title', 'founder'],
    ['title', 'penitent'],
    ['aura', 'dagonfire'],
    ['aura', 'nothing'],
  ].map(([kind, key]) => {
    const h = lb.honourEntry({ kind, key });
    return [kind, key, h ? [h.name, h.kicker, h.sub, h.tier, h.honour.rgba] : null];
  });
  return {
    consts: [lb.LOOT_BANNERS_MAX, lb.LOOT_BANNER_PENDING_MAX, lb.LOOT_BANNER_HOLD_MS, lb.LOOT_BANNER_BIG_HOLD_MS, lb.LOOT_BANNER_SLIDE_MS],
    steps,
    layouts,
    honours,
  };
}

async function board() {
  const nw = await src('ui/noticeWindow.js');
  const law = await src('net/boardLaw.js');
  const now = 1_000_000;
  const cards = nw.noticeCards({
    town: { name: 'Daggerfall' },
    rumour: [' The king is ill. ', '', 'Rats.'],
    bountyLine: true,
    gate: { subject: 'Gate', body: 'A gate.' },
    sd: { subject: 'Deep', body: 'Found.' },
    board: {
      notices: [{ id: 'n1', subject: 'Patch', body: 'b', at: 5 }],
      notes: [{ id: 'p1', subject: 'LFG', body: 'b', at: 9, guild: null }, { id: 'p2', subject: 'Join', body: 'b', at: 3, guild: { tag: 'HND' } }],
    },
    seenAt: 4,
  });
  return {
    cards: cards.map((c) => [c.key, c.seal, c.subject, c.body, !!c.isNew]),
    left: [0, 59, 3599, 3600, 7300, 86399, 86400, 200000].map((s) => [s, nw.timeLeftText(now + s, now)]),
    snippet: ['a\n\n b\nc\nd\ne', '', '\n\nx'].map((b) => [b, nw.snippetOf(b)]),
    seals: nw.NOTICE_SEALS,
    words: Object.fromEntries(Object.entries(nw.BOARD_WORDS).filter(([, v]) => typeof v === 'string')),
    writsNone: nw.BOARD_WORDS.writsNone('Wayrest'),
    guildEmpty: [nw.GUILD_BOARD_EMPTY['no-guild'], nw.GUILD_BOARD_EMPTY.shut, nw.GUILD_BOARD_EMPTY.slow, nw.GUILD_BOARD_EMPTY.none('HND')],
    law: {
      days: law.NOTE_DAYS,
      noticeDays: law.NOTICE_DAYS_MAX,
      subject: law.NOTE_SUBJECT_MAX,
      body: law.NOTE_BODY_MAX,
      lines: law.NOTE_LINES_MAX,
      buttons: law.NOTE_BUTTONS.map((k) => [k, law.NOTE_BUTTON_LABEL[k]]),
      bounty: law.BOUNTY_BOARD_LINE,
    },
    guideTitle: nw.CHAPTER_GUIDE_TITLE,
  };
}

export default async function () {
  return {
    badges: await badges(),
    icons: await icons(),
    names: await names(),
    pickups: await pickups(),
    banners: await banners(),
    board: await board(),
  };
}
