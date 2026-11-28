const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// ---------- État du serveur (toutes les 20 s) ----------
function afficherJauge(joueurs, max) {
  const part = max > 0 ? Math.min(1, joueurs / max) : 0;
  // un petit bout reste visible même à 0, pour que la jauge se lise
  $('jauge-valeur').style.strokeDashoffset = 314.16 * (1 - Math.max(part, 0.02));
}
async function majServeur() {
  let e = { en_ligne: false };
  try { e = await invoke('etat_serveur'); } catch (err) { }
  $('pastille').className = 'pastille ' + (e.en_ligne ? 'on' : 'off');
  $('point').className = 'point ' + (e.en_ligne ? 'on' : 'off');
  $('etat-texte').textContent = e.en_ligne ? 'En ligne' : 'Hors ligne';
  $('nb-joueurs').textContent = e.en_ligne ? e.joueurs : '–';
  $('nb-max').textContent = e.en_ligne ? '/' + e.max : '';
  afficherJauge(e.en_ligne ? e.joueurs : 0, e.en_ligne ? e.max : 1);
  $('joueurs').textContent = !e.en_ligne
    ? 'Le serveur est éteint ou injoignable.'
    : (e.joueurs === 0 ? 'Personne pour le moment : lance-toi !' : '');
  const noms = $('noms');
  noms.innerHTML = '';
  for (const n of (e.noms || [])) {
    const li = document.createElement('li');
    const img = document.createElement('img');
    img.src = `https://mc-heads.net/avatar/${encodeURIComponent(n)}/36`;
    img.alt = '';
    li.appendChild(img);
    li.appendChild(document.createTextNode(n));
    noms.appendChild(li);
  }
  $('version-jeu').textContent = e.en_ligne && e.version ? 'Minecraft ' + e.version : 'Minecraft –';
  const barres = !e.en_ligne ? 0 : e.ping_ms < 60 ? 4 : e.ping_ms < 120 ? 3 : e.ping_ms < 250 ? 2 : 1;
  document.querySelectorAll('#signal i').forEach((b, i) => b.classList.toggle('allume', i < barres));
  $('ping').textContent = e.en_ligne ? `${e.ping_ms} ms` : '';
  $('signal').title = e.local ? 'Ping vu par les potes (toi, tu joues en direct depuis la maison)' : 'Ping';
}

// ---------- Nouveautés : écrites à la main sur le site, sinon l'historique du pack ----------
function dateCourte(iso) {
  return new Date(iso).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' });
}
function element(tag, classe, texte) {
  const e = document.createElement(tag);
  if (classe) e.className = classe;
  if (texte !== undefined) e.textContent = texte;
  return e;
}
async function majNouveautes() {
  const liste = $('nouveautes');
  try {
    const r = await fetch('https://raw.githubusercontent.com/mflahaut317/pixel-potes/main/site/nouveautes.json', { cache: 'no-store' });
    if (!r.ok) throw new Error('absent');
    const entrees = await r.json();
    liste.innerHTML = '';
    for (const n of entrees) {
      const li = element('li');
      li.appendChild(element('div', 'date', dateCourte(n.date)));
      li.appendChild(element('div', 'titre', n.titre));
      if (n.mods && n.mods.length) {
        const mods = element('div', 'mods');
        for (const m of n.mods) mods.appendChild(element('span', 'mod', m));
        li.appendChild(mods);
      }
      if (n.details && n.details.length) {
        const ul = element('ul', 'details');
        for (const d of n.details) ul.appendChild(element('li', '', d));
        li.appendChild(ul);
      }
      liste.appendChild(li);
    }
    if (!entrees.length) liste.innerHTML = '<li class="vide">Rien de neuf.</li>';
  } catch (err) {
    await historiquePack(liste);
  }
}
async function historiquePack(liste) {
  try {
    const r = await fetch('https://api.github.com/repos/mflahaut317/survie-pack/commits?per_page=8');
    const commits = await r.json();
    liste.innerHTML = '';
    for (const c of commits) {
      const message = c.commit.message.split('\n')[0];
      const li = element('li');
      li.appendChild(element('div', 'date', dateCourte(c.commit.author.date)));
      li.appendChild(element('div', 'msg', message.replace(/^Mise à jour :\s*/, 'Mise à jour : ')));
      liste.appendChild(li);
    }
  } catch (err) {
    liste.innerHTML = '<li class="vide">Nouveautés indisponibles (pas d\'Internet ?).</li>';
  }
}

// ---------- Réglages du launcher (fichier sur le PC) ----------
let reglagesPromesse = null;
function lireReglages() {
  if (!reglagesPromesse) {
    reglagesPromesse = (async () => {
      let r = {};
      try { r = (await invoke('lire_reglages')) || {}; } catch (e) { }
      // anciens réglages du navigateur intégré, repris une fois
      try {
        if (!r.ram && localStorage.getItem('ram')) r.ram = parseInt(localStorage.getItem('ram'), 10);
        if (!r.affichage && localStorage.getItem('affichage')) r.affichage = JSON.parse(localStorage.getItem('affichage'));
      } catch (e) { }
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
    const max = Math.max(2048, Math.min(12288, Math.floor((total - 2560) / 512) * 512));
    $('ram').max = max;
  } catch (e) { /* valeurs par défaut */ }
  const r = await lireReglages();
  const ram = r.ram || 4096;
  $('ram').value = Math.min(ram, $('ram').max);
  afficherRam();
}
$('ram').addEventListener('input', afficherRam);
$('ram').addEventListener('change', () => sauverReglages({ ram: parseInt($('ram').value, 10) }));

// ---------- JOUER ----------
let miseAJourEnCours = false;
listen('progression', (ev) => {
  const pourcent = Math.round(ev.payload.pourcent * 100);
  if (miseAJourEnCours) {
    // Mise à jour du launcher : la progression s'affiche dans le bandeau
    $('barre-maj').hidden = false;
    $('barre-maj-remplie').style.width = pourcent + '%';
    $('banniere-texte').textContent = pourcent >= 100
      ? 'Installation… le launcher va redémarrer tout seul.'
      : `Téléchargement de la mise à jour… ${pourcent} %`;
    return;
  }
  $('progression').hidden = false;
  $('progression-texte').textContent = ev.payload.texte;
  $('barre').style.width = pourcent + '%';
});

// Version minimale du launcher exigée pour jouer (relevée seulement pour les mises à jour importantes)
async function versionMinimale() {
  try {
    const r = await fetch('https://raw.githubusercontent.com/mflahaut317/pixel-potes/main/site/serveur.json', { cache: 'no-store' });
    return (await r.json()).launcher_minimum || '';
  } catch (e) {
    return '';
  }
}

$('jouer').addEventListener('click', async () => {
  const bouton = $('jouer');
  const minimum = await versionMinimale();
  let actuelle = '';
  try { actuelle = await window.__TAURI__.app.getVersion(); } catch (e) { }
  if (minimum && actuelle && plusRecente(minimum, actuelle)) {
    $('progression').hidden = false;
    $('barre').style.width = '0';
    $('progression-texte').textContent = `⚠ Mets à jour le launcher pour jouer (version ${minimum} minimum) : clique sur « Mettre à jour » en haut.`;
    $('banniere-texte').textContent = `Mise à jour obligatoire : la version ${minimum} est nécessaire pour rejoindre le serveur.`;
    $('banniere').hidden = false;
    return;
  }
  bouton.disabled = true;
  bouton.textContent = '…';
  $('progression').hidden = false;
  try {
    await sauverReglages({ ram: parseInt($('ram').value, 10), affichage: lireAffichage() });
    const issue = await invoke('jouer', { ramMo: parseInt($('ram').value, 10), affichage: lireAffichage() });
    if (issue === 'connexion') {
      $('progression-texte').textContent =
        'Première fois : dans la fenêtre Prism, clique sur « Comptes » puis « Ajouter Microsoft » et connecte-toi. Ferme Prism, puis reclique sur JOUER.';
      $('barre').style.width = '100%';
    } else {
      $('progression-texte').textContent = 'Le jeu démarre… Bon jeu ! (le launcher va se fermer)';
      $('barre').style.width = '100%';
    }
  } catch (err) {
    $('progression-texte').textContent = '⚠ ' + err;
    $('barre').style.width = '0';
  }
  setTimeout(() => {
    bouton.disabled = false;
    bouton.textContent = 'JOUER';
  }, 5000);
});

majServeur();
setInterval(majServeur, 20000);
majNouveautes();
setInterval(majNouveautes, 5 * 60 * 1000); // nouveautés rafraîchies toutes les 5 minutes
initRam();

// ---------- Paramètres ----------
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
  if (r.source) $('sources').dataset.choix = r.source;
  $('taille').style.display = $('mode').value === 'fenetre' ? '' : 'none';
})();
['mode', 'largeur', 'hauteur'].forEach((id) => $(id).addEventListener('change', sauverAffichage));

$('ouvrir-reglages').addEventListener('click', async () => {
  $('reglages').hidden = false;
  $('import-resultat').textContent = '';
  const choix = $('sources');
  choix.innerHTML = '';
  try {
    const sources = await invoke('sources_options');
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
  }
});
$('fermer-reglages').addEventListener('click', () => { $('reglages').hidden = true; });
$('reglages').addEventListener('click', (e) => { if (e.target === $('reglages')) $('reglages').hidden = true; });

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

// ---------- Mise à jour du launcher ----------
function plusRecente(a, b) {
  const x = a.split('.').map(Number), y = b.split('.').map(Number);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  }
  return false;
}
async function verifierMiseAJour() {
  if (miseAJourEnCours) return;
  let actuelle = '';
  try { actuelle = await window.__TAURI__.app.getVersion(); } catch (e) { return; }
  $('version').textContent = 'Pixel Potes ' + actuelle;
  try {
    // Directement la publication GitHub (pas de cache) : la version est écrite dans sa description
    const r = await fetch('https://api.github.com/repos/mflahaut317/pixel-potes/releases/tags/launcher', { cache: 'no-store' });
    const publication = await r.json();
    const trouve = (publication.body || '').match(/version\s*:\s*([\d.]+)/i);
    const version = trouve ? trouve[1] : '';
    if (version && plusRecente(version, actuelle)) {
      $('banniere-texte').textContent = `La version ${version} du launcher est disponible (tu as la ${actuelle}).`;
      $('banniere').hidden = false;
    }
  } catch (e) { /* pas d'Internet : on réessaiera plus tard */ }
}
verifierMiseAJour();
setInterval(verifierMiseAJour, 2 * 60 * 1000); // et toutes les 2 minutes

$('maj').addEventListener('click', async () => {
  miseAJourEnCours = true;
  $('maj').hidden = true;
  $('banniere-texte').textContent = 'Téléchargement de la mise à jour… 0 %';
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
  $('reglages').hidden = true;
  $('plantage').hidden = false;
}
async function fermerPlantage() {
  $('plantage').hidden = true;
  if (plantageActuel) await sauverReglages({ vu_plantage: plantageActuel.date_ms });
}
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

// Au démarrage : un plantage pas encore vu ?
(async () => {
  const r = await lireReglages();
  const p = await invoke('dernier_plantage', { depuisMs: r.vu_plantage || 0 }).catch(() => null);
  if (p && r.vu_plantage !== undefined) montrerPlantage(p);
  else if (p) await sauverReglages({ vu_plantage: p.date_ms }); // premier lancement : on ne ressort pas les vieux plantages
})();

// ---------- Thème : réglé en ligne (site/theme.json), appliqué en direct chez tout le monde ----------
const SITE_BRUT = 'https://raw.githubusercontent.com/mflahaut317/pixel-potes/main/site/';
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
  if (c.fond) document.body.style.background = c.fond;
  if (t.nom) $('nom').textContent = t.nom;
  if (t.sous_titre) $('sous-titre').textContent = t.sous_titre;
  $('annonce').textContent = t.message || '';
  $('annonce').hidden = !t.message;
  // Fond : vidéo en boucle, sinon image, sinon le quadrillage d'origine
  const video = adresseMedia(t.fond_video), image = adresseMedia(t.fond_image);
  const fond = document.querySelector('.fond');
  if (video) {
    if ($('fond-video').getAttribute('src') !== video) $('fond-video').src = video;
    $('fond-video').hidden = false;
  } else {
    $('fond-video').hidden = true;
    $('fond-video').removeAttribute('src');
  }
  fond.style.background = !video && image ? `center / cover no-repeat url("${image}")` : '';
  const assombrir = (video || image) ? (t.fond_assombrir ?? 0.55) : 0;
  $('fond-voile').hidden = assombrir === 0;
  $('fond-voile').style.opacity = assombrir;
}
appliquerTheme();
setInterval(appliquerTheme, 5 * 60 * 1000);
