// More inputs for the peers family's laws (relay.laws.mjs), by law name: each one a law's whole input.
const ROW = { id: 'bbbb-0001', name: 'Bran', title: 'warden', ts: [1234, 3], glyphs: ['sprout', 'dev', 'sprout', 'cog'], au: 'dagonfire', ak: 'ab0cb', fx: 'a0d', pi: 'twinmoons', rb: [3, 7], lv: 50, gt: 'AB12', hn: 'Hlaalu', hc: 'Ysolde', hb: 1, hg: 2, sub: 'acct-0002' };

export const SEEDS = {
  validChatItems: [
    [{ name: 'Sword', q: 1 }],
    [{ a: 1 }, { b: 'é\u0001"\\' }, { c: [1.5, -0, 1e21, 1e-7, 123456789012] }, { d: { e: null, f: true } }],
    [{ big: 'x'.repeat(6130) }],
    [{ big: 'x'.repeat(4000) }, { big: 'y'.repeat(4180) }],
    [{ ['k'.repeat(128)]: 1 }],
    [{ big: '\n'.repeat(3060) }],
    [{ big: '😀'.repeat(3060) }],
  ],
  validRoll: [
    { n: 3, m: 8, k: -1, dice: [1, 8, 5], total: 13 },
    { n: 10, m: 1000, k: 1000, dice: [1, 2, 3, 4, 5, 6, 7, 8, 9, 1000], total: 2045 },
    { n: 1, m: 2, k: -1000, dice: [2], total: -998 },
    { n: 1, m: 100, k: 0, dice: [100], total: 100 },
    { n: 2, m: 6, k: 0, dice: [6, 6], total: 12 },
    { n: 4, m: 4, k: 2, dice: [1, 1, 1, 1], total: 6 },
  ],
  validLiveEvent: [{ kind: 'newera', at: 9007199254740991 }, { kind: 'rocket', at: 1 }],
  mutedUntilOf: [{ until: 0 }, { until: 9007199254740991 }, { t: 'muted', until: 1700000000000 }],
  readBadge: [ROW, { title: 'champion', ts: [4294967295, 9999], glyphs: ['coldharbour'] }, { title: 'highmaster', ts: [0, 0] }, { title: 'founder', ts: [1, 2], glyphs: 'sprout' }],
  readAura: [ROW, { au: 'vampirichaze' }, { au: 'eternal' }, { au: 'radiance' }, { au: 'firstlight' }, { au: 'aetherwings' }],
  readArmory: [ROW, { ak: 'aaaaa' }, { ak: 'bbbbb' }, { ak: '00c00' }, { ak: '00d00' }, { ak: '0000a' }, { ak: 'b0000' }, { ak: '0b0b0' }],
  readEffects: [ROW, { fx: 'abc' }, { fx: 'ddd' }, { fx: '00a' }, { fx: 'c00' }, { fx: '0b0' }, { fx: 'dcb' }],
  readIcon: [ROW, { pi: 'guildcrest' }, { pi: 'tallowskull' }, { pi: 'whitegold' }, { pi: 'aurbis' }, { pi: 'lexicon' }],
  readRibbon: [ROW, { rb: [0, 15] }, { rb: [15, 0] }, { rb: [1, 2] }, { rb: [10, 4] }, { rb: [0, 1] }, { rb: [14, 15] }],
  readHouse: [
    ROW,
    { hn: 'Hlaalu' },
    { hn: 'of Sentinel', hb: 1 },
    { hn: "Dres-Tel'Vos" },
    { hn: 'Ébène', hc: 'Åsa', hg: 20 },
    { hn: 'Ысолда', hc: 'Ян' },
    { hn: 'Redoran', hc: 'Bran Ap', hb: 1, hg: 3 },
    { hn: 'A'.repeat(24), hc: 'B'.repeat(20) },
    { hn: 'Indoril', hg: 2 },
  ],
};
