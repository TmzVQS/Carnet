//! Carnet, appli de bureau (Mac, Windows, Linux).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use carnet::receive::{self, Shared};
use carnet::store::{Config, Store};
use carnet::system;

fn default_root() -> std::path::PathBuf {
    directories::UserDirs::new()
        .and_then(|d| d.document_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf()).unwrap_or_default())
        .join("Carnet")
}

fn main() -> eframe::Result {
    system::clean_after_update();
    // Variable de test : dossier de réglages séparé (captures d'écran, essais)
    let conf_dir = std::env::var_os("CARNET_REGLAGES").map(std::path::PathBuf::from)
        .or_else(|| directories::ProjectDirs::from("app", "carnet", "Carnet").map(|d| d.config_dir().to_path_buf()))
        .unwrap_or_else(|| default_root().join(".reglages"));
    let file = conf_dir.join("carnet.json");
    let cfg = Config::load_or_create(&file, &system::computer_name()).expect("réglages");
    // Version de développement : CARNET_LIEN=n affiche le lien du QR code de la n-ième personne (essais sur émulateur)
    if cfg!(debug_assertions) && let Some(n) = std::env::var("CARNET_LIEN").ok().and_then(|v| v.parse::<usize>().ok()) {
        if let Some(p) = cfg.personnes.get(n) { println!("{}", carnet::store::pairing_uri(&cfg, p, Some("10.0.2.2"))); }
        return Ok(());
    }
    let root = cfg.dossier.clone().unwrap_or_else(default_root);
    let shared = Shared::new(cfg, file, Store::new(root));
    if receive::listen(shared.clone()).is_none() {
        shared.log(false, "Aucun port libre : la réception par le Wi-Fi est coupée (les fichiers .carnet restent possibles)", None);
    }
    receive::watch_downloads(shared.clone());
    // Fichiers .carnet ouverts avec Carnet (double-clic, « Ouvrir avec ») : rangés tout de suite
    for arg in std::env::args_os().skip(1) {
        let path = std::path::PathBuf::from(arg);
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("carnet")) && let Err(e) = shared.import_file(&path, "par fichier") {
            shared.log(false, format!("{} : {e}", path.display()), None);
        }
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Carnet")
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([640.0, 480.0])
            .with_drag_and_drop(true)
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")).unwrap_or_default()),
        ..Default::default()
    };
    eframe::run_native("Carnet", options, Box::new(move |cc| Ok(Box::new(carnet::app::CarnetApp::new(cc, shared)))))
}
