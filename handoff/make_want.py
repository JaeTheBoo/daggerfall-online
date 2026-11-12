# What the bulk re-render draws: every (layer, animation) the index holds now, by set; every garment and armour piece
# drawn in the walk also drawn in the five staff animations; plus the streams' new layers (--extra, a JSON of
# {body: {set: {layer: [anims]}}}). Usage: python3 make_want.py <repo> <out.json> [--extra extra.json ...]
import json
import os
import sys

repo, out = sys.argv[1], sys.argv[2]
extras = [sys.argv[i + 1] for i, a in enumerate(sys.argv) if a == '--extra']
sys.path.insert(0, os.path.join(repo, 'tools', 'sprite-forge'))
import bpy  # noqa: E402,F401  (mathutils comes with it)
import armour  # noqa: E402
import clothes  # noqa: E402
import hair  # noqa: E402
import layers  # noqa: E402
import poses  # noqa: E402

STAFF = ['walk_staff', 'attack_staff', 'hurt_staff', 'idle_staff', 'spell']
index = json.load(open(os.path.join(repo, 'src/systems/studioArt/forgeLooks.json')))
ward = {v for n in clothes.LAYERS for v in (n, f'{n}_drape', f'{n}_plated', f'{n}_skirted', f'{n}_plated_skirted')}
sets_lower = {m.lower() for m in armour.SETS}
pieces = (*armour.PIECES, 'face', 'under')


def set_of(name):
    if name in ('body_khajiit', 'body_argonian') or name.startswith(('face_khajiit', 'face_argonian', 'beast_')):
        return 'beast'
    head, _, tail = name.rpartition('_')
    if tail in sets_lower and head in pieces:
        return 'armour'
    if name in ward:
        return 'wardrobe'
    return 'classic'


want = {}
for body, own in index['bodies'].items():
    for name, anims in own['layers'].items():
        s = set_of(name)
        got = list(anims)
        if s in ('wardrobe', 'armour') and 'walk' in got:
            got += [a for a in STAFF if a not in got]
        want.setdefault(body, {}).setdefault(s, {})[name] = got
# hair: every style and hang in every animation the bodies draw (one-handed ones aside, as for every set)
anims_all = [a for a in layers.ANIMS if a not in layers.onehand.ONEHAND]
for body in want:
    for name in hair.LAYERS:
        if any(name.startswith(f'hair_{s}') for s in hair.STYLES.get(body, ())):
            want[body].setdefault('hair', {})[name] = list(anims_all)
# the bow at rest's animations: new, so a classic run of every layer sets each cell; the rest drawn as their base is
new = {}
for body in want:
    for anim, base in poses.AT_REST.items():
        if anim not in index['bodies'][body]['anims']:
            new.setdefault(body, []).append(anim)
        for s in ('wardrobe', 'armour', 'beast'):
            for name, anims in want[body].get(s, {}).items():
                if base in anims and anim not in anims:
                    anims.append(anim)
    # bows and crossbows fall with the body now
    for name in (*layers.BOW_LAYERS, *layers.CROSSBOW_LAYERS):
        now = want[body].setdefault('classic', {}).setdefault(name, [])
        now += [a for a in ('death', 'fallen') if a not in now]
want['new'] = new
want['frames'] = dict(layers.ANIMS)
for path in extras:
    for body, sets in json.load(open(path)).items():
        for s, got in sets.items():
            for name, anims in got.items():
                now = want.setdefault(body, {}).setdefault(s, {}).setdefault(name, [])
                now += [a for a in anims if a not in now]
json.dump(want, open(out, 'w'), indent=1)
for body in index['bodies']:
    sets = want[body]
    print(body, {s: len(v) for s, v in sets.items()}, 'pairs', sum(len(a) for v in sets.values() for a in v.values()),
          'new', new.get(body))
