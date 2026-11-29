//! Installation et lancement : Java 25, Prism Launcher (version portable, cachée), instance de la survie, packwiz.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const INSTANCE: &str = "survie";
const NOM_INSTANCE: &str = "Pixel Potes";
const PACK: &str = "https://raw.githubusercontent.com/mflahaut317/survie-pack/main/pack.toml";
/// Liste des branches du dépôt du pack (protocole git) : jamais en cache, pas de limite d'API.
const PACK_REFS: &str = "https://github.com/mflahaut317/survie-pack.git/info/refs?service=git-upload-pack";

/// Adresse du pack à son dernier commit exact : l'adresse « main » peut rester en cache
/// jusqu'à 5 minutes chez GitHub (pack.toml et index.toml désaccordés juste après une mise à jour).
fn pack_url() -> String {
    let sha = ureq::get(PACK_REFS)
        .set("User-Agent", AGENT)
        .timeout(std::time::Duration::from_secs(8))
        .call()
        .ok()
        .and_then(|r| r.into_string().ok())
        .and_then(|t| {
            t.lines()
                .find(|l| l.trim_end().ends_with(" refs/heads/main"))
                .and_then(|l| l.split_whitespace().next())
                .map(|m| m.chars().rev().take(40).collect::<String>().chars().rev().collect::<String>())
        })
        .filter(|sha| sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()));
    match sha {
        Some(sha) => format!("https://raw.githubusercontent.com/mflahaut317/survie-pack/{sha}/pack.toml"),
        None => PACK.to_string(),
    }
}
const BOOTSTRAP: &str =
    "https://github.com/packwiz/packwiz-installer-bootstrap/releases/latest/download/packwiz-installer-bootstrap.jar";
const JAVA: &str =
    "https://api.adoptium.net/v3/binary/latest/25/ga/windows/x64/jre/hotspot/normal/eclipse";
const PRISM_API: &str = "https://api.github.com/repos/PrismLauncher/PrismLauncher/releases/latest";
const AGENT: &str = "PixelPotes-Launcher";

/// Résultat d'un clic sur JOUER.
pub enum Issue {
    /// Le jeu se lance (numéro du processus Prism).
    Lance(u32),
    /// Aucun compte Microsoft : Prism est ouvert pour se connecter.
    Connexion,
}

pub struct Chemins {
    pub racine: PathBuf,
}

/// Comment le jeu s'affiche au lancement.
#[derive(serde::Deserialize, Clone)]
pub struct Affichage {
    /// "fenetre", "agrandi" ou "plein_ecran"
    pub mode: String,
    pub largeur: u32,
    pub hauteur: u32,
}

impl Chemins {
    fn java_dir(&self) -> PathBuf { self.racine.join("java") }
    fn javaw(&self) -> PathBuf { self.java_dir().join("bin").join("javaw.exe") }
    fn prism_dir(&self) -> PathBuf { self.racine.join("prism") }
    fn prism_exe(&self) -> PathBuf { self.prism_dir().join("prismlauncher.exe") }
    fn instance_dir(&self) -> PathBuf { self.prism_dir().join("instances").join(INSTANCE) }
    pub fn jeu_dir(&self) -> PathBuf { self.instance_dir().join("minecraft") }
}

fn erreur(contexte: &str, e: impl std::fmt::Display) -> String {
    format!("{contexte} : {e}")
}

/// Télécharge une URL dans un fichier, en signalant la progression (0.0 à 1.0).
fn telecharger(url: &str, destination: &Path, progression: &mut dyn FnMut(f32)) -> Result<(), String> {
    let reponse = ureq::get(url)
        .set("User-Agent", AGENT)
        .call()
        .map_err(|e| erreur("Téléchargement impossible", e))?;
    let total: u64 = reponse.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut lecteur = reponse.into_reader();
    let temporaire = destination.with_extension("part");
    let mut fichier = fs::File::create(&temporaire).map_err(|e| erreur("Écriture impossible", e))?;
    let mut tampon = vec![0u8; 64 * 1024];
    let mut recu: u64 = 0;
    loop {
        let n = lecteur.read(&mut tampon).map_err(|e| erreur("Téléchargement interrompu", e))?;
        if n == 0 {
            break;
        }
        fichier.write_all(&tampon[..n]).map_err(|e| erreur("Écriture impossible", e))?;
        recu += n as u64;
        if total > 0 {
            progression(recu as f32 / total as f32);
        }
    }
    drop(fichier);
    fs::rename(&temporaire, destination).map_err(|e| erreur("Écriture impossible", e))?;
    Ok(())
}

fn texte(url: &str) -> Result<String, String> {
    ureq::get(url)
        .set("User-Agent", AGENT)
        .call()
        .map_err(|e| erreur("Connexion impossible", e))?
        .into_string()
        .map_err(|e| erreur("Réponse illisible", e))
}

/// Décompresse un zip ; si tout est dans un seul dossier racine, ce dossier est « aplati ».
fn decompresser(zip: &Path, destination: &Path) -> Result<(), String> {
    let fichier = fs::File::open(zip).map_err(|e| erreur("Archive introuvable", e))?;
    let mut archive = zip::ZipArchive::new(fichier).map_err(|e| erreur("Archive abîmée", e))?;
    // Dossier racine commun ?
    let mut racine: Option<String> = None;
    let mut commun = true;
    for i in 0..archive.len() {
        let nom = archive.by_index(i).map_err(|e| erreur("Archive abîmée", e))?.name().to_string();
        let premier = nom.split('/').next().unwrap_or("").to_string();
        if !nom.contains('/') {
            commun = false;
            break;
        }
        match &racine {
            None => racine = Some(premier),
            Some(r) if *r != premier => {
                commun = false;
                break;
            }
            _ => {}
        }
    }
    let prefixe = if commun { racine.map(|r| format!("{r}/")) } else { None };
    fs::create_dir_all(destination).map_err(|e| erreur("Dossier impossible", e))?;
    for i in 0..archive.len() {
        let mut entree = archive.by_index(i).map_err(|e| erreur("Archive abîmée", e))?;
        let Some(chemin) = entree.enclosed_name() else { continue };
        let mut relatif = chemin.to_string_lossy().replace('\\', "/");
        if let Some(p) = &prefixe {
            match relatif.strip_prefix(p.as_str()) {
                Some(r) => relatif = r.to_string(),
                None => continue,
            }
        }
        if relatif.is_empty() {
            continue;
        }
        let cible = destination.join(&relatif);
        if entree.is_dir() {
            fs::create_dir_all(&cible).map_err(|e| erreur("Dossier impossible", e))?;
        } else {
            if let Some(parent) = cible.parent() {
                fs::create_dir_all(parent).map_err(|e| erreur("Dossier impossible", e))?;
            }
            let mut sortie = fs::File::create(&cible).map_err(|e| erreur("Écriture impossible", e))?;
            std::io::copy(&mut entree, &mut sortie).map_err(|e| erreur("Écriture impossible", e))?;
        }
    }
    Ok(())
}

fn installer_java(c: &Chemins, etape: &mut dyn FnMut(&str, f32)) -> Result<(), String> {
    if c.javaw().exists() {
        return Ok(());
    }
    etape("Téléchargement de Java…", 0.0);
    fs::create_dir_all(&c.racine).map_err(|e| erreur("Dossier impossible", e))?;
    let zip = c.racine.join("java.zip");
    telecharger(JAVA, &zip, &mut |p| etape("Téléchargement de Java…", p))?;
    etape("Installation de Java…", 1.0);
    let _ = fs::remove_dir_all(c.java_dir());
    decompresser(&zip, &c.java_dir())?;
    let _ = fs::remove_file(&zip);
    if !c.javaw().exists() {
        return Err("Java n'a pas pu être installé.".into());
    }
    Ok(())
}

fn installer_prism(c: &Chemins, etape: &mut dyn FnMut(&str, f32)) -> Result<(), String> {
    if !c.prism_exe().exists() {
        etape("Recherche de Prism Launcher…", 0.0);
        let infos: serde_json::Value =
            serde_json::from_str(&texte(PRISM_API)?).map_err(|e| erreur("Réponse illisible", e))?;
        let url = infos["assets"]
            .as_array()
            .and_then(|liste| {
                let candidats: Vec<&serde_json::Value> = liste
                    .iter()
                    .filter(|a| {
                        let n = a["name"].as_str().unwrap_or("").to_lowercase();
                        n.contains("windows") && n.contains("portable") && n.ends_with(".zip") && !n.contains("arm64")
                    })
                    .collect();
                candidats
                    .iter()
                    .find(|a| a["name"].as_str().unwrap_or("").contains("MSVC"))
                    .or(candidats.first())
                    .and_then(|a| a["browser_download_url"].as_str().map(String::from))
            })
            .ok_or("Version portable de Prism introuvable.")?;
        let zip = c.racine.join("prism.zip");
        telecharger(&url, &zip, &mut |p| etape("Téléchargement de Prism Launcher…", p))?;
        etape("Installation de Prism Launcher…", 1.0);
        decompresser(&zip, &c.prism_dir())?;
        let _ = fs::remove_file(&zip);
        if !c.prism_exe().exists() {
            return Err("Prism Launcher n'a pas pu être installé.".into());
        }
    }
    // Mode portable : toutes les données de Prism restent dans son dossier
    let portable = c.prism_dir().join("portable.txt");
    if !portable.exists() {
        let _ = fs::write(&portable, "");
    }
    // Réglages de Prism (évite l'assistant de premier lancement autant que possible)
    let cfg = c.prism_dir().join("prismlauncher.cfg");
    if !cfg.exists() {
        let java = c.javaw().to_string_lossy().replace('\\', "/");
        let contenu = format!(
            "[General]\nLanguage=fr\nApplicationTheme=dark\nIconTheme=pe_colored\nBackgroundCat=kitteh\n\
             JavaPath={java}\nAutomaticJavaSwitch=false\nAutomaticJavaDownload=false\nUserAskedAboutAutomaticJavaDownload=true\n\
             IgnoreJavaWizard=true\nCloseAfterLaunch=true\nQuitAfterGameStop=true\nShowConsole=false\nShowConsoleOnError=true\n\
             PastebinType=0\nPastebinCustomAPIBase=\nMinMemAlloc=1024\nMaxMemAlloc=4096\n"
        );
        let _ = fs::write(&cfg, contenu);
    }
    Ok(())
}

/// Versions demandées par le pack (minecraft, neoforge), lues dans pack.toml.
fn versions_du_pack() -> Result<(String, String), String> {
    let pack = texte(&pack_url())?;
    let mut minecraft = String::new();
    let mut neoforge = String::new();
    for ligne in pack.lines() {
        let ligne = ligne.trim();
        if let Some((cle, valeur)) = ligne.split_once('=') {
            let valeur = valeur.trim().trim_matches('"').to_string();
            match cle.trim() {
                "minecraft" => minecraft = valeur,
                "neoforge" => neoforge = valeur,
                _ => {}
            }
        }
    }
    if minecraft.is_empty() || neoforge.is_empty() {
        return Err("Le pack ne donne pas les versions de Minecraft et NeoForge.".into());
    }
    Ok((minecraft, neoforge))
}

fn preparer_instance(c: &Chemins, ram_mo: u32, affichage: &Affichage, etape: &mut dyn FnMut(&str, f32)) -> Result<(), String> {
    etape("Vérification du pack…", 0.0);
    fs::create_dir_all(c.jeu_dir()).map_err(|e| erreur("Dossier impossible", e))?;

    let bootstrap = c.jeu_dir().join("packwiz-installer-bootstrap.jar");
    if !bootstrap.exists() {
        telecharger(BOOTSTRAP, &bootstrap, &mut |p| etape("Téléchargement de l'outil de mods…", p))?;
    }

    // Versions du jeu : on ne réécrit mmc-pack.json que si elles ont changé (Prism le complète lui-même)
    let (minecraft, neoforge) = versions_du_pack()?;
    let pack_json = c.instance_dir().join("mmc-pack.json");
    let a_jour = fs::read_to_string(&pack_json)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|v| {
            let comp = v["components"].as_array().cloned().unwrap_or_default();
            let version = |uid: &str| {
                comp.iter()
                    .find(|x| x["uid"] == uid)
                    .and_then(|x| x["version"].as_str().map(String::from))
                    .unwrap_or_default()
            };
            version("net.minecraft") == minecraft && version("net.neoforged") == neoforge
        })
        .unwrap_or(false);
    if !a_jour {
        let contenu = serde_json::json!({
            "components": [
                { "uid": "net.minecraft", "version": minecraft, "important": true },
                { "uid": "net.neoforged", "version": neoforge }
            ],
            "formatVersion": 1
        });
        fs::write(&pack_json, serde_json::to_string_pretty(&contenu).unwrap())
            .map_err(|e| erreur("Écriture impossible", e))?;
    }

    // Réglages de l'instance, réécrits à chaque lancement (mémoire choisie, Java).
    // Les mods sont synchronisés par le launcher lui-même juste avant (fenêtre packwiz cachée).
    let java = c.javaw().to_string_lossy().replace('\\', "/");
    let min = 1024.min(ram_mo);
    let cfg = format!(
        "[General]\nConfigVersion=1.2\nInstanceType=OneSix\nname={NOM_INSTANCE}\niconKey=default\n\
         OverrideJavaLocation=true\nJavaPath={java}\nAutomaticJava=false\n\
         OverrideMemory=true\nMinMemAlloc={min}\nMaxMemAlloc={ram_mo}\n\
         OverrideCommands=false\n\
         OverrideWindow=true\nLaunchMaximized={agrandi}\nMinecraftWinWidth={largeur}\nMinecraftWinHeight={hauteur}\n",
        agrandi = affichage.mode == "agrandi",
        largeur = affichage.largeur.clamp(640, 7680),
        hauteur = affichage.hauteur.clamp(480, 4320),
    );
    fs::write(c.instance_dir().join("instance.cfg"), cfg).map_err(|e| erreur("Écriture impossible", e))?;
    regler_option(c, "fullscreen", if affichage.mode == "plein_ecran" { "true" } else { "false" })?;
    ecran_de_chargement(c);
    serveur_dans_la_liste(c);
    // Touche de l'écran Événement : les anciennes (O, G) entrent en conflit avec le jeu, on passe sur F7.
    // Une touche choisie à la main par le joueur est gardée.
    let options = fs::read_to_string(c.jeu_dir().join("options.txt")).unwrap_or_default();
    if options.lines().any(|l| l == "key_key.evenements.menu:key.keyboard.o" || l == "key_key.evenements.menu:key.keyboard.g") {
        regler_option(c, "key_key.evenements.menu", "key.keyboard.f7")?;
    }
    // Fond sombre derrière le logo Pixel Potes de l'écran de chargement (au lieu du rouge Mojang)
    regler_option(c, "darkMojangStudiosBackground", "true")?;
    Ok(())
}

/// Écran de chargement NeoForge (celui qui s'affiche avant les mods) aux couleurs de Pixel Potes :
/// un thème « pixelpotes » (logo, icône, fond sombre, sans le renard ni le logo Mojang) choisi dans config/fml.toml.
fn ecran_de_chargement(c: &Chemins) {
    let config = c.jeu_dir().join("config");
    // NeoForge cherche les thèmes dans config/fml (theme-<nom>.json et ses images à côté)
    for dossier in [config.join("fml")] {
        let _ = fs::create_dir_all(&dossier);
        let _ = fs::write(dossier.join("theme-pixelpotes.json"), include_bytes!("../ressources/theme-pixelpotes.json"));
        let _ = fs::write(dossier.join("pixelpotes-logo.png"), include_bytes!("../ressources/chargement-logo.png"));
        let _ = fs::write(dossier.join("pixelpotes-icone.png"), include_bytes!("../ressources/chargement-icone.png"));
    }
    let chemin = config.join("fml.toml");
    let contenu = fs::read_to_string(&chemin).unwrap_or_default();
    let reglages = [("earlyWindowControl", "true"), ("earlyLoadingScreenTheme", "\"pixelpotes\"")];
    let mut vus = [false; 2];
    let mut lignes: Vec<String> = contenu
        .lines()
        .map(|l| {
            for (n, (cle, valeur)) in reglages.iter().enumerate() {
                if l.trim_start().starts_with(cle) && l.trim_start()[cle.len()..].trim_start().starts_with('=') {
                    vus[n] = true;
                    return format!("{cle} = {valeur}");
                }
            }
            l.to_string()
        })
        .collect();
    for (n, (cle, valeur)) in reglages.iter().enumerate() {
        if !vus[n] {
            lignes.insert(0, format!("{cle} = {valeur}"));
        }
    }
    let _ = fs::create_dir_all(&config);
    let _ = fs::write(&chemin, lignes.join("\n") + "\n");
}

/// Adresse du serveur pour tout le monde (tunnel playit.gg).
pub const ADRESSE_SERVEUR: &str = "dedication-rubbish.tun.ply.gg";

/// Met « Pixel Potes » en tête de la liste des serveurs du jeu (servers.dat), en gardant les serveurs ajoutés à la main.
fn serveur_dans_la_liste(c: &Chemins) {
    use fastnbt::Value;
    use std::collections::HashMap;
    let chemin = c.jeu_dir().join("servers.dat");
    let mut racine: HashMap<String, Value> = fs::read(&chemin)
        .ok()
        .and_then(|o| fastnbt::from_bytes::<Value>(&o).ok())
        .and_then(|v| if let Value::Compound(m) = v { Some(m) } else { None })
        .unwrap_or_default();
    let mut serveurs: Vec<Value> = match racine.remove("servers") {
        Some(Value::List(l)) => l,
        _ => Vec::new(),
    };
    // l'ancienne entrée Pixel Potes (ou le même serveur ajouté à la main) est remplacée
    serveurs.retain(|s| {
        let Value::Compound(m) = s else { return true };
        let ip = match m.get("ip") { Some(Value::String(t)) => t.to_lowercase(), _ => String::new() };
        let nom = match m.get("name") { Some(Value::String(t)) => t.clone(), _ => String::new() };
        nom != "Pixel Potes" && !ip.starts_with(ADRESSE_SERVEUR) && !ip.starts_with("minecraft.local")
    });
    let mut entree = HashMap::new();
    entree.insert("name".to_string(), Value::String("Pixel Potes".to_string()));
    entree.insert("ip".to_string(), Value::String(ADRESSE_SERVEUR.to_string()));
    entree.insert("acceptTextures".to_string(), Value::Byte(1));
    serveurs.insert(0, Value::Compound(entree));
    racine.insert("servers".to_string(), Value::List(serveurs));
    if let Ok(octets) = fastnbt::to_bytes(&Value::Compound(racine)) {
        let _ = fs::write(&chemin, octets);
    }
}

/// Change (ou ajoute) une ligne « cle:valeur » dans options.txt du jeu.
fn regler_option(c: &Chemins, cle: &str, valeur: &str) -> Result<(), String> {
    let chemin = c.jeu_dir().join("options.txt");
    let contenu = fs::read_to_string(&chemin).unwrap_or_default();
    let mut trouve = false;
    let mut lignes: Vec<String> = contenu
        .lines()
        .map(|l| {
            if l.split_once(':').map(|(k, _)| k == cle).unwrap_or(false) {
                trouve = true;
                format!("{cle}:{valeur}")
            } else {
                l.to_string()
            }
        })
        .collect();
    if !trouve {
        lignes.push(format!("{cle}:{valeur}"));
    }
    fs::write(&chemin, lignes.join("\n") + "\n").map_err(|e| erreur("Écriture impossible", e))
}

/// Un endroit où trouver les réglages d'un autre Minecraft (options.txt).
#[derive(serde::Serialize)]
pub struct Source {
    pub nom: String,
    pub chemin: String,
}

/// Cherche les réglages existants : launcher officiel et instances Prism déjà installées.
pub fn sources_options() -> Vec<Source> {
    let mut sources = Vec::new();
    let Ok(appdata) = std::env::var("APPDATA") else { return sources };
    let appdata = PathBuf::from(appdata);
    let officiel = appdata.join(".minecraft").join("options.txt");
    if officiel.exists() {
        sources.push(Source { nom: "Minecraft (launcher officiel)".into(), chemin: officiel.to_string_lossy().into() });
    }
    for dossier in ["PrismLauncher", "MultiMC"] {
        let Ok(instances) = fs::read_dir(appdata.join(dossier).join("instances")) else { continue };
        for instance in instances.flatten() {
            for jeu in ["minecraft", ".minecraft"] {
                let f = instance.path().join(jeu).join("options.txt");
                if f.exists() {
                    sources.push(Source {
                        nom: format!("{} : {}", dossier.replace("Launcher", ""), instance.file_name().to_string_lossy()),
                        chemin: f.to_string_lossy().into(),
                    });
                    break;
                }
            }
        }
    }
    sources
}

/// Copie les réglages (touches, son, vidéo, langue…) d'un autre Minecraft, avec ceux des shaders s'ils existent.
pub fn importer_options(c: &Chemins, chemin: &str) -> Result<(), String> {
    let source = PathBuf::from(chemin);
    if !source.is_file() {
        return Err("Fichier de réglages introuvable.".into());
    }
    fs::create_dir_all(c.jeu_dir()).map_err(|e| erreur("Dossier impossible", e))?;
    let cible = c.jeu_dir().join("options.txt");
    if cible.exists() {
        let _ = fs::copy(&cible, c.jeu_dir().join("options.txt.avant-import"));
    }
    fs::copy(&source, &cible).map_err(|e| erreur("Copie impossible", e))?;
    // Réglages des shaders (Iris) et cartes Xaero, s'il y en a à côté
    if let Some(dossier) = source.parent() {
        importer_cartes(c, dossier);
        let iris = dossier.join("config").join("iris.properties");
        if iris.exists() {
            let _ = fs::create_dir_all(c.jeu_dir().join("config"));
            let _ = fs::copy(&iris, c.jeu_dir().join("config").join("iris.properties"));
        }
    }
    Ok(())
}

/// Met les mods à jour avec packwiz, sans fenêtre, en montrant l'avancement dans le launcher.
fn synchroniser_mods(c: &Chemins, etape: &mut dyn FnMut(&str, f32)) -> Result<(), String> {
    use std::io::BufRead;
    use std::process::Stdio;
    etape("Mise à jour des mods…", 0.0);
    let java = c.java_dir().join("bin").join("java.exe");
    let pack = pack_url();
    let mut commande = Command::new(&java);
    commande
        .current_dir(c.jeu_dir())
        .args(["-jar", "packwiz-installer-bootstrap.jar", "-g", "-s", "client", pack.as_str()])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        commande.creation_flags(0x0800_0000); // CREATE_NO_WINDOW : pas de fenêtre noire
    }
    let mut processus = commande.spawn().map_err(|e| erreur("Mise à jour des mods impossible", e))?;
    let sortie = processus.stdout.take();
    let mut journal = Vec::new();
    if let Some(sortie) = sortie {
        for ligne in std::io::BufReader::new(sortie).lines().map_while(Result::ok) {
            // packwiz écrit des lignes du genre « (12/40) Downloaded … »
            if let Some((fait, total)) = ligne
                .split_once('(')
                .and_then(|(_, r)| r.split_once(')'))
                .and_then(|(n, _)| n.split_once('/'))
                .and_then(|(a, b)| Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?)))
            {
                if total > 0.0 {
                    etape("Mise à jour des mods…", (fait / total).min(1.0));
                }
            }
            journal.push(ligne);
            if journal.len() > 40 {
                journal.remove(0);
            }
        }
    }
    let statut = processus.wait().map_err(|e| erreur("Mise à jour des mods impossible", e))?;
    if !statut.success() {
        let fin = journal.last().cloned().unwrap_or_default();
        return Err(format!("La mise à jour des mods a échoué. {fin}"));
    }
    etape("Mods à jour", 1.0);
    Ok(())
}

// ---------- Cartes Xaero : une seule carte, quelle que soit l'adresse utilisée ----------
// Xaero range la carte par adresse de serveur (xaero/world-map/Multiplayer_<adresse>). Comme on rejoint le serveur
// par plusieurs chemins (maison, IPv6, tunnel), on garde une seule vraie carte (celle du tunnel) et les autres
// dossiers deviennent des raccourcis (« jonctions ») vers elle.
const CARTE_PRINCIPALE: &str = "Multiplayer_dedication-rubbish.tun.ply.gg";

fn est_jonction(p: &Path) -> bool {
    fs::read_link(p).is_ok()
}

/// Copie récursive : n'écrase un fichier que si la source est plus récente.
fn fusionner(source: &Path, cible: &Path) {
    let _ = fs::create_dir_all(cible);
    let Ok(entrees) = fs::read_dir(source) else { return };
    for e in entrees.flatten() {
        let nom = e.file_name();
        if nom == ".lock" {
            continue;
        }
        let de = e.path();
        let vers = cible.join(&nom);
        if de.is_dir() {
            fusionner(&de, &vers);
        } else if nom.to_string_lossy().starts_with("mw$") && nom.to_string_lossy().ends_with(".txt") && vers.exists() {
            // Points de passage Xaero : on réunit les deux listes au lieu d'en garder une seule
            reunir_points(&de, &vers);
        } else {
            let plus_recent = match (fs::metadata(&de).and_then(|m| m.modified()), fs::metadata(&vers).and_then(|m| m.modified())) {
                (Ok(a), Ok(b)) => a > b,
                (_, Err(_)) => true,
                _ => false,
            };
            if plus_recent {
                let _ = fs::copy(&de, &vers);
            }
        }
    }
}

/// Réunit deux fichiers de points de passage : toutes les lignes des deux, sans doublon (un point par ligne).
fn reunir_points(source: &Path, cible: &Path) {
    let (Ok(a), Ok(b)) = (fs::read_to_string(cible), fs::read_to_string(source)) else { return };
    let mut vues = std::collections::HashSet::new();
    let mut lignes = Vec::new();
    for l in a.lines().chain(b.lines()) {
        if l.trim().is_empty() {
            continue;
        }
        // un même point (même nom et mêmes coordonnées) n'est gardé qu'une fois
        let cle: String = l.split(':').take(5).collect::<Vec<_>>().join(":");
        if vues.insert(cle) {
            lignes.push(l.to_string());
        }
    }
    let _ = fs::write(cible, lignes.join("\n") + "\n");
}

fn jonction(lien: &Path, cible: &Path) {
    let mut commande = Command::new("cmd");
    commande.arg("/C").arg("mklink").arg("/J").arg(lien).arg(cible);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        commande.creation_flags(0x0800_0000);
    }
    let _ = commande.status();
}

fn unifier_cartes(c: &Chemins) {
    for genre in ["world-map", "minimap"] {
        let base = c.jeu_dir().join("xaero").join(genre);
        let principale = base.join(CARTE_PRINCIPALE);
        let _ = fs::create_dir_all(&principale);
        let mut noms: Vec<String> = fs::read_dir(&base)
            .map(|l| l.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
            .unwrap_or_default();
        if !noms.iter().any(|n| n == "Multiplayer_minecraft.local") {
            noms.push("Multiplayer_minecraft.local".into());
        }
        for nom in noms {
            if !nom.starts_with("Multiplayer_") || nom == CARTE_PRINCIPALE {
                continue;
            }
            let dossier = base.join(&nom);
            if est_jonction(&dossier) {
                continue;
            }
            if dossier.is_dir() {
                fusionner(&dossier, &principale);
                if fs::remove_dir_all(&dossier).is_err() {
                    continue;
                }
            }
            jonction(&dossier, &principale);
        }
    }
}

/// Récupère les cartes et points de passage Xaero d'un autre Minecraft (dossier du jeu donné).
fn importer_cartes(c: &Chemins, jeu_source: &Path) {
    for genre in ["world-map", "minimap"] {
        let source = jeu_source.join("xaero").join(genre);
        let Ok(entrees) = fs::read_dir(&source) else { continue };
        for e in entrees.flatten() {
            let nom = e.file_name().to_string_lossy().to_string();
            if nom.starts_with("Multiplayer_") && e.path().is_dir() {
                fusionner(&e.path(), &c.jeu_dir().join("xaero").join(genre).join(CARTE_PRINCIPALE));
            }
        }
    }
}

/// Le compte Minecraft connecté dans Prism (pour l'afficher dans le launcher).
#[derive(serde::Serialize)]
pub struct Profil { pub nom: String, pub uuid: String }

pub fn profil(c: &Chemins) -> Option<Profil> {
    let texte = fs::read_to_string(c.prism_dir().join("accounts.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&texte).ok()?;
    let comptes = v["accounts"].as_array()?;
    // le compte actif, sinon le premier
    let compte = comptes.iter().find(|a| a["active"].as_bool() == Some(true)).or(comptes.first())?;
    let nom = compte["profile"]["name"].as_str()?.to_string();
    let uuid = compte["profile"]["id"].as_str().unwrap_or("").to_string();
    Some(Profil { nom, uuid })
}

/// Tous les comptes Microsoft enregistrés dans Prism (pour changer de compte depuis le launcher).
#[derive(serde::Serialize)]
pub struct Compte { pub nom: String, pub uuid: String, pub actif: bool }

fn lire_comptes(c: &Chemins) -> Option<serde_json::Value> {
    serde_json::from_str(&fs::read_to_string(c.prism_dir().join("accounts.json")).ok()?).ok()
}

pub fn comptes(c: &Chemins) -> Vec<Compte> {
    let Some(v) = lire_comptes(c) else { return vec![] };
    let liste = v["accounts"].as_array().cloned().unwrap_or_default();
    let un_actif = liste.iter().any(|a| a["active"].as_bool() == Some(true));
    liste.iter().enumerate().filter_map(|(i, a)| {
        Some(Compte {
            nom: a["profile"]["name"].as_str()?.to_string(),
            uuid: a["profile"]["id"].as_str().unwrap_or("").to_string(),
            actif: a["active"].as_bool() == Some(true) || (!un_actif && i == 0),
        })
    }).collect()
}

/// Change le compte utilisé (Prism lit « active » au prochain lancement) ou retire un compte.
pub fn modifier_compte(c: &Chemins, uuid: &str, retirer: bool) -> Result<(), String> {
    let mut v = lire_comptes(c).ok_or("Aucun compte enregistré")?;
    let liste = v["accounts"].as_array_mut().ok_or("Fichier des comptes illisible")?;
    if retirer {
        liste.retain(|a| a["profile"]["id"].as_str() != Some(uuid));
        // le premier compte restant devient le compte utilisé
        if !liste.iter().any(|a| a["active"].as_bool() == Some(true)) {
            if let Some(a) = liste.first_mut() { a["active"] = serde_json::Value::Bool(true); }
        }
    } else {
        for a in liste.iter_mut() {
            let choisi = a["profile"]["id"].as_str() == Some(uuid);
            if let Some(o) = a.as_object_mut() {
                if choisi { o.insert("active".into(), serde_json::Value::Bool(true)); } else { o.remove("active"); }
            }
        }
    }
    let texte = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    fs::write(c.prism_dir().join("accounts.json"), texte).map_err(|e| erreur("Impossible d'enregistrer les comptes", e))
}

/// Ouvre Prism pour ajouter un compte Microsoft (Comptes → Ajouter Microsoft).
pub fn ouvrir_comptes(c: &Chemins) -> Result<(), String> {
    if !c.prism_exe().exists() {
        return Err("Clique d'abord une fois sur JOUER : le launcher installe le jeu, puis te demande de te connecter.".into());
    }
    Command::new(c.prism_exe()).current_dir(c.prism_dir()).spawn().map_err(|e| erreur("Prism ne démarre pas", e))?;
    Ok(())
}

/// Un compte Microsoft est-il déjà connecté dans Prism ?
fn compte_connecte(c: &Chemins) -> bool {
    fs::read_to_string(c.prism_dir().join("accounts.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["accounts"].as_array().map(|a| !a.is_empty()))
        .unwrap_or(false)
}

pub fn jouer(c: &Chemins, ram_mo: u32, affichage: &Affichage, serveur: &str, evenement: bool, etape: &mut dyn FnMut(&str, f32)) -> Result<Issue, String> {
    installer_java(c, etape)?;
    installer_prism(c, etape)?;
    preparer_instance(c, ram_mo, affichage, etape)?;
    synchroniser_mods(c, etape)?;
    if !compte_connecte(c) {
        etape("Connexion à ton compte Microsoft…", 1.0);
        Command::new(c.prism_exe())
            .current_dir(c.prism_dir())
            .spawn()
            .map_err(|e| erreur("Prism ne démarre pas", e))?;
        return Ok(Issue::Connexion);
    }
    unifier_cartes(c);
    // Connexion automatique désactivée : le jeu ne se ferme pas quand on quitte le serveur (lu par le mod Pixel Potes)
    let config = c.jeu_dir().join("config");
    let _ = fs::create_dir_all(&config);
    // rejoindre_evenement : le mod Événements envoie « /event rejoindre » dès l'arrivée sur le serveur
    let _ = fs::write(config.join("pixelpotes.properties"),
        format!("fermer_en_quittant_le_serveur={}\nrejoindre_evenement={}\n", !serveur.is_empty(), evenement));
    etape("Lancement du jeu…", 1.0);
    let prism = Command::new(c.prism_exe())
        .current_dir(c.prism_dir())
        .args(if serveur.is_empty() { vec!["--launch", INSTANCE] } else { vec!["--launch", INSTANCE, "--server", serveur] })
        .spawn()
        .map_err(|e| erreur("Prism ne démarre pas", e))?;
    Ok(Issue::Lance(prism.id()))
}

/// Réparer : on efface ce qui peut être abîmé (mods, mémoire de packwiz, versions du jeu) et on réinstalle.
/// Les réglages, captures, cartes et points de passage sont gardés.
pub fn reparer(c: &Chemins, ram_mo: u32, affichage: &Affichage, etape: &mut dyn FnMut(&str, f32)) -> Result<(), String> {
    etape("Nettoyage de l'installation…", 0.0);
    let _ = fs::remove_file(c.jeu_dir().join("packwiz.json"));
    let _ = fs::remove_dir_all(c.jeu_dir().join("mods"));
    let _ = fs::remove_file(c.instance_dir().join("mmc-pack.json"));
    let _ = fs::remove_file(c.jeu_dir().join("packwiz-installer.jar"));
    let _ = fs::remove_file(c.jeu_dir().join("packwiz-installer-bootstrap.jar"));
    // Java abîmé ? on le réinstalle s'il ne démarre pas
    let java_ok = Command::new(c.java_dir().join("bin").join("java.exe"))
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !java_ok {
        let _ = fs::remove_dir_all(c.java_dir());
    }
    installer_java(c, etape)?;
    installer_prism(c, etape)?;
    preparer_instance(c, ram_mo, affichage, etape)?;
    synchroniser_mods(c, etape)?;
    unifier_cartes(c);
    etape("Réparation terminée", 1.0);
    Ok(())
}

/// Dernier rapport de plantage du jeu plus récent que `depuis_ms` (date en millisecondes).
#[derive(serde::Serialize, Clone)]
pub struct Plantage {
    pub fichier: String,
    pub date_ms: u128,
    pub texte: String,
}

pub fn dernier_plantage(c: &Chemins, depuis_ms: u128) -> Option<Plantage> {
    let dossier = c.jeu_dir().join("crash-reports");
    let mut meilleur: Option<(u128, PathBuf)> = None;
    for e in fs::read_dir(&dossier).ok()?.flatten() {
        let chemin = e.path();
        if chemin.extension().map(|x| x != "txt").unwrap_or(true) {
            continue;
        }
        let date = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis())
            .unwrap_or(0);
        if date > depuis_ms && meilleur.as_ref().map(|(d, _)| date > *d).unwrap_or(true) {
            meilleur = Some((date, chemin));
        }
    }
    let (date_ms, chemin) = meilleur?;
    let mut texte = fs::read_to_string(&chemin).unwrap_or_default();
    if texte.len() > 200_000 {
        texte.truncate(200_000);
    }
    Some(Plantage { fichier: chemin.to_string_lossy().into(), date_ms, texte })
}

pub fn maintenant_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
