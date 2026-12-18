// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Front, GLASS, LIT, Mesh, Vec3, style::Goods};

impl Front<'_> {
    pub(super) fn shop_light(&self, m: &mut Mesh, h: f32, id: usize, wall: u32) {
        let w = self.width;
        let face = &self.style.shopfront;
        let sign = (h - face.sign_height_m).min(face.sign_center_max_m);
        let n = (w / face.light_bay_m).round().max(2.) as usize;
        let bay = (w - 0.45) / n as f32;
        self.panel(m, (0., h * 0.5 - 0.05, 0.), w, h + 0.1, wall);
        self.panel(
            m,
            (0., sign * 0.45, 0.03),
            w - 0.42,
            sign * 0.9,
            face.iron.0,
        );
        for i in 0..n {
            let x = bay * (i as f32 + 0.5 - n as f32 * 0.5);
            let sill = if i == id % n { 0.02 } else { 0.4 };
            let top = sign - face.sign_height_m * 0.5;
            self.panel(
                m,
                (x, (top + sill) * 0.5, 0.06),
                bay - 0.16,
                top - sill,
                GLASS | face.light_glass.0,
            );
            self.panel(m, (x, top - 0.4, 0.08), bay - 0.16, 0.05, face.iron.0);
            self.panel(
                m,
                (x, top - 0.18, 0.08),
                bay * 0.5,
                0.035,
                LIT | face.light_transom.0,
            );
        }
        let shop = self.style.shops.pick(id);
        let (name, color) = (shop.name.as_str(), shop.color.0);
        self.panel(m, (0., sign, 0.1), w - 0.28, face.sign_height_m, color);
        self.lettering(m, name, sign, 0.118, LIT | face.lettering.color(0));
    }

    fn lettering(&self, m: &mut Mesh, name: &str, y: f32, z: f32, c: u32) {
        let face = &self.style.shopfront;
        let step = ((self.width - 0.86) / (name.len() * 6) as f32).min(face.letter_step_m);
        m.text(
            self.at(-step * (name.len() * 3) as f32, y + face.letter_top_m, z),
            self.right * step,
            -Vec3::Y * face.letter_row_m,
            name,
            c,
        );
    }

    pub(super) fn shop(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, clear: bool) {
        let width = self.style.portal.width_m;
        if self.width < self.style.portal.min_front_m {
            self.business(m, h, id, wall, clear);
            return;
        }
        let side = if id % 6 < 3 { -1. } else { 1. };
        let portal = Front {
            mid: self.at(side * (self.width * 0.5 - (width * 0.5)), 0., 0.),
            width,
            ..*self
        };
        portal.portal(m, h, wall, id);
        let shop = Front {
            mid: self.at(-side * (width * 0.5), 0., 0.),
            width: self.width - width,
            ..*self
        };
        shop.business(m, h, id, wall, clear);
    }

    fn portal(&self, m: &mut Mesh, h: f32, wall: u32, id: usize) {
        let face = &self.style.shopfront;
        let portal = &self.style.portal;
        let door = portal.doors.pick(id);
        let (oak, panel) = (door.wood.0, door.panel.0);
        let stone = portal.stone.0;
        self.block(
            m,
            (0., h * 0.5 - 0.05, -0.05),
            (self.width, h + 0.1, 0.12),
            wall,
        );
        self.block(
            m,
            (0., h - 0.1, 0.10),
            (self.width, 0.17, 0.34),
            face.cornice.0,
        );
        self.block(
            m,
            (0., h - 0.23, 0.07),
            (self.width, 0.09, 0.21),
            face.molding.0,
        );
        self.block(m, (0., 1.1, 0.04), (1.8, 2.2, 0.1), oak);
        for side in [-1., 1.] {
            let x = side * 0.45;
            self.block(m, (side, 1.1, 0.11), (0.2, 2.2, 0.23), stone);
            self.block(m, (side, 2.16, 0.14), (0.31, 0.11, 0.28), stone);
            self.block(m, (x, 0.52, 0.10), (0.71, 0.76, 0.07), panel);
            self.panel(m, (x, 1.53, 0.1), 0.66, 1., GLASS | portal.glass.0);
            for offset in [-0.2, 0., 0.2] {
                self.panel(m, (x + offset, 1.53, 0.118), 0.027, 1., oak);
            }
            self.block(
                m,
                (side * 0.11, 1.05, 0.135),
                (0.045, 0.24, 0.1),
                face.brass.0,
            );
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
                GLASS | portal.fanlight.0,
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
        let face = &self.style.shopfront;
        let sign = (h - face.sign_height_m).min(face.sign_center_max_m);
        let top = sign - face.sign_height_m * 0.5;
        let w = self.width;
        let n = (w / face.bay_m).round().max(2.) as usize;
        let bay = (w - 0.46) / n as f32;
        let shop = self.style.shops.pick(id);
        let (name, color) = (shop.name.as_str(), shop.color.0);
        let frame = [face.iron.0, face.wood.0, color, face.charcoal.0][(id / 7) % 4];
        // Eine zurückgesetzte Wand und durchgehende Laibungen schließen die
        // Nischen auch beim Vorbeifahren aus einem sehr flachen Blickwinkel.
        self.panel(m, (0., h * 0.5 - 0.05, -0.41), w, h + 0.1, wall);
        self.block(m, (0., (h + top) * 0.5, -0.18), (w, h - top, 0.48), wall);
        self.block(m, (0., h - 0.1, 0.10), (w, 0.17, 0.34), face.cornice.0);
        self.block(m, (0., h - 0.23, 0.07), (w, 0.09, 0.21), face.molding.0);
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
            self.panel(m, (x, top * 0.5, 0.155), 0.018, top, face.brass.0);
        }
        let entrance = (id / 3) % n;
        for i in 0..n {
            let x = (i as f32 + 0.5 - n as f32 * 0.5) * bay;
            let width = bay - 0.14;
            let door = i == entrance;
            let bottom = if door { 0. } else { 0.42 };
            let glass = face.glass.color(id + i);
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
                LIT | face.transom_light.0,
            );
            if door {
                self.block(m, (x, 0.01, -0.15), (width, 0.08, 0.54), face.sill.0);
                let height = top - 0.45;
                self.block(m, (x, height * 0.5, -0.31), (0.09, height, 0.16), frame);
                for side in [-1., 1.] {
                    let handle = self.at(x + 0.09 * side, 1.08, -0.21);
                    for end in [-1., 1.] {
                        let p = handle + Vec3::Y * (0.21 * end);
                        m.cylinder(p, p - self.out * 0.18, 0.018, 5, face.brass.0);
                    }
                    m.cylinder(
                        handle - Vec3::Y * 0.21,
                        handle + Vec3::Y * 0.21,
                        0.023,
                        6,
                        face.brass.0,
                    );
                }
                self.panel(m, (x, 0.16, -0.22), width, 0.23, frame);
                continue;
            }
            self.block(m, (x, 0.16, -0.15), (width, 0.52, 0.54), frame);
            self.block(m, (x, 0.40, 0.11), (width, 0.055, 0.14), face.brass.0);
            self.display(m, x, width, id, i, top - 0.42);
        }

        let ivory = (id / self.style.shops.len()) % 4 == 1;
        let board = if ivory { face.ivory.0 } else { color };
        self.block(
            m,
            (0., sign, 0.13),
            (w - 0.28, face.sign_height_m, 0.25),
            board,
        );
        for d in [-0.28, 0.28] {
            self.panel(m, (0., sign + d, 0.263), w - 0.42, 0.022, face.brass.0);
        }
        let ink = if ivory {
            color
        } else {
            LIT | face.lettering.color(id / 5)
        };
        self.lettering(m, name, sign, 0.269, ink);
        if clear && top > 2.65 && shop.awning {
            self.awning(m, top, color, bay * n as f32);
        }
    }

    fn awning(&self, m: &mut Mesh, top: f32, color: u32, w: f32) {
        let face = &self.style.shopfront;
        let n = (w / face.awning_stripe_m).round() as usize | 1;
        let strip = self.right * (w / n as f32);
        for i in 0..n {
            let cloth = if i % 2 == 0 { color } else { face.canvas.0 };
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
                face.iron.0,
            );
        }
    }
    fn display(&self, m: &mut Mesh, x: f32, w: f32, id: usize, bay: usize, transom: f32) {
        let face = &self.style.shopfront;
        let display = &self.style.display;
        let k = id + bay;
        let goods = &self.style.shops.pick(id).display;
        if (matches!(goods, Goods::Prints) && !k.is_multiple_of(3)) || k.is_multiple_of(5) {
            // Gerahmter Kunstdruck mit Passepartout und abstrakter Landschaft.
            let a = x + w * if k.is_multiple_of(2) { -0.08 } else { 0.08 };
            self.block(m, (a, 1.31, -0.38), (1.01, 1.32, 0.06), face.iron.0);
            self.panel(m, (a, 1.31, -0.34), 0.94, 1.25, GLASS | display.mount.0);
            self.panel(
                m,
                (a, 1.39, -0.32),
                0.81,
                0.87,
                GLASS | display.colors.color(k),
            );
            let p = self.at(a - 0.395, 1., -0.30);
            m.tri(
                p,
                p + self.right * 0.79,
                p + self.right * 0.32 + Vec3::Y * 0.49,
                GLASS | display.colors.color(k + 3),
            );
            self.panel(m, (a, 0.81, -0.32), 0.49, 0.043, GLASS | face.iron.0);
        } else if matches!(goods, Goods::Cakes) {
            // Pendelleuchte und Torten auf messingfarbenen Etageren.
            let y = display.pendant_height_m + 0.07 * (bay % 3) as f32;
            self.panel(
                m,
                (x, (y + transom) * 0.5, -0.15),
                0.018,
                transom - y,
                face.iron.0,
            );
            let p = self.at(x, y, -0.15);
            m.cylinder(p, p - Vec3::Y * 0.15, 0.17, 8, face.brass.0);
            m.cylinder(
                p - Vec3::Y * 0.15,
                p - Vec3::Y * 0.20,
                0.15,
                8,
                LIT | display.pendant.0,
            );
            for i in 0..3 {
                let a = x + (i as f32 - 1.) * w * 0.275;
                let height = 0.28 + ((i + k) % 3) as f32 * 0.16;
                self.block(
                    m,
                    (a, 0.42 + height * 0.5, -0.15),
                    (0.06, height, 0.06),
                    face.brass.0,
                );
                let p = self.at(a, 0.42 + height, -0.15);
                for (offset, thick, rad, tint) in [
                    (0., 0.035, 0.21, face.brass.0),
                    (0.035, 0.165, 0.16, GLASS | display.cakes.color(k + i)),
                    (0.20, 0.035, 0.16, GLASS | display.icing.0),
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
        } else if matches!(goods, Goods::Flowers) {
            self.block(m, (x, 0.55, -0.19), (w, 0.26, 0.60), display.planter.0);
            self.flowers(m, x, 0.68, k);
        } else {
            // Die Vorderkanten der Regale tragen die Auslagen. Die Produkte
            // teilen sich die Reflexion der Verglasung mit der Rückwand.
            let count = if matches!(goods, Goods::Books) {
                display.books_per_row
            } else {
                display.products_per_row
            };
            let spacing = w * 0.86 / count as f32;
            for row in 0..2 {
                let y = display.shelf_height_m + display.shelf_spacing_m * row as f32;
                self.block(m, (x, y, -0.18), (w, 0.065, 0.43), display.shelf.0);
                self.panel(
                    m,
                    (x, y - 0.013, 0.04),
                    w * 0.91,
                    0.022,
                    LIT | display.strip_light.0,
                );
                for i in 0..count {
                    let a = x + (i as f32 + 0.5 - count as f32 * 0.5) * spacing;
                    let j = k + i * 3 + row * 2;
                    let h = 0.19 + (j % 5) as f32 * 0.045;
                    let width = spacing
                        * if matches!(goods, Goods::Books) {
                            0.92
                        } else {
                            0.63
                        };
                    self.panel(
                        m,
                        (a, y + 0.03 + h * 0.5, -0.035),
                        width,
                        h,
                        GLASS | display.colors.color(j),
                    );
                    self.panel(
                        m,
                        (a, y + 0.13, -0.025),
                        width * 0.85,
                        0.047,
                        GLASS | display.label.0,
                    );
                    if matches!(goods, Goods::Bottles) {
                        self.panel(
                            m,
                            (a, y + 0.06 + h, -0.04),
                            width * 0.6,
                            0.07,
                            GLASS | display.cap.0,
                        );
                    }
                }
            }
        }
    }
}
