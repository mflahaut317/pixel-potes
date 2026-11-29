"""Annonce dans le salon #événements du Discord les soirées ajoutées au programme (site/evenements.json)
depuis le commit AVANT. Les événements dont le titre contient « test » ne sont jamais annoncés.
Usage (GitHub Actions) : DISCORD_WEBHOOK_EVENEMENTS=... python3 scripts/discord_evenements.py <sha_avant>"""
import json
import os
import subprocess
import sys
import urllib.request
from datetime import datetime

SITE = 'https://mflahaut317.github.io/pixel-potes/'
COULEURS = {'cachecache': 0x5BD16B, 'loupgarou': 0xB18CFF}
webhook = os.environ.get('DISCORD_WEBHOOK_EVENEMENTS', '').strip()
if not webhook:
    print('Pas de webhook Discord pour les événements : rien à annoncer.')
    sys.exit(0)


def cle(e):
    return (e.get('date', ''), e.get('titre', ''))


actuels = json.load(open('site/evenements.json', encoding='utf-8'))
avant = sys.argv[1] if len(sys.argv) > 1 else ''
try:
    anciens = json.loads(subprocess.check_output(['git', 'show', f'{avant}:site/evenements.json']))
except Exception:
    anciens = None
if anciens is None:
    print('Ancien programme introuvable : on n\'annonce rien (évite de tout réannoncer).')
    sys.exit(0)

deja = {cle(e) for e in anciens}
for e in actuels:
    if cle(e) in deja or 'test' in e.get('titre', '').lower():
        continue
    try:
        quand = int(datetime.fromisoformat(e['date']).timestamp())
    except (KeyError, ValueError):
        continue
    lignes = [f"📅 <t:{quand}:F> (<t:{quand}:R>)", f"🎮 {e.get('jeu', 'Événement')}"]
    # (pas de durée : le programme met toujours 3 h par défaut, ce n'est pas une vraie information)
    lignes.append("Rejoins depuis le launcher : bouton « Rejoindre l'événement » quand ça commence.")
    embed = {'title': e.get('titre', 'Soirée événement'), 'description': '\n'.join(lignes),
             'color': COULEURS.get(e.get('jeu_id', ''), 0x5BD16B), 'url': SITE}
    corps = json.dumps({'username': 'Pixel Potes', 'content': '@everyone Nouvelle soirée au programme !',
                        'allowed_mentions': {'parse': ['everyone']}, 'embeds': [embed]}).encode()
    req = urllib.request.Request(webhook, data=corps, headers={'Content-Type': 'application/json', 'User-Agent': 'PixelPotes'})
    urllib.request.urlopen(req, timeout=15)
    print('Annoncé :', e.get('titre'))
