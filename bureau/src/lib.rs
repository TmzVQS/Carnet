//! Carnet : reçoit, chiffrés, les relevés et les données de santé envoyés par les applis du téléphone
//! (Nutrifood, Moni-vie, Médifiche) et les range par personne.

pub mod app;
pub mod crypto;
pub mod look;
pub mod receive;
pub mod stats;
pub mod store;
pub mod system;
