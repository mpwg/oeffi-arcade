// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::Vec2;
use oeffi_arcade::{assets, mesh::Mesh, route::Route, street};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Layout {
    stations: HashMap<String, Vec<Placement>>,
}

#[derive(Deserialize)]
struct Placement {
    parts: Vec<String>,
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

#[test]
fn waiting_areas_and_boarding_paths_are_clear_on_both_maps() {
    #[derive(Deserialize)]
    struct Paths {
        platforms: HashMap<String, Vec<Vec2>>,
    }
    let paths: Paths = assets::load_json("leben/wege.json").unwrap();
    for route in [Route::full(), Route::vienna()] {
        for (i, name) in route.names.iter().enumerate() {
            let mut mesh = Mesh::default();
            street::station(&mut mesh, &route, i);
            let (_, along) = route.frame(route.at[i]);
            for v in mesh.vertices {
                let [x, y, z] = v.position;
                if !(0.05..2.05).contains(&y) {
                    continue;
                }
                for &wait in &paths.platforms[name] {
                    let delta = Vec2::new(x, z) - wait;
                    let side = delta.dot(along.perp()).max(0.);
                    assert!(
                        side.hypot(delta.dot(along)) >= 0.4,
                        "Einstieg bei {name} verstellt, Hindernis bei {x}, {z}"
                    );
                }
            }
        }
    }
}
