#!/usr/bin/env python3
"""Génère les images du projet (icône, .ico, bannière) : formes géométriques dessinées
à la main, aucune image tierce. Usage : python3 tools/make_assets.py  (nécessite Pillow)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets")
FONTS = os.path.join(OUT, "fonts")

# Palette : graphite + vert
BG, SURFACE, BORDER = (14, 17, 20), (22, 26, 30), (46, 53, 60)
TEXT, DIM, MUTED = (230, 232, 234), (154, 161, 169), (107, 115, 123)
GREEN = (63, 207, 142)

K = 2          # sur-échantillonnage (anti-crénelage)
U = 1024 * K   # taille de travail


def icon():
    img = Image.new("RGBA", (U, U), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    s = lambda v: int(v * K)
    box = lambda x0, y0, x1, y1: (s(x0), s(y0), s(x1), s(y1))

    # Plaque carrée, petits arrondis, filet clair
    d.rounded_rectangle(box(0, 0, 1023, 1023), s(150), fill=(18, 22, 26, 255), outline=BORDER + (255,), width=s(8))
    # Porte : carré aux angles droits
    d.rounded_rectangle(box(176, 176, 848, 848), s(36), fill=SURFACE + (255,), outline=(196, 203, 210, 255), width=s(14))
    # Quatre boulons carrés
    for x, y in ((222, 222), (770, 222), (222, 770), (770, 770)):
        d.rectangle(box(x, y, x + 32, y + 32), fill=(58, 66, 74, 255))
    cx = cy = 512
    # Cadran
    d.ellipse(box(cx - 262, cy - 262, cx + 262, cy + 262), outline=(196, 203, 210, 255), width=s(12))
    for i in range(48):
        a = math.radians(i * 7.5 - 90)
        major = i % 12 == 0
        r1, r2 = (196, 240) if major else (214, 240)
        d.line([(s(cx + r1 * math.cos(a)), s(cy + r1 * math.sin(a))), (s(cx + r2 * math.cos(a)), s(cy + r2 * math.sin(a)))],
               fill=(TEXT if major else MUTED) + (255,), width=s(10 if major else 6))
    # Repère vert à midi
    d.rectangle(box(cx - 14, cy - 300, cx + 14, cy - 272), fill=GREEN + (255,))
    # Disque central + poignée en croix (angles droits)
    d.ellipse(box(cx - 150, cy - 150, cx + 150, cy + 150), fill=(12, 15, 18, 255), outline=GREEN + (255,), width=s(10))
    d.rectangle(box(cx - 108, cy - 15, cx + 108, cy + 15), fill=TEXT + (255,))
    d.rectangle(box(cx - 15, cy - 108, cx + 15, cy + 108), fill=TEXT + (255,))
    d.rectangle(box(cx - 40, cy - 40, cx + 40, cy + 40), fill=GREEN + (255,))
    d.rectangle(box(cx - 14, cy - 14, cx + 14, cy + 14), fill=(12, 15, 18, 255))
    return img.resize((1024, 1024), Image.LANCZOS)


def font(name, size):
    p = os.path.join(FONTS, name)
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def banner(ic):
    W, H = 1280, 640
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    for x in range(0, W, 64):       # fine grille technique
        d.line([(x, 0), (x, H)], fill=(18, 22, 26))
    for y in range(0, H, 64):
        d.line([(0, y), (W, y)], fill=(18, 22, 26))
    big = ic.resize((340, 340), Image.LANCZOS)
    img.paste(big, (150, 150), big)
    d.text((570, 168), "Coffre", font=font("IBMPlexSans-SemiBold.ttf", 112), fill=TEXT)
    d.text((574, 308), "Vos mots de passe, dans un seul fichier.", font=font("IBMPlexSans-Regular.ttf", 32), fill=DIM)
    d.rectangle((574, 372, 634, 376), fill=GREEN)
    x = 574
    f = font("IBMPlexMono-Regular.ttf", 22)
    for label in ("fichier clé", "argon2id", "chacha20-poly1305"):
        w = d.textlength(label, font=f)
        d.rounded_rectangle((x, 410, x + w + 36, 456), 6, outline=BORDER, width=2, fill=SURFACE)
        d.text((x + 18, 421), label, font=f, fill=TEXT)
        x += w + 36 + 14
    d.text((574, 490), "Windows · Linux     Rust     GPL-3.0", font=font("IBMPlexSans-Regular.ttf", 24), fill=MUTED)
    return img


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    ic = icon()
    ic.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, "icon.png"))
    ic.save(os.path.join(OUT, "icon.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    banner(ic).save(os.path.join(OUT, "banner.png"))
    ic.resize((512, 512), Image.LANCZOS).save("/tmp/icon512.png")
    print("assets générés")
