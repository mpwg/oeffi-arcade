//! Echte Vulkan-Ausgabe ohne Desktopfenster. Läuft auch mit Mesa Lavapipe.
use std::{fs::File, io::BufReader, process::Command};

fn shot(view: &str) -> Vec<u8> {
    let out = std::env::temp_dir().join(format!("oeffi-{}-{view}.png", std::process::id()));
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
fn chase_camera_shows_red_bus_in_daylight() {
    let image = shot("kurve");
    let red = image
        .chunks_exact(4)
        .filter(|p| p[0] > 95 && p[1] < p[0] / 2 && p[2] < p[0] / 2)
        .count();
    let light = image
        .chunks_exact(4)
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
        .chunks_exact(4)
        .step_by(97)
        .map(|p| &p[..3])
        .collect::<std::collections::HashSet<_>>();
    assert!(diversity.len() > 350, "Leere Szene im Cockpit");
}
