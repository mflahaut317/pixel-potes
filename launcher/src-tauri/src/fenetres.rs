//! Fenêtres Windows : cacher les petites fenêtres d'attente de Prism et repérer l'ouverture du jeu.

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, ShowWindow, SW_HIDE,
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

    /// La fenêtre du jeu est-elle ouverte ?
    pub fn jeu_ouvert() -> bool {
        fenetres().iter().any(|f| f.titre.starts_with("Minecraft") && !f.titre.to_lowercase().contains("prism launcher"))
    }

    /// Cache les fenêtres « Please wait… » de Prism. Renvoie vrai si la fenêtre du jeu est apparue.
    pub fn surveiller(_pid_prism: u32) -> bool {
        let mut jeu = false;
        for f in fenetres() {
            let t = f.titre.to_lowercase();
            // Toutes les fenêtres d'attente de Prism, même si un Prism déjà ouvert a repris la main
            if t.contains("prism launcher") && (t.starts_with("please wait") || t.starts_with("veuillez patienter")) {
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

#[cfg(not(windows))]
mod imp {
    pub fn jeu_ouvert() -> bool {
        false
    }
    pub fn surveiller(_pid_prism: u32) -> bool {
        true
    }
}

pub use imp::{jeu_ouvert, surveiller};
