// SPDX-License-Identifier: AGPL-3.0-or-later
//! Auswahl nach dem nächsten Halt, individuelle Ergänzungen nach Adresspunkt.
use super::{Building, Front, Mesh, Route, Vec2, shop};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec3};
use oeffi_arcade::{assets, model::Model};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
pub(super) struct Plan {
    pub sections: BTreeMap<String, Section>,
    pub details: Vec<Detail>,
    pub balcony: Model,
    pub attic: Model,
    windows: Vec<Model>,
    entrance: Model,
    podium: Model,
    bay_width: f32,
    height: f32,
}

#[derive(Deserialize)]
pub(super) struct Section {
    pub walls: Vec<usize>,
    pub housing: u32,
    pub modern_above: f32,
}

#[derive(Deserialize)]
pub(super) struct Detail {
    pub name: String,
    anchor: Vec2,
    origin: Vec3,
    yaw: f32,
    model: Model,
    pub wall: usize,
}

impl Detail {
    pub fn matches(&self, b: &Building) -> bool {
        // Punkt-im-Polygon-Test, auch für konkave Baukörper.
        let p = self.anchor;
        b.base
            .iter()
            .zip(b.base.iter().cycle().skip(1))
            .filter(|&(&a, &b)| {
                (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
            })
            .count()
            % 2
            == 1
    }
    pub fn place(&self, mesh: &mut Mesh) {
        self.model.place(
            mesh,
            Mat4::from_translation(self.origin) * Mat4::from_rotation_y(self.yaw.to_radians()),
        );
    }
}

impl Plan {
    pub fn dwelling(
        &self,
        m: &mut Mesh,
        f: &Front,
        h: f32,
        floors: u8,
        id: usize,
        street_side: bool,
    ) {
        let n = (f.width / self.bay_width).round().max(1.) as usize;
        let width = f.width / n as f32;
        let step = h / floors as f32;
        for row in 0..floors {
            for i in 0..n {
                let x = (i as f32 + 0.5) * width - f.width * 0.5;
                let model = if row == 0 && i == id % n && n > 1 && street_side {
                    &self.entrance
                } else {
                    &self.windows
                        [(id + usize::from((i + id).is_multiple_of(5))) % self.windows.len()]
                };
                model.place(
                    m,
                    f.transform(
                        x,
                        row as f32 * step,
                        (width / self.bay_width).min(1.1),
                        (step / 3.).min(1.14),
                    ),
                );
            }
        }
    }

    pub fn section(&self, route: &Route, mid: Vec2) -> Option<&Section> {
        let i = route
            .stops
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.distance_squared(mid).total_cmp(&b.distance_squared(mid)))?
            .0;
        self.sections.get(&route.names[i])
    }
}

fn plan() -> Result<&'static Plan> {
    static DATA: OnceLock<Result<Plan, String>> = OnceLock::new();
    DATA.get_or_init(|| load().map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

fn load() -> Result<Plan> {
    let data: Plan = assets::load_json("haus/viertel.json")?;
    ensure!(
        data.height > 0.
            && data.bay_width >= 1.
            && !data.windows.is_empty()
            && !data.sections.is_empty()
            && data
                .sections
                .values()
                .all(|s| !s.walls.is_empty() && s.housing <= 100 && s.modern_above > 0.)
            && data.details.iter().all(|d| !d.name.is_empty()),
        "Ungültige Fassadendaten in haus/viertel.json"
    );
    Ok(data)
}

pub(super) fn validate() -> Result<()> {
    plan().map(drop)
}
pub(super) fn get() -> &'static Plan {
    plan().expect("Straßenabschnitte")
}

impl Front<'_> {
    pub(super) fn housing(&self, mesh: &mut Mesh, h: f32, id: usize, wall: u32) {
        let data = get();
        let count = (self.width / data.bay_width).round().max(1.) as usize;
        let width = self.width / count as f32;
        let parts = shop::parts();
        for i in 0..count {
            let x = (i as f32 + 0.5) * width - self.width * 0.5;
            let (model, w, y) = if i == id % count {
                (&parts.panel, parts.portal_width, parts.height)
            } else {
                (&data.podium, data.bay_width, data.height)
            };
            model.place_tinted(
                mesh,
                self.transform(x, 0., width / w, h / y),
                self.tint(id, wall),
            );
        }
    }
}
