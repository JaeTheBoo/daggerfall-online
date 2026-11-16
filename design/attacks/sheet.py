"""Scratch: a labelled key-pose sheet for review. Columns are the attack's keys, rows the front, side and back views;
each cell composites the layers by their depth maps, as the game stacks them.

    python3 sheet.py <trial dir> <anim> <layer,layer> <out.png> <title>
"""
import json
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

T, anim, layers, out, title = sys.argv[1], sys.argv[2], sys.argv[3].split(','), sys.argv[4], sys.argv[5]
KEYS = ['Guard', 'Wind-up', 'Hit', 'Follow-through', 'Back to guard']
VIEWS = [(0, 'Front'), (2, 'Side'), (4, 'Back')]
SCALE = 3
BG = (70, 90, 110, 255)

ix = json.load(open(f'{T}/forgeLooks.json'))['bodies']['male']
cell = {n: ix.get('cells', {}).get(n, {}).get(anim) or ix['anims'][anim] for n in layers}
F = ix['anims'][anim]['frames']
ims = {n: np.array(Image.open(f'{T}/male/{n}_{anim}.png').convert('RGBA')) for n in layers}
zs = {n: np.array(Image.open(f'{T}/male/{n}_{anim}_z.png').convert('RGB')).astype(int) for n in layers}
RX = max(c['root'][0] for c in cell.values())
RY = max(c['root'][1] for c in cell.values())
W, H = 2 * RX + 1, RY + max(c['cell'][1] - c['root'][1] for c in cell.values())


def frame(v, f):
    o = np.zeros((H, W, 4), np.uint8)
    best = np.full((H, W), 1e9)
    for n in layers:
        (cw, ch), (rx, ry) = cell[n]['cell'], cell[n]['root']
        x0, y0 = RX - rx, RY - ry
        crop = ims[n][v * ch:(v + 1) * ch, f * cw:(f + 1) * cw]
        zc = zs[n][v * ch:(v + 1) * ch, f * cw:(f + 1) * cw]
        d = np.where(crop[..., 3] > 0, zc[..., 0] * 256 + zc[..., 1], 1e9)
        sb, oo = best[y0:y0 + ch, x0:x0 + cw], o[y0:y0 + ch, x0:x0 + cw]
        m = d < sb
        oo[m], sb[m] = crop[m], d[m]
    im = Image.alpha_composite(Image.new('RGBA', (W, H), BG), Image.fromarray(o))
    ImageDraw.Draw(im).line([(0, RY), (W, RY)], fill=(50, 65, 80, 255))
    return im.resize((W * SCALE, H * SCALE), Image.NEAREST)


try:
    font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 26)
    big = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 34)
except OSError:
    font = big = ImageFont.load_default()
CW, CH, LEFT, TOP = W * SCALE, H * SCALE, 110, 110
sheet = Image.new('RGB', (LEFT + CW * F, TOP + CH * len(VIEWS)), (30, 34, 40))
d = ImageDraw.Draw(sheet)
d.text((12, 10), title, fill=(240, 240, 240), font=big)
for f in range(F):
    d.text((LEFT + f * CW + 10, 62), f'{f + 1}. {KEYS[f]}', fill=(230, 210, 140), font=font)
for r, (v, name) in enumerate(VIEWS):
    d.text((10, TOP + r * CH + CH // 2 - 14), name, fill=(230, 210, 140), font=font)
    for f in range(F):
        sheet.paste(frame(v, f), (LEFT + f * CW, TOP + r * CH))
sheet.save(out)
print(out, sheet.size)
