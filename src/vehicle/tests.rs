// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use crate::mesh::{GLASS, LIT};

fn image(bus: &Bus, inside: bool, braking: bool) -> Mesh {
    let mut m = Mesh::default();
    draw(&mut m, bus, 0., inside, braking, 0.);
    m
}

#[test]
fn cockpit_instruments_respond_to_driving() {
    let bus = Bus::new(Vec2::ZERO, 0.);
    let stopped = image(&bus, true, false);
    assert!(!stopped.vertices.is_empty(), "driver sees no dashboard");
    for moving in [Bus { speed: 8., ..bus }, Bus { steer: 0.6, ..bus }] {
        let active = image(&moving, true, false);
        assert!(
            bytemuck::cast_slice::<_, u8>(&stopped.vertices)
                != bytemuck::cast_slice::<_, u8>(&active.vertices),
            "stuck instruments: {moving:?}"
        );
    }
}

#[test]
fn driver_sees_speed_and_both_needles_through_the_wheel() {
    let mut bus = Bus::new(Vec2::ZERO, 0.);
    bus.speed = 6.;
    let inside = image(&bus, true, false);
    let origin = eye(&bus);
    for side in [-1., 1.] {
        let mut needle = inside
            .vertices
            .iter()
            .filter(|v| v.color == (LIT | 0xff6134) && (v.position[0] - origin.x) * side > 0.07)
            .peekable();
        assert!(needle.peek().is_some(), "missing needle");
        for v in needle {
            assert_visible(&inside, origin, v.position.into());
        }
    }
    let mut digits = 0;
    for pixel in inside
        .vertices
        .iter()
        .filter(|v| v.color == (LIT | 0xeaf0fd) && (v.position[0] - origin.x).abs() < 0.05)
        .step_by(6)
    {
        assert_visible(&inside, origin, pixel.position.into());
        digits += 1;
    }
    assert!(digits > 0, "missing speed digits");
}

fn assert_visible(inside: &Mesh, origin: Vec3, target: Vec3) {
    let ray = target - origin;
    for face in inside.vertices.as_chunks::<3>().0 {
        let a = Vec3::from(face[0].position);
        let u = Vec3::from(face[1].position) - a;
        let v = Vec3::from(face[2].position) - a;
        let n = u.cross(v);
        let t = n.dot(a - origin) / n.dot(ray);
        if t > 0.0 && t < 0.999 {
            let p = origin + t * ray - a;
            let x = p.cross(v).dot(n);
            let y = u.cross(p).dot(n);
            assert!(
                x < 0. || y < 0. || x + y > n.length_squared(),
                "instrument obscured at {:?}",
                a + p
            );
        }
    }
}

#[test]
fn paint_wraps_around_the_rear_and_roof_edges() {
    let mesh = image(&Bus::new(Vec2::ZERO, 0.), false, false);
    for side in [-1., 1.] {
        for (height, label) in [(0.8, "rear corner"), (2.91, "roof edge")] {
            assert!(
                mesh.vertices.iter().any(|v| {
                    let [x, y, z] = v.position;
                    x * side > 1.08 && z > 15.1 && (y - height).abs() < 0.16 && v.color >> 24 == 9
                }),
                "missing paint material on {label}, side {side}"
            );
        }
    }
}

#[test]
fn both_cameras_show_outboard_mirrors() {
    let bus = Bus::new(Vec2::ZERO, 0.);
    for inside in [true, false] {
        let mesh = image(&bus, inside, false);
        for side in [-1., 1.] {
            assert!(
                mesh.vertices.iter().any(|v| {
                    let [x, y, z] = v.position;
                    x * side > 1.38 && y > 1.8 && z < -2. && v.color & 0xff000000 == GLASS
                }),
                "missing mirror on side {side}, inside={inside}"
            );
        }
    }
}

#[test]
fn destination_displays_light_up_at_opposite_ends() {
    let mesh = image(&Bus::new(Vec2::ZERO, 0.), false, false);
    for rear in [false, true] {
        assert!(
            mesh.vertices.iter().any(|v| {
                let [x, y, z] = v.position;
                let at_end = if rear { z > 15.29 } else { z < -2.69 };
                at_end && y > 1.8 && x.abs() < 0.86 && v.color == (LIT | 0xffb52a)
            }),
            "no lit destination sign, rear={rear}"
        );
    }
}

#[test]
fn reversing_lights_the_two_white_rear_lamps() {
    let bus = Bus::new(Vec2::ZERO, 0.);
    for side in [-1., 1.] {
        let bright = |speed| {
            image(&Bus { speed, ..bus }, false, false)
                .vertices
                .iter()
                .any(|v| {
                    let [x, y, z] = v.position;
                    x * side > 0.8
                        && z > 15.29
                        && (0.88..1.0).contains(&y)
                        && v.color & 0xff000000 == LIT
                        && v.color & 255 > 210
                })
        };
        assert!(!bright(2.));
        assert!(bright(-2.));
    }
}

#[test]
fn braking_illuminates_both_rear_clusters() {
    let bus = Bus::new(Vec2::ZERO, 0.);
    for side in [-1., 1.] {
        let bright_red = |brake| {
            image(&bus, false, brake)
                .vertices
                .iter()
                .filter(|v| {
                    let [x, _, z] = v.position;
                    let red = (v.color >> 16) & 255;
                    let green = (v.color >> 8) & 255;
                    z > 15.29
                        && x * side > 0.80
                        && v.color & 0xff000000 == LIT
                        && red > 225
                        && green < 90
                })
                .count()
        };
        assert!(
            bright_red(true) > bright_red(false),
            "brake light missing on side {side}"
        );
    }
}

#[test]
fn incompatible_connections_are_rejected_before_rendering() {
    let mut rig: Rig = crate::assets::load_json(MANIFEST).unwrap();
    rig.validate().unwrap();
    let hitch = rig.dimensions.hitch;
    rig.dimensions.hitch += 0.1;
    assert!(
        rig.validate().is_err(),
        "Das Gelenk verfehlt den Drehpunkt der Fahrphysik"
    );
    rig.dimensions.hitch = hitch;
    rig.dimensions.doors[0] += 0.1;
    assert!(
        rig.validate().is_err(),
        "Der Einstieg verfehlt die Haltezone"
    );
}

#[test]
fn invalid_mounts_and_animations_are_rejected() {
    let mut rig: Rig = crate::assets::load_json(MANIFEST).unwrap();
    let p = rig
        .parts
        .iter_mut()
        .find(|p| matches!(p.mount, Mount::Door(_)))
        .unwrap();
    let mount = p.mount;
    p.mount = Mount::Door(rig.dimensions.doors.len());
    assert!(rig.validate().is_err());
    let p = rig
        .parts
        .iter_mut()
        .find(|p| matches!(p.mount, Mount::Door(_)))
        .unwrap();
    p.mount = mount;
    p.rotations[0].axis = Vec3::ZERO;
    assert!(rig.validate().is_err());
}

#[test]
fn the_bellows_must_connect_both_bodies() {
    let mut rig: Rig = assets::load_json(MANIFEST).unwrap();
    for v in &mut rig.bellows.as_mut().unwrap().vertices {
        v.position[2] *= 0.9;
    }
    assert!(
        rig.validate().is_err(),
        "Das Ende des Faltenbalgs steht frei"
    );
}

#[test]
fn the_package_controls_the_camera_and_animation() {
    let mut data: serde_json::Value = assets::load_json(MANIFEST).unwrap();
    let mut bus = Bus::new(Vec2::new(1., 2.), 0.);
    bus.steer = 0.7;
    let original = rig().unwrap();
    let mut replacement_eye = original.eye;
    replacement_eye.x += 0.1;
    data["eye"] = serde_json::json!(replacement_eye);
    for part in data["parts"].as_array_mut().unwrap() {
        if part["rotations"][0]["input"] == "steer" {
            part["rotations"][0]["ratio"] = serde_json::json!(-1.);
        }
    }
    let replacement: Rig = serde_json::from_value(data).unwrap();
    replacement.validate().unwrap();
    assert!((replacement.eye(&bus) - eye(&bus)).abs_diff_eq(Vec3::X * 0.1, 1e-5));
    let mut changed = Mesh::default();
    replacement.draw(&mut changed, &bus, 0., true, false, 0.);
    let normal = image(&bus, true, false);
    assert_eq!(changed.vertices.len(), normal.vertices.len());
    assert!(
        normal
            .vertices
            .iter()
            .zip(changed.vertices)
            .any(|(a, b)| a.position != b.position)
    );
}
#[test]
fn a_missing_body_cannot_be_hidden_by_its_wheels_and_lights() {
    let mut model = Rig::load().unwrap();
    model
        .parts
        .retain(|p| p.mount != Mount::Rear || p.show_if.is_some());
    assert!(model.validate().is_err());
}

#[test]
fn in_a_tight_turn_door_leaves_swing_into_their_own_body() {
    let model = Rig::load().unwrap();
    let bus = Bus {
        rear_heading: -0.75,
        ..Bus::new(Vec2::new(1., -2.), 0.22)
    };
    let mut closed = Mesh::default();
    let mut open = Mesh::default();
    model.draw(&mut closed, &bus, 0., false, false, 0.);
    model.draw(&mut open, &bus, 1., false, false, 0.);
    let mut hits = [false; drive::DOORS.len()];
    for (a, b) in closed.vertices.iter().zip(open.vertices) {
        let start = Vec3::from(a.position);
        let end = Vec3::from(b.position);
        if start.distance(end) < 0.2 {
            continue;
        }
        let door = drive::DOORS
            .iter()
            .enumerate()
            .find(|&(i, _)| {
                let mount = model.dimensions.mount(
                    Mount::Door(i),
                    frame(bus.pos, bus.heading),
                    frame(bus.joint(), bus.rear_heading),
                );
                let local = mount.inverse().transform_point3(start);
                local.x.abs() < 0.11 && local.z.abs() < 0.7
            })
            .expect("Bewegung außerhalb eines Türrahmens")
            .0;
        let normal = if door < 2 {
            bus.forward()
        } else {
            bus.rear_forward()
        }
        .perp();
        assert!(
            (end - start).dot(xyz(normal, 0.)) < 0.,
            "Eine Tür schwenkt in die Haltestelle"
        );
        hits[door] = true;
    }
    assert!(hits.into_iter().all(|open| open));
}

#[test]
fn fine_meshes_follow_their_parent_in_both_views() {
    let mut bus = Bus::new(Vec2::ZERO, 0.);
    for cockpit in [false, true] {
        let mut a = Mesh::default();
        Suspension::default().render(
            &mut a,
            &bus,
            Appearance {
                fine: true,
                cockpit,
                ..Default::default()
            },
        );
        assert!(!a.vertices.is_empty());
        bus.pos.x += 10.;
        let mut b = Mesh::default();
        Suspension::default().render(
            &mut b,
            &bus,
            Appearance {
                fine: true,
                cockpit,
                ..Default::default()
            },
        );
        assert_eq!(a.vertices.len(), b.vertices.len());
        for (u, v) in a.vertices.iter().zip(b.vertices) {
            assert!((v.position[0] - u.position[0] - 10.).abs() < 1e-4);
        }
    }
}

#[test]
fn braking_dips_the_front_and_settles_without_moving_wheels() {
    let mut bus = Bus::new(Vec2::ZERO, 0.);
    let mut springs = Suspension::default();
    for i in 0..60 {
        bus.speed = 5. - (i + 1) as f32 / 30.;
        springs.advance(bus.speed + 1. / 30., &bus, 2., 1. / 120.);
    }
    assert!((-0.006..-0.002).contains(&springs.pose.y));
    let mut m = Mesh::default();
    springs.render(&mut m, &bus, Appearance::default());
    let (f, r) = springs.frames(&bus);
    assert!(
        f.transform_point3(Vec3::Z * drive::HITCH)
            .distance(r.transform_point3(Vec3::ZERO))
            < 0.0001
    );
    let wheel = |m: &Mesh| {
        m.vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::INFINITY, f32::min)
    };
    assert_eq!(wheel(&m), wheel(&image(&bus, false, false)));
    bus.speed = 0.;
    for _ in 0..120 {
        springs.advance(0., &bus, 2., 1. / 120.);
    }
    assert!(springs.pose.length() < 0.0001 && springs.trailer.length() < 0.0001);
}

#[test]
fn suspension_keeps_rear_overhang_quiet_at_cruising_speed() {
    let mut bus = Bus::new(Vec2::ZERO, 0.);
    for speed in [4., 9., 13.] {
        bus.speed = speed;
        let mut springs = Suspension::default();
        for i in 0..1200 {
            springs.advance(speed, &bus, i as f32 * speed / 120., 1. / 120.);
            let (_, rear) = springs.frames(&bus);
            let lift = rear.transform_point3(Vec3::Z * drive::TRAILER_LENGTH).y;
            assert!(lift.abs() < 0.01, "{speed} m/s, Heckhub {lift} m");
        }
    }
}

#[test]
fn central_bellows_frame_stays_rigid_in_both_turn_directions() {
    let model = Rig::load().unwrap();
    let mut m = Mesh::default();
    for angle in [-0.75, 0.75] {
        let bus = Bus {
            rear_heading: angle,
            ..Bus::new(Vec2::ZERO, 0.)
        };
        let (a, b) = Suspension::default().frames(&bus);
        m.vertices.clear();
        model.draw_bellows(&mut m, a, b);
        let mut count = 0;
        for (src, dst) in model
            .bellows
            .as_ref()
            .unwrap()
            .vertices
            .iter()
            .zip(&m.vertices)
        {
            let [x, y, t] = src.position;
            if t == 0.5 {
                let expected = Mat4::from_rotation_y(-angle * 0.5)
                    .transform_point3(Vec3::new(x, y, 0.))
                    + Vec3::Z * drive::HITCH;
                assert!(expected.distance(Vec3::from(dst.position)) < 0.0001);
                count += 1;
            }
        }
        assert!(count > 0);
    }
}

#[test]
fn solo_has_one_rigid_body_three_working_doors_and_no_trailer_contact() {
    let mut bus = Bus {
        kind: drive::BusType::Solo,
        ..Bus::new(Vec2::ZERO, 0.)
    };
    assert!(bus.hits([Vec2::new(0., 9.29); 2]));
    assert!(!bus.hits([Vec2::new(0., 9.31); 2]));
    assert_eq!(bus.rear_axle(), Vec2::Y * drive::WHEELBASE);
    let closed = image(&bus, false, false);
    let mut open = Mesh::default();
    draw(&mut open, &bus, 1., false, false, 0.);
    assert!(closed.vertices.iter().all(|v| v.position[2] < 9.5));
    for door in bus.kind.doors() {
        assert!(closed.vertices.iter().zip(&open.vertices).any(|(a, b)| {
            (a.position[2] + door).abs() < 0.66 && (a.position[0] - b.position[0]).abs() > 0.3
        }));
    }
    for reverse in [false, true] {
        bus.speed = 0.;
        let start = bus.heading;
        for _ in 0..360 {
            bus.step(1. / 60., 1., 0., 1., reverse);
            assert_eq!(bus.heading, bus.rear_heading);
        }
        assert!((bus.heading - start).abs() > 1.);
    }
}
