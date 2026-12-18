// SPDX-License-Identifier: GPL-3.0-or-later
//! Standortbezogene Details im Korridor des 13A. Quellen in assets/QUELLEN.md.
use crate::{
    mesh::{LIT, Mesh, xyz},
    route::Route,
};
use glam::{Vec2, Vec3};

const STEEL: u32 = 0x454947;
const ENAMEL: u32 = 0x133875;

pub fn dress(mesh: &mut Mesh, route: &Route) {
    dress_scene(mesh, route, Detail::Full);
}

/// Dieselben Standorte mit vereinfachten Ästen und geschlossenem Laub.
pub fn dress_light(mesh: &mut Mesh, route: &Route) {
    dress_scene(mesh, route, Detail::Light);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Detail {
    Full,
    Light,
}

fn dress_scene(mesh: &mut Mesh, route: &Route, detail: Detail) {
    vegetation(mesh, route, detail);
    for &(a, b, width) in &route.crossings {
        crossing(mesh, a, b, width);
    }
    for &foot in &route.lamps {
        let (s, _) = route.project(foot);
        lamp(mesh, foot, (route.frame(s).0 - foot).normalize());
    }

    // Poller entlang der Gehsteigkanten an der Siebensterngasse und
    // der Einmündung in die Kaunitzgasse. Die Schutzwege bleiben frei.
    for (x, z) in [
        (2.43, -8.7),
        (2.55, -6.3),
        (2.67, -3.9),
        (2.8, -1.5),
        (359.2, 379.96),
        (361.9, 380.9),
        (366., 385.),
        (359.7, 390.5),
        (360.55, 393.),
        (361.4, 395.5),
        (362.25, 398.),
    ] {
        bollard(mesh, Vec2::new(x, z));
    }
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
const SPRIG: u32 = 8 << 24;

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

fn vegetation(mesh: &mut Mesh, route: &Route, detail: Detail) {
    let survey: Greenery = serde_json::from_str(if route.is_full() {
        include_str!("../assets/13a-gruen.json")
    } else {
        include_str!("../assets/gruen.json")
    })
    .expect("Wiener Baumkataster und Grünflächen");
    for [a, b, c] in survey.grass {
        mesh.tri(
            xyz(a, -0.009),
            xyz(b, -0.009),
            xyz(c, -0.009),
            GRASS | 0x74864a,
        );
        if detail == Detail::Full {
            let center = (a + b + c) / 3.;
            let (s, _) = route.project(center);
            if center.distance(route.frame(s).0) < 8. {
                ground_cover(mesh, a, b, c);
            }
        }
    }
    for tree in survey.trees {
        let root = route.trees[tree.index];
        tree.grow(mesh, root, detail);
        if detail == Detail::Full {
            let (s, _) = route.project(root);
            let (p, along) = route.frame(s);
            if p.distance(root) < 12. {
                tree.planting(mesh, root, along);
            }
        }
    }
}

fn ground_cover(mesh: &mut Mesh, a: Vec2, b: Vec2, c: Vec2) {
    let area = (b - a).perp_dot(c - a).abs() * 0.5;
    // Gleichmäßig über die eingelesenen Dreiecke verteilen. Der Import
    // lässt 18 cm bis zur Straße frei, die Büschel reichen 15 cm weit.
    for i in 0..((area * 3.) as usize).min(40) {
        let t = i as f32 + 0.5;
        let u = (t * 0.75488).fract().sqrt();
        let v = (t * 0.56984).fract();
        let p = a.lerp(b.lerp(c, v), u);
        let base = xyz(p, -0.009);
        let w = xyz(Vec2::from_angle(t * 2.4) * 0.15, 0.);
        let top = base + Vec3::Y * (0.18 + 0.13 * v);
        let color = [0x78813b, 0x576a36, 0x84934a][i % 3];
        mesh.leaf_card(base - w, base + w, top + w, top - w, SPRIG | color);
    }
}

impl Tree {
    fn grow(&self, mesh: &mut Mesh, root: Vec2, detail: Detail) {
        let seed = root.x * 1.53 + root.y * 0.91;
        let h = self.height + 0.42 * seed.sin();
        let foliage = root + self.offset;
        let r = self.radius;
        let radius = self.trunk;
        let bark = if seed.sin() > 0. { 0x665649 } else { 0x52483d };
        let base = (h * 0.4).clamp(1.95, 4.2);
        let crown = h - base;
        let lower = xyz(root, base * 0.24);
        let fork = xyz(root + self.offset * 0.2, base);
        let stem = xyz(foliage, base + crown * 0.81);
        let sides = if detail == Detail::Full { 7 } else { 4 };
        taper(
            mesh,
            xyz(root, -0.035),
            lower,
            radius * 1.38,
            radius,
            sides,
            bark,
        );
        taper(mesh, lower, fork, radius, radius * 0.76, sides, bark);
        taper(mesh, fork, stem, radius * 0.76, radius * 0.14, sides, bark);

        // Versetzte Astgabeln. Im Sparmodus erreicht nur ein Ast pro
        // Laubgruppe die geschlossene Krone, ganz ohne Alpha-Test.
        let tiers = if h < 6. { 5 } else { 7 };
        let branches = if detail == Detail::Full {
            tiers + 3
        } else {
            tiers
        };
        let colors = [0x597334, 0x657d39, 0x526b35, 0x70863d, 0x455f31];
        let tint = (seed.abs() * 17.) as usize;
        for i in 0..=branches {
            let phase = seed + 2.4 * i as f32;
            let direction = Vec2::from_angle(phase);
            let level = i as f32 / branches as f32;
            let spread = 0.46 + 0.09 * (phase * 1.3).sin() - 0.1 * level.powi(3);
            let tip = if i == branches {
                stem
            } else {
                xyz(
                    foliage + direction * r * spread,
                    base + crown * (0.23 + 0.57 * level + 0.045 * phase.sin()),
                )
            };
            let start = fork.lerp(stem, level * 0.7);
            let width = radius * (0.41 - 0.2 * level);
            let color = colors[(i + tint) % colors.len()];
            if detail == Detail::Light {
                if i < branches {
                    taper(mesh, start, tip, width, width * 0.12, 3, bark);
                }
                let span = r * (0.98 - spread);
                leaves(mesh, tip, span, crown * 0.19, phase, color);
                continue;
            }
            if i < branches {
                let elbow = start.lerp(tip, 0.53) + xyz(direction.perp() * r * 0.1, -0.06 * crown);
                let twig = tip + xyz(direction.perp() * r * 0.19, -0.085 * crown);
                taper(mesh, start, elbow, width, width * 0.62, 3, bark);
                taper(mesh, elbow, tip, width * 0.62, width * 0.14, 3, bark);
                taper(mesh, elbow, twig, width * 0.37, width * 0.09, 3, bark);
            }
            // Kleinere, dunkle Kerne bleiben hinter den durchbrochenen
            // Zweigen. Die äußeren Blattspitzen fangen direktes Licht.
            leaves(mesh, tip, r * 0.225, crown * 0.115, phase, 0x425c30);
            sprigs(mesh, tip, foliage, r, crown, phase, color);
        }
    }

    fn planting(&self, mesh: &mut Mesh, root: Vec2, along: Vec2) {
        // Die Baumscheibe bleibt auch bei stark versetzter Krone auf
        // dem Gehsteig. Den Boden knapp über die Grasfläche setzen.
        let bed = (self.radius - self.offset.length()).clamp(0.31, 0.74);
        if bed < self.trunk * 1.5 {
            return;
        }
        let center = xyz(root, -0.002);
        let mut last = along;
        for i in 1..=12 {
            let radial = along.rotate(Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6));
            let rim = |dir| center + xyz(dir * bed, 0.);
            let soil = if i % 3 == 0 { 0x5d503b } else { 0x69573f };
            mesh.tri(center, rim(radial), rim(last), soil);
            let plant = center + xyz(radial * bed * 0.72, 0.);
            let w = xyz(radial.perp() * 0.16, 0.);
            let growth = xyz(radial * 0.09, 0.21 + 0.09 * (i as f32 + root.y).sin());
            mesh.leaf_card(
                plant - w,
                plant + w,
                plant + w + growth,
                plant - w + growth,
                SPRIG | 0x758840,
            );
            last = radial;
        }
        if self.height < 6. && bed > 0.5 {
            for side in [-0.4, 0.4] {
                let p = root + along * side;
                mesh.cylinder(xyz(p, -0.025), xyz(p, 1.53), 0.04, 6, 0x987754);
                mesh.cylinder(
                    xyz(p, 1.4),
                    xyz(root + self.offset * 0.13, 1.4),
                    0.021,
                    4,
                    0x433c33,
                );
            }
        }
    }
}

/// Stamm und Äste verjüngen sich zur Spitze hin.
fn taper(mesh: &mut Mesh, start: Vec3, end: Vec3, base: f32, tip: f32, sides: usize, color: u32) {
    let axis = (end - start).normalize();
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    let mut prev = x;
    for i in 1..=sides {
        let (s, c) = (i as f32 * std::f32::consts::TAU / sides as f32).sin_cos();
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

fn leaves(mesh: &mut Mesh, center: Vec3, span: f32, height: f32, seed: f32, color: u32) {
    let ring = std::array::from_fn::<_, 5, _>(|i| {
        let angle = seed + i as f32 * std::f32::consts::TAU / 5.;
        center
            + xyz(
                Vec2::from_angle(angle) * span,
                (angle * 7.3).sin() * height * 0.35,
            )
    });
    let rise = Vec3::Y * height;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        mesh.tri(a, b, center - rise, LEAF | color);
        mesh.tri(a, center + rise, b, LEAF | color);
    }
}

fn sprigs(
    mesh: &mut Mesh,
    tip: Vec3,
    center: Vec2,
    radius: f32,
    crown: f32,
    seed: f32,
    color: u32,
) {
    for i in 0..14 {
        let angle = seed + i as f32 * 2.4;
        let dir = Vec2::from_angle(angle);
        let jitter = (angle * 5.17).sin();
        let base = tip
            + xyz(
                dir * radius * (0.19 + jitter * 0.08),
                crown * (0.017 * i as f32 - 0.21),
            );
        let width = xyz(
            dir.perp() * radius * (0.30 + 0.055 * jitter),
            crown * 0.045 * (angle * 9.31).sin(),
        );
        let rise = xyz(
            dir * radius * (0.24 + 0.08 * jitter),
            crown * (0.19 - jitter * 0.04),
        );
        // Der gesamte Zweig bleibt innerhalb der beim Import freigehaltenen
        // Krone, auch an schmalen Verkehrsinseln.
        let clip = |p: Vec3| {
            let d = Vec2::new(p.x, p.z) - center;
            xyz(center + d.clamp_length_max(radius), p.y)
        };
        mesh.leaf_card(
            clip(base - width),
            clip(base + width),
            clip(base + width + rise),
            clip(base - width + rise),
            SPRIG | color,
        );
    }
}

fn bollard(mesh: &mut Mesh, p: Vec2) {
    let at = |h| xyz(p, h);
    taper(mesh, at(-0.035), at(0.75), 0.084, 0.062, 8, 0x373d40);
    taper(mesh, at(0.75), at(0.81), 0.062, 0.062, 8, 0xd1d2c8);
    mesh.cylinder(at(0.81), at(0.87), 0.065, 8, 0x343a3d);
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
    let at = |d, h| xyz(p + toward * d, h);
    let metal = 0x606766;
    let sleeve = at(0., 0.72);
    let shoulder = at(0., 6.08);
    let bend = at(0.13, 6.44);
    let neck = at(0.48, 6.67);
    taper(mesh, at(0., -0.05), sleeve, 0.116, 0.104, 8, STEEL);
    mesh.cylinder(sleeve, at(0., 0.774), 0.108, 8, 0x88908e);
    taper(mesh, sleeve, shoulder, 0.085, 0.05, 8, metal);
    for (a, b) in [(shoulder, bend), (bend, neck), (neck, at(1.48, 6.84))] {
        mesh.cylinder(a, b, 0.049, 6, metal);
    }

    // Gewölbter Kopf mit umlaufendem Schirm und ebener Streuscheibe.
    let base = at(1.69, 6.74);
    let top = at(1.6, 6.95);
    let mut previous = xyz(toward * 0.39, 0.);
    for i in 1..=10 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
        let next = xyz(toward * (c * 0.39) + toward.perp() * (s * 0.18), 0.);
        let a = base + previous + Vec3::Y * 0.075;
        let b = base + next + Vec3::Y * 0.075;
        mesh.tri(a, top, b, metal);
        mesh.quad(a, b, base + next * 0.87, base + previous * 0.87, STEEL);
        mesh.tri(
            base,
            base + previous * 0.87,
            base + next * 0.87,
            LIT | 0xf1e8d7,
        );
        previous = next;
    }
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
    fn crown_edges_are_cutouts_and_stay_within_the_surveyed_clearance() {
        let route = Route::vienna();
        let survey: Greenery = serde_json::from_str(include_str!("../assets/gruen.json")).unwrap();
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
        let survey: Greenery = serde_json::from_str(include_str!("../assets/gruen.json")).unwrap();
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
