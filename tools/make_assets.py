#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL:
canteiro visto de cima, plaquinhas e regador animado no GIF."""
import math
import os
import random

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
F = "/usr/share/fonts/truetype/dejavu/"
SERIF_B = lambda t: ImageFont.truetype(F + "DejaVuSerif-Bold.ttf", t)
SERIF = lambda t: ImageFont.truetype(F + "DejaVuSerif.ttf", t)
SANS = lambda t: ImageFont.truetype(F + "DejaVuSans.ttf", t)

PLANTAS = [  # canteiro, nome, umidade%, estado
    ("A1", "Tomate cereja", 57, "amanhã"), ("A2", "Manjericão", 33, "hoje · 450 ml"),
    ("A3", "Alface crespa", 4, "atrasada · 750 ml"), ("B1", "Alecrim", 21, "atrasada · 600 ml"),
    ("B2", "Morango", 57, "amanhã"), ("B3", "Pimentão", 69, "tranquila"),
]


def muda(d, cx, cy, seca):
    cores = ["#a98a4b", "#b89a55"] if seca else ["#4d7c4d", "#5d8f57"]
    for i in range(6):
        ang = math.radians(i * 60 + 20)
        x, y = cx + 34 * math.cos(ang), cy + 34 * math.sin(ang)
        d.ellipse([x - 17, y - 17, x + 17, y + 17], fill=cores[i % 2])
    d.ellipse([cx - 13, cy - 13, cx + 13, cy + 13],
              fill="#b3402e" if seca else "#d9932c", outline="#8c2f20" if seca else "#b97a1c", width=3)


def cena(quadro=0):
    random.seed(532)
    img = Image.new("RGB", (820, 460), "#5d7a43")
    d = ImageDraw.Draw(img, "RGBA")
    for _ in range(500):
        x, y = random.randrange(820), random.randrange(460)
        d.ellipse([x, y, x + 4, y + 4], fill="#6b8a4f")
    d.rounded_rectangle([150, 18, 670, 78], 10, fill="#8a6238", outline="#6b4a26", width=4)
    d.text((410, 30), "Canteiro da Família", font=SERIF_B(26), fill="#fdf6e3", anchor="ma")
    d.text((410, 58), "ARA 532 · Jardinagem — verão, 2026-12-15", font=SERIF(14), fill="#f3e9d2", anchor="ma")
    # canteiro de terra com moldura de madeira
    d.rounded_rectangle([60, 96, 760, 428], 8, fill="#6b4a2e", outline="#8a6238", width=12)
    for _ in range(900):
        x, y = random.randrange(78, 742), random.randrange(114, 410)
        d.ellipse([x, y, x + 5, y + 5], fill=random.choice(["#7d5836", "#5a3d24", "#86603c"]))
    for i, (pos, nome, umidade, estado) in enumerate(PLANTAS):
        cx = 185 + (i % 3) * 225
        cy = 185 + (i // 3) * 150
        seca = umidade < 35
        muda(d, cx, cy, seca)
        # plaquinha espetada
        d.line([cx + 52, cy + 30, cx + 52, cy + 62], fill="#8a6238", width=5)
        rotulo = f"{pos} · {nome}"
        larg = max(d.textlength(rotulo, font=SERIF_B(14)),
                   d.textlength(estado, font=SANS(12))) + 18
        x0, y0 = cx + 52 - larg / 2, cy + 34
        d.rounded_rectangle([x0, y0, x0 + larg, y0 + 42], 4, fill="#e8d9b0", outline="#8a6238", width=2)
        d.text((cx + 52, y0 + 4), rotulo, font=SERIF_B(14), fill="#3d2c17", anchor="ma")
        d.text((cx + 52, y0 + 23), estado, font=SANS(12),
               fill="#b3402e" if seca else "#7a5c3e", anchor="ma")
    # regador animado sobre a alface (A3, canto superior direito)
    t = quadro / 11
    rx = 640 - 60 * math.sin(t * math.pi)
    ry = 118 - 14 * math.sin(t * math.pi)
    d.rounded_rectangle([rx, ry, rx + 62, ry + 42], 8, fill="#3d7ea6", outline="#2c5f7d", width=3)
    d.line([rx + 4, ry + 30, rx - 34, ry + 52], fill="#2c5f7d", width=8)
    d.ellipse([rx - 46, ry + 46, rx - 24, ry + 62], fill="#2c5f7d")
    d.arc([rx + 8, ry - 22, rx + 54, ry + 12], 180, 360, fill="#2c5f7d", width=6)
    if 0 < quadro < 11:
        for k in range(7):
            gx = rx - 38 + (k % 3 - 1) * 12
            gy = ry + 66 + ((quadro * 13 + k * 17) % 44)
            d.ellipse([gx - 3, gy - 5, gx + 3, gy + 5], fill="#7fb3d5")
    d.text((410, 436), "3 plantas pedindo água hoje · ≈ 1.800 ml · 127.0.0.1:5320",
           font=SERIF(14), fill="#eef3e2", anchor="ma")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(6).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets gerados: print.png, demo.gif (12 quadros)")


if __name__ == "__main__":
    main()
