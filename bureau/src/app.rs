//! La fenêtre : les personnes à gauche ; pour chacune, ses courbes, ses documents et le QR code
//! qui relie son téléphone.

use crate::look::{self, pal};
use crate::receive::Shared;
use crate::stats::{self, Chart, ChartKind, Period};
use crate::store::{pairing_uri, Person, Store};
use crate::system;
use chrono::NaiveDate;
use eframe::egui::{self, RichText, Vec2};
use std::sync::{Arc, Mutex};

#[derive(Clone, PartialEq)]
enum Page {
    Home,
    Person(String),
    Journal,
    Settings,
}

/// Période des courbes : glissante, elle finit aujourd'hui (ou plus tôt en reculant).
#[derive(Clone, Copy, PartialEq)]
enum Span {
    Days30,
    Months3,
    Year,
}

impl Span {
    /// Début, fin, et découpage des barres (jours, ou mois pour l'année).
    fn range(self, today: NaiveDate, back: u32) -> (NaiveDate, NaiveDate, Period) {
        use chrono::{Datelike, Days, Months};
        match self {
            Span::Days30 | Span::Months3 => {
                let n = if self == Span::Days30 { 30 } else { 91 };
                let to = today - Days::new((n * back) as u64);
                (to - Days::new(n as u64 - 1), to, Period::Month)
            }
            Span::Year => {
                let month = today.with_day(1).unwrap() - Months::new(12 * back);
                let from = month - Months::new(11);
                (from, month + Months::new(1) - Days::new(1), Period::Year)
            }
        }
    }
}

fn span_title(from: NaiveDate, to: NaiveDate) -> String {
    use chrono::Datelike;
    let d = |x: NaiveDate, year: bool| format!("{} {}{}", x.day(), stats::month_short(x.month()), if year { format!(" {}", x.year()) } else { String::new() });
    format!("du {} au {}", d(from, from.year() != to.year()), d(to, true))
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Charts,
    Documents,
    Link,
}

type Job = Arc<Mutex<Option<Result<(u64, u64), String>>>>;

pub struct CarnetApp {
    shared: Arc<Shared>,
    page: Page,
    tab: Tab,
    span: Span,
    /// Nombre de périodes en arrière (0 : celle qui finit aujourd'hui).
    back: u32,
    adding: Option<String>,
    renaming: Option<String>,
    removing: bool,
    qr: Option<(String, egui::TextureHandle)>,
    update: Arc<Mutex<Option<system::Update>>>,
    installing: Job,
    /// Message après un import fait à la main (fichier déposé ou choisi).
    notice: Option<(bool, String)>,
}

impl CarnetApp {
    pub fn new(cc: &eframe::CreationContext, shared: Arc<Shared>) -> CarnetApp {
        look::install(&cc.egui_ctx);
        *shared.repaint.lock().unwrap() = Some(cc.egui_ctx.clone());
        let update = Arc::new(Mutex::new(None));
        if !shared.config.lock().unwrap().maj_manuelle {
            let (u, ctx) = (update.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || loop {
                if let Some(found) = system::check_update() {
                    *u.lock().unwrap() = Some(found);
                    ctx.request_repaint();
                }
                std::thread::sleep(std::time::Duration::from_secs(24 * 3600));
            });
        }
        let first = shared.config.lock().unwrap().personnes.first().map(|p| p.id.clone());
        CarnetApp {
            shared,
            page: first.map(Page::Person).unwrap_or(Page::Home),
            tab: Tab::Charts,
            span: Span::Days30,
            back: 0,
            adding: None,
            renaming: None,
            removing: false,
            qr: None,
            update,
            installing: Arc::new(Mutex::new(None)),
            notice: None,
        }
    }

    fn store(&self) -> Store {
        self.shared.store.lock().unwrap().clone()
    }

    fn people(&self) -> Vec<Person> {
        self.shared.config.lock().unwrap().personnes.clone()
    }

    fn import_paths(&mut self, paths: Vec<std::path::PathBuf>) {
        for path in paths {
            let r = self.shared.import_file(&path, "par fichier");
            self.notice = Some(match r {
                Ok(f) => {
                    if let Some(p) = self.people().into_iter().find(|p| p.nom == f.person) {
                        self.page = Page::Person(p.id);
                        self.tab = if f.documents.is_empty() { Tab::Charts } else { Tab::Documents };
                    }
                    (true, format!("Rangé dans {} / {}", f.person, f.appli))
                }
                Err(e) => {
                    self.shared.log(false, format!("{} : {e}", path.file_name().and_then(|n| n.to_str()).unwrap_or("fichier")), None);
                    (false, format!("Impossible d'ouvrir ce fichier : {e}"))
                }
            });
        }
    }

    // ------------------------------------------------------------------ menu

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(RichText::new("Carnet").size(21.0).strong());
        });
        let listening = *self.shared.listening.lock().unwrap();
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            look::dot(ui, if listening.is_some() { p.good } else { p.warn }, 4.0);
            ui.label(RichText::new(if listening.is_some() { "Prêt à recevoir" } else { "Wi-Fi indisponible" }).size(12.5).color(p.weak));
        });
        ui.add_space(20.0);
        let mut go = None;
        let item = |ui: &mut egui::Ui, selected: bool, label: &str| {
            let b = egui::Button::new(RichText::new(label).color(if selected { p.accent } else { p.text }))
                .fill(if selected { p.accent_soft } else { egui::Color32::TRANSPARENT })
                .min_size(Vec2::new(ui.available_width(), 34.0))
                .corner_radius(8);
            ui.add(b).clicked()
        };
        let heading = |ui: &mut egui::Ui, t: &str| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(RichText::new(t).size(11.0).color(p.weak).strong());
            });
        };
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.spacing_mut().button_padding = Vec2::new(12.0, 7.0);
            if item(ui, self.page == Page::Home, "Accueil") { go = Some(Page::Home); }
            heading(ui, "PERSONNES");
            for person in self.people() {
                if item(ui, self.page == Page::Person(person.id.clone()), &person.nom) { go = Some(Page::Person(person.id.clone())); }
            }
            if ui.add(egui::Button::new(RichText::new("+ Ajouter une personne").color(p.accent)).fill(egui::Color32::TRANSPARENT).min_size(Vec2::new(ui.available_width(), 34.0))).clicked() {
                self.adding = Some(String::new());
            }
            heading(ui, "ORDINATEUR");
            if item(ui, self.page == Page::Journal, "Journal") { go = Some(Page::Journal); }
            if item(ui, self.page == Page::Settings, "Réglages") { go = Some(Page::Settings); }
        });
        if let Some(g) = go {
            if matches!(g, Page::Person(_)) && !matches!(self.page, Page::Person(_)) { self.tab = Tab::Charts; }
            self.page = g;
            self.notice = None;
            self.renaming = None;
        }
    }

    fn update_banner(&mut self, ui: &mut egui::Ui) {
        let Some(u) = self.update.lock().unwrap().clone() else { return };
        let p = pal(ui);
        egui::Frame::new().fill(p.accent_soft).corner_radius(10).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Version {} disponible", u.version)).strong());
                let state = self.installing.lock().unwrap().clone();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match &state {
                    Some(Ok((done, total))) => {
                        let f = if *total > 0 { *done as f32 / *total as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(f).desired_width(220.0).text(format!("Téléchargement {} %", (f * 100.0) as u32)));
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                    }
                    _ => {
                        if look::primary(ui, "Installer la mise à jour").clicked() {
                            let job = self.installing.clone();
                            let up = u.clone();
                            let ctx = ui.ctx().clone();
                            *job.lock().unwrap() = Some(Ok((0, 0)));
                            std::thread::spawn(move || {
                                let j2 = job.clone();
                                let r = system::install_update(&up, |d, t| { *j2.lock().unwrap() = Some(Ok((d, t))); ctx.request_repaint(); });
                                *job.lock().unwrap() = Some(Err(r.err().map(|e| e.to_string()).unwrap_or_default()));
                                ctx.request_repaint();
                            });
                        }
                    }
                });
            });
            if let Some(Err(e)) = self.installing.lock().unwrap().clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(p.bad, format!("Installation impossible : {e}."));
                    if ui.link("Télécharger depuis la page de la version").clicked() { system::open_url(&u.url); }
                });
            }
        });
        ui.add_space(12.0);
    }

    fn notice(&mut self, ui: &mut egui::Ui) {
        if let Some((ok, text)) = self.notice.clone() {
            let p = pal(ui);
            egui::Frame::new().fill(if ok { p.accent_soft } else { p.track }).corner_radius(10).inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.colored_label(if ok { p.good } else { p.bad }, &text);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Fermer").clicked() { self.notice = None; }
                    });
                });
            });
            ui.add_space(12.0);
        }
    }

    // ------------------------------------------------------------------ pages

    fn home(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        look::title(ui, "Carnet");
        look::subtitle(ui, "Les relevés et les données de santé envoyés par Nutrifood, Moni-vie et Médifiche, rangés par personne.");
        ui.add_space(18.0);
        self.update_banner(ui);
        self.notice(ui);
        let people = self.people();
        look::card(ui, |ui| {
            if people.is_empty() {
                look::card_title(ui, "Pour commencer", None);
                ui.label("1. Ajoutez une personne : un patient, ou un proche (vous-même, un enfant, un parent).");
                ui.label("2. Sur la page de la personne, « Relier son téléphone » affiche un QR code : elle le scanne avec l'appareil photo de son téléphone, et choisit l'appli (Nutrifood, Moni-vie ou Médifiche).");
                ui.label("3. Dans l'appli, « Envoyer à » ce Carnet : le relevé et ses données arrivent ici, chiffrés de bout en bout.");
                ui.add_space(10.0);
                if look::primary(ui, "Ajouter une personne").clicked() { self.adding = Some(String::new()); }
            } else {
                look::card_title(ui, "Comment les envois arrivent", None);
                ui.label("• Par le Wi-Fi, si le téléphone est sur le même réseau que cet ordinateur : ils arrivent tout seuls.");
                ui.label("• Sinon par mail ou messagerie : un fichier « .carnet ». Enregistré dans Téléchargements, il est rangé tout seul ; vous pouvez aussi le glisser dans cette fenêtre.");
                ui.add_space(8.0);
                if ui.button("Ouvrir un fichier .carnet…").clicked()
                    && let Some(files) = rfd::FileDialog::new().add_filter("Envoi Carnet", &["carnet"]).pick_files() {
                    self.import_paths(files);
                }
            }
        });
        ui.add_space(14.0);
        look::card(ui, |ui| {
            look::card_title(ui, "Derniers envois", None);
            let events = self.shared.events.lock().unwrap().clone();
            if events.is_empty() {
                ui.label(RichText::new("Rien reçu depuis l'ouverture de Carnet.").color(p.weak));
            }
            for e in events.iter().take(8) {
                ui.horizontal(|ui| {
                    look::dot(ui, if e.ok { p.good } else { p.bad }, 3.5);
                    ui.label(RichText::new(e.when.format("%d/%m %H:%M").to_string()).color(p.weak));
                    if let Some(id) = &e.person {
                        if ui.link(&e.text).clicked() { self.page = Page::Person(id.clone()); self.tab = Tab::Documents; }
                    } else {
                        ui.label(&e.text);
                    }
                });
            }
        });
    }

    fn person(&mut self, ui: &mut egui::Ui, id: &str) {
        let Some(person) = self.people().into_iter().find(|p| p.id == id) else { self.page = Page::Home; return };
        let p = pal(ui);
        ui.horizontal(|ui| {
            if let Some(name) = self.renaming.as_mut() {
                let r = ui.add(egui::TextEdit::singleline(name).font(egui::FontId::proportional(22.0)).desired_width(320.0));
                let done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if done || look::primary(ui, "Enregistrer").clicked() {
                    let new = name.trim().to_string();
                    self.renaming = None;
                    if !new.is_empty() && new != person.nom { self.rename(&person, &new); }
                }
                if ui.button("Annuler").clicked() { self.renaming = None; }
            } else {
                look::title(ui, &person.nom);
                if ui.small_button("Renommer").clicked() { self.renaming = Some(person.nom.clone()); }
            }
        });
        let store = self.store();
        let apps = store.apps(&person);
        look::subtitle(ui, &if apps.is_empty() { "Rien reçu pour l'instant.".to_string() } else { format!("Reçu de : {}", apps.join(", ")) });
        ui.add_space(14.0);
        self.update_banner(ui);
        self.notice(ui);
        let mut tab = self.tab;
        look::segmented(ui, &mut tab, &[(Tab::Charts, "Courbes"), (Tab::Documents, "Documents"), (Tab::Link, "Relier son téléphone")]);
        self.tab = tab;
        ui.add_space(14.0);
        match self.tab {
            Tab::Charts => self.charts(ui, &store, &person, &apps),
            Tab::Documents => self.documents(ui, &store, &person, &apps),
            Tab::Link => self.link(ui, &store, &person),
        }
        let _ = p;
    }

    fn rename(&mut self, person: &Person, new: &str) {
        let store = self.store();
        let mut cfg = self.shared.config.lock().unwrap();
        let folder = cfg.free_folder(new, Some(&person.id));
        if let Err(e) = store.rename(&person.dossier, &folder) {
            drop(cfg);
            self.notice = Some((false, format!("Dossier non renommé : {e}")));
            return;
        }
        if let Some(p) = cfg.personnes.iter_mut().find(|p| p.id == person.id) {
            p.nom = new.to_string();
            p.dossier = folder;
        }
        drop(cfg);
        self.shared.save_config();
        self.qr = None;
    }

    fn charts(&mut self, ui: &mut egui::Ui, store: &Store, person: &Person, apps: &[String]) {
        let p = pal(ui);
        let today = chrono::Local::now().date_naive();
        let all: Vec<(String, crate::store::Data)> = apps.iter().map(|a| (a.clone(), store.data(person, a))).filter(|(_, d)| d.series.iter().any(|s| !s.points.is_empty())).collect();
        if all.is_empty() {
            look::card(ui, |ui| {
                look::card_title(ui, "Pas encore de courbes", None);
                ui.label("Les courbes apparaissent dès le premier envoi depuis Nutrifood, Moni-vie ou Médifiche : calories, poids, tension, sommeil, mesures…");
                ui.label(RichText::new("Le téléphone doit d'abord être relié : onglet « Relier son téléphone ».").color(p.weak));
            });
            return;
        }
        // Période glissante (30 jours, 3 mois, 1 an) qui finit aujourd'hui ; les flèches reculent d'autant
        ui.horizontal(|ui| {
            let mut span = self.span;
            look::segmented(ui, &mut span, &[(Span::Days30, "30 jours"), (Span::Months3, "3 mois"), (Span::Year, "1 an")]);
            if span != self.span { self.span = span; self.back = 0; }
            ui.add_space(12.0);
            if ui.button("‹").clicked() { self.back += 1; }
            let (from, to, _) = self.span.range(today, self.back);
            ui.label(RichText::new(span_title(from, to)).strong());
            if ui.add_enabled(self.back > 0, egui::Button::new("›")).clicked() { self.back -= 1; }
            if self.back > 0 && ui.link("Aujourd'hui").clicked() { self.back = 0; }
        });
        ui.add_space(12.0);
        let (from, to, period) = self.span.range(today, self.back);
        let width = ui.available_width();
        let columns = if width > 900.0 { 2 } else { 1 };
        for (app, data) in all {
            ui.label(RichText::new(app.to_uppercase()).size(11.5).color(p.weak).strong());
            ui.add_space(6.0);
            let charts: Vec<Chart> = data
                .series
                .iter()
                .filter(|s| !s.points.is_empty())
                .enumerate()
                .map(|(i, s)| {
                    let value = |d: NaiveDate| s.points.get(&d.to_string()).copied();
                    let bars = stats::day_bars(period, from, to, today, value, &s.unite, s.decimales);
                    let kind = if s.dessin == "courbe" { ChartKind::Line } else { ChartKind::Bars };
                    let c = Chart::series(s.nom.clone(), bars, kind, (i % 8) as u8, &s.unite, s.decimales);
                    match s.objectif { Some(g) => c.with_goal(g), None => c }
                })
                .collect();
            for row in charts.chunks(columns) {
                ui.columns(columns, |cols| {
                    for (c, col) in row.iter().zip(cols.iter_mut()) {
                        look::card(col, |ui| {
                            let present: Vec<f64> = c.bars.iter().filter(|b| !b.empty).map(|b| b.value).collect();
                            let sub = if present.is_empty() { "rien sur cette période".to_string() } else {
                                let avg = present.iter().sum::<f64>() / present.len() as f64;
                                format!("moyenne {} {}", stats::num(avg, c.decimals), c.unit)
                            };
                            look::card_title(ui, &c.title, Some(&sub));
                            look::chart(ui, c, c.kind, 170.0);
                        });
                    }
                });
                ui.add_space(10.0);
            }
            ui.add_space(8.0);
        }
    }

    fn documents(&mut self, ui: &mut egui::Ui, store: &Store, person: &Person, apps: &[String]) {
        let p = pal(ui);
        ui.horizontal(|ui| {
            if ui.button("Ouvrir le dossier").clicked() {
                let dir = store.person_dir(person);
                let _ = std::fs::create_dir_all(&dir);
                system::open_path(&dir);
            }
            ui.label(RichText::new(short_path(&store.person_dir(person))).color(p.weak).size(12.0));
        });
        ui.add_space(10.0);
        let mut any = false;
        for app in apps {
            let docs = store.documents(person, app);
            if docs.is_empty() { continue; }
            any = true;
            look::card(ui, |ui| {
                look::card_title(ui, app, Some(&format!("{} document{}", docs.len(), if docs.len() > 1 { "s" } else { "" })));
                for d in docs {
                    ui.horizontal(|ui| {
                        let date = NaiveDate::parse_from_str(&d.date, "%Y-%m-%d").ok().map(|x| format!("{} {} {}", x.format("%d"), stats::month_short(chrono::Datelike::month(&x)), chrono::Datelike::year(&x))).unwrap_or_default();
                        ui.add_sized([96.0, 18.0], egui::Label::new(RichText::new(date).color(p.weak)));
                        let name = d.name.get(11..).unwrap_or(&d.name).to_string();
                        if ui.link(name).clicked() { system::open_path(&d.path); }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Montrer").on_hover_text("Montrer le fichier dans son dossier").clicked() { system::reveal(&d.path); }
                        });
                    });
                }
            });
            ui.add_space(10.0);
        }
        if !any {
            look::card(ui, |ui| {
                look::card_title(ui, "Aucun document", None);
                ui.label("Les relevés PDF envoyés par le téléphone de cette personne seront rangés ici, par appli et par date.");
            });
        }
    }

    fn qr_texture(&mut self, ctx: &egui::Context, uri: &str) -> egui::TextureHandle {
        if let Some((u, t)) = &self.qr && u == uri { return t.clone(); }
        let code = qrcode::QrCode::new(uri.as_bytes()).expect("QR");
        let w = code.width();
        let border = 3;
        let size = w + 2 * border;
        let mut pixels = vec![egui::Color32::WHITE; size * size];
        for y in 0..w {
            for x in 0..w {
                if code[(x, y)] == qrcode::Color::Dark { pixels[(y + border) * size + x + border] = egui::Color32::from_rgb(0x1d, 0x22, 0x28); }
            }
        }
        let tex = ctx.load_texture("qr", egui::ColorImage::new([size, size], pixels), egui::TextureOptions::NEAREST);
        self.qr = Some((uri.to_string(), tex.clone()));
        tex
    }

    fn link(&mut self, ui: &mut egui::Ui, store: &Store, person: &Person) {
        let p = pal(ui);
        let ip = system::local_ip();
        let uri = {
            let cfg = self.shared.config.lock().unwrap();
            pairing_uri(&cfg, person, ip.as_deref())
        };
        let tex = self.qr_texture(ui.ctx(), &uri);
        look::card(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.add(egui::Image::new(&tex).fit_to_exact_size(Vec2::splat(240.0)));
                ui.add_space(18.0);
                ui.vertical(|ui| {
                    look::card_title(ui, &format!("Relier le téléphone de {}", person.nom), None);
                    ui.label("1. Avec l'appareil photo du téléphone, scannez ce QR code.");
                    ui.label("2. Le téléphone propose d'ouvrir le lien : choisissez Nutrifood, Moni-vie ou Médifiche.");
                    ui.label("3. L'appli confirme le lien et propose de relier aussi les autres applis installées.");
                    ui.label("4. Ensuite, dans l'appli : « Envoyer à » ce Carnet.");
                    ui.add_space(8.0);
                    ui.label(RichText::new("Le téléphone n'a pas d'appli qui lit les QR codes ? Toute appli « Scanner QR » propose d'ouvrir le lien avec Nutrifood, Moni-vie ou Médifiche.").color(p.weak).size(12.5));
                    ui.add_space(6.0);
                    ui.label(RichText::new(match &ip {
                        Some(ip) => format!("Sur le même Wi-Fi, les envois arrivent directement ({ip}). Ailleurs, ils passent par un fichier chiffré envoyé par mail ou messagerie."),
                        None => "Cet ordinateur n'est sur aucun réseau : les envois passeront par un fichier chiffré envoyé par mail ou messagerie.".into(),
                    }).color(p.weak).size(12.5));
                });
            });
        });
        ui.add_space(10.0);
        look::card(ui, |ui| {
            look::card_title(ui, "Téléphone perdu ou changé ?", None);
            ui.label("« Délier » invalide l'ancien QR code : les téléphones déjà reliés ne peuvent plus rien envoyer à cette personne. Il faut ensuite scanner le nouveau code.");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Délier les téléphones").clicked() {
                    if let Some(x) = self.shared.config.lock().unwrap().personnes.iter_mut().find(|x| x.id == person.id) { x.jeton = crate::store::token(); }
                    self.shared.save_config();
                    self.shared.log(true, format!("{} : nouveau QR code, les anciens téléphones sont déliés", person.nom), Some(person.id.clone()));
                    self.qr = None;
                }
                if !self.removing {
                    if ui.button(RichText::new("Retirer cette personne").color(p.bad)).clicked() { self.removing = true; }
                } else {
                    ui.label(format!("Retirer {} de Carnet ? Ses fichiers restent dans {}.", person.nom, short_path(&store.person_dir(person))));
                    if ui.button(RichText::new("Retirer").color(p.bad)).clicked() {
                        self.shared.config.lock().unwrap().personnes.retain(|x| x.id != person.id);
                        self.shared.save_config();
                        self.shared.log(true, format!("{} retiré de Carnet (fichiers gardés)", person.nom), None);
                        self.removing = false;
                        self.page = Page::Home;
                    }
                    if ui.button("Annuler").clicked() { self.removing = false; }
                }
            });
        });
    }

    fn journal(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        look::title(ui, "Journal");
        look::subtitle(ui, "Ce qui est arrivé depuis l'ouverture de Carnet (tout l'historique est dans journal.txt, dans le dossier Carnet).");
        ui.add_space(14.0);
        look::card(ui, |ui| {
            let events = self.shared.events.lock().unwrap().clone();
            if events.is_empty() { ui.label(RichText::new("Rien pour l'instant.").color(p.weak)); }
            for e in events {
                ui.horizontal_wrapped(|ui| {
                    look::dot(ui, if e.ok { p.good } else { p.bad }, 3.5);
                    ui.label(RichText::new(e.when.format("%d/%m %H:%M").to_string()).color(p.weak));
                    ui.label(e.text);
                });
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        look::title(ui, "Réglages");
        ui.add_space(14.0);
        let mut cfg = self.shared.config.lock().unwrap().clone();
        let before = (cfg.nom.clone(), cfg.telechargements, cfg.maj_manuelle);
        look::card(ui, |ui| {
            look::card_title(ui, "Nom affiché sur les téléphones", Some("le nom de l'ordinateur, du cabinet ou de la maison"));
            ui.add(egui::TextEdit::singleline(&mut cfg.nom).desired_width(320.0));
            ui.label(RichText::new("Les téléphones déjà reliés gardent l'ancien nom jusqu'à ce qu'ils scannent de nouveau le QR code.").color(p.weak).size(12.5));
        });
        ui.add_space(10.0);
        look::card(ui, |ui| {
            look::card_title(ui, "Dossier Carnet", None);
            let root = self.store().root;
            ui.horizontal(|ui| {
                ui.label(short_path(&root));
                if ui.button("Ouvrir").clicked() { let _ = std::fs::create_dir_all(&root); system::open_path(&root); }
                if ui.button("Changer…").clicked()
                    && let Some(dir) = rfd::FileDialog::new().set_directory(&root).pick_folder() {
                    cfg.dossier = Some(dir.clone());
                    *self.shared.store.lock().unwrap() = Store::new(dir);
                }
            });
            ui.label(RichText::new("Changer de dossier ne déplace pas ce qui est déjà rangé : déplacez les dossiers des personnes vous-même si besoin.").color(p.weak).size(12.5));
            ui.add_space(6.0);
            ui.checkbox(&mut cfg.telechargements, "Ranger tout seul les envois « .carnet » arrivés dans Téléchargements (puis les y retirer)");
        });
        ui.add_space(10.0);
        look::card(ui, |ui| {
            look::card_title(ui, "Sécurité", None);
            ui.label("Les envois sont chiffrés sur le téléphone pour cet ordinateur seulement : personne d'autre ne peut les lire en chemin, ni par le Wi-Fi, ni par mail.");
            ui.label("Une fois rangés, les documents sont des fichiers ordinaires : protégez cet ordinateur par un mot de passe et le chiffrement du disque (FileVault sur Mac, BitLocker sous Windows).");
        });
        ui.add_space(10.0);
        look::card(ui, |ui| {
            look::card_title(ui, "Mises à jour", Some(&format!("version {}", env!("CARGO_PKG_VERSION"))));
            let mut auto = !cfg.maj_manuelle;
            ui.checkbox(&mut auto, "Chercher les mises à jour (au lancement, puis chaque jour)");
            cfg.maj_manuelle = !auto;
            if ui.button("Chercher maintenant").clicked() {
                let (u, ctx) = (self.update.clone(), ui.ctx().clone());
                std::thread::spawn(move || { *u.lock().unwrap() = system::check_update(); ctx.request_repaint(); });
            }
            if ui.link("Page du projet").clicked() { system::open_url(&format!("https://github.com/{}", system::REPO)); }
        });
        if (cfg.nom.clone(), cfg.telechargements, cfg.maj_manuelle) != before || cfg.dossier != self.shared.config.lock().unwrap().dossier {
            *self.shared.config.lock().unwrap() = cfg;
            self.shared.save_config();
            self.qr = None;
        }
    }

    fn add_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut name) = self.adding.clone() else { return };
        let mut close = false;
        let mut create = false;
        egui::Modal::new(egui::Id::unique("ajout")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new("Ajouter une personne").size(18.0).strong());
            ui.add_space(6.0);
            ui.label("Un patient ou un proche. Son prénom suffit : c'est aussi le nom de son dossier.");
            ui.add_space(8.0);
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text("Prénom ou nom").desired_width(f32::INFINITY));
            r.request_focus();
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { create = true; }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if look::primary(ui, "Ajouter").clicked() { create = true; }
                if ui.button("Annuler").clicked() { close = true; }
            });
        });
        if create && !name.trim().is_empty() {
            let today = chrono::Local::now().date_naive();
            let person = self.shared.config.lock().unwrap().add_person(&name, today);
            self.shared.save_config();
            let _ = std::fs::create_dir_all(self.store().person_dir(&person));
            self.page = Page::Person(person.id);
            self.tab = Tab::Link;
            self.adding = None;
        } else if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.adding = None;
        } else {
            self.adding = Some(name);
        }
    }
}

impl CarnetApp {
    /// Version de développement : CARNET_CAPTURE=fichier.png fait une capture de la fenêtre puis quitte ;
    /// CARNET_PERSONNE=n et CARNET_ONGLET=courbes|documents|lier choisissent ce qui est affiché.
    fn capture(&mut self, ctx: &egui::Context) {
        let Some(out) = std::env::var_os("CARNET_CAPTURE") else { return };
        let frame = ctx.cumulative_frame_nr();
        if frame == 1 {
            if let Some(n) = std::env::var("CARNET_PERSONNE").ok().and_then(|v| v.parse::<usize>().ok())
                && let Some(p) = self.people().get(n) { self.page = Page::Person(p.id.clone()); }
            if let Ok(t) = std::env::var("CARNET_ONGLET") {
                self.tab = match t.as_str() { "documents" => Tab::Documents, "lier" => Tab::Link, _ => Tab::Charts };
                if t == "journal" { self.page = Page::Journal; }
                if t == "reglages" { self.page = Page::Settings; }
                if t == "accueil" { self.page = Page::Home; }
            }
        }
        if frame == 12 {
            let out = std::path::PathBuf::from(out);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                let [w, h] = img.resolution();
                let raw: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                let _ = image::save_buffer(&out, &raw, w as u32, h as u32, image::ExtendedColorType::Rgba8);
                std::process::exit(0);
            })));
        }
        ctx.request_repaint();
    }
}

impl eframe::App for CarnetApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if cfg!(debug_assertions) { self.capture(ctx); }
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() { self.import_paths(dropped); }
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = pal(ui);
        let menu = if ui.available_width() < 900.0 { 170.0 } else { 220.0 };
        egui::Panel::left("menu")
            .exact_size(menu)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.sidebar).inner_margin(egui::Margin { left: 12, right: 12, top: 0, bottom: 12 }))
            .show(ui, |ui| egui::ScrollArea::vertical().show(ui, |ui| self.sidebar(ui)));
        egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(p.bg)).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                let avail = ui.available_width();
                let width = (avail - 56.0).clamp(200.0, 1240.0);
                let left = ((avail - width) / 2.0).max(0.0);
                ui.add_space(28.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(left);
                    ui.allocate_ui_with_layout(Vec2::new(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(width);
                        match self.page.clone() {
                            Page::Home => self.home(ui),
                            Page::Person(id) => self.person(ui, &id),
                            Page::Journal => self.journal(ui),
                            Page::Settings => self.settings(ui),
                        }
                    });
                });
                ui.add_space(32.0);
            });
        });
        // Fichier glissé au-dessus de la fenêtre : on montre qu'il sera reçu
        if ui.ctx().input(|i| !i.raw.hovered_files.is_empty()) {
            let rect = ui.ctx().content_rect();
            let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("depot")));
            painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(140));
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Déposez l'envoi .carnet pour le ranger", egui::FontId::proportional(22.0), egui::Color32::WHITE);
        }
        let ctx = ui.ctx().clone();
        self.add_dialog(&ctx);
    }
}

/// Chemin affiché : « ~/Documents/Carnet/Max » plutôt que le chemin complet.
fn short_path(path: &std::path::Path) -> String {
    match directories::BaseDirs::new().and_then(|b| path.strip_prefix(b.home_dir()).ok().map(std::path::Path::to_path_buf)) {
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => path.display().to_string(),
    }
}
