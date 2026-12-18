// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein Haus kann an mehreren Straßen liegen und mehrere Lokale je Front haben.
//! Der Schlüssel folgt den zentimetergenauen Kanten der Wiener Spielkarte.
use super::{Front, Mesh, shop, style::Shop};
use anyhow::{Result, ensure};
use glam::Vec2;
use oeffi_arcade::assets;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

type Edge = [i32; 4];

fn key(a: Vec2, b: Vec2) -> Edge {
    [a.x, a.y, b.x, b.y].map(|v| (v * 100.).round() as i32)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    edge: [Vec2; 2],
    units: Vec<Unit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Unit {
    // Anteil an der gesamten Front bis zum rechten Rand, von der Straße gesehen.
    until: f32,
    source: Option<String>,
    shop: Option<Shop>,
}

pub(super) struct Register(BTreeMap<Edge, Vec<Unit>>);

impl Register {
    fn new(rows: Vec<Row>) -> Result<Self> {
        let mut map = BTreeMap::new();
        for Row {
            edge: [a, b],
            units,
        } in rows
        {
            let width = a.distance(b);
            let mut start = 0.;
            for unit in &units {
                ensure!(
                    (unit.until - start) * width >= 1. && unit.until <= 1.,
                    "Ungültige Aufteilung der Front {a}–{b}"
                );
                if let Some(store) = &unit.shop {
                    ensure!(
                        unit.source.as_deref().is_some_and(|s| !s.trim().is_empty())
                            && !store.name.trim().is_empty(),
                        "Lokal ohne Namen oder Beleg bei {a}"
                    );
                    shop::validate_shop(store)?;
                } else {
                    ensure!(unit.source.is_none(), "Beleg ohne Geschäft bei {a}");
                }
                start = unit.until;
            }
            ensure!(start == 1., "Lücke am Ende der Front {a}–{b}");
            ensure!(
                map.insert(key(a, b), units).is_none(),
                "Doppelte Front {a}–{b}"
            );
        }
        Ok(Self(map))
    }
    pub(super) fn find(&self, a: Vec2, b: Vec2, winding: f32) -> Option<&[Unit]> {
        let k = if winding > 0. { key(b, a) } else { key(a, b) };
        self.0.get(&k).map(Vec::as_slice)
    }
}

pub(super) fn register() -> Result<&'static Register> {
    static DATA: OnceLock<Result<Register, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        assets::load_json("haus/lokale.json")
            .and_then(Register::new)
            .map_err(|e| format!("haus/lokale.json: {e:#}"))
    })
    .as_ref()
    .map_err(|s| anyhow::anyhow!("{s}"))
}

impl Front<'_> {
    pub(super) fn units(&self, m: &mut Mesh, units: &[Unit], floor: shop::Floor) {
        let mut start = 0.;
        for (i, u) in units.iter().enumerate() {
            let width = self.width * (u.until - start);
            let mid = self.at(self.width * (start + u.until - 1.) * 0.5, 0., 0.);
            let part = Front {
                mid,
                width,
                ..*self
            };
            if let Some(store) = &u.shop {
                part.business(
                    m,
                    shop::Floor {
                        seed: floor.seed + i,
                        ..floor
                    },
                    store,
                    u.source.as_deref(),
                );
            } else {
                let parts = shop::parts();
                parts.panel.place_tinted(
                    m,
                    part.transform(
                        0.,
                        0.,
                        width / parts.portal_width,
                        floor.height / parts.height,
                    ),
                    self.tint(floor.seed + i, floor.wall),
                );
            }
            start = u.until;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oeffi_arcade::route::Route;
    use serde_json::json;

    #[test]
    fn concurrent_stores_have_distinct_spans_and_provenance() {
        let rows =
            |units| serde_json::from_value(json!([{"edge":[[0,0],[12,0]],"units":units}])).unwrap();
        for bad in [
            json!([{"until":0.95}]),
            json!([{"until":0.8},{"until":0.5},{"until":1.0}]),
            json!([{"until":1.0,"shop":{"color":"#000000","display":"books","name":"Ähren","awning":false}}]),
        ] {
            assert!(Register::new(rows(bad)).is_err());
        }
    }

    #[test]
    fn invalid_components_fail_before_building_the_mesh() {
        let row = json!({"edge":[[0,0],[12,0]],"units":[{
            "until":1.0, "source":"node/442579134/history/18",
            "shop":{"color":"#000000","display":"cafe","name":"Café Ritter","awning":false}
        }]});
        let check = |rows| Register::new(serde_json::from_value(rows).unwrap());
        assert!(check(json!([row])).is_ok());
        assert!(check(json!([row, row])).is_err());
        for (field, invalid) in [("name", "🚌"), ("display", "?"), ("lettering", "?")] {
            let mut bad = row.clone();
            bad["units"][0]["shop"][field] = json!(invalid);
            assert!(check(json!([bad])).is_err(), "{field}");
        }
    }

    #[test]
    fn no_unverified_labels_and_distinct_shops_on_one_house() {
        let style = super::super::current_style();
        assert!((0..style.shops.len()).all(|i| style.shops.pick(i).name.is_empty()));
        let data = register().unwrap();
        let occupants = data
            .0
            .values()
            .find(|units| {
                units.iter().any(|unit| {
                    unit.source
                        .as_deref()
                        .is_some_and(|s| s.starts_with("node/1460955715/"))
                })
            })
            .unwrap();
        let names = occupants
            .iter()
            .filter_map(|u| u.shop.as_ref().map(|s| s.name.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(names, ["NEW YORKER", "Dunkin'", "ANKER", "Clout"]);
        for units in data.0.values() {
            for source in units.iter().filter_map(|u| u.source.as_ref()) {
                let fragments = source.split('/').collect::<Vec<_>>();
                assert!(
                    matches!(fragments.as_slice(), ["node" | "way" | "relation", id, "history", v] if id.parse::<u64>().is_ok() && v.parse::<u32>().is_ok()),
                    "{source}"
                );
            }
        }
    }

    #[test]
    fn each_storefront_survives_both_map_imports() {
        let data = register().unwrap();
        let mut covered = BTreeMap::new();
        for route in [Route::full(), Route::vienna()] {
            let mut matches = BTreeMap::new();
            for house in &route.buildings {
                let b = &house.base;
                let pairs = || b.iter().copied().zip(b.iter().copied().cycle().skip(1));
                let winding = pairs().map(|(a, b)| a.perp_dot(b)).sum::<f32>().signum();
                for (a, b) in pairs() {
                    let Some(units) = data.find(a, b, winding) else {
                        continue;
                    };
                    let edge = if winding > 0. { key(b, a) } else { key(a, b) };
                    assert!(
                        matches.insert(edge, units.len()).is_none(),
                        "Mehrdeutige Ladenfront {edge:?}"
                    );
                    assert!(
                        house.height >= 6.5 && house.storeys() >= 2,
                        "Unterdrückte Ladenfront {edge:?}"
                    );
                    assert_eq!(units.len(), data.find(b, a, -winding).unwrap().len());
                    for unit in units {
                        if let Some(shop) = &unit.shop {
                            covered
                                .entry(shop.name.as_str())
                                .or_insert_with(Vec::new)
                                .push(route.is_full());
                        }
                    }
                }
            }
            if route.is_full() {
                for edge in data.0.keys() {
                    assert!(matches.contains_key(edge), "Verwaiste Front {edge:?}");
                }
            }
        }
        for name in ["Café Ritter", "ANKER", "Swatch", "TUREK", "Apollo"] {
            assert!(
                covered[name].contains(&true) && covered[name].contains(&false),
                "{name}"
            );
        }
    }
}
