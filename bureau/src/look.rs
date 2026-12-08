//! Apparence : thème sobre (clair ou sombre selon le système) et éléments réutilisables
//! (cartes, chiffres clés, graphiques, lignes avec part).

use crate::stats::{Chart, ChartKind, Kpi, Row, Section};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
    pub track: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: Color32::from_rgb(0x15, 0x17, 0x1b),
            sidebar: Color32::from_rgb(0x1b, 0x1e, 0x23),
            card: Color32::from_rgb(0x1f, 0x22, 0x28),
            border: Color32::from_rgb(0x2d, 0x31, 0x39),
            text: Color32::from_rgb(0xe8, 0xea, 0xed),
            weak: Color32::from_rgb(0x9a, 0xa0, 0xa8),
            accent: Color32::from_rgb(0x6a, 0x9b, 0xf4),
            accent_soft: Color32::from_rgba_unmultiplied(0x6a, 0x9b, 0xf4, 40),
            good: Color32::from_rgb(0x4c, 0xc2, 0x7d),
            warn: Color32::from_rgb(0xe8, 0xb3, 0x3c),
            bad: Color32::from_rgb(0xef, 0x6b, 0x6b),
            track: Color32::from_rgb(0x2a, 0x2e, 0x35),
        }
    } else {
        Palette {
            bg: Color32::from_rgb(0xf6, 0xf7, 0xf9),
            sidebar: Color32::from_rgb(0xee, 0xf0, 0xf3),
            card: Color32::WHITE,
            border: Color32::from_rgb(0xe3, 0xe6, 0xeb),
            text: Color32::from_rgb(0x1d, 0x22, 0x28),
            weak: Color32::from_rgb(0x66, 0x6f, 0x7b),
            accent: Color32::from_rgb(0x2f, 0x6f, 0xd6),
            accent_soft: Color32::from_rgba_unmultiplied(0x2f, 0x6f, 0xd6, 28),
            good: Color32::from_rgb(0x23, 0x8f, 0x55),
            warn: Color32::from_rgb(0xb7, 0x80, 0x0f),
            bad: Color32::from_rgb(0xc9, 0x3c, 0x3c),
            track: Color32::from_rgb(0xea, 0xed, 0xf1),
        }
    }
}

pub fn pal(ui: &egui::Ui) -> Palette {
    palette(ui.visuals().dark_mode)
}

/// Thème : suit le mode clair/sombre du système, coins arrondis, espacements généreux.
pub fn install(ctx: &egui::Context) {
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::System);
    for dark in [false, true] {
        let p = palette(dark);
        let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
        ctx.style_mut_of(theme, |s| {
            let v = &mut s.visuals;
            v.panel_fill = p.bg;
            v.window_fill = p.card;
            v.extreme_bg_color = p.track;
            v.faint_bg_color = p.track;
            v.override_text_color = Some(p.text);
            v.hyperlink_color = p.accent;
            v.selection.bg_fill = p.accent_soft;
            v.selection.stroke = Stroke::new(1.0, p.accent);
            v.window_corner_radius = CornerRadius::same(12);
            v.window_stroke = Stroke::new(1.0, p.border);
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
                w.corner_radius = CornerRadius::same(8);
            }
            v.widgets.inactive.weak_bg_fill = p.track;
            v.widgets.inactive.bg_fill = p.track;
            v.widgets.inactive.bg_stroke = Stroke::NONE;
            v.widgets.hovered.weak_bg_fill = p.accent_soft;
            v.widgets.hovered.bg_fill = p.accent_soft;
            v.widgets.hovered.bg_stroke = Stroke::NONE;
            v.widgets.active.weak_bg_fill = p.accent_soft;
            v.widgets.active.bg_stroke = Stroke::NONE;
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
            s.spacing.item_spacing = Vec2::new(10.0, 8.0);
            s.spacing.button_padding = Vec2::new(14.0, 7.0);
            s.spacing.interact_size.y = 30.0;
            use egui::TextStyle::*;
            s.text_styles = [
                (Heading, FontId::proportional(24.0)),
                (Body, FontId::proportional(14.5)),
                (Button, FontId::proportional(14.5)),
                (Small, FontId::proportional(12.0)),
                (Monospace, FontId::monospace(13.0)),
            ]
            .into();
        });
    }
}

/// Une carte : fond, bord fin, coins arrondis.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(26.0).strong());
}

pub fn subtitle(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(pal(ui).weak));
}

pub fn card_title(ui: &mut egui::Ui, text: &str, sub: Option<&str>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(text).size(16.0).strong());
        if let Some(s) = sub {
            ui.label(RichText::new(s).size(12.5).color(pal(ui).weak));
        }
    });
    ui.add_space(4.0);
}

pub fn dot(ui: &mut egui::Ui, color: Color32, radius: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radius * 2.0 + 4.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

/// Bouton principal (plein, couleur d'accent).
pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let p = pal(ui);
    ui.add(egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(p.accent).corner_radius(8))
}

/// Choix exclusif en pastilles (Jour / Semaine / Mois / Année).
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, &str)]) {
    let p = pal(ui);
    egui::Frame::new().fill(p.track).corner_radius(9).inner_margin(Margin::same(3)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            for (v, label) in options {
                let selected = *value == *v;
                let b = egui::Button::new(RichText::new(*label).color(if selected { p.text } else { p.weak }))
                    .fill(if selected { p.card } else { Color32::TRANSPARENT })
                    .stroke(if selected { Stroke::new(1.0, p.border) } else { Stroke::NONE })
                    .corner_radius(7);
                if ui.add(b).clicked() {
                    *value = *v;
                }
            }
        });
    });
}

/// Choix du dessin d'un graphique (petites pastilles).
pub fn kind_picker(ui: &mut egui::Ui, value: &mut ChartKind, options: &[ChartKind]) {
    let p = pal(ui);
    egui::Frame::new().fill(p.track).corner_radius(7).inner_margin(Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        ui.spacing_mut().button_padding = Vec2::new(7.0, 2.0);
        ui.horizontal(|ui| {
            for k in options {
                let selected = *value == *k;
                let b = egui::Button::new(RichText::new(k.label()).size(12.0).color(if selected { p.text } else { p.weak }))
                    .fill(if selected { p.card } else { Color32::TRANSPARENT })
                    .stroke(if selected { Stroke::new(1.0, p.border) } else { Stroke::NONE })
                    .corner_radius(6);
                if ui.add(b).on_hover_text(format!("Afficher en {}", k.label().to_lowercase())).clicked() {
                    *value = *k;
                }
            }
        });
    });
}

/// Chiffres clés en grille (2 à 4 par ligne selon la largeur).
pub fn kpis(ui: &mut egui::Ui, list: &[Kpi], previous: &str) {
    if list.is_empty() {
        return;
    }
    let p = pal(ui);
    let cols = if ui.available_width() > 760.0 { list.len().min(4) } else { list.len().min(2) };
    let gap = 12.0;
    let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    for chunk in list.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for k in chunk {
                ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    card(ui, |ui| {
                        ui.label(RichText::new(&k.label).size(12.5).color(p.weak));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.label(RichText::new(&k.value).size(26.0).strong());
                            if !k.unit.is_empty() {
                                ui.label(RichText::new(&k.unit).color(p.weak));
                            }
                        });
                        match k.delta {
                            Some(d) => {
                                let pct = (d * 100.0).round() as i64;
                                let good = match k.better { 1 => d > 0.0, -1 => d < 0.0, _ => true };
                                let color = if pct == 0 || k.better == 0 { p.weak } else if good { p.good } else { p.bad };
                                let text = if pct == 0 {
                                    format!("stable vs {previous}")
                                } else if d >= 1.0 {
                                    // Au-delà du double : « ×3,5 » se lit mieux que « +250 % »
                                    format!("×{} vs {previous}", crate::stats::times(1.0 + d))
                                } else {
                                    format!("{}{} % vs {previous}", if pct > 0 { "+" } else { "−" }, pct.abs())
                                };
                                ui.label(RichText::new(text).size(12.0).color(color));
                            }
                            None => {
                                ui.label(RichText::new(" ").size(12.0));
                            }
                        }
                    });
                });
            }
        });
        ui.add_space(gap);
    }
}

/// Couleurs des séries : palette validée pour les daltonismes (ordre fixe, jamais recyclé).
/// Les mêmes valeurs sont dans l'appli Android (Charts.kt).
const SERIES_LIGHT: [u32; 8] = [0x257de0, 0xf47230, 0x00b894, 0xf2a600, 0xee7fac, 0x008a17, 0x6a4ce2, 0xec4647];
const SERIES_DARK: [u32; 8] = [0x338ced, 0xe76624, 0x00a888, 0xd28e05, 0xe24d8b, 0x0aac23, 0x9887ef, 0xeb6263];

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Couleur de la série `i` (0..7) dans le thème courant.
pub fn series(ui: &egui::Ui, i: u8) -> Color32 {
    let t = if ui.visuals().dark_mode { &SERIES_DARK } else { &SERIES_LIGHT };
    hex(t[i as usize % 8])
}

/// Gris de la part « Autres ».
fn other_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(0x5b, 0x61, 0x6b) } else { Color32::from_rgb(0xb4, 0xba, 0xc3) }
}

/// Pas de graduation « rond » proche de `raw`.
pub fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    let nice = if f <= 1.0 { 1.0 } else if f <= 2.0 { 2.0 } else if f <= 2.5 { 2.5 } else if f <= 5.0 { 5.0 } else { 10.0 };
    nice * mag
}

/// Une part de camembert.
pub struct Slice {
    pub label: String,
    pub value: f64,
    pub tooltip: String,
    pub color: Color32,
}

/// Au plus 7 parts en couleur ; le reste est regroupé dans « Autres » (gris).
pub fn slices(ui: &egui::Ui, items: Vec<(String, f64, String)>, other: f64, unit_fmt: impl Fn(f64) -> String) -> Vec<Slice> {
    let total: f64 = items.iter().map(|x| x.1).sum::<f64>() + other.max(0.0);
    let mut out = Vec::new();
    let mut rest = other.max(0.0);
    let mut k = 0u8;
    for (label, value, tooltip) in items {
        if value <= 0.0 {
            continue;
        }
        if label == "Autres" || k >= 7 {
            rest += value;
            continue;
        }
        out.push(Slice { label, value, tooltip, color: series(ui, k) });
        k += 1;
    }
    if rest > 0.0 && total > 0.0 {
        out.push(Slice { label: "Autres".into(), value: rest, tooltip: format!("Autres : {} ({} %)", unit_fmt(rest), (rest / total * 100.0).round()), color: other_color(ui) });
    }
    out
}

/// Anneau (camembert évidé) ; renvoie la part survolée.
pub fn donut(ui: &mut egui::Ui, parts: &[Slice], diameter: f32, center_text: Option<(&str, &str)>) -> Option<usize> {
    let p = pal(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    let painter = ui.painter_at(rect.expand(4.0));
    let c = rect.center();
    let r_out = diameter / 2.0 - 3.0;
    let r_in = r_out * 0.62;
    let total: f64 = parts.iter().map(|s| s.value).sum();
    if total <= 0.0 {
        painter.circle_stroke(c, (r_out + r_in) / 2.0, Stroke::new(r_out - r_in, p.track));
        return None;
    }
    // Part survolée : angle du pointeur (0 = en haut, sens des aiguilles d'une montre)
    let hover = resp.hover_pos().and_then(|h| {
        let v = h - c;
        let d = v.length();
        if d < r_in - 2.0 || d > r_out + 4.0 {
            return None;
        }
        let mut a = v.x.atan2(-v.y);
        if a < 0.0 {
            a += std::f32::consts::TAU;
        }
        let mut acc = 0.0f32;
        parts.iter().position(|s| {
            acc += (s.value / total) as f32 * std::f32::consts::TAU;
            a <= acc
        })
    });
    let gap = if parts.len() > 1 { 2.0 / r_out } else { 0.0 };
    let mut start = 0.0f32;
    for (i, s) in parts.iter().enumerate() {
        let sweep = (s.value / total) as f32 * std::f32::consts::TAU;
        let (a0, a1) = (start + gap / 2.0, start + sweep - gap / 2.0);
        start += sweep;
        if a1 <= a0 {
            continue;
        }
        let grow = if hover == Some(i) { 3.0 } else { 0.0 };
        let color = if hover.is_none() || hover == Some(i) { s.color } else { s.color.gamma_multiply(0.55) };
        // Un arc épais d'un seul tenant (pas de coutures entre morceaux)
        let steps = ((a1 - a0) / 0.03).ceil().max(2.0) as usize;
        let mid = (r_in + r_out + grow) / 2.0;
        let pts: Vec<Pos2> = (0..=steps).map(|k| { let a = a0 + (a1 - a0) * k as f32 / steps as f32; Pos2::new(c.x + mid * a.sin(), c.y - mid * a.cos()) }).collect();
        painter.add(egui::Shape::line(pts, Stroke::new(r_out + grow - r_in, color)));
    }
    if let Some((big, small)) = center_text {
        painter.text(c - Vec2::new(0.0, 7.0), egui::Align2::CENTER_CENTER, big, FontId::proportional((diameter / 9.0).clamp(13.0, 20.0)), p.text);
        painter.text(c + Vec2::new(0.0, 11.0), egui::Align2::CENTER_CENTER, small, FontId::proportional(11.0), p.weak);
    }
    if let Some(i) = hover {
        resp.on_hover_ui_at_pointer(|ui| {
            ui.label(&parts[i].tooltip);
        });
    }
    hover
}

/// Petit carré de couleur (légende).
fn swatch(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, color);
}

/// Graphique dessiné selon `kind` (barres, ligne, courbe, aire ou camembert), avec survol.
/// Renvoie l'indice de la barre cliquée.
pub fn chart(ui: &mut egui::Ui, c: &Chart, kind: ChartKind, height: f32) -> Option<usize> {
    let p = pal(ui);
    let fmt = |v: f64| {
        let n = crate::stats::num(v, c.decimals);
        match c.unit.as_str() {
            "" => n,
            "s" => crate::stats::num(v / 60.0, 0) + " min",
            u => format!("{n} {u}"),
        }
    };
    if kind == ChartKind::Pie {
        let parts = slices(ui, c.bars.iter().map(|b| (b.label.clone(), b.value, b.tooltip.clone())).collect(), 0.0, fmt);
        let total: f64 = parts.iter().map(|s| s.value).sum();
        // Même hauteur qu'un graphique en barres (rangées de cartes égales)
        let full = Vec2::new(ui.available_width(), height);
        ui.allocate_ui_with_layout(full, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_size(full);
            let d = (height - 10.0).min(ui.available_width() * 0.45);
            let center = fmt(total);
            donut(ui, &parts, d, Some((&center, "au total")));
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.add_space(((height - parts.len() as f32 * 24.0) / 2.0).max(0.0));
                for s in &parts {
                    ui.horizontal(|ui| {
                        swatch(ui, s.color);
                        ui.label(&s.label);
                        ui.label(RichText::new(format!("{} %", (s.value / total.max(1e-9) * 100.0).round())).color(p.weak));
                    })
                    .response
                    .on_hover_text(&s.tooltip);
                }
            });
        });
        return None;
    }

    let color = series(ui, c.color);
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let painter = ui.painter_at(rect.expand(2.0));
    let n = c.bars.len().max(1);
    let gutter = 44.0;
    let plot = Rect::from_min_max(rect.min + Vec2::new(gutter, 8.0), rect.max - Vec2::new(0.0, 22.0));
    let present: Vec<f64> = c.bars.iter().filter(|b| !b.empty).map(|b| b.value).collect();
    let trend = matches!(kind, ChartKind::Line | ChartKind::Curve) && c.goal.is_none();
    let (lo, hi) = if trend && !present.is_empty() {
        let mn = present.iter().cloned().fold(f64::MAX, f64::min);
        let mx = present.iter().cloned().fold(f64::MIN, f64::max);
        let pad = ((mx - mn) * 0.15).max(if c.decimals == 0 { 1.0 } else { 0.5 });
        ((mn - pad).max(if mn >= 0.0 { 0.0 } else { f64::MIN }), mx + pad)
    } else {
        (0.0, present.iter().cloned().fold(c.goal.unwrap_or(0.0) * 1.1, f64::max).max(1e-9) * 1.05)
    };
    // Graduations rondes (1, 2, 2,5, 5 × 10ⁿ)
    let step = nice_step((hi - lo) / 3.0);
    let (lo, hi) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let ticks = ((hi - lo) / step).round() as usize;
    let y = |v: f64| plot.bottom() - ((v - lo) / (hi - lo)) as f32 * plot.height();
    let slot = plot.width() / n as f32;
    let x_of = |i: usize| plot.left() + slot * (i as f32 + 0.5);
    let hover = resp.hover_pos().filter(|h| plot.expand2(Vec2::new(0.0, 20.0)).contains(*h)).map(|h| (((h.x - plot.left()) / slot).max(0.0) as usize).min(n - 1));

    // Repères discrets et leurs valeurs à gauche
    for k in 0..=ticks {
        let v = lo + step * k as f64;
        let yy = y(v);
        if k > 0 {
            painter.line_segment([Pos2::new(plot.left(), yy), Pos2::new(plot.right(), yy)], Stroke::new(1.0, p.track));
        }
        painter.text(Pos2::new(plot.left() - 8.0, yy), egui::Align2::RIGHT_CENTER, crate::stats::num(v, if step < 1.0 { 1 } else { 0 }), FontId::proportional(10.5), p.weak);
    }
    painter.line_segment([Pos2::new(plot.left(), plot.bottom()), Pos2::new(plot.right(), plot.bottom())], Stroke::new(1.0, p.border));

    let dashed = |painter: &egui::Painter, yy: f32, label: String| {
        let mut x = plot.left();
        while x < plot.right() {
            painter.line_segment([Pos2::new(x, yy), Pos2::new((x + 6.0).min(plot.right()), yy)], Stroke::new(1.2, p.weak));
            x += 11.0;
        }
        painter.text(Pos2::new(plot.right(), yy - 3.0), egui::Align2::RIGHT_BOTTOM, label, FontId::proportional(11.0), p.weak);
    };

    match kind {
        ChartKind::Bars => {
            let bw = (slot * 0.66).clamp(2.0, 34.0);
            for (i, b) in c.bars.iter().enumerate() {
                let x = x_of(i) - bw / 2.0;
                if b.empty {
                    painter.line_segment([Pos2::new(x, plot.bottom() - 1.0), Pos2::new(x + bw, plot.bottom() - 1.0)], Stroke::new(2.0, p.track));
                    continue;
                }
                let top = y(b.value).min(plot.bottom() - 2.0);
                let col = if hover.is_none() || hover == Some(i) { color } else { color.gamma_multiply(0.45) };
                let r = (bw / 2.0).min(4.0) as u8;
                painter.rect_filled(Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + bw, plot.bottom())), CornerRadius { nw: r, ne: r, sw: 0, se: 0 }, col);
            }
        }
        _ => {
            let pts: Vec<(usize, Pos2)> = c.bars.iter().enumerate().filter(|(_, b)| !b.empty).map(|(i, b)| (i, Pos2::new(x_of(i), y(b.value)))).collect();
            // Courbe lissée (Catmull-Rom), sans dépasser le cadre
            let path: Vec<Pos2> = if kind == ChartKind::Curve && pts.len() > 2 {
                let mut out = Vec::new();
                for k in 0..pts.len() - 1 {
                    let p0 = pts[k.saturating_sub(1)].1;
                    let (p1, p2) = (pts[k].1, pts[k + 1].1);
                    let p3 = pts[(k + 2).min(pts.len() - 1)].1;
                    for s in 0..12 {
                        let t = s as f32 / 12.0;
                        let (t2, t3) = (t * t, t * t * t);
                        let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * ((2.0 * b) + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3);
                        let yy = f(p0.y, p1.y, p2.y, p3.y).clamp(plot.top(), plot.bottom());
                        out.push(Pos2::new(f(p0.x, p1.x, p2.x, p3.x), yy));
                    }
                }
                out.push(pts.last().unwrap().1);
                out
            } else {
                pts.iter().map(|x| x.1).collect()
            };
            if kind == ChartKind::Area {
                let fill = color.gamma_multiply(0.22);
                for w in path.windows(2) {
                    painter.add(egui::Shape::convex_polygon(vec![w[0], w[1], Pos2::new(w[1].x, plot.bottom()), Pos2::new(w[0].x, plot.bottom())], fill, Stroke::NONE));
                }
            }
            painter.add(egui::Shape::line(path, Stroke::new(2.0, color)));
            if let Some(i) = hover {
                painter.line_segment([Pos2::new(x_of(i), plot.top()), Pos2::new(x_of(i), plot.bottom())], Stroke::new(1.0, p.border));
            }
            let few = pts.len() <= 40;
            for (i, pt) in &pts {
                if Some(*i) == hover {
                    painter.circle_filled(*pt, 5.5, color);
                    painter.circle_stroke(*pt, 5.5, Stroke::new(2.0, p.card));
                } else if few && kind != ChartKind::Area {
                    painter.circle_filled(*pt, 3.0, color);
                }
            }
        }
    }
    if let Some(g) = c.goal {
        dashed(&painter, y(g), format!("objectif {}", crate::stats::num(g, 0)));
    }
    if let Some(a) = c.average.filter(|a| *a >= lo && *a <= hi)
        && c.goal.is_none_or(|g| (y(g) - y(a)).abs() > 14.0) {
            dashed(&painter, y(a), format!("moyenne {}", fmt(a)));
        }
    // Étiquettes : toutes si elles tiennent, sinon le 1er puis une sur cinq
    let dense = c.bars.iter().filter(|b| !b.label.is_empty()).count() > 14;
    let mut last_right = f32::MIN;
    for (i, b) in c.bars.iter().enumerate() {
        if b.label.is_empty() || (dense && !(i == 0 || (i + 1) % 5 == 0)) {
            continue;
        }
        let galley = painter.layout_no_wrap(b.label.clone(), FontId::proportional(11.0), p.weak);
        let left = x_of(i) - galley.size().x / 2.0;
        if left < last_right + 6.0 {
            continue;
        }
        last_right = left + galley.size().x;
        painter.galley(Pos2::new(left, rect.bottom() - 2.0 - galley.size().y), galley, p.weak);
    }
    if let Some(i) = hover {
        let b = &c.bars[i];
        resp.clone().on_hover_ui_at_pointer(|ui| {
            ui.label(&b.tooltip);
            if b.date.is_some() && !b.empty {
                ui.label(RichText::new("Clic pour voir le détail").size(11.5).color(p.weak));
            }
        });
        if resp.clicked() && !b.empty {
            return Some(i);
        }
    }
    None
}

/// Une section (titre + lignes avec valeur, note et part). En camembert si c'est une répartition.
pub fn section(ui: &mut egui::Ui, s: &Section) {
    let p = pal(ui);
    card(ui, |ui| {
        card_title(ui, &s.title, s.subtitle.as_deref());
        if s.rows.is_empty() {
            ui.label(RichText::new("Rien à afficher").color(p.weak));
            return;
        }
        if s.pie {
            let parts = slices(ui, s.rows.iter().map(|r| (r.label.clone(), r.amount.unwrap_or(0.0), format!("{} : {}", r.label, r.value))).collect(), s.other.unwrap_or(0.0), |_| String::new());
            let colors: Vec<Color32> = s.rows.iter().map(|r| parts.iter().find(|x| x.label == r.label).map(|x| x.color).unwrap_or(other_color(ui))).collect();
            let total: f64 = parts.iter().map(|x| x.value).sum();
            // « Autres » : son infobulle donne la part
            let parts: Vec<Slice> = parts.into_iter().map(|mut x| { if x.label == "Autres" { x.tooltip = format!("Autres : {} %", (x.value / total.max(1e-9) * 100.0).round()); } x }).collect();
            let narrow = ui.available_width() < 380.0;
            let draw_rows = |ui: &mut egui::Ui| {
                for (i, r) in s.rows.iter().enumerate() {
                    if i > 0 {
                        ui.add_space(4.0);
                    }
                    row(ui, r, colors[i], true);
                }
            };
            if narrow {
                ui.vertical_centered(|ui| { donut(ui, &parts, 150.0, None); });
                ui.add_space(8.0);
                draw_rows(ui);
            } else {
                ui.horizontal_top(|ui| {
                    donut(ui, &parts, 150.0, None);
                    ui.add_space(14.0);
                    ui.vertical(|ui| draw_rows(ui));
                });
            }
            return;
        }
        let color = series(ui, s.color);
        for (i, r) in s.rows.iter().enumerate() {
            if i > 0 {
                ui.add_space(4.0);
            }
            row(ui, r, color, false);
        }
    });
}

fn row(ui: &mut egui::Ui, r: &Row, color: Color32, dot: bool) {
    let p = pal(ui);
    // Valeur à droite ; le libellé prend la place qui reste (coupé avec « … » si trop long)
    let font = egui::TextStyle::Body.resolve(ui.style());
    let value_w = ui.painter().layout_no_wrap(r.value.clone(), font.clone(), p.text).size().x;
    let label_w = (ui.available_width() - value_w - 16.0 - if dot { 16.0 } else { 0.0 }).max(40.0);
    ui.horizontal(|ui| {
        if dot {
            swatch(ui, color);
        }
        ui.allocate_ui_with_layout(Vec2::new(label_w, font.size + 6.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_max_width(label_w);
            ui.add(egui::Label::new(&r.label).truncate()).on_hover_text(&r.label);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(&r.value).strong());
        });
    });
    if let Some(n) = &r.note {
        ui.label(RichText::new(n).size(12.0).color(p.weak));
    }
    if let Some(share) = r.share {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, p.track);
        let mut filled = rect;
        filled.set_width(rect.width() * share.clamp(0.0, 1.0));
        if filled.width() > 0.5 {
            ui.painter().rect_filled(filled, 3.0, color);
        }
    }
}

/// Hauteur approximative d'une section (pour répartir les colonnes sans trous).
fn estimated_height(s: &Section, width: f32) -> f32 {
    let rows: f32 = s.rows.iter().map(|r| 30.0 + if r.note.is_some() { 20.0 } else { 0.0 } + if r.share.is_some() { 12.0 } else { 0.0 }).sum();
    let body = if s.pie { if width >= 380.0 { rows.max(150.0) } else { rows + 160.0 } } else { rows };
    70.0 + body
}

/// Sections en colonnes (2 ou 3 selon la largeur), chacune ajoutée sous la colonne la plus courte :
/// pas de grand trou sous une carte courte à côté d'une longue.
pub fn two_columns(ui: &mut egui::Ui, sections: &[Section]) {
    let width = ui.available_width();
    let n = if width >= 1150.0 { 3 } else if width >= 700.0 { 2 } else { 1 };
    if n == 1 {
        for s in sections {
            section(ui, s);
            ui.add_space(12.0);
        }
        return;
    }
    let gap = 12.0;
    let col_w = (width - gap * (n as f32 - 1.0)) / n as f32;
    let mut heights = vec![0.0f32; n];
    let mut columns: Vec<Vec<&Section>> = vec![Vec::new(); n];
    for s in sections {
        let i = (0..n).min_by(|a, b| heights[*a].total_cmp(&heights[*b])).unwrap_or(0);
        heights[i] += estimated_height(s, col_w) + gap;
        columns[i].push(s);
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for col in &columns {
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(col_w);
                for s in col {
                    section(ui, s);
                    ui.add_space(gap);
                }
            });
        }
    });
}
