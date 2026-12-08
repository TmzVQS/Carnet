//! Enveloppe « .carnet » : un colis (relevé PDF + données) chiffré pour un seul ordinateur.
//!
//! Format (voir docs/FORMAT.md) :
//!   "CARNET01" | clé publique éphémère P-256 (65 octets, SEC1 non compressée) | IV (12) | AES-256-GCM(contenu)
//! Clé AES = HKDF-SHA256(secret ECDH, sel = clé éphémère ‖ clé de l'ordinateur, info = "carnet 1").
//! Contenu : longueur de l'en-tête (4 octets, gros-boutiste) | en-tête JSON | fichiers mis bout à bout.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::Aes256Gcm;
use base64::Engine;
use hkdf::Hkdf;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{PublicKey, SecretKey};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

pub const MAGIC: &[u8; 8] = b"CARNET01";
const PUB_LEN: usize = 65;
const INFO: &[u8] = b"carnet 1";
/// Un colis ne dépasse pas 100 Mio (un relevé fait quelques centaines de Ko).
pub const MAX_SIZE: usize = 100 << 20;

pub fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

pub fn unb64(s: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s.trim().trim_end_matches('=')).ok()
}

/// Paire de clés de l'ordinateur. Seule la clé publique quitte l'ordinateur (dans le QR code).
#[derive(Clone)]
pub struct Keys {
    secret: SecretKey,
}

impl Keys {
    pub fn generate() -> Keys {
        loop {
            let mut b = [0u8; 32];
            rand::fill(&mut b);
            if let Ok(secret) = SecretKey::from_slice(&b) {
                return Keys { secret };
            }
        }
    }

    pub fn from_b64(s: &str) -> Option<Keys> {
        SecretKey::from_slice(&unb64(s)?).ok().map(|secret| Keys { secret })
    }

    pub fn secret_b64(&self) -> String {
        b64(&self.secret.to_bytes())
    }

    pub fn public(&self) -> Vec<u8> {
        public_bytes(&self.secret.public_key())
    }
}

fn public_bytes(p: &PublicKey) -> Vec<u8> {
    p.to_sec1_point(false).as_bytes().to_vec()
}

fn derive(shared: &[u8], eph: &[u8], recipient: &[u8]) -> [u8; 32] {
    let salt = [eph, recipient].concat();
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(Some(&salt), shared).expand(INFO, &mut out).expect("hkdf");
    out
}

fn ecdh(secret: &SecretKey, public: &PublicKey) -> Vec<u8> {
    p256::ecdh::diffie_hellman(secret.to_nonzero_scalar(), public.as_affine()).raw_secret_bytes().to_vec()
}

/// Un fichier du colis.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FileMeta {
    pub nom: String,
    pub taille: usize,
    /// Fichier de données (courbes) plutôt qu'un document à ranger.
    #[serde(default)]
    pub donnees: bool,
}

/// En-tête du colis : à qui il est destiné et ce qu'il contient.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Header {
    pub v: u32,
    /// Identifiant de la personne sur cet ordinateur (donné par le QR code).
    pub personne: String,
    /// Jeton secret de la personne (donné par le QR code) : prouve que l'envoi vient de son téléphone.
    pub jeton: String,
    /// Appli d'origine : « Nutrifood », « Moni-vie », « Médifiche ».
    pub appli: String,
    pub titre: String,
    /// Date et heure d'envoi (heure locale du téléphone, AAAA-MM-JJTHH:MM:SS).
    pub envoye: String,
    #[serde(default)]
    pub du: Option<String>,
    #[serde(default)]
    pub au: Option<String>,
    pub fichiers: Vec<FileMeta>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parcel {
    pub header: Header,
    pub files: Vec<(FileMeta, Vec<u8>)>,
}

/// Chiffre un colis pour l'ordinateur dont la clé publique est donnée (fait par les applis Android ; ici pour les tests).
pub fn seal(recipient_pub: &[u8], header: &Header, contents: &[Vec<u8>]) -> anyhow::Result<Vec<u8>> {
    let recipient = PublicKey::from_sec1_bytes(recipient_pub).map_err(|_| anyhow::anyhow!("clé publique invalide"))?;
    let eph = Keys::generate();
    let eph_pub = eph.public();
    let key = derive(&ecdh(&eph.secret, &recipient), &eph_pub, recipient_pub);
    let head = serde_json::to_vec(header)?;
    let mut plain = (head.len() as u32).to_be_bytes().to_vec();
    plain.extend_from_slice(&head);
    for c in contents {
        plain.extend_from_slice(c);
    }
    let mut iv = [0u8; 12];
    rand::fill(&mut iv);
    let cipher = Aes256Gcm::new_from_slice(&key).expect("clé");
    let data = cipher.encrypt(&iv.into(), plain.as_slice()).map_err(|_| anyhow::anyhow!("chiffrement impossible"))?;
    Ok([MAGIC.as_slice(), &eph_pub, &iv, &data].concat())
}

#[derive(Debug, PartialEq)]
pub enum OpenError {
    NotCarnet,
    /// Chiffré pour un autre ordinateur, ou abîmé en chemin.
    NotForUs,
    Damaged,
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            OpenError::NotCarnet => "ce n'est pas un envoi Carnet",
            OpenError::NotForUs => "envoi destiné à un autre ordinateur (ou fichier abîmé)",
            OpenError::Damaged => "envoi abîmé",
        })
    }
}

/// Ouvre un colis avec la clé de cet ordinateur.
pub fn open(keys: &Keys, bytes: &[u8]) -> Result<Parcel, OpenError> {
    let start = MAGIC.len() + PUB_LEN + 12;
    if bytes.len() < start + 16 || &bytes[..MAGIC.len()] != MAGIC {
        return Err(OpenError::NotCarnet);
    }
    let eph_pub = &bytes[MAGIC.len()..MAGIC.len() + PUB_LEN];
    let iv: [u8; 12] = bytes[MAGIC.len() + PUB_LEN..start].try_into().unwrap();
    let eph = PublicKey::from_sec1_bytes(eph_pub).map_err(|_| OpenError::Damaged)?;
    let key = derive(&ecdh(&keys.secret, &eph), eph_pub, &keys.public());
    let cipher = Aes256Gcm::new_from_slice(&key).expect("clé");
    let plain = cipher.decrypt(&iv.into(), &bytes[start..]).map_err(|_| OpenError::NotForUs)?;
    if plain.len() < 4 {
        return Err(OpenError::Damaged);
    }
    let n = u32::from_be_bytes(plain[..4].try_into().unwrap()) as usize;
    let header: Header = plain.get(4..4 + n).and_then(|h| serde_json::from_slice(h).ok()).ok_or(OpenError::Damaged)?;
    let mut at = 4 + n;
    let mut files = Vec::new();
    for f in &header.fichiers {
        let body = plain.get(at..at + f.taille).ok_or(OpenError::Damaged)?.to_vec();
        at += f.taille;
        files.push((f.clone(), body));
    }
    Ok(Parcel { header, files })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn header() -> Header {
        Header {
            v: 1,
            personne: "p1".into(),
            jeton: "jeton".into(),
            appli: "Nutrifood".into(),
            titre: "Relevé du 1 au 7 décembre 2026".into(),
            envoye: "2026-12-08T12:00:00".into(),
            du: Some("2026-12-01".into()),
            au: Some("2026-12-07".into()),
            fichiers: vec![
                FileMeta { nom: "releve.pdf".into(), taille: 9, donnees: false },
                FileMeta { nom: "donnees.json".into(), taille: 2, donnees: true },
            ],
        }
    }

    #[test]
    fn round_trip() {
        let k = Keys::generate();
        assert_eq!(k.public().len(), 65);
        let again = Keys::from_b64(&k.secret_b64()).unwrap();
        assert_eq!(again.public(), k.public());
        let sealed = seal(&k.public(), &header(), &[b"%PDF-1.4 ".to_vec(), b"{}".to_vec()]).unwrap();
        let p = open(&k, &sealed).unwrap();
        assert_eq!(p.header, header());
        assert_eq!(p.files[0].1, b"%PDF-1.4 ");
        assert!(p.files[1].0.donnees);
        // Un autre ordinateur ne peut pas l'ouvrir
        assert_eq!(open(&Keys::generate(), &sealed), Err(OpenError::NotForUs));
        assert_eq!(open(&k, b"%PDF"), Err(OpenError::NotCarnet));
        let mut bad = sealed.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert_eq!(open(&k, &bad), Err(OpenError::NotForUs));
    }

    /// Colis fait par le code Kotlin des applis (test Android `CarnetTest`), s'il a été copié ici.
    #[test]
    fn opens_android_parcel() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/testdata");
        let (Ok(key), Ok(bytes)) = (std::fs::read_to_string(dir.join("android.cle")), std::fs::read(dir.join("android.carnet"))) else { return };
        let p = open(&Keys::from_b64(&key).unwrap(), &bytes).expect("colis Android");
        assert_eq!(p.header.appli, "Test");
        assert_eq!(p.files[0].1, "%PDF-1.4 é".as_bytes());
    }
}
