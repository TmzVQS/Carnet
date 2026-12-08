#!/usr/bin/env python3
"""Dessine l'icône de Carnet (un carnet traversé d'une courbe de pouls, fond indigo).
Produit assets/icon-1024.png, icon-256.png, icon.ico et icon.icns."""
import os, shutil, subprocess, tempfile
from PIL import Image, ImageDraw

HAUT, BAS = (0x5B, 0x6B, 0xE8), (0x34, 0x3F, 0xA8)
TRAITS = [  # polylignes, repère 108
    [(37, 31), (75, 31), (75, 77), (37, 77), (37, 31)],   # couverture
    [(45, 31), (45, 77)],                                 # dos
    [(49, 56), (55, 56), (58, 47), (62, 65), (65, 56), (71, 56)],  # pouls
]

def dessine(taille):
    k = 4; n = taille * k
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    marge, cote = round(n * 100 / 1024), round(n * 824 / 1024)
    fond = Image.new("RGBA", (cote, cote))
    d = ImageDraw.Draw(fond)
    for y in range(cote):
        t = y / (cote - 1)
        d.line([(0, y), (cote, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(HAUT, BAS)) + (255,))
    masque = Image.new("L", (cote, cote), 0)
    ImageDraw.Draw(masque).rounded_rectangle([0, 0, cote - 1, cote - 1], radius=round(cote * 0.225), fill=255)
    img.paste(fond, (marge, marge), masque)
    # la zone visible 18..90 du repère Android remplit le carré
    ech = cote / 72
    pt = lambda p: (marge + (p[0] - 18) * ech, marge + (p[1] - 18) * ech)
    d = ImageDraw.Draw(img)
    ep = 5 * ech
    for poly in TRAITS:
        pts = [pt(p) for p in poly]
        d.line(pts, fill="white", width=round(ep), joint="curve")
        for x, y in pts:
            d.ellipse([x - ep / 2, y - ep / 2, x + ep / 2, y + ep / 2], fill="white")
    return img.resize((taille, taille), Image.LANCZOS)

ici = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
dessine(1024).save(os.path.join(ici, "icon-1024.png"))
dessine(256).save(os.path.join(ici, "icon-256.png"))
dessine(256).save(os.path.join(ici, "icon.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
tmp = tempfile.mkdtemp(); jeu = os.path.join(tmp, "icon.iconset"); os.mkdir(jeu)
for s in (16, 32, 128, 256, 512):
    dessine(s).save(os.path.join(jeu, f"icon_{s}x{s}.png"))
    dessine(s * 2).save(os.path.join(jeu, f"icon_{s}x{s}@2x.png"))
subprocess.run(["iconutil", "-c", "icns", jeu, "-o", os.path.join(ici, "icon.icns")], check=True)
shutil.rmtree(tmp)
print("icônes écrites dans", os.path.normpath(ici))
