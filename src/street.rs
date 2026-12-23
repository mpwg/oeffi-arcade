// SPDX-License-Identifier: AGPL-3.0-or-later
//! Das Straßenbild kombiniert Kartenstandorte und austauschbare Modelle.
//! Quellen und Datenformat sind in assets/QUELLEN.md und assets/strasse/README.md beschrieben.
use std::{collections::HashMap, sync::OnceLock};

use anyhow::{Result, ensure};
use glam::{Mat4, Vec2, Vec3};
use serde::Deserialize;

use crate::{
    assets,
    mesh::{Mesh, xyz},
    model::Model,
    route::{Line, Route},
};

mod crossings;
mod plants;
mod terrain;
use plants::{Greenery, Plants};
pub use terrain::terrain;
use terrain::{Fittings, Surface};

type Crossing = (Vec2, Vec2, f32);

#[derive(Deserialize)]
struct Models {
    paving: Model,
    curb: Model,
    asphalt: u32,
    belts: HashMap<String, (u32, f32)>,
    surfaces: Vec<Surface>,
    manhole: Model,
    drain: Model,
    lamp: Model,
    bollard: Model,
    subway: Model,
    stripe: Model,
    stripe_spacing: f32,
    turn: Model,
    line: Model,
    arrow_spacing: f32,
    finish: Model,
    flag_spacing: f32,
    equipment: HashMap<String, Model>,
    full: Variants,
    light: Variants,
    plants: Plants,
}

#[derive(Deserialize)]
struct Variants {
    bench: Model,
    trunk: Model,
    crowns: Vec<Model>,
}

#[derive(Deserialize)]
struct Locations {
    bollards: Vec<Vec2>,
    lamps: Vec<Vec2>,
    benches: Vec<Vec2>,
    plaques: Vec<(Vec2, Model)>,
    subway: Vec<Vec2>,
    crossings: Vec<Crossing>,
    stations: HashMap<String, Vec<Placement>>,
    #[serde(default)]
    common: Vec<Placement>,
    extra: Vec<Placement>,
    #[serde(default)]
    spans: Vec<Placement>,
}

#[derive(Deserialize)]
struct Placement {
    at: Vec2,
    #[serde(default)]
    yaw: f32,
    scale: Option<Vec3>,
    parts: Vec<String>,
}

impl Placement {
    fn place(&self, mesh: &mut Mesh, models: &Models, frame: Mat4) {
        let transform = frame
            * pose(self.at, Vec2::from_angle(self.yaw.to_radians()))
            * Mat4::from_scale(self.scale.unwrap_or(Vec3::ONE));
        for key in &self.parts {
            models.equipment[key].place(mesh, transform);
        }
    }
}

struct District {
    greenery: Greenery,
    surroundings: Vec<Placement>,
}

struct Scene {
    models: Models,
    locations: Locations,
    crossings: crossings::Survey,
    fittings: Fittings,
    districts: HashMap<Line, District>,
    long: Greenery,
    short: Greenery,
}

impl Scene {
    fn load() -> Result<Self> {
        let full = Route::load(true)?;
        let short = Route::load(false)?;
        let models: Models = assets::load_json("strasse/szene.json")?;
        ensure!(
            !models.full.crowns.is_empty() && !models.light.crowns.is_empty(),
            "strasse/szene.json benötigt Baumkronen für beide Detailstufen"
        );
        ensure!(
            [
                models.stripe_spacing,
                models.arrow_spacing,
                models.flag_spacing
            ]
            .iter()
            .all(|d| d.is_finite() && *d > 0.),
            "Ungültige Markierungsabstände in strasse/szene.json"
        );
        for surface in &models.surfaces {
            surface.validate()?;
        }
        models.plants.validate()?;
        let mut districts = HashMap::new();
        #[derive(Deserialize)]
        struct Stations {
            surroundings: Vec<Placement>,
            stations: HashMap<String, Vec<Placement>>,
        }
        let mut locations: Locations = assets::load_json("strasse/standorte.json")?;
        let mut east = Vec::new();
        for line in Line::donaustadt() {
            let route = line.load()?;
            let Stations {
                stations,
                surroundings,
            } = assets::load_json(&line.file("-stationen.json"))?;
            locations.stations.extend(
                stations
                    .into_iter()
                    .map(|(name, items)| (line.key(&name), items)),
            );
            let greenery =
                Greenery::load(&line.file("-gruen.json"), route.trees.len(), &models.plants)?;
            ensure!(
                greenery
                    .surfaces
                    .keys()
                    .all(|key| models.belts.contains_key(key))
                    && greenery
                        .kerbs
                        .as_ref()
                        .is_some_and(|indices| indices.is_sorted()
                            && indices.iter().all(|&i| i < route.curbs.len())),
                "Unbekannter Belag oder falscher Randsteinindex"
            );
            districts.insert(
                line,
                District {
                    greenery,
                    surroundings,
                },
            );
            east.push(route);
        }
        let routes = || [&full, &short].into_iter().chain(&east);
        for item in locations
            .stations
            .values()
            .flatten()
            .chain(&locations.common)
            .chain(&locations.extra)
            .chain(&locations.spans)
            .chain(districts.values().flat_map(|d| &d.surroundings))
        {
            ensure!(
                item.at.is_finite()
                    && item.yaw.is_finite()
                    && item
                        .scale
                        .is_none_or(|v| v.is_finite() && v.min_element() > 0.)
                    && !item.parts.is_empty(),
                "Ungültige Platzierung in strasse/standorte.json bei {}",
                item.at
            );
            for key in &item.parts {
                ensure!(
                    models.equipment.contains_key(key),
                    "Unbekanntes Bauteil „{key}“ in strasse/standorte.json bei {}",
                    item.at
                );
            }
        }
        for name in routes().flat_map(|r| &r.keys) {
            ensure!(
                locations
                    .stations
                    .get(name)
                    .is_some_and(|items| !items.is_empty()),
                "Fehlende Haltestelle {name} in strasse/standorte.json"
            );
        }
        let crossings = crossings::Survey::load(&full, &locations.crossings)?;
        for &(a, b, width) in crossings
            .extra
            .iter()
            .chain(&locations.crossings)
            .chain(routes().flat_map(|r| &r.crossings))
        {
            ensure!(
                a != b && width > 0. && a.distance(b) / models.stripe_spacing < 4096.,
                "Ungültiger Schutzweg bei {a}"
            );
        }
        for &[a, b] in routes().flat_map(|r| &r.gates) {
            ensure!(
                a != b && a.distance(b) / models.arrow_spacing.min(models.flag_spacing) < 4096.,
                "Ungültige Streckenbegrenzung bei {a}"
            );
        }
        let long = Greenery::load("13a-gruen.json", full.trees.len(), &models.plants)?;
        let short = Greenery::load("gruen.json", short.trees.len(), &models.plants)?;
        Ok(Self {
            models,
            locations,
            crossings,
            fittings: assets::load_json("strasse/einbauten.json")?,
            districts,
            long,
            short,
        })
    }
}

static SCENE: OnceLock<Result<Scene>> = OnceLock::new();

pub fn validate() -> Result<()> {
    SCENE
        .get_or_init(Scene::load)
        .as_ref()
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!("{e:#}"))
}

fn scene() -> &'static Scene {
    SCENE
        .get_or_init(Scene::load)
        .as_ref()
        .expect("Straßenszene")
}

/// Lokales X entlang der vorgegebenen Achse, Y nach oben, Z quer dazu.
fn pose(point: Vec2, axis: Vec2) -> Mat4 {
    Mat4::from_cols(
        xyz(axis, 0.).extend(0.),
        Vec3::Y.extend(0.),
        xyz(axis.perp(), 0.).extend(0.),
        xyz(point, 0.).extend(1.),
    )
}

fn scale(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(Vec3::new(x, y, z))
}

/// Simulation und Fahrbahnmarkierung verwenden dieselben Schutzwegachsen.
pub fn crossings(route: &Route) -> impl Iterator<Item = Crossing> {
    let scene = scene();
    let extra: &[Crossing] = if route.is_full() && !route.donaustadt() {
        &scene.crossings.extra
    } else {
        &[]
    };
    route
        .crossings
        .iter()
        .filter(|&&c| scene.crossings.keep(c))
        .chain(
            scene
                .locations
                .crossings
                .iter()
                .filter(|_| !route.donaustadt()),
        )
        .chain(extra)
        .copied()
}

pub fn dress(mesh: &mut Mesh, route: &Route) {
    dress_scene(mesh, route, Detail::Full);
}

/// Dieselben Standorte mit vereinfachten Ästen und geschlossenem Laub.
pub fn dress_light(mesh: &mut Mesh, route: &Route) {
    dress_scene(mesh, route, Detail::Light);
}

pub fn dress_lod(mesh: &mut Mesh, route: &Route) {
    dress_scene(mesh, route, Detail::Adaptive);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Detail {
    Adaptive,
    Full,
    Light,
}

impl Detail {
    fn variants(self) -> &'static Variants {
        match self {
            Self::Full | Self::Adaptive => &scene().models.full,
            Self::Light => &scene().models.light,
        }
    }
}

fn dress_scene(mesh: &mut Mesh, route: &Route, detail: Detail) {
    let scene = scene();
    let models = &scene.models;
    let locations = &scene.locations;
    let survey = if route.donaustadt() {
        &scene.districts[&route.service].greenery
    } else if route.is_full() {
        &scene.long
    } else {
        &scene.short
    };
    survey.plant(mesh, route, detail);
    for crossing in crossings(route) {
        scene.crossings.paint(mesh, route, models, crossing);
    }
    for &foot in route
        .lamps
        .iter()
        .chain(locations.lamps.iter().filter(|_| !route.donaustadt()))
    {
        let (s, _) = route.project(foot);
        lamp(mesh, foot, (route.frame(s).0 - foot).normalize());
    }
    if route.donaustadt() {
        for item in &scene.districts[&route.service].surroundings {
            item.place(mesh, models, Mat4::IDENTITY);
        }
        return;
    }
    for &p in &locations.bollards {
        models.bollard.place(mesh, pose(p, Vec2::X));
    }
    for &p in &locations.benches {
        let (s, side) = route.project(p);
        let axis = route.frame(s).1 * side.signum();
        detail.variants().bench.place(mesh, pose(p, axis));
    }
    for (p, plaque) in &locations.plaques {
        let along = route.frame(route.project(*p).0).1;
        plaque.place(mesh, pose(*p, along.perp()));
    }
    for &p in &locations.subway {
        models.subway.place(mesh, pose(p, Vec2::X));
    }
    for item in &locations.common {
        item.place(mesh, models, Mat4::IDENTITY);
    }
    if route.is_full() {
        for item in locations.extra.iter().chain(&locations.spans) {
            item.place(mesh, models, Mat4::IDENTITY);
        }
    }
}

fn lamp(mesh: &mut Mesh, p: Vec2, toward: Vec2) {
    scene().models.lamp.place(mesh, pose(p, toward));
}

pub fn station(mesh: &mut Mesh, route: &Route, index: usize) {
    let scene = scene();
    let (point, along) = route.frame(route.at[index]);
    let frame = pose(point, along.perp());
    for item in &scene.locations.stations[&route.keys[index]] {
        item.place(mesh, &scene.models, frame);
    }
}

/// Die Linie folgt genau der Kollisionskante. Die Pfeile weisen in
/// Fahrtrichtung, das Zielflaggenmuster zeigt dem ankommenden Bus entgegen.
pub fn barrier(mesh: &mut Mesh, a: Vec2, b: Vec2, route: &Route) {
    let models = &scene().models;
    let mid = (a + b) * 0.5;
    let width = a.distance(b);
    let mut axis = (b - a) / width;
    let distance = route.project(mid).0;
    let dir = route.frame(distance).1;
    let finish = distance > *route.at.last().unwrap();
    let (model, spacing) = if finish {
        if dir.dot(axis.perp()) < 0. {
            axis = -axis;
        }
        (&models.finish, models.flag_spacing)
    } else {
        if dir.dot(axis) < 0. {
            axis = -axis;
        }
        models
            .line
            .place(mesh, pose(mid, axis) * scale(width, 1., 1.));
        (&models.turn, models.arrow_spacing)
    };
    let count = (width / spacing).round().max(1.);
    let step = width / count;
    let size = if finish {
        scale(step, 1., 1.)
    } else {
        Mat4::IDENTITY
    };
    for i in 0..count as usize {
        let p = mid + axis * ((i as f32 + 0.5) * step - width * 0.5);
        model.place(mesh, pose(p, axis) * size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::LIT;

    #[test]
    fn four_tram_crossings_have_two_tracks_and_overhead_clearance() {
        let route = Route::full();
        let mut mesh = Mesh::default();
        dress_light(&mut mesh, &route);
        let scene = scene();
        for item in &scene.locations.spans {
            let mut span = Mesh::default();
            item.place(&mut span, &scene.models, Mat4::IDENTITY);
            for tri in span.vertices.as_chunks::<3>().0 {
                assert!(
                    tri.iter().all(|v| v.position[1] < 0.15)
                        || tri.iter().all(|v| v.position[1] > 5.2),
                    "Hindernis bei {}",
                    item.at
                );
            }
        }
        for (index, location) in [(1, 22.), (2, 17.), (3, 26.), (13, 27.)] {
            let (center, forward) = route.frame(route.at[index] + location);
            let mut hits = [Vec::new(), Vec::new()];
            for tri in mesh.vertices.as_chunks::<3>().0 {
                let [x, h, z] = tri[0].position;
                let wire = (5.2..6.3).contains(&h);
                if (!wire && (tri[0].color >> 24 != 10 || !(0.001..0.02).contains(&h)))
                    || center.distance(Vec2::new(x, z)) > 55.
                {
                    continue;
                }
                // Schnitt der Fahrlinie mit allen vier Schienenköpfen und den Fahrdrähten.
                let points = tri.map(|v| Vec2::new(v.position[0], v.position[2]) - center);
                for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
                    let u = a.perp_dot(forward);
                    let v = b.perp_dot(forward);
                    if (u > 0.) != (v > 0.) {
                        let at = a.lerp(*b, u / (u - v)).dot(forward);
                        if at.abs() < 5. {
                            hits[usize::from(wire)].push(at);
                        }
                    }
                }
            }
            for (values, expected) in hits.iter_mut().zip([4, 2]) {
                values.sort_by(f32::total_cmp);
                values.dedup_by(|a, b| (*a - *b).abs() < 0.2);
                assert_eq!(
                    values.len(),
                    expected,
                    "{} bei {:?}",
                    route.names[index],
                    values
                );
            }
            for (pair, wire) in hits[0].as_chunks::<2>().0.iter().zip(&hits[1]) {
                assert!((1.4..1.7).contains(&(pair[1] - pair[0])));
                assert!(((pair[0] + pair[1]) * 0.5 - wire).abs() < 0.3);
            }
        }
    }

    #[test]
    fn stations_and_construction_sites_leave_the_road_clear() {
        fn check(route: &Route, mesh: &Mesh, name: &str) {
            let points = mesh
                .vertices
                .iter()
                .map(|v| Vec2::new(v.position[0], v.position[2]));
            let min = points.clone().reduce(Vec2::min).unwrap();
            let max = points.clone().reduce(Vec2::max).unwrap();
            let nearby: Vec<_> = route
                .road
                .iter()
                .filter(|[a, b, c]| {
                    a.max(*b).max(*c).cmpge(min).all() && a.min(*b).min(*c).cmple(max).all()
                })
                .collect();
            for p in points {
                assert!(
                    !nearby.iter().any(|&&tri| contains(tri, p)),
                    "{name} ragt bei {p} auf die Fahrbahn"
                );
            }
        }
        for route in [Route::full(), Route::vienna()] {
            let mut mesh = Mesh::default();
            for (index, name) in route.names.iter().enumerate() {
                mesh.vertices.clear();
                station(&mut mesh, &route, index);
                check(&route, &mesh, name);
            }
            let locations = &scene().locations;
            let extra = route
                .is_full()
                .then_some(&locations.extra)
                .into_iter()
                .flatten();
            for item in locations.common.iter().chain(extra) {
                mesh.vertices.clear();
                item.place(&mut mesh, &scene().models, Mat4::IDENTITY);
                check(&route, &mesh, &item.parts[0]);
            }
        }
    }

    #[test]
    fn new_crossings_on_the_long_route_have_painted_stripes() {
        let mut mesh = Mesh::default();
        dress_light(&mut mesh, &Route::full());
        for center in [Vec2::new(-32.8, -1179.1), Vec2::new(369.8, 920.2)] {
            let marks = mesh
                .vertices
                .iter()
                .filter(|v| {
                    let [x, y, z] = v.position;
                    v.color == scene().models.stripe.vertices[0].color
                        && (0.001..0.05).contains(&y)
                        && center.distance(Vec2::new(x, z)) < 3.
                })
                .count();
            assert!(marks >= 12, "Unmarkierter Schutzweg bei {center}");
        }
    }

    #[test]
    fn the_canopy_has_lighter_young_leaves_above_the_shaded_core() {
        let mut mesh = Mesh::default();
        dress(&mut mesh, &Route::vienna());
        let mut core = Vec::new();
        let mut outer = Vec::new();
        for vertex in mesh.vertices {
            if vertex.position[1] > 4. {
                let green = (vertex.color >> 8) & 255;
                match vertex.color >> 24 {
                    6 => core.push(green),
                    8 => outer.push(green),
                    _ => {}
                }
            }
        }
        let median = |values: &mut Vec<u32>| {
            values.sort_unstable();
            values[values.len() / 2]
        };
        assert!(
            median(&mut outer) > median(&mut core) + 32,
            "Laub wirkt flach"
        );
    }

    #[test]
    fn crown_edges_are_cutouts_and_stay_within_the_surveyed_clearance() {
        let route = Route::vienna();
        let survey: Greenery = assets::load_json("gruen.json").unwrap();
        for tree in survey.trees {
            let root = route.trees[tree.index];
            let mut mesh = Mesh::default();
            tree.grow(&mut mesh, root, Detail::Full);
            let mut edge = 0.0_f32;
            for v in mesh.vertices {
                let [x, y, z] = v.position;
                let material = v.color >> 24;
                if y < 1. || !matches!(material, 6 | 8) {
                    continue;
                }
                let d = Vec2::new(x, z).distance(root + tree.offset) / tree.radius;
                assert!(d <= 1.001, "Krone ragt über den freien Raum bei {root}");
                assert!(
                    material == 8 || d < 0.8,
                    "Geschlossener Kronenrand bei {root}"
                );
                edge = edge.max(d);
            }
            assert!(edge > 0.8, "Kronenradius zu klein bei {root}");
        }
    }

    #[test]
    fn light_street_retains_tree_locations_within_tablet_budget() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress_light(&mut mesh, &route);
        let triangles = mesh.vertices.len() / 3;
        assert!(triangles < 55_000, "{triangles} Dreiecke im Sparmodus");
        assert!(mesh.vertices.iter().all(|v| v.color >> 24 != 8));
        let survey: Greenery = assets::load_json("gruen.json").unwrap();
        for tree in survey.trees {
            let root = route.trees[tree.index];
            assert!(
                mesh.vertices.iter().any(|v| {
                    let [x, y, z] = v.position;
                    y < 0. && Vec2::new(x, z).distance(root) <= tree.trunk * 1.5
                }),
                "Baumfuß fehlt bei {root}"
            );
        }
    }

    #[test]
    fn street_lamps_illuminate_the_road_from_below_the_hood() {
        let mut mesh = Mesh::default();
        lamp(&mut mesh, Vec2::ZERO, Vec2::X);
        let mut lit = false;
        for tri in mesh.vertices.as_chunks::<3>().0 {
            if tri[0].color & 0xff00_0000 != LIT {
                continue;
            }
            let [a, b, c] = tri.map(|v| Vec3::from(v.position));
            let normal = (b - a).cross(c - a).normalize();
            assert!(
                normal.y < -0.95,
                "Die Leuchte strahlt seitlich oder nach oben"
            );
            assert!(
                a.x > 1. && a.y > 6.,
                "Lichtfläche zu nah am Mast oder am Verkehr"
            );
            lit = true;
        }
        assert!(lit, "Keine Lichtfläche im Leuchtenkopf");
    }

    #[test]
    fn saplings_have_supports_and_bollards_protect_the_pavement() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        for (x, z, height) in [
            (3.97, 2.31, 1.48),
            (4.01, 3.11, 1.48),
            (2.55, -6.3, 0.85),
            (366., 385., 0.85),
        ] {
            let target = Vec3::new(x, height, z);
            assert!(
                mesh.vertices
                    .iter()
                    .any(|v| Vec3::from(v.position).distance(target) < 0.16),
                "Stütze oder Poller bei {target} fehlt"
            );
        }
        let lamp = Vec2::new(364.57, 382.83);
        for v in &mesh.vertices {
            let [x, y, z] = v.position;
            if (0.1..1.0).contains(&y) {
                let d = Vec2::new(x, z).distance(lamp);
                assert!(!(0.2..1.2).contains(&d), "Poller direkt vor dem Lichtmast");
            }
        }
    }

    #[test]
    fn neubaugasse_beds_are_planted_between_street_trees() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        let bed = Vec2::new(4.4, 9.4);
        assert!(
            mesh.vertices.iter().any(|v| {
                let [x, y, z] = v.position;
                (0.11..0.35).contains(&y)
                    && v.color >> 24 == 8
                    && Vec2::new(x, z).distance(bed) < 1.
            }),
            "Bodendecker zwischen den Jungbäumen fehlen"
        );
    }

    #[test]
    fn tree_sizes_follow_the_viennese_inventory_without_hiding_the_bus() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        // Junger Straßenbaum in der Neubaugasse und große Säulengleditschie
        // an der Mariahilfer Straße. Unterschiedliche Größenklassen erhalten.
        for (x, z, low, high) in [(3.99, 2.71, 3., 5.1), (94.07, 326.41, 20., 25.1)] {
            let p = Vec2::new(x, z);
            assert!(
                mesh.vertices.iter().any(|v| {
                    let [x, h, z] = v.position;
                    h < 0. && p.distance(Vec2::new(x, z)) < 0.45
                }),
                "Baumfuß fehlt bei {p}"
            );
            let top = mesh
                .vertices
                .iter()
                .filter_map(|v| {
                    let [x, h, z] = v.position;
                    (v.color >> 24 == 6 && p.distance(Vec2::new(x, z)) < 2.8).then_some(h)
                })
                .fold(0., f32::max);
            assert!((low..high).contains(&top), "Falsche Höhe {top} bei {p}");
        }
        assert!(
            mesh.vertices.len() / 3 < 130_000,
            "Dreiecksbudget für das Straßenbild überschritten ({} Dreiecke)",
            mesh.vertices.len() / 3
        );
    }

    #[test]
    fn grass_covers_the_esterhazypark_and_all_greenery_stays_off_the_asphalt() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        let mut park = false;
        for tri in mesh.vertices.as_chunks::<3>().0 {
            if !matches!(tri[0].color >> 24, 6..=8) {
                continue;
            }
            let footprint = tri.map(|v| Vec2::new(v.position[0], v.position[2]));
            if tri[0].color >> 24 == 7 && contains(footprint, Vec2::new(199.2, 427.63)) {
                park = true;
            }
            for p in footprint {
                assert!(
                    !route.road.iter().any(|&a| contains(a, p)),
                    "Grün auf der Fahrbahn bei {p}"
                );
            }
        }
        assert!(park, "Die vermessene Grünfläche im Esterházypark fehlt");
    }

    fn contains([a, b, c]: [Vec2; 3], point: Vec2) -> bool {
        let edges = [
            (b - a).perp_dot(point - a),
            (c - b).perp_dot(point - b),
            (a - c).perp_dot(point - c),
        ];
        edges.iter().all(|e| *e >= 0.) || edges.iter().all(|e| *e <= 0.)
    }

    #[test]
    fn zebra_stripes_follow_surveyed_crossings_and_stay_on_asphalt() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);

        // Stichproben auf den Schutzwegen der Wiener Flächen-Mehrzweckkarte.
        let mut crossings = [
            (74.6, 337.8),
            (80.8, 350.5),
            (105.4, 365.5),
            (369.6, 408.5),
            (370.5, 428.6),
        ]
        .map(|(x, z)| (Vec2::new(x, z), 0));
        for triangle in mesh.vertices.as_chunks::<3>().0 {
            if !triangle.iter().all(|v| {
                v.color == scene().models.stripe.vertices[0].color
                    && (0.001..0.05).contains(&v.position[1])
            }) {
                continue;
            }
            for vertex in triangle {
                let [x, _, z] = vertex.position;
                let p = Vec2::new(x, z);
                assert!(
                    route.road.iter().any(|&tri| contains(tri, p)),
                    "Farbe am Gehsteig bei {p}"
                );
                for (center, hits) in &mut crossings {
                    if center.distance(p) < 4. {
                        *hits += 1;
                    }
                }
            }
        }
        for (center, hits) in crossings {
            assert!(hits >= 12, "Schutzweg fehlt bei {center}");
        }
    }

    #[test]
    fn street_furniture_leaves_the_road_clear() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        for vertex in &mesh.vertices {
            let [x, y, z] = vertex.position;
            if (0.05..4.2).contains(&y) {
                let p = Vec2::new(x, z);
                assert!(
                    !route.road.iter().any(|&tri| contains(tri, p)),
                    "Hindernis auf der Straße bei {p}"
                );
            }
        }
        // Bank am Start, Parkbank am Esterházypark, Leuchte, Straßentafel und U-Bahn-Zugang.
        for (x, z, low, high) in [
            (6.05, 18.44, 0.3, 1.1),
            (236.99, 381.64, 0.3, 1.1),
            (-4.09, 10.1, 5.5, 8.),
            (85., 347., 2.2, 3.8),
            (109., 358., 3.4, 5.),
        ] {
            let point = Vec2::new(x, z);
            assert!(
                mesh.vertices.iter().any(|v| {
                    let [px, y, pz] = v.position;
                    (low..high).contains(&y) && point.distance(Vec2::new(px, pz)) < 1.5
                }),
                "Einrichtung fehlt bei {point}"
            );
        }
    }
}
