// Pas de fenêtre de console sous Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discord;
mod fenetres;
mod installation;
mod serveur;

use serde::Serialize;
use tauri::{Emitter, Manager};

const HOTE: &str = "dedication-rubbish.tun.ply.gg";
const PORT: u16 = 25565;
/// À la maison (même réseau que le serveur), on passe en direct, sans le tunnel playit.gg.
const HOTE_LOCAL: &str = "minecraft.local";

/// Le serveur est-il joignable directement sur le réseau de la maison ?
fn serveur_local() -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    let Ok(adresses) = (HOTE_LOCAL, PORT).to_socket_addrs() else { return false };
    adresses
        .take(2)
        .any(|a| TcpStream::connect_timeout(&a, std::time::Duration::from_millis(400)).is_ok())
}

/// Adresses IPv6 directes du serveur (câble, Wi-Fi), lues sur GitHub pour pouvoir changer sans nouvelle version.
fn adresses_directes() -> Vec<String> {
    let defaut = vec![
        "2a01:e0a:a04:25f0:d65d:64ff:fe66:2c89".to_string(),
        "2a01:e0a:a04:25f0:dac0:a6ff:fe81:4501".to_string(),
    ];
    ureq::get("https://raw.githubusercontent.com/mflahaut317/pixel-potes/main/site/serveur.json")
        .timeout(std::time::Duration::from_secs(3))
        .call()
        .ok()
        .and_then(|r| r.into_string().ok())
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v["directs"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect::<Vec<_>>())
        })
        .filter(|l| !l.is_empty())
        .unwrap_or(defaut)
}

/// Adresse pour rejoindre le serveur, de la plus rapide à la plus sûre :
/// 1. à la maison, en direct ; 2. en IPv6 direct (sans relais) si ta box le permet ; 3. le tunnel playit.gg.
fn adresse_de_jeu() -> String {
    use std::net::{SocketAddr, TcpStream};
    if serveur_local() {
        return format!("{HOTE_LOCAL}:{PORT}");
    }
    for ip in adresses_directes() {
        if let Ok(ip) = ip.parse::<std::net::Ipv6Addr>() {
            let a = SocketAddr::from((ip, PORT));
            if TcpStream::connect_timeout(&a, std::time::Duration::from_millis(1200)).is_ok() {
                return format!("[{ip}]:{PORT}");
            }
        }
    }
    format!("{HOTE}:{PORT}")
}

#[derive(Serialize, Clone)]
struct Progression {
    texte: String,
    pourcent: f32,
}

#[tauri::command]
async fn etat_serveur() -> serveur::Etat {
    tauri::async_runtime::spawn_blocking(|| {
        // Toujours par le tunnel : c'est le ping que voient les potes
        let mut etat = serveur::interroger(HOTE, PORT);
        etat.local = serveur_local();
        if !etat.en_ligne && etat.local {
            // Tunnel coupé mais serveur allumé : on montre quand même l'état réel
            etat = serveur::interroger(HOTE_LOCAL, PORT);
            etat.local = true;
        }
        etat
    })
        .await
        .unwrap_or_default()
}

/// Mémoire totale du PC, en Mo.
#[tauri::command]
fn memoire_totale() -> u64 {
    let mut s = sysinfo::System::new();
    s.refresh_memory();
    s.total_memory() / (1024 * 1024)
}

/// JOUER : installe ce qui manque puis lance le jeu sur le serveur. Renvoie "lance" ou "connexion".
#[tauri::command]
async fn jouer(app: tauri::AppHandle, ram_mo: u32, affichage: installation::Affichage, auto: Option<bool>, evenement: Option<bool>) -> Result<String, String> {
    let racine = racine(&app)?;
    let app2 = app.clone();
    let chemins_racine = racine.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let chemins = installation::Chemins { racine };
        let mut dernier = std::time::Instant::now() - std::time::Duration::from_secs(1);
        let mut etape = |texte: &str, pourcent: f32| {
            // pas plus de 20 messages par seconde vers la fenêtre
            if pourcent >= 1.0 || pourcent == 0.0 || dernier.elapsed().as_millis() > 50 {
                dernier = std::time::Instant::now();
                let _ = app2.emit("progression", Progression { texte: texte.to_string(), pourcent });
            }
        };
        // « Connexion auto » désactivée : le jeu s'ouvre sur le menu principal
        let evenement = evenement.unwrap_or(false);
        // Rejoindre l'événement : connexion au serveur obligatoire, même si la connexion auto est coupée
        let serveur = if auto.unwrap_or(true) || evenement {
            etape("Recherche du chemin le plus rapide vers le serveur…", 0.0);
            adresse_de_jeu()
        } else {
            String::new()
        };
        let resultat = installation::jouer(&chemins, ram_mo.clamp(1024, 32768), &affichage, &serveur, evenement, &mut etape);
        match resultat {
            Ok(installation::Issue::Lance(pid)) => {
                // En jeu : le statut Discord du launcher s'efface, le mod Pixel Potes prend le relais
                discord::EN_JEU.store(true, std::sync::atomic::Ordering::Relaxed);
                // Le launcher se cache, masque les fenêtres d'attente de Prism, puis réapparaît quand le jeu est fermé
                let app3 = app2.clone();
                // La surveillance démarre tout de suite (les fenêtres de Prism apparaissent vite)
                let racine_jeu = chemins_racine.clone();
                std::thread::spawn(move || {
                    let debut = std::time::Instant::now();
                    let lancement_ms = installation::maintenant_ms();
                                        let mut ouvert = false;
                    let c0 = installation::Chemins { racine: racine_jeu.clone() };
                    let mut tours = 0u32;
                    while debut.elapsed().as_secs() < 240 {
                        if fenetres::surveiller(pid) {
                            ouvert = true;
                            // Le launcher reste visible (avec sa progression) jusqu'à l'ouverture du jeu
                            if let Some(f) = app3.get_webview_window("main") {
                                let _ = f.hide();
                            }
                            break;
                        }
                        // Plantage avant même l'ouverture du jeu : inutile d'attendre
                        tours += 1;
                        if tours % 25 == 0 && installation::dernier_plantage(&c0, lancement_ms).is_some() {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    // Toujours pas de jeu au bout de 4 min : Prism affiche sans doute un message (Java, compte,
                    // téléchargement…). On arrête de le cacher et le launcher réapparaît pour expliquer.
                    if !ouvert && installation::dernier_plantage(&c0, lancement_ms).is_none() {
                        fenetres::montrer_prism(pid);
                        if let Some(f) = app3.get_webview_window("main") {
                            let _ = f.show();
                            let _ = f.set_focus();
                        }
                        let _ = app3.emit("bloque", "");
                        // On attend encore que le jeu s'ouvre (sans plus rien cacher)
                        while debut.elapsed().as_secs() < 600 {
                            if fenetres::jeu_ouvert() {
                                ouvert = true;
                                if let Some(f) = app3.get_webview_window("main") {
                                    let _ = f.hide();
                                }
                                break;
                            }
                            if installation::dernier_plantage(&c0, lancement_ms).is_some() {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(500));
                        }
                        if !ouvert && installation::dernier_plantage(&c0, lancement_ms).is_none() {
                            return; // le launcher reste ouvert, on ne ferme rien
                        }
                    }
                    // Le launcher reste caché pendant la partie, puis regarde si le jeu a planté
                    if ouvert {
                        let debut_partie = std::time::Instant::now();
                        // Le jeu est fermé quand son processus (java) s'arrête : le launcher revient tout de suite.
                        // Sans processus repéré : fenêtre du jeu absente 12 s d'affilée (la fenêtre de démarrage
                        // de NeoForge laisse la place à celle du jeu, un court trou ne veut rien dire).
                        let mut pid_jeu = fenetres::pid_jeu();
                        let mut absent = 0;
                        loop {
                            fenetres::surveiller(pid); // Prism reste caché pendant la partie (et s'il s'ouvre au plantage)
                            if pid_jeu.is_none() {
                                pid_jeu = fenetres::pid_jeu();
                            }
                            match pid_jeu {
                                Some(p) => {
                                    if !fenetres::processus_vivant(p) {
                                        break;
                                    }
                                }
                                None => {
                                    absent = if fenetres::jeu_ouvert() { 0 } else { absent + 1 };
                                    if absent >= 24 {
                                        break;
                                    }
                                }
                            }
                            std::thread::sleep(std::time::Duration::from_millis(500));
                        }
                        noter_partie(&racine_jeu, debut_partie.elapsed().as_secs());
                    }
                    let c = installation::Chemins { racine: racine_jeu };
                    let plantage = installation::dernier_plantage(&c, lancement_ms);
                    // Jeu fermé ou planté : Prism n'a plus rien à faire (sinon il s'affiche avec son journal).
                    // Jamais quand le jeu met juste longtemps à s'ouvrir : fermer Prism fermerait aussi le jeu.
                    if ouvert || plantage.is_some() {
                        fenetres::surveiller(pid);
                        fenetres::fermer_prism(pid);
                    }
                    if let Some(p) = plantage {
                        discord::EN_JEU.store(false, std::sync::atomic::Ordering::Relaxed);
                        let _ = app3.emit("plantage", p);
                        if let Some(f) = app3.get_webview_window("main") {
                            let _ = f.show();
                            let _ = f.set_focus();
                        }
                        return;
                    }
                    // Jeu quitté normalement : le launcher réapparaît (prêt à relancer)
                    discord::EN_JEU.store(false, std::sync::atomic::Ordering::Relaxed);
                    let _ = app3.emit("jeu_ferme", "");
                    if let Some(f) = app3.get_webview_window("main") {
                        let _ = f.unminimize();
                        let _ = f.show();
                        let _ = f.set_focus();
                    }
                });
                Ok("lance".to_string())
            }
            Ok(installation::Issue::Connexion) => Ok("connexion".to_string()),
            Err(e) => Err(e),
        }
    })
    .await
    .map_err(|e| format!("Erreur interne : {e}"))?
}

/// Statistiques gardées sur le PC : premier lancement, nombre de parties, temps de jeu.
fn lire_stats(r: &std::path::Path) -> serde_json::Value {
    std::fs::read_to_string(r.join("stats.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({ "premier_ms": installation::maintenant_ms() as u64, "parties": 0, "temps_s": 0 }))
}

fn noter_partie(r: &std::path::Path, duree_s: u64) {
    let mut s = lire_stats(r);
    s["parties"] = (s["parties"].as_u64().unwrap_or(0) + 1).into();
    s["temps_s"] = (s["temps_s"].as_u64().unwrap_or(0) + duree_s).into();
    s["derniere_ms"] = (installation::maintenant_ms() as u64).into();
    let _ = std::fs::write(r.join("stats.json"), s.to_string());
}

#[tauri::command]
fn statistiques(app: tauri::AppHandle) -> serde_json::Value {
    let Ok(r) = racine(&app) else { return serde_json::json!({}) };
    let s = lire_stats(&r);
    // premier passage : on note la date d'arrivée
    if !r.join("stats.json").exists() {
        let _ = std::fs::create_dir_all(&r);
        let _ = std::fs::write(r.join("stats.json"), s.to_string());
    }
    s
}

fn racine(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map_err(|e| format!("Dossier de données introuvable : {e}"))
}

/// Réglages du launcher (mémoire, affichage…), gardés dans un fichier : le stockage du navigateur intégré
/// peut perdre ses dernières modifications quand le launcher se ferme tout de suite après JOUER.
#[tauri::command]
fn lire_reglages(app: tauri::AppHandle) -> serde_json::Value {
    racine(&app)
        .ok()
        .and_then(|r| std::fs::read_to_string(r.join("reglages.json")).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(serde_json::json!({}))
}

#[tauri::command]
fn sauver_reglages(app: tauri::AppHandle, reglages: serde_json::Value) -> Result<(), String> {
    let r = racine(&app)?;
    std::fs::create_dir_all(&r).map_err(|e| e.to_string())?;
    std::fs::write(r.join("reglages.json"), serde_json::to_string_pretty(&reglages).unwrap_or_default())
        .map_err(|e| e.to_string())
}

/// Bouton « Réparer » : réinstalle les mods et les fichiers du jeu, en gardant réglages et cartes.
#[tauri::command]
async fn reparer(app: tauri::AppHandle, ram_mo: u32, affichage: installation::Affichage) -> Result<(), String> {
    let chemins = installation::Chemins { racine: racine(&app)? };
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut etape = |texte: &str, pourcent: f32| {
            let _ = app2.emit("progression", Progression { texte: texte.to_string(), pourcent });
        };
        installation::reparer(&chemins, ram_mo.clamp(1024, 32768), &affichage, &mut etape)
    })
    .await
    .map_err(|e| format!("Erreur interne : {e}"))?
}

/// Plantage survenu depuis la date donnée (en ms), pour le montrer au démarrage du launcher.
#[tauri::command]
fn dernier_plantage(app: tauri::AppHandle, depuis_ms: f64) -> Option<installation::Plantage> {
    let chemins = installation::Chemins { racine: racine(&app).ok()? };
    installation::dernier_plantage(&chemins, depuis_ms as u128)
}

#[tauri::command]
fn ouvrir_rapports(app: tauri::AppHandle) -> Result<(), String> {
    let chemins = installation::Chemins { racine: racine(&app)? };
    let dossier = chemins.jeu_dir().join("crash-reports");
    std::fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(dossier).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Réglages d'autres Minecraft installés sur le PC (pour les importer).
#[tauri::command]
fn sources_options() -> Vec<installation::Source> {
    installation::sources_options()
}

#[tauri::command]
fn importer_options(app: tauri::AppHandle, chemin: String) -> Result<(), String> {
    let chemins = installation::Chemins { racine: racine(&app)? };
    installation::importer_options(&chemins, &chemin)
}

/// Ouvre le dossier du jeu (captures d'écran, packs de ressources…) dans l'explorateur.
#[tauri::command]
fn ouvrir_dossier(app: tauri::AppHandle) -> Result<(), String> {
    let chemins = installation::Chemins { racine: racine(&app)? };
    let dossier = chemins.jeu_dir();
    std::fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(dossier).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Compte Minecraft connecté (nom + uuid), ou rien si personne ne s'est encore connecté.
#[tauri::command]
fn profil(app: tauri::AppHandle) -> Option<installation::Profil> {
    let chemins = installation::Chemins { racine: racine(&app).ok()? };
    installation::profil(&chemins)
}

/// Comptes Microsoft enregistrés (connexion, changement de compte, déconnexion).
#[tauri::command]
fn comptes(app: tauri::AppHandle) -> Vec<installation::Compte> {
    racine(&app).map(|r| installation::comptes(&installation::Chemins { racine: r })).unwrap_or_default()
}

#[tauri::command]
fn modifier_compte(app: tauri::AppHandle, uuid: String, retirer: bool) -> Result<(), String> {
    installation::modifier_compte(&installation::Chemins { racine: racine(&app)? }, &uuid, retirer)
}

#[tauri::command]
fn ajouter_compte(app: tauri::AppHandle) -> Result<(), String> {
    installation::ouvrir_comptes(&installation::Chemins { racine: racine(&app)? })
}

/// Ouvre une page web dans le navigateur (seulement nos propres adresses).
#[tauri::command]
fn ouvrir_lien(url: String) -> Result<(), String> {
    if !url.starts_with("https://mflahaut317.github.io/") && !url.starts_with("https://www.minecraft.net/")
        && !url.starts_with("https://discord.gg/") && !url.starts_with("https://discord.com/") {
        return Err("Adresse refusée".into());
    }
    std::process::Command::new("explorer").arg(url).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// Mise à jour du launcher : télécharge le nouvel installateur, le lance (mode rapide) et ferme le launcher.
#[tauri::command]
async fn mettre_a_jour(app: tauri::AppHandle) -> Result<(), String> {
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let fichier = std::env::temp_dir().join("PixelPotes-Setup.exe");
        let reponse = ureq::get("https://github.com/mflahaut317/pixel-potes/releases/download/launcher/PixelPotes-Setup.exe")
            .call()
            .map_err(|e| format!("Téléchargement impossible : {e}"))?;
        let total: f32 = reponse.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let mut lecteur = reponse.into_reader();
        let mut sortie = std::fs::File::create(&fichier).map_err(|e| e.to_string())?;
        let mut tampon = vec![0u8; 64 * 1024];
        let mut recu = 0f32;
        loop {
            let n = std::io::Read::read(&mut lecteur, &mut tampon).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            std::io::Write::write_all(&mut sortie, &tampon[..n]).map_err(|e| e.to_string())?;
            recu += n as f32;
            if total > 0.0 {
                let _ = app2.emit("progression", Progression { texte: "Téléchargement de la mise à jour…".into(), pourcent: recu / total });
            }
        }
        drop(sortie);
        let _ = app2.emit("progression", Progression { texte: "Installation…".into(), pourcent: 1.0 });
        std::thread::sleep(std::time::Duration::from_millis(800));
        // /P : installation rapide sans questions ; /R : relance le launcher à la fin
        std::process::Command::new(&fichier)
            .args(["/P", "/R"])
            .spawn()
            .map_err(|e| format!("Installation impossible : {e}"))?;
        app2.exit(0);
        Ok(())
    })
    .await
    .map_err(|e| format!("Erreur interne : {e}"))?
}

fn main() {
    discord::demarrer();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![etat_serveur, memoire_totale, jouer, sources_options, importer_options, ouvrir_dossier, mettre_a_jour, lire_reglages, sauver_reglages, reparer, dernier_plantage, ouvrir_rapports, profil, ouvrir_lien, statistiques, comptes, modifier_compte, ajouter_compte])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer Pixel Potes");
}
