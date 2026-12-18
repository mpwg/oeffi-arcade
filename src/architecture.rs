// SPDX-License-Identifier: GPL-3.0-or-later
use glam::{Vec2, Vec3};
use oeffi_arcade::{
    mesh::{GLASS, LIT, Mesh, xyz},
    route::{Building, Route},
};

mod shop;
mod style;
use anyhow::Context;
use std::{path::Path, sync::OnceLock};
use style::Architecture;

static STYLE: OnceLock<Architecture> = OnceLock::new();

/// Eine explizite Gestaltung gilt für die gesamte Fahrt und alle Grafikprofile.
pub fn load(path: &Path) -> anyhow::Result<()> {
    let source = std::fs::read_to_string(path).with_context(|| {
        format!(
            "Architekturdatei „{}“ konnte nicht gelesen werden",
            path.display()
        )
    })?;
    let data = style::parse(&source)
        .with_context(|| format!("Ungültige Architekturdatei „{}“", path.display()))?;
    STYLE
        .set(data)
        .map_err(|_| anyhow::anyhow!("Nur eine Architekturdatei pro Start möglich"))
}

fn current_style() -> &'static Architecture {
    STYLE.get_or_init(|| {
        style::parse(style::SOURCE).expect("Ungültige Fassadendaten in assets/architektur.json")
    })
}

pub fn build_light(m: &mut Mesh, house: &Building, route: &Route) {
    building(m, house, route, true, current_style());
}

pub fn build(m: &mut Mesh, house: &Building, route: &Route) {
    building(m, house, route, false, current_style());
}

fn building(m: &mut Mesh, house: &Building, route: &Route, light: bool, style: &Architecture) {
    let l = &house.base;
    if l.len() < 3 {
        return;
    }
    let h = house.height.max(2.);
    let mid = l.iter().copied().sum::<Vec2>() / l.len() as f32;
    let id = ((mid.x + mid.y * 3.).abs() * 5.) as usize;
    let facade = &style.facade;
    let wall = facade.walls.color(id);
    let modern = house.modern_style();
    let floors = f32::from(house.storeys());
    // Die Umlaufrichtung des Grundrisses entscheidet, auf welcher Seite
    // der Wand die Straße liegen kann. So bleiben Hofseiten geschlossen.
    let winding = l
        .iter()
        .zip(l.iter().cycle().skip(1))
        .map(|(&a, &b)| (a - mid).perp_dot(b - mid))
        .sum::<f32>()
        .signum();
    let mut coords = Vec::with_capacity(l.len() * 2);
    for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
        coords.extend([f64::from(a.x), f64::from(a.y)]);
        let w = a.distance(b);
        if w < 0.01 {
            continue;
        }
        let center = (a + b) * 0.5;
        let (s, _) = route.project(center);
        let from_street = route.frame(s).0 - center;
        let span = (b - a) / w;
        let outward = -winding * span.perp();
        let detailed = w > 3.7
            && from_street.length() < 24.
            && outward.dot(from_street) > 1.2
            && route.clear_view(center + from_street, center + outward * 0.15) >= 1.;
        let bays = (w / if modern {
            facade.modern_bay_m
        } else {
            facade.historic_bay_m
        })
        .round()
        .max(1.);
        let first = if detailed && h >= 6.5 && floors >= 2. {
            (h / floors + facade.ground_floor_extra_m)
                .clamp(facade.ground_floor_min_m, facade.ground_floor_max_m)
        } else {
            0.
        };
        if w < 1.6 {
            let (a, b) = (xyz(a, -0.1), xyz(b, -0.1));
            m.quad(a, b, b.with_y(h), a.with_y(h), wall);
        } else {
            m.facade(
                xyz(a, first - 0.1),
                xyz(b, first - 0.1),
                h + 0.1 - first,
                bays,
                floors - f32::from(first > 0.),
                wall | if modern { 8 << 24 } else { 0 },
            );
        }
        if first > 0. {
            let f = Front {
                style,
                mid: xyz(center, 0.),
                right: xyz(-span * winding, 0.),
                out: xyz(outward, 0.),
                width: w,
            };
            if light {
                f.shop_light(m, first, id, wall);
                continue;
            }
            let clearance = [a, b, center]
                .iter()
                .map(|&p| {
                    let (s, _) = route.project(p);
                    p.distance(route.frame(s).0)
                })
                .fold(f32::INFINITY, f32::min);
            f.shop(m, first, id, wall, clearance > 4.65);
            // Die Fenster im Shader beginnen bereits 10 cm unter dem Gesims.
            let step = (h + 0.1 - first) / (floors - 1.);
            for k in 0..house.storeys() - 1 {
                let y = first - 0.1 + step * f32::from(k);
                if k > 0 {
                    f.block(m, (0., y - 0.06, 0.07), (w, 0.09, 0.18), facade.cornice.0);
                }
                if !modern && k < 3 {
                    f.windows(m, y, step, bays as usize, id, usize::from(k));
                }
            }
            f.block(
                m,
                (-w * 0.5 + 0.1, h * 0.5, 0.06),
                (0.094, h, 0.11),
                facade.downpipe.0,
            );
        }
    }
    let roof_color = facade.roofs.color(id);
    // Triangulate concave outlines before raising their ridges. A fan from
    // the building's centroid could otherwise close over courtyards or streets.
    let Ok(indices) = earcutr::earcut(&coords, &[], 2) else {
        return;
    };
    let triangles = indices.as_chunks::<3>().0;
    let convex = l.iter().enumerate().all(|(i, a)| {
        let d = l[(i + 1) % l.len()] - *a;
        (mid - *a).perp_dot(d) * (l[(i + 2) % l.len()] - *a).perp_dot(d) >= 0.
    });
    let roof = h + house.roof;
    if convex && house.roof > 0.3 {
        for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
            m.tri(xyz(a, h), xyz(b, h), xyz(mid, roof), roof_color);
        }
    } else {
        for face in triangles {
            let [a, b, c] = face.map(|i| xyz(l[i], roof));
            m.tri(a, b, c, roof_color);
        }
        if house.roof > 0. {
            for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
                m.quad(xyz(a, h), xyz(b, h), xyz(b, roof), xyz(a, roof), roof_color);
            }
        }
    }
}

struct Front<'a> {
    style: &'a Architecture,
    mid: Vec3,
    right: Vec3,
    out: Vec3,
    width: f32,
}
impl Front<'_> {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.mid + self.right * x + Vec3::Y * y + self.out * z
    }
    fn block(&self, m: &mut Mesh, (x, y, z): (f32, f32, f32), (w, h, d): (f32, f32, f32), c: u32) {
        m.prism(
            self.at(x, y, z),
            self.right * (w * 0.5),
            self.out * (d * 0.5),
            h,
            c,
        );
    }
    fn panel(&self, m: &mut Mesh, (x, y, z): (f32, f32, f32), w: f32, h: f32, color: u32) {
        let a = self.at(x - w * 0.5, y - h * 0.5, z);
        let b = a + self.right * w;
        m.quad(a, b, b + Vec3::Y * h, a + Vec3::Y * h, color);
    }

    fn windows(&self, m: &mut Mesh, y: f32, step: f32, bays: usize, id: usize, level: usize) {
        let bay = self.width / bays as f32;
        let facade = &self.style.facade;
        let stone = facade.stone.color(id);
        let sill = y + step * facade.sill_height_ratio;
        let lintel = y + step * facade.lintel_height_ratio;
        let ornate = level == 0 && !id.is_multiple_of(5);
        for i in 0..bays {
            let x = -self.width * 0.5 + bay * (i as f32 + 0.5);
            self.block(
                m,
                (x, sill, 0.10),
                (bay * facade.sill_width_ratio, 0.12, 0.22),
                stone,
            );
            self.block(
                m,
                (x, lintel, 0.08),
                (bay * facade.lintel_width_ratio, 0.145, 0.18),
                stone,
            );
            if ornate {
                for sign in [-1., 1.] {
                    let side = x + sign * bay * facade.jamb_offset_ratio;
                    self.block(
                        m,
                        (side, (sill + lintel) * 0.5, 0.035),
                        (bay * facade.jamb_width_ratio, lintel - sill, 0.08),
                        stone,
                    );
                    self.block(
                        m,
                        (side, lintel - 0.11, 0.09),
                        (bay * 0.085, 0.18, 0.19),
                        stone,
                    );
                }
                self.block(m, (x, lintel + 0.10, 0.12), (bay * 0.81, 0.07, 0.26), stone);
                if id % 3 == 1 {
                    let a = self.at(x - bay * 0.39, lintel + 0.13, 0.16);
                    let b = self.at(x + bay * 0.39, lintel + 0.13, 0.16);
                    let peak = self.at(x, lintel + step * facade.pediment_height_ratio, 0.16);
                    m.tri(a, b, peak, stone);
                    for p in [a, b] {
                        m.quad(p, peak, peak - self.out * 0.16, p - self.out * 0.16, stone);
                    }
                }
            }
            if level < 2 && (id + 7 * i + 3 * level).is_multiple_of(9) {
                self.flowers(m, x, sill + 0.06, id + i);
            }
        }
    }

    fn flowers(&self, m: &mut Mesh, x: f32, y: f32, seed: usize) {
        let pot = self.style.flowers.pots.color(seed);
        self.block(m, (x, y + 0.095, 0.15), (1.32, 0.19, 0.25), pot);
        self.block(m, (x, y + 0.18, 0.15), (1.38, 0.045, 0.29), pot);
        // Sich überlappende, leicht herabhängende Geranientriebe.
        for i in 0..17 {
            let k = seed + i * 13;
            let root = self.at(x - 0.59 + i as f32 * 0.074, y + 0.18, 0.21);
            let u = self.right * 0.09;
            let stem = self.out * (0.14 + 0.023 * (k % 5) as f32)
                + Vec3::Y * (0.19 - 0.073 * (k % 7) as f32);
            let tip = root + stem;
            let crown = root + stem * 0.56 + Vec3::Y * 0.145;
            let green = self.style.flowers.leaves.color(k);
            m.quad(root - u, root + u, crown + u, crown - u, green);
            m.tri(crown - u, crown + u, tip, green);
            let bloom = self.style.flowers.blooms.color(k / 2);
            let center = crown + self.out * 0.02;
            m.quad(
                center - u * 0.65,
                center + Vec3::Y * 0.065,
                center + u * 0.65,
                center - Vec3::Y * 0.072,
                bloom,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn townhouse() -> Building {
        serde_json::from_str(
            r#"{"base":[[6,4],[12,4],[12,16],[6,16]],"height":15,"roof":3,"year":1890,"floors":4}"#,
        )
        .unwrap()
    }

    #[test]
    fn both_profiles_take_their_colors_and_shops_from_the_resource() {
        let mut input: serde_json::Value = serde_json::from_str(style::SOURCE).unwrap();
        input["facade"]["walls"] = json!(["#123456"]);
        input["facade"]["roofs"] = json!(["#FEDCBA"]);
        input["facade"]["historic_bay_m"] = json!(6.0);
        input["facade"]["sill_width_ratio"] = json!(0.70);
        input["shops"] =
            json!([{"name":"KIOSK","color":"#EF12CD","display":"flowers","awning":false}]);
        let style = style::parse(&input.to_string()).unwrap();
        let mut route = Route::vienna();
        route.buildings.clear();
        let house = townhouse();
        for light in [true, false] {
            let mut mesh = Mesh::default();
            building(&mut mesh, &house, &route, light, &style);
            if !light {
                // Zwei Achsen auf zwölf Metern. Der erste Sims endet bei
                // 4 m + 3 m + 0,35 × 6 m = 9,10 m.
                assert!(mesh.vertices.iter().any(|v| {
                    let [x, y, z] = v.position;
                    x < 5.84 && (4.4..4.64).contains(&y) && (z - 9.10).abs() < 0.001
                }));
            }
            for expected in [0x05123456, 0xfedcba, 0xef12cd] {
                assert!(
                    mesh.vertices.iter().any(|v| v.color == expected),
                    "Farbe {expected:x} fehlt, light={light}"
                );
            }
        }
    }

    #[test]
    fn signs_only_face_the_street_regardless_of_polygon_winding() {
        let mut route = Route::vienna();
        route.buildings.clear();
        let mut house = townhouse();
        for _ in 0..2 {
            let mut mesh = Mesh::default();
            building(&mut mesh, &house, &route, false, &bakery());
            let mut signs = mesh.vertices.iter().filter(|v| v.color >> 24 == 1);
            assert!(signs.clone().any(|v| v.position[0] < 6.));
            assert!(
                signs.all(|v| v.position[0] < 7.),
                "Leuchtschrift an der Hofseite"
            );
            house.base.reverse();
        }
    }

    #[test]
    fn window_displays_have_recessed_glass() {
        let mut route = Route::vienna();
        route.buildings.clear();
        let mut mesh = Mesh::default();
        build(&mut mesh, &townhouse(), &route);
        assert!(mesh.vertices.iter().any(|v| {
            let [x, y, _] = v.position;
            v.color >> 24 == 4 && (6.2..6.9).contains(&x) && y < 3.
        }));
    }

    #[test]
    fn upper_sills_project_at_the_first_row_of_windows() {
        let mut route = Route::vienna();
        route.buildings.clear();
        let mut mesh = Mesh::default();
        build(&mut mesh, &townhouse(), &route);
        // Erste Fensterreihe, rund 50 cm über der Geschosskante bei 4,03 m.
        assert!(mesh.vertices.iter().any(|v| {
            let [x, y, z] = v.position;
            x < 5.84 && (4.4..4.64).contains(&y) && (7.0..13.0).contains(&z)
        }));
    }

    #[test]
    fn rear_buildings_skip_occluded_shop_details() {
        let mut route = Route::vienna();
        route.buildings = vec![townhouse()];
        let mut rear = townhouse();
        for p in &mut rear.base {
            p.x += 8.;
        }
        let mut mesh = Mesh::default();
        build(&mut mesh, &rear, &route);
        assert!(
            mesh.vertices
                .iter()
                .all(|v| !matches!(v.color >> 24, 1 | 4))
        );
    }

    fn bakery() -> Architecture {
        let mut style = style::parse(style::SOURCE).unwrap();
        style.shops = serde_json::from_value(
            json!([{"name":"CAFE","color":"#623525","display":"cakes","awning":true}]),
        )
        .unwrap();
        style
    }

    #[test]
    fn broad_front_keeps_a_separate_house_entrance_free_of_shop_awnings() {
        let front = Front {
            style: &bakery(),
            mid: Vec3::ZERO,
            right: Vec3::X,
            out: Vec3::Z,
            width: 16.,
        };
        let mut mesh = Mesh::default();
        front.shop(&mut mesh, 4.5, 6, 0xeadbc5, true);
        let mut cloth = mesh.vertices.iter().filter(|v| v.position[2] > 0.9);
        assert!(cloth.clone().any(|v| v.position[0] > 5.));
        assert!(
            cloth.all(|v| v.position[0] > -5.5),
            "Markise verdeckt das Haustor"
        );
    }

    #[test]
    fn pendant_wires_reach_the_window_transom() {
        let front = Front {
            style: &bakery(),
            mid: Vec3::ZERO,
            right: Vec3::X,
            out: Vec3::Z,
            width: 9.,
        };
        let mut mesh = Mesh::default();
        front.shop(&mut mesh, 4.5, 6, 0xeadbc5, true);
        // Unterkante des Querholzes liegt bei 2,65 m.
        assert!(mesh.vertices.as_chunks::<3>().0.iter().any(|tri| {
            tri.iter().all(|v| (v.position[2] + 0.15).abs() < 0.001)
                && tri.iter().any(|v| v.position[1] < 1.8)
                && tri.iter().any(|v| v.position[1] >= 2.65)
        }));
    }

    #[test]
    fn lightweight_street_keeps_signs_and_glass_with_fewer_vertices() {
        let route = Route::vienna();
        let geometry = |builder: fn(&mut Mesh, &Building, &Route)| {
            let mut mesh = Mesh::default();
            for house in &route.buildings {
                builder(&mut mesh, house, &route);
            }
            mesh
        };
        let full = geometry(build);
        let light = geometry(build_light);
        assert!(light.vertices.iter().any(|v| v.color >> 24 == 1));
        assert!(light.vertices.iter().any(|v| v.color >> 24 == 4));
        let (small, big) = (light.vertices.len(), full.vertices.len());
        eprintln!("Fassaden einschließlich Dächer: {small} bzw. {big} Eckpunkte");
        assert!(small * 2 < big);
    }
}
