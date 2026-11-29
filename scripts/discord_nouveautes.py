"""Publie dans le salon #nouveautés du Discord les notes ajoutées à site/nouveautes.json depuis le commit AVANT.
Usage (GitHub Actions) : DISCORD_WEBHOOK=... python3 scripts/discord_nouveautes.py <sha_avant>"""
import json
import os
import subprocess
import sys
import urllib.request

SITE = 'https://mflahaut317.github.io/pixel-potes/'
webhook = os.environ.get('DISCORD_WEBHOOK', '').strip()
if not webhook:
    print('Pas de webhook Discord configuré : rien à publier.')
    sys.exit(0)

actuelles = json.load(open('site/nouveautes.json', encoding='utf-8'))
forcee = os.environ.get('PUBLIER', '').strip()
if forcee:
    # Lancement à la main : une note précise, choisie par son titre
    nouvelles = [n for n in actuelles if n['titre'] == forcee]
    if not nouvelles:
        print('Aucune nouveauté ne porte ce titre :', forcee)
        sys.exit(1)
else:
    avant = sys.argv[1] if len(sys.argv) > 1 else ''
    try:
        anciennes = json.loads(subprocess.check_output(['git', 'show', f'{avant}:site/nouveautes.json']))
    except Exception:
        print('Ancienne liste introuvable : on ne publie rien (évite de tout republier).')
        sys.exit(0)
    deja = {n['titre'] for n in anciennes}
    nouvelles = [n for n in actuelles if n['titre'] not in deja]
for n in reversed(nouvelles):  # dans l'ordre chronologique
    embed = {
        'title': n['titre'],
        'description': '\n'.join('• ' + d for d in n.get('details', [])),
        'color': 0x5BD16B,
        'url': SITE,
        'footer': {'text': ' · '.join(n.get('mods', []))},
    }
    if n.get('image'):
        embed['image'] = {'url': SITE + n['image']}
    corps = json.dumps({'username': 'Pixel Potes', 'embeds': [embed]}).encode()
    req = urllib.request.Request(webhook, data=corps, headers={'Content-Type': 'application/json', 'User-Agent': 'PixelPotes'})
    urllib.request.urlopen(req, timeout=15)
    print('Publié :', n['titre'])
if not nouvelles:
    print('Aucune nouveauté à publier.')
