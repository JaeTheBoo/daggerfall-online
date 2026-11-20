// More inputs for the core family's laws (relay.laws.mjs), by law name: each one a law's whole input.
const POSE = { x: 1234.5, y: -12.25, z: -98765.125, yaw: 7.5, pitch: -0.3 };

export const SEEDS = {
  validPose: [
    { ...POSE, mv: 2, wd: true, an: 70000.9, as: 3.7, am: 'y', sr: 0, cn: 12.5, cr: 9, ce: 2, ar: 3, fk: 5.9 },
    { ...POSE, yaw: -1e6, rd: 1, rv: 9, hs: 1, rc: 4096, lh: 1, ah: 0.5, wb: 2, dd: true, hl: 1, lt: 300, lc: 1 },
    { ...POSE, rd: 3, rv: 2.5, hs: 0, rc: 6881280, wb: 1.9, dd: 1, lt: 1, cv: 9 },
    { ...POSE, hk: 3, hp: [1, 2, 3], hb: 99, hq: 50.5, hu: 2, xk: 1, xp: [-5.5, 10, 268435456], xh: 0 },
    { ...POSE, hk: 3, hp: [1, 2e5, 3], hu: 1, uq: 101, xk: 4, xp: [1, 2, 3], xh: 500 },
    { ...POSE, cl: 3, cw: 10, ck: 2, cy: -600, cd: 600 },
    { ...POSE, cl: 3, cw: 'x', ck: 9, cy: 1, cd: 1 },
    { ...POSE, cl: 3, ck: 8, cy: 601, cd: 0 },
    { ...POSE, cl: 1.5, cw: -4 },
    { ...POSE, st: 40, pl: [255, 1.005, -7.999, 0.125], ab: ['owner-1', 7, 1.005, -99.995, 0] },
    { ...POSE, st: 41, pl: [256, 1, 2, 3], ab: ['', 0, 0, 0, 0] },
    { ...POSE, pl: [0, 8, 8.01, 0], ab: ['o'.repeat(64), 8, 0, 0, 0] },
    { ...POSE, ga: 11, gb: 4095, gm: 15, ts: 16777215, fy: -100000, jp: 255, tv: 100 },
    { ...POSE, ga: 0, gb: 15, gm: 3, ts: 16777216, fy: 100001, jp: 0, tv: 1 },
    { ...POSE, ga: 1, gb: 16, gm: 16, ts: -1, fy: 0.5, jp: 1, tv: 2 },
  ],
  validLook: [
    { race: 'DarkElf', gender: 'female', faceIndex: 12.7, class: '  Spell-sword  ', eo: 40, lg: 1, hc: 1, items: [] },
    { race: 'Wood Elf', gender: 'Female', class: 'bad class!', eo: 3.2, lg: 5, hc: true },
    { race: 'Nord', class: 'Arse Kicker', items: [{ templateIndex: 102, group: 'Armor', equipSlot: 3, material: 0x209, ap: [102, 0x200, 2] }] },
    {
      race: 'Khajiit',
      items: [
        { templateIndex: 118, group: 'Weapons', equipSlot: 19, material: 5, glow: 'fire2', ap: [119, 3, 0] },
        { templateIndex: 513, group: 'Weapons', equipSlot: 21, glow: 'arcane1', ap: [127, 9, 0] },
        { templateIndex: 108, group: 'Armor', equipSlot: 8, ap: [108, 0x100, 1] },
        { templateIndex: 108, group: 'Armor', equipSlot: 8, ap: [108, 0x100, 0] },
        { templateIndex: 104, group: 'Armor', equipSlot: 9, dye: 5000, variant: 3, ap: [104, 0, 1] },
        { templateIndex: 104, group: 'Armor', equipSlot: 9, ap: [104, 0x103, 6] },
        { templateIndex: 130, group: 'Weapons', equipSlot: 20, glow: 'gilded2', ap: [129, 0, 0] },
        { templateIndex: 500, group: 'Hats', equipSlot: 1 },
        { templateIndex: 102, group: 'Armor', equipSlot: 27 },
      ],
    },
    { race: 'Breton', class: 'Knight', items: Array.from({ length: 30 }, (_, i) => ({ templateIndex: 200 + i, group: 'MensClothing', equipSlot: i % 27 })) },
  ],
  sanitizeName: ['  Ysolde  ', 'Bran\u0007theéBold', 'x'.repeat(30), 'Adm1n', 'TheArse', 'Wankers', 'Snigger', 'Cocky', 'Dickens', 'Ｆｕｃｋ', 'Dumb_Ass', 'Mod', 'Moddy'],
  nameAllowed: ['Ysolde', 'Arsé', 'Ａｓｓ', 'b1tch', 'Sh1thead', 'theass', 'assx', 'asses', 'Assassin', 'Scunthorpe', 'Ｍｏｄ', 'ﬁｓｔ', 'knobbed', 'sssshit', 'Ⓢⓗⓘⓣ', 'Θeo', '', '   '],
  sanitizeChat: ['f u c k this', 'a s s', 'you  are an arse', '¡arse!', '@ss and $hit', 'Ⓢⓗⓘⓣ happens', 'class assassin pass', '👍🏽 ok ‍', '😀'.repeat(130), 'cocksucker!', 'Shiiiit'],
  visibleText: ['á̂̃̄b', '‮⁦x⁩', '👩‍🚀 and 👍‍', '#️⃣ x︎', 'tab\there\r\n', '\u0085\u009fz', '\u{E0041}tag\u{E0100}'],
  maskText: ['f u c k you', 's.h.i.t', 'what the shit!!', '|arse|', '(ock', 'pr1ck!', 'Ⓢⓗⓘⓣ', 'spicy titter', 'motherfucker', 'a b c d e f', '123 456', 'ass-hat assx 4ss'],
  textCaught: ['f u c k you', 'nice and clean', 'what the shit', 'Ａｒｓｅ', 'p.i.s.s off', 'b1tch please', 'snigger', 'class assassin', 'whores', 'motherfucker', 'w a n k e r s'],
};
