"""Illustrations pixel art des nouveautés (640 × 320, une case = 20 px). Lancer : python3 scripts/illustrations.py"""
import random
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

SORTIE = Path(__file__).resolve().parent.parent / 'site' / 'illustrations'
POLICE = '/home/claude/chantier/pixelpotes/src/main/resources/assets/pixelpotes/font/montserrat_gras.ttf'
W, H, C = 640, 320, 20


def police(t):
    try:
        return ImageFont.truetype(POLICE, t)
    except OSError:
        return ImageFont.load_default()


def nouvelle(nuit=False):
    im = Image.new('RGB', (W, H), (16, 20, 44) if nuit else (126, 178, 232))
    d = ImageDraw.Draw(im)
    rnd = random.Random(4)
    if nuit:
        for _ in range(60):
            x, y = rnd.randrange(W), rnd.randrange(220)
            d.rectangle([x, y, x + 2, y + 2], fill=(235, 235, 255))
    else:
        d.rectangle([60, 30, 110, 80], fill=(255, 230, 120))
        for x, y, l in [(180, 40, 80), (420, 25, 100), (560, 70, 60)]:
            d.rectangle([x, y, x + l, y + 20], fill=(250, 250, 255))
            d.rectangle([x + 20, y - 10, x + l - 20, y], fill=(250, 250, 255))
    sol(d, nuit)
    return im, d


def sol(d, nuit=False):
    rnd = random.Random(7)
    f = 0.55 if nuit else 1
    def c(r, g, b):
        return tuple(int(v * f) for v in (r, g, b))
    for x in range(0, W, C):
        d.rectangle([x, 240, x + C - 1, 251], fill=c(*rnd.choice([(96, 170, 66), (106, 180, 72), (88, 160, 60)])))
        for y in (252, 270):
            d.rectangle([x, y, x + C - 1, y + 17], fill=c(*rnd.choice([(134, 96, 67), (121, 85, 58), (145, 105, 74)])))
        d.rectangle([x, 288, x + C - 1, 320], fill=c(*rnd.choice([(125, 125, 125), (112, 112, 112), (135, 135, 135)])))


def perso(d, x, tshirt, sol_y=240, nuit=False):
    f = 0.75 if nuit else 1
    def c(*v):
        return tuple(int(a * f) for a in v)
    y = sol_y - 160
    d.rectangle([x, y, x + 79, y + 39], fill=c(226, 174, 128))           # tête
    d.rectangle([x, y, x + 79, y + 9], fill=c(90, 60, 40))               # cheveux
    d.rectangle([x + 20, y + 20, x + 29, y + 26], fill=(255, 255, 255))
    d.rectangle([x + 50, y + 20, x + 59, y + 26], fill=(255, 255, 255))
    d.rectangle([x + 25, y + 20, x + 29, y + 26], fill=(60, 60, 140))
    d.rectangle([x + 50, y + 20, x + 54, y + 26], fill=(60, 60, 140))
    d.rectangle([x + 35, y + 30, x + 44, y + 33], fill=c(150, 90, 70))
    d.rectangle([x, y + 40, x + 79, y + 99], fill=c(*tshirt))             # corps
    d.rectangle([x - 0, y + 90, x + 9, y + 99], fill=c(226, 174, 128))
    d.rectangle([x + 70, y + 90, x + 79, y + 99], fill=c(226, 174, 128))
    d.rectangle([x + 20, y + 100, x + 59, y + 159], fill=c(46, 56, 110))  # jambes
    d.rectangle([x + 20, y + 150, x + 59, y + 159], fill=c(70, 70, 80))


def arbre(d, x, nuit=False):
    f = 0.5 if nuit else 1
    def c(*v):
        return tuple(int(a * f) for a in v)
    d.rectangle([x + 30, 150, x + 49, 239], fill=c(110, 78, 46))
    for (a, b, l, h, col) in [(0, 100, 80, 60, (64, 140, 52)), (20, 80, 40, 20, (72, 152, 58)), (10, 120, 20, 20, (52, 120, 44))]:
        d.rectangle([x + a, b, x + a + l - 1, b + h - 1], fill=c(*col))


def bloc(d, x, y, col, taille=C, fantome=False):
    if fantome:
        d.rectangle([x, y, x + taille - 1, y + taille - 1], outline=(200, 230, 255), width=2)
        return
    r, g, b = col
    d.rectangle([x, y, x + taille - 1, y + taille - 1], fill=col)
    d.rectangle([x, y, x + taille - 1, y + 3], fill=(min(255, r + 30), min(255, g + 30), min(255, b + 30)))
    d.rectangle([x, y + taille - 4, x + taille - 1, y + taille - 1], fill=(int(r * 0.75), int(g * 0.75), int(b * 0.75)))


def carte_ui(im, box, fond=(10, 22, 38), alpha=235, rayon=18):
    calque = Image.new('RGBA', im.size, (0, 0, 0, 0))
    dc = ImageDraw.Draw(calque)
    x0, y0, x1, y1 = box
    dc.rounded_rectangle([x0 + 6, y0 + 8, x1 + 6, y1 + 8], rayon, fill=(0, 0, 0, 110))
    dc.rounded_rectangle(box, rayon, fill=fond + (alpha,), outline=(255, 255, 255, 40), width=2)
    im.paste(Image.alpha_composite(im.convert('RGBA'), calque).convert('RGB'))
    return ImageDraw.Draw(im)


def etiquette(d, x, y, texte, fond=(255, 138, 61), couleur=(42, 20, 4)):
    f = police(18)
    l = d.textlength(texte, font=f)
    d.rectangle([x, y, x + l + 20, y + 30], fill=fond)
    d.text((x + 10, y + 5), texte, font=f, fill=couleur)


# ---------------------------------------------------------------- illustrations

def chantier_3():
    im, d = nouvelle()
    arbre(d, 540)
    # Maison à moitié construite : briques posées, le reste en fantôme
    for i in range(7):
        for j in range(5):
            x, y = 300 + i * C, 220 - j * C
            pose = j < 2 or (j == 2 and i < 3)
            bloc(d, x, y, (150, 150, 150) if (i in (0, 6) or j == 0) else (128, 92, 58), fantome=not pose)
    for i in range(1, 6):
        bloc(d, 300 + i * C, 120, (0, 0, 0), fantome=True)
    perso(d, 470, (255, 138, 61))
    # Plan d'architecte
    d = carte_ui(im, (30, 40, 260, 230), fond=(18, 58, 99), alpha=245)
    for k in range(40, 260, 20):
        d.line([k, 44, k, 226], fill=(52, 92, 130))
    for k in range(60, 230, 20):
        d.line([34, k, 256, k], fill=(52, 92, 130))
    for i in range(4):
        for j in range(3):
            x, y = 90 + i * 28 - j * 0, 170 - j * 28
            bloc(d, x, y, (150, 150, 150), taille=26, fantome=j == 2)
    d.text((48, 54), '62 %', font=police(26), fill=(255, 138, 61))
    d.rectangle([48, 92, 240, 98], fill=(40, 70, 100))
    d.rectangle([48, 92, 168, 98], fill=(255, 138, 61))
    im.save(SORTIE / 'chantier-3.png')


def evenement_ecran():
    im, d = nouvelle(nuit=True)
    arbre(d, 20, nuit=True)
    arbre(d, 540, nuit=True)
    perso(d, 420, (91, 209, 107), nuit=True)
    d = carte_ui(im, (140, 36, 400, 226), fond=(22, 25, 34))
    d.rounded_rectangle([156, 52, 176, 72], 6, fill=(91, 209, 107))
    d.rounded_rectangle([258, 54, 318, 70], 7, fill=(91, 209, 107))
    d.rounded_rectangle([324, 54, 384, 70], 7, fill=(50, 55, 66))
    for k in range(5):
        for j in range(4):
            x, y = 158 + k * 30, 96 + j * 26
            choisi = (k, j) == (3, 1)
            d.rounded_rectangle([x, y, x + 24, y + 20], 5, fill=(91, 209, 107) if choisi else (40, 44, 56))
    d.rounded_rectangle([318, 96, 386, 120], 7, fill=(40, 44, 56))
    d.rounded_rectangle([318, 128, 386, 152], 7, fill=(40, 44, 56))
    d.rounded_rectangle([318, 186, 386, 210], 9, fill=(91, 209, 107))
    etiquette(d, 460, 30, '21:00', fond=(91, 209, 107), couleur=(11, 26, 14))
    im.save(SORTIE / 'evenement-ecran.png')


def cachecache_blocs():
    im, d = nouvelle()
    arbre(d, 20)
    arbre(d, 560)
    # Un caché déguisé en botte de foin, un autre en établi
    bloc(d, 170, 160, (214, 178, 60), taille=80)
    for k in range(4):
        d.rectangle([170, 176 + k * 18, 249, 178 + k * 18], fill=(180, 140, 40))
    d.rectangle([190, 186, 199, 195], fill=(30, 30, 30))
    d.rectangle([220, 186, 229, 195], fill=(30, 30, 30))
    bloc(d, 290, 160, (150, 100, 60), taille=80)
    d.rectangle([290, 160, 369, 175], fill=(120, 80, 46))
    for k in range(3):
        d.rectangle([300 + k * 24, 184, 312 + k * 24, 196], fill=(200, 170, 120))
    perso(d, 430, (232, 77, 77))
    d.rounded_rectangle([450, 30, 500, 70], 8, fill=(255, 255, 255))
    d.polygon([(468, 70), (482, 70), (475, 80)], fill=(255, 255, 255))
    d.text((465, 33), '?', font=police(30), fill=(232, 77, 77))
    etiquette(d, 60, 30, 'BLOCS', fond=(245, 197, 66), couleur=(40, 28, 0))
    im.save(SORTIE / 'cachecache-blocs.png')


def launcher_rejoindre():
    im, d = nouvelle()
    arbre(d, 20)
    perso(d, 500, (88, 140, 230))
    d = carte_ui(im, (130, 40, 470, 236), fond=(16, 19, 26))
    f = police(16)
    d.rounded_rectangle([150, 58, 174, 82], 6, fill=(91, 209, 107))
    d.ellipse([166, 52, 180, 66], fill=(232, 60, 60))              # pastille rouge
    d.rounded_rectangle([196, 64, 330, 76], 6, fill=(230, 232, 236))
    d.rounded_rectangle([196, 100, 450, 156], 12, fill=(30, 36, 32), outline=(91, 209, 107), width=2)
    d.text((212, 110), 'Soirée cache-cache', font=f, fill=(255, 255, 255))
    d.text((212, 132), 'ce soir à 21h00', font=police(13), fill=(150, 160, 150))
    d.rounded_rectangle([196, 176, 450, 216], 12, fill=(91, 209, 107))
    l = d.textlength("Rejoindre l'événement", font=f)
    d.text((323 - l / 2, 186), "Rejoindre l'événement", font=f, fill=(11, 26, 14))
    im.save(SORTIE / 'launcher-rejoindre.png')


def manoir():
    im, d = nouvelle()
    arbre(d, 20)
    arbre(d, 560)
    # Le manoir : murs en planches, colombages, toit d'ardoise, fenêtres éclairées
    for x in range(180, 460, C):
        for y in range(120, 240, C):
            bloc(d, x, y, (156, 112, 64))
    for x in (180, 300, 440):
        d.rectangle([x, 120, x + 19, 239], fill=(110, 110, 110))
    for i in range(8):
        d.rectangle([160 + i * 20, 120 - i * 10, 480 - i * 20, 129 - i * 10], fill=(96, 98, 110))
    for x in (210, 250, 340, 390):
        d.rectangle([x, 150, x + 19, 169], fill=(255, 214, 120))
    d.rectangle([300, 190, 339, 239], fill=(80, 54, 30))
    perso(d, 490, (91, 209, 107))
    d.rounded_rectangle([505, 30, 555, 70], 8, fill=(255, 255, 255))
    d.polygon([(523, 70), (537, 70), (530, 80)], fill=(255, 255, 255))
    d.text((521, 33), '?', font=police(30), fill=(232, 77, 77))
    etiquette(d, 40, 30, '6 NOUVELLES CARTES', fond=(245, 197, 66), couleur=(40, 28, 0))
    im.save(SORTIE / 'carte-manoir.png')


def autres_mods():
    im, d = nouvelle()
    arbre(d, 20)
    perso(d, 520, (255, 92, 138))
    # Journal (or) et caméra (rose) en fenêtres du kit
    d = carte_ui(im, (110, 40, 300, 220), fond=(22, 25, 34))
    d.rounded_rectangle([126, 56, 146, 76], 6, fill=(245, 197, 66))
    for k in range(4):
        y = 92 + k * 28
        d.rounded_rectangle([126, y, 284, y + 20], 6, fill=(60, 52, 30) if k == 0 else (36, 40, 50),
                            outline=(245, 197, 66) if k == 0 else None, width=2)
    d = carte_ui(im, (320, 70, 480, 220), fond=(22, 25, 34))
    d.rounded_rectangle([336, 86, 464, 170], 8, fill=(201, 154, 130), outline=(255, 92, 138), width=3)
    d.ellipse([340, 92, 352, 104], fill=(255, 64, 96))
    d.rounded_rectangle([336, 182, 464, 204], 8, fill=(255, 92, 138))
    im.save(SORTIE / 'nouveau-look-mods.png')


def interface_custom():
    im, d = nouvelle()
    arbre(d, 20)
    perso(d, 540, (91, 209, 107))
    # Inventaire en verre sombre
    d = carte_ui(im, (110, 30, 460, 190), fond=(17, 20, 28))
    for r in range(3):
        for c in range(9):
            x, y = 126 + c * 36, 70 + r * 36
            d.rounded_rectangle([x, y, x + 30, y + 30], 7, fill=(36, 40, 50))
    d.text((126, 40), 'Inventaire', font=police(20), fill=(221, 226, 232))
    # Barre d'objets avec la case choisie en vert, coeurs et cuisses
    d = carte_ui(im, (150, 208, 420, 246), fond=(14, 17, 24))
    for c in range(8):
        x = 158 + c * 32
        d.rounded_rectangle([x, 214, x + 26, 240], 6, fill=(36, 40, 50),
                            outline=(91, 209, 107) if c == 2 else None, width=3)
    for k in range(5):
        x = 160 + k * 18
        d.ellipse([x, 196, x + 8, 204], fill=(232, 77, 77)); d.ellipse([x + 6, 196, x + 14, 204], fill=(232, 77, 77))
        d.polygon([(x, 201), (x + 14, 201), (x + 7, 208)], fill=(232, 77, 77))
        d.ellipse([300 + k * 18, 195, 311 + k * 18, 205], fill=(184, 132, 88))
        d.line([(309 + k * 18, 203), (314 + k * 18, 208)], fill=(240, 232, 205), width=3)
    etiquette(d, 40, 30, 'NOUVELLE INTERFACE', fond=(91, 209, 107), couleur=(11, 26, 14))
    im.save(SORTIE / 'interface-custom.png')


def ecran_titre():
    im, d = nouvelle()
    # barre d'icônes à gauche
    d.rectangle([0, 0, 70, 320], fill=(10, 12, 17))
    for k, on in enumerate((True, False, False)):
        y = 30 + k * 56
        d.rounded_rectangle([14, y, 56, y + 42], 10, fill=(30, 70, 40) if on else (30, 33, 40),
                            outline=(91, 209, 107) if on else None, width=3)
    d.text((100, 150), 'Pixel Potes', font=police(46), fill=(255, 255, 255))
    d.ellipse([102, 214, 112, 224], fill=(91, 209, 107))
    d.rounded_rectangle([100, 240, 300, 288], 12, fill=(91, 209, 107))
    d.text((170, 252), 'JOUER', font=police(22), fill=(11, 26, 14))
    d.rounded_rectangle([312, 240, 440, 288], 12, fill=(40, 44, 54), outline=(80, 86, 98), width=2)
    d = carte_ui(im, (440, 24, 620, 110), fond=(17, 20, 28))
    d.rounded_rectangle([456, 40, 540, 50], 4, fill=(91, 209, 107))
    d.rounded_rectangle([456, 60, 600, 72], 4, fill=(220, 224, 230))
    d.rounded_rectangle([456, 82, 580, 92], 4, fill=(110, 116, 128))
    im.save(SORTIE / 'ecran-titre.png')


def guide():
    im, d = nouvelle()
    perso(d, 530, (91, 209, 107))
    d = carte_ui(im, (60, 30, 480, 230), fond=(14, 17, 24))
    cols = [(91, 209, 107), (255, 138, 61), (91, 209, 107), (255, 92, 138), (245, 197, 66), (124, 196, 255), (177, 140, 255)]
    for k, c in enumerate(cols):
        y = 50 + k * 24
        d.ellipse([78, y, 92, y + 14], fill=c)
        d.rounded_rectangle([100, y + 3, 170, y + 11], 4, fill=(220, 224, 230) if k == 1 else (90, 96, 108))
    d.line([(190, 40), (190, 220)], fill=(40, 44, 54), width=2)
    d.rounded_rectangle([206, 46, 316, 156], 10, fill=(126, 178, 232))
    d.rectangle([206, 130, 316, 156], fill=(96, 170, 66))
    d.rounded_rectangle([330, 50, 460, 64], 5, fill=(255, 255, 255))
    for k in range(3):
        d.rounded_rectangle([330, 80 + k * 22, 450 - k * 20, 90 + k * 22], 4, fill=(120, 130, 145))
    d.rounded_rectangle([390, 186, 464, 214], 8, fill=(255, 138, 61))
    etiquette(d, 40, 254, 'GUIDE DU SERVEUR', fond=(91, 209, 107), couleur=(11, 26, 14))
    im.save(SORTIE / 'guide.png')


if __name__ == '__main__':
    chantier_3()
    evenement_ecran()
    cachecache_blocs()
    launcher_rejoindre()
    manoir()
    autres_mods()
    interface_custom()
    ecran_titre()
    guide()
