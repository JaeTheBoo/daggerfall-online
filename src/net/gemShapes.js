// @ts-check
// Written by tools/gemShapes.mjs from the special gems' pictures (public/art/special-gems/): each one's width, then a
// base-32 number for each of its lines, a bit a pixel. src/net/chipStone.js reads them.

/** Each gem's outline, by its id. @type {Readonly<Record<string, string>>} */
export const GEM_SHAPES = Object.freeze({
  'blue-topaz':
    '22 1o0 3s0 fu0 vv0 1vvg 3vvg 7vvo 7vvo fvvs vvvs vvvu 1vvvu 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv vvvv 7vvu fvg',
  'heliodor':
    '21 1s00 7vg0 7vs0 fvv0 fvvs fvvu vvvv vvvv vvvv 1vvvu 1vvvu 1vvvu 1vvvu 1vvvs vvvs vvvs fvvo 7vvs 3vvo 1vvo vv0 7s0',
  'moss-agate':
    '20 3v00 7vu0 7vu0 fvv0 fvv0 fvvg fvvg fvvg fvvo vvvo vvvs vvvs vvvu fvvu fvvv vvv vvv fvv 7vu 1vu fs 3o',
  'tourmaline':
    '18 3o0 7u0 fv0 vvo 1vvs 3vvs 3vvs 7vvu 7vvu 7vvu 7vvu 7vvv 7vvv 7vvv 7vvv 7vvv 7vvu 7vvs 7vvs 1vvo fvg 1v0',
  'tektite': '22 3u00 fve0 vvvo vvvo vvvg 7vvu 33vvv 3vvvv 3vvvv 1vvvv 1vvvv 1vvvv 1vvvu vvvs fvvs 7vvo 3vvo 1vv0 fm0',
  'carnelian': '17 s0 1u0 3v0 fvg vvo vvs 1vvs 1vvu 1vvu 1vvu 3vvu 3vvu 3vvu 3vvu 1vvv vvv fvv fvv 7vu 3vs 1vo 70',
  'pyrope': '22 7vvg fvvo 1vvvs 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu vvvs fvvo 7vvg',
  'cryolite': '15 c0 u0 1u0 1v0 3v0 3vg 7vo 7vo 7vs fvu fvu fvu fvv vvv vvv vvv vvv vvv vvv fvv 7vu fo',
  'fulgurite': '21 o 1s 3u 7v 7v vu vu 1vs 3vg 7vg fvg vv0 vs0 1vo0 fvo0 fv00 vv00 1vu00 1vs00 1vo00 v000 e000',
  'adamite': '22 c0 60u0 7vvg vvvo 3vvvo 3vvvo 1vvv0 1vvvb 1vvvv 1vvvv 1vvvu 1vvvv vvvv fvvs 7vvs 3vvo v7g',
  'charoite': '22 vs0 7vv0 fvvo vvvs 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu vvvs fvvo 3vvg vs0',
  'fire-opal': '22 vs0 3vv0 fvvo vvvs 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvvo 3vv0 fs0',
  'labradorite': '15 3vg vvs vvs vvu vvv vvv vvv vvv fvv fvv fvv fvv fvv fvv fvv fvv 7vv 7vu fvu fvu 7vs 3u0',
  'bloodstone':
    '22 7s00 fv00 vvg0 vvs0 1vvu0 1vvv0 1vvvg 1vvvs 1vvvs 3vvvu 3vvvu 3vvvu 3vvvv 1vvvv 1vvvv vvvv fvvv 7vvu 1vvs 1vo',
  'zircon': '22 fo0 1vu0 7vvg fvvg vvvo vvvs 1vvvu 3vvvu 3vvvv 1vvvv vvvv fvvu 7vvo 7vvo 1vvg 3s0',
  'aquamarine': '22 vs0 3vv0 fvvo vvvs 1vvvu 3vvvv 1vvvu vvvs fvvo 3vv0 vs0',
  'lapis-lazuli':
    '22 3vv0 7vv0 fvv0 vvvg vvvo 1vvvs 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv 1vvvu 1vvvu fvvs 3vvo vvg fu0 fu0 3s0',
  'dioptase':
    '22 1000 7g00 fo00 vs00 1vu00 1vu00 3vvg0 3vvvg 3vvvo 3vvvo 3vvvs 3vvvs 1vvvs 1vvvs vvvu vvvv fvvv 7vvv 7vvv 7vvu 3vu0 f00',
  'amethyst':
    '21 1o0 3s0 7u0 fu0 vv0 1vvg 1vvo 3vvs 7vvu fvvu vvvv 1vvvv 1vvvv 1vvvv 1vvvv 1vvvu 1vvvs 1vvvo vvvg vvu0 fvs0 3vo0',
  'kunzite': '18 7g fs vu vu 1vv 3vv 3vu 7vu fvs fvs vvo 1vvg 1vvg 3vv0 7vv0 7vu0 7vs0 7vs0 7vo0 3vo0 vg0 700',
  'celestite': '22 vv0 3vvg 7vvo fvvo vvvs 1vvvs 1vvvs 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv 1vvvu vvvs 1v48',
  'black-opal': '15 3g 7o 7s fu vv vv 1vu 1vu 1vs 1vo 3vo 3vo 3vg 7vg 7v0 fv0 fu0 vs0 vs0 fo0 7g0 300',
  'hawks-eye':
    '18 3vvs 7vvu 7vvu 7vvu 7vvv 7vvv 7vvv 7vvu 7vvu 7vvu 7vvu 7vvu 7vvu 7vvu 7vvu 7vvu 7vvu 3vvu 3vvu vvv vvv 7vs',
  'kyanite': '22 34 fu vv 3vu 7vs fvo 1vu0 3vs0 7vg0 vv00 vo00 1v000 3o000 0',
  'fluorite':
    '22 1s0 fs0 1vs0 7vu0 vvv0 3vvv0 3vvvg 3vvvg 1vvvo 1vvvo 1vvvs vvvs vvvu fvvu fvvv fvvv 7vvv 7vvv 3vvu 1vvu 1vvs vv0',
  'thunderegg':
    '22 fg0 3vu0 7vvg fvvo vvvs vvvu 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvu 1vvvu 1vvvs vvvo fvvg 7vv0 1vu0',
  'blue-lace-agate':
    '19 vs0 3vvg 3vvs 7vvu 7vvu 7vvu 7vvu 7vvu fvvu fvvu fvvu fvvu fvvu fvvu fvvv fvvv fvvv 7vvv 7vvv 3vvv vvv 1vs',
  'howlite': '22 1s 7vu 1vvv 7vvv vvvv 1vvvv 1vvvv 3vvvv 3vvvv 3vvvv 3vvvs 1vvvg 7o00',
  'hematite': '22 1v0 7vg vvo 3vvs fvvs vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv 1vvvv vvvv 7vvv 1vvu 7vs fo',
  'plume-agate':
    '22 co0 1vvg 3vvs fvvs vvvu 1vvvu 3vvvu 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv vvvu vvvs 7vvo 3vvg 3vv0',
  'smoky-quartz': '11 30 7g 7o fo fs fs fs fs fs fs fs fs vs vs vu 1vu 1vu 1vv 1vv 1vv vv 7s',
  'almandine':
    '19 e00 v00 1vo0 7vvg fvvs fvvu fvvu 7vvv 3vvv 3vvv 1vvv 3vvv 3vvu 3vvu 3vvu 3vvs 3vvs 1vvs vvs fvs 3vg f0',
  'pietersite': '20 e0 v0 1vg 1vo 3vo 7vs fvs vvu vvu 1vvu 3vvu 7vvu 7vvv fvvv fvvv vvvv vvvv vvvv vvvv vvvv vvu 1vs',
  'dragons-blood-jasper':
    '22 3o0 vs0 3vv0 fvvg vvvo 1vvvs 1vvvu 3vvvv 3vvvv 3vvvv 3vvvu 1vvvu vvvs fvvs 3vvo 1vvg fv0 3s0',
  'sphalerite':
    '22 1vo00 1vvvo 3vvvs 3vvvu 3vvvu 3vvvu 3vvvu 3vvvu 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv 1vvvu vvvu vvs',
  'leopardskin-jasper': '22 vs0 7vv0 fvvo vvvs 1vvvu 1vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvvo 3vvg fs0',
  'rutilated-quartz': '22 vs0 7vvg fvvo vvvs 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu vvvs fvvo 7vvg vs0',
  'peridot': '22 7g 7vs 7vvs 1vvvs 1vvvs 3vvvu 3vvvu 3vvvu 3vvvu 1vvvv 1vvvv 1vvvv 1vvvv vvvv vvvu vvvs fvu0 7e00',
  'red-coral': '22 3g006 3s00f 3v00v 3vg1u 1vo3s fo7o 3ufg 3vv0 1vv0 vu0 fs0 fs0 7s0 7s0 7s0 3o0',
  'cloud-agate': '22 vs0 3vvg fvvo vvvs 1vvvu 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu vvvu fvvs 3vvg fu0',
  'tigers-eye': '22 1vvvo 3vvvs 1vvvu 1vvvu vvvv 7vvv 7vvv 1vvu vvs',
  'desert-rose': '22 1g00 1v00 1vo0 fvu0 fvu0 1vvvg 3vvvo 3vvvv 1vvvv vvvu 3vvs 1vvg 1vvg 1vv0 1vu0 2fu0 7g0',
  'aventurine':
    '22 1fu0 1vvg 3vvo 3vvs 7vvu 7vvu fvvv fvvv vvvv vvvv 1vvvu 3vvvs 3vvvg 3vvs0 1vvo0 1vu00 3vo00 3vg00 1u000',
  'hemimorphite': '22 700 vo0 fvs0 vvv0 3vvvg 3vvvg 1vvvg 1vvvs 1vvvu 3vvvv 3vvvv 1vvvv vvvu fvvu fvvs 7vvg 3vv0',
  'sardonyx': '17 1u0 7vg fvo vvs vvs 1vvu 1vvu 1vvv 3vvv 3vvv 3vvv 3vvv 3vvv 3vvv 1vvv 1vvu 1vvu vvs vvs fvo 7vg 1u0',
  'snowflake-obsidian': '22 3vg fvvo 3vvvu 3vvvu 3vvvu 3vvvu 3vvvu 3vvvv 3vvvv 1vvvv 1vvvv 7vu6 fg0',
  'larimar': '22 1vvvg 1vvvo 1vvvo 1vvvo 1vvvs 3vvvs 3vvvu 3vvvu 1vvvv 1vvvv vvvu vvvs fvvo fvv0 7vs0 1vg0 700',
  'serpentine':
    '22 fo0 3vv0 7vvg fvvo vvvs 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvvo 7vvg 3vv0 fo0',
  'blue-chalcedony':
    '22 1v0 3vvg 7vvg 7vvo fvvs vvvs 1vvvu 1vvvv 3vvvv 3vvvu 3vvvu 1vvvu 1vvvs 1vvvs 1vvvo vvv0 7vg0 1o00',
  'mahogany-obsidian':
    '22 7vg 1vvs 7vvu fvvu vvvv 1vvvv 1vvvv 3vvvv 3vvvv 3vvvv 3vvvu 3vvvu 1vvvs 1vvvs vvvo fvv0 1vg0',
  'fire-agate': '22 3o vs 3vu fvu 1vvv 7vvv vvvv 1vvvv 3vvvu 3vvvu 1vvvu vvvs fvvs 7vvo 1vv0 7s0',
  'iceland-spar': '23 vvvo 1vvvo 7vvvs 7vvvs 7vvvs 7vvvs 3vvvu 3vvvu 3vvvu 3vvvu 1vvvu 1vvvv 1vvvv 1vvvv vvvu vvvu 1vs',
  'ocean-jasper':
    '22 fu0 3vvg 7vvo fvvs vvvs 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvvo 3vvg fs0',
  'chiastolite': '20 1u0 3v0 7v0 fvg vvo 1vvs 3vvu 3vvu fvvv vvvv vvvv fvvv fvvv 7vvu 3vvs 1vvs vvo vvg fv0 7u0 1s0 o0',
  'sodalite':
    '20 3o0 3vvo vvvu vvvu vvvu vvvv vvvv vvvv vvvv vvvv vvvu vvvu vvvu vvvu vvvu vvvu fvvs 7vvs 3vvo 1vvo vv0 e00',
  'phantom-quartz': '8 8 s 1u 3u 7v 7v 7v 7v 7v 7v 7v 7v 7v 7v 7v 7v 7v 3v 3v 1u s o',
  'pyrite':
    '20 1s0 fu0 7vvg vvvs vvvv vvvv vvvv vvvv vvvv vvvv fvvv fvvv fvvv fvvv fvvv fvvv fvvv 7vvv 1vvu vvg fs0 300',
  'titanite': '14 40 60 60 e0 e0 e0 u0 vs 1vo fvu fvu fvv fvu fvu fvs fvs fvs fvo fvg 7vg 3vg 1g0',
  'selenite': '22 bs0 1vvv 3vvv 7vvu fvvs vvvo 1vvvg 3vvv0 vu0',
  'rhodonite': '22 fo0 3vs0 fvvo vvvs 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvv0 30o0',
  'iolite':
    '21 fo0 1vv0 3vvg 7vvo fvvs vvvu vvvu vvvu 1vvvv 1vvvv 1vvvv 1vvvv 1vvvv 1vvvv vvvu vvvu vvvu fvvs 7vvo 3vvg 1vv0 fo0',
  'staurolite': '16 3v0 3v0 3v0 3v0 3v0 1v0 1v0 1v0 vvu 1vvv 1vvv 1vvv 1vvv 1vvv 1v0 1v0 1v0 1v0 1v0 1v0 1v0 1v0',
  'apatite':
    '22 1ug 1vvo 1vvs 3vvs fvvs vvvu vvvu vvvu 1vvvu 1vvvv 1vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvu 3vvvu 1vvvu 7vvs',
  'pyrrhotite': '22 1v0 fvo vvs 1vvu 3vvv 7vvv 7vvu fvvs vvvo 1vvvo 1vvvo 1vvvg 3vvv0 3vvu0 3vvo0 1vv00 1s000',
  'hydrophane-opal':
    '22 vo 1vvs 3vvu 3vvu 7vvv 7vvv fvvv fvvv vvvv vvvv vvvv 1vvvu 3vvvu 3vvvu 1vvvu 1vvvs vvvs vvvs fvvo 7o00',
  'alexandrite':
    '22 fvv0 1vvvs 1vvvu 3vvvu 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvv 1vvvu vvvu 7vvg',
  'angelite': '22 1u00 7vg0 fvo0 vvu0 vvvg 1vvvo 3vvvu 3vvvv 3vvvv 3vvvu 3vvvs 1vvvs u7vo fg',
  'benitoite': '18 f00 fv0 vv0 1vvg 3vvo 7vvs 7vvs 3vvu 3vvv 1vvv 1vvv vvu vvu fvu 7vu 7vs 3vs 1vo vg v0 e0 40',
  'ammolite': '22 fo0 3vv0 fvvg vvvo 1vvvs 1vvvu 3vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu vvvs fvvo 3vvg vs0',
  'cats-eye':
    '22 vs0 3vv0 7vvg fvvo vvvs 1vvvu 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvu 1vvvu 1vvvu vvvs fvvo 7vvg 3vv0 vo0',
  'sunstone':
    '21 1vg0 7vs0 fvv0 vvvg vvvo 1vvvs 1vvvs 1vvvu 1vvvu 1vvvv 1vvvv 1vvvv vvvv vvvv fvvv fvvv 7vvu 3vvu 1vvu vvs 7vo 1v0',
  'orpiment': '22 1v00 3vvs0 3vvvs 3vvvu 3vvvv 3vvvv 1vvvv 1vvvu 1vvvu vvvu fvvs 7vvs 7vvo 1vv0 fo0',
  'star-garnet':
    '22 fo0 3vv0 7vvg fvvo vvvs 1vvvu 1vvvu 1vvvu 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 3vvvv 1vvvu 1vvvu 1vvvs vvvs fvvo 7vvg 1vv0 fo0',
  'adularia': '13 f0 vo 1vs 3vs 3vu 7vu 7vu 7vv 7vv 7vv 7vv 7vv 7vv 7vv 3vv 3vv 3vv 3vu 1vu vs vs 7g',
  'ametrine': '22 f00 vo0 1vs0 fvv0 1vvvo 3vvvu 3vvvu 3vvvv 1vvvv 1vvvu fvvs 7vvg 1vv0 1g0',
  'jet': '22 g 1vo fvvs fvvs fvvu fvvs 1vvvu 3vvvv 3vvvv 3vvvv 3vvvu 1vvvs fvvo 7vs0',
});
