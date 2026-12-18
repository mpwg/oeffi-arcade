// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::Vec2;
use oeffi_arcade::{
    assets,
    drive::{Bus, DOORS, HALF_WIDTH},
    game::Game,
    mesh::Mesh,
    route::Route,
    street, vehicle,
};
use serde::Deserialize;
use std::collections::HashMap;

mod support;

#[derive(Deserialize)]
struct Layout {
    stations: HashMap<String, Vec<Placement>>,
}

#[derive(Deserialize)]
struct Placement {
    parts: Vec<String>,
}

#[derive(Deserialize)]
struct Paths {
    platforms: HashMap<String, [Vec2; 4]>,
}

#[test]
fn equipment_follows_the_june_2026_platforms_towards_hauptbahnhof() {
    let layout: Layout = assets::load_json("strasse/standorte.json").unwrap();
    let route = Route::full();
    assert_eq!(layout.stations.len(), route.names.len());
    for (i, name) in route.names.iter().enumerate() {
        let parts = &layout.stations[name];
        let has = |part: &str| parts.iter().flat_map(|p| &p.parts).any(|p| p == part);
        assert!(has(&format!("halt-{:02}", i + 1)), "{name}");
        assert!(has("papierkorb"), "{name}");
        assert_eq!(
            has("wartehaus"),
            matches!(i + 1, 1 | 4 | 10 | 13..=17),
            "{name}"
        );
        assert_eq!(has("sitzbank"), matches!(i + 1, 7 | 8 | 18), "{name}");
        assert_eq!(has("leitfeld"), matches!(i + 1, 4 | 6 | 17 | 18), "{name}");
        assert_eq!(has("steig-b"), i + 1 == 7, "{name}");
        assert_eq!(has("steig-g"), i + 1 == 18, "{name}");
    }
}

fn check_platform(route: &Route, index: usize, bus: &Bus, waits: [Vec2; 4]) {
    let name = &route.names[index];
    let mut platform = Mesh::default();
    street::station(&mut platform, route, index);

    // Eine trennende Ebene entlang eines der beiden Wagenteile schließt
    // auch Schnitte durch die Flächen zwischen den Eckpunkten aus. Beide
    // Modelle in voller Höhe prüfen, einschließlich Dach und Spiegel.
    // Bei 5° je Schritt weicht der Schwenkbogen der Türflügel weniger
    // als 1 mm von der Sehne ab. 5 cm Abstand decken die Zwischenlagen ab.
    let mut bus_mesh = Mesh::default();
    for step in 0..=18 {
        let opening = step as f32 / 18.;
        bus_mesh.vertices.clear();
        vehicle::draw(&mut bus_mesh, bus, opening, false, true, 0.);
        let gap = [bus.forward(), bus.rear_forward()].map(|axis| {
            let side = |[x, _, z]: [f32; 3]| (Vec2::new(x, z) - bus.pos).dot(axis.perp());
            let nearest = platform
                .vertices
                .iter()
                .map(|v| side(v.position))
                .reduce(f32::min)
                .unwrap();
            let outermost = bus_mesh
                .vertices
                .iter()
                .map(|v| side(v.position))
                .reduce(f32::max)
                .unwrap();
            nearest - outermost
        });
        assert!(
            gap[0].max(gap[1]) > 0.05,
            "{name}, Türöffnung {opening:.2}: Abstände {gap:?} m"
        );
    }

    // Umhülle den geknickten Weg vom Wartepunkt über den Vorplatz zur
    // tatsächlichen Türschwelle wie in life::approach. Decke mit 40 cm
    // Spielraum auch die Wartefläche an beiden Enden ab.
    for (i, wait) in waits.into_iter().enumerate() {
        let (origin, forward) = if i < 2 {
            (bus.pos, bus.forward())
        } else {
            (bus.joint(), bus.rear_forward())
        };
        let sill = origin + DOORS[i] * forward + HALF_WIDTH * forward.perp();
        let local = |p: Vec2| Vec2::new((p - sill).dot(forward.perp()), (p - sill).dot(forward));
        let landing = Vec2::new(0.62, 0.);
        let min = Vec2::ZERO.min(local(wait)) - Vec2::splat(0.4);
        let max = landing.max(local(wait)) + Vec2::splat(0.4);
        for face in platform.vertices.as_chunks::<3>().0 {
            if face.iter().all(|v| v.position[1] < 0.05)
                || face.iter().all(|v| v.position[1] > 2.05)
            {
                continue;
            }
            let [a, b, c] = face.map(|v| local(Vec2::new(v.position[0], v.position[2])));
            assert!(
                a.min(b).min(c).cmpgt(max).any() || a.max(b).max(c).cmplt(min).any(),
                "{name}, Tür {}: Hindernis auf dem Weg von {wait} zur Schwelle {sill}",
                i + 1,
            );
        }
    }
}

#[test]
fn waiting_areas_and_boarding_paths_are_clear_on_both_maps() {
    let paths: Paths = assets::load_json("leben/wege.json").unwrap();
    for route in [Route::full(), Route::vienna()] {
        for (i, name) in route.names.iter().enumerate() {
            let (point, along) = route.frame(route.at[i]);
            let bus = Bus::new(point, along.x.atan2(-along.y));
            check_platform(&route, i, &bus, paths.platforms[name]);
        }
    }
}

#[test]
fn articulated_bus_and_opening_doors_clear_every_platform_at_full_height() {
    let paths: Paths = assets::load_json("leben/wege.json").unwrap();
    for route in [Route::full(), Route::vienna()] {
        // Die Gelenkstellung und der Anhaltepunkt ergeben sich aus der
        // Anfahrt, insbesondere nach der Kurve beim Haus des Meeres.
        let mut game = Game::new(&route, false, true);
        let mut checked = 0;
        for _ in 0..60 * 1250 {
            let input = support::input_for(&game, &route);
            game.step(&route, 1. / 60., input, &[]);
            if game.boarding().is_some() && game.next == checked {
                check_platform(
                    &route,
                    checked,
                    &game.bus,
                    paths.platforms[&route.names[checked]],
                );
                checked += 1;
            }
            if game.finished {
                break;
            }
        }
        assert_eq!(checked, route.names.len());
    }
}
