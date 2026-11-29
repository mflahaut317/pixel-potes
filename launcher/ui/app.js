const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const SITE = 'https://mflahaut317.github.io/pixel-potes/';
const SITE_BRUT = 'https://raw.githubusercontent.com/mflahaut317/pixel-potes/main/site/';

function element(tag, classe, texte) {
  const e = document.createElement(tag);
  if (classe) e.className = classe;
  if (texte !== undefined) e.textContent = texte;
  return e;
}

// ---------- Fenêtre sans bordure : réduire / fermer ----------
const fenetre = window.__TAURI__.window.getCurrentWindow();
$('reduire').addEventListener('click', () => fenetre.minimize());
$('fermer').addEventListener('click', () => fenetre.close());

// ---------- Navigation entre les pages ----------
function allerA(page) {
  document.querySelectorAll('.cote [data-page]').forEach((b) => b.classList.toggle('actif', b.dataset.page === page));
  document.querySelectorAll('.page').forEach((p) => p.classList.toggle('actif', p.id === 'page-' + page));
  if (page === 'profil') majPageProfil();
  if (page === 'evenements') majEvenements();
  fermerMenu();
}
document.querySelectorAll('.cote [data-page]').forEach((b) => b.addEventListener('click', () => allerA(b.dataset.page)));
$('dossier-cote').addEventListener('click', () => invoke('ouvrir_dossier').catch(() => { }));
$('site').addEventListener('click', () => invoke('ouvrir_lien', { url: SITE }).catch(() => { }));
let lienDiscord = '';
$('discord').addEventListener('click', () => lienDiscord && invoke('ouvrir_lien', { url: lienDiscord }).catch(() => { }));

// ---------- Menu du compte (en haut à droite) ----------
function fermerMenu() {
  $('menu-profil').hidden = true;
  $('profil').classList.remove('ouvert');
}
$('profil').addEventListener('click', (e) => {
  e.stopPropagation();
  const ouvrir = $('menu-profil').hidden;
  if (ouvrir) majStats();
  $('menu-profil').hidden = !ouvrir;
  $('profil').classList.toggle('ouvert', ouvrir);
});
$('menu-profil').addEventListener('click', (e) => e.stopPropagation());
document.addEventListener('click', fermerMenu);
$('menu-voir-profil').addEventListener('click', () => allerA('profil'));
$('menu-skin').addEventListener('click', () => { $('changer-skin').click(); fermerMenu(); });
$('menu-dossier').addEventListener('click', () => { invoke('ouvrir_dossier').catch(() => { }); fermerMenu(); });

// ---------- Paramètres (tiroir à droite) ----------
function ouvrirTiroir() {
  fermerMenu();
  chargerSources();
  $('tiroir').hidden = false;
  $('voile-tiroir').hidden = false;
}
function fermerTiroir() {
  $('tiroir').hidden = true;
  $('voile-tiroir').hidden = true;
}
$('regler').addEventListener('click', ouvrirTiroir);
$('fermer-tiroir').addEventListener('click', fermerTiroir);
$('voile-tiroir').addEventListener('click', fermerTiroir);
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') { fermerTiroir(); fermerMenu(); } });
$('auto').addEventListener('change', () => sauverReglages({ auto: $('auto').checked }));

// ---------- Profil Minecraft (compte connecté dans Prism) ----------
async function majProfil() {
  let p = null;
  try { p = await invoke('profil'); } catch (e) { }
  majComptes(!!(p && p.nom));
  if (p && p.nom) {
    const id = encodeURIComponent(p.uuid || p.nom);
    $('profil-nom').textContent = p.nom;
    $('menu-nom').textContent = p.nom;
    $('tete').src = $('menu-tete').src = `https://mc-heads.net/avatar/${id}/64`;
    $('info-pseudo').textContent = p.nom;
    $('skin').src = `https://mc-heads.net/body/${id}/220`;
    $('skin').hidden = false;
  } else {
    $('profil-nom').textContent = 'Se connecter';
    $('menu-nom').textContent = 'Pas encore connecté';
    $('tete').src = $('menu-tete').src = 'logo.png';
    $('info-pseudo').textContent = 'Pas encore connecté';
    $('skin').hidden = true;
  }
}

// Connexion, changement de compte et déconnexion (comptes gardés par Prism)
async function majComptes(connecte) {
  $('menu-connexion').hidden = connecte;
  $('menu-skin').hidden = !connecte;
  $('menu-ajouter').hidden = !connecte;
  $('menu-deconnexion').hidden = !connecte;
  $('menu-voir-profil').hidden = !connecte;
  let liste = [];
  try { liste = await invoke('comptes'); } catch (e) { }
  const zone = $('menu-comptes');
  zone.innerHTML = '';
  liste.filter((c) => !c.actif).forEach((c) => {
    const b = element('button', 'compte-autre');
    const img = document.createElement('img');
    img.src = `https://mc-heads.net/avatar/${encodeURIComponent(c.uuid || c.nom)}/32`;
    img.alt = '';
    b.append(img, document.createTextNode(c.nom), element('small', '', 'Utiliser'));
    b.addEventListener('click', async () => { await invoke('modifier_compte', { uuid: c.uuid, retirer: false }).catch(() => { }); majProfil(); });
    zone.appendChild(b);
  });
}
async function ouvrirConnexion() {
  fermerMenu();
  try {
    await invoke('ajouter_compte');
    message('Dans la fenêtre Prism : clique sur « Comptes » puis « Ajouter Microsoft » et connecte-toi. Ferme Prism quand c\'est fait.');
  } catch (e) { message('⚠ ' + e); }
}
$('menu-connexion').addEventListener('click', ouvrirConnexion);
$('menu-ajouter').addEventListener('click', ouvrirConnexion);
// Deux clics pour se déconnecter (pas de fenêtre de confirmation)
let confirmerDeconnexion = 0;
$('menu-deconnexion').addEventListener('click', async () => {
  const actif = (await invoke('comptes').catch(() => [])).find((c) => c.actif);
  if (!actif) return;
  if (Date.now() - confirmerDeconnexion > 4000) {
    confirmerDeconnexion = Date.now();
    $('menu-deconnexion').textContent = `Confirmer : déconnecter ${actif.nom}`;
    setTimeout(() => { $('menu-deconnexion').textContent = 'Se déconnecter'; }, 4000);
    return;
  }
  confirmerDeconnexion = 0;
  $('menu-deconnexion').textContent = 'Se déconnecter';
  await invoke('modifier_compte', { uuid: actif.uuid, retirer: true }).catch((e) => message('⚠ ' + e));
  fermerMenu();
  majProfil();
});
// Retour sur le launcher (après une connexion dans Prism) : le compte affiché se met à jour
window.addEventListener('focus', () => majProfil());

// ---------- Page profil ----------
function duree(s) {
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60);
  return h ? `${h} h ${String(m).padStart(2, '0')}` : `${m} min`;
}
async function majStats() {
  let s = {};
  try { s = (await invoke('statistiques')) || {}; } catch (e) { }
  $('menu-temps').textContent = '⏱ ' + duree(s.temps_s || 0) + ' de jeu';
  $('menu-parties').textContent = '▶ ' + (s.parties || 0) + ' partie' + ((s.parties || 0) > 1 ? 's' : '');
  $('derniere-partie').textContent = s.derniere_ms
    ? new Date(s.derniere_ms).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short' })
    : 'Jamais';
  return s;
}
async function majPageProfil() {
  majProfil();
  const s = await majStats();
  const jour = (ms) => new Date(ms).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });
  $('info-arrivee').textContent = s.premier_ms ? jour(s.premier_ms) : '–';
  $('info-temps').textContent = duree(s.temps_s || 0);
  $('info-parties').textContent = s.parties || 0;
  $('info-derniere').textContent = s.derniere_ms ? jour(s.derniere_ms) : 'Jamais';
}
$('changer-skin').addEventListener('click', () =>
  invoke('ouvrir_lien', { url: 'https://www.minecraft.net/fr-fr/msaprofile/mygames/editskin' }).catch(() => { }));

// ---------- État du serveur (toutes les 20 s) ----------
async function majServeur() {
  let e = { en_ligne: false };
  try { e = await invoke('etat_serveur'); } catch (err) { }
  $('point').className = 'point ' + (e.en_ligne ? 'on' : 'off');
  $('nb-joueurs').textContent = e.en_ligne ? `${e.joueurs} en jeu` : 'Hors ligne';
  $('point-jouer').className = $('point').className;
  $('nb-jouer').textContent = e.en_ligne ? e.joueurs : '–';
  $('bloc-joueurs').title = e.en_ligne ? 'Joueurs connectés' + (e.version ? ' · Minecraft ' + e.version : '') : 'Serveur hors ligne';
  $('ping').textContent = e.en_ligne ? `${e.ping_ms} ms` : '';
  $('pastille-serveur').title = e.local ? 'Ping vu par les potes (toi, tu joues en direct depuis la maison)' : '';
  const noms = $('noms');
  noms.innerHTML = '';
  for (const n of (e.noms || [])) {
    const t = element('div', 'joueur');
    const img = document.createElement('img');
    img.src = `https://mc-heads.net/avatar/${encodeURIComponent(n)}/48`;
    img.alt = '';
    t.appendChild(img);
    t.appendChild(document.createTextNode(n));
    noms.appendChild(t);
  }
}

// ---------- Nouveautés : écrites à la main sur le site, sinon l'historique du pack ----------
const COULEURS = ['#5bd16b', '#f2c94c', '#56a0ff', '#ff6b6b'];
function dateCourte(iso) {
  return new Date(iso).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' });
}
function carte(date, titre, i) {
  const c = element('div', 'carte');
  c.appendChild(element('div', 'date', dateCourte(date)));
  const t = element('div', 'titre');
  const carre = element('span', 'carre');
  carre.style.background = COULEURS[i % COULEURS.length];
  t.appendChild(carre);
  t.appendChild(document.createTextNode(titre));
  c.appendChild(t);
  return c;
}
// Les 3 dernières nouveautés en grandes cartes sur l'accueil (image facultative : champ « image » dans nouveautes.json)
const DEGRADES = [
  'linear-gradient(135deg,#5bd16b,#1d4a2a)', 'linear-gradient(135deg,#f2c94c,#5a3d1c)',
  'linear-gradient(135deg,#56a0ff,#1c2f5a)', 'linear-gradient(135deg,#ff6b6b,#4a1d2e)',
];
function apercuNouveautes(entrees) {
  const zone = $('apercu-nouveautes');
  zone.innerHTML = '';
  entrees.slice(0, 3).forEach((n, i) => {
    const c = element('button', 'carte-image');
    const img = element('div', 'img');
    img.style.background = n.image ? `center / cover no-repeat url("${adresseMedia(n.image)}")` : DEGRADES[i % DEGRADES.length];
    c.appendChild(img);
    c.appendChild(element('div', 'ombre'));
    const contenu = element('div', 'contenu');
    contenu.appendChild(element('b', '', n.titre));
    const auteur = element('div', 'auteur');
    const tete = document.createElement('img');
    tete.src = n.auteur ? 'https://mc-heads.net/avatar/' + encodeURIComponent(n.auteur) + '/32' : 'logo.png';
    auteur.appendChild(tete);
    auteur.appendChild(document.createTextNode(n.auteur || 'Pixel Potes'));
    auteur.appendChild(element('span', 'doux', new Date(n.date).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' })));
    contenu.appendChild(auteur);
    c.appendChild(contenu);
    c.addEventListener('click', () => allerA('nouveautes'));
    zone.appendChild(c);
  });
}
$('voir-nouveautes').addEventListener('click', () => allerA('nouveautes'));

async function majNouveautes() {
  const liste = $('nouveautes');
  try {
    const r = await fetch(SITE_BRUT + 'nouveautes.json', { cache: 'no-store' });
    if (!r.ok) throw new Error('absent');
    const entrees = await r.json();
    apercuNouveautes(entrees);
    liste.innerHTML = '';
    entrees.forEach((n, i) => {
      const c = carte(n.date, n.titre, i);
      if (n.image) {
        const img = element('div', 'carte-banniere');
        img.style.backgroundImage = `url("${adresseMedia(n.image)}")`;
        c.prepend(img);
      }
      if (n.mods && n.mods.length) {
        const mods = element('div', 'mods');
        for (const m of n.mods) mods.appendChild(element('span', 'mod', m));
        c.appendChild(mods);
      }
      if (n.details && n.details.length) {
        const ul = element('ul');
        for (const d of n.details) ul.appendChild(element('li', '', d));
        c.appendChild(ul);
      }
      liste.appendChild(c);
    });
    if (!entrees.length) liste.innerHTML = '<div class="vide">Rien de neuf.</div>';
  } catch (err) {
    await historiquePack(liste);
  }
}
async function historiquePack(liste) {
  try {
    const r = await fetch('https://api.github.com/repos/mflahaut317/survie-pack/commits?per_page=8');
    const commits = await r.json();
    liste.innerHTML = '';
    commits.forEach((c, i) => liste.appendChild(carte(c.commit.author.date, c.commit.message.split('\n')[0], i)));
    apercuNouveautes(commits.map((c) => ({ date: c.commit.author.date, titre: c.commit.message.split('\n')[0] })));
  } catch (err) {
    liste.innerHTML = '<div class="vide">Nouveautés indisponibles (pas d\'Internet ?).</div>';
  }
}

// ---------- Liste des mods (lue dans le pack) ----------
function joliNom(fichier) {
  const nom = fichier.replace(/^.*\//, '').replace(/\.pw\.toml$/, '').replace(/[-_]+/g, ' ');
  return nom.charAt(0).toUpperCase() + nom.slice(1);
}
$('liste-mods').addEventListener('click', async () => {
  $('fenetre-mods').hidden = false;
  const zone = $('mods');
  zone.innerHTML = '<span>Chargement…</span>';
  try {
    const r = await fetch('https://raw.githubusercontent.com/mflahaut317/survie-pack/main/index.toml', { cache: 'no-store' });
    const texte = await r.text();
    const mods = [...texte.matchAll(/file\s*=\s*"(mods\/[^"]+\.pw\.toml)"/g)].map((m) => joliNom(m[1]));
    mods.sort((a, b) => a.localeCompare(b, 'fr'));
    zone.innerHTML = '';
    for (const m of mods) zone.appendChild(element('span', '', m));
    if (!mods.length) zone.innerHTML = '<span>Aucun mod trouvé.</span>';
  } catch (e) {
    zone.innerHTML = '<span>Liste indisponible (pas d\'Internet ?).</span>';
  }
});
document.querySelectorAll('[data-fermer]').forEach((b) => b.addEventListener('click', () => { $(b.dataset.fermer).hidden = true; }));
document.querySelectorAll('.voile').forEach((v) => v.addEventListener('click', (e) => {
  if (e.target === v && v.id !== 'plantage') v.hidden = true;
}));

// ---------- Réglages du launcher (fichier sur le PC) ----------
let reglagesPromesse = null;
function lireReglages() {
  if (!reglagesPromesse) {
    reglagesPromesse = (async () => {
      let r = {};
      try { r = (await invoke('lire_reglages')) || {}; } catch (e) { }
      return r;
    })();
  }
  return reglagesPromesse;
}
async function sauverReglages(changement) {
  const r = await lireReglages();
  Object.assign(r, changement);
  try { await invoke('sauver_reglages', { reglages: r }); } catch (e) { }
}

// ---------- Mémoire ----------
function afficherRam() {
  const go = $('ram').value / 1024;
  $('conseil').textContent = go > 6
    ? 'Trop de mémoire peut provoquer des saccades : 4 à 6 Go suffisent'
    : '4 à 6 Go conseillés avec les shaders';
  $('conseil').style.color = go > 6 ? '#f2c94c' : '';
  $('ram-valeur').textContent = (Number.isInteger(go) ? go : go.toFixed(1).replace('.', ',')) + ' Go';
}
async function initRam() {
  try {
    const total = await invoke('memoire_totale');
    // On laisse au moins 2,5 Go à Windows
    $('ram').max = Math.max(2048, Math.min(12288, Math.floor((total - 2560) / 512) * 512));
  } catch (e) { /* valeurs par défaut */ }
  const r = await lireReglages();
  $('ram').value = Math.min(r.ram || 4096, $('ram').max);
  afficherRam();
}
$('ram').addEventListener('input', afficherRam);
$('ram').addEventListener('change', () => sauverReglages({ ram: parseInt($('ram').value, 10) }));

// ---------- Affichage ----------
function lireAffichage() {
  return {
    mode: $('mode').value,
    largeur: parseInt($('largeur').value, 10) || 1280,
    hauteur: parseInt($('hauteur').value, 10) || 720,
  };
}
function sauverAffichage() {
  sauverReglages({ affichage: lireAffichage() });
  $('taille').style.display = $('mode').value === 'fenetre' ? '' : 'none';
}
(async function chargerAffichage() {
  const r = await lireReglages();
  const a = r.affichage;
  if (a) { $('mode').value = a.mode; $('largeur').value = a.largeur; $('hauteur').value = a.hauteur; }
  $('taille').style.display = $('mode').value === 'fenetre' ? '' : 'none';
})();
['mode', 'largeur', 'hauteur'].forEach((id) => $(id).addEventListener('change', sauverAffichage));

// ---------- Import des réglages d'un autre Minecraft ----------
let sourcesChargees = false;
async function chargerSources() {
  if (sourcesChargees) return;
  sourcesChargees = true;
  const choix = $('sources');
  try {
    const sources = await invoke('sources_options');
    choix.innerHTML = '';
    for (const s of sources) {
      const o = document.createElement('option');
      o.value = s.chemin;
      o.textContent = s.nom;
      choix.appendChild(o);
    }
    if (!sources.length) choix.innerHTML = '<option value="">Aucun autre Minecraft trouvé</option>';
    const r = await lireReglages();
    if (r.source && sources.some((x) => x.chemin === r.source)) choix.value = r.source;
  } catch (e) {
    choix.innerHTML = '<option value="">Recherche impossible</option>';
    sourcesChargees = false;
  }
}
$('sources').addEventListener('change', () => sauverReglages({ source: $('sources').value }));
$('importer').addEventListener('click', async () => {
  const chemin = $('sources').value;
  if (!chemin) return;
  sauverReglages({ source: chemin });
  try {
    await invoke('importer_options', { chemin });
    $('import-resultat').textContent = '✔ Réglages importés. Ils seront appliqués au prochain lancement.';
  } catch (e) {
    $('import-resultat').textContent = '⚠ ' + e;
  }
});
$('dossier').addEventListener('click', () => invoke('ouvrir_dossier').catch(() => { }));

// ---------- Progression (pastille du haut) ----------
function progression(texte, pourcent, rouet = true) {
  $('progression').hidden = false;
  $('progression-texte').textContent = texte;
  $('progression-pourcent').textContent = pourcent === null ? '' : pourcent + ' %';
  $('barre').style.width = (pourcent === null ? 100 : pourcent) + '%';
  document.querySelector('#progression .rouet').hidden = !rouet;
}
function message(texte) {
  $('message').textContent = texte;
  $('message').hidden = !texte;
}

let miseAJourEnCours = false;
let versionTelechargee = '';
listen('progression', (ev) => {
  const pourcent = Math.round(ev.payload.pourcent * 100);
  if (miseAJourEnCours) {
    // Mise à jour du launcher : la progression s'affiche dans le bandeau
    $('barre-maj').hidden = false;
    $('barre-maj-remplie').style.width = pourcent + '%';
    $('banniere-texte').textContent = pourcent >= 100
      ? 'Installation… le launcher va redémarrer tout seul.'
      : `Téléchargement de la ${versionTelechargee ? 'version ' + versionTelechargee : 'mise à jour'}… ${pourcent} %`;
    return;
  }
  progression(ev.payload.texte, pourcent);
});

// ---------- JOUER ----------
let jeuEnOuverture = false;
// Version minimale du launcher exigée pour jouer (relevée seulement pour les mises à jour importantes)
async function versionMinimale() {
  try {
    const r = await fetch(SITE_BRUT + 'serveur.json', { cache: 'no-store' });
    return (await r.json()).launcher_minimum || '';
  } catch (e) {
    return '';
  }
}
function boutonJouer(actif, texte) {
  $('jouer').disabled = !actif;
  $('jouer-texte').textContent = texte;
}

$('jouer').addEventListener('click', () => lancerJeu(false));
$('rejoindre-evenement').addEventListener('click', () => { allerA('accueil'); lancerJeu(true); });

// evenement = vrai : le jeu se connecte au serveur et envoie « /event rejoindre » dès l'arrivée
async function lancerJeu(evenement) {
  const minimum = await versionMinimale();
  let actuelle = '';
  try { actuelle = await window.__TAURI__.app.getVersion(); } catch (e) { }
  if (minimum && actuelle && plusRecente(minimum, actuelle)) {
    message(`⚠ Mets à jour le launcher pour jouer (version ${minimum} minimum) : clique sur « Mettre à jour » en haut.`);
    $('banniere-texte').textContent = `Mise à jour obligatoire : la version ${minimum} est nécessaire pour rejoindre le serveur.`;
    $('banniere').hidden = false;
    return;
  }
  boutonJouer(false, 'Lancement…');
  message('');
  progression('Préparation…', 0);
  try {
    await sauverReglages({ ram: parseInt($('ram').value, 10), affichage: lireAffichage() });
    const r = await lireReglages();
    const issue = await invoke('jouer', { ramMo: parseInt($('ram').value, 10), affichage: lireAffichage(), auto: r.auto !== false, evenement });
    if (issue === 'connexion') {
      $('progression').hidden = true;
      message('Première fois : dans la fenêtre Prism, clique sur « Comptes » puis « Ajouter Microsoft » et connecte-toi. Ferme Prism, puis reclique sur JOUER.');
    } else {
      // Le launcher reste affiché jusqu'à l'ouverture du jeu (il se cache tout seul à ce moment-là)
      jeuEnOuverture = true;
      progression('Ouverture du jeu… Sur un PC lent ou au premier lancement, ça peut prendre quelques minutes.', null);
      return;
    }
  } catch (err) {
    $('progression').hidden = true;
    message('⚠ ' + err);
  }
  setTimeout(() => { boutonJouer(true, 'Jouer'); majProfil(); }, 5000);
}

// ---------- Mise à jour du launcher ----------
function plusRecente(a, b) {
  const x = a.split('.').map(Number), y = b.split('.').map(Number);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  }
  return false;
}
// Dernière version publiée : la plus récente entre la publication GitHub (sa description) et le site.
// Les deux peuvent avoir un peu de retard (cache, limite de requêtes de GitHub) : on garde la plus haute.
async function derniereVersion() {
  // version.json est écrit par la compilation du launcher ; lu sans cache (paramètre unique).
  // L'API GitHub (limitée à 60 demandes/heure pour toute la maison) seulement en dernier recours.
  const lire = (url) => fetch(url + '?t=' + Date.now(), { cache: 'no-store' })
    .then((r) => r.json()).then((v) => v.version || '').catch(() => '');
  const lues = await Promise.all([lire(SITE_BRUT + 'version.json'), lire(SITE + 'version.json')]);
  if (!lues.some(Boolean)) {
    lues.push(await fetch('https://api.github.com/repos/mflahaut317/pixel-potes/releases/tags/launcher', { cache: 'no-store' })
      .then((r) => r.json())
      .then((p) => ((p.body || '').match(/version\s*:\s*([\d.]+)/i) || [])[1] || '')
      .catch(() => ''));
  }
  return lues.reduce((max, v) => (v && (!max || plusRecente(v, max)) ? v : max), '');
}
async function verifierMiseAJour() {
  if (miseAJourEnCours) return;
  let actuelle = '';
  try { actuelle = await window.__TAURI__.app.getVersion(); } catch (e) { return; }
  $('version').textContent = 'Pixel Potes ' + actuelle;
  $('version-titre').textContent = 'v ' + actuelle;
  try {
    const version = await derniereVersion();
    if (version && plusRecente(version, actuelle)) {
      $('banniere-texte').textContent = `La version ${version} du launcher est disponible (tu as la ${actuelle}).`;
      $('banniere').hidden = false;
    }
  } catch (e) { /* pas d'Internet : on réessaiera plus tard */ }
}
$('maj').addEventListener('click', async () => {
  miseAJourEnCours = true;
  $('maj').hidden = true;
  // Le launcher télécharge toujours la toute dernière version : on l'affiche telle quelle
  const version = await derniereVersion();
  versionTelechargee = version;
  $('banniere-texte').textContent = `Téléchargement de la ${versionTelechargee ? 'version ' + versionTelechargee : 'mise à jour'}… 0 %`;
  $('barre-maj').hidden = false;
  try {
    await invoke('mettre_a_jour');
  } catch (e) {
    miseAJourEnCours = false;
    $('banniere-texte').textContent = '⚠ ' + e;
    $('barre-maj').hidden = true;
    $('maj').hidden = false;
    $('maj').textContent = 'Réessayer';
  }
});

// ---------- Réparer ----------
let reparationEnCours = false;
async function lancerReparation(sortie) {
  if (reparationEnCours) return;
  reparationEnCours = true;
  $('jouer').disabled = true;
  sortie.textContent = 'Réparation en cours… (ça peut prendre quelques minutes)';
  try {
    await invoke('reparer', { ramMo: parseInt($('ram').value, 10), affichage: lireAffichage() });
    sortie.textContent = '✔ Réparation terminée : tu peux relancer le jeu.';
  } catch (e) {
    sortie.textContent = '⚠ ' + e;
  }
  $('progression').hidden = true;
  reparationEnCours = false;
  $('jouer').disabled = false;
}
$('reparer').addEventListener('click', () => lancerReparation($('reparer-resultat')));

// ---------- Plantages ----------
let plantageActuel = null;
function montrerPlantage(p) {
  plantageActuel = p;
  $('plantage-date').textContent = 'Plantage du ' + new Date(p.date_ms).toLocaleString('fr-FR');
  // le début du rapport, où se trouve la cause
  $('plantage-extrait').textContent = p.texte.split('\n').slice(0, 60).join('\n');
  $('plantage-resultat').textContent = '';
  $('plantage').hidden = false;
}
async function fermerPlantage() {
  $('plantage').hidden = true;
  if (plantageActuel) await sauverReglages({ vu_plantage: plantageActuel.date_ms });
}
// Le jeu ne s'est pas ouvert au bout de 4 min : Prism est remontré, avec son message
listen('bloque', () => {
  jeuEnOuverture = false;
  $('progression').hidden = true;
  message('⚠ Le jeu ne s\'est pas ouvert. La fenêtre de Prism est maintenant visible : lis son message '
    + '(connexion au compte, Java…). Si rien ne s\'affiche, essaie ⚙ → Réparer.');
  boutonJouer(true, 'Jouer');
});
// Jeu quitté : le launcher réapparaît, prêt à relancer
listen('jeu_ferme', () => {
  jeuEnOuverture = false;
  $('progression').hidden = true;
  message('');
  boutonJouer(true, 'Jouer');
  majProfil();
});
listen('plantage', (ev) => {
  $('progression').hidden = true;
  montrerPlantage(ev.payload);
});
$('fermer-plantage').addEventListener('click', fermerPlantage);
$('copier-plantage').addEventListener('click', async () => {
  if (!plantageActuel) return;
  try {
    await navigator.clipboard.writeText(plantageActuel.texte);
    $('plantage-resultat').textContent = '✔ Rapport copié : colle-le dans un message à Maxence (Ctrl+V).';
  } catch (e) {
    $('plantage-resultat').textContent = 'Copie impossible : ouvre le dossier des rapports et envoie le fichier.';
  }
});
$('ouvrir-rapports').addEventListener('click', () => invoke('ouvrir_rapports').catch(() => { }));
$('reparer-plantage').addEventListener('click', () => lancerReparation($('plantage-resultat')));
$('voir-plantage').addEventListener('click', async () => {
  const p = await invoke('dernier_plantage', { depuisMs: 0 }).catch(() => null);
  if (p) montrerPlantage(p);
  else $('reparer-resultat').textContent = 'Aucun plantage enregistré. 👍';
});
(async () => {
  // Au démarrage : un plantage pas encore vu ?
  const r = await lireReglages();
  const p = await invoke('dernier_plantage', { depuisMs: r.vu_plantage || 0 }).catch(() => null);
  if (p && r.vu_plantage !== undefined) montrerPlantage(p);
  else if (p) await sauverReglages({ vu_plantage: p.date_ms }); // premier lancement : on ne ressort pas les vieux plantages
})();

// ---------- Thème : réglé en ligne (site/theme.json), appliqué en direct chez tout le monde ----------
function adresseMedia(m) {
  if (!m) return '';
  return /^https?:/.test(m) ? m : SITE_BRUT + m;
}
async function appliquerTheme() {
  let t;
  try {
    const r = await fetch(SITE_BRUT + 'theme.json', { cache: 'no-store' });
    t = await r.json();
  } catch (e) { return; }
  const c = t.couleurs || {};
  const racine = document.documentElement.style;
  if (c.accent) racine.setProperty('--vert', c.accent);
  if (c.accent_fonce) racine.setProperty('--vert-fonce', c.accent_fonce);
  if (c.carte) racine.setProperty('--carte', c.carte);
  if (c.texte) racine.setProperty('--texte', c.texte);
  if (c.doux) racine.setProperty('--doux', c.doux);
  if (c.fond) racine.setProperty('--fond', c.fond);
  if (t.nom) $('nom').textContent = t.nom;
  lienDiscord = t.discord || '';
  $('discord').hidden = !lienDiscord;
  if (t.sous_titre) $('sous-titre').textContent = t.sous_titre;
  $('annonce').textContent = t.message || '';
  $('annonce').hidden = !t.message;
  // Fond : vidéo en boucle, sinon image, sinon le quadrillage d'origine
  const video = adresseMedia(t.fond_video), image = adresseMedia(t.fond_image);
  const fond = $('fond');
  if (video) {
    if ($('fond-video').getAttribute('src') !== video) $('fond-video').src = video;
    $('fond-video').hidden = false;
  } else {
    $('fond-video').hidden = true;
    $('fond-video').removeAttribute('src');
  }
  fond.classList.toggle('image', !video && !!image);
  fond.style.background = !video && image ? `center / cover no-repeat url("${image}")` : '';
  // Sans image, le voile reste léger pour garder le quadrillage visible
  $('fond-voile').style.opacity = (video || image) ? (t.fond_assombrir ?? 1) : 0.35;
}

// ---------- Événements (site/evenements.json) ----------
let evenements = [];
function dateLongue(iso) {
  return new Date(iso).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' });
}
async function majEvenements() {
  try {
    // Le site (GitHub Pages) avec un paramètre unique : pas de cache, et pas l'API GitHub (limitée à 60 demandes
    // par heure pour toute la maison). Le dépôt brut en secours.
    let r = await fetch(SITE + 'evenements.json?t=' + Date.now(), { cache: 'no-store' }).catch(() => null);
    if (!r || !r.ok) r = await fetch(SITE_BRUT + 'evenements.json?t=' + Date.now(), { cache: 'no-store' });
    evenements = (await r.json()).filter((e) => new Date(e.date).getTime() + (e.duree_h || 3) * 3600e3 > Date.now())
      .sort((x, y) => new Date(x.date) - new Date(y.date));
  } catch (e) { return; }
  const liste = $('liste-evenements');
  liste.innerHTML = '';
  evenements.slice(1).forEach((e, i) => {
    const c = carte(e.date, e.titre, i + 1);
    c.querySelector('.date').textContent = dateLongue(e.date);
    if (e.jeu) { const m = element('div', 'mods'); m.appendChild(element('span', 'mod', e.jeu)); c.appendChild(m); }
    if (e.description) { const ul = element('ul'); ul.appendChild(element('li', '', e.description)); c.appendChild(ul); }
    liste.appendChild(c);
  });
  const p = evenements[0];
  $('prochain').hidden = !p;
  if (p) {
    $('prochain-titre').textContent = p.titre;
    $('prochain-texte').textContent = dateLongue(p.date) + (p.jeu ? ' · ' + p.jeu : '') + (p.description ? ' — ' + p.description : '');
  } else {
    liste.innerHTML = '<div class="vide">Aucun événement prévu pour le moment.</div>';
  }
  compteARebours();
}
function compteARebours() {
  const p = evenements[0];
  const puce = $('puce-evenement');
  const pastille = $('pastille-evenement');
  pastille.hidden = !p;
  if (!p) { puce.hidden = true; $('rejoindre-evenement').hidden = true; return; }
  const ms = new Date(p.date).getTime() - Date.now();
  pastille.classList.toggle('en-cours', ms <= 0);
  // Bouton « Rejoindre l'événement » : de 30 min avant jusqu'à la fin
  $('rejoindre-evenement').hidden = ms > 30 * 60 * 1000;
  $('rejoindre-evenement').disabled = $('jouer').disabled;
  pastille.title = p.titre;
  if (ms <= 0) {
    $('compte').innerHTML = '<div><b>EN COURS</b><small>REJOINS-NOUS !</small></div>';
    puce.textContent = 'ÉVÉNEMENT EN COURS';
    puce.hidden = false;
    return;
  }
  const j = Math.floor(ms / 864e5), h = Math.floor(ms / 36e5) % 24, m = Math.floor(ms / 6e4) % 60, s = Math.floor(ms / 1e3) % 60;
  $('compte').innerHTML = [[j, 'JOURS'], [h, 'HEURES'], [m, 'MIN'], [s, 'SEC']]
    .map(([v, l]) => `<div><b>${String(v).padStart(2, '0')}</b><small>${l}</small></div>`).join('');
  const memeJour = new Date(p.date).toDateString() === new Date().toDateString();
  puce.textContent = memeJour ? 'ÉVÉNEMENT CE SOIR · ' + new Date(p.date).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }) : '';
  puce.hidden = !memeJour;
}

// ---------- Démarrage ----------
majEvenements();
setInterval(majEvenements, 2 * 60 * 1000);
setInterval(compteARebours, 1000);
majProfil();
majStats();
lireReglages().then((r) => { $('auto').checked = r.auto !== false; });
majServeur();
setInterval(majServeur, 20000);
majNouveautes();
setInterval(majNouveautes, 5 * 60 * 1000);
initRam();
verifierMiseAJour();
setInterval(verifierMiseAJour, 5 * 60 * 1000);
appliquerTheme();
setInterval(appliquerTheme, 5 * 60 * 1000);
