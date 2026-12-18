// SPDX-License-Identifier: GPL-3.0-or-later
//! Echte Vulkan-Ausgabe ohne Desktopfenster. Läuft auch mit Mesa Lavapipe.
use std::{fs::File, io::BufReader, process::Command};

fn shot(view: &str) -> Vec<u8> {
    let out = std::env::temp_dir().join(format!(
        "oeffi-{}-{:?}-{view}.png",
        std::process::id(),
        std::thread::current().id()
    ));
    let output = Command::new(env!("CARGO_BIN_EXE_oeffi-arcade"))
        .args(["--capture", view])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.exists(), "Keine gerenderte Szene für {view}");
    let mut image = png::Decoder::new(BufReader::new(File::open(&out).unwrap()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; image.output_buffer_size().unwrap()];
    let info = image.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    std::fs::remove_file(out).unwrap();
    pixels
}

#[test]
fn graphics_details_show_four_profile_choices_and_a_live_preview() {
    let pixels = shot("details");
    for y in [210, 296, 382, 468] {
        let cyan = (y - 16..y + 16)
            .flat_map(|row| (838..894).map(move |x| (row * 1280 + x) * 4))
            .filter(|&i| pixels[i] < 100 && pixels[i + 1] > 175 && pixels[i + 2] > 200)
            .count();
        assert!(cyan > 900, "Profilfeld bei y={y} fehlt");
    }
}

#[test]
fn options_leave_the_bus_and_the_live_street_visible() {
    let standard = shot("route");
    let menu = shot("optionen");
    let changes = |range: std::ops::Range<usize>| {
        (125..560)
            .flat_map(|y| range.clone().map(move |x| (y * 1280 + x) * 4))
            .filter(|&i| {
                standard[i..i + 3]
                    .iter()
                    .zip(&menu[i..i + 3])
                    .any(|(a, b)| a.abs_diff(*b) > 16)
            })
            .count()
    };
    assert!(changes(850..1230) > 95_000, "Optionsmenü fehlt");
    assert!(changes(310..780) < 400, "Bus oder Straße verdeckt");
}

#[test]
fn chase_camera_shows_red_bus_in_daylight() {
    let image = shot("kurve");
    let red = image
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[0] > 95 && p[1] < p[0] / 2 && p[2] < p[0] / 2)
        .count();
    let light = image
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[1] > 150 && p[2] > 150)
        .count();
    assert!(red > 1500, "Kein sichtbarer roter Bus ({red})");
    assert!(light > 10000, "Szene zu dunkel ({light})");
}

#[test]
fn cockpit_changes_view_without_a_blank_windscreen() {
    let outside = shot("route");
    let inside = shot("cockpit");
    let diff = outside
        .iter()
        .zip(&inside)
        .filter(|(a, b)| a.abs_diff(**b) > 24)
        .count();
    assert!(diff > inside.len() / 6);
    let diversity = inside
        .as_chunks::<4>()
        .0
        .iter()
        .step_by(97)
        .map(|p| &p[..3])
        .collect::<std::collections::HashSet<_>>();
    assert!(diversity.len() > 350, "Leere Szene im Cockpit");
}

#[test]
fn trip_displays_line_badge_speed_and_route_guide() {
    let image = shot("linie");
    let count = |x: std::ops::Range<usize>, y: std::ops::Range<usize>, is: fn(&[u8]) -> bool| {
        y.map(|row| {
            x.clone()
                .filter(|col| is(&image[4 * (1280 * row + col)..][..3]))
                .count()
        })
        .sum::<usize>()
    };
    assert!(
        count(15..110, 15..100, |p| p[0] > 180 && p[1] < 75 && p[2] < 100) > 750,
        "13A fehlt"
    );
    assert!(
        count(40..170, 555..695, |p| p.iter().all(|c| *c > 238)) > 200,
        "Tacho fehlt"
    );
    assert!(
        count(1040..1260, 500..700, |p| p[2] > 210
            && p[1] > 180
            && p[0] < 90)
            > 80,
        "Fahrspur fehlt"
    );
}

#[test]
fn the_active_stop_is_marked_on_the_asphalt_in_both_views() {
    for (view, inside) in [
        ("halt", false),
        ("halt-cockpit", false),
        ("route", true),
        ("cockpit", true),
    ] {
        let image = shot(view);
        // Bereich zwischen Fahrbahn und Armaturen. HUD und Minikarte auslassen.
        let count = (200..620)
            .flat_map(|row| (260..1020).map(move |col| 4 * (1280 * row + col)))
            .filter(|&i| {
                let [r, g, b] = image[i..i + 3] else {
                    unreachable!()
                };
                if inside {
                    g > 200 && r < 100 && (95..185).contains(&b)
                } else {
                    r > 215 && g > 145 && b < 90
                }
            })
            .count();
        assert!(
            count > 300,
            "Haltezone in {view} nicht sichtbar ({count} Pixel)"
        );
    }
}

#[test]
fn heading_into_schadekgasse_has_a_visible_left_arrow() {
    let image = shot("kurve");
    let cyan = |row, col| {
        let p = &image[4 * (1280 * row + col)..][..3];
        p[0] < 95 && p[1] > 190 && p[2] > 210
    };
    let area = |a: usize, b: usize, y: usize| {
        (y..y + 9)
            .map(|row| (a..b).filter(|col| cyan(row, *col)).count())
            .sum::<usize>()
    };
    assert!(area(500, 540, 56) > 55, "Pfeil fehlt");
    assert!(
        area(505, 519, 47) > area(521, 535, 47),
        "Pfeil soll links zeigen"
    );
}

#[test]
fn standard_launch_prioritises_frame_time_and_tablet_scales_just_the_world() {
    let dir = std::env::temp_dir();
    let mut views = Vec::new();
    for option in [None, Some("--grafik=tablet")] {
        let path = dir.join(format!(
            "oeffi-profil-{}-{}.png",
            std::process::id(),
            views.len()
        ));
        let result = Command::new(env!("CARGO_BIN_EXE_oeffi-arcade"))
            .args(option)
            .args(["--capture", "halt"])
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let info = String::from_utf8(result.stdout).unwrap();
        assert!(
            !info.contains("DLSS Quality"),
            "DLSS nur auf Wunsch: {info}"
        );
        if option.is_some() {
            assert!(
                info.contains("Tablet") && info.contains("960 × 540 → 1280 × 720"),
                "{info}"
            );
        }
        let mut reader = png::Decoder::new(BufReader::new(File::open(&path).unwrap()))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut rgba).unwrap();
        assert_eq!((frame.width, frame.height), (1280, 720));
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .filter(|c| c[0] > 210 && c[1] > 145 && c[2] < 90)
                .count()
                > 300,
            "Gelbe Haltestelle fehlt"
        );
        views.push(rgba);
        std::fs::remove_file(path).unwrap();
    }
    for y in 46..72 {
        let i = (y * 1280 + 46) * 4;
        assert_eq!(
            views[0][i..i + 200],
            views[1][i..i + 200],
            "13A-Schild muss pixelgleich bleiben"
        );
    }
}

#[test]
fn distant_terminal_keeps_the_amber_route_display_legible() {
    fn amber(view: &str) -> usize {
        let image = shot(view);
        (515..547)
            .flat_map(|y| (612..668).map(move |x| (y * 1280 + x) * 4))
            .filter(|&i| image[i] > 170 && image[i + 1] > 110 && image[i + 2] < 90)
            .count()
    }
    let near = amber("route");
    let far = amber("station-18");
    assert!(
        near > 100 && far * 10 >= near * 9,
        "13A bei Siebensterngasse {near}, Hauptbahnhof {far}"
    );
}
