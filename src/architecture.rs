// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::{Vec2, Vec3};
use oeffi_arcade::{
    mesh::{LIT, Mesh, xyz},
    route::{Building, Route},
};

mod frontage;
mod shop;
mod streetscape;
mod style;
use anyhow::Context;
use std::{path::Path, sync::OnceLock};
use style::Architecture;

static STYLE: OnceLock<Architecture> = OnceLock::new();

/// Eine explizite Gestaltung gilt für die gesamte Fahrt und alle Grafikprofile.
#[cfg(not(target_os = "android"))]
pub fn load(path: &Path) -> anyhow::Result<()> {
    let source = std::fs::read_to_string(path).with_context(|| {
        format!(
            "Architekturdatei „{}“ konnte nicht gelesen werden",
            path.display()
        )
    })?;
    register(path, &source)
}

fn register(path: &Path, source: &str) -> anyhow::Result<()> {
    let data = style::parse(source)
        .with_context(|| format!("Ungültige Architekturdatei „{}“", path.display()))?;
    shop::validate(&data)
        .with_context(|| format!("Ungültige Ladengestaltung in „{}“", path.display()))?;
    streetscape::validate()?;
    frontage::register()?;
    STYLE
        .set(data)
        .map_err(|_| anyhow::anyhow!("Nur eine Architekturdatei pro Start möglich"))
}

fn package_source() -> anyhow::Result<String> {
    String::from_utf8(oeffi_arcade::assets::read("architektur.json")?)
        .context("Ungültiges UTF-8 in architektur.json")
}

pub fn validate() -> anyhow::Result<()> {
    if STYLE.get().is_none() {
        register(
            &oeffi_arcade::assets::root().join("architektur.json"),
            &package_source()?,
        )?;
    }
    Ok(())
}

fn current_style() -> &'static Architecture {
    STYLE.get_or_init(|| {
        style::parse(&package_source().expect("architektur.json")).expect("Ungültige Fassadendaten")
    })
}

pub fn build_light(m: &mut Mesh, house: &Building, route: &Route) {
    building(m, house, route, true, 0, current_style());
}

pub fn build(m: &mut Mesh, house: &Building, route: &Route) {
    building(m, house, route, false, 3, current_style());
}

pub fn build_compact(m: &mut Mesh, house: &Building, route: &Route) {
    // Über den Auslagen nur die erste Fensterreihe plastisch ausführen.
    building(m, house, route, false, 1, current_style());
}

fn building(
    m: &mut Mesh,
    house: &Building,
    route: &Route,
    light: bool,
    window_rows: u8,
    style: &Architecture,
) {
    let l = &house.base;
    if l.len() < 3 {
        return;
    }
    let h = house.height.max(2.);
    let mid = l.iter().copied().sum::<Vec2>() / l.len() as f32;
    let id = ((mid.x + mid.y * 3.).abs() * 5.) as usize;
    let facade = &style.facade;
    let plan = streetscape::get();
    let area = plan.section(route, mid);
    let mut wall = facade
        .walls
        .color(area.map_or(id, |a| a.walls[id % a.walls.len()]));
    let modern = (route.donaustadt() && (!house.has_period() || house.balconies))
        || house.modern_style()
        || area.is_some_and(|s| h > s.modern_above);
    let detail = plan.details.iter().find(|d| d.matches(house));
    if let Some(item) = detail {
        wall = facade.walls.color(item.wall);
        item.place(m);
    }
    let residential =
        detail.is_none() && area.is_some_and(|s| ((id * 71) % 100) < s.housing as usize);
    let floors = f32::from(house.storeys());
    // Die Umlaufrichtung des Grundrisses entscheidet, auf welcher Seite
    // der Wand die Straße liegen kann. So bleiben Hofseiten geschlossen.
    let winding = l
        .iter()
        .zip(l.iter().cycle().skip(1))
        .map(|(&a, &b)| (a - mid).perp_dot(b - mid))
        .sum::<f32>()
        .signum();
    let register = frontage::register().expect("Ladenfronten");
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
        if house.residential {
            m.quad(xyz(a, -0.1), xyz(b, -0.1), xyz(b, h), xyz(a, h), wall);
            if w >= 2.4
                && h >= 2.65
                && from_street.length() < 65.
                && outward.dot(from_street) > -20.
            {
                let f = Front {
                    style,
                    mid: xyz(center, 0.),
                    right: xyz(-span * winding, 0.),
                    out: xyz(outward, 0.),
                    width: w,
                };
                plan.dwelling(
                    m,
                    &f,
                    h,
                    house.storeys(),
                    id,
                    outward.dot(from_street) > 0.6 * from_street.length(),
                );
                if house.balconies && w > 6. && outward.dot(from_street) > 5. {
                    let step = h / floors;
                    let count = (w / 6.).floor() as usize;
                    for k in 1..house.storeys() {
                        for i in 0..count {
                            let x = w * ((i as f32 + 0.5) / count as f32 - 0.5);
                            plan.balcony
                                .place(m, f.transform(x, step * f32::from(k), 1., 1.));
                        }
                    }
                }
            }
            continue;
        }
        let units = register.find(a, b, winding);
        let detailed = units.is_some()
            || (!route.donaustadt() || house.retail)
                && w > 3.7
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
            // Die flachen Ladenfronten liegen in der Wandebene. Ein Überstand
            // des Putzes würde dort mit der Ladenrückwand um die Tiefe konkurrieren.
            let base = if light && first > 0. {
                first
            } else {
                first - 0.1
            };
            m.facade(
                xyz(a, base),
                xyz(b, base),
                h - base,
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
            let clear = !light
                && [a, b, center]
                    .iter()
                    .map(|&p| {
                        let (s, _) = route.project(p);
                        p.distance(route.frame(s).0)
                    })
                    .all(|d| d > 4.65);
            if let Some(units) = units {
                f.units(
                    m,
                    units,
                    shop::Floor {
                        height: first,
                        seed: id,
                        wall,
                        light,
                        clear,
                    },
                );
            } else if residential {
                f.housing(m, first, id, wall);
            } else if light {
                f.shop_light(m, first, id, wall);
            } else {
                f.shop(m, first, id, wall, clear);
            }
            if light {
                continue;
            }
            // Die UV-Achsen und die plastischen Bauteile teilen sich die Geschosshöhe.
            let step = (h + 0.1 - first) / (floors - 1.);
            for k in 0..house.storeys() - 1 {
                let y = first - 0.1 + step * f32::from(k);
                if k > 0 {
                    let [x, dy, z, _, height, d] = shop::parts().trim;
                    f.block(m, (x, y + dy, z), (w, height, d), facade.cornice.0);
                }
                if !modern && k < window_rows {
                    f.windows(m, y, step, bays as usize, id, usize::from(k));
                }
            }
            let [x, y, z, diameter, _, d] = shop::parts().pipe;
            f.block(
                m,
                (-w * 0.5 + x, h * 0.5 + y, z),
                (diameter, h, d),
                facade.downpipe.0,
            );
        }
    }
    let roof_color = facade.roofs.color(id);
    if let Some(survey) = &house.survey {
        let point = |i: usize| survey.vertices[i] + h * Vec3::Y;
        for face in &survey.panels {
            let [a, b, c] = face.map(point);
            m.tri(a, b, c, roof_color);
        }
        for edge in &survey.sides {
            let [a, b] = edge.map(point);
            if a.y > h {
                m.tri(a.with_y(h), a, b, wall);
            }
            if b.y > h {
                m.tri(b, a.with_y(h), b.with_y(h), wall);
            }
        }
        return;
    }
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
    if let Some(start) = house.gable
        && l.len() == 4
        && start < 2
    {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| xyz(l[(start + i) % 4], h));
        let p = ((a + b) * 0.5).with_y(roof);
        let q = ((c + d) * 0.5).with_y(roof);
        if house.roof > 2. && route.project(mid).1.abs() < 60. {
            for (a, b) in [(a, b), (c, d)] {
                let edge = (b - a).normalize();
                let right = -edge * winding;
                let f = Front {
                    style,
                    mid: (a + b) * 0.5,
                    right,
                    out: right.cross(Vec3::Y),
                    width: a.distance(b),
                };
                if f.width > 4. {
                    plan.attic.place(m, f.transform(0., 0., 1., 1.));
                }
            }
        }
        m.tri(a, b, p, wall);
        m.tri(c, d, q, wall);
        m.quad(b, c, q, p, roof_color);
        m.quad(d, a, p, q, roof_color);
    } else if convex && house.roof > 0.3 {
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
            building(&mut mesh, &house, &route, light, 3, &style);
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
    fn lightweight_shop_meets_upper_wall_without_overlap_or_gap() {
        let mut route = Route::vienna();
        route.buildings.clear();
        let mut mesh = Mesh::default();
        build_light(&mut mesh, &townhouse(), &route);
        // Die straßenseitige Ladenrückwand und der Putz liegen beide bei x = 6 m.
        let front = mesh
            .vertices
            .iter()
            .filter(|v| (v.position[0] - 6.).abs() < 0.001 && v.normal[0].abs() > 0.999);
        let edge = |stucco| {
            front
                .clone()
                .filter_map(move |v| ((v.color >> 24 == 5) == stucco).then_some(v.position[1]))
        };
        let shop_top = edge(false).reduce(f32::max).unwrap();
        let wall_base = edge(true).reduce(f32::min).unwrap();
        assert!(
            (wall_base - shop_top).abs() < 0.001,
            "{wall_base} / {shop_top}"
        );
    }

    #[test]
    fn signs_only_face_the_street_regardless_of_polygon_winding() {
        let mut route = Route::vienna();
        route.buildings.clear();
        let mut house = townhouse();
        for _ in 0..2 {
            let mut mesh = Mesh::default();
            building(&mut mesh, &house, &route, false, 3, &bakery());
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

#[test]
fn station_profiles_and_projections_cover_the_full_line() {
    let line = Route::full();
    let plan = streetscape::get();
    assert_eq!(plan.sections.len(), line.names.len());
    for name in &line.names {
        assert!(plan.sections.contains_key(name), "{name}");
    }
    for model in &plan.details {
        let matches = line.buildings.iter().filter(|b| model.matches(b)).count();
        assert_eq!(matches, 1, "{}", model.name);
    }
}
