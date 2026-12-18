// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::{Mat4, Vec3};
use oeffi_arcade::{
    assets,
    mesh::{Mesh, Vertex},
    model::Model,
};

#[test]
fn model_preserves_uv_and_transforms_normals_and_materials() {
    let v = Vertex {
        position: [1., 2., 3.],
        normal: [1., 1., 0.],
        color: 0x04080808,
        uv: [0.2, 0.5],
    };
    let mut mesh = Mesh::default();
    let m = Model::decode(bytemuck::cast_slice(&[v; 3])).unwrap();
    m.place_tinted(&mut mesh, Mat4::from_scale(Vec3::new(2., 1., 1.)), |c| {
        c + 1
    });
    let p = mesh.vertices[0];
    assert_eq!(p.position, [2., 2., 3.]);
    assert!(Vec3::from(p.normal).abs_diff_eq(Vec3::new(1., 2., 0.).normalize(), 1e-5));
    assert_eq!(p.uv, v.uv);
    assert_eq!(p.color, 0x04080809);
}

#[test]
fn invalid_models_and_paths_are_rejected() {
    for data in [&[][..], &[0; 107], &[255; 108]] {
        assert!(Model::decode(data).is_err());
    }
    assert!(assets::read("../Cargo.toml").is_err());
    let error = Model::load("nicht-da.mesh").err().unwrap().to_string();
    assert!(error.contains("nicht-da.mesh"), "{error}");
}

#[test]
fn offline_package_reports_missing_route_and_model_before_drawing() {
    use std::{fs, process::Command};
    let root = std::env::temp_dir().join(format!("oeffi-paket-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let package = root.join("assets");
    fn copy_package(from: &std::path::Path, to: &std::path::Path) {
        fs::create_dir(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let dest = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_package(&entry.path(), &dest);
            } else {
                fs::copy(entry.path(), dest).unwrap();
            }
        }
    }
    copy_package(assets::root(), &package);
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_oeffi-arcade"))
            .current_dir(&root)
            .env("OEFFI_ASSETS", &package)
            .args(["--capture", "kurve", "out.png"])
            .output()
            .unwrap()
    };
    fs::remove_file(package.join("13a.json")).unwrap();
    // Bei einem alten Paket zur eigentlichen Ursache führen, bevor
    // einzelne Dateien des neuen Formats gesucht werden.
    fs::write(package.join("paket.json"), br#"{"format":1}"#).unwrap();
    let legacy = run();
    let error = String::from_utf8_lossy(&legacy.stderr);
    assert!(
        !legacy.status.success() && error.contains("paket.json") && !error.contains("13a.json"),
        "{error}"
    );
    fs::copy(
        assets::root().join("paket.json"),
        package.join("paket.json"),
    )
    .unwrap();
    let first = run();
    assert!(String::from_utf8_lossy(&first.stderr).contains("13a.json"));
    fs::copy(assets::root().join("13a.json"), package.join("13a.json")).unwrap();
    fs::remove_file(package.join("leben/ampel/mast.mesh")).unwrap();
    let second = run();
    let error = String::from_utf8_lossy(&second.stderr);
    assert!(
        !second.status.success()
            && error.contains("leben/ampel/mast.mesh")
            && !error.contains("panicked"),
        "{error}"
    );
    assert!(!root.join("out.png").exists());
    fs::remove_dir_all(root).unwrap();
}
