//! Fenêtres Windows : cacher les petites fenêtres d'attente de Prism et repérer l'ouverture du jeu.

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOW,
    };

    struct Fenetre {
        hwnd: HWND,
        _pid: u32,
        titre: String,
    }

    unsafe extern "system" fn rappel(hwnd: HWND, donnees: LPARAM) -> BOOL {
        let liste = &mut *(donnees as *mut Vec<Fenetre>);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let mut tampon = [0u16; 256];
        let n = GetWindowTextW(hwnd, tampon.as_mut_ptr(), tampon.len() as i32);
        let titre = String::from_utf16_lossy(&tampon[..n.max(0) as usize]);
        liste.push(Fenetre { hwnd, _pid: pid, titre });
        1
    }

    fn fenetres() -> Vec<Fenetre> {
        let mut liste: Vec<Fenetre> = Vec::new();
        unsafe {
            EnumWindows(Some(rappel), &mut liste as *mut Vec<Fenetre> as LPARAM);
        }
        liste
    }

    unsafe extern "system" fn rappel_toutes(hwnd: HWND, donnees: LPARAM) -> BOOL {
        let liste = &mut *(donnees as *mut Vec<Fenetre>);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let mut tampon = [0u16; 256];
        let n = GetWindowTextW(hwnd, tampon.as_mut_ptr(), tampon.len() as i32);
        let titre = String::from_utf16_lossy(&tampon[..n.max(0) as usize]);
        liste.push(Fenetre { hwnd, _pid: pid, titre });
        1
    }

    /// Le jeu ne s'ouvre pas : on remontre les fenêtres de Prism (même cachées) pour voir son message.
    pub fn montrer_prism(pid_prism: u32) {
        let mut liste: Vec<Fenetre> = Vec::new();
        unsafe {
            EnumWindows(Some(rappel_toutes), &mut liste as *mut Vec<Fenetre> as LPARAM);
        }
        for f in liste {
            let titre = f.titre.to_lowercase();
            if (f._pid == pid_prism || titre.contains("prism launcher")) && !f.titre.is_empty() {
                unsafe {
                    ShowWindow(f.hwnd, SW_SHOW);
                }
            }
        }
    }

    /// Processus (java) qui possède la fenêtre du jeu, s'il est visible.
    pub fn pid_jeu() -> Option<u32> {
        fenetres().iter()
            .find(|f| f.titre.starts_with("Minecraft") && !f.titre.to_lowercase().contains("prism launcher"))
            .map(|f| f._pid)
    }

    /// Le processus tourne-t-il encore ?
    pub fn processus_vivant(pid: u32) -> bool {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return false;
            }
            let mut code = 0u32;
            let ok = GetExitCodeProcess(h, &mut code);
            CloseHandle(h);
            ok != 0 && code == 259 // STILL_ACTIVE
        }
    }

    /// La fenêtre du jeu est-elle ouverte ?
    pub fn jeu_ouvert() -> bool {
        fenetres().iter().any(|f| f.titre.starts_with("Minecraft") && !f.titre.to_lowercase().contains("prism launcher"))
    }

    /// Cache toutes les fenêtres de Prism (attente, journal, plantage). Renvoie vrai si la fenêtre du jeu est apparue.
    pub fn surveiller(_pid_prism: u32) -> bool {
        let mut jeu = false;
        for f in fenetres() {
            let t = f.titre.to_lowercase();
            // Toutes les fenêtres de Prism, même si un Prism déjà ouvert a repris la main : le launcher montre lui-même
            // la progression et les plantages
            if t.contains("prism launcher") {
                unsafe {
                    ShowWindow(f.hwnd, SW_HIDE);
                }
            }
            if f.titre.starts_with("Minecraft") && !t.contains("prism launcher") {
                jeu = true;
            }
        }
        jeu
    }
}

#[cfg(windows)]
pub fn fermer_prism(pid: u32) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill")
        // Sans /T : on ne ferme que Prism, jamais le jeu (si par erreur il tournait encore, il reste ouvert)
        .args(["/PID", &pid.to_string(), "/F"])
        .creation_flags(0x0800_0000)
        .status();
}

#[cfg(not(windows))]
pub fn fermer_prism(_pid: u32) {}

#[cfg(not(windows))]
mod imp {
    pub fn jeu_ouvert() -> bool {
        false
    }
    pub fn pid_jeu() -> Option<u32> {
        None
    }
    pub fn processus_vivant(_pid: u32) -> bool {
        false
    }
    pub fn surveiller(_pid_prism: u32) -> bool {
        true
    }
    pub fn montrer_prism(_pid_prism: u32) {}
}

pub use imp::{jeu_ouvert, montrer_prism, pid_jeu, processus_vivant, surveiller};
