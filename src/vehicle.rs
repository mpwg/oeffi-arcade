//! Articulated city bus. All dimensions below are in metres, relative to the
//! steering axle for the front part and to the turntable for the trailer.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec2, Vec3, vec3};

use crate::drive::{
    BELLOWS_HALF, Bus, DOORS, DRAWBAR, FRONT_OVERHANG, HALF_WIDTH, HITCH, TRAILER_LENGTH, WHEELBASE,
};
use crate::mesh::{GLASS, LIT, Mesh, forward, xyz};

const RED: u32 = 0xc71424;
const RED_LOW: u32 = 0x941321;
const WHITE: u32 = 0xedece8;
const METAL: u32 = 0x9ca5ab;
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
    f.side(m, x, [a, b], [1.14, 1.17], 0xda2733);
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

fn roof(m: &mut Mesh, f: Frame, a: f32, b: f32) {
    let s = (a + b) * 0.5;
    let len = b - a;
    for (y, width, h, col) in [
        (2.68, 2.55, 0.08, BLACK),
        (2.77, 2.55, 0.10, WHITE),
        (2.87, 2.49, 0.10, 0xd1d2cd),
        (2.94, 2.37, 0.04, 0xc3c6c6),
    ] {
        f.block(m, (0., y, s), vec3(width, h, len), col);
    }
    for side in [-1., 1.] {
        f.block(
            m,
            (side * 1.065, 2.99, s),
            vec3(0.06, 0.06, len - 0.08),
            WHITE,
        );
        f.block(
            m,
            (side * 1.277, 2.755, b - 0.13),
            vec3(0.018, 0.045, 0.09),
            AMBER,
        );
    }
    // HVAC service covers, louvres and recessed extraction fans.
    f.block(m, (0., 2.984, s), vec3(1.70, 0.058, 3.98), 0x6a7074);
    f.block(m, (0., 3.054, s), vec3(1.64, 0.093, 3.90), 0xd6d9d9);
    for i in 0..17 {
        f.block(
            m,
            (0., 3.104, s - 1.68 + i as f32 * 0.063),
            vec3(1.36, 0.009, 0.032),
            0x495159,
        );
    }
    for x in [-0.39, 0.39] {
        let p = f.at(x, 3.11, s + 0.91);
        m.cylinder(p - Vec3::Y * 0.015, p, 0.30, 20, 0x41494d);
        m.cylinder(p, p + Vec3::Y * 0.009, 0.058, 10, METAL);
        for i in 0..8 {
            let (sin, cos) = (TAU * i as f32 / 8.).sin_cos();
            let r = f.right * cos + f.ahead * sin;
            let tangent = r.cross(Vec3::Y);
            let q = p + Vec3::Y * 0.004;
            m.tri(q, q + 0.27 * r, q + 0.23 * r + 0.1 * tangent, 0x727d80);
        }
    }
    for dir in [-1., 1.] {
        let hatch = s + dir * (len * 0.5 - 0.78);
        f.block(m, (0., 2.98, hatch), vec3(1.06, 0.04, 0.72), TRIM);
        f.block(m, (0., 3.016, hatch), vec3(0.99, 0.04, 0.65), 0xd0d5d5);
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
    m.cylinder(along(-0.15), along(0.13), TYRE, 24, 0x1b1c21);
    m.cylinder(along(0.125), along(0.15), 0.441, 24, TRIM);
    m.cylinder(along(0.15), along(0.17), 0.41, 24, 0x1b1c21);
    m.cylinder(along(0.17), along(0.18), 0.30, 24, 0xd1d2d0);
    m.cylinder(along(0.18), along(0.185), 0.275, 24, 0x8e969c);
    m.cylinder(along(0.185), along(0.201), 0.166, 16, 0xbec5c8);
    m.cylinder(along(0.201), along(0.222), 0.099, 12, 0x626971);
    for i in 0..10 {
        let (sin, cos) = (TAU * i as f32 / 10. + travel / TYRE).sin_cos();
        let v = tangent * sin + Vec3::Y * cos;
        // The small features sit flush with the wheel and rotate at road speed.
        for (off, r, size, col) in [(0.188, 0.224, 0.034, TRIM), (0.206, 0.135, 0.016, 0x414347)] {
            disc(m, along(off) + v * r, tangent, Vec3::Y, size, 8, col);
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
    for (lo, hi, col) in [
        (STEP, 0.44, RED_LOW),
        (0.44, 1.17, if dir > 0. { WHITE } else { RED }),
        (1.17, 1.32, WHITE),
        (1.32, 2.72, BLACK),
        (2.72, 2.82, WHITE),
        (2.82, 2.95, 0xcdcfce),
    ] {
        f.end(m, s, [-width, width], [lo, hi], col);
        for side in [-1., 1.] {
            let center = f.at(side * width, 0., s - dir * CORNER);
            let corner = |angle: f32| {
                center + CORNER * (f.right * side * angle.cos() + f.ahead * dir * angle.sin())
            };
            for i in 0..4 {
                let a = corner(i as f32 * FRAC_PI_2 / 4.);
                let b = corner((i + 1) as f32 * FRAC_PI_2 / 4.);
                m.quad(a.with_y(lo), b.with_y(lo), b.with_y(hi), a.with_y(hi), col);
                if hi == 2.95 {
                    m.tri(center.with_y(hi), a.with_y(hi), b.with_y(hi), 0xcdcfce);
                }
            }
        }
    }
    f.block(
        m,
        (0., 2.92, s - dir * CORNER * 0.5),
        vec3(width * 2., 0.06, CORNER),
        0xcdcfce,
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
    f.end(
        m,
        s - 0.008,
        [-1.008, 1.008],
        [1.35, 2.51],
        GLASS | 0x1e313a,
    );
    f.end(m, s - 0.014, [-1.027, -0.52], [1.344, 2.54], TRIM);
    for i in 0..15 {
        let y = 1.39 + i as f32 * 0.074;
        f.end(m, s - 0.021, [-0.997, -0.55], [y, y + 0.032], 0x50565c);
    }
    f.end(m, s - 0.012, [-0.207, 0.735], [1.962, 2.525], BLACK);
    m.text(
        f.at(-0.09, 2.433, s - 0.021),
        0.042 * f.right,
        -0.054 * Vec3::Y,
        "13A",
        AMBER,
    );
    f.end(m, s - 0.006, [-1.057, 1.057], [2.55, 2.61], RED);
    f.end(m, s - 0.008, [-0.807, 0.807], [0.602, 1.101], RED_LOW);
    f.end(m, s - 0.013, [-0.794, 0.794], [0.629, 1.09], RED);
    f.end(m, s - 0.02, [-0.31, 0.31], [0.68, 0.865], 0x761024);
    f.end(m, s - 0.025, [-0.26, 0.26], [0.715, 0.825], WHITE);
    f.end(m, s - 0.031, [-0.26, -0.223], [0.715, 0.825], 0x143986);
    m.text(
        f.at(-0.202, 0.807, s - 0.035),
        f.right * 0.009,
        -Vec3::Y * 0.011,
        "W 1381 L",
        BLACK,
    );
    m.text(
        f.at(-0.344, 1.277, s - 0.028),
        f.right * 0.01,
        -Vec3::Y * 0.012,
        "OEFFI ARCADE",
        RED_LOW,
    );
    m.text(
        f.at(0.701, 1.279, s - 0.025),
        f.right * 0.011,
        -Vec3::Y * 0.012,
        "1381",
        BLACK,
    );
    for i in 0..3 {
        let y = 0.464 + i as f32 * 0.034;
        f.end(m, s - 0.022, [-0.68, 0.68], [y, y + 0.022], 0x501621);
    }
    for side in [-1., 1.] {
        let x = side * 0.949;
        f.end(m, s - 0.02, [x - 0.101, x + 0.101], [0.49, 1.13], 0x471321);
        for (lo, hi, col) in [
            (0.533, 0.605, LIT | 0xd21a23),
            (
                0.64,
                0.72,
                if reversing { LIT | 0xffffff } else { 0x929598 },
            ),
            (0.753, 0.95, if braking { LIT | 0xff2117 } else { 0x9b1424 }),
            (0.992, 1.093, 0xd87324),
        ] {
            f.end(m, s - 0.026, [x - 0.078, x + 0.078], [lo, hi], col);
        }
        f.end(
            m,
            s - 0.022,
            [x - 0.067, x + 0.067],
            [2.625, 2.674],
            LIT | 0xe12221,
        );
    }
    f.end(
        m,
        s - 0.013,
        [-0.321, 0.321],
        [2.625, 2.686],
        if braking { LIT | 0xff281c } else { 0x6a1721 },
    );
}

fn dashboard(m: &mut Mesh, f: Frame, bus: &Bus, door: f32, brake: bool) {
    // Keep the eye-to-road line clear. A visible glass surface would be opaque
    // using the exterior reflection material, so only frame the windscreen.
    for k in [-1., 1.] {
        let x = k * 1.17;
        f.block(m, (x, 2.025, 2.56), vec3(0.102, 1.42, 0.11), 0x333a43);
        f.block(
            m,
            (x - k * 0.058, 2.025, 2.575),
            vec3(0.018, 1.42, 0.06),
            BLACK,
        );
        let wiper = f.at(k * 0.535, 1.453, 2.68);
        m.cylinder(
            wiper - 0.44 * f.right,
            wiper + 0.44 * f.right,
            0.011,
            6,
            BLACK,
        );
        m.cylinder(wiper, f.at(k * 0.89, 1.359, 2.66), 0.016, 6, BLACK);
    }
    f.block(m, (0., 2.694, 2.5), vec3(2.55, 0.23, 0.278), TRIM);
    f.block(m, (0., 2.558, 2.56), vec3(2.38, 0.047, 0.098), BLACK);
    f.block(m, (0., 1.24, 2.30), vec3(2.55, 0.32, 0.61), 0x333941);
    f.block(m, (DRIVER, 1.383, 2.268), vec3(0.91, 0.14, 0.37), TRIM);
    f.block(m, (DRIVER, 1.563, 2.32), vec3(0.78, 0.205, 0.23), BLACK);
    f.block(m, (DRIVER, 1.666, 2.34), vec3(0.80, 0.036, 0.29), 0x343a42);
    for k in [-1., 1.] {
        let c = f.at(DRIVER + k * 0.208, 1.558, 2.196);
        disc(m, c, f.right, Vec3::Y, 0.092, 28, METAL);
        disc(m, c - 0.002 * f.ahead, f.right, Vec3::Y, 0.085, 28, BLACK);
        let radial = |t: f32| {
            let (s, c) = ((t - 0.5) * 4.30).sin_cos();
            Vec3::Y * c + f.right * s
        };
        for i in 0..=20 {
            let v = radial(i as f32 / 20.);
            let p = c - 0.004 * f.ahead + v * 0.078;
            let across = v.cross(f.ahead) * 0.0016;
            let q = p - v * if i % 5 == 0 { 0.016 } else { 0.008 };
            m.quad(
                p + across,
                p - across,
                q - across,
                q + across,
                LIT | 0xdbe6e8,
            );
        }
        let v = radial(if k < 0. {
            bus.speed.abs() * 0.03
        } else {
            0.18 + bus.speed.abs() * 0.032
        });
        let p = c - 0.006 * f.ahead;
        m.tri(
            p + 0.007 * f.right,
            p - 0.007 * f.right,
            p + 0.076 * v,
            LIT | 0xff6134,
        );
    }
    let kph = format!("{:.0}", bus.speed.abs() * 3.6);
    let left = DRIVER - 0.009 * kph.len() as f32 * 3.;
    m.text(
        f.at(left, 1.61, 2.198),
        0.009 * f.right,
        -0.01 * Vec3::Y,
        &kph,
        LIT | 0xeaf0fd,
    );
    m.text(
        f.at(DRIVER - 0.036, 1.525, 2.198),
        0.003 * f.right,
        -0.004 * Vec3::Y,
        "KM:H",
        LIT | 0xc1ccdc,
    );
    // Angled steering column with a rotating three-spoke rim.
    let hub = f.at(DRIVER, 1.536, 2.01);
    let up = 0.8 * Vec3::Y + 0.6 * f.ahead;
    let axis = 0.6 * Vec3::Y - 0.8 * f.ahead;
    let spoke = |turn: f32| {
        let (s, c) = (turn + bus.steer * 4.8).sin_cos();
        c * up + s * f.right
    };
    for i in 0..36 {
        let p = hub + 0.244 * spoke(i as f32 * TAU / 36.);
        let q = hub + 0.244 * spoke((i + 1) as f32 * TAU / 36.);
        m.cylinder(p, q, 0.022, 8, TRIM);
    }
    for t in [-1.29, 1.29, PI] {
        let v = spoke(t);
        let p = hub + v * 0.225;
        let n = axis.cross(v);
        m.quad(
            hub - 0.059 * n,
            hub + 0.059 * n,
            p + 0.026 * n,
            p - 0.026 * n,
            TRIM,
        );
        m.cylinder(hub + v * 0.117, p, 0.007, 6, METAL);
    }
    m.cylinder(hub - axis * 0.13, hub + axis * 0.02, 0.103, 16, BLACK);
    // Ticket console and door switches at the driver's right.
    f.block(m, (-0.02, 1.48, 2.34), vec3(0.337, 0.27, 0.119), TRIM);
    f.end(m, 2.275, [-0.167, 0.127], [1.42, 1.595], 0x10232f);
    m.text(
        f.at(-0.149, 1.577, 2.27),
        f.right * 0.004,
        -Vec3::Y * 0.006,
        "13A",
        AMBER,
    );
    m.text(
        f.at(-0.149, 1.514, 2.27),
        f.right * 0.0036,
        -Vec3::Y * 0.005,
        "HAUPTBAHNHOF",
        LIT | 0xe1e9e9,
    );
    for i in 0..4 {
        let p = f.at(-0.118 + i as f32 * 0.064, 1.444, 2.27);
        disc(
            m,
            p,
            f.right,
            Vec3::Y,
            0.013,
            8,
            if door > 0. { AMBER } else { LIT | 0x66c78b },
        );
    }
    if brake {
        disc(
            m,
            f.at(DRIVER + 0.097, 1.584, 2.20),
            f.right,
            Vec3::Y,
            0.012,
            8,
            LIT | 0xff2034,
        );
    }
}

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
    fn driver_can_read_the_top_of_the_speed_digits() {
        let bus = Bus::new(Vec2::ZERO, 0.);
        let inside = image(&bus, true, false);
        let origin = eye(&bus);
        let mut pixels = inside
            .vertices
            .iter()
            .filter(|v| v.color & LIT != 0 && (v.position[0] - origin.x).abs() < 0.05)
            .map(|v| Vec3::from(v.position));
        let target = pixels.find(|p| p.y > 1.59).expect("missing speed digits");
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
                    "speed obscured at {:?}",
                    a + p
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
                            && v.color & LIT != 0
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
                            && v.color & LIT != 0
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
