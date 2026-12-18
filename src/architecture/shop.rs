use super::*;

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

const BRASS: u32 = 0xc3a069;
const IRON: u32 = 0x323234;

impl Front {
    pub(super) fn shop_light(&self, m: &mut Mesh, h: f32, id: usize, wall: u32) {
        let w = self.width;
        let sign = (h - 0.64).min(3.42);
        let n = (w / 2.5).round().max(2.) as usize;
        let bay = (w - 0.45) / n as f32;
        self.panel(m, (0., h * 0.5 - 0.05, 0.), w, h + 0.1, wall);
        self.panel(m, (0., sign * 0.45, 0.03), w - 0.42, sign * 0.9, IRON);
        for i in 0..n {
            let x = bay * (i as f32 + 0.5 - n as f32 * 0.5);
            let sill = if i == id % n { 0.02 } else { 0.4 };
            let top = sign - 0.32;
            self.panel(
                m,
                (x, (top + sill) * 0.5, 0.06),
                bay - 0.16,
                top - sill,
                GLASS | 0x433933,
            );
            self.panel(m, (x, top - 0.4, 0.08), bay - 0.16, 0.05, IRON);
            self.panel(m, (x, top - 0.18, 0.08), bay * 0.5, 0.035, LIT | 0xf2bc73);
        }
        let (name, color) = SHOPS[id % SHOPS.len()];
        self.panel(m, (0., sign, 0.1), w - 0.28, 0.64, color);
        self.lettering(m, name, sign, 0.118, LIT | 0xffe6be);
    }

    fn lettering(&self, m: &mut Mesh, name: &str, y: f32, z: f32, c: u32) {
        let step = ((self.width - 0.86) / (name.len() * 6) as f32).min(0.054);
        m.text(
            self.at(-step * (name.len() * 3) as f32, y + 0.158, z),
            self.right * step,
            -Vec3::Y * 0.045,
            name,
            c,
        );
    }

    pub(super) fn shop(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, clear: bool) {
        if self.width < 13.5 {
            self.business(m, h, id, wall, clear);
            return;
        }
        let side = if id % 6 < 3 { -1. } else { 1. };
        let portal = Front {
            mid: self.at(side * (self.width * 0.5 - 1.42), 0., 0.),
            width: 2.84,
            ..*self
        };
        portal.portal(m, h, wall, id);
        let shop = Front {
            mid: self.at(-side * 1.42, 0., 0.),
            width: self.width - 2.84,
            ..*self
        };
        shop.business(m, h, id, wall, clear);
    }

    fn portal(&self, m: &mut Mesh, h: f32, wall: u32, id: usize) {
        let (oak, panel) = [
            (0x472e22, 0x684331),
            (0x243b35, 0x364c43),
            (0x3e3033, 0x59403d),
        ][id % 3];
        let stone = 0xddcfbc;
        self.block(
            m,
            (0., h * 0.5 - 0.05, -0.05),
            (self.width, h + 0.1, 0.12),
            wall,
        );
        self.block(m, (0., h - 0.1, 0.10), (self.width, 0.17, 0.34), 0xe2dacb);
        self.block(m, (0., h - 0.23, 0.07), (self.width, 0.09, 0.21), 0xb2a999);
        self.block(m, (0., 1.1, 0.04), (1.8, 2.2, 0.1), oak);
        for side in [-1., 1.] {
            let x = side * 0.45;
            self.block(m, (side, 1.1, 0.11), (0.2, 2.2, 0.23), stone);
            self.block(m, (side, 2.16, 0.14), (0.31, 0.11, 0.28), stone);
            self.block(m, (x, 0.52, 0.10), (0.71, 0.76, 0.07), panel);
            self.panel(m, (x, 1.53, 0.1), 0.66, 1., GLASS | 0x302625);
            for offset in [-0.2, 0., 0.2] {
                self.panel(m, (x + offset, 1.53, 0.118), 0.027, 1., oak);
            }
            self.block(m, (side * 0.11, 1.05, 0.135), (0.045, 0.24, 0.1), BRASS);
        }
        // Halbkreisförmiges Oberlicht mit strahlenförmigen Sprossen.
        let center = self.at(0., 2.2, 0.08);
        let ray = |i: usize| {
            let (y, x) = (std::f32::consts::PI * i as f32 / 12.).sin_cos();
            self.right * x + Vec3::Y * y * 0.76
        };
        for i in 0..12 {
            let (a, b) = (ray(i), ray(i + 1));
            m.tri(
                center,
                center + a * 0.91,
                center + b * 0.91,
                GLASS | 0x423c35,
            );
            if i % 2 == 0 {
                let p = center + self.out * 0.025;
                m.tri(p, p + a * 0.91, p + a * 0.87 + b * 0.04, oak);
            }
            let p = center + self.out * 0.12;
            m.quad(p + a * 0.9, p + b * 0.9, p + b * 1.10, p + a * 1.10, stone);
            for radius in [0.9, 1.10] {
                let start = p + a * radius;
                let end = p + b * radius;
                m.quad(
                    start,
                    end,
                    end - self.out * 0.2,
                    start - self.out * 0.2,
                    stone,
                );
            }
        }
        self.block(m, (0., 2.19, 0.105), (1.8, 0.08, 0.09), oak);
        self.block(m, (0., 2.98, 0.125), (0.21, 0.25, 0.26), stone);
    }

    fn business(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, clear: bool) {
        let sign = (h - 0.64).min(3.42);
        let top = sign - 0.32;
        let w = self.width;
        let n = (w / 2.45).round().max(2.) as usize;
        let bay = (w - 0.46) / n as f32;
        let (name, color) = SHOPS[id % SHOPS.len()];
        let frame = [IRON, 0x44332b, color, 0x282e2d][(id / 7) % 4];
        // Eine zurückgesetzte Wand und durchgehende Laibungen schließen die
        // Nischen auch beim Vorbeifahren aus einem sehr flachen Blickwinkel.
        self.panel(m, (0., h * 0.5 - 0.05, -0.41), w, h + 0.1, wall);
        self.block(m, (0., (h + top) * 0.5, -0.18), (w, h - top, 0.48), wall);
        self.block(m, (0., h - 0.1, 0.10), (w, 0.17, 0.34), 0xe2dacb);
        self.block(m, (0., h - 0.23, 0.07), (w, 0.09, 0.21), 0xb2a999);
        for side in [-1., 1.] {
            let x = (w * 0.5 - 0.115) * side;
            self.block(
                m,
                (x, top * 0.5 - 0.05, -0.15),
                (0.23, top + 0.1, 0.54),
                wall,
            );
        }
        for i in 0..=n {
            let x = (i as f32 - n as f32 * 0.5) * bay;
            self.block(
                m,
                (x, top * 0.5 - 0.05, -0.15),
                (0.14, top + 0.1, 0.52),
                frame,
            );
            self.block(m, (x, top * 0.5, 0.12), (0.082, top, 0.06), frame);
            self.panel(m, (x, top * 0.5, 0.155), 0.018, top, BRASS);
        }
        let entrance = (id / 3) % n;
        for i in 0..n {
            let x = (i as f32 + 0.5 - n as f32 * 0.5) * bay;
            let width = bay - 0.14;
            let door = i == entrance;
            let bottom = if door { 0. } else { 0.42 };
            let glass = [0x584036, 0x30292b, 0x373c40, 0x44342d][(id + i) % 4];
            self.panel(
                m,
                (x, (bottom + top) * 0.5, -0.39),
                width,
                top - bottom,
                GLASS | glass,
            );
            self.block(m, (x, top - 0.42, -0.13), (width, 0.064, 0.5), frame);
            self.panel(
                m,
                (x, top - 0.18, -0.37),
                width * 0.64,
                0.04,
                LIT | 0xf1c07a,
            );
            if door {
                self.block(m, (x, 0.01, -0.15), (width, 0.08, 0.54), 0xb2a99e);
                let height = top - 0.45;
                self.block(m, (x, height * 0.5, -0.31), (0.09, height, 0.16), frame);
                for side in [-1., 1.] {
                    let handle = self.at(x + 0.09 * side, 1.08, -0.21);
                    for end in [-1., 1.] {
                        let p = handle + Vec3::Y * (0.21 * end);
                        m.cylinder(p, p - self.out * 0.18, 0.018, 5, BRASS);
                    }
                    m.cylinder(
                        handle - Vec3::Y * 0.21,
                        handle + Vec3::Y * 0.21,
                        0.023,
                        6,
                        BRASS,
                    );
                }
                self.panel(m, (x, 0.16, -0.22), width, 0.23, frame);
                continue;
            }
            self.block(m, (x, 0.16, -0.15), (width, 0.52, 0.54), frame);
            self.block(m, (x, 0.40, 0.11), (width, 0.055, 0.14), BRASS);
            self.display(m, x, width, id, i, top - 0.42);
        }

        let ivory = (id / SHOPS.len()) % 4 == 1;
        let board = if ivory { 0xf3e7d4 } else { color };
        self.block(m, (0., sign, 0.13), (w - 0.28, 0.64, 0.25), board);
        for d in [-0.28, 0.28] {
            self.panel(m, (0., sign + d, 0.263), w - 0.42, 0.022, BRASS);
        }
        let ink = if ivory {
            color
        } else {
            LIT | [0xffe6be, 0xffc28a, 0xd7f0eb][(id / 5) % 3]
        };
        self.lettering(m, name, sign, 0.269, ink);
        if clear && top > 2.65 && matches!(id % 12, 1 | 3 | 4 | 6) {
            self.awning(m, top, color, bay * n as f32);
        }
    }

    fn awning(&self, m: &mut Mesh, top: f32, color: u32, w: f32) {
        let n = (w / 0.32).round() as usize | 1;
        let strip = self.right * (w / n as f32);
        for i in 0..n {
            let cloth = if i % 2 == 0 { color } else { 0xf1ddba };
            let a = self.at(-w * 0.5, top, 0.16) + strip * i as f32;
            let b = a + self.out * 0.93 - Vec3::Y * 0.30;
            m.quad(a, a + strip, b + strip, b, cloth);
            m.quad(
                b,
                b + strip,
                b + strip - Vec3::Y * 0.14,
                b - Vec3::Y * 0.14,
                cloth,
            );
        }
        for side in [-1., 1.] {
            let x = side * (w * 0.5 - 0.14);
            m.cylinder(
                self.at(x, top - 0.42, 0.04),
                self.at(x, top - 0.30, 1.09),
                0.019,
                5,
                IRON,
            );
        }
    }
    fn display(&self, m: &mut Mesh, x: f32, w: f32, id: usize, bay: usize, transom: f32) {
        let tones = [
            0xbb5836, 0xe6be72, 0x537980, 0xe6d6ba, 0x963c47, 0x748667, 0x405569,
        ];
        let k = id + bay;
        let shop = id % SHOPS.len();
        if (matches!(shop, 2 | 5 | 7) && !k.is_multiple_of(3)) || k.is_multiple_of(5) {
            // Gerahmter Kunstdruck mit Passepartout und abstrakter Landschaft.
            let a = x + w * if k.is_multiple_of(2) { -0.08 } else { 0.08 };
            self.block(m, (a, 1.31, -0.38), (1.01, 1.32, 0.06), IRON);
            self.panel(m, (a, 1.31, -0.34), 0.94, 1.25, GLASS | 0xeadcc0);
            self.panel(m, (a, 1.39, -0.32), 0.81, 0.87, GLASS | tones[k % 7]);
            let p = self.at(a - 0.395, 1., -0.30);
            m.tri(
                p,
                p + self.right * 0.79,
                p + self.right * 0.32 + Vec3::Y * 0.49,
                GLASS | tones[(k + 3) % 7],
            );
            self.panel(m, (a, 0.81, -0.32), 0.49, 0.043, GLASS | IRON);
        } else if matches!(shop, 1 | 4 | 6) {
            // Pendelleuchte und Torten auf messingfarbenen Etageren.
            let y = 1.64 + 0.07 * (bay % 3) as f32;
            self.panel(m, (x, (y + transom) * 0.5, -0.15), 0.018, transom - y, IRON);
            let p = self.at(x, y, -0.15);
            m.cylinder(p, p - Vec3::Y * 0.15, 0.17, 8, BRASS);
            m.cylinder(
                p - Vec3::Y * 0.15,
                p - Vec3::Y * 0.20,
                0.15,
                8,
                LIT | 0xffcb76,
            );
            for i in 0..3 {
                let a = x + (i as f32 - 1.) * w * 0.275;
                let height = 0.28 + ((i + k) % 3) as f32 * 0.16;
                self.block(
                    m,
                    (a, 0.42 + height * 0.5, -0.15),
                    (0.06, height, 0.06),
                    BRASS,
                );
                let p = self.at(a, 0.42 + height, -0.15);
                for (offset, thick, rad, tint) in [
                    (0., 0.035, 0.21, BRASS),
                    (
                        0.035,
                        0.165,
                        0.16,
                        GLASS | [0x904533, 0xffdbac, 0xad5461][(k + i) % 3],
                    ),
                    (0.20, 0.035, 0.16, GLASS | 0xffebd0),
                ] {
                    m.cylinder(
                        p + Vec3::Y * offset,
                        p + Vec3::Y * (offset + thick),
                        rad,
                        7,
                        tint,
                    );
                }
            }
        } else if shop == 3 {
            self.block(m, (x, 0.55, -0.19), (w, 0.26, 0.60), 0x6e4534);
            self.flowers(m, x, 0.68, k);
        } else {
            // Die Vorderkanten der Regale tragen die Auslagen. Die Produkte
            // teilen sich die Reflexion der Verglasung mit der Rückwand.
            let count = if shop == 0 { 11 } else { 6 };
            let spacing = w * 0.86 / count as f32;
            for row in 0..2 {
                let y = 0.72 + 0.52 * row as f32;
                self.block(m, (x, y, -0.18), (w, 0.065, 0.43), 0x886042);
                self.panel(m, (x, y - 0.013, 0.04), w * 0.91, 0.022, LIT | 0xe9a659);
                for i in 0..count {
                    let a = x + (i as f32 + 0.5 - count as f32 * 0.5) * spacing;
                    let j = k + i * 3 + row * 2;
                    let h = 0.19 + (j % 5) as f32 * 0.045;
                    let width = spacing * if shop == 0 { 0.92 } else { 0.63 };
                    self.panel(
                        m,
                        (a, y + 0.03 + h * 0.5, -0.035),
                        width,
                        h,
                        GLASS | tones[j % 7],
                    );
                    self.panel(
                        m,
                        (a, y + 0.13, -0.025),
                        width * 0.85,
                        0.047,
                        GLASS | 0xffdfae,
                    );
                    if shop == 9 {
                        self.panel(
                            m,
                            (a, y + 0.06 + h, -0.04),
                            width * 0.6,
                            0.07,
                            GLASS | 0xdcd4c9,
                        );
                    }
                }
            }
        }
    }
}
