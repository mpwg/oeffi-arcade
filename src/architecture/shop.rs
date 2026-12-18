// SPDX-License-Identifier: GPL-3.0-or-later
//! Das Paket liefert Geometrie, Nennmaße und Materialzuordnungen.
//! Die Fassade wird in ihrer eigenen Basis entlang des Grundrisses aufgespannt.
use super::{
    Front, LIT, Mesh, Vec3,
    style::{Architecture, Goods, Rgb},
};
use anyhow::{Context, Result, ensure};
use glam::Mat4;
use oeffi_arcade::{assets, model::Model};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
struct Shop {
    n: usize,
    full: Model,
    light: Model,
}

#[derive(Deserialize)]
pub(super) struct Parts {
    shops: Vec<Shop>,
    pub(super) panel: Model,
    awning: Model,
    flowers: Model,
    displays: BTreeMap<Goods, Model>,
    windows: [Model; 3],
    #[serde(default)]
    window_patterns: Vec<Vec<usize>>,
    pub(super) height: f32,
    pub(super) portal_width: f32,
    awning_width: f32,
    bay_width: f32,
    pier_width: f32,
    display_width: f32,
    label_depth: [f32; 2],
    window_height: f32,
    window_width: f32,
    flower_offset: f32,
    pub trim: [f32; 6],
    pub pipe: [f32; 6],
    wall_slot: u32,
    accent_slot: u32,
}

static PARTS: OnceLock<Parts> = OnceLock::new();
pub(super) fn validate(style: &Architecture) -> Result<()> {
    if PARTS.get().is_none() {
        let data: Parts = assets::load_json("haus/bauteile.json")?;
        ensure!(
            !data.shops.is_empty()
                && data.shops.iter().all(|s| s.n >= 2 && s.n <= 100)
                && [
                    data.height,
                    data.portal_width,
                    data.awning_width,
                    data.bay_width,
                    data.display_width,
                    data.window_width,
                    data.window_height
                ]
                .iter()
                .all(|&d| d > 0.),
            "Ungültige Bauteilmaße in haus/bauteile.json"
        );
        ensure!(
            data.window_patterns
                .iter()
                .all(|pattern| !pattern.is_empty()
                    && pattern.iter().all(|&i| i < data.windows.len())),
            "Ungültige Fensterfolge in haus/bauteile.json"
        );
        PARTS.set(data).ok();
    }
    for i in 0..style.shops.len() {
        ensure!(
            parts().displays.contains_key(&style.shops.pick(i).display),
            "Auslage für {} fehlt in haus/bauteile.json",
            style.shops.pick(i).name
        );
    }
    Ok(())
}

pub(super) fn parts() -> &'static Parts {
    if PARTS.get().is_none() {
        validate(super::current_style()).expect("Fassadenbauteile");
    }
    PARTS.get().unwrap()
}

// An den Nummern in den Meshes hängen Pfade zur gewählten Architekturdatei.
// Beim Laden in Tabellen umsetzen. In der inneren Schleife entfällt die JSON-Suche.
pub(super) fn palette(data: &Architecture) -> Result<Vec<Vec<u32>>> {
    let source = serde_json::to_value(data)?;
    let mapping: BTreeMap<u8, String> = assets::load_json("haus/farben.json")?;
    let mut result = vec![Vec::new(); 256];
    for (number, path) in mapping {
        let mut group = vec![&source];
        for field in path.split('/').skip(1) {
            group = group
                .into_iter()
                .flat_map(|node| {
                    if let (Ok(i), Some(values)) = (field.parse::<usize>(), node.as_array()) {
                        values.iter().cycle().skip(i).take(values.len()).collect()
                    } else {
                        node.get(field).into_iter().collect::<Vec<_>>()
                    }
                })
                .collect();
        }
        ensure!(
            !group.is_empty(),
            "Unbekannter Farbpfad {path} in haus/farben.json"
        );
        result[usize::from(number)] = group
            .into_iter()
            .map(|v| serde_json::from_value::<Rgb>(v.clone()).map(|x| x.0))
            .collect::<Result<_, _>>()
            .with_context(|| format!("Farbe {path} in haus/farben.json"))?;
    }
    Ok(result)
}

impl Front<'_> {
    pub(super) fn tint(&self, seed: usize, wall: u32) -> impl Fn(u32) -> u32 {
        let data = parts();
        move |color| {
            let code = color & 0xffffff;
            let rgb = if code == data.wall_slot {
                wall
            } else if code == data.accent_slot {
                self.style.shops.pick(seed).color.0
            } else if let Some(colors) = self
                .style
                .palette
                .get(code as usize)
                .filter(|c| !c.is_empty())
            {
                colors[seed % colors.len()]
            } else {
                code
            };
            (color & 0xff000000) | rgb
        }
    }

    pub(super) fn transform(&self, x: f32, y: f32, width: f32, height: f32) -> Mat4 {
        Mat4::from_cols(
            (self.right * width).extend(0.),
            (Vec3::Y * height).extend(0.),
            self.out.extend(0.),
            self.at(x, y, 0.).extend(1.),
        )
    }

    pub(super) fn windows(
        &self,
        m: &mut Mesh,
        y: f32,
        step: f32,
        bays: usize,
        id: usize,
        level: usize,
    ) {
        let data = parts();
        let style = &self.style.facade;
        let width = self.width / bays as f32;
        let variant = if level > 0 || id.is_multiple_of(5) {
            0
        } else {
            1 + id % 2
        };
        let pattern = data.window_patterns.get(variant);
        let span = width * style.sill_width_ratio / data.window_width;
        for i in 0..bays {
            let x = (i as f32 + 0.5) * width - self.width * 0.5;
            let index = pattern.map_or(variant, |p| window_index(p, i, bays));
            data.windows[index].place_tinted(
                m,
                self.transform(x, y, span, step / data.window_height),
                self.tint(id, 0),
            );
            if level < 2 && (id + 7 * i + 3 * level).is_multiple_of(9) {
                let sill = y + step * style.sill_height_ratio + data.flower_offset;
                data.flowers
                    .place_tinted(m, self.transform(x, sill, 1., 1.), self.tint(id + i, 0));
            }
        }
    }

    pub(super) fn shop_light(&self, m: &mut Mesh, h: f32, id: usize, wall: u32) {
        self.business(m, h, id, wall, true, false);
    }

    pub(super) fn shop(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, clear: bool) {
        let portal = &self.style.portal;
        if self.width < portal.min_front_m {
            self.business(m, h, id, wall, false, clear);
            return;
        }
        let side = if id % 6 < 3 { -1. } else { 1. };
        let w = portal.width_m;
        let data = parts();
        data.panel.place_tinted(
            m,
            self.transform(
                side * (self.width - w) * 0.5,
                0.,
                w / data.portal_width,
                h / data.height,
            ),
            self.tint(id, wall),
        );
        let shop = Front {
            mid: self.at(-side * w * 0.5, 0., 0.),
            width: self.width - w,
            ..*self
        };
        shop.business(m, h, id, wall, false, clear);
    }

    fn business(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, light: bool, clear: bool) {
        let data = parts();
        let face = &self.style.shopfront;
        let shop = self.style.shops.pick(id);
        let bay = if light { face.light_bay_m } else { face.bay_m };
        let count = (self.width / bay).round() as usize;
        let display = data
            .shops
            .iter()
            .min_by_key(|s| s.n.abs_diff(count))
            .unwrap();
        let sy = h / data.height;
        let sx = self.width / (data.bay_width * display.n as f32 + data.pier_width);
        let model = if light { &display.light } else { &display.full };
        model.place_tinted(m, self.transform(0., 0., sx, sy), self.tint(id, wall));
        let sign = (data.height - face.sign_height_m).min(face.sign_center_max_m) * sy;
        let name = shop.name.as_str();
        let step =
            ((self.width - data.pier_width) / (name.len() * 6) as f32).min(face.letter_step_m);
        m.text(
            self.at(
                -step * (name.len() * 3) as f32,
                sign + face.letter_top_m * sy,
                data.label_depth[usize::from(!light)],
            ),
            self.right * step,
            -Vec3::Y * face.letter_row_m * sy,
            name,
            LIT | face.lettering.color(id / 5),
        );
        if light {
            return;
        }
        let pitch = data.bay_width * sx;
        for i in 1..display.n {
            let x = (i as f32 + 0.5 - display.n as f32 * 0.5) * pitch;
            data.displays[&shop.display].place_tinted(
                m,
                self.transform(x, 0., pitch / data.bay_width, sy),
                self.tint(id + i, wall),
            );
        }
        let top = sign - face.sign_height_m * sy * 0.5;
        if clear && top > 2.65 && shop.awning {
            data.awning.place_tinted(
                m,
                self.transform(0., top, pitch * display.n as f32 / data.awning_width, 1.),
                self.tint(id, wall),
            );
        }
    }
}

// Von beiden Rändern zur Mitte lesen, damit auch kurze Fronten symmetrisch bleiben.
fn window_index(pattern: &[usize], i: usize, bays: usize) -> usize {
    pattern[i.min(bays - 1 - i) % pattern.len()]
}

#[test]
fn window_patterns_mirror_and_repeat_on_both_sides() {
    let row = |n| {
        (0..n)
            .map(|i| window_index(&[2, 0, 1], i, n))
            .collect::<Vec<_>>()
    };
    assert_eq!(row(1), [2]);
    assert_eq!(row(4), [2, 0, 0, 2]);
    assert_eq!(row(7), [2, 0, 1, 2, 1, 0, 2]);
}
