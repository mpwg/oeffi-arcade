// SPDX-License-Identifier: GPL-3.0-or-later
use glam::{Vec2, Vec3};
use oeffi_arcade::{mesh::*, route::Route};

pub fn city(route: &Route) -> Mesh {
    build(route, false)
}

pub fn city_light(route: &Route) -> Mesh {
    build(route, true)
}

fn build(route: &Route, light: bool) -> Mesh {
    let mut m = Mesh::default();
    let ground = |x, z| Vec3::new(x, -0.025, z);
    m.quad(
        ground(-500., -2000.),
        ground(-500., 2300.),
        ground(2500., 2300.),
        ground(2500., -2000.),
        PAVING | 0xbcafa2,
    );
    for &[a, b, c] in &route.road {
        m.tri(xyz(a, 0.), xyz(b, 0.), xyz(c, 0.), ASPHALT | 0x747477);
    }
    for &[a, b] in &route.curbs {
        let v = (b - a) * 0.5;
        m.prism(
            xyz(a + v, 0.038),
            xyz(v, 0.),
            xyz(v.perp().normalize_or_zero() * 0.09, 0.),
            0.12,
            0xd3cabe,
        );
    }
    let house_mesh = if light {
        crate::architecture::build_light
    } else {
        crate::architecture::build
    };
    for house in &route.buildings {
        house_mesh(&mut m, house, route);
    }
    if light {
        oeffi_arcade::street::dress_light(&mut m, route);
    } else {
        oeffi_arcade::street::dress(&mut m, route);
    }
    for (i, &s) in route.at.iter().enumerate() {
        let (p, f) = route.frame(s);
        station(&mut m, p, f, i);
    }
    for &[a, b] in &route.gates {
        barrier(&mut m, a, b, route);
    }
    m
}

fn station(m: &mut Mesh, pos: Vec2, f: Vec2, index: usize) {
    let u = Vec3::Y;
    let x = xyz(f.perp(), 0.);
    let z = xyz(f, 0.);
    let head = f.x.atan2(-f.y);
    let at = |side, h, d| xyz(pos, h) + side * x + z * d;
    let p = at(2.45, 0., 3.2);
    m.cylinder(p, p + 3.46 * u, 0.043, 10, 0x44484c);
    m.cylinder(
        p + 2.99 * u - z * 0.055,
        p + 2.99 * u + z * 0.055,
        0.44,
        30,
        0xdc1933,
    );
    m.cylinder(
        p + 2.99 * u - z * 0.06,
        p + 2.99 * u + z * 0.06,
        0.364,
        30,
        0xfffcf6,
    );
    m.text(
        p + 3.255 * u - z * 0.067 - x * 0.165,
        x * 0.066,
        -u * 0.071,
        "H",
        LIT | 0xc6001d,
    );
    m.cuboid(p + 2.255 * u, Vec3::new(0.82, 0.36, 0.09), head, 0xc61127);
    m.text(
        p + 2.39 * u - z * 0.052 - x * 0.30,
        x * 0.035,
        -u * 0.037,
        "13A",
        LIT | 0xfff8e6,
    );
    m.cuboid(p + 1.49 * u, Vec3::new(0.48, 0.73, 0.08), head, 0xe8eced);
    for k in 0..15 {
        m.cuboid(
            p + (1.8 - 0.042 * k as f32) * u - z * 0.046,
            Vec3::new(0.37, 0.017, 0.012),
            head,
            0x566879,
        );
    }
    let steel = 0x343b41;
    for d in [-5.2, -7.7, -10.2] {
        let foot = at(4.2, 0., d);
        m.cylinder(foot, foot + 2.54 * u, 0.045, 8, steel);
    }
    m.cuboid(
        at(4.0, 2.52, -7.7),
        Vec3::new(1.74, 0.13, 5.45),
        head,
        steel,
    );
    m.cuboid(
        at(3.12, 2.51, -7.7),
        Vec3::new(0.04, 0.09, 5.46),
        head,
        LIT | 0xfbead0,
    );
    m.cuboid(
        at(4.18, 1.14, -7.7),
        Vec3::new(0.025, 1.93, 4.96),
        head,
        GLASS | 0x758e97,
    );
    m.cuboid(
        at(3.89, 0.49, -7.7),
        Vec3::new(0.46, 0.1, 4.4),
        head,
        0xa86a3c,
    );
    for d in [-5.9, -9.5] {
        m.cuboid(at(3.96, 0.21, d), Vec3::new(0.19, 0.44, 0.1), head, steel);
    }
    m.cuboid(
        at(3.47, 1.32, -10.17),
        Vec3::new(1.23, 2.2, 0.10),
        head,
        steel,
    );
    m.cuboid(
        at(3.47, 1.32, -10.23),
        Vec3::new(1.10, 2.04, 0.04),
        head,
        [0x284466, 0x8c1f37, 0x255e64][index % 3],
    );
    m.text(
        at(3.0, 1.8, -10.26),
        x * 0.04,
        -u * 0.07,
        "WIEN",
        LIT | 0xffecd4,
    );
    m.text(
        at(3.0, 1.1, -10.26),
        x * 0.046,
        -u * 0.055,
        "13A",
        LIT | 0xc0ebe7,
    );
}

fn barrier(m: &mut Mesh, a: Vec2, b: Vec2, route: &Route) {
    let mid = (a + b) * 0.5;
    let axis = (b - a).normalize();
    let x = xyz(axis, 0.);
    let n = xyz(axis.perp(), 0.);
    let u = Vec3::Y;
    let distance = route.project(mid).0;
    let dir = route.frame(distance).1;
    let sign = if dir.dot(axis) < 0. { -1. } else { 1. };
    let width = a.distance(b);
    let origin = xyz(mid, 1.02);
    m.prism(origin, x * width * 0.5, n * 0.075, 0.96, 0x222e39);
    for height in [-0.46, 0.46] {
        m.prism(
            origin + u * height,
            x * width * 0.5,
            n * 0.085,
            0.04,
            LIT | 0xfa8f20,
        );
    }
    if distance > *route.at.last().unwrap() {
        // Hinter der Endhaltestelle gibt es keine weitere Abzweigung.
        let columns = (width / 0.3).round() as usize;
        let step = x * (width / columns as f32);
        for col in 0..columns {
            for row in 0..3 {
                if (col + row) % 2 == 0 {
                    let p = origin - n * dir.dot(axis.perp()).signum() * 0.086 - x * (width * 0.5)
                        + step * col as f32
                        + u * (row as f32 * 0.28 - 0.42);
                    m.quad(
                        p,
                        p + step,
                        p + step + u * 0.28,
                        p + u * 0.28,
                        LIT | 0xffffff,
                    );
                }
            }
        }
        return;
    }
    for i in 0..(width / 1.26) as usize {
        for side in [-1., 1.] {
            let t = origin + x * ((i as f32 + 0.65) * 1.26 - width * 0.5) + n * (side * 0.086);
            let d = x * sign;
            for k in [-0.37, 0.37] {
                m.quad(
                    t - d * 0.04,
                    t + d * 0.30,
                    t + u * k - d * 0.11,
                    t + u * k - d * 0.45,
                    LIT | 0xffb324,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
fn full_city_has_a_station_at_both_ends_and_fits_the_gpu_buffer() {
    let route = Route::full();
    for make in [city_light, city] {
        let mesh = make(&route);
        let bytes = std::mem::size_of_val(mesh.vertices.as_slice());
        println!(
            "{} Dreiecke · {} MB",
            mesh.vertices.len() / 3,
            bytes / 1_000_000
        );
        assert!(bytes < 256 * 1024 * 1024);
        for &s in &route.at {
            let (p, f) = route.frame(s);
            let stop = p + f.perp() * 2.45 + f * 3.2;
            assert!(mesh.vertices.iter().any(
                |v| v.color & LIT != 0 && Vec3::from(v.position).distance(xyz(stop, 3.)) < 0.6
            ));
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
