use glam::{Vec2, Vec3};
use oeffi_arcade::{
    mesh::{GLASS, LIT, Mesh, xyz},
    route::{Building, Route},
};

const SHOPS: [(&str, u32); 12] = [
    ("BUCHHANDLUNG", 0x184541),
    ("KONDITOREI", 0x833336),
    ("ATELIER", 0x353c49),
    ("BLUMEN", 0x546a45),
    ("KAFFEEHAUS", 0x462e27),
    ("KINO", 0x941832),
    ("BACKSTUBE", 0x904c20),
    ("GALERIE", 0x414147),
    ("OPTIK", 0x225366),
    ("APOTHEKE", 0x147457),
    ("MUSIK", 0x262933),
    ("MODEN", 0x754339),
];

pub fn build(m: &mut Mesh, house: &Building, route: &Route) {
    let l = &house.base;
    if l.len() < 3 {
        return;
    }
    let h = house.height.max(2.);
    let mid = l.iter().copied().sum::<Vec2>() / l.len() as f32;
    let id = ((mid.x + mid.y * 3.).abs() * 5.) as usize;
    let wall = [
        0xeadbc5, 0xeccf9f, 0xcbc8b7, 0xd3b69a, 0xeae3d8, 0xbecac8, 0xe1b4a3, 0xe2d6c6, 0xe7d6b3,
    ][id % 9];
    let modern = house.modern_style();
    let floors = f32::from(house.storeys());
    let mut coords = Vec::with_capacity(l.len() * 2);
    for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
        coords.extend([f64::from(a.x), f64::from(a.y)]);
        let w = a.distance(b);
        if w < 0.01 {
            continue;
        }
        let center = (a + b) * 0.5;
        let (s, _) = route.project(center);
        let from_street = route.frame(s).0 - center;
        let span = (b - a) / w;
        let detailed =
            from_street.length() < 24. && span.perp().dot(from_street).abs() > w.min(3.) * 0.4;
        let bays = (w / if modern { 2.15 } else { 3.2 }).round().max(1.);
        let first = if detailed && w > 3.7 && h >= 6.5 && floors >= 2. {
            (h / floors + 0.38).clamp(3.38, 4.7)
        } else {
            0.
        };
        if w < 1.6 {
            let (a, b) = (xyz(a, -0.1), xyz(b, -0.1));
            m.quad(a, b, b.with_y(h), a.with_y(h), wall);
        } else {
            m.facade(
                xyz(a, first - 0.1),
                xyz(b, first - 0.1),
                h + 0.1 - first,
                bays,
                floors - f32::from(first > 0.),
                wall | if modern { 8 << 24 } else { 0 },
            );
        }
        if first > 0. {
            let sign = span.perp().dot(from_street).signum();
            let f = Front {
                mid: xyz(center, 0.),
                right: xyz(span * sign, 0.),
                out: xyz(span.perp() * sign, 0.),
                width: w,
            };
            f.shop(m, first, id, wall);
            for k in 1..house.storeys() {
                let y = first + (h - first) * f32::from(k) / (floors - 1.).max(1.);
                f.block(m, (0., y - 0.16, 0.07), (w, 0.09, 0.18), 0xe6decf);
                if !modern {
                    f.block(m, (0., y - 0.30, 0.04), (w, 0.045, 0.10), 0xb8ae9b);
                }
            }
            f.block(
                m,
                (-w * 0.5 + 0.1, h * 0.5, 0.06),
                (0.094, h, 0.11),
                0x726962,
            );
        }
    }
    let roof_color = [0x716463, 0x645b55, 0x925c45, 0x7d7973][id % 4];
    // Triangulate concave outlines before raising their ridges. A fan from
    // the building's centroid could otherwise close over courtyards or streets.
    let Ok(indices) = earcutr::earcut(&coords, &[], 2) else {
        return;
    };
    let triangles = indices.as_chunks::<3>().0;
    let convex = l.iter().enumerate().all(|(i, a)| {
        let d = l[(i + 1) % l.len()] - *a;
        (mid - *a).perp_dot(d) * (l[(i + 2) % l.len()] - *a).perp_dot(d) >= 0.
    });
    let roof = h + house.roof;
    if convex && house.roof > 0.3 {
        for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
            m.tri(xyz(a, h), xyz(b, h), xyz(mid, roof), roof_color);
        }
    } else {
        for face in triangles {
            let [a, b, c] = face.map(|i| xyz(l[i], roof));
            m.tri(a, b, c, roof_color);
        }
        if house.roof > 0. {
            for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
                m.quad(xyz(a, h), xyz(b, h), xyz(b, roof), xyz(a, roof), roof_color);
            }
        }
    }
}

struct Front {
    mid: Vec3,
    right: Vec3,
    out: Vec3,
    width: f32,
}
impl Front {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.mid + self.right * x + Vec3::Y * y + self.out * z
    }
    fn block(&self, m: &mut Mesh, (x, y, z): (f32, f32, f32), (w, h, d): (f32, f32, f32), c: u32) {
        m.prism(
            self.at(x, y, z),
            self.right * (w * 0.5),
            self.out * (d * 0.5),
            h,
            c,
        );
    }
    fn shop(&self, m: &mut Mesh, h: f32, id: usize, wall: u32) {
        let w = self.width;
        let (name, color) = SHOPS[id % SHOPS.len()];
        let charcoal = 0x323234;
        self.block(m, (0., h * 0.5 - 0.05, 0.), (w, h + 0.1, 0.06), wall);
        self.block(m, (0., 0.16, 0.08), (w, 0.38, 0.15), 0x756f69);
        self.block(m, (0., h - 0.06, 0.08), (w, 0.19, 0.34), 0xe3d7c6);
        let sign = (h - 0.64).min(3.42);
        let n = (w / 2.35).round().max(2.) as usize;
        let bay = (w - 0.45) / n as f32;
        for i in 0..n {
            let center = bay * (i as f32 + 0.5 - n as f32 * 0.5);
            let door = i == id % n;
            let bottom = if door { 0.03 } else { 0.36 };
            let top = sign - 0.32;
            let mid = (bottom + top) * 0.5;
            let width = bay - 0.14;
            self.block(
                m,
                (center, mid, 0.08),
                (width, top - bottom, 0.12),
                charcoal,
            );
            self.block(
                m,
                (center, mid, 0.15),
                (width - 0.13, top - bottom - 0.15, 0.04),
                GLASS | [0x514539, 0x283544, 0x433632, 0x313435][(id + i) % 4],
            );
            for offset in [-0.5, 0.5] {
                self.block(
                    m,
                    (center + offset * (width - 0.06), mid, 0.18),
                    (0.06, top - bottom, 0.09),
                    charcoal,
                );
            }
            self.block(m, (center, top - 0.51, 0.18), (width, 0.05, 0.1), charcoal);
            self.block(
                m,
                (center, top - 0.19, 0.182),
                (width * 0.6, 0.036, 0.015),
                LIT | 0xf7cb84,
            );
            if door {
                self.block(m, (center, mid, 0.18), (0.054, top - bottom, 0.1), color);
                self.block(
                    m,
                    (center + 0.11, 1.08, 0.245),
                    (0.03, 0.55, 0.04),
                    0xd6bb8b,
                );
            } else if (id + i).is_multiple_of(3) {
                self.block(
                    m,
                    (center - 0.14, 1.44, 0.18),
                    (0.59, 0.91, 0.035),
                    0xe4cda9,
                );
                self.block(m, (center - 0.14, 1.56, 0.21), (0.46, 0.44, 0.025), color);
            }
        }
        self.block(m, (0., sign, 0.12), (w - 0.28, 0.65, 0.25), color);
        let step = ((w - 0.84) / (name.len() * 6) as f32).min(0.052);
        m.text(
            self.at(-step * (name.len() * 3) as f32, sign + 0.158, 0.255),
            self.right * step,
            -Vec3::Y * 0.045,
            name,
            LIT | 0xffebce,
        );
        if id.is_multiple_of(3) {
            let half = w * 0.5 - 0.35;
            let a = self.at(-half, sign - 0.34, 0.12);
            let b = self.at(-half, sign - 0.78, 1.28);
            let span = self.right * half * 2.;
            m.quad(a, a + span, b + span, b, color);
            m.quad(
                b,
                b + span,
                b + span - Vec3::Y * 0.15,
                b - Vec3::Y * 0.15,
                color,
            );
        }
    }
}
