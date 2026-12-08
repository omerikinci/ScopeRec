use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, path::PathBuf};

#[derive(Clone, Copy, Debug)]
pub struct Parameter {
    pub code: &'static str,
    pub tr: &'static str,
    pub en: &'static str,
    pub unit: &'static str,
}
pub const PARAMS: [Parameter; 17] = [
    Parameter {
        code: "RMS",
        tr: "RMS",
        en: "RMS",
        unit: "V",
    },
    Parameter {
        code: "MEAN",
        tr: "Ortalama",
        en: "Mean",
        unit: "V",
    },
    Parameter {
        code: "PKPK",
        tr: "Tepe-tepe",
        en: "Peak-to-peak",
        unit: "V",
    },
    Parameter {
        code: "MAX",
        tr: "Maksimum",
        en: "Maximum",
        unit: "V",
    },
    Parameter {
        code: "MIN",
        tr: "Minimum",
        en: "Minimum",
        unit: "V",
    },
    Parameter {
        code: "AMPL",
        tr: "Genlik",
        en: "Amplitude",
        unit: "V",
    },
    Parameter {
        code: "TOP",
        tr: "Üst seviye",
        en: "Top level",
        unit: "V",
    },
    Parameter {
        code: "BASE",
        tr: "Alt seviye",
        en: "Base level",
        unit: "V",
    },
    Parameter {
        code: "CRMS",
        tr: "Çevrim RMS",
        en: "Cycle RMS",
        unit: "V",
    },
    Parameter {
        code: "CMEAN",
        tr: "Çevrim ortalaması",
        en: "Cycle mean",
        unit: "V",
    },
    Parameter {
        code: "FREQ",
        tr: "Frekans",
        en: "Frequency",
        unit: "Hz",
    },
    Parameter {
        code: "PER",
        tr: "Periyot",
        en: "Period",
        unit: "s",
    },
    Parameter {
        code: "DUTY",
        tr: "Doluluk",
        en: "Duty cycle",
        unit: "%",
    },
    Parameter {
        code: "PWID",
        tr: "Pozitif darbe",
        en: "Positive width",
        unit: "s",
    },
    Parameter {
        code: "NWID",
        tr: "Negatif darbe",
        en: "Negative width",
        unit: "s",
    },
    Parameter {
        code: "RISE",
        tr: "Yükselme",
        en: "Rise time",
        unit: "s",
    },
    Parameter {
        code: "FALL",
        tr: "Düşme",
        en: "Fall time",
        unit: "s",
    },
];
pub fn unit(key: &str) -> String {
    if let Some((_, tail)) = key.rsplit_once('[') {
        return tail.trim_end_matches(']').to_owned();
    }
    PARAMS
        .iter()
        .find(|p| key.ends_with(p.code))
        .map_or("", |p| p.unit)
        .to_owned()
}
pub const COLORS: [[u8; 3]; 12] = [
    [62, 145, 235],
    [221, 157, 53],
    [61, 166, 119],
    [213, 89, 106],
    [163, 123, 221],
    [44, 170, 185],
    [210, 124, 68],
    [146, 165, 71],
    [105, 152, 181],
    [199, 109, 169],
    [122, 179, 157],
    [185, 159, 132],
];
pub fn color(key: &str) -> [u8; 3] {
    let index = if let Some((ch, code)) = key.split_once('_') {
        if let (Some(c), Some(p)) = (
            ch.strip_prefix('C').and_then(|x| x.parse::<usize>().ok()),
            PARAMS.iter().position(|p| p.code == code),
        ) {
            c.saturating_sub(1).wrapping_mul(17).wrapping_add(p)
        } else {
            key.bytes()
                .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize))
        }
    } else {
        key.bytes()
            .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize))
    };
    if index < COLORS.len() {
        return COLORS[index];
    }
    let hue = ((index % 4093) as f64 * 137.507764).rem_euclid(360.) / 60.;
    let chroma = 0.62 * 0.86;
    let x = chroma * (1. - (hue % 2. - 1.).abs());
    let m = 0.86 - chroma;
    let (r, g, b) = match hue as u8 {
        0 => (chroma, x, 0.),
        1 => (x, chroma, 0.),
        2 => (0., chroma, x),
        3 => (0., x, chroma),
        4 => (x, 0., chroma),
        _ => (chroma, 0., x),
    };
    [
        ((r + m) * 255.) as u8,
        ((g + m) * 255.) as u8,
        ((b + m) * 255.) as u8,
    ]
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq)]
pub enum Connection {
    #[default]
    Simulator,
    Lan,
    Usb,
}
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq)]
pub enum Dialect {
    #[default]
    Auto,
    Siglent,
    Rigol,
    Keysight,
    Tektronix,
    Generic,
}
impl Dialect {
    pub const ALL: [Self; 6] = [
        Self::Auto,
        Self::Siglent,
        Self::Rigol,
        Self::Keysight,
        Self::Tektronix,
        Self::Generic,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Siglent => "Siglent",
            Self::Rigol => "Rigol",
            Self::Keysight => "Keysight / Agilent",
            Self::Tektronix => "Tektronix",
            Self::Generic => "SCPI",
        }
    }
    pub fn detect(self, id: &str) -> Self {
        if self != Self::Auto {
            return self;
        }
        let id = id.to_uppercase();
        if id.contains("SIGLENT") {
            Self::Siglent
        } else if id.contains("RIGOL") {
            Self::Rigol
        } else if id.contains("KEYSIGHT") || id.contains("AGILENT") {
            Self::Keysight
        } else if id.contains("TEKTRONIX") {
            Self::Tektronix
        } else {
            Self::Generic
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SerialConfig {
    pub port: String,
    pub baud: u32,
    pub record: bool,
    pub stamp: bool,
    pub dtr: bool,
    pub rts: bool,
    pub auto: bool,
    pub eol: usize,
    pub plot: bool,
}
impl Default for SerialConfig {
    fn default() -> Self {
        Self {
            port: "sim://serial".into(),
            baud: 115200,
            record: false,
            stamp: true,
            dtr: false,
            rts: false,
            auto: false,
            eol: 2,
            plot: true,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub connection: Connection,
    pub address: String,
    pub usb: String,
    pub dialect: Dialect,
    pub channels: [bool; 4],
    pub params: Vec<String>,
    pub interval_ms: u64,
    pub dark: bool,
    pub english: bool,
    pub serial_side: bool,
    pub serial: [SerialConfig; 3],
    pub record: bool,
    pub directory: PathBuf,
    pub test_name: String,
    pub limit: bool,
    pub limit_series: String,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub sound: bool,
    pub window: f64,
    pub retention: usize,
    pub selected_unit: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            connection: Connection::Simulator,
            address: "127.0.0.1:17025".into(),
            usb: String::new(),
            dialect: Dialect::Auto,
            channels: [true, false, false, false],
            params: vec!["RMS".into(), "PKPK".into()],
            interval_ms: 250,
            dark: true,
            english: false,
            serial_side: false,
            serial: std::array::from_fn(|_| SerialConfig::default()),
            record: false,
            directory: home().join("Documents/ScopeRec Rust"),
            test_name: String::new(),
            limit: false,
            limit_series: "C1_RMS".into(),
            low: None,
            high: None,
            sound: true,
            window: 120.0,
            retention: 200_000,
            selected_unit: "V".into(),
        }
    }
}
impl Config {
    pub fn keys(&self) -> Vec<String> {
        (0..4)
            .filter(|&i| self.channels[i])
            .flat_map(|i| self.params.iter().map(move |p| format!("C{}_{p}", i + 1)))
            .collect()
    }
    pub fn load() -> Self {
        std::fs::read(settings_path())
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> anyhow::Result<()> {
        let p = settings_path();
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        if cfg!(windows) && p.exists() {
            std::fs::remove_file(&p)?;
        }
        std::fs::rename(tmp, p)?;
        Ok(())
    }
}
pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
pub fn settings_path() -> PathBuf {
    home().join(".scoperec_rust.json")
}

#[derive(Clone, Debug)]
pub struct Stats {
    pub last: f64,
    pub min: f64,
    pub max: f64,
    pub sum: f64,
    pub count: u64,
}
impl Default for Stats {
    fn default() -> Self {
        Self {
            last: f64::NAN,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            sum: 0.0,
            count: 0,
        }
    }
}
impl Stats {
    pub fn add(&mut self, v: f64) {
        self.last = v;
        if v.is_finite() {
            self.min = self.min.min(v);
            self.max = self.max.max(v);
            self.sum += v;
            self.count += 1;
        }
    }
    pub fn mean(&self) -> f64 {
        if self.count == 0 {
            f64::NAN
        } else {
            self.sum / self.count as f64
        }
    }
}
#[derive(Clone, Debug)]
pub struct Series {
    pub key: String,
    pub unit: String,
    pub color: [u8; 3],
    pub points: VecDeque<[f64; 2]>,
    pub stats: Stats,
    pub visible: bool,
    pub serial: bool,
    pub revision: u64,
}
impl Series {
    pub fn new(key: &str, serial: bool) -> Self {
        Self {
            key: key.into(),
            unit: if serial { String::new() } else { unit(key) },
            color: color(key),
            points: VecDeque::new(),
            stats: Stats::default(),
            visible: true,
            serial,
            revision: 0,
        }
    }
    pub fn add(&mut self, t: f64, v: f64, cap: usize) {
        let cap = cap.max(100);
        if self.points.len() >= cap {
            self.points.drain(..(cap / 10).max(1));
        }
        self.points.push_back([t, v]);
        self.stats.add(v);
        self.revision += 1;
    }
    pub fn clear(&mut self) {
        self.points.clear();
        self.revision += 1;
    }
    pub fn nearest(&self, t: f64) -> Option<[f64; 2]> {
        let i = self.points.partition_point(|p| p[0] < t);
        [i.checked_sub(1), Some(i)]
            .into_iter()
            .flatten()
            .filter_map(|j| self.points.get(j))
            .min_by(|a, b| (a[0] - t).abs().total_cmp(&(b[0] - t).abs()))
            .copied()
    }
    /// Visible-range min/max envelope preserves spikes, gaps and temporal ordering.
    pub fn envelope(&self, lo: f64, hi: f64, pixels: usize) -> Vec<[f64; 2]> {
        let start = self.points.partition_point(|p| p[0] < lo).saturating_sub(1);
        let end = (self.points.partition_point(|p| p[0] <= hi) + 1).min(self.points.len());
        let n = end.saturating_sub(start);
        let bucket = (n / (pixels.max(100) * 2)).max(1);
        if bucket == 1 {
            return self.points.range(start..end).copied().collect();
        }
        let mut out = Vec::with_capacity(pixels * 4);
        let mut i = start;
        while i < end {
            let j = (i + bucket).min(end);
            let mut min = i;
            let mut max = i;
            let mut gap = None;
            for k in i..j {
                let v = self.points[k][1];
                if !v.is_finite() {
                    gap = Some(k);
                    continue;
                }
                if !self.points[min][1].is_finite() || v < self.points[min][1] {
                    min = k;
                }
                if !self.points[max][1].is_finite() || v > self.points[max][1] {
                    max = k;
                }
            }
            let mut indices = vec![i, min, max, j - 1];
            if let Some(k) = gap {
                indices.push(k);
            }
            indices.sort_unstable();
            indices.dedup();
            for k in indices {
                out.push(self.points[k]);
            }
            i = j;
        }
        out
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub t: f64,
    pub duration: f64,
    pub kind: String,
    pub text: String,
    pub value: String,
}
impl Event {
    pub fn new(t: f64, kind: &str, text: impl Into<String>) -> Self {
        Self {
            t,
            duration: 0.0,
            kind: kind.into(),
            text: text.into(),
            value: String::new(),
        }
    }
    /// Time range an event covers. A recovery is logged when the reading returns
    /// to normal, so its out-of-limit band ends at `t`; other events start at `t`.
    pub fn span(&self) -> (f64, f64) {
        if self.kind == "recovery" {
            (self.t - self.duration, self.t)
        } else {
            (self.t, self.t + self.duration)
        }
    }
}
/// Event and status texts are stored bilingual ("Bağlandı / Connected: detail") so
/// recordings stay readable in both languages; the UI shows only the chosen language.
pub fn localize(text: &str, en: bool) -> String {
    let (head, rest) = match text.split_once(": ") {
        Some((h, r)) if h.contains(" / ") => (h, Some(r)),
        Some(_) => return text.to_owned(),
        None => (text, None),
    };
    let Some((tr, eng)) = head.split_once(" / ") else {
        return text.to_owned();
    };
    let mut out = (if en { eng } else { tr }).trim().to_owned();
    if let Some(rest) = rest {
        let mut rest = rest.to_owned();
        for (pair, a, b) in [
            ("okuma / samples", "okuma", "samples"),
            ("limit dışı / violations", "limit dışı", "violations"),
        ] {
            rest = rest.replace(pair, if en { b } else { a });
        }
        out.push_str(": ");
        out.push_str(&rest);
    }
    out
}
/// Human friendly duration for the time window field: "45 sn", "2 dk", "1,5 saat".
pub fn format_duration(seconds: f64, en: bool) -> String {
    let (v, unit) = if seconds >= 86400. && (seconds / 86400.).fract() == 0. {
        (seconds / 86400., if en { "day" } else { "gün" })
    } else if seconds >= 3600. {
        (seconds / 3600., if en { "h" } else { "saat" })
    } else if seconds >= 60. {
        (seconds / 60., if en { "min" } else { "dk" })
    } else {
        (seconds, if en { "s" } else { "sn" })
    };
    let n = format!("{:.2}", v);
    let n = n.trim_end_matches('0').trim_end_matches('.');
    format!(
        "{} {unit}",
        if en {
            n.to_owned()
        } else {
            n.replace('.', ",")
        }
    )
}
/// Elapsed test time for the cursor box: "12,345 sn", "5 dk 50,6 sn", "1 sa 02 dk 03 sn".
pub fn format_seconds(t: f64, en: bool) -> String {
    let dec = |v: String| if en { v } else { v.replace('.', ",") };
    let (h_u, m_u, s_u) = if en {
        ("h", "min", "s")
    } else {
        ("sa", "dk", "sn")
    };
    if !t.is_finite() {
        return "—".into();
    }
    if t.abs() < 60. {
        return format!("{} {s_u}", dec(format!("{t:.3}")));
    }
    let total = t.abs();
    let h = (total / 3600.).floor();
    let m = ((total - h * 3600.) / 60.).floor();
    let sec = total - h * 3600. - m * 60.;
    let sign = if t < 0. { "-" } else { "" };
    if h > 0. {
        format!("{sign}{h:.0} {h_u} {m:02.0} {m_u} {sec:02.0} {s_u}")
    } else {
        format!("{sign}{m:.0} {m_u} {} {s_u}", dec(format!("{sec:.1}")))
    }
}
/// Time window steps used by the mouse wheel over the time window field.
pub const WINDOW_STEPS: [f64; 16] = [
    5., 10., 15., 30., 60., 120., 300., 600., 900., 1800., 3600., 7200., 14400., 28800., 43200.,
    86400.,
];
pub fn step_window(current: f64, up: bool) -> f64 {
    if up {
        WINDOW_STEPS
            .iter()
            .copied()
            .find(|s| *s > current * 1.001)
            .unwrap_or(current.max(WINDOW_STEPS[WINDOW_STEPS.len() - 1]))
    } else {
        WINDOW_STEPS
            .iter()
            .rev()
            .copied()
            .find(|s| *s < current * 0.999)
            .unwrap_or(WINDOW_STEPS[0])
    }
}
/// Readable axis title for a measurement unit.
pub fn quantity(unit: &str, en: bool) -> String {
    let name = match unit {
        "V" => tr_pair(en, "Gerilim", "Voltage"),
        "A" => tr_pair(en, "Akım", "Current"),
        "Hz" => tr_pair(en, "Frekans", "Frequency"),
        "s" => tr_pair(en, "Süre", "Duration"),
        "%" => tr_pair(en, "Oran", "Ratio"),
        "W" => tr_pair(en, "Güç", "Power"),
        "" => return tr_pair(en, "Seri değer", "Serial value").to_owned(),
        _ => return unit.to_owned(),
    };
    format!("{name} ({unit})")
}
fn tr_pair(en: bool, a: &'static str, b: &'static str) -> &'static str {
    if en { b } else { a }
}
pub fn format_value(v: f64, unit: &str) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    let (k, p) = if unit == "%" || unit.is_empty() || a == 0.0 {
        (1.0, "")
    } else if a >= 1e6 {
        (1e-6, "M")
    } else if a >= 1e3 {
        (1e-3, "k")
    } else if a >= 1.0 {
        (1.0, "")
    } else if a >= 1e-3 {
        (1e3, "m")
    } else if a >= 1e-6 {
        (1e6, "µ")
    } else {
        (1e9, "n")
    };
    let s = format!("{:.6}", v * k);
    format!(
        "{} {p}{unit}",
        s.trim_end_matches('0').trim_end_matches('.')
    )
    .trim()
    .to_owned()
}
pub fn parse_duration(s: &str) -> Option<f64> {
    let s = s.trim().to_lowercase().replace(',', ".");
    let split = s
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != ' ')
        .unwrap_or(s.len());
    let v = s[..split].trim().parse::<f64>().ok()?;
    let suffix = s[split..].trim();
    let scale = match suffix {
        "" | "s" | "sn" | "sec" => 1.,
        "dk" | "min" => 60.,
        "h" | "saat" => 3600.,
        "d" | "gün" | "gun" | "day" => 86400.,
        _ => return None,
    };
    if v.is_finite() && v > 0. {
        Some((v * scale).clamp(5., 864000.))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stats_and_clear() {
        let mut s = Series::new("C1_RMS", false);
        for i in 0..1000 {
            s.add(i as f64, i as f64, 100);
        }
        assert!(s.points.len() <= 100);
        assert_eq!(s.stats.count, 1000);
        s.clear();
        assert_eq!(s.stats.mean(), 499.5);
        assert!(s.points.is_empty());
    }
    #[test]
    fn envelope_preserves_spike_and_gap() {
        let mut s = Series::new("C1_RMS", false);
        for i in 0..10000 {
            s.add(
                i as f64,
                if i == 5012 {
                    100.
                } else if i == 6001 {
                    f64::NAN
                } else {
                    0.
                },
                20000,
            );
        }
        let p = s.envelope(0., 10000., 100);
        assert!(p.iter().any(|p| p[1] == 100.));
        assert!(p.iter().any(|p| p[1].is_nan()));
        assert!(p.windows(2).all(|w| w[0][0] <= w[1][0]));
        assert!(p.len() < 1000);
    }
    #[test]
    fn duration_and_units() {
        assert_eq!(parse_duration("1,5 saat"), Some(5400.));
        assert_eq!(parse_duration("2 gün"), Some(172800.));
        assert_eq!(format_value(0.004, "V"), "4 mV");
        assert_eq!(unit("C1_FREQ"), "Hz");
    }
    #[test]
    fn channel_measurement_colors_are_stable_and_distinct() {
        let mut colors = std::collections::BTreeSet::new();
        for ch in 1..=4 {
            for param in PARAMS {
                let key = format!("C{ch}_{}", param.code);
                assert_eq!(Series::new(&key, false).color, color(&key));
                colors.insert(color(&key));
            }
        }
        assert_eq!(colors.len(), 68);
        let _ = color("C0_RMS");
    }
    #[test]
    fn localized_texts_and_durations() {
        let c = "Bağlandı / Connected: Siglent Technologies,SDS1104X-E";
        assert_eq!(
            localize(c, true),
            "Connected: Siglent Technologies,SDS1104X-E"
        );
        assert_eq!(
            localize(c, false),
            "Bağlandı: Siglent Technologies,SDS1104X-E"
        );
        assert_eq!(localize("Devam / Resume", true), "Resume");
        assert_eq!(
            localize("C1_RMS: min 1 V / max 2 V", true),
            "C1_RMS: min 1 V / max 2 V"
        );
        assert_eq!(
            localize(
                "Test bitti / Test complete: 3s, 5 okuma / samples, 0 limit dışı / violations",
                false
            ),
            "Test bitti: 3s, 5 okuma, 0 limit dışı"
        );
        assert_eq!(format_duration(120., false), "2 dk");
        assert_eq!(format_duration(90., true), "1.5 min");
        assert_eq!(format_duration(5400., false), "1,5 saat");
        assert_eq!(format_duration(30., false), "30 sn");
        assert_eq!(parse_duration(&format_duration(5400., false)), Some(5400.));
        assert_eq!(step_window(120., true), 300.);
        assert_eq!(step_window(120., false), 60.);
        assert_eq!(step_window(100., false), 60.);
        assert_eq!(step_window(5., false), 5.);
        assert_eq!(quantity("V", false), "Gerilim (V)");
        assert_eq!(format_seconds(12.3456, false), "12,346 sn");
        assert_eq!(format_seconds(350.603, false), "5 dk 50,6 sn");
        assert_eq!(format_seconds(3723., true), "1 h 02 min 03 s");
    }
}
