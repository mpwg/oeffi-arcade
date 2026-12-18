// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein eigenes Verzeichnis pro Versuch, damit auch die Suche nach einer
//! unaufgeforderten architektur.json im Arbeitsverzeichnis auffällt.
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Preview(PathBuf);

impl Preview {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "oeffi-fassade-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, options: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_oeffi-arcade"))
            .current_dir(&self.0)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .args(options)
            .args(["--grafik=tablet", "--capture", "kurve", "szene.png"])
            .output()
            .unwrap()
    }

    fn magenta_pixels(&self, options: &[&str]) -> usize {
        let output = self.run(options);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let image = fs::read(self.0.join("szene.png")).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(image))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut rgba).unwrap();
        assert_eq!(frame.color_type, png::ColorType::Rgba);
        rgba.as_chunks::<4>()
            .0
            .iter()
            .filter(|[r, g, b, _]| *r > g.saturating_add(55) && *b > g.saturating_add(55))
            .count()
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn invalid_architecture_reports_the_requested_path_before_rendering() {
    let dir = Preview::new();
    fs::write(dir.0.join("falsche Datei.json"), r#"{"facade":true}"#).unwrap();
    for path in ["falsche Datei.json", "fehlt.json"] {
        let output = dir.run(&[&format!("--architektur={path}")]);
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && message.contains(path),
            "{message}"
        );
        assert!(!dir.0.join("szene.png").exists());
    }
}

#[test]
fn only_an_explicit_architecture_override_changes_the_facade_in_captures() {
    let dir = Preview::new();
    let mut style: serde_json::Value =
        serde_json::from_str(include_str!("../assets/architektur.json")).unwrap();
    style["facade"]["walls"] = serde_json::json!(["#ff00ff"]);
    fs::write(dir.0.join("architektur.json"), style.to_string()).unwrap();
    let embedded = dir.magenta_pixels(&[]);
    let custom = dir.magenta_pixels(&["--architektur=architektur.json"]);
    assert!(
        custom > embedded + 2000,
        "Magenta Wandfläche in Pixeln: {custom} statt {embedded}"
    );
}
