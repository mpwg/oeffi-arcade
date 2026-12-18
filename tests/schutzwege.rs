// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::Vec2;
use oeffi_arcade::{assets, mesh::Mesh, model::Model, route::Route, street};

#[test]
fn each_signal_has_one_walk_direction_even_at_split_crossings() {
    #[derive(serde::Deserialize)]
    struct Signal {
        walk: [Vec2; 2],
    }
    let signals: Vec<Signal> = assets::load_json("leben/knoten.json").unwrap();
    let route = Route::full();
    for Signal { walk: [a, b] } in signals {
        let axis = (b - a).normalize();
        let mut found = false;
        for (c, d, width) in street::crossings(&route) {
            let mid = (c + d) * 0.5;
            let s = (mid - a).dot(axis).clamp(0., a.distance(b));
            if mid.distance(a + axis * s) < width * 0.5 {
                assert!(
                    axis.dot((d - c).normalize()).abs() > 0.97,
                    "Zweite Richtung bei {mid}"
                );
                found = true;
            }
        }
        assert!(found, "Keine Markierung zwischen {a} und {b}");
    }
}

#[test]
fn neubaugasse_has_parallel_half_metre_stripes_on_both_maps() {
    for route in [Route::vienna(), Route::full()] {
        let mut mesh = Mesh::default();
        street::dress_light(&mut mesh, &route);
        let paint = Model::load("strasse/schutzweg.mesh").unwrap().vertices[0].color;
        // Die zwei Schutzwege queren denselben geraden Fahrstreifen.
        let across = Vec2::new(0.894, -0.448).normalize();
        for center in [Vec2::new(74.625, 337.725), Vec2::new(80.875, 350.45)] {
            let mut bands = Vec::new();
            for vertices in mesh.vertices.as_chunks::<3>().0 {
                if vertices.iter().all(|v| {
                    let [x, y, z] = v.position;
                    v.color == paint
                        && (0.001..0.05).contains(&y)
                        && Vec2::new(x, z).distance(center) < 4.5
                }) {
                    let mut x = [0.; 3];
                    for (s, v) in x.iter_mut().zip(vertices) {
                        *s = (Vec2::new(v.position[0], v.position[2]) - center).dot(across);
                    }
                    x.sort_by(f32::total_cmp);
                    assert!(
                        (x[2] - x[0] - 0.5).abs() < 0.005,
                        "Schräger Balken bei {center}: {x:?}"
                    );
                    bands.push(x[0]);
                }
            }
            bands.sort_by(f32::total_cmp);
            bands.dedup_by(|a, b| (*a - *b).abs() < 0.005);
            assert!(bands.len() >= 5);
            assert!(bands.windows(2).all(|p| (p[1] - p[0] - 1.).abs() < 0.005));
        }
    }
}

#[test]
fn no_paint_on_pavements_on_the_whole_line() {
    let route = Route::full();
    let mut mesh = Mesh::default();
    street::dress_light(&mut mesh, &route);
    let paint = Model::load("strasse/schutzweg.mesh").unwrap().vertices[0].color;
    let mut checked = 0;
    for v in mesh.vertices.iter().filter(|v| v.color == paint) {
        let [x, y, z] = v.position;
        if !(0.001..0.05).contains(&y) {
            continue;
        }
        let p = Vec2::new(x, z);
        assert!(
            route.road.iter().any(|&[a, b, c]| {
                let d = [
                    (b - a).perp_dot(p - a),
                    (c - b).perp_dot(p - b),
                    (a - c).perp_dot(p - c),
                ];
                d.iter().all(|&s| s >= 0.) || d.iter().all(|&s| s <= 0.)
            }),
            "Farbe außerhalb der Fahrbahn bei {p}"
        );
        checked += 1;
    }
    assert!(checked > 2000);
}
