// SPDX-License-Identifier: AGPL-3.0-or-later
//! Das Paket liefert Geometrie, Nennmaße und Materialzuordnungen.
//! Die Fassade wird in ihrer eigenen Basis entlang des Grundrisses aufgespannt.
use super::{
    Front, LIT, Mesh, Vec3,
    style::{Architecture, Rgb, Shop as Tenant},
};
use anyhow::{Context, Result, ensure};
use glam::Mat4;
use oeffi_arcade::{assets, model::Model};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Clone, Copy)]
pub(super) struct Floor {
    pub height: f32,
    pub seed: usize,
    pub wall: u32,
    pub light: bool,
    pub clear: bool,
}

#[derive(Deserialize)]
struct Lettering {
    color: u32,
    tracking: f32,
    lean: f32,
}

#[derive(Deserialize)]
struct Shop {
    n: usize,
    full: Model,
    light: Model,
}

#[derive(Deserialize)]
struct Storefront {
    model: Model,
    width: f32,
    minimum: f32,
    sign: f32,
}

#[derive(Deserialize)]
pub(super) struct Parts {
    fronts: BTreeMap<String, Storefront>,
    shops: Vec<Shop>,
    pub(super) panel: Model,
    awning: Model,
    flowers: Model,
    displays: BTreeMap<String, Model>,
    lettering: BTreeMap<String, Lettering>,
    rooms: Vec<Option<Model>>,
    reveals: Vec<Model>,
    sign_slot: u32,
    windows: Vec<Model>,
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

#[derive(Deserialize)]
struct Glyph(f32, Vec<[f32; 6]>);
type Alphabet = BTreeMap<char, Glyph>;
fn alphabet() -> Result<&'static Alphabet> {
    static FONT: OnceLock<Result<Alphabet, String>> = OnceLock::new();
    FONT.get_or_init(|| assets::load_json("haus/buchstaben.json").map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

fn load_parts() -> Result<Parts> {
    let data: Parts = assets::load_json("haus/bauteile.json")?;
    ensure!(
        !data.shops.is_empty()
            && data.fronts.values().all(|f| f.width > 0. && f.minimum > 0.)
            && !data.window_patterns.is_empty()
            && !data.rooms.is_empty()
            && !data.reveals.is_empty()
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
            .all(|pattern| !pattern.is_empty() && pattern.iter().all(|&i| i < data.windows.len())),
        "Ungültige Fensterfolge in haus/bauteile.json"
    );
    ensure!(
        data.pier_width > 0.
            && data.pier_width < 1.
            && data
                .lettering
                .values()
                .all(|l| l.tracking >= 0. && l.lean.abs() <= 1.),
        "Ungültige Schildmaße oder Schriftstile in haus/bauteile.json"
    );
    Ok(data)
}

fn try_parts() -> Result<&'static Parts> {
    static DATA: OnceLock<Result<Parts, String>> = OnceLock::new();
    DATA.get_or_init(|| load_parts().map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

pub(super) fn validate(style: &Architecture) -> Result<()> {
    for i in 0..style.shops.len() {
        validate_shop(style.shops.pick(i))?;
    }
    Ok(())
}

pub(super) fn validate_shop(store: &Tenant) -> Result<()> {
    let data = try_parts()?;
    ensure!(
        data.displays.contains_key(&store.display),
        "Auslage für {} fehlt in haus/bauteile.json",
        store.name
    );
    if let Some(look) = &store.lettering {
        ensure!(
            data.lettering.contains_key(look),
            "Schriftstil {look} fehlt in haus/bauteile.json"
        );
    }
    let font = alphabet()?;
    for c in store.name.chars() {
        ensure!(
            font.get(&c)
                .is_some_and(|g| g.0 > 0. && (c == ' ' || !g.1.is_empty())),
            "Buchstabe {c} für {} fehlt in haus/buchstaben.json",
            store.name
        );
    }
    Ok(())
}

pub(super) fn parts() -> &'static Parts {
    try_parts().expect("Fassadenbauteile")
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
        self.shades(seed, wall, self.style.shops.pick(seed).color.0)
    }
    fn shades(&self, seed: usize, wall: u32, accent: u32) -> impl Fn(u32) -> u32 {
        let data = parts();
        move |color| {
            let code = color & 0xffffff;
            let rgb = if code == data.wall_slot {
                wall
            } else if code == data.accent_slot || code == data.sign_slot {
                accent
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
        let pattern = &data.window_patterns[id % data.window_patterns.len()];
        let span = width * style.sill_width_ratio / data.window_width;
        for i in 0..bays {
            let x = (i as f32 + 0.5) * width - self.width * 0.5;
            let index = window_index(pattern, i, bays);
            data.windows[index].place_tinted(
                m,
                self.transform(x, y, span, step / data.window_height),
                self.tint(id, 0),
            );
            // Abwechslung pro Wohnung, stabil über Kameras und Fahrten.
            let seed = (id ^ (i * 2269 + level * 977)).wrapping_mul(2654435761) >> 12;
            if let Some(room) = &data.rooms[seed % data.rooms.len()] {
                room.place_tinted(
                    m,
                    self.transform(x, y, span, step / data.window_height),
                    self.tint(seed, 0),
                );
            }
            if level < 2 && seed.is_multiple_of(4) {
                let sill = y + step * style.sill_height_ratio + data.flower_offset;
                data.flowers
                    .place_tinted(m, self.transform(x, sill, 1., 1.), self.tint(id + i, 0));
            }
        }
    }

    pub(super) fn shop_light(&self, m: &mut Mesh, h: f32, id: usize, wall: u32) {
        self.business(
            m,
            Floor {
                height: h,
                seed: id,
                wall,
                light: true,
                clear: false,
            },
            self.style.shops.pick(id),
            None,
        );
    }

    pub(super) fn shop(&self, m: &mut Mesh, h: f32, id: usize, wall: u32, clear: bool) {
        let portal = &self.style.portal;
        let floor = Floor {
            height: h,
            seed: id,
            wall,
            light: false,
            clear,
        };
        let store = self.style.shops.pick(id);
        if self.width < portal.min_front_m {
            self.business(m, floor, store, None);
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
        shop.business(m, floor, store, None);
    }

    pub(super) fn business(&self, m: &mut Mesh, floor: Floor, shop: &Tenant, source: Option<&str>) {
        let Floor {
            height: h,
            seed: id,
            wall,
            light,
            clear,
        } = floor;
        let data = parts();
        let face = &self.style.shopfront;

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
        let lintel = if shop.name.is_empty() {
            wall
        } else {
            shop.color.0
        };
        if let Some(front) = source
            .and_then(|s| data.fronts.get(s))
            .filter(|f| !light && self.width >= f.minimum)
        {
            front
                .model
                .place(m, self.transform(0., 0., self.width / front.width, sy));
            self.letters(m, shop, id, front.sign * sy, sy, false);
            return;
        }
        model.place_tinted(
            m,
            self.transform(0., 0., sx, sy),
            self.shades(id, wall, lintel),
        );
        let sign = (data.height - face.sign_height_m).min(face.sign_center_max_m) * sy;
        if !shop.name.is_empty() {
            self.letters(m, shop, id, sign, sy, light);
        }
        if light {
            return;
        }
        let pitch = data.bay_width * sx;
        for i in 0..display.n {
            let x = (i as f32 + 0.5 - display.n as f32 * 0.5) * pitch;
            data.reveals[(id + i) % data.reveals.len()].place_tinted(
                m,
                self.transform(x, 0., sx, sy),
                self.shades(id + i, wall, shop.color.0),
            );
        }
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
                self.shades(id, wall, shop.color.0),
            );
        }
    }

    fn letters(&self, m: &mut Mesh, shop: &Tenant, id: usize, sign: f32, sy: f32, light: bool) {
        let font = alphabet().expect("Schrift für Ladenlokale");
        let face = &self.style.shopfront;
        let data = parts();
        let fallback = Lettering {
            color: LIT | face.lettering.color(id / 5),
            tracking: 60.,
            lean: 0.,
        };
        let look = shop
            .lettering
            .as_ref()
            .map_or(&fallback, |s| &data.lettering[s]);
        let run = shop.name.chars().map(|c| &font[&c]);
        let length = run
            .clone()
            .map(|glyph| glyph.0 + look.tracking)
            .sum::<f32>()
            - look.tracking;
        let dy = face.letter_row_m * sy * 11. / 1000.;
        let dx = ((self.width - data.pier_width) / length).min(face.letter_step_m * 10. / 1000.);
        let mut pen = -length * dx * 0.5;
        let base = sign - face.letter_top_m * sy;
        for glyph in run {
            let point = |x, y| {
                self.at(
                    pen + (x + y * look.lean) * dx,
                    base + y * dy,
                    data.label_depth[usize::from(!light)],
                )
            };
            for &[a, b, c, d, e, f] in &glyph.1 {
                m.tri(point(a, b), point(c, d), point(e, f), look.color);
            }
            pen += (glyph.0 + look.tracking) * dx;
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
