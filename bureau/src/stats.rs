//! Statistiques lues dans les sauvegardes reçues : un même modèle de rapport
//! (chiffres clés, graphiques, sections) pour NutriFood, MeloDyx et Moni-vie.


use chrono::{Datelike, Days, Months, NaiveDate};
use serde::Serialize;

/// Période affichée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Day,
    Week,
    Month,
    Year,
}

impl Period {
    pub const ALL: [Period; 4] = [Period::Day, Period::Week, Period::Month, Period::Year];

    pub fn id(self) -> &'static str {
        match self {
            Period::Day => "day",
            Period::Week => "week",
            Period::Month => "month",
            Period::Year => "year",
        }
    }

    pub fn from_id(id: &str) -> Option<Period> {
        Period::ALL.into_iter().find(|p| p.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Period::Day => "Jour",
            Period::Week => "Semaine",
            Period::Month => "Mois",
            Period::Year => "Année",
        }
    }

    /// Premier et dernier jour de la période qui contient `d`.
    pub fn range(self, d: NaiveDate) -> (NaiveDate, NaiveDate) {
        match self {
            Period::Day => (d, d),
            Period::Week => {
                let start = d - Days::new(d.weekday().num_days_from_monday() as u64);
                (start, start + Days::new(6))
            }
            Period::Month => {
                let start = d.with_day(1).unwrap();
                (start, start + Months::new(1) - Days::new(1))
            }
            Period::Year => (NaiveDate::from_ymd_opt(d.year(), 1, 1).unwrap(), NaiveDate::from_ymd_opt(d.year(), 12, 31).unwrap()),
        }
    }

    pub fn shift(self, d: NaiveDate, n: i32) -> NaiveDate {
        let back = n < 0;
        let k = n.unsigned_abs();
        match (self, back) {
            (Period::Day, false) => d + Days::new(k as u64),
            (Period::Day, true) => d - Days::new(k as u64),
            (Period::Week, false) => d + Days::new(7 * k as u64),
            (Period::Week, true) => d - Days::new(7 * k as u64),
            (Period::Month, false) => d + Months::new(k),
            (Period::Month, true) => d - Months::new(k),
            (Period::Year, false) => d + Months::new(12 * k),
            (Period::Year, true) => d - Months::new(12 * k),
        }
    }

    /// « avec la semaine d'avant »
    pub fn previous_label(self) -> &'static str {
        match self {
            Period::Day => "la veille",
            Period::Week => "la semaine d'avant",
            Period::Month => "le mois d'avant",
            Period::Year => "l'année d'avant",
        }
    }

    /// Titre de la période : « Jeudi 3 décembre », « Du 30 nov. au 6 déc. », « Décembre 2026 », « 2026 ».
    pub fn title(self, from: NaiveDate, to: NaiveDate) -> String {
        match self {
            Period::Day => format!("{} {} {} {}", weekday(from), from.day(), month(from.month()), from.year()),
            Period::Week => format!("Du {} {} au {} {} {}", from.day(), month_short(from.month()), to.day(), month_short(to.month()), to.year()),
            Period::Month => format!("{} {}", capitalize(month(from.month())), from.year()),
            Period::Year => from.year().to_string(),
        }
    }
}

pub fn month(m: u32) -> &'static str {
    ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"][(m as usize).clamp(1, 12) - 1]
}

pub fn month_short(m: u32) -> &'static str {
    ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."][(m as usize).clamp(1, 12) - 1]
}

pub fn weekday(d: NaiveDate) -> &'static str {
    ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"][d.weekday().num_days_from_monday() as usize]
}

fn weekday_short(d: NaiveDate) -> &'static str {
    ["lun", "mar", "mer", "jeu", "ven", "sam", "dim"][d.weekday().num_days_from_monday() as usize]
}

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Nombre lisible : « 1 720 », « 4,4 ».
pub fn num(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v);
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (s.clone(), None),
    };
    let neg = int.starts_with('-');
    let digits: Vec<char> = int.trim_start_matches('-').chars().collect();
    let mut grouped = String::new();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(*c);
    }
    let mut out = if neg { format!("-{grouped}") } else { grouped };
    if let Some(f) = frac {
        out.push(',');
        out.push_str(&f);
    }
    out
}

/// Variation relative (−0,12 = −12 %).
pub fn change(now: Option<f64>, before: Option<f64>) -> Option<f64> {
    match (now, before) {
        (Some(n), Some(b)) if b.abs() > 1e-9 => Some(n / b - 1.0),
        _ => None,
    }
}

/// Un multiple lisible : « 3,5 », « 4 » (pas « 4,0 »), « 29 ».
pub fn times(x: f64) -> String {
    let one = (x * 10.0).round();
    if x < 10.0 && one % 10.0 != 0.0 { num(one / 10.0, 1) } else { num(x, 0) }
}

/// « , 12 % de moins que la semaine d'avant » ; au-delà du double : « , 3,5 fois plus que… ».
pub fn compared(c: f64, period: Period) -> String {
    if c >= 1.0 {
        format!(", {} fois plus que {}", times(1.0 + c), period.previous_label())
    } else {
        format!(", {} % de {} que {}", (c.abs() * 100.0).round(), if c > 0.0 { "plus" } else { "moins" }, period.previous_label())
    }
}

/// Un chiffre clé.
#[derive(Clone, Debug, Serialize)]
pub struct Kpi {
    pub label: String,
    pub value: String,
    pub unit: String,
    /// Variation par rapport à la période d'avant.
    pub delta: Option<f64>,
    /// +1 : une hausse est bonne ; -1 : une baisse est bonne ; 0 : neutre.
    pub better: i8,
}

/// Une barre d'un graphique (ou une part d'un camembert).
#[derive(Clone, Debug, Serialize)]
pub struct Bar {
    pub label: String,
    pub value: f64,
    /// Texte au survol (« Jeudi 3 décembre : 1 850 kcal »).
    pub tooltip: String,
    /// Jour ou mois de la barre (pour y aller d'un clic).
    pub date: Option<NaiveDate>,
    pub empty: bool,
}

/// Façon de dessiner un graphique ; l'utilisateur peut en changer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartKind {
    Bars,
    Line,
    Curve,
    Area,
    Pie,
}

impl ChartKind {
    pub fn id(self) -> &'static str {
        match self {
            ChartKind::Bars => "bars",
            ChartKind::Line => "line",
            ChartKind::Curve => "curve",
            ChartKind::Area => "area",
            ChartKind::Pie => "pie",
        }
    }

    pub fn from_id(id: &str) -> Option<ChartKind> {
        [ChartKind::Bars, ChartKind::Line, ChartKind::Curve, ChartKind::Area, ChartKind::Pie].into_iter().find(|k| k.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            ChartKind::Bars => "Barres",
            ChartKind::Line => "Ligne",
            ChartKind::Curve => "Courbe",
            ChartKind::Area => "Aire",
            ChartKind::Pie => "Camembert",
        }
    }
}

/// Couleurs des séries (ordre fixe de la palette, voir look.rs et Theme.kt).
pub mod color {
    pub const BLUE: u8 = 0;
    pub const ORANGE: u8 = 1;
    pub const AQUA: u8 = 2;
    pub const YELLOW: u8 = 3;
    pub const MAGENTA: u8 = 4;
    pub const GREEN: u8 = 5;
    pub const VIOLET: u8 = 6;
    pub const RED: u8 = 7;
}

#[derive(Clone, Debug, Serialize)]
pub struct Chart {
    pub title: String,
    pub bars: Vec<Bar>,
    /// Trait de l'objectif (pointillés).
    pub goal: Option<f64>,
    /// Dessin proposé d'abord.
    pub kind: ChartKind,
    /// Dessins possibles (le premier est celui par défaut).
    pub kinds: Vec<ChartKind>,
    /// Couleur de la série (0..7) ; un camembert prend les couleurs dans l'ordre.
    pub color: u8,
    pub unit: String,
    pub decimals: usize,
    /// Moyenne des barres non vides (trait discret), absente pour une répartition.
    pub average: Option<f64>,
}

impl Chart {
    /// Évolution dans le temps (jours, mois) : barres, ligne, courbe ou aire.
    pub fn series(title: impl Into<String>, bars: Vec<Bar>, kind: ChartKind, color: u8, unit: &str, decimals: usize) -> Chart {
        let present: Vec<f64> = bars.iter().filter(|b| !b.empty).map(|b| b.value).collect();
        let average = if present.len() >= 2 { Some(present.iter().sum::<f64>() / present.len() as f64) } else { None };
        let mut kinds = vec![ChartKind::Bars, ChartKind::Line, ChartKind::Curve, ChartKind::Area];
        kinds.retain(|k| *k != kind);
        kinds.insert(0, kind);
        Chart { title: title.into(), bars, goal: None, kind, kinds, color, unit: unit.into(), decimals, average }
    }

    /// Parts d'un tout (repas, phases de sommeil…) : camembert ou barres.
    pub fn parts(title: impl Into<String>, bars: Vec<Bar>, kind: ChartKind, unit: &str, decimals: usize) -> Chart {
        let kinds = if kind == ChartKind::Pie { vec![ChartKind::Pie, ChartKind::Bars] } else { vec![ChartKind::Bars, ChartKind::Pie] };
        Chart { title: title.into(), bars, goal: None, kind, kinds, color: 0, unit: unit.into(), decimals, average: None }
    }

    pub fn with_goal(mut self, goal: f64) -> Chart {
        self.goal = Some(goal);
        self
    }

    /// Une évolution (poids…) se lit mieux sans partir de zéro.
    pub fn is_trend(&self) -> bool {
        matches!(self.kind, ChartKind::Line | ChartKind::Curve) && self.goal.is_none()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub label: String,
    pub value: String,
    /// Part (0..1) dessinée en barre fine sous la ligne.
    pub share: Option<f32>,
    pub note: Option<String>,
    /// Quantité de la ligne, pour le camembert de la section.
    pub amount: Option<f64>,
}

impl Row {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Row {
        Row { label: label.into(), value: value.into(), share: None, note: None, amount: None }
    }
    pub fn share(mut self, s: f32) -> Row {
        self.share = Some(s);
        self
    }
    pub fn note(mut self, n: impl Into<String>) -> Row {
        self.note = Some(n.into());
        self
    }
    pub fn note_opt(mut self, n: Option<String>) -> Row {
        self.note = n;
        self
    }
    pub fn amount(mut self, a: f64) -> Row {
        self.amount = Some(a);
        self
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Section {
    pub title: String,
    pub subtitle: Option<String>,
    pub rows: Vec<Row>,
    /// Couleur des barres fines (0..7).
    pub color: u8,
    /// Les lignes sont les parts d'un tout : un camembert est dessiné à côté, chaque ligne a sa couleur.
    pub pie: bool,
    /// Ce qui ne tient pas dans les lignes affichées (part « Autres » du camembert).
    pub other: Option<f64>,
}

impl Section {
    pub fn new(title: impl Into<String>, subtitle: Option<String>, color: u8, rows: Vec<Row>) -> Section {
        Section { title: title.into(), subtitle, rows, color, pie: false, other: None }
    }
    /// Section en camembert : `other` = total de ce qui n'est pas affiché.
    pub fn pie(mut self, other: f64) -> Section {
        self.pie = true;
        self.other = Some(other).filter(|o| *o > 0.0);
        self
    }
}

/// Ce qu'affiche une page de statistiques.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub recap: Vec<String>,
    pub kpis: Vec<Kpi>,
    pub charts: Vec<Chart>,
    pub sections: Vec<Section>,
}

/// Barres de la période : jours (semaine, mois), mois (année), ou heures/repas fournis par l'appelant.
pub fn day_bars(period: Period, from: NaiveDate, to: NaiveDate, today: NaiveDate, value: impl Fn(NaiveDate) -> Option<f64>, unit: &str, decimals: usize) -> Vec<Bar> {
    match period {
        Period::Year => (0..12)
            .map(|m| {
                let first = from + Months::new(m);
                let last = first + Months::new(1) - Days::new(1);
                let mut sum = 0.0;
                let mut n = 0;
                let mut d = first;
                while d <= last && d <= today {
                    if let Some(v) = value(d) {
                        sum += v;
                        n += 1;
                    }
                    d = d + Days::new(1);
                }
                let avg = if n > 0 { sum / n as f64 } else { 0.0 };
                Bar {
                    label: month_short(first.month()).trim_end_matches('.').to_string(),
                    value: avg,
                    tooltip: if n > 0 { format!("{} : {} {unit} par jour en moyenne ({n} jours)", capitalize(month(first.month())), num(avg, decimals)) } else { format!("{} : rien", capitalize(month(first.month()))) },
                    date: Some(first),
                    empty: n == 0,
                }
            })
            .collect(),
        _ => {
            let mut out = Vec::new();
            let mut d = from;
            while d <= to {
                let v = if d <= today { value(d) } else { None };
                out.push(Bar {
                    label: if period == Period::Week { weekday_short(d).to_string() } else { d.day().to_string() },
                    value: v.unwrap_or(0.0),
                    tooltip: match v {
                        Some(v) => format!("{} {} {} : {} {unit}", weekday(d), d.day(), month(d.month()), num(v, decimals)),
                        None => format!("{} {} {} : rien", weekday(d), d.day(), month(d.month())),
                    },
                    date: Some(d),
                    empty: v.is_none(),
                });
                d = d + Days::new(1);
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(Period::Week.range(d), (NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(), NaiveDate::from_ymd_opt(2026, 12, 6).unwrap()));
        assert_eq!(Period::Month.range(d).1, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        assert_eq!(Period::Month.shift(d, -1), NaiveDate::from_ymd_opt(2026, 11, 3).unwrap());
        assert_eq!(Period::Year.shift(d, 1).year(), 2027);
        assert_eq!(Period::Month.title(d.with_day(1).unwrap(), d), "Décembre 2026");
        assert_eq!(num(1720.4, 0), "1\u{202f}720");
        assert_eq!(num(4.44, 1), "4,4");
        assert_eq!(num(-1234567.0, 0), "-1\u{202f}234\u{202f}567");
        assert_eq!(change(Some(50.0), Some(100.0)), Some(-0.5));
        assert_eq!(compared(-0.12, Period::Week), ", 12 % de moins que la semaine d'avant");
        assert_eq!(compared(0.4, Period::Month), ", 40 % de plus que le mois d'avant");
        assert_eq!(compared(1.5, Period::Month), ", 2,5 fois plus que le mois d'avant");
        assert_eq!(compared(27.83, Period::Month), ", 29 fois plus que le mois d'avant");
        assert_eq!(compared(3.0, Period::Day), ", 4 fois plus que la veille");
        let bars = day_bars(Period::Week, Period::Week.range(d).0, Period::Week.range(d).1, d, |_| Some(1.0), "kcal", 0);
        assert_eq!(bars.len(), 7);
        assert!(!bars[3].empty && bars[4].empty);
    }
}
