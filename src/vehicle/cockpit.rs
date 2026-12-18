// SPDX-License-Identifier: GPL-3.0-or-later
//! Fahrerplatz. Das Glas der Außensicht ist opak. Hier bleiben die Scheiben frei.
use super::{
    ALLOY, AMBER, BLACK, Bus, DRIVER, Frame, LIT, METAL, Mesh, PI, Panel, TAU, TRIM, Vec3, disc,
    vec3,
};

const PLASTIC: u32 = 0x34383b;
const RUBBER: u32 = 0x16191c;
const INK: u32 = LIT | 0xb5c3c6;

pub(super) fn dashboard(m: &mut Mesh, f: Frame, bus: &Bus, door: f32, brake: bool) {
    for k in [-1., 1.] {
        let x = k * 1.17;
        f.block(m, (x, 2.025, 2.56), vec3(0.102, 1.42, 0.11), PLASTIC);
        for (off, w, col) in [
            (0.052, 0.021, 0x44484c),
            (0.068, 0.021, RUBBER),
            (0.082, 0.008, BLACK),
        ] {
            f.block(
                m,
                (x - k * off, 2.025, 2.53 + off),
                vec3(w, 1.42, 0.06),
                col,
            );
        }
        let blade = f.at(k * 0.511, 1.573, 2.675);
        let edge = 0.443 * f.right + Vec3::Y * 0.017 * k;
        m.cylinder(blade - edge, blade + edge, 0.008, 5, BLACK);
        for d in [-1., 1.] {
            m.cylinder(
                blade - edge * d * 0.58,
                blade - 0.017 * f.ahead,
                0.005,
                4,
                TRIM,
            );
        }
        for y in [0., 0.033] {
            m.cylinder(
                blade - Vec3::Y * y - 0.016 * f.ahead,
                f.at(k * 0.948, 1.439 - y, 2.654),
                0.009,
                5,
                RUBBER,
            );
        }
    }
    f.block(m, (0., 2.694, 2.5), vec3(2.55, 0.23, 0.278), TRIM);
    f.block(m, (0., 2.558, 2.56), vec3(2.38, 0.047, 0.098), BLACK);
    f.block(m, (0., 1.262, 2.27), vec3(2.55, 0.374, 0.72), PLASTIC);
    f.block(m, (0., 1.453, 2.595), vec3(2.49, 0.023, 0.087), RUBBER);
    f.block(m, (DRIVER, 1.272, 2.151), vec3(0.94, 0.34, 0.43), TRIM);
    let face = Panel {
        origin: f.at(DRIVER, 1.552, 2.427),
        right: f.right,
        up: Vec3::Y * 0.8944272 + f.ahead * 0.4472136,
    };
    // Gebogene Blende mit vorgezogener Lichtkante.
    let points: [(f32, f32); 10] = [
        (-0.43, -0.165),
        (-0.403, 0.005),
        (-0.357, 0.087),
        (-0.266, 0.122),
        (-0.11, 0.132),
        (0.11, 0.132),
        (0.266, 0.122),
        (0.357, 0.087),
        (0.403, 0.005),
        (0.43, -0.165),
    ];
    for &[(x, y), (u, v)] in points.array_windows() {
        let strip = |h: f32, z| [face.at(x, y + h, z), face.at(u, v + h, z)];
        let [a, b] = strip(0., 0.);
        let [c, d] = strip(0.012, 0.069);
        let [e, g] = strip(0.024, 0.065);
        let [j, k] = strip(0.014, -0.106);
        m.quad(a, b, face.at(u, -0.17, 0.), face.at(x, -0.17, 0.), RUBBER);
        m.quad(a, b, d, c, BLACK);
        m.quad(c, d, g, e, 0x25282b);
        m.quad(e, g, k, j, PLASTIC);
    }
    for side in [-1., 1.] {
        gauge(
            m,
            Panel {
                origin: face.at(0.143 * side, 0., 0.004),
                ..face
            },
            bus.speed.abs() * 3.6,
            side > 0.,
        );
        for row in 0..3 {
            for col in 0..2 {
                let x = side * (0.262 + 0.051 * col as f32);
                let y = 0.044 - row as f32 * 0.055;
                face.plate(m, (x, y, 0.005), (0.049, 0.053, 0.005), BLACK);
                face.plate(m, (x, y, 0.01), (0.042, 0.045, 0.004), 0x383c3e);
                let mark = match (row, col) {
                    (0, 1) if side > 0. => LIT | 0xc42218,
                    (2, 1) => AMBER,
                    _ => 0x97a4a7,
                };
                face.plate(m, (x, y + 0.008, 0.012), (0.016, 0.006, 0.002), mark);
            }
        }
    }
    face.plate(m, (0., 0., 0.005), (0.114, 0.154, 0.009), 0x49545a);
    face.plate(m, (0., 0., 0.009), (0.108, 0.148, 0.007), 0x0c181e);
    let kph = format!("{:.0}", bus.speed.abs() * 3.6);
    face.text(m, (0., 0.032, 0.012), 0.0068, &kph, LIT | 0xeaf0fd);
    face.text(m, (0., -0.009, 0.012), 0.0025, "KM:H", INK);
    for i in 0..4 {
        face.plate(
            m,
            (-0.033 + i as f32 * 0.022, -0.055, 0.012),
            (0.016, 0.01, 0.002),
            if door > 0. { AMBER } else { LIT | 0x58ab89 },
        );
    }
    if brake {
        disc(
            m,
            face.at(0., 0.093, 0.007),
            face.right,
            face.up,
            0.01,
            10,
            LIT | 0xff2034,
        );
    }
    steering(m, f, bus.steer);
    terminal(m, f, door);
}

fn gauge(m: &mut Mesh, p: Panel, speed: f32, rpm: bool) {
    for (z, r, col) in [
        (0., 0.086, METAL),
        (0.002, 0.082, 0x404446),
        (0.005, 0.079, 0x0b0f13),
    ] {
        disc(m, p.at(0., 0., z), p.right, p.up, r, 32, col);
    }
    let radial = |t: f32| {
        let (s, c) = ((t - 0.5) * 4.56).sin_cos();
        p.up * c + p.right * s
    };
    let center = p.at(0., 0., 0.008);
    let normal = p.right.cross(p.up);
    for i in 0..=32 {
        let v = radial(i as f32 / 32.);
        let major = i % 4 == 0;
        let across = v.cross(normal) * if major { 0.0016 } else { 0.0007 };
        let a = center + v * 0.075;
        let b = center + v * if major { 0.062 } else { 0.069 };
        let tint = if rpm && i >= 26 { LIT | 0xef4927 } else { INK };
        m.quad(a + across, a - across, b - across, b + across, tint);
        if i % 8 == 0 {
            let label = if rpm {
                ["0", "1", "2", "3", "4"]
            } else {
                ["0", "20", "40", "60", "80"]
            };
            let pt = v * 0.049;
            p.text(
                m,
                (pt.dot(p.right), pt.dot(p.up), 0.008),
                0.0019,
                label[i / 8],
                tint,
            );
        }
    }
    let t = if rpm {
        0.1625 + speed * 0.008
    } else {
        speed / 80.
    };
    let needle = radial(t.clamp(0., 1.));
    let side = needle.cross(normal) * 0.004;
    let pivot = center + normal * 0.004;
    m.tri(
        pivot + side,
        pivot - side,
        pivot + needle * 0.068,
        LIT | 0xff6134,
    );
    disc(m, pivot - normal * 0.002, p.right, p.up, 0.012, 12, METAL);
}

fn steering(m: &mut Mesh, f: Frame, steer: f32) {
    let hub = f.at(DRIVER, 1.624, 2.068);
    let up = Vec3::Y * 0.9165151 + f.ahead * 0.4;
    let axis = f.right.cross(up);
    let spoke = |angle: f32| {
        let (s, c) = (angle + steer * 4.8).sin_cos();
        up * c + f.right * s
    };
    // Continuous leather rim. The far side faces away from the driver.
    let section = |a: f32| {
        let v = spoke(a);
        [
            (0.267, -0.006),
            (0.264, 0.012),
            (0.253, 0.022),
            (0.238, 0.022),
            (0.225, 0.013),
            (0.221, -0.006),
            (0.24, -0.021),
            (0.267, -0.006),
        ]
        .map(|(r, h)| hub + v * r + axis * h)
    };
    let mut prev = section(0.);
    for i in 1..=44 {
        let next = section(TAU * i as f32 / 44.);
        for j in 0..7 {
            let color = [
                0x202327, 0x2d3034, 0x25272a, 0x1d1f22, 0x141619, BLACK, BLACK,
            ][j];
            m.quad(prev[j], next[j], next[j + 1], prev[j + 1], color);
        }
        prev = next;
    }
    for angle in [-1.60, 1.60, PI] {
        let v = spoke(angle);
        let n = axis.cross(v);
        let mount = hub + v * 0.226;
        m.quad(
            hub - n * 0.055,
            hub + n * 0.055,
            mount + n * 0.032,
            mount - n * 0.032,
            TRIM,
        );
        let p = Panel {
            origin: hub + v * 0.149 + axis * 0.004,
            right: v,
            up: n,
        };
        p.plate(m, (0., 0., 0.), (0.143, 0.047, 0.014), METAL);
        p.plate(m, (0., 0., 0.002), (0.129, 0.038, 0.01), RUBBER);
    }
    m.cylinder(hub - axis * 0.14, hub + axis * 0.013, 0.083, 20, BLACK);
    disc(m, hub + axis * 0.016, f.right, up, 0.074, 24, 0x24282b);
    disc(m, hub + axis * 0.018, f.right, up, 0.032, 24, METAL);
    disc(m, hub + axis * 0.019, f.right, up, 0.028, 24, RUBBER);
}

fn terminal(m: &mut Mesh, f: Frame, door: f32) {
    f.block(m, (-0.016, 1.546, 2.368), vec3(0.057, 0.233, 0.08), RUBBER);
    let panel = Panel {
        origin: f.at(-0.049, 1.735, 2.326),
        right: f.right * 0.8 - f.ahead * 0.6,
        up: Vec3::Y * 0.96 + (f.ahead * 0.8 + f.right * 0.6) * 0.28,
    };
    panel.plate(m, (0., 0., 0.), (0.30, 0.237, 0.02), ALLOY | 0x474948);
    panel.plate(m, (0., 0., 0.004), (0.292, 0.229, 0.017), RUBBER);
    panel.plate(m, (0., 0.021, 0.006), (0.255, 0.136, 0.006), 0x132331);
    panel.plate(m, (0., 0.06, 0.008), (0.253, 0.055, 0.003), 0x263f52);
    panel.text(m, (-0.076, 0.059, 0.011), 0.004, "13A", AMBER);
    panel.text(m, (0.066, 0.059, 0.011), 0.002, "1381", INK);
    panel.text(
        m,
        (0., -0.008, 0.011),
        0.0031,
        "HAUPTBAHNHOF",
        LIT | 0xe1e9e9,
    );
    for i in 0..4 {
        let x = -0.0915 + i as f32 * 0.061;
        for (z, r, tint) in [
            (0.006, 0.024, BLACK),
            (0.01, 0.019, METAL),
            (0.013, 0.015, if door > 0. { AMBER } else { LIT | 0x58b58a }),
        ] {
            disc(
                m,
                panel.at(x, -0.079, z),
                panel.right,
                panel.up,
                r,
                12,
                tint,
            );
        }
    }
}
