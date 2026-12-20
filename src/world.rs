// SPDX-License-Identifier: AGPL-3.0-or-later
#[cfg(test)]
use glam::{Vec2, Vec3};
use oeffi_arcade::{mesh::Mesh, route::Route, street};
#[cfg(test)]
use oeffi_arcade::{
    mesh::{LIT, xyz},
    street::barrier,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityDetail {
    Light,
    Adaptive,
    Compact,
    Full,
}

pub fn city(route: &Route) -> Mesh {
    build(route, CityDetail::Full)
}

pub fn city_light(route: &Route) -> Mesh {
    build(route, CityDetail::Light)
}

pub fn build(route: &Route, detail: CityDetail) -> Mesh {
    let mut m = Mesh::default();
    street::terrain(&mut m, route);
    use super::architecture::{build, build_compact, build_light};
    for house in &route.buildings {
        // Die Siedlungsfassaden verwenden in allen Stufen dieselben
        // flachen Bauteile. Keine zweite Kopie im Tablet-Puffer anlegen.
        if house.residential {
            build_light(&mut m, house, route);
            continue;
        }
        match detail {
            CityDetail::Light => build_light(&mut m, house, route),
            CityDetail::Full => build(&mut m, house, route),
            CityDetail::Compact => m.with_lod(
                |m| build_compact(m, house, route),
                |m| build_light(m, house, route),
            ),
            CityDetail::Adaptive => {
                m.with_lod(|m| build(m, house, route), |m| build_light(m, house, route))
            }
        }
    }
    match detail {
        CityDetail::Light => street::dress_light(&mut m, route),
        CityDetail::Full => street::dress(&mut m, route),
        CityDetail::Compact | CityDetail::Adaptive => street::dress_lod(&mut m, route),
    }
    for i in 0..route.at.len() {
        street::station(&mut m, route, i);
    }
    for &[a, b] in &route.gates {
        street::barrier(&mut m, a, b, route);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn granite_between_burggasse_and_mariahilfer_strasse_joins_the_asphalt() {
        let line = Route::full();
        let mesh = city_light(&line);
        for (i, material) in [(0, 2), (4, 16), (5, 16), (6, 16), (7, 2), (17, 2)] {
            let p = line.stops[i];
            let hit = mesh
                .vertices
                .as_chunks::<3>()
                .0
                .iter()
                .find(|tri| {
                    if !matches!(tri[0].color >> 24, 2 | 16) {
                        return false;
                    }
                    let [a, b, c] = tri.map(|v| Vec2::new(v.position[0], v.position[2]));
                    let side = [
                        (b - a).perp_dot(p - a),
                        (c - b).perp_dot(p - b),
                        (a - c).perp_dot(p - c),
                    ];
                    side.iter().all(|d| *d >= 0.) || side.iter().all(|d| *d <= 0.)
                })
                .expect("Lücke im Straßenbelag");
            assert_eq!(hit[0].color >> 24, material, "Belag bei {}", line.names[i]);
        }
    }

    #[test]
    fn turn_markers_leave_the_view_open_and_show_the_collision_line() {
        let line = Route::full();
        for &[a, b] in &line.gates {
            let mid = (a + b) * 0.5;
            if line.project(mid).0 > line.at[17] {
                continue;
            }
            let mut gate = Mesh::default();
            barrier(&mut gate, a, b, &line);
            for end in [a, b] {
                assert!(
                    gate.vertices.iter().any(|v| {
                        let [x, y, z] = v.position;
                        v.color >> 24 == 1
                            && (0.0..0.06).contains(&y)
                            && end.distance(Vec2::new(x, z)) < 0.10
                    }),
                    "Bodenlinie fehlt bei {end}"
                );
            }
            let mut arrows = 0;
            for tri in gate.vertices.as_chunks::<3>().0 {
                if tri[0].position[1] < 0.06 {
                    continue;
                }
                let [a, b, c] = tri.map(|v| Vec3::from(v.position));
                assert!(
                    a.distance(b).max(b.distance(c)).max(c.distance(a)) < 1.6,
                    "Tafel verdeckt die Straße bei {mid}"
                );
                arrows += usize::from(tri[0].color >> 24 == 1);
            }
            assert!(arrows > 0, "Richtungspfeil bei {mid} fehlt");
        }
    }

    fn has_light_near(m: &Mesh, p: Vec3, r: f32) -> bool {
        m.vertices
            .iter()
            .any(|v| v.color >> 24 == 1 && Vec3::from(v.position).distance(p) < r)
    }
    #[test]
    fn scheduled_stops_and_closed_exits_have_visible_markers() {
        let route = Route::vienna();
        let city = city(&route);
        for (i, p) in route.stops.iter().enumerate() {
            let marker = xyz(*p, 3.);
            assert!(
                has_light_near(&city, marker, 5.0),
                "Halt {i} ohne Markierung"
            );
        }
        for [a, b] in route.gates {
            assert!(
                has_light_near(&city, xyz(a.lerp(b, 0.5), 1.), 2.),
                "Sperre bei {a} unsichtbar"
            );
        }
    }
}

#[cfg(test)]
mod architecture {
    use super::*;
    #[test]
    fn neubaugasse_has_shop_windows_facing_both_sides_of_the_road() {
        let route = Route::vienna();
        let m = city(&route);
        for side in [-1., 1.] {
            let glass = m
                .vertices
                .iter()
                .filter(|v| v.color >> 24 == 4)
                .filter(|v| {
                    let [x, y, z] = v.position;
                    let (s, d) = route.project(Vec2::new(x, z));
                    s < 310. && (0.0..4.).contains(&y) && (5.0..16.).contains(&(d * side))
                })
                .count();
            assert!(
                glass > 50,
                "Straßenseite {side} ohne Auslagen, nur {glass} Eckpunkte"
            );
        }
    }

    #[test]
    fn no_roof_projects_over_an_open_courtyard() {
        let mut r = Route::vienna();
        r.buildings.truncate(1);
        let b = &mut r.buildings[0];
        b.base = vec![
            (0., 0.),
            (10., 0.),
            (10., 2.),
            (2., 2.),
            (2., 10.),
            (0., 10.),
        ]
        .into_iter()
        .map(Vec2::from)
        .collect();
        b.height = 24.;
        b.roof = 4.;
        let mesh = city(&r);
        let mut area = 0.;
        for face in mesh.vertices.as_chunks::<3>().0 {
            if face.iter().all(|v| {
                v.position[1] >= 23.99
                    && v.position[0] <= 10.
                    && v.position[2] <= 10.
                    && v.position[0] >= 0.
                    && v.position[2] >= 0.
            }) {
                let [a, b, c] = face.map(|v| Vec2::new(v.position[0], v.position[2]));
                area += (b - a).perp_dot(c - a).abs() * 0.5;
            }
        }
        assert!(
            (area - 36.).abs() < 0.1,
            "Projizierte Dachfläche {area} statt 36 m²"
        );
    }
}

#[test]
fn full_city_has_a_signed_vienna_platform_at_every_stop() {
    let route = Route::full();
    for make in [city_light, city] {
        let mesh = make(&route);
        let bytes = std::mem::size_of_val(mesh.vertices.as_slice());
        println!(
            "{} Dreiecke · {} MB",
            mesh.vertices.len() / 3,
            bytes / 1_000_000
        );
        // Die Stadt wird in einzelne Puffer zu höchstens 32 MiB aufgeteilt.
        assert_eq!(mesh.vertices.len() % 3, 0);
        for &s in &route.at {
            let (p, f) = route.frame(s);
            // Der Mast steht rechts vom Bus auf dem Gehsteig. Die Breite der
            // Fahrbahn variiert, besonders an der Belvederegasse.
            let mut sign = [false; 3];
            for v in &mesh.vertices {
                let [x, y, z] = v.position;
                let delta = Vec2::new(x, z) - p;
                if (delta.dot(f) - 3.35).abs() > 0.3 || !(2.1..7.).contains(&delta.dot(f.perp())) {
                    continue;
                }
                sign[0] |= v.color == 0x090b458c && y > 3.1;
                sign[1] |= v.color == 0x09ce092a && y < 1.;
                sign[2] |= v.color == (LIT | 0xbdbebf) && (2.1..2.5).contains(&y);
                if sign == [true; 3] {
                    break;
                }
            }
            assert_eq!(
                sign, [true; 3],
                "Autobustafel, Stele oder Stationsname bei {p} fehlt"
            );
        }
    }
}

#[test]
fn terminal_uses_a_finish_flag_instead_of_a_turn_arrow() {
    let line = Route::full();
    let mut m = Mesh::default();
    let &[a, b] = line
        .gates
        .iter()
        .find(|[a, b]| line.project((a + b) * 0.5).0 > line.at[17])
        .unwrap();
    barrier(&mut m, a, b, &line);
    let incoming = line.frame(line.at[17]).1;
    assert!(m.vertices.iter().any(|v| {
        let [x, _, z] = v.position;
        v.color == (LIT | 0xffffff) && (Vec2::new(x, z) - (a + b) * 0.5).dot(incoming) < -0.075
    }));
    assert!(m.vertices.iter().all(|v| v.color != (LIT | 0xffb324)));
}
