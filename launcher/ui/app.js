const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// ---------- État du serveur (toutes les 20 s) ----------
async function majServeur() {
  try {
    const e = await invoke('etat_serveur');
    $('point').className = 'point ' + (e.en_ligne ? 'on' : 'off');
    $('etat-texte').textContent = e.en_ligne ? 'En ligne' : 'Hors ligne';
    $('joueurs').textContent = e.en_ligne
      ? (e.joueurs === 0 ? 'Personne pour le moment' : `${e.joueurs} joueur${e.joueurs > 1 ? 's' : ''} connecté${e.joueurs > 1 ? 's' : ''} sur ${e.max}`)
      : 'Le serveur est éteint ou injoignable.';
    $('noms').innerHTML = '';
    for (const n of e.noms) {
      const li = document.createElement('li');
      li.textContent = n;
      $('noms').appendChild(li);
    }
    $('detail').textContent = e.en_ligne ? `Version ${e.version} · ${e.ping_ms} ms` : '';
  } catch (err) {
    $('etat-texte').textContent = 'Hors ligne';
  }
}

// ---------- Nouveautés : derniers changements du pack ----------
function dateCourte(iso) {
  return new Date(iso).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' });
}
async function majNouveautes() {
  const liste = $('nouveautes');
  try {
    const r = await fetch('https://api.github.com/repos/mflahaut317/survie-pack/commits?per_page=8');
    const commits = await r.json();
    liste.innerHTML = '';
    for (const c of commits) {
      const message = c.commit.message.split('\n')[0];
      const li = document.createElement('li');
      const date = document.createElement('div');
      date.className = 'date';
      date.textContent = dateCourte(c.commit.author.date);
      li.appendChild(date);
      const maj = message.match(/^Mise à jour :\s*(.*)$/);
      if (maj) {
        // « Chantier 2.17.1 Souvenirs 1.0.0 … » -> une étiquette par mod
        const mods = document.createElement('div');
        mods.className = 'mods';
        for (const m of maj[1].matchAll(/(\S+)\s+(\d+(?:\.\d+)+)/g)) {
          const s = document.createElement('span');
          s.className = 'mod';
          s.textContent = `${m[1]} ${m[2]}`;
          mods.appendChild(s);
        }
        li.appendChild(mods);
      } else {
        const msg = document.createElement('div');
        msg.className = 'msg';
        msg.textContent = message;
        li.appendChild(msg);
      }
      liste.appendChild(li);
    }
    if (!commits.length) liste.innerHTML = '<li class="vide">Rien de neuf.</li>';
  } catch (err) {
    liste.innerHTML = '<li class="vide">Nouveautés indisponibles (pas d\'Internet ?).</li>';
  }
}

// ---------- Mémoire ----------
function afficherRam() {
  const go = $('ram').value / 1024;
  $('ram-valeur').textContent = (Number.isInteger(go) ? go : go.toFixed(1).replace('.', ',')) + ' Go';
}
async function initRam() {
  try {
    const total = await invoke('memoire_totale');
    // On laisse au moins 2,5 Go à Windows
    const max = Math.max(2048, Math.min(16384, Math.floor((total - 2560) / 512) * 512));
    $('ram').max = max;
  } catch (e) { /* valeurs par défaut */ }
  let ram = 4096;
  try { ram = parseInt(localStorage.getItem('ram') || '4096', 10); } catch (e) { }
  $('ram').value = Math.min(ram, $('ram').max);
  afficherRam();
}
$('ram').addEventListener('input', () => {
  afficherRam();
  try { localStorage.setItem('ram', $('ram').value); } catch (e) { }
});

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

$('jouer').addEventListener('click', async () => {
  const bouton = $('jouer');
  bouton.disabled = true;
  bouton.textContent = '…';
  $('progression').hidden = false;
  try {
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
  try { localStorage.setItem('affichage', JSON.stringify(lireAffichage())); } catch (e) { }
  $('taille').style.display = $('mode').value === 'fenetre' ? '' : 'none';
}
(function chargerAffichage() {
  try {
    const a = JSON.parse(localStorage.getItem('affichage') || 'null');
    if (a) { $('mode').value = a.mode; $('largeur').value = a.largeur; $('hauteur').value = a.hauteur; }
  } catch (e) { }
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
  } catch (e) {
    choix.innerHTML = '<option value="">Recherche impossible</option>';
  }
});
$('fermer-reglages').addEventListener('click', () => { $('reglages').hidden = true; });
$('reglages').addEventListener('click', (e) => { if (e.target === $('reglages')) $('reglages').hidden = true; });

$('importer').addEventListener('click', async () => {
  const chemin = $('sources').value;
  if (!chemin) return;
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
(async function verifierMiseAJour() {
  let actuelle = '';
  try { actuelle = await window.__TAURI__.app.getVersion(); } catch (e) { return; }
  $('version').textContent = 'Pixel Potes ' + actuelle;
  try {
    const r = await fetch('https://mflahaut317.github.io/pixel-potes/version.json', { cache: 'no-store' });
    const { version } = await r.json();
    if (version && plusRecente(version, actuelle)) {
      $('banniere-texte').textContent = `La version ${version} du launcher est disponible (tu as la ${actuelle}).`;
      $('banniere').hidden = false;
    }
  } catch (e) { /* pas d'Internet : on réessaiera au prochain lancement */ }
})();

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
