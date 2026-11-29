//! Statut Discord pendant que le launcher est ouvert (le mod Pixel Potes prend le relais une fois en jeu).

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const APPLICATION: &str = "1576213736744812755";
const SITE: &str = "https://mflahaut317.github.io/pixel-potes/";

/// Vrai pendant la partie : le launcher retire alors son statut pour laisser celui du jeu.
pub static EN_JEU: AtomicBool = AtomicBool::new(false);

pub fn demarrer() {
    #[cfg(windows)]
    std::thread::spawn(boucle);
}

#[cfg(windows)]
fn boucle() {
    loop {
        let _ = session();
        std::thread::sleep(Duration::from_secs(20));
    }
}

#[cfg(windows)]
fn ouvrir() -> Option<std::fs::File> {
    (0..10).find_map(|i| {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!(r"\\.\pipe\discord-ipc-{i}"))
            .ok()
    })
}

fn envoyer(canal: &mut impl Write, code: u32, json: &str) -> std::io::Result<()> {
    let mut trame = Vec::with_capacity(8 + json.len());
    trame.extend_from_slice(&code.to_le_bytes());
    trame.extend_from_slice(&(json.len() as u32).to_le_bytes());
    trame.extend_from_slice(json.as_bytes());
    canal.write_all(&trame)
}

fn lire(canal: &mut impl Read) -> std::io::Result<()> {
    let mut entete = [0u8; 8];
    canal.read_exact(&mut entete)?;
    let taille = u32::from_le_bytes([entete[4], entete[5], entete[6], entete[7]]) as usize;
    if taille > 1_000_000 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "trame invalide"));
    }
    let mut corps = vec![0u8; taille];
    canal.read_exact(&mut corps)
}

#[cfg(windows)]
fn session() -> std::io::Result<()> {
    let mut canal = ouvrir().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "Discord fermé"))?;
    envoyer(&mut canal, 0, &format!(r#"{{"v":1,"client_id":"{APPLICATION}"}}"#))?;
    lire(&mut canal)?;
    let debut = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut dernier: Option<bool> = None;
    loop {
        let en_jeu = EN_JEU.load(Ordering::Relaxed);
        if dernier != Some(en_jeu) {
            let activite = if en_jeu {
                "null".to_string()
            } else {
                format!(
                    r#"{{"details":"Dans le launcher","state":"Prêt à rejoindre la survie","timestamps":{{"start":{debut}}},"assets":{{"large_image":"logo","large_text":"Pixel Potes"}},"buttons":[{{"label":"Rejoindre la survie","url":"{SITE}"}},{{"label":"Discord Pixel Potes","url":"https://discord.gg/fHPfyE9eMa"}}]}}"#
                )
            };
            let commande = format!(
                r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{},"activity":{activite}}},"nonce":"{}"}}"#,
                std::process::id(),
                debut + dernier.map(|_| 1).unwrap_or(0)
            );
            envoyer(&mut canal, 1, &commande)?;
            lire(&mut canal)?;
            dernier = Some(en_jeu);
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}
