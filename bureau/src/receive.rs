//! Arrivée des envois : par le Wi-Fi (le téléphone se connecte directement) ou par un fichier
//! `.carnet` reçu par mail ou messagerie (déposé dans la fenêtre, ou trouvé dans Téléchargements).
//!
//! Protocole Wi-Fi (TCP brut, l'envoi étant déjà chiffré de bout en bout) :
//!   téléphone → longueur (4 octets, gros-boutiste) | enveloppe .carnet
//!   ordinateur → une ligne JSON {"ok":true|false,"message":"…"} puis fermeture.

use crate::crypto::{self, MAX_SIZE};
use crate::store::{Config, Filed, Store};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Un évènement du journal (affiché dans la fenêtre).
#[derive(Clone, Debug)]
pub struct Event {
    pub when: chrono::NaiveDateTime,
    pub ok: bool,
    pub text: String,
    /// Personne concernée (pour aller sur sa page d'un clic).
    pub person: Option<String>,
}

/// État partagé entre la fenêtre et les fils de réception.
pub struct Shared {
    pub config: Mutex<Config>,
    pub config_file: PathBuf,
    pub store: Mutex<Store>,
    pub events: Mutex<Vec<Event>>,
    pub repaint: Mutex<Option<eframe::egui::Context>>,
    /// Port réellement ouvert (None : réception Wi-Fi impossible).
    pub listening: Mutex<Option<u16>>,
}

impl Shared {
    pub fn new(config: Config, config_file: PathBuf, store: Store) -> Arc<Shared> {
        Arc::new(Shared { config: Mutex::new(config), config_file, store: Mutex::new(store), events: Mutex::new(Vec::new()), repaint: Mutex::new(None), listening: Mutex::new(None) })
    }

    pub fn log(&self, ok: bool, text: impl Into<String>, person: Option<String>) {
        let text = text.into();
        let when = chrono::Local::now().naive_local();
        if let Ok(root) = self.store.lock().map(|s| s.root.clone()) {
            let _ = std::fs::create_dir_all(&root);
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(root.join("journal.txt")) {
                let _ = writeln!(f, "{} {}{}", when.format("%Y-%m-%d %H:%M"), if ok { "" } else { "ÉCHEC " }, text);
            }
        }
        let mut ev = self.events.lock().unwrap();
        ev.insert(0, Event { when, ok, text, person });
        ev.truncate(200);
        drop(ev);
        if let Some(c) = self.repaint.lock().unwrap().as_ref() {
            c.request_repaint();
        }
    }

    pub fn save_config(&self) {
        let c = self.config.lock().unwrap().clone();
        if let Err(e) = c.save(&self.config_file) {
            self.log(false, format!("Réglages non enregistrés : {e}"), None);
        }
    }

    /// Ouvre et range un envoi ; renvoie le message à montrer (ou l'erreur).
    pub fn import(&self, bytes: &[u8], via: &str) -> Result<Filed, String> {
        let cfg = self.config.lock().unwrap().clone();
        let parcel = crypto::open(&cfg.keys(), bytes).map_err(|e| e.to_string())?;
        let store = self.store.lock().unwrap().clone();
        let filed = store.file(&cfg, &parcel).map_err(|e| e.to_string())?;
        let what = if filed.documents.is_empty() { "données" } else if parcel.files.iter().any(|(m, _)| m.donnees) { "relevé et données" } else { "relevé" };
        self.log(true, format!("{} : {what} de {} reçus {via}", filed.person, filed.appli), Some(parcel.header.personne.clone()));
        Ok(filed)
    }

    pub fn import_file(&self, path: &Path, via: &str) -> Result<Filed, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("lecture impossible : {e}"))?;
        self.import(&bytes, via)
    }
}

/// Ouvre le port d'écoute (celui enregistré, sinon un suivant libre) et reçoit en arrière-plan.
pub fn listen(shared: Arc<Shared>) -> Option<u16> {
    let wanted = shared.config.lock().unwrap().port;
    let listener = std::iter::once(wanted).chain(crate::store::DEFAULT_PORT..crate::store::DEFAULT_PORT + 20).find_map(|p| std::net::TcpListener::bind(("0.0.0.0", p)).ok())?;
    let port = listener.local_addr().ok()?.port();
    *shared.listening.lock().unwrap() = Some(port);
    if port != wanted {
        shared.config.lock().unwrap().port = port;
        shared.save_config();
    }
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let shared = shared.clone();
            std::thread::spawn(move || {
                let _ = serve(&shared, conn);
            });
        }
    });
    Some(port)
}

fn serve(shared: &Shared, mut conn: std::net::TcpStream) -> std::io::Result<()> {
    conn.set_read_timeout(Some(Duration::from_secs(60)))?;
    conn.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut len = [0u8; 4];
    conn.read_exact(&mut len)?;
    let n = u32::from_be_bytes(len) as usize;
    let reply = if n == 0 {
        // Simple essai de connexion
        serde_json::json!({ "ok": true, "message": shared.config.lock().unwrap().nom.clone() })
    } else if n > MAX_SIZE {
        serde_json::json!({ "ok": false, "message": "envoi trop gros" })
    } else {
        let mut body = vec![0u8; n];
        conn.read_exact(&mut body)?;
        match shared.import(&body, "par le Wi-Fi") {
            Ok(f) => serde_json::json!({ "ok": true, "message": format!("rangé dans {} / {}", f.person, f.appli) }),
            Err(e) => {
                shared.log(false, format!("Envoi refusé : {e}"), None);
                serde_json::json!({ "ok": false, "message": e })
            }
        }
    };
    conn.write_all(format!("{reply}\n").as_bytes())?;
    conn.flush()
}

/// Dossier Téléchargements de l'utilisateur.
pub fn downloads_dir() -> Option<PathBuf> {
    directories::UserDirs::new().and_then(|d| d.download_dir().map(Path::to_path_buf))
}

/// Toutes les 5 secondes : les fichiers `.carnet` arrivés dans Téléchargements sont rangés puis retirés
/// de Téléchargements (leur contenu est désormais dans le dossier de la personne). Un fichier qui
/// n'est pas pour cet ordinateur est laissé où il est, et signalé une seule fois.
pub fn watch_downloads(shared: Arc<Shared>) {
    std::thread::spawn(move || {
        let mut refused: std::collections::HashSet<(PathBuf, u64)> = Default::default();
        loop {
            if shared.config.lock().unwrap().telechargements
                && let Some(dir) = downloads_dir()
                && let Ok(rd) = std::fs::read_dir(&dir)
            {
                for e in rd.flatten() {
                    let path = e.path();
                    if path.extension().is_none_or(|x| !x.eq_ignore_ascii_case("carnet")) { continue; }
                    let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                    // Fichier encore en cours de téléchargement : attendre qu'il ne bouge plus
                    if size == 0 || e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d < Duration::from_secs(2)) { continue; }
                    if refused.contains(&(path.clone(), size)) { continue; }
                    match shared.import_file(&path, "dans Téléchargements") {
                        Ok(_) => { let _ = std::fs::remove_file(&path); }
                        Err(err) => {
                            shared.log(false, format!("{} : {err}", path.file_name().and_then(|n| n.to_str()).unwrap_or("fichier")), None);
                            refused.insert((path, size));
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{seal, FileMeta, Header};

    #[test]
    fn wifi_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut cfg = Config::new("Mac de test");
        cfg.port = 47999;
        let p = cfg.add_person("Min", chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap());
        let shared = Shared::new(cfg.clone(), tmp.path().join("conf.json"), Store::new(tmp.path().join("Carnet")));
        let port = listen(shared.clone()).unwrap();
        let h = Header { v: 1, personne: p.id.clone(), jeton: p.jeton.clone(), appli: "Moni-vie".into(), titre: "Rapport".into(), envoye: "2026-12-08T10:00:00".into(), du: None, au: None, fichiers: vec![FileMeta { nom: "r.pdf".into(), taille: 4, donnees: false }] };
        let env = seal(&cfg.keys().public(), &h, &[b"%PDF".to_vec()]).unwrap();
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(&(env.len() as u32).to_be_bytes()).unwrap();
        s.write_all(&env).unwrap();
        let mut reply = String::new();
        s.read_to_string(&mut reply).unwrap();
        assert!(reply.contains("\"ok\":true"), "{reply}");
        assert!(reply.contains("Min / Moni-vie"));
        assert!(tmp.path().join("Carnet/Min/Moni-vie/2026-12-08 Rapport.pdf").exists());
        assert!(std::fs::read_to_string(tmp.path().join("Carnet/journal.txt")).unwrap().contains("Min : relevé de Moni-vie reçus par le Wi-Fi"));
    }
}
