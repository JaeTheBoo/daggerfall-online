"""Scratch: an attack trial as a GIF for review: front, side and back side by side, labelled, played at the game's
own timing (the frames before the hit over 0.4 s, the rest over 0.3 s, as the player's swing at Speed 50), with the
guard held before each loop. `slow` plays it at a quarter of that speed.

    python3 gif.py <trial dir> <anim> <layer,layer> <out.gif> <title> <hit frame> [slow]
"""
import json
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

T, anim, layers, out, title, hit = sys.argv[1], sys.argv[2], sys.argv[3].split(','), sys.argv[4], sys.argv[5], int(sys.argv[6])
slow = len(sys.argv) > 7 and sys.argv[7] == 'slow'
VIEWS = [(0, 'Front'), (2, 'Side'), (4, 'Back')]
SCALE = 2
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
    return im.resize((W * SCALE, H * SCALE), Image.NEAREST).convert('RGB')


try:
    font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 18)
    big = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 22)
except OSError:
    font = big = ImageFont.load_default()
CW, CH, TOP = W * SCALE, H * SCALE, 64
pics = []
for f in range(F):
    pic = Image.new('RGB', (CW * len(VIEWS), TOP + CH), (30, 34, 40))
    d = ImageDraw.Draw(pic)
    d.text((10, 6), title + ('  (quarter speed)' if slow else ''), fill=(240, 240, 240), font=big)
    for i, (v, name) in enumerate(VIEWS):
        d.text((i * CW + 10, 38), name, fill=(230, 210, 140), font=font)
        pic.paste(frame(v, f), (i * CW, TOP))
    pics.append(pic)
times = [400 / hit] * hit + [300 / (F - hit)] * (F - hit)
times = [t * (4 if slow else 1) for t in times]
times[0] += 500   # the guard held before each blow
pics[0].save(out, save_all=True, append_images=pics[1:], duration=[int(t) for t in times], loop=0)
print(out, pics[0].size, [int(t) for t in times])
