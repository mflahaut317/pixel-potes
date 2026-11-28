// Pas de fenêtre de console sous Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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

/// Adresse à utiliser : directe à la maison, sinon le tunnel.
fn adresse() -> (&'static str, bool) {
    if serveur_local() { (HOTE_LOCAL, true) } else { (HOTE, false) }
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
async fn jouer(app: tauri::AppHandle, ram_mo: u32, affichage: installation::Affichage) -> Result<String, String> {
    let racine = racine(&app)?;
    let app2 = app.clone();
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
        let serveur = format!("{}:{PORT}", adresse().0);
        let resultat = installation::jouer(&chemins, ram_mo.clamp(1024, 32768), &affichage, &serveur, &mut etape);
        match resultat {
            Ok(installation::Issue::Lance) => {
                // Le jeu démarre : le launcher se ferme tout seul quelques secondes après
                let app3 = app2.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    app3.exit(0);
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

fn racine(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map_err(|e| format!("Dossier de données introuvable : {e}"))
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
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![etat_serveur, memoire_totale, jouer, sources_options, importer_options, ouvrir_dossier, mettre_a_jour])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer Pixel Potes");
}
