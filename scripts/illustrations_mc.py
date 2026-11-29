"""Illustrations des nouveautés (640 x 320) rendues en 3D avec les vraies textures de Minecraft.
Usage : python3 scripts/illustrations_mc.py  (moteur : Mod-Chantier/pixelpotes/outils/rendu_mc.py)"""
import random
import sys
from pathlib import Path
sys.path.insert(0, '/home/claude/chantier/pixelpotes/outils')
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from rendu_mc import Scene, ciel, skin, joueur, objet, tex

SORTIE = Path(__file__).resolve().parent.parent / 'site' / 'illustrations'
POLICE = '/home/claude/chantier/pixelpotes/src/main/resources/assets/pixelpotes/font/montserrat_gras.ttf'
W, H = 1920, 960
VERT, ORANGE, ROSE, OR, BLEU = (91, 209, 107), (255, 138, 61), (255, 92, 138), (245, 197, 66), (124, 196, 255)


def police(t):
    return ImageFont.truetype(POLICE, t)


def scene(s=96, ox=W * 0.66, oy=H * 0.5):
    return Scene(W, H, s=s, ox=ox, oy=oy)


def ile(sc, nx=3, nz=3):
    for x in range(-nx, nx + 1):
        for z in range(-nz, nz + 1):
            sc.bloc(x, -1, z, 'dirt', cote='grass_block_side', haut='grass_block_top')
            sc.bloc(x, -2, z, 'dirt')


def arbre(sc, x, z, h=3):
    for y in range(h):
        sc.bloc(x, y, z, 'oak_log', haut='oak_log_top')
    for dx in (-1, 0, 1):
        for dz in (-1, 0, 1):
            sc.bloc(x + dx, h, z + dz, 'oak_leaves')
            if abs(dx) + abs(dz) < 2:
                sc.bloc(x + dx, h + 1, z + dz, 'oak_leaves')


def nuit():
    im = ciel(W, H, (14, 18, 46), (44, 52, 98))
    d = ImageDraw.Draw(im)
    r = random.Random(3)
    for _ in range(160):
        x, y = r.randrange(W), r.randrange(int(H * 0.6))
        d.rectangle([x, y, x + 4, y + 4], fill=(235, 235, 255, 255))
    return im


def carte(im, box, rayon=26, fond=(14, 17, 24, 228)):
    x0, y0, x1, y1 = box
    o = Image.new('RGBA', im.size, (0, 0, 0, 0))
    ImageDraw.Draw(o).rounded_rectangle([x0 + 8, y0 + 16, x1 + 8, y1 + 16], rayon, fill=(0, 0, 0, 130))
    im.alpha_composite(o.filter(ImageFilter.GaussianBlur(18)))
    c = Image.new('RGBA', im.size, (0, 0, 0, 0))
    ImageDraw.Draw(c).rounded_rectangle(box, rayon, fill=fond, outline=(255, 255, 255, 40), width=3)
    im.alpha_composite(c)
    return ImageDraw.Draw(im)


def titre(im, texte, couleur, sombre=(11, 26, 14)):
    d = ImageDraw.Draw(im)
    f = police(56)
    l = d.textlength(texte, font=f)
    d.rounded_rectangle([90, 90, 90 + l + 70, 190], 24, fill=couleur)
    d.text((125, 108), texte, font=f, fill=sombre)
    return d


def finir(im, nom):
    im.convert('RGB').resize((640, 320), Image.LANCZOS).save(SORTIE / nom)
    print(nom)


def liste(im, d, x, y, lignes, accent):
    for k, (bloc, nom, n) in enumerate(lignes):
        yy = y + k * 86
        im.alpha_composite(tex(bloc).resize((60, 60), Image.NEAREST), (x, yy))
        d.text((x + 84, yy + 8), nom, font=police(40), fill=(220, 226, 232))
        d.text((x + 400, yy + 8), n, font=police(40), fill=accent)


# ---------------------------------------------------------------- les illustrations

def chantier(nom, etiquette, fantome=True):
    sc = scene()
    ile(sc)
    for x in range(-3, 3):
        for y in range(0, 3):
            pose = y < 1 or (y == 1 and x < 0) or not fantome
            sc.bloc(x, y, -3, 'stone_bricks' if pose else 'light_blue_stained_glass', opacite=1 if pose else 0.55)
    for z in range(-2, 2):
        for y in range(0, 3):
            pose = y < 1 or not fantome
            sc.bloc(-3, y, z, 'stone_bricks' if pose else 'light_blue_stained_glass', opacite=1 if pose else 0.55)
    joueur(sc, 0.5, 0, 0.5, skin('steve'))
    joueur(sc, 1.8, 0, -1, skin('alex'))
    im = sc.rendre(ciel(W, H))
    d = carte(im, (90, 230, 640, 600))
    d.text((130, 262), 'À RÉCOLTER', font=police(40), fill=ORANGE)
    liste(im, d, 130, 330, [('stone_bricks', 'Pierre', '412'), ('oak_planks', 'Planches', '30'), ('glass', 'Verre', '12')], ORANGE)
    titre(im, etiquette, ORANGE, (42, 20, 4))
    finir(im, nom)


def evenement(nom, etiquette, bloc=True):
    sc = scene()
    ile(sc)
    for x, z in ((-3, -3), (3, -3), (-3, 3)):
        sc.bloc(x, 0, z, 'spruce_planks')
        sc.bloc(x, 1, z, 'lantern' if False else 'spruce_planks')
    if bloc:
        sc.bloc(-1, 0, -1, 'hay_block_side', haut='hay_block_top')
    joueur(sc, 1, 0, 0, skin('steve'))
    joueur(sc, -0.6, 0, 1.6, skin('zuri'))
    joueur(sc, 2, 0, 2, skin('kai'))
    im = sc.rendre(nuit())
    im.alpha_composite(Image.new('RGBA', im.size, (20, 24, 70, 60)))
    titre(im, etiquette, VERT)
    finir(im, nom)


def cercle(nom, etiquette):
    """Loup-Garou : les joueurs assis en cercle autour du feu, la nuit."""
    import math
    sc = scene(s=84, ox=W * 0.64, oy=H * 0.46)
    for x in range(-4, 5):
        for z in range(-4, 5):
            sc.bloc(x, -1, z, 'dirt', cote='grass_block_side', haut='grass_block_top')
            sc.bloc(x, -2, z, 'dirt')
    for x in range(-1, 2):
        for z in range(-1, 2):
            if (x, z) != (0, 0):
                sc.bloc(x, -1, z, 'cobblestone')
    sc.cube(0, 0, 0, tex('campfire_log_lit'), tex('campfire_log_lit'), taille=(1, 0.45, 1))
    sc.cube(0.2, 0.45, 0.2, tex('campfire_fire'), tex('campfire_fire'), taille=(0.6, 0.5, 0.6), opacite=0.9)
    peaux = ['steve', 'alex', 'zuri', 'kai', 'noor', 'sunny', 'efe', 'ari']
    n = 8
    for i in range(n):
        a = 2 * math.pi * i / n
        joueur(sc, 2.9 * math.cos(a) + 0.2, 0, 2.9 * math.sin(a) + 0.2, skin(peaux[i % len(peaux)]))
    im = sc.rendre(nuit())
    im.alpha_composite(Image.new('RGBA', im.size, (20, 24, 70, 70)))
    lueur = Image.new('RGBA', im.size, (0, 0, 0, 0))
    cx, cy = int(W * 0.64), int(H * 0.47)
    ImageDraw.Draw(lueur).ellipse([cx - 260, cy - 170, cx + 260, cy + 170], fill=(255, 150, 60, 70))
    im.alpha_composite(lueur.filter(ImageFilter.GaussianBlur(70)))
    titre(im, etiquette, ORANGE, (46, 18, 0))
    finir(im, nom)


def podium(nom, etiquette):
    """Cache-cache : podium (or, fer, cuivre) sous les feux d'artifice."""
    import math
    sc = scene(s=92, ox=W * 0.64, oy=H * 0.52)
    for x in range(-3, 4):
        for z in range(-3, 4):
            sc.bloc(x, -1, z, 'dirt', cote='grass_block_side', haut='grass_block_top')
            sc.bloc(x, -2, z, 'dirt')
    sc.bloc(-1, 0, 1, 'iron_block')
    sc.bloc(0, 0, 0, 'gold_block')
    sc.bloc(0, 1, 0, 'gold_block')
    sc.bloc(1, 0, -1, 'copper_block')
    joueur(sc, -1, 1, 1, skin('steve'))
    joueur(sc, 0, 2, 0, skin('alex'))
    joueur(sc, 1, 1, -1, skin('noor'))
    im = sc.rendre(nuit())
    d = ImageDraw.Draw(im)
    for cx, cy, r, c in ((W * 0.42, H * 0.22, 150, OR), (W * 0.83, H * 0.18, 120, VERT), (W * 0.66, H * 0.12, 80, ROSE), (W * 0.93, H * 0.45, 70, BLEU)):
        for i in range(20):
            a = 2 * math.pi * i / 20
            x1, y1 = cx + r * 0.35 * math.cos(a), cy + r * 0.35 * math.sin(a)
            x2, y2 = cx + r * math.cos(a), cy + r * math.sin(a)
            d.line([x1, y1, x2, y2], fill=c + (230,), width=8)
            d.rectangle([x2 - 8, y2 - 8, x2 + 8, y2 + 8], fill=c + (255,))
    titre(im, etiquette, OR, (40, 28, 0))
    finir(im, nom)


def launcher(nom, etiquette, bouton='JOUER'):
    sc = scene(ox=W * 0.72)
    ile(sc)
    arbre(sc, 2, -2)
    for x in range(-3, -1):
        for y in range(0, 2):
            sc.bloc(x, y, -3, 'oak_planks')
    joueur(sc, 0, 0, 1, skin('steve'))
    im = sc.rendre(ciel(W, H))
    d = carte(im, (90, 230, 820, 760))
    im.alpha_composite(Image.open('/home/claude/pixel-potes/site/logo.png').convert('RGBA').resize((110, 110)), (130, 270))
    d.text((270, 300), 'Pixel Potes', font=police(64), fill=(255, 255, 255))
    d.ellipse([132, 420, 150, 438], fill=VERT)
    d.text((166, 408), 'En ligne · 3 joueurs', font=police(36), fill=(201, 214, 227))
    d.rounded_rectangle([130, 490, 780, 600], 24, fill=VERT)
    f = police(52)
    d.text((455 - d.textlength(bouton, font=f) / 2, 515), bouton, font=f, fill=(11, 26, 14))
    d.rounded_rectangle([130, 630, 450, 720], 20, outline=(255, 255, 255, 60), width=3)
    d.rounded_rectangle([470, 630, 780, 720], 20, outline=(255, 255, 255, 60), width=3)
    titre(im, etiquette, VERT)
    finir(im, nom)


def ecran_jeu(nom, etiquette, contenu, couleur=VERT, sombre=(11, 26, 14)):
    """Scène de jeu avec une fenêtre de mod par-dessus (contenu : fonction(im, d, x0, y0))."""
    sc = scene(ox=W * 0.78)
    ile(sc)
    arbre(sc, 2, -2)
    joueur(sc, 0, 0, 1, skin('steve'))
    joueur(sc, 1.5, 0, 0, skin('alex'))
    im = sc.rendre(ciel(W, H))
    d = carte(im, (90, 230, 980, 860))
    contenu(im, d, 130, 270)
    titre(im, etiquette, couleur, sombre)
    finir(im, nom)


def c_journal(im, d, x, y):
    d.text((x, y), 'JOURNAL DU SERVEUR', font=police(40), fill=OR)
    for k in range(4):
        yy = y + 80 + k * 110
        d.rounded_rectangle([x, yy, x + 360, yy + 90], 16, fill=(60, 52, 30) if k == 0 else (30, 34, 44), outline=OR if k == 0 else None, width=3)
        d.rounded_rectangle([x + 20, yy + 24, x + 300 - k * 30, yy + 40], 8, fill=(220, 224, 230))
        d.rounded_rectangle([x + 20, yy + 54, x + 200, yy + 66], 6, fill=(110, 116, 128))
    vign = Scene(400, 330, s=40, oy=180)
    ile(vign, 2, 2)
    arbre(vign, 0, -1)
    v = vign.rendre(ciel(400, 330, (255, 170, 120), (255, 220, 170)))
    im.paste(v.convert('RGB'), (x + 400, y + 80))


def c_camera(im, d, x, y):
    d.text((x, y), 'MA CAMÉRA', font=police(40), fill=ROSE)
    a = Image.new('RGBA', (400, 330), (70, 80, 96, 255))
    da = ImageDraw.Draw(a)
    da.ellipse([140, 60, 260, 190], fill=(226, 186, 160, 255))
    da.chord([128, 40, 272, 150], 180, 360, fill=(70, 48, 36, 255))
    da.ellipse([80, 210, 320, 420], fill=(60, 110, 200, 255))
    im.paste(a, (x, y + 80))
    d.rounded_rectangle([x, y + 80, x + 399, y + 409], 16, outline=ROSE, width=5)
    for k in range(3):
        yy = y + 80 + k * 110
        d.rounded_rectangle([x + 430, yy, x + 820, yy + 90], 16, fill=(30, 34, 44))
        d.rounded_rectangle([x + 450, yy + 36, x + 680, yy + 52], 8, fill=(220, 224, 230))
        d.ellipse([x + 730, yy + 26, x + 790, yy + 64], fill=ROSE if k != 1 else (80, 86, 98))


def c_durabilite(im, d, x, y):
    d.text((x, y), 'USURE', font=police(40), fill=BLEU)
    for k, (o, part, c) in enumerate((('diamond_pickaxe', 0.9, VERT), ('iron_axe', 0.5, OR), ('diamond_sword', 0.14, (232, 77, 77)), ('iron_chestplate', 0.7, VERT))):
        yy = y + 80 + k * 110
        im.alpha_composite(objet(o, 80), (x, yy))
        d.rounded_rectangle([x + 110, yy + 30, x + 800, yy + 50], 10, fill=(50, 56, 68))
        d.rounded_rectangle([x + 110, yy + 30, x + 110 + int(690 * part), yy + 50], 10, fill=c)


def c_evenement(im, d, x, y):
    d.text((x, y), 'ÉVÉNEMENTS', font=police(40), fill=VERT)
    for k, (t, c) in enumerate((('Cache-cache', VERT), ('Loup-garou', (177, 140, 255)), ('Watch party', OR))):
        yy = y + 80 + k * 140
        d.rounded_rectangle([x, yy, x + 800, yy + 120], 18, fill=(30, 34, 44), outline=c if k == 0 else None, width=4)
        d.rounded_rectangle([x + 24, yy + 24, x + 96, yy + 96], 14, fill=c)
        d.text((x + 124, yy + 34), t, font=police(44), fill=(255, 255, 255))


def c_lg_jeux(im, d, x, y):
    """Onglet Jeux : choix Cache-cache / Loup-Garou et rôles distribués."""
    rouge = (232, 77, 77)
    d.rounded_rectangle([x, y, x + 640, y + 70], 16, fill=(10, 12, 18))
    d.text((x + 40, y + 14), 'Cache-cache', font=police(34), fill=(138, 143, 156))
    d.rounded_rectangle([x + 324, y + 6, x + 634, y + 64], 13, fill=rouge)
    d.text((x + 378, y + 14), 'Loup-Garou', font=police(34), fill=(255, 255, 255))
    d.rounded_rectangle([x, y + 100, x + 800, y + 410], 20, fill=(48, 22, 28), outline=rouge, width=3)
    d.text((x + 30, y + 120), 'Rôles distribués', font=police(34), fill=(255, 255, 255))
    roles = ['loup', 'voyante', 'sorciere', 'chasseur', 'villageois']
    base = Path('/home/claude/chantier/evenements/src/main/resources/assets/evenements/textures/gui/lg')
    for k, r in enumerate(roles):
        c = Image.open(base / f'role_{r}.png').convert('RGBA').resize((120, 164), Image.LANCZOS)
        im.alpha_composite(c, (x + 30 + k * 152, y + 190))
    d.rounded_rectangle([x, y + 440, x + 600, y + 520], 18, fill=rouge)
    d.text((x + 170, y + 458), 'Lancer la partie', font=police(36), fill=(255, 255, 255))


def c_guide(im, d, x, y):
    cols = [VERT, ORANGE, ORANGE, VERT, ROSE, OR, BLEU, (177, 140, 255)]
    for k, c in enumerate(cols):
        yy = y + 20 + k * 64
        d.ellipse([x, yy, x + 32, yy + 32], fill=c)
        d.rounded_rectangle([x + 50, yy + 8, x + 220, yy + 24], 8, fill=(220, 224, 230) if k == 1 else (90, 96, 108))
    vign = Scene(400, 400, s=44, oy=220)
    ile(vign, 2, 2)
    for xx in range(-2, 2):
        vign.bloc(xx, 0, -2, 'stone_bricks')
        vign.bloc(xx, 1, -2, 'light_blue_stained_glass', opacite=0.55)
    joueur(vign, 0.5, 0, 0.5, skin('steve'))
    im.paste(vign.rendre(ciel(400, 400)).convert('RGB'), (x + 270, y + 20))
    d.rounded_rectangle([x + 700, y + 20, x + 840, y + 52], 10, fill=(255, 255, 255))
    for k in range(3):
        d.rounded_rectangle([x + 700, y + 80 + k * 44, x + 830 - k * 30, y + 100 + k * 44], 8, fill=(120, 130, 145))
    d.rounded_rectangle([x + 700, y + 360, x + 840, y + 420], 14, fill=ORANGE)


def c_interface(im, d, x, y):
    for r in range(3):
        for c in range(9):
            xx, yy = x + c * 94, y + 30 + r * 94
            d.rounded_rectangle([xx, yy, xx + 84, yy + 84], 16, fill=(36, 40, 50))
    objets = ['diamond_pickaxe', 'iron_axe', 'diamond_sword', 'filled_map', 'spyglass', 'writable_book']
    for k, o in enumerate(objets):
        im.alpha_composite(objet(o, 60), (x + 12 + k * 94, y + 42))
    for c in range(9):
        xx = x + c * 94
        d.rounded_rectangle([xx, y + 350, xx + 84, y + 434], 16, fill=(36, 40, 50), outline=VERT if c == 2 else None, width=6)
    for k in range(10):
        d.ellipse([x + k * 40, y + 470, x + 30 + k * 40, y + 500], fill=(232, 77, 77))


if __name__ == '__main__':
    chantier('chantier.png', 'LISTE DES MATÉRIAUX')
    chantier('chantier-2.png', 'À PLUSIEURS AVEC DES SCHÉMAS')
    chantier('chantier-3.png', 'TOUT NOUVEAU LOOK')
    evenement('evenements.png', 'SOIRÉES ÉVÉNEMENTS', bloc=False)
    evenement('cachecache-blocs.png', 'DÉGUISE-TOI EN BLOC')
    evenement('carte-manoir.png', '6 CARTES DE CACHE-CACHE')
    cercle('loup-garou-cercle.png', 'EN CERCLE AUTOUR DU FEU')
    podium('cachecache-podium.png', 'MANCHES ET PODIUM')
    launcher('launcher.png', 'LE LAUNCHER')
    launcher('launcher-pack.png', 'MISES À JOUR SANS ERREUR')
    launcher('launcher-2.png', 'LAUNCHER 2.0')
    launcher('nouveau-look.png', 'NOUVEAU LOOK')
    launcher('profil.png', 'TON PROFIL')
    launcher('reparation.png', 'RÉPARATION')
    launcher('connexion.png', 'CONNEXION RAPIDE')
    launcher('launcher-rejoindre.png', "REJOINDRE L'ÉVÉNEMENT", "REJOINDRE")
    launcher('ecran-titre.png', 'NOUVEL ÉCRAN TITRE')
    ecran_jeu('souvenirs.png', 'LE JOURNAL', c_journal, OR, (40, 28, 0))
    ecran_jeu('visage.png', 'TA WEBCAM EN JEU', c_camera, ROSE, (42, 6, 20))
    ecran_jeu('durabilite.png', "L'USURE À L'ÉCRAN", c_durabilite, BLEU, (6, 26, 42))
    ecran_jeu('nouveau-look-mods.png', 'NOUVEAU LOOK', c_journal, OR, (40, 28, 0))
    ecran_jeu('evenement-ecran.png', 'ÉCRAN ÉVÉNEMENT', c_evenement)
    ecran_jeu('loup-garou-jeux.png', 'LE LOUP-GAROU EN UN CLIC', c_lg_jeux, (232, 77, 77), (46, 8, 8))
    ecran_jeu('guide.png', 'LE GUIDE DU SERVEUR', c_guide)
    ecran_jeu('interface-custom.png', 'NOUVELLE INTERFACE', c_interface)
