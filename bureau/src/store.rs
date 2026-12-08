//! Les personnes suivies et leurs dossiers : `Carnet/<Nom>/<Appli>/…`.
//!
//! Chaque envoi reçu y dépose ses documents (« 2026-12-08 Relevé du … .pdf ») et ses données,
//! fusionnées dans `donnees.json` (une valeur par jour et par mesure) pour dessiner les courbes.

use crate::crypto::{self, Keys, Parcel};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_PORT: u16 = 47480;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Person {
    pub id: String,
    pub nom: String,
    /// Jeton secret donné au téléphone par le QR code.
    pub jeton: String,
    /// Nom du dossier (le nom, rendu sûr pour le système de fichiers, unique).
    pub dossier: String,
    pub cree: String,
}

/// Réglages gardés entre deux lancements (fichier `carnet.json`, lisible par soi seul).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    /// Nom de l'ordinateur ou du cabinet, affiché sur le téléphone.
    pub nom: String,
    pub port: u16,
    /// Clé secrète de l'ordinateur (P-256, base64url).
    pub cle: String,
    #[serde(default)]
    pub personnes: Vec<Person>,
    #[serde(default)]
    pub dossier: Option<PathBuf>,
    #[serde(default)]
    pub maj_manuelle: bool,
    /// Ranger tout seul les envois arrivés dans le dossier Téléchargements.
    #[serde(default = "yes")]
    pub telechargements: bool,
}

fn yes() -> bool {
    true
}

pub fn token() -> String {
    let mut b = [0u8; 16];
    rand::fill(&mut b);
    crypto::b64(&b)
}

impl Config {
    pub fn new(nom: &str) -> Config {
        Config { nom: nom.into(), port: DEFAULT_PORT, cle: Keys::generate().secret_b64(), personnes: Vec::new(), dossier: None, maj_manuelle: false, telechargements: true }
    }

    pub fn load_or_create(file: &Path, nom: &str) -> anyhow::Result<Config> {
        if let Ok(t) = std::fs::read_to_string(file)
            && let Ok(c) = serde_json::from_str::<Config>(&t)
            && Keys::from_b64(&c.cle).is_some()
        {
            return Ok(c);
        }
        let c = Config::new(nom);
        c.save(file)?;
        Ok(c)
    }

    pub fn save(&self, file: &Path) -> anyhow::Result<()> {
        if let Some(d) = file.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, file)?;
        Ok(())
    }

    pub fn keys(&self) -> Keys {
        Keys::from_b64(&self.cle).expect("clé")
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.personnes.iter().find(|p| p.id == id)
    }

    /// Nouvelle personne ; son dossier porte son nom (suivi de « (2) » si le nom est déjà pris).
    pub fn add_person(&mut self, nom: &str, today: NaiveDate) -> Person {
        let nom = nom.trim();
        let p = Person { id: token(), nom: nom.into(), jeton: token(), dossier: self.free_folder(nom, None), cree: today.to_string() };
        self.personnes.push(p.clone());
        p
    }

    pub fn free_folder(&self, nom: &str, except: Option<&str>) -> String {
        let base = safe_name(nom);
        let taken = |d: &str| self.personnes.iter().any(|p| Some(p.id.as_str()) != except && p.dossier.eq_ignore_ascii_case(d));
        let mut name = base.clone();
        let mut i = 2;
        while taken(&name) {
            name = format!("{base} ({i})");
            i += 1;
        }
        name
    }
}

/// Nom utilisable comme dossier ou fichier sur Mac, Windows et Linux.
pub fn safe_name(s: &str) -> String {
    let clean: String = s.chars().map(|c| if c.is_control() || r#"/\:*?"<>|"#.contains(c) { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = clean.trim_matches('.').trim().to_string();
    let clean: String = clean.chars().take(80).collect();
    if clean.is_empty() { "Sans nom".into() } else { clean }
}

// ------------------------------------------------------------------ données (courbes)

/// Une mesure suivie jour par jour (calories, poids, tension…).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Serie {
    pub id: String,
    pub nom: String,
    #[serde(default)]
    pub unite: String,
    #[serde(default)]
    pub decimales: usize,
    /// « barres » (une quantité par jour) ou « courbe » (une évolution : poids…).
    #[serde(default)]
    pub dessin: String,
    #[serde(default)]
    pub objectif: Option<f64>,
    /// Date (AAAA-MM-JJ) → valeur.
    #[serde(default)]
    pub points: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Data {
    #[serde(default)]
    pub v: u32,
    #[serde(default)]
    pub series: Vec<Serie>,
}

impl Data {
    /// Ajoute un envoi : ses valeurs remplacent les anciennes ; un jour de sa période sans valeur
    /// est effacé (la donnée a été supprimée sur le téléphone).
    pub fn merge(&mut self, new: Data, from: Option<&str>, to: Option<&str>) {
        for s in new.series {
            match self.series.iter_mut().find(|o| o.id == s.id) {
                Some(old) => {
                    if let (Some(f), Some(t)) = (from, to) {
                        old.points.retain(|d, _| d.as_str() < f || d.as_str() > t);
                    }
                    old.points.extend(s.points);
                    old.nom = s.nom;
                    old.unite = s.unite;
                    old.decimales = s.decimales;
                    old.dessin = s.dessin;
                    old.objectif = s.objectif;
                }
                None => self.series.push(s),
            }
        }
    }
}

// ------------------------------------------------------------------ rangement

#[derive(Clone, Debug, PartialEq)]
pub struct Filed {
    pub person: String,
    pub appli: String,
    pub documents: Vec<PathBuf>,
}

/// Un document rangé.
#[derive(Clone, Debug)]
pub struct Doc {
    pub path: PathBuf,
    pub name: String,
    pub date: String,
}

#[derive(Clone)]
pub struct Store {
    pub root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Store {
        Store { root: root.into() }
    }

    pub fn person_dir(&self, p: &Person) -> PathBuf {
        self.root.join(&p.dossier)
    }

    /// Range un colis ouvert. Refusé si la personne est inconnue ou le jeton faux.
    pub fn file(&self, cfg: &Config, parcel: &Parcel) -> anyhow::Result<Filed> {
        let h = &parcel.header;
        let p = cfg.person(&h.personne).ok_or_else(|| anyhow::anyhow!("personne inconnue sur cet ordinateur (retirée, ou téléphone à relier de nouveau)"))?;
        if !same(&p.jeton, &h.jeton) {
            anyhow::bail!("ce téléphone n'est plus relié à {} : scannez de nouveau son QR code", p.nom);
        }
        let appli = safe_name(&h.appli);
        let dir = self.person_dir(p).join(&appli);
        std::fs::create_dir_all(&dir)?;
        let day = h.envoye.get(..10).unwrap_or("").to_string();
        let mut documents = Vec::new();
        for (meta, body) in &parcel.files {
            if meta.donnees {
                let new: Data = serde_json::from_slice(body).map_err(|e| anyhow::anyhow!("données illisibles : {e}"))?;
                let file = dir.join("donnees.json");
                let mut all: Data = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                all.v = 1;
                all.merge(new, h.du.as_deref(), h.au.as_deref());
                write_atomic(&file, &serde_json::to_vec_pretty(&all)?)?;
            } else {
                let ext = Path::new(&meta.nom).extension().and_then(|e| e.to_str()).map(|e| format!(".{}", safe_name(e))).unwrap_or_default();
                let title = if h.titre.trim().is_empty() { Path::new(&meta.nom).file_stem().and_then(|s| s.to_str()).unwrap_or("Document").to_string() } else { h.titre.clone() };
                let base = safe_name(&format!("{day} {title}"));
                // Même envoi reçu deux fois (Wi-Fi puis fichier) : remplacé ; sinon un nom libre
                let mut path = dir.join(format!("{base}{ext}"));
                let mut i = 2;
                while path.exists() && std::fs::read(&path).map(|b| b != *body).unwrap_or(true) {
                    path = dir.join(format!("{base} ({i}){ext}"));
                    i += 1;
                }
                write_atomic(&path, body)?;
                documents.push(path);
            }
        }
        Ok(Filed { person: p.nom.clone(), appli: h.appli.clone(), documents })
    }

    /// Applis d'une personne (sous-dossiers), dans l'ordre alphabétique.
    pub fn apps(&self, p: &Person) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(self.person_dir(p))
            .map(|r| r.flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().to_str().map(str::to_string)).filter(|n| !n.starts_with('.')).collect())
            .unwrap_or_default();
        out.sort();
        out
    }

    /// Documents d'une appli, les plus récents d'abord.
    pub fn documents(&self, p: &Person, appli: &str) -> Vec<Doc> {
        let mut out: Vec<Doc> = std::fs::read_dir(self.person_dir(p).join(appli))
            .map(|r| {
                r.flatten()
                    .filter(|e| e.path().is_file())
                    .filter_map(|e| {
                        let name = e.file_name().to_str()?.to_string();
                        if name.starts_with('.') || name == "donnees.json" { return None; }
                        let date = name.get(..10).filter(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()).unwrap_or("").to_string();
                        Some(Doc { path: e.path(), name, date })
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by(|a, b| b.name.cmp(&a.name));
        out
    }

    pub fn data(&self, p: &Person, appli: &str) -> Data {
        std::fs::read(self.person_dir(p).join(appli).join("donnees.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Renomme le dossier d'une personne (après un changement de nom).
    pub fn rename(&self, old: &str, new: &str) -> std::io::Result<()> {
        let (a, b) = (self.root.join(old), self.root.join(new));
        if a.exists() && a != b { std::fs::rename(a, b) } else { Ok(()) }
    }
}

fn write_atomic(path: &Path, body: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_file_name(format!(".{}.tmp", path.file_name().and_then(|n| n.to_str()).unwrap_or("f")));
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, path)
}

/// Compare deux jetons sans révéler par le temps de réponse où ils diffèrent.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Texte du QR code à scanner avec le téléphone de la personne.
pub fn pairing_uri(cfg: &Config, p: &Person, ip: Option<&str>) -> String {
    let mut q = vec![
        ("v", "1".to_string()),
        ("o", cfg.nom.clone()),
        ("n", p.nom.clone()),
        ("id", p.id.clone()),
        ("t", p.jeton.clone()),
        ("k", crypto::b64(&cfg.keys().public())),
    ];
    if let Some(ip) = ip {
        q.push(("ip", ip.to_string()));
        q.push(("p", cfg.port.to_string()));
    }
    let query: Vec<String> = q.into_iter().map(|(k, v)| format!("{k}={}", encode(&v))).collect();
    format!("carnet://lier?{}", query.join("&"))
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { out.push(b as char) } else { out.push_str(&format!("%{b:02X}")) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{seal, FileMeta, Header};

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 8).unwrap()
    }

    #[test]
    fn names_and_folders() {
        assert_eq!(safe_name("  Max / Min: ?  "), "Max Min");
        assert_eq!(safe_name("..."), "Sans nom");
        let mut c = Config::new("Mac");
        let a = c.add_person("Max", day());
        let b = c.add_person("max", day());
        assert_eq!(a.dossier, "Max");
        assert_eq!(b.dossier, "max (2)");
        assert_eq!(c.free_folder("Max", Some(&a.id)), "Max");
        let uri = pairing_uri(&c, &a, Some("192.168.1.20"));
        assert!(uri.starts_with("carnet://lier?v=1&o=Mac&n=Max&id="));
        assert!(uri.ends_with("&ip=192.168.1.20&p=47480"));
    }

    #[test]
    fn merge_replaces_the_period() {
        let s = |pts: &[(&str, f64)]| Serie { id: "kcal".into(), nom: "Calories".into(), unite: "kcal".into(), decimales: 0, dessin: "barres".into(), objectif: None, points: pts.iter().map(|(d, v)| (d.to_string(), *v)).collect() };
        let mut d = Data { v: 1, series: vec![s(&[("2026-11-30", 1.0), ("2026-12-01", 2.0), ("2026-12-02", 3.0)])] };
        d.merge(Data { v: 1, series: vec![s(&[("2026-12-01", 5.0)])] }, Some("2026-12-01"), Some("2026-12-07"));
        assert_eq!(d.series[0].points.len(), 2);
        assert_eq!(d.series[0].points["2026-12-01"], 5.0);
        assert_eq!(d.series[0].points["2026-11-30"], 1.0);
    }

    #[test]
    fn files_a_parcel() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path());
        let mut c = Config::new("Mac");
        let p = c.add_person("Max", day());
        let data = br#"{"v":1,"series":[{"id":"poids","nom":"Poids","unite":"kg","decimales":1,"dessin":"courbe","points":{"2026-12-01":72.4}}]}"#.to_vec();
        let h = Header {
            v: 1,
            personne: p.id.clone(),
            jeton: p.jeton.clone(),
            appli: "Nutrifood".into(),
            titre: "Relevé du 1 au 7 décembre 2026".into(),
            envoye: "2026-12-08T12:00:00".into(),
            du: Some("2026-12-01".into()),
            au: Some("2026-12-07".into()),
            fichiers: vec![FileMeta { nom: "releve.pdf".into(), taille: 4, donnees: false }, FileMeta { nom: "donnees.json".into(), taille: data.len(), donnees: true }],
        };
        let sealed = seal(&c.keys().public(), &h, &[b"%PDF".to_vec(), data]).unwrap();
        let parcel = crypto::open(&c.keys(), &sealed).unwrap();
        let f = store.file(&c, &parcel).unwrap();
        assert_eq!(f.documents[0], tmp.path().join("Max/Nutrifood/2026-12-08 Relevé du 1 au 7 décembre 2026.pdf"));
        // Reçu deux fois : pas de doublon
        store.file(&c, &parcel).unwrap();
        assert_eq!(store.documents(&p, "Nutrifood").len(), 1);
        assert_eq!(store.apps(&p), vec!["Nutrifood"]);
        assert_eq!(store.data(&p, "Nutrifood").series[0].points["2026-12-01"], 72.4);
        // Jeton faux : refusé
        let mut other = parcel.clone();
        other.header.jeton = "x".into();
        assert!(store.file(&c, &other).is_err());
    }
}
