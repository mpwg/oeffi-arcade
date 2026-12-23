// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::assets;
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RoofSurvey {
    /// Kartenkoordinaten X/Z und Höhe über der Traufe.
    pub vertices: Vec<glam::Vec3>,
    pub panels: Vec<[usize; 3]>,
    pub sides: Vec<[usize; 2]>,
}

#[derive(Deserialize)]
pub struct Building {
    pub base: Vec<Vec2>,
    pub height: f32,
    pub roof: f32,
    pub gable: Option<usize>,
    pub survey: Option<RoofSurvey>,
    #[serde(default)]
    pub residential: bool,
    #[serde(default)]
    pub balconies: bool,
    #[serde(default)]
    pub retail: bool,
    #[serde(default)]
    year: u16,
    #[serde(default)]
    floors: u8,
    #[serde(default)]
    modern: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Line {
    #[default]
    Hauptbahnhof,
    Essling,
    Wegmayersiedlung,
    Seestadt,
}

pub const LINES: [Line; 4] = [
    Line::Hauptbahnhof,
    Line::Essling,
    Line::Wegmayersiedlung,
    Line::Seestadt,
];

impl Line {
    pub fn number(self) -> &'static str {
        match self {
            Self::Hauptbahnhof => "13A",
            Self::Essling => "98A",
            Self::Wegmayersiedlung | Self::Seestadt => "88B",
        }
    }

    /// Karten, Steige und Zielanzeigen unterscheiden die Fahrtrichtung.
    pub fn service_id(self) -> &'static str {
        match self {
            Self::Seestadt => "88B-R",
            _ => self.number(),
        }
    }

    pub fn stop_count(self) -> usize {
        match self {
            Self::Hauptbahnhof => 18,
            Self::Essling => 24,
            Self::Wegmayersiedlung => 12,
            Self::Seestadt => 13,
        }
    }

    pub fn load(self) -> Result<Route> {
        Route::from_map(self, &self.file(".json"))
    }

    pub(crate) fn file(self, suffix: &str) -> String {
        format!("{}{suffix}", self.service_id().to_ascii_lowercase())
    }

    // Gleichnamige Halte wie Eßling Schule haben je Linie eigene Steige.
    pub(crate) fn key(self, name: &str) -> String {
        if self == Self::Hauptbahnhof {
            name.to_owned()
        } else {
            format!("{} {name}", self.service_id())
        }
    }

    pub(crate) fn donaustadt() -> impl Iterator<Item = Self> {
        LINES.into_iter().filter(|&line| line != Self::Hauptbahnhof)
    }
}

pub(crate) fn platform_keys() -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Stops {
        names: Vec<String>,
    }
    let mut keys = Vec::new();
    for line in LINES {
        let stops: Stops = assets::load_json(&line.file(".json"))?;
        keys.extend(stops.names.iter().map(|name| line.key(name)));
    }
    Ok(keys)
}

#[derive(Deserialize)]
pub struct Route {
    #[serde(skip)]
    pub service: Line,
    #[serde(skip)]
    pub(crate) keys: Vec<String>,
    pub stops: Vec<Vec2>,
    #[serde(default)]
    pub names: Vec<String>,
    pub curbs: Vec<[Vec2; 2]>,
    pub road: Vec<[Vec2; 3]>,
    pub buildings: Vec<Building>,
    pub trees: Vec<Vec2>,
    pub route: Vec<Vec2>,
    #[serde(skip)]
    pub at: Vec<f32>,
    #[serde(default)]
    pub bends: Vec<f32>,
    #[serde(default)]
    pub gates: Vec<[Vec2; 2]>,
    #[serde(default)]
    pub lamps: Vec<Vec2>,
    #[serde(default)]
    pub crossings: Vec<(Vec2, Vec2, f32)>,
    #[serde(skip)]
    distances: Vec<f32>,
}
impl Building {
    pub fn storeys(&self) -> u8 {
        let n = if self.floors > 0 {
            self.floors
        } else {
            (self.height / if self.modern_style() { 3.05 } else { 3.65 }).round() as u8
        };
        n.clamp(1, ((self.height / 2.5) as u8).max(1))
    }
    pub fn modern_style(&self) -> bool {
        self.modern.unwrap_or_default() || self.year > 1945
    }
    pub fn has_period(&self) -> bool {
        self.modern.is_some() || self.year > 0
    }
}
#[derive(Deserialize)]
struct Section {
    names: Vec<String>,
    bends: Vec<Vec2>,
    gates: Vec<[Vec2; 2]>,
    finish: [Vec2; 2],
}

impl Route {
    pub fn vienna() -> Self {
        Self::load(false).expect("Kurzkarte")
    }

    pub fn full() -> Self {
        Self::load(true).expect("Vollkarte")
    }

    pub fn is_full(&self) -> bool {
        self.names.len() > 3
    }

    pub fn practice_start(&self) -> usize {
        if self.service == Line::Seestadt {
            return 9; // Kirschenallee – Lannesstraße
        }
        if self.donaustadt() {
            return 2;
        }
        self.names
            .iter()
            .position(|name| name == "Neubaugasse")
            .expect("Übungshalt")
    }

    pub(crate) fn load(full: bool) -> Result<Self> {
        Self::from_map(
            Line::Hauptbahnhof,
            if full { "13a.json" } else { "wien.json" },
        )
    }

    pub fn aspern() -> Result<Self> {
        Line::Essling.load()
    }

    pub fn line(&self) -> &'static str {
        self.service.number()
    }

    pub fn donaustadt(&self) -> bool {
        self.service != Line::Hauptbahnhof
    }

    fn from_map(line: Line, path: &str) -> Result<Self> {
        let full = path != "wien.json";
        let mut v: Self = assets::load_json(path)?;
        v.service = line;
        ensure!(
            v.route.len() > 1 && v.route.windows(2).all(|p| p[0].distance_squared(p[1]) > 0.),
            "Fehlerhafte Fahrlinie in {path}"
        );
        for roof in v.buildings.iter().filter_map(|h| h.survey.as_ref()) {
            ensure!(
                !roof.panels.is_empty()
                    && roof
                        .panels
                        .iter()
                        .flatten()
                        .chain(roof.sides.iter().flatten())
                        .all(|&i| i < roof.vertices.len())
                    && roof.vertices.iter().all(|v| v.is_finite() && v.y >= 0.),
                "Ungültiges Dachnetz in {path}"
            );
        }
        v.distances.push(0.);
        for points in v.route.windows(2) {
            v.distances
                .push(v.distances.last().unwrap() + points[0].distance(points[1]));
        }
        v.at = v.stops.iter().map(|&p| v.project(p).0).collect();
        if v.donaustadt() {
            let start = v.practice_start();
            v.keys = v.names.iter().map(|name| line.key(name)).collect();
            ensure!(
                v.names.len() == v.at.len()
                    && v.at.len() == line.stop_count()
                    && v.bends
                        .iter()
                        .any(|&b| b > v.at[start] && b < v.at[start + 1])
                    && v.bends.windows(2).all(|p| p[0] < p[1])
                    && v.at.windows(2).all(|p| p[0] < p[1]),
                "Fehlerhafte Halte oder Kurven in {path}"
            );
            return Ok(v);
        }
        let section: Section = assets::load_json("linie.json")?;
        v.gates.extend(section.gates);
        if !full {
            v.names = section.names;
            v.bends = section.bends.into_iter().map(|p| v.project(p).0).collect();
            v.gates.push(section.finish);
        }
        v.keys.clone_from(&v.names);
        ensure!(
            v.names.len() == v.at.len()
                && v.at.len() == if full { line.stop_count() } else { 3 }
                && v.bends.len() == if full { 20 } else { 2 }
                && v.names.iter().any(|name| name == "Neubaugasse")
                && v.at.windows(2).all(|pair| pair[0] < pair[1]),
            "Fehlerhafte Halte oder Kurven in {path} und linie.json"
        );
        Ok(v)
    }

    /// Beschränke den Kameraschwenk bis knapp vor die erste Hauswand.
    pub fn clear_view(&self, origin: Vec2, eye: Vec2) -> f32 {
        let ray = eye - origin;
        let mut reach = 1.;
        for h in &self.buildings {
            if h.height < 3. {
                continue;
            }
            for (&a, &b) in h.base.iter().zip(h.base.iter().cycle().skip(1)) {
                let edge = b - a;
                let denominator = ray.perp_dot(edge);
                if denominator.abs() < 1e-6 {
                    continue;
                }
                let t = (a - origin).perp_dot(edge) / denominator;
                if t > 0.
                    && t < reach
                    && (0.0..=1.).contains(&((a - origin).perp_dot(ray) / denominator))
                {
                    reach = (t - 0.8 / ray.length()).max(0.);
                }
            }
        }
        reach
    }

    /// Position und Fahrtrichtung in einer Entfernung ab Kartenbeginn.
    pub fn frame(&self, s: f32) -> (Vec2, Vec2) {
        let i = self
            .distances
            .partition_point(|d| *d <= s)
            .clamp(1, self.route.len() - 1);
        let a = self.route[i - 1];
        let f = (self.route[i] - a).normalize();
        (a + f * (s - self.distances[i - 1]), f)
    }

    /// Abstand bis sich die Fahrtrichtung um rund 2,6° ändert.
    pub fn next_curve(&self, s: f32, range: f32) -> Option<f32> {
        let (_, heading) = self.frame(s);
        let start = self.distances.partition_point(|&d| d <= s);
        for i in start..self.route.len() - 1 {
            let ahead = self.distances[i] - s;
            if ahead > range {
                break;
            }
            let tangent = (self.route[i + 1] - self.route[i]).normalize();
            if heading.dot(tangent) < 0.999 {
                return Some(ahead);
            }
        }
        None
    }

    /// Lenkwunsch entlang der Fahrlinie ab der projizierten Vorderachse.
    pub fn steering(&self, bus: &crate::drive::Bus, s: f32) -> f32 {
        let aim = if self.is_full() {
            // Auch beim Ausholen vor engen Kurven präzise der Vorderachslinie folgen.
            // Bei hohem Tempo weiter vorausschauen, damit die geglättete
            // Lenkung auf sanften Bögen nicht über die Fahrlinie pendelt.
            let lookahead = 1.8 + (bus.speed - 8.).max(0.) * 0.18;
            self.frame(s + lookahead).0 - bus.pos
        } else {
            // Die Kurztests simulieren auch längere Tastendrücke und brauchen
            // dafür mehr Vorlauf und ein weiteres Ausholen vor der Kaunitzgasse.
            let (p, forward) = self.frame(s + 4.0);
            let bend = (s - self.bends[1]).abs();
            let swing = 0.90 * ((8.0 - bend) / 7.0).clamp(0., 1.);
            p - forward.perp() * swing - bus.pos
        };
        (1.45 * bus.forward().angle_to(aim)).clamp(-1., 1.)
    }

    /// Strecke bis zum nächsten Lotfußpunkt und Abstand nach rechts.
    pub fn project(&self, p: Vec2) -> (f32, f32) {
        let mut best = f32::INFINITY;
        let mut result = (0., 0.);
        for (pair, &s) in self.route.windows(2).zip(&self.distances) {
            let axis = pair[1] - pair[0];
            let t = ((p - pair[0]).dot(axis) / axis.length_squared()).clamp(0., 1.);
            let d = p - (pair[0] + t * axis);
            if d.length_squared() < best {
                best = d.length_squared();
                let len = axis.length();
                result = (s + t * len, d.dot(axis.perp()) / len);
            }
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stops_follow_13a_in_metres_towards_hauptbahnhof() {
        let v = Route::vienna();
        assert!((320.0..342.).contains(&(v.at[1] - v.at[0])));
        assert!((384.0..410.).contains(&(v.at[2] - v.at[1])));
        for i in 0..3 {
            let (p, f) = v.frame(v.at[i]);
            assert!(p.distance(v.stops[i]) < 0.15 && f.y > 0.8);
        }
    }
    #[test]
    fn right_of_bus_is_west_approaching_siebensterngasse() {
        let v = Route::vienna();
        let (s, x) = v.project(Vec2::new(-4., 20.));
        assert!(
            (s - v.at[0] - 20.).abs() < 1.0 && (2.0..4.0).contains(&x),
            "{s}, {x}"
        );
    }
    #[test]
    fn turns_are_left_then_right_and_barriers_leave_the_lane_clear() {
        let v = Route::vienna();
        assert!(v.bends[0] > v.at[1] + 35. && v.bends[1] > v.bends[0] + 230.);
        assert!(v.frame(v.bends[0] + 20.).1.x > 0.96);
        assert!(v.frame(v.bends[1] + 20.).1.y > 0.9);
        assert!(v.gates.len() >= 2);
        for &[a, b] in &v.gates {
            for t in 0..=10 {
                let p = a.lerp(b, t as f32 / 10.);
                let (s, _) = v.project(p);
                assert!(
                    v.frame(s.min(v.at[2])).0.distance(p) > 3.,
                    "Fahrspur blockiert bei {p}"
                );
            }
        }
    }
}

#[test]
fn period_and_surveyed_floor_count_drive_the_window_layout() {
    let house: Building = serde_json::from_str(
        r#"{"base":[[0,0],[6,0],[6,10]],"height":18.4,"roof":4,"year":1912,"floors":6}"#,
    )
    .unwrap();
    assert_eq!(house.storeys(), 6);
    assert!(!house.modern_style());
    let annex: Building =
        serde_json::from_str(r#"{"base":[],"height":3.8,"roof":0,"year":1980,"floors":6}"#)
            .unwrap();
    assert_eq!(annex.storeys(), 1);
    assert!(annex.modern_style());
}

#[test]
fn aspern_to_essling_has_24_ordered_platforms() {
    let line = Route::aspern().unwrap();
    assert_eq!(line.names[0], "Aspernstraße");
    assert_eq!(line.names[23], "Eßling, Schippanisiedlung");
    assert!((7700.0..7750.0).contains(&(line.at[23] - line.at[0])));
    assert!(line.at.windows(2).all(|s| s[1] > s[0] + 100.));
    assert_eq!(line.bends.len(), 14);
}

#[test]
fn seestadt_to_wegmayersiedlung_has_its_own_platforms() {
    let line = Line::Wegmayersiedlung.load().unwrap();
    assert_eq!(line.names[0], "Seestadt");
    assert_eq!(line.names[11], "Eßling, Wegmayersiedlung");
    assert!((4380.0..4385.0).contains(&(line.at[11] - line.at[0])));
    assert_eq!(&line.names[2..4], ["Lannesstraße", "Kirschenallee"]);
    let aspern = Route::aspern().unwrap();
    for (a, b) in [(3, 16), (4, 17)] {
        assert_eq!(line.names[a], aspern.names[b]);
        assert_ne!(line.keys[a], aspern.keys[b]);
    }
}

#[test]
fn return_trip_serves_the_eastern_loop_and_uses_separate_platforms() {
    let outbound = Line::Wegmayersiedlung.load().unwrap();
    let route = Line::Seestadt.load().unwrap();
    assert_eq!(route.line(), "88B");
    assert_eq!(
        route.names,
        [
            "Eßling, Wegmayersiedlung",
            "Bambergergasse",
            "Ultzmanngasse",
            "Raphael-Donner-Allee",
            "Wiethestraße",
            "Mühlhäufelgasse",
            "Rosalia-Chladek-Gasse",
            "Seefeldergasse",
            "Eßling Schule",
            "Kirschenallee",
            "Lannesstraße",
            "Christine-Touaillon-Straße",
            "Seestadt"
        ]
    );
    assert!((4815.0..4820.0).contains(&(route.at[12] - route.at[0])));
    assert_eq!(route.bends.len(), 6);
    assert_eq!(route.names[route.practice_start()], "Kirschenallee");
    assert!(route.keys.iter().all(|key| !outbound.keys.contains(key)));
    assert!(route.stops[9].distance(outbound.stops[3]) > 8.);
}

#[test]
fn full_line_connects_both_terminals_through_the_practice_section() {
    let line = Route::full();
    assert_eq!(line.names.len(), 18);
    assert_eq!(line.names[0], "Alser Straße, Skodagasse");
    assert_eq!(line.names[17], "Hauptbahnhof");
    assert_eq!(line.practice_start(), 6);
    assert_eq!(line.names[6], "Neubaugasse");
    assert!(line.at.windows(2).all(|s| s[1] > s[0] + 100.));
    assert!(line.bends.len() > 10);
    assert!(line.bends.windows(2).all(|s| s[1] > s[0]));
    for (&s, &p) in line.at.iter().zip(&line.stops) {
        assert!(line.frame(s).0.distance(p) < 0.1);
    }
}

#[test]
fn side_streets_have_barriers_along_the_whole_line() {
    let line = Route::full();
    for span in line.at.chunks(4) {
        assert!(
            line.gates.iter().any(|[a, b]| {
                let (s, _) = line.project((a + b) * 0.5);
                s >= span[0] && s <= span.last().unwrap() + 30.
            }),
            "Keine Sperre ab {} m",
            span[0]
        );
    }
    for [a, b] in &line.gates {
        for step in 0..=20 {
            let p = a.lerp(*b, step as f32 / 20.);
            assert!(
                line.frame(line.project(p).0.min(*line.at.last().unwrap()))
                    .0
                    .distance(p)
                    > 3.,
                "Fahrspur blockiert bei {p}"
            );
        }
    }
}
