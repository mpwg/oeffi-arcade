// SPDX-License-Identifier: GPL-3.0-or-later
//! Articulated city bus. All dimensions below are in metres, relative to the
//! steering axle for the front part and to the turntable for the trailer.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec2, Vec3, vec3};

use crate::drive::{
    BELLOWS_HALF, Bus, DOORS, DRAWBAR, FRONT_OVERHANG, HALF_WIDTH, HITCH, TRAILER_LENGTH, WHEELBASE,
};
use crate::mesh::{GLASS, LIT, Mesh, forward, xyz};

const PAINT: u32 = 9 << 24;
const ALLOY: u32 = 10 << 24;
const RED: u32 = PAINT | 0xca1127;
const RED_LOW: u32 = PAINT | 0x941321;
const WHITE: u32 = PAINT | 0xedece8;
const METAL: u32 = ALLOY | 0x899296;
const BLACK: u32 = 0x101419;
const TRIM: u32 = 0x282e34;
const GLASS_TINT: u32 = GLASS | 0x263e4d;
const AMBER: u32 = LIT | 0xffb52a;
const RAIL: u32 = 0xe9a51f;
const DRIVER: f32 = -0.68;
const SEAT: f32 = 1.50;
const TYRE: f32 = 0.48;
const ARCH: f32 = 0.60;
const STEP: f32 = 0.30;
const DOOR_HALF: f32 = 0.64;
const CORNER: f32 = 0.22;

/// Coordinates: right of centre, height above the road, distance forwards.
#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    right: Vec3,
    ahead: Vec3,
}

impl Frame {
    fn new(pos: Vec2, heading: f32) -> Self {
        let f = forward(heading);
        Self {
            origin: xyz(pos, 0.),
            right: xyz(f.perp(), 0.),
            ahead: xyz(f, 0.),
        }
    }

    fn at(self, x: f32, y: f32, s: f32) -> Vec3 {
        self.origin + self.right * x + Vec3::Y * y + self.ahead * s
    }

    fn block(self, m: &mut Mesh, (x, y, s): (f32, f32, f32), size: Vec3, color: u32) {
        m.prism(
            self.at(x, y, s),
            self.right * (size.x * 0.5),
            self.ahead * (-size.z * 0.5),
            size.y,
            color,
        );
    }

    fn side(self, m: &mut Mesh, x: f32, s: [f32; 2], y: [f32; 2], color: u32) {
        m.quad(
            self.at(x, y[0], s[0]),
            self.at(x, y[0], s[1]),
            self.at(x, y[1], s[1]),
            self.at(x, y[1], s[0]),
            color,
        );
    }

    fn end(self, m: &mut Mesh, s: f32, x: [f32; 2], y: [f32; 2], color: u32) {
        m.quad(
            self.at(x[0], y[0], s),
            self.at(x[1], y[0], s),
            self.at(x[1], y[1], s),
            self.at(x[0], y[1], s),
            color,
        );
    }
}

pub fn eye(bus: &Bus) -> Vec3 {
    Frame::new(bus.pos, bus.heading).at(DRIVER, 2.06, SEAT)
}

pub fn draw(m: &mut Mesh, bus: &Bus, door: f32, cockpit: bool, brake: bool, travel: f32) {
    let front = Frame::new(bus.pos, bus.heading);
    mirrors(m, front);
    if cockpit {
        dashboard(m, front, bus, door, brake);
        return;
    }
    let door = door.clamp(0., 1.);
    let rear = Frame::new(bus.joint(), bus.rear_heading);
    let joint = -HITCH + BELLOWS_HALF;
    let nose = FRONT_OVERHANG - CORNER;
    let tail = -TRAILER_LENGTH + CORNER;
    for (f, a, b, heading) in [
        (front, joint, nose, bus.heading),
        (rear, tail, -BELLOWS_HALF, bus.rear_heading),
    ] {
        let center = (a + b) * 0.5;
        m.shadow(f.at(0., 0., center), 2.41, b - a + 0.38, heading);
        // Dark recess behind the wheels and the four door openings.
        f.block(m, (-0.17, 1.48, center), vec3(1.37, 2.38, b - a), BLACK);
        f.block(m, (0., 0.38, center), vec3(1.68, 0.25, b - a), 0x24272b);
        roof(m, f, a, b);
    }
    for side in [-1., 1.] {
        let right = side > 0.;
        let x = HALF_WIDTH * side;
        // The skirt terminates at the wheel arches and door frames.
        skirt(m, front, x, joint, -WHEELBASE - ARCH);
        if right {
            skirt(m, front, x, -WHEELBASE + ARCH, DOORS[1] - DOOR_HALF);
            skirt(m, front, x, DOORS[1] + DOOR_HALF, -ARCH);
            skirt(m, front, x, ARCH, DOORS[0] - DOOR_HALF);
            skirt(m, front, x, DOORS[0] + DOOR_HALF, nose);
            skirt(m, rear, x, tail, DOORS[3] - DOOR_HALF);
            skirt(m, rear, x, DOORS[3] + DOOR_HALF, -DRAWBAR - ARCH);
            skirt(m, rear, x, -DRAWBAR + ARCH, DOORS[2] - DOOR_HALF);
            skirt(m, rear, x, DOORS[2] + DOOR_HALF, -BELLOWS_HALF);
            windows(m, front, x, joint, DOORS[1] - DOOR_HALF, 1);
            windows(m, front, x, DOORS[1] + DOOR_HALF, DOORS[0] - DOOR_HALF, 2);
            windows(m, front, x, DOORS[0] + DOOR_HALF, nose, 1);
            windows(m, rear, x, tail, DOORS[3] - DOOR_HALF, 1);
            windows(m, rear, x, DOORS[3] + DOOR_HALF, DOORS[2] - DOOR_HALF, 2);
            windows(m, rear, x, DOORS[2] + DOOR_HALF, -BELLOWS_HALF, 1);
        } else {
            skirt(m, front, x, -WHEELBASE + ARCH, -ARCH);
            skirt(m, front, x, ARCH, nose);
            skirt(m, rear, x, tail, -DRAWBAR - ARCH);
            skirt(m, rear, x, -DRAWBAR + ARCH, -BELLOWS_HALF);
            windows(m, front, x, joint, 0.60, 4);
            windows(m, front, x, 0.60, nose, 1);
            windows(m, rear, x, tail, -BELLOWS_HALF, 4);
            for i in 0..7 {
                let y = 0.57 + i as f32 * 0.066;
                rear.side(
                    m,
                    x - 0.014,
                    [tail + 0.14, tail + 1.57],
                    [y, y + 0.038],
                    RED_LOW,
                );
            }
        }
        for (f, s, angle) in [
            (front, 0., bus.steer_angle()),
            (front, -WHEELBASE, 0.),
            (rear, -DRAWBAR, 0.),
        ] {
            wheel(m, f, side, s, angle, travel);
        }
    }
    for (i, s) in DOORS.into_iter().enumerate() {
        entrance(m, if i < 2 { front } else { rear }, s, door);
    }
    bellows(m, front, rear);
    cap(m, front, 1.);
    cap(m, rear, -1.);
    windscreen(m, front);
    engine(m, rear, brake, bus.speed < 0.);
}

fn skirt(m: &mut Mesh, f: Frame, x: f32, a: f32, b: f32) {
    f.side(m, x, [a, b], [STEP, 0.37], RED_LOW);
    f.side(m, x, [a, b], [0.37, 1.14], RED);
    f.side(m, x, [a, b], [1.14, 1.17], PAINT | 0xda2733);
    let outer = x.signum();
    let gap = (b - a) / ((b - a) / 1.8).ceil();
    for i in 0..((b - a) / 1.8).ceil() as usize {
        let s = a + gap * i as f32;
        f.side(m, x + outer * 0.004, [s, s + 0.009], [0.35, 1.16], RED_LOW);
    }
    if b - a > 0.5 {
        f.side(
            m,
            x + outer * 0.007,
            [a + 0.12, a + 0.23],
            [0.47, 0.52],
            0x742f19,
        );
        f.side(
            m,
            x + outer * 0.012,
            [a + 0.13, a + 0.22],
            [0.48, 0.51],
            AMBER,
        );
    }
}

fn windows(m: &mut Mesh, f: Frame, x: f32, a: f32, b: f32, count: usize) {
    let side = x.signum();
    f.side(m, x, [a, b], [1.17, 1.32], WHITE);
    f.side(m, x, [a, b], [1.32, 2.64], BLACK);
    let step = (b - a) / count as f32;
    for i in 0..count {
        let s = a + step * i as f32;
        let edges = [s + 0.035, s + step - 0.035];
        let glass = x + side * 0.008;
        f.side(m, glass, edges, [1.38, 2.22], GLASS_TINT);
        f.side(m, glass, edges, [2.25, 2.595], GLASS | 0x364e60);
        f.side(m, glass, edges, [1.36, 1.38], 0x54636d);
        if step > 1.0 {
            let edge = s + step * 0.71;
            f.side(
                m,
                glass + side * 0.006,
                [edge, edge + 0.025],
                [2.25, 2.595],
                TRIM,
            );
        }
    }
}

// The same rolled edge continues around the front and rear corners.
const ROOF: [(f32, f32, u32); 7] = [
    (0., 2.64, BLACK),
    (0., 2.72, BLACK),
    (0., 2.79, WHITE),
    (0.013, 2.852, WHITE),
    (0.048, 2.907, WHITE),
    (0.101, 2.944, WHITE),
    (0.164, 2.96, PAINT | 0xd8d9d4),
];

fn roof(m: &mut Mesh, f: Frame, a: f32, b: f32) {
    let s = (a + b) * 0.5;
    let len = b - a;
    let roof_width = HALF_WIDTH - ROOF.last().unwrap().0;
    for side in [-1., 1.] {
        let edge = |(offset, y, _), z| f.at(side * (HALF_WIDTH - offset), y, z);
        for &[lo, hi] in ROOF.array_windows() {
            m.quad(edge(lo, a), edge(lo, b), edge(hi, b), edge(hi, a), hi.2);
        }
        f.block(
            m,
            (side * 1.058, 2.967, s),
            vec3(0.055, 0.038, len - 0.08),
            WHITE,
        );
        f.block(
            m,
            (side * 1.277, 2.755, b - 0.13),
            vec3(0.018, 0.045, 0.09),
            AMBER,
        );
        f.side(m, side * 1.277, [a, b], [2.695, 2.712], ALLOY | 0x45484b);
    }
    let deck = |m: &mut Mesh, x: f32, y: f32, z: f32, width: f32, length: f32, color| {
        let p = f.at(x, y, z);
        let u = width * 0.5 * f.right;
        let v = length * 0.5 * f.ahead;
        m.quad(p - u - v, p + u - v, p + u + v, p - u + v, color);
    };
    deck(m, 0., 2.96, s, roof_width * 2., len, PAINT | 0xd8d9d4);
    // Inclined sides and an inset rubber skirt around the air conditioning unit.
    f.block(m, (0., 2.981, s), vec3(1.63, 0.055, 3.92), 0x53595c);
    let base = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    let lower = base.map(|(x, z)| f.at(0.856 * x, 2.996, s + z * 2.00));
    let upper = base.map(|(x, z)| f.at(0.792 * x, 3.107, s + z * 1.89));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(lower[i], lower[j], upper[j], upper[i], PAINT | 0xcdcecb);
    }
    deck(m, 0., 3.107, s, 1.584, 3.78, PAINT | 0xcacbc8);
    for z in [-0.52, 0.39, 1.39] {
        deck(m, 0., 3.111, s + z, 1.584, 0.018, 0x646869);
    }
    for x in [-0.38, 0.38] {
        deck(m, x, 3.111, s - 1.196, 0.68, 1.09, 0x2d3539);
        for i in 0..12 {
            deck(
                m,
                x,
                3.118,
                s - 1.703 + i as f32 * 0.092,
                0.68,
                0.047,
                0x70797f,
            );
        }
        let p = f.at(x, 3.112, s + 0.89);
        disc(m, p, f.right, f.ahead, 0.34, 20, METAL);
        disc(
            m,
            p + Vec3::Y * 0.004,
            f.right,
            f.ahead,
            0.306,
            20,
            0x20272b,
        );
        disc(m, p + Vec3::Y * 0.014, f.right, f.ahead, 0.062, 10, METAL);
        for i in 0..7 {
            let (sin, cos) = (TAU * i as f32 / 7.).sin_cos();
            let r = f.right * cos + f.ahead * sin;
            let tangent = r.cross(Vec3::Y);
            let q = p + Vec3::Y * 0.009;
            m.tri(q, q + 0.29 * r, q + 0.23 * r + 0.1 * tangent, 0x596367);
        }
        for i in -3..=3 {
            let offset = i as f32 * 0.076;
            let chord = (0.32_f32.powi(2) - offset * offset).sqrt();
            deck(m, x + offset, 3.131, s + 0.89, 0.012, chord * 2., 0x969da0);
        }
    }
    for dir in [-1., 1.] {
        let hatch = s + dir * (len * 0.5 - 0.78);
        f.block(m, (0., 2.98, hatch), vec3(1.06, 0.04, 0.72), TRIM);
        f.block(
            m,
            (0., 3.016, hatch),
            vec3(0.99, 0.04, 0.65),
            PAINT | 0xc5c9c7,
        );
        deck(m, 0., 3.039, hatch, 0.85, 0.49, GLASS | 0x31424b);
        for x in [-0.32, 0.32] {
            deck(m, x, 3.044, hatch - 0.313, 0.125, 0.075, METAL);
        }
    }
}

fn wheel(m: &mut Mesh, f: Frame, side: f32, s: f32, steer: f32, travel: f32) {
    let x = side * HALF_WIDTH;
    let arc = |a: f32, r: f32| f.at(x, TYRE + r * a.sin(), s + r * a.cos());
    for i in 0..14 {
        let a = i as f32 * PI / 14.;
        let b = (i + 1) as f32 * PI / 14.;
        let p = arc(a, ARCH);
        let q = arc(b, ARCH);
        m.quad(p, q, q.with_y(1.17), p.with_y(1.17), RED);
        m.quad(p, arc(a, 0.546), arc(b, 0.546), q, 0x621923);
        m.quad(
            arc(a, 0.546),
            p - 0.16 * side * f.right,
            q - 0.16 * side * f.right,
            arc(b, 0.546),
            BLACK,
        );
    }
    for dir in [-1., 1.] {
        f.side(
            m,
            x,
            [s + dir * 0.546, s + dir * ARCH],
            [STEP, TYRE],
            RED_LOW,
        );
    }
    let (sin, cos) = steer.sin_cos();
    let axis = (f.right * cos - f.ahead * sin) * side;
    let tangent = f.ahead * cos + f.right * sin;
    let center = f.at(1.064 * side, TYRE, s);
    let along = |r| center + axis * r;
    // One contiguous profile, without the hidden caps of stacked cylinders.
    let profile = [
        (-0.15, 0.46, 0x141519),
        (0.105, TYRE, 0x191a1e),
        (0.149, 0.442, 0x27282b),
        (0.17, 0.306, 0x181a1d),
        (0.19, 0.288, ALLOY | 0xbfc4c6),
        (0.16, 0.252, METAL),
        (0.166, 0.166, ALLOY | 0x71777c),
        (0.195, 0.158, ALLOY | 0xbec5c8),
        (0.206, 0.095, METAL),
    ];
    let section = |angle: f32| {
        let (sin, cos) = angle.sin_cos();
        let outward = tangent * sin + Vec3::Y * cos;
        profile.map(|(offset, r, _)| along(offset) + outward * r)
    };
    let mut prev = section(0.);
    for i in 1..=20 {
        let next = section(i as f32 * TAU / 20.);
        for j in 1..profile.len() {
            m.quad(prev[j - 1], prev[j], next[j], next[j - 1], profile[j].2);
        }
        m.tri(prev[8], next[8], along(0.218), ALLOY | 0x525b64);
        prev = next;
    }
    for i in 0..10 {
        let (sin, cos) = (TAU * i as f32 / 10. + travel / TYRE).sin_cos();
        let v = tangent * sin + Vec3::Y * cos;
        // The small features sit flush with the wheel and rotate at road speed.
        for (off, r, size, col) in [
            (0.166, 0.224, 0.034, BLACK),
            (0.204, 0.135, 0.016, 0x414347),
        ] {
            disc(m, along(off) + v * r, tangent, Vec3::Y, size, 6, col);
        }
    }
}

fn disc(m: &mut Mesh, center: Vec3, x: Vec3, y: Vec3, r: f32, n: usize, col: u32) {
    let mut prev = center + r * x;
    for i in 1..=n {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        let p = center + r * (c * x + s * y);
        m.tri(center, prev, p, col);
        prev = p;
    }
}

fn entrance(m: &mut Mesh, f: Frame, s: f32, door: f32) {
    // Both leaves swing inwards. Rotating around the jambs leaves the kerb clear.
    let (sin, cos) = (door * FRAC_PI_2).sin_cos();
    f.block(m, (0.89, 0.31, s), vec3(0.79, 0.078, DOOR_HALF * 2.), TRIM);
    f.block(m, (1.24, 0.356, s), vec3(0.08, 0.014, DOOR_HALF * 2.), RAIL);
    f.block(m, (0.94, 2.56, s), vec3(0.67, 0.16, DOOR_HALF * 2.), BLACK);
    f.side(
        m,
        0.55,
        [s - DOOR_HALF, s + DOOR_HALF],
        [0.35, 2.5],
        0x29323a,
    );
    for sign in [-1., 1.] {
        let hinge = s + sign * DOOR_HALF;
        f.block(m, (0.955, 1.42, hinge), vec3(0.64, 2.16, 0.028), TRIM);
        m.cylinder(
            f.at(0.596, 0.35, hinge - sign * 0.14),
            f.at(0.596, 2.48, hinge - sign * 0.14),
            0.019,
            8,
            RAIL,
        );
        let leaf = Frame {
            origin: f.at(HALF_WIDTH - 0.025, 0., hinge),
            right: f.right * cos - f.ahead * sin * sign,
            ahead: f.ahead * cos + f.right * sin * sign,
        };
        let edge = -sign * DOOR_HALF;
        leaf.block(
            m,
            (0., 1.42, edge * 0.5),
            vec3(0.055, 2.12, DOOR_HALF - 0.006),
            BLACK,
        );
        for dir in [-1., 1.] {
            let pane = 0.034 * dir;
            leaf.side(
                m,
                pane,
                [edge * 0.075, edge * 0.925],
                [0.49, 2.4],
                GLASS_TINT,
            );
            leaf.side(
                m,
                0.04 * dir,
                [edge * 0.075, edge * 0.925],
                [1.13, 1.16],
                0x9babb0,
            );
        }
        leaf.block(m, (-0.06, 1.34, edge * 0.77), vec3(0.03, 1.5, 0.03), RAIL);
        leaf.side(
            m,
            0.044,
            [edge * 0.045, edge * 0.955],
            [0.39, 0.44],
            0xbe1928,
        );
    }
    disc(
        m,
        f.at(HALF_WIDTH + 0.02, 1.21, s - DOOR_HALF - 0.089),
        f.ahead,
        Vec3::Y,
        0.06,
        12,
        BLACK,
    );
    disc(
        m,
        f.at(HALF_WIDTH + 0.026, 1.21, s - DOOR_HALF - 0.089),
        f.ahead,
        Vec3::Y,
        0.039,
        12,
        LIT | 0x75ed81,
    );
}

fn bellows(m: &mut Mesh, front: Frame, rear: Frame) {
    // Interpolate corresponding cross sections so the outside of a turn stretches
    // while the inside compresses. There is no rigid middle piece at the hinge.
    let rib = |i: usize| {
        let inset = if i.is_multiple_of(2) { 0.064 } else { 0. };
        let w = 1.214 - inset;
        let h = 2.866 - inset;
        [
            (-w, 0.36),
            (-w, h - 0.12),
            (0.09 - w, h),
            (w - 0.09, h),
            (w, h - 0.12),
            (w, 0.36),
        ]
        .map(|(x, y)| {
            front
                .at(x, y, -HITCH + BELLOWS_HALF)
                .lerp(rear.at(x, y, -BELLOWS_HALF), i as f32 / 32.)
        })
    };
    let mut a = rib(0);
    for i in 1..=32 {
        let b = rib(i);
        let col = match i {
            1 | 32 => 0x2a2a2c,
            16 | 17 => 0x92979a,
            _ if i % 2 == 0 => 0x606468,
            _ => 0x393e43,
        };
        for j in 0..5 {
            m.quad(a[j], a[j + 1], b[j + 1], b[j], col);
        }
        a = b;
    }
    for (f, s) in [(front, -HITCH + BELLOWS_HALF), (rear, -BELLOWS_HALF)] {
        f.block(m, (0., 1.545, s), vec3(2.535, 2.45, 0.038), 0x272d32);
        for &[(left, lo, _), (right, hi, _)] in ROOF.array_windows() {
            let a = HALF_WIDTH - left;
            let b = HALF_WIDTH - right;
            m.quad(
                f.at(-a, lo, s),
                f.at(a, lo, s),
                f.at(b, hi, s),
                f.at(-b, hi, s),
                0x72787b,
            );
        }
    }
}

/// Rounded corners from the flat side panel into the near-vertical end face.
fn cap(m: &mut Mesh, f: Frame, dir: f32) {
    let s = if dir > 0. {
        FRONT_OVERHANG
    } else {
        -TRAILER_LENGTH
    };
    let width = HALF_WIDTH - CORNER;
    let corner_start = s - dir * CORNER;
    let mut lower = (0.04, STEP);
    let bands = [
        (0.00, 0.382, RED_LOW),
        (0.00, 0.437, RED_LOW),
        (0.006, 0.449, 0x58121b),
        (0.00, 0.464, RED),
        (0.00, 0.78, if dir > 0. { WHITE } else { RED }),
        (0.00, 1.155, if dir > 0. { WHITE } else { RED }),
        (0.00, 1.17, RED_LOW),
        (0.00, 1.32, WHITE),
        (0.00, 2.64, BLACK),
    ];
    for (offset, y, color) in bands.into_iter().chain(ROOF.into_iter().skip(1)) {
        let point = |angle: f32, (inset, h): (f32, f32), side| {
            let (sin, cos) = angle.sin_cos();
            let r = CORNER - inset;
            f.at(side * (width + r * cos), h, corner_start + dir * r * sin)
        };
        let upper = (offset, y);
        m.quad(
            point(FRAC_PI_2, lower, -1.),
            point(FRAC_PI_2, lower, 1.),
            point(FRAC_PI_2, upper, 1.),
            point(FRAC_PI_2, upper, -1.),
            color,
        );
        for side in [-1., 1.] {
            for i in 0..6 {
                let a = i as f32 * FRAC_PI_2 / 6.;
                let b = (i + 1) as f32 * FRAC_PI_2 / 6.;
                m.quad(
                    point(a, lower, side),
                    point(b, lower, side),
                    point(b, upper, side),
                    point(a, upper, side),
                    color,
                );
                if y == 2.96 {
                    m.tri(
                        f.at(side * width, y, corner_start),
                        point(a, upper, side),
                        point(b, upper, side),
                        color,
                    );
                }
            }
        }
        lower = upper;
    }
    let top = s - dir * lower.0;
    m.quad(
        f.at(-width, lower.1, corner_start),
        f.at(width, lower.1, corner_start),
        f.at(width, lower.1, top),
        f.at(-width, lower.1, top),
        PAINT | 0xd8d9d4,
    );
}

fn mirrors(m: &mut Mesh, f: Frame) {
    for k in [-1., 1.] {
        let x = k * 1.48;
        let s = if k > 0. { 3.06 } else { 2.61 };
        let elbow = f.at(x, 2.77, s);
        m.cylinder(f.at(k * 1.235, 2.66, 2.22), elbow, 0.038, 8, BLACK);
        m.cylinder(elbow, f.at(x, 2.35, s), 0.032, 8, BLACK);
        f.block(m, (x, 2.15, s), vec3(0.224, 0.49, 0.11), TRIM);
        f.end(m, s - 0.058, [x - 0.098, x + 0.098], [1.92, 2.38], BLACK);
        f.end(
            m,
            s - 0.063,
            [x - 0.092, x + 0.092],
            [1.936, 2.058],
            GLASS | 0x495d6c,
        );
        f.end(
            m,
            s - 0.063,
            [x - 0.092, x + 0.092],
            [2.075, 2.365],
            GLASS | 0x60809a,
        );
    }
}

fn windscreen(m: &mut Mesh, f: Frame) {
    let s = FRONT_OVERHANG;
    f.end(m, s + 0.004, [-1.064, 1.064], [0.98, 2.72], BLACK);
    f.end(m, s + 0.012, [-1.012, 1.012], [1.09, 2.34], GLASS_TINT);
    m.text(
        f.at(0.97, 2.645, s + 0.013),
        -f.right * 0.0204,
        -Vec3::Y * 0.032,
        "13A HAUPTBAHNHOF",
        AMBER,
    );
    for side in [-1., 1.] {
        let inner = side * 0.694;
        let outer = side * 1.07;
        m.quad(
            f.at(inner, 0.58, s + 0.012),
            f.at(outer, 0.55, s + 0.012),
            f.at(outer, 0.90, s + 0.012),
            f.at(inner, 0.765, s + 0.012),
            BLACK,
        );
        let beam = f.at(side * 0.932, 0.698, s + 0.021);
        disc(m, beam, f.right, Vec3::Y, 0.093, 12, METAL);
        disc(
            m,
            beam + 0.005 * f.ahead,
            f.right,
            Vec3::Y,
            0.068,
            12,
            LIT | 0xfff8d7,
        );
        disc(
            m,
            f.at(side * 0.78, 0.66, s + 0.021),
            f.right,
            Vec3::Y,
            0.042,
            10,
            AMBER,
        );
        f.end(m, s + 0.016, [inner, outer], [0.546, 0.57], LIT | 0xdce9ee);
        let wiper = f.at(side * 0.51, 1.183, s + 0.043);
        m.cylinder(f.at(side * 0.89, 1.034, s + 0.046), wiper, 0.013, 5, BLACK);
        m.cylinder(
            wiper - 0.405 * f.right,
            wiper + 0.405 * f.right,
            0.017,
            5,
            TRIM,
        );
    }
    f.end(m, s + 0.006, [-0.55, 0.55], [0.375, 0.53], BLACK);
    f.end(m, s + 0.014, [-0.26, 0.26], [0.396, 0.507], WHITE);
    f.end(m, s + 0.018, [0.223, 0.26], [0.396, 0.507], 0x143986);
    m.text(
        f.at(0.2, 0.49, s + 0.021),
        -0.009 * f.right,
        -0.011 * Vec3::Y,
        "W 1381 L",
        BLACK,
    );
    m.text(
        f.at(0.27, 0.84, s + 0.014),
        -f.right * 0.008,
        -Vec3::Y * 0.013,
        "OEFFI ARCADE",
        RED,
    );
    // Kerb-side display between the first two doors.
    let x = HALF_WIDTH + 0.017;
    f.side(m, x, [-1.25, 0.67], [2.195, 2.607], BLACK);
    m.text(
        f.at(x + 0.006, 2.50, -1.16),
        f.ahead * 0.0182,
        -Vec3::Y * 0.027,
        "13A HAUPTBAHNHOF",
        AMBER,
    );
}

fn engine(m: &mut Mesh, f: Frame, braking: bool, reversing: bool) {
    let s = -TRAILER_LENGTH;
    let rear = Panel {
        origin: f.at(0., 0., s),
        right: f.right,
        up: Vec3::Y,
    };
    rear.plate(
        m,
        (0., 1.949, 0.008),
        (2.061, 1.15, 0.066),
        GLASS | 0x1e313a,
    );
    rear.plate(m, (-0.783, 1.949, 0.014), (0.482, 1.16, 0.035), 0x11161a);
    for i in 0..15 {
        let y = 1.422 + i as f32 * 0.075;
        let l = -0.992;
        let r = -0.575;
        m.quad(
            rear.at(l, y, 0.023),
            rear.at(r, y, 0.023),
            rear.at(r, y + 0.036, 0.015),
            rear.at(l, y + 0.036, 0.015),
            0x434a4f,
        );
    }
    rear.plate(m, (0.233, 2.265, 0.015), (0.951, 0.528, 0.028), 0x22272b);
    rear.plate(m, (0.233, 2.265, 0.019), (0.9, 0.49, 0.026), 0x080c0e);
    rear.text(m, (0.233, 2.265, 0.025), 0.041, "13A", AMBER);
    // Upper stop light and the reversing camera under the roof lip.
    let stop = if braking { LIT | 0xff281c } else { 0x66141d };
    rear.plate(m, (0., 2.673, 0.007), (0.657, 0.071, 0.025), stop);
    f.block(m, (0., 2.592, s - 0.017), vec3(0.134, 0.068, 0.109), TRIM);
    disc(
        m,
        rear.at(0., 2.592, 0.074),
        f.right,
        Vec3::Y,
        0.027,
        10,
        METAL,
    );
    disc(
        m,
        rear.at(0., 2.592, 0.079),
        f.right,
        Vec3::Y,
        0.021,
        10,
        BLACK,
    );
    // Separate service doors above the bumper and the recessed registration plate.
    rear.plate(m, (0., 0.829, 0.007), (1.613, 0.605, 0.041), 0x58121b);
    rear.plate(m, (0., 0.828, 0.011), (1.584, 0.577, 0.037), RED);
    for i in 0..3 {
        let y = 0.945 + i as f32 * 0.051;
        f.end(m, s - 0.016, [-0.701, 0.701], [y, y + 0.022], 0x57121b);
        f.end(
            m,
            s - 0.019,
            [-0.701, 0.701],
            [y + 0.022, y + 0.032],
            PAINT | 0xe2333c,
        );
    }
    rear.plate(m, (0., 0.742, 0.02), (0.655, 0.23, 0.04), RED_LOW);
    rear.plate(m, (0., 0.737, 0.024), (0.554, 0.142, 0.011), BLACK);
    f.end(m, s - 0.028, [-0.26, 0.26], [0.682, 0.792], 0xe8e8de);
    f.end(m, s - 0.031, [-0.26, -0.223], [0.682, 0.792], 0x143986);
    rear.text(m, (0.014, 0.737, 0.035), 0.01, "W 1381 L", BLACK);
    rear.text(m, (-0.445, 1.245, 0.019), 0.011, "OEFFI ARCADE", RED_LOW);
    rear.text(m, (0.819, 1.245, 0.019), 0.012, "1381", BLACK);
    f.end(m, s - 0.017, [-0.635, 0.635], [0.367, 0.418], 0x43151b);
    for side in [-1., 1.] {
        let x = side * 0.946;
        rear.plate(m, (x, 2.668, 0.018), (0.172, 0.055, 0.017), LIT | 0xe12221);
        rear.plate(m, (x, 0.803, 0.018), (0.214, 0.666, 0.063), 0x3e1019);
        rear.plate(m, (x, 0.803, 0.021), (0.176, 0.621, 0.052), 0x831122);
        for (y, h, col) in [
            (0.569, 0.082, LIT | 0xd21a23),
            (
                0.682,
                0.082,
                if reversing { LIT | 0xffffff } else { 0x929598 },
            ),
            (
                0.846,
                0.177,
                if braking { LIT | 0xff2117 } else { 0xb71727 },
            ),
            (1.016, 0.091, 0xd66a20),
        ] {
            rear.plate(m, (x, y, 0.025), (0.151, h, 0.028), col);
            for k in [-1., 1.] {
                f.end(
                    m,
                    s - 0.028,
                    [x - 0.06, x + 0.06],
                    [y + k * h * 0.21, y + k * h * 0.21 + 0.009],
                    0x651822,
                );
            }
        }
        f.end(
            m,
            s - 0.03,
            [x - 0.076, x - 0.06],
            [0.585, 1.024],
            LIT | 0xe02229,
        );
        disc(
            m,
            rear.at(side * 0.713, 0.663, 0.018),
            f.right,
            Vec3::Y,
            0.024,
            8,
            METAL,
        );
        rear.plate(
            m,
            (side * 0.824, 0.395, 0.02),
            (0.186, 0.045, 0.016),
            0xdf2730,
        );
    }
}

// A bevelled panel in an arbitrary plane. Only the exposed surface is emitted.
#[derive(Clone, Copy)]
struct Panel {
    origin: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Panel {
    fn at(self, x: f32, y: f32, lift: f32) -> Vec3 {
        self.origin + self.right * x + self.up * y + self.right.cross(self.up) * lift
    }

    fn plate(
        self,
        m: &mut Mesh,
        (x, y, z): (f32, f32, f32),
        (width, height, cut): (f32, f32, f32),
        color: u32,
    ) {
        let w = width * 0.5;
        let h = height * 0.5;
        let [a, b, c, d, e, f, g, i] = [
            (-w, h - cut),
            (-w + cut, h),
            (w - cut, h),
            (w, h - cut),
            (w, -h + cut),
            (w - cut, -h),
            (-w + cut, -h),
            (-w, -h + cut),
        ]
        .map(|(u, v)| self.at(x + u, y + v, z));
        m.quad(a, b, c, d, color);
        m.quad(a, d, e, i, color);
        m.quad(i, e, f, g, color);
    }

    fn text(self, m: &mut Mesh, (x, y, z): (f32, f32, f32), size: f32, text: &str, color: u32) {
        let left = x - (text.len() * 6 - 1) as f32 * size * 0.5;
        m.text(
            self.at(left, y + 4. * size, z),
            self.right * size,
            -self.up * (size * 1.14),
            text,
            color,
        );
    }
}

mod cockpit;
use cockpit::dashboard;

#[cfg(test)]
mod tests {
    use super::*;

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
                        x * side > 1.08
                            && z > 15.1
                            && (y - height).abs() < 0.16
                            && v.color >> 24 == 9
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
                    at_end && y > 1.8 && x.abs() < 0.86 && v.color == AMBER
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
                            && (0.62..0.74).contains(&y)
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
}
