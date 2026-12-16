#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) a partir da saída
REAL de `./bin/ara963 demo` — disparos e pesos parseados na hora.
Cena: lâmina de microscópio sobre bancada, neurônios corados à Golgi
sob a lamínula e barras de disparos na etiqueta de registro."""
import math
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"


def fonte(nome, tam):
    return ImageFont.truetype(FD + nome, tam)


SERIF_B = lambda t: fonte("DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF_I = lambda t: fonte("DejaVuSerif.ttf", t)  # noqa: E731
MONO = lambda t: fonte("DejaVuSansMono.ttf", t)  # noqa: E731

NOMES = ["Retina", "V1", "V2", "Hipocampo", "Amígdala", "Pré-frontal"]
POS = [(330, 118), (252, 190), (408, 190), (252, 302), (408, 302), (330, 362)]


def ler_demo():
    saida = subprocess.run([str(RAIZ / "bin" / "ara963"), "demo"],
                           capture_output=True, text=True, check=True, cwd=RAIZ).stdout
    linha = re.search(r"^disparos: (.+)$", saida, re.M).group(1)
    disparos = {n: int(v) for n, v in re.findall(r"([\wÀ-ÿ-]+)=(\d+)", linha)}
    pesos = [(a.strip(), b.strip(), float(v)) for a, b, v in
             re.findall(r"peso: (.+?) -> (.+?) = ([\d.]+)", saida)]
    if len(disparos) != 6 or len(pesos) != 10:
        sys.exit(f"demo inesperada: {disparos} / {len(pesos)} pesos")
    return disparos, pesos


def neuronio(d, x, y, semente, cor, raio=15):
    for k in range(7):
        ang = k / 7 * math.pi * 2 + semente
        r1 = 30 + ((semente * 13 + k * 7) % 19)
        x2, y2 = x + math.cos(ang) * r1, y + math.sin(ang) * r1
        x3, y3 = x2 + math.cos(ang + 0.5) * 17, y2 + math.sin(ang + 0.5) * 17
        d.line([(x, y), (x2, y2), (x3, y3)], fill=(43, 22, 32), width=3)
    d.ellipse([x - raio, y - raio, x + raio, y + raio], fill=cor)
    d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=(251, 238, 240))


def cena(disparos, pesos, aceso=5, revelados=6):
    img = Image.new("RGB", (L, A), (34, 48, 44))
    d = ImageDraw.Draw(img, "RGBA")
    for gx in range(0, L, 26):
        for gy in range(0, A, 26):
            d.ellipse([gx, gy, gx + 3, gy + 3], fill=(43, 61, 55))
    d.text((30, 18), "ARA 963 · Lâmina de Microscópio", font=SERIF_B(24),
           fill=(233, 220, 192))
    d.text((30, 50), "Neurociência Computacional — rede de brinquedo, Hebb simulado",
           font=SERIF_I(14), fill=(201, 185, 149))
    # lâmina de vidro
    d.rounded_rectangle([30, 84, 540, 428], 10, fill=(253, 246, 234),
                        outline=(185, 168, 136), width=2)
    d.rectangle([30, 84, 132, 428], fill=(232, 220, 196))
    d.line([(132, 84), (132, 428)], fill=(185, 168, 136), width=2)
    rotulo = Image.new("RGBA", (330, 40), (0, 0, 0, 0))
    rd = ImageDraw.Draw(rotulo)
    rd.text((165, 20), "lâmina nº 963 · Golgi (didática)", font=SERIF_I(16),
            fill=(91, 74, 47), anchor="mm")
    img.paste(rotulo.rotate(90, expand=True), (58, 92), rotulo.rotate(90, expand=True))
    d = ImageDraw.Draw(img, "RGBA")
    # lamínula redonda
    d.ellipse([150, 92, 522, 420], fill=(243, 217, 222),
              outline=(185, 138, 148), width=3)
    d.ellipse([176, 112, 340, 230], fill=(255, 255, 255, 46))
    # sinapses (largura pelo peso final real)
    for de, para, peso in pesos:
        a, b = POS[NOMES.index(de)], POS[NOMES.index(para)]
        d.line([a, ((a[0] + b[0]) / 2 + 336) / 2, ((a[1] + b[1]) / 2 + 256) / 2, b],
               fill=(87, 20, 42, int(70 + peso * 150)), width=max(1, int(peso * 6)))
    for i, nome in enumerate(NOMES):
        cor = (176, 58, 91) if i == aceso else (43, 22, 32)
        neuronio(d, *POS[i], i + 1, cor, 17 if i == aceso else 14)
        d.text((POS[i][0], POS[i][1] + 34), nome, font=SERIF_B(13),
               fill=(87, 20, 42), anchor="ma")
    # registro de disparos à direita
    d.rounded_rectangle([560, 84, 792, 428], 8, fill=(253, 246, 234),
                        outline=(203, 184, 148), width=2)
    d.text((578, 100), "DISPAROS NA DEMO", font=SERIF_B(15), fill=(91, 74, 47))
    d.text((578, 124), "(8 passos, eta=0,12)", font=SERIF_I(12), fill=(122, 100, 72))
    maximo = max(disparos.values()) or 1
    for i, nome in enumerate(NOMES[:revelados]):
        y = 156 + i * 42
        d.text((578, y), nome, font=MONO(12), fill=(61, 44, 30))
        larg = disparos[nome] / maximo * 150
        d.rounded_rectangle([578, y + 17, 578 + max(larg, 4), y + 29], 4,
                            fill=(123, 30, 59) if i == aceso else (46, 111, 106))
        d.text((736, y + 15), str(disparos[nome]), font=MONO(13), fill=(61, 44, 30))
    d.text((578, 398), "SIMULAÇÃO ROTULADA", font=MONO(12), fill=(123, 30, 59))
    return img


def main():
    disparos, pesos = ler_demo()
    cena(disparos, pesos).save(RAIZ / "assets" / "print.png")
    quadros = []
    ordem = [0, 1, 2, 3, 5, 4, 0, 1, 2, 3, 4, 5]
    for i, aceso in enumerate(ordem):
        quadros.append(cena(disparos, pesos, aceso=aceso,
                            revelados=min(6, 1 + i // 2)))
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets gerados: print.png e demo.gif (12 quadros)")


if __name__ == "__main__":
    main()
