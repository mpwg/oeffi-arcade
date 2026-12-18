// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

#[test]
#[ignore = "braucht einen Linux-Desktop und Vulkan"]
fn live_window_drives_once_then_changes_camera_and_restarts() {
    let result = Command::new(env!("CARGO_BIN_EXE_oeffi-arcade"))
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(
        out.contains("Vulkan")
            && out.contains("Profilwechsel ohne Neustart")
            && out.contains("Grafikdetails live geändert")
            && (out.contains("DLSS live umgeschaltet") || out.contains("DLSS nicht verfügbar"))
            && out.contains("Probefahrt beendet"),
        "{out}"
    );
}
