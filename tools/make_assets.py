#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 139 com PIL,
refletindo o verde profundo de vidro com neon verde e a célula."""
import math
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) else ImageFont.load_default()

FUNDO = (4, 21, 10)
VERDE = (34, 197, 94)
VERDE2 = (74, 222, 128)
TEXTO = (236, 253, 245)
MUTED = (134, 199, 154)
VIDRO = (8, 42, 26)
BORDA = (36, 110, 66)

def fundo_gradiente(w, h):
    img = Image.new("RGB", (w, h), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(h):
        t = i / h
        d.line([(0, i), (w, i)], fill=(int(3 + 6 * t), int(19 + 24 * t), int(10 + 14 * t)))
    d.ellipse([w - 420, -260, w + 180, 300], fill=(22, 163, 74, 54))
    d.ellipse([-260, h - 240, 320, h + 220], fill=(34, 197, 94, 36))
    return img

def celula(d, caixa, vegetal=False, destaque=None):
    x0, y0, x1, y1 = caixa
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    if vegetal:
        d.rounded_rectangle(caixa, radius=44, fill=(21, 128, 61, 90), outline=VERDE2, width=7)
        d.rounded_rectangle([x0 + 20, y0 + 20, x1 - 20, y1 - 20], radius=36,
                            fill=(34, 197, 94, 36), outline=(134, 239, 172), width=3)
    else:
        d.ellipse(caixa, fill=(34, 197, 94, 40), outline=VERDE2, width=5)
    # vacúolo
    if vegetal:
        d.ellipse([cx + 40, cy - 86, cx + 238, cy + 86], fill=(56, 189, 248, 90),
                  outline=(125, 211, 252), width=3)
    else:
        d.ellipse([cx + 128, cy + 62, cx + 216, cy + 132], fill=(56, 189, 248, 90),
                  outline=(125, 211, 252), width=3)
    # núcleo
    nx, ny = (cx - 130, cy - 16) if vegetal else (cx - 30, cy - 10)
    cor_nucleo = (167, 139, 250) if destaque == "nucleo" else (124, 58, 237)
    d.ellipse([nx - 66, ny - 66, nx + 66, ny + 66], fill=cor_nucleo, outline=(196, 181, 253), width=4)
    d.arc([nx - 36, ny - 8, nx, ny + 34], 180, 360, fill=(237, 233, 254), width=5)
    d.arc([nx, ny - 8, nx + 36, ny + 34], 0, 180, fill=(237, 233, 254), width=5)
    d.ellipse([nx - 15, ny - 42, nx + 15, ny - 12], fill=(91, 33, 182))
    # mitocôndrias
    for mx, my in [(cx + 150, cy - 118), (cx - 196, cy + 108)]:
        d.rounded_rectangle([mx - 54, my - 30, mx + 54, my + 30], radius=30,
                            fill=(234, 88, 12), outline=(253, 186, 116), width=3)
        for i in range(3):
            d.arc([mx - 38 + i * 26, my - 12, mx - 12 + i * 26, my + 14],
                  180, 360, fill=(255, 237, 213), width=4)
    # cloroplastos ou lisossomo
    if vegetal:
        for mx, my in [(cx - 212, cy - 128), (cx + 196, cy - 140), (cx - 206, cy + 128)]:
            d.rounded_rectangle([mx - 50, my - 27, mx + 50, my + 27], radius=27,
                                fill=(22, 163, 74), outline=(134, 239, 172), width=3)
            d.line([(mx - 32, my), (mx + 32, my)], fill=(220, 252, 231), width=4)
    else:
        d.ellipse([cx - 212, cy - 92, cx - 152, cy - 32], fill=(234, 179, 8),
                  outline=(253, 230, 138), width=3)
    # golgiense
    for i in range(3):
        d.arc([cx + 58 + i * 10, cy + 96 + i * 20, cx + 158 - i * 10, cy + 142 + i * 20],
              200, 340, fill=(244, 114, 182), width=7)
    # ribossomos
    for rx, ry in [(cx - 96, cy - 132), (cx + 66, cy - 150), (cx + 226, cy - 30),
                   (cx - 116, cy + 138), (cx - 248, cy + 30)]:
        d.ellipse([rx - 8, ry - 8, rx + 8, ry + 8], fill=(253, 164, 175))

def cartao(d, caixa, raio=22):
    d.rounded_rectangle(caixa, radius=raio, fill=VIDRO + (215,), outline=BORDA, width=2)

def desenhar_print():
    W, H = 1280, 800
    img = fundo_gradiente(W, H)
    d = ImageDraw.Draw(img, "RGBA")
    d.rounded_rectangle([48, 40, 116, 108], radius=18, fill=VERDE)
    d.text((82, 74), "139", font=fonte(26, True), fill=(5, 46, 22), anchor="mm")
    d.text((136, 48), "Biologia Essencial", font=fonte(36, True), fill=TEXTO)
    d.text((138, 92), "células, corpo humano e ecossistemas · local e privado",
           font=fonte(19), fill=MUTED)
    for i, rotulo in enumerate(["Célula animal", "Célula vegetal"]):
        x = 884 + i * 176
        ativo = i == 0
        d.rounded_rectangle([x, 52, x + 164, 96], radius=22,
                            fill=VERDE2 if ativo else VIDRO, outline=BORDA, width=2)
        d.text((x + 82, 74), rotulo, font=fonte(16, ativo),
               fill=(5, 46, 22) if ativo else TEXTO, anchor="mm")
    cartao(d, [48, 136, 1232, 540], 28)
    celula(d, [92, 168, 772, 508], vegetal=False, destaque="nucleo")
    d.text((824, 196), "Núcleo", font=fonte(34, True), fill=TEXTO)
    d.text((824, 242), "a biblioteca e a diretoria", font=fonte(20, True), fill=VERDE2)
    linhas = ["Guarda o DNA e comanda a", "célula: decide quais proteínas",
              "serão produzidas. Clique nas", "peças para conhecer cada",
              "organela — e troque para a", "célula vegetal para ver o que",
              "aparece de novo."]
    for i, linha in enumerate(linhas):
        d.text((824, 288 + i * 30), linha, font=fonte(19), fill=MUTED)
    cartao(d, [48, 564, 1232, 752])
    d.text((80, 586), "CADEIA ALIMENTAR INTERATIVA", font=fonte(17, True), fill=(187, 247, 208))
    elos = [("capim", "produtor", "10.000"), ("gafanhoto", "herbívoro", "1.000"),
            ("sapo", "carnívoro", "100"), ("cobra", "topo", "10")]
    for i, (nome, papel, energia) in enumerate(elos):
        x = 80 + i * 292
        d.rounded_rectangle([x, 622, x + 240, 716], radius=16, fill=(4, 21, 10, 170), outline=BORDA, width=2)
        d.text((x + 120, 644), nome, font=fonte(22, True), fill=TEXTO, anchor="mm")
        d.text((x + 120, 672), papel, font=fonte(15), fill=MUTED, anchor="mm")
        d.text((x + 120, 698), energia, font=fonte(22, True), fill=VERDE2, anchor="mm")
        if i < 3:
            d.text((x + 266, 668), "→", font=fonte(30, True), fill=VERDE2, anchor="mm")
    img.save(os.path.join(ASSETS, "print.png"))

def desenhar_gif():
    W, H = 960, 540
    quadros = []
    for f in range(30):
        t = f / 29
        img = fundo_gradiente(W, H)
        d = ImageDraw.Draw(img, "RGBA")
        d.text((44, 34), "ARA 139 · Biologia Essencial", font=fonte(30, True), fill=TEXTO)
        if t < 0.5:
            d.text((44, 76), "célula animal: clique nas organelas", font=fonte(20), fill=MUTED)
            cartao(d, [36, 116, 924, 500], 24)
            celula(d, [170, 140, 790, 476], vegetal=False, destaque="nucleo")
        else:
            d.text((44, 76), "célula vegetal: cloroplasto e parede aparecem", font=fonte(20), fill=MUTED)
            cartao(d, [36, 116, 924, 500], 24)
            celula(d, [170, 140, 790, 476], vegetal=True)
        # pontinho de energia orbitando: anima o gif quadro a quadro
        ang = 2 * math.pi * f / 30
        ex, ey = 480 + 300 * math.cos(ang), 308 + 150 * math.sin(ang)
        d.ellipse([ex - 12, ey - 12, ex + 12, ey + 12], fill=(74, 222, 128, 110))
        d.ellipse([ex - 6, ey - 6, ex + 6, ey + 6], fill=(220, 252, 231))
        quadros.append(img)
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)

if __name__ == "__main__":
    desenhar_print()
    desenhar_gif()
    print("assets gerados: print.png, demo.gif")
