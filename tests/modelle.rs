// SPDX-License-Identifier: GPL-3.0-or-later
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
