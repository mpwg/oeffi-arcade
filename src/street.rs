//! Standortbezogene Details im Korridor des 13A. Quellen in assets/QUELLEN.md.
use crate::{
    mesh::{LIT, Mesh, xyz},
    route::Route,
};
use glam::{Vec2, Vec3};

const STEEL: u32 = 0x454947;
const ENAMEL: u32 = 0x133875;

pub fn dress(mesh: &mut Mesh, route: &Route) {
    vegetation(mesh, route);
    // Schutzwege aus der Flächen-MZK. Jeweils die beiden Enden der
    // Querungsachse plus Breite in Metern, bis knapp vor den Randstein.
    for (a, b, width) in [
        ((-4.9, -27.2), (0.5, -27.4), 3.7),
        ((71.9, 339.0), (77.35, 336.45), 4.4),
        ((78.35, 351.85), (83.40, 349.05), 5.65),
        ((93.05, 382.35), (100.88, 378.55), 3.55),
        ((105.55, 362.6), (105.90, 368.1), 6.7),
        ((367.25, 409.25), (371.25, 407.84), 4.5),
        ((363.37, 415.67), (361.30, 426.5), 4.0),
        ((375.85, 410.29), (378.0, 419.02), 4.0),
        ((367.02, 429.2), (373.54, 427.46), 3.95),
    ] {
        crossing(mesh, a.into(), b.into(), width);
    }

    // Ausgewählte kartierte Sitzbänke. Die Lehne zeigt von der Fahrbahn weg.
    for (x, z) in [
        (4.22, -6.78),
        (4.27, -4.29),
        (4.77, 6.64),
        (6.05, 18.44),
        (7.07, 64.01),
        (8.62, 84.06),
        (0.79, 95.35),
        (12.56, 116.2),
        (16.46, 144.28),
        (21.16, 217.84),
        (29.98, 204.48),
        (42.33, 247.42),
        (52.02, 276.24),
        (54.86, 282.75),
        (92.06, 356.12),
        (77.5, 361.96),
        (87.7, 353.37),
        (223.84, 380.9),
        (228.85, 381.04),
        (236.99, 381.64),
        (253.09, 382.54),
        (302.12, 392.15),
        (321.98, 393.34),
        (337.51, 394.33),
    ] {
        let p = Vec2::new(x, z);
        let (s, side) = route.project(p);
        let axis = route.frame(s).1 * side.signum();
        bench(mesh, p, axis);
    }

    // Auf dem Gehsteig gesetzte Leuchten mit kurzem Ausleger zur Fahrbahn.
    for (x, z) in [
        (-4.09, 10.1),
        (-0.73, 78.01),
        (8.45, 145.63),
        (23.79, 212.14),
        (40.48, 242.66),
        (43.85, 277.47),
        (63.92, 305.94),
        (71.35, 339.85),
        (93.1, 361.88),
        (125.33, 370.16),
        (159.85, 362.64),
        (227.72, 367.73),
        (295.51, 372.71),
        (364.57, 382.83),
        (375.17, 451.47),
    ] {
        let foot = Vec2::new(x, z);
        let (s, _) = route.project(foot);
        lamp(mesh, foot, (route.frame(s).0 - foot).normalize());
    }

    for (x, z, name) in [
        (7.0, 40.0, "7. NEUBAUGASSE"),
        (85., 347., "6. MARIAHILFER STRASSE"),
        (96., 360., "6. SCHADEKGASSE"),
        (376.0, 432.0, "6. KAUNITZGASSE"),
    ] {
        let p = Vec2::new(x, z);
        let along = route.frame(route.project(p).0).1;
        plaque(mesh, p, along, name);
    }

    // Station Neubaugasse. Die Kuben stehen vor den jeweiligen Ausgängen.
    subway(mesh, Vec2::new(109.09, 358.3));
    subway(mesh, Vec2::new(119., 315.));
}

// Materialkennungen für die Blatt- und Grasstruktur in der Stadtansicht.
const LEAF: u32 = 6 << 24;
const GRASS: u32 = 7 << 24;

#[derive(serde::Deserialize)]
struct Greenery {
    grass: Vec<[Vec2; 3]>,
    trees: Vec<Tree>,
}

#[derive(serde::Deserialize)]
struct Tree {
    index: usize,
    height: f32,
    radius: f32,
    trunk: f32,
    offset: Vec2,
}

fn vegetation(mesh: &mut Mesh, route: &Route) {
    let survey: Greenery = serde_json::from_str(include_str!("../assets/gruen.json"))
        .expect("Wiener Baumkataster und Grünflächen");
    for [a, b, c] in survey.grass {
        mesh.tri(
            xyz(a, -0.009),
            xyz(b, -0.009),
            xyz(c, -0.009),
            GRASS | 0x83945b,
        );
    }
    for tree in survey.trees {
        tree.grow(mesh, route.trees[tree.index]);
    }
}

impl Tree {
    fn grow(&self, mesh: &mut Mesh, root: Vec2) {
        // Stabiler Wuchs bei jedem Kartenaufbau, auch bei anderer Reihenfolge.
        let seed = root.x * 1.53 + root.y * 0.91;
        let h = self.height + 0.42 * seed.sin();
        let foliage = root + self.offset;
        let r = self.radius;
        let radius = self.trunk;
        let bark = if seed.sin() > 0. { 0x685649 } else { 0x574d40 };
        let lower = xyz(root, 0.12 * h);
        let fork = xyz(root + self.offset * 0.38, 0.36 * h);
        let stem = xyz(foliage, 0.65 * h);
        bough(mesh, xyz(root, -0.035), lower, radius * 1.38, radius, bark);
        bough(mesh, lower, fork, radius, radius * 0.76, bark);
        bough(mesh, fork, stem, radius * 0.76, radius * 0.32, bark);

        // Versetzte Astgabeln und sich überlappende Laubgruppen. Die äußeren
        // Blätter bleiben innerhalb des beim Import freigehaltenen Radius.
        let colors = [0x658442, 0x597c3c, 0x739045, 0x537333, 0x81964e];
        let tint = (seed.abs() * 17.) as usize;
        let branches = if h < 6. { 6 } else { 9 };
        for i in 0..branches {
            let phase = seed + 2.4 * i as f32;
            let direction = Vec2::from_angle(phase);
            let level = i as f32 / branches as f32;
            let spread = 0.51 + 0.07 * (phase * 1.3).sin();
            let tip = xyz(
                foliage + direction * r * spread,
                h * (0.565 + 0.27 * level + 0.027 * phase.sin()),
            );
            let start = fork.lerp(stem, level * 0.69);
            let elbow = start.lerp(tip, 0.45) + xyz(direction.perp() * r * 0.09, 0.);
            let width = radius * (0.36 - 0.18 * level);
            bough(mesh, start, elbow, width, width * 0.62, bark);
            bough(mesh, elbow, tip, width * 0.62, width * 0.14, bark);
            let span = r * (0.99 - spread);
            let size = Vec3::new(span, h * (0.145 + 0.024 * phase.cos()), span);
            leaves(mesh, tip, size, phase, colors[(i + tint) % colors.len()]);
        }
        leaves(
            mesh,
            xyz(foliage, h * 0.715),
            Vec3::new(r * 0.72, h * 0.236, r * 0.72),
            seed,
            0x537637,
        );
        leaves(
            mesh,
            xyz(foliage, h * 0.84),
            Vec3::new(r * 0.60, h * 0.16, r * 0.60),
            seed + 1.,
            colors[tint % colors.len()],
        );
    }
}

/// Stamm und Äste verjüngen sich zur Spitze hin.
fn bough(mesh: &mut Mesh, start: Vec3, end: Vec3, base: f32, tip: f32, color: u32) {
    let axis = (end - start).normalize();
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    let mut prev = x;
    for i in 1..=5 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 5.).sin_cos();
        let radial = c * x + s * y;
        mesh.quad(
            start + prev * base,
            start + radial * base,
            end + radial * tip,
            end + prev * tip,
            color,
        );
        prev = radial;
    }
}

/// Drei unregelmäßige, gegeneinander verdrehte Ringe pro Laubgruppe.
fn leaves(mesh: &mut Mesh, center: Vec3, size: Vec3, seed: f32, color: u32) {
    let mut previous = [center - Vec3::Y * size.y; 6];
    for (layer, (elevation, radius)) in [(-0.56, 0.83), (0., 1.), (0.61, 0.78)]
        .into_iter()
        .enumerate()
    {
        let ring = std::array::from_fn::<_, 6, _>(|i| {
            let angle = seed + i as f32 * std::f32::consts::FRAC_PI_3 + layer as f32 * 0.41;
            let jitter = (angle * 17.73 + seed).sin();
            let scale = radius * (0.91 + 0.09 * jitter);
            center + xyz(Vec2::from_angle(angle) * scale, elevation + jitter * 0.14) * size
        });
        for i in 0..6 {
            let next = (i + 1) % 6;
            if layer == 0 {
                mesh.tri(previous[i], ring[i], ring[next], LEAF | color);
            } else {
                mesh.quad(
                    previous[i],
                    ring[i],
                    ring[next],
                    previous[next],
                    LEAF | color,
                );
            }
            if layer == 2 {
                mesh.tri(ring[i], center + Vec3::Y * size.y, ring[next], LEAF | color);
            }
        }
        previous = ring;
    }
}

fn crossing(mesh: &mut Mesh, a: Vec2, b: Vec2, width: f32) {
    let count = a.distance(b).round();
    let step = (b - a) / count;
    let across = step * 0.25;
    let along = step.perp().normalize() * (width * 0.5);
    for stripe in 0..count as usize {
        let center = a + step * (stripe as f32 + 0.5);
        let p = |v| xyz(center + v, 0.011);
        mesh.quad(
            p(-across - along),
            p(-across + along),
            p(across + along),
            p(across - along),
            0xe2dfd0,
        );
    }
}

fn bench(mesh: &mut Mesh, p: Vec2, axis: Vec2) {
    let depth = axis.perp();
    let angle = axis.y.atan2(axis.x);
    for side in [-0.62, 0.62] {
        let leg = p + axis * side;
        mesh.cuboid(xyz(leg, 0.19), Vec3::new(0.095, 0.45, 0.44), angle, STEEL);
        mesh.cuboid(
            xyz(leg + depth * 0.27, 0.62),
            Vec3::new(0.065, 0.56, 0.06),
            angle,
            STEEL,
        );
    }
    for i in 0..4 {
        let wood = if i % 2 == 0 { 0x915533 } else { 0xae6f44 };
        let place = p + depth * (i as f32 * 0.13 - 0.195);
        mesh.cuboid(
            xyz(place, 0.436),
            Vec3::new(1.85, 0.055, 0.113),
            angle,
            wood,
        );
        if i < 3 {
            mesh.cuboid(
                xyz(p + depth * 0.21, 0.60 + i as f32 * 0.125),
                Vec3::new(1.85, 0.105, 0.055),
                angle,
                wood,
            );
        }
    }
}

fn lamp(mesh: &mut Mesh, p: Vec2, toward: Vec2) {
    let cap = xyz(p, 6.35);
    let end = xyz(p + toward * 1.65, 6.85);
    mesh.cylinder(xyz(p, -0.05), cap, 0.063, 8, STEEL);
    mesh.cylinder(xyz(p, -0.05), xyz(p, 0.65), 0.105, 8, STEEL);
    mesh.cylinder(cap, end, 0.04, 6, STEEL);
    let angle = toward.y.atan2(toward.x);
    mesh.cuboid(end, Vec3::new(0.8, 0.14, 0.36), angle, 0x67696a);
    mesh.cuboid(
        end - Vec3::Y * 0.09,
        Vec3::new(0.7, 0.065, 0.3),
        angle,
        LIT | 0xf4eada,
    );
}

fn plaque(mesh: &mut Mesh, p: Vec2, along: Vec2, name: &str) {
    let angle = along.x.atan2(-along.y);
    let right = xyz(along.perp(), 0.);
    let back = xyz(along, 0.);
    let center = xyz(p, 2.72);
    let width = (6 * name.len() - 1) as f32 * 0.014;
    mesh.cylinder(xyz(p, -0.05), center, 0.036, 7, 0x747575);
    for (depth, margin, color) in [
        (0., 0.17, ENAMEL),
        (0.014, 0.137, 0xeaeae6),
        (0.023, 0.115, ENAMEL),
    ] {
        mesh.cuboid(
            center - back * depth,
            Vec3::new(width + margin, 0.15 + margin, 0.02),
            angle,
            color,
        );
    }
    mesh.text(
        center - back * 0.036 - right * width * 0.5 + Vec3::Y * 0.081,
        right * 0.014,
        -Vec3::Y * 0.023,
        name,
        0xf8f8ef,
    );
}

fn subway(mesh: &mut Mesh, p: Vec2) {
    mesh.cylinder(xyz(p, -0.05), xyz(p, 3.8), 0.084, 10, 0x8c9399);
    mesh.cuboid(xyz(p, 4.35), Vec3::splat(1.2), 0., 0x134e9a);
    for normal in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        let right = Vec3::Y.cross(normal);
        let center = xyz(p, 4.35) + normal * 0.606;
        mesh.text(
            center - right * 0.388 + Vec3::Y * 0.463,
            right * 0.155,
            -Vec3::Y * 0.132,
            "U",
            LIT | 0xffffff,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            "Dreiecksbudget für das Straßenbild überschritten"
        );
    }

    #[test]
    fn grass_covers_the_esterhazypark_and_all_greenery_stays_off_the_asphalt() {
        let route = Route::vienna();
        let mut mesh = Mesh::default();
        dress(&mut mesh, &route);
        let mut park = false;
        for tri in mesh.vertices.as_chunks::<3>().0 {
            if !matches!(tri[0].color >> 24, 6 | 7) {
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
            if !triangle
                .iter()
                .all(|v| (0.001..0.05).contains(&v.position[1]))
            {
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
