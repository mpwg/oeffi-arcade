// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};

#[cfg(test)]
pub(super) const SOURCE: &str = include_str!("../../assets/architektur.json");

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Architecture {
    #[serde(skip)]
    pub palette: Vec<Vec<u32>>,
    pub facade: Facade,
    pub flowers: Flowers,
    pub portal: Portal,
    pub shopfront: Shopfront,
    pub display: Display,
    pub shops: Choices<Shop>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Facade {
    pub walls: Choices<Rgb>,
    pub roofs: Choices<Rgb>,
    pub stone: Choices<Rgb>,
    pub cornice: Rgb,
    pub downpipe: Rgb,
    pub modern_bay_m: f32,
    pub historic_bay_m: f32,
    pub ground_floor_extra_m: f32,
    pub ground_floor_min_m: f32,
    pub ground_floor_max_m: f32,
    pub sill_height_ratio: f32,
    pub lintel_height_ratio: f32,
    pub sill_width_ratio: f32,
    pub lintel_width_ratio: f32,
    pub jamb_offset_ratio: f32,
    pub jamb_width_ratio: f32,
    pub pediment_height_ratio: f32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Flowers {
    pub pots: Choices<Rgb>,
    pub leaves: Choices<Rgb>,
    pub blooms: Choices<Rgb>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Portal {
    pub min_front_m: f32,
    pub width_m: f32,
    pub stone: Rgb,
    pub glass: Rgb,
    pub fanlight: Rgb,
    pub doors: Choices<Door>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Door {
    pub wood: Rgb,
    pub panel: Rgb,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Shopfront {
    pub bay_m: f32,
    pub light_bay_m: f32,
    pub sign_height_m: f32,
    pub sign_center_max_m: f32,
    pub letter_step_m: f32,
    pub letter_row_m: f32,
    pub letter_top_m: f32,
    pub awning_stripe_m: f32,
    pub iron: Rgb,
    pub brass: Rgb,
    pub wood: Rgb,
    pub charcoal: Rgb,
    pub cornice: Rgb,
    pub molding: Rgb,
    pub sill: Rgb,
    pub glass: Choices<Rgb>,
    pub transom_light: Rgb,
    pub ivory: Rgb,
    pub lettering: Choices<Rgb>,
    pub canvas: Rgb,
    pub light_glass: Rgb,
    pub light_transom: Rgb,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Display {
    pub colors: Choices<Rgb>,
    pub mount: Rgb,
    pub pendant: Rgb,
    pub cakes: Choices<Rgb>,
    pub icing: Rgb,
    pub planter: Rgb,
    pub shelf: Rgb,
    pub strip_light: Rgb,
    pub label: Rgb,
    pub cap: Rgb,
    pub books_per_row: usize,
    pub products_per_row: usize,
    pub shelf_height_m: f32,
    pub shelf_spacing_m: f32,
    pub pendant_height_m: f32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Shop {
    pub name: String,
    pub color: Rgb,
    pub display: Goods,
    pub awning: bool,
}

#[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub(super) enum Goods {
    Books,
    Cakes,
    Prints,
    Flowers,
    Products,
    Bottles,
}

#[derive(Deserialize)]
#[serde(try_from = "String")]
pub(super) struct Rgb(pub u32);

impl Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("#{:06x}", self.0))
    }
}
impl TryFrom<String> for Rgb {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        let digits = s
            .strip_prefix('#')
            .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or("Farbe im Format #RRGGBB erwartet")?;
        u32::from_str_radix(digits, 16)
            .map(Self)
            .map_err(|_| "Ungültige Farbe")
    }
}

#[derive(Serialize)]
pub(super) struct Choices<T>(Vec<T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Choices<T> {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let choices = Vec::deserialize(input)?;
        if choices.is_empty() {
            return Err(serde::de::Error::custom(
                "Mindestens eine Variante erforderlich",
            ));
        }
        Ok(Self(choices))
    }
}

impl<T> Choices<T> {
    pub fn pick(&self, seed: usize) -> &T {
        &self.0[seed % self.0.len()]
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl Choices<Rgb> {
    pub fn color(&self, seed: usize) -> u32 {
        self.pick(seed).0
    }
}

pub(super) fn parse(source: &str) -> anyhow::Result<Architecture> {
    use anyhow::ensure;
    let mut data: Architecture = serde_json::from_str(source)?;
    let f = &data.facade;
    let s = &data.shopfront;
    let d = &data.display;
    ensure!(
        f.modern_bay_m >= 1.
            && f.historic_bay_m >= 1.
            && s.bay_m >= 1.
            && s.light_bay_m >= 1.
            && s.awning_stripe_m >= 0.05,
        "Fensterachsen oder Markisenstreifen zu schmal"
    );
    ensure!(
        f.ground_floor_min_m >= 3.
            && f.ground_floor_min_m <= f.ground_floor_max_m
            && f.ground_floor_max_m < 6.5,
        "Erdgeschosshöhen prüfen"
    );
    ensure!(
        f.sill_height_ratio < f.lintel_height_ratio
            && [
                f.sill_height_ratio,
                f.lintel_height_ratio,
                f.sill_width_ratio,
                f.lintel_width_ratio,
                f.jamb_offset_ratio,
                f.jamb_width_ratio,
                f.pediment_height_ratio
            ]
            .into_iter()
            .all(|n| n > 0. && n <= 1.),
        "Ungültige Fensterproportionen"
    );
    ensure!(
        data.portal.width_m >= 2.4 && data.portal.min_front_m - data.portal.width_m >= 3.7,
        "Kein Platz für Portal und Auslage"
    );
    ensure!(
        s.sign_height_m > 0.
            && s.sign_center_max_m
                .min(f.ground_floor_min_m - s.sign_height_m)
                - s.sign_height_m * 0.5
                > 2.
            && s.letter_step_m > 0.
            && s.letter_row_m > 0.
            && s.letter_top_m > 0.,
        "Ungültige Schildmaße"
    );
    ensure!(
        (1..=64).contains(&d.products_per_row)
            && (1..=64).contains(&d.books_per_row)
            && d.shelf_spacing_m > 0.
            && d.shelf_height_m > 0.
            && d.pendant_height_m > 0.,
        "Auslagenmaße prüfen"
    );
    for shop in &data.shops.0 {
        ensure!(
            !shop.name.trim().is_empty()
                && shop
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || " .-:".contains(c)),
            "Unlesbare Beschriftung {:?}",
            shop.name
        );
    }
    data.palette = super::shop::palette(&data)?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn colors_cannot_overwrite_the_renderer_material_byte() {
        for color in ["#ff0022cc", "abc", "#+abcde", "#00ABCG"] {
            assert!(
                serde_json::from_value::<Rgb>(json!(color)).is_err(),
                "{color}"
            );
        }
    }

    #[test]
    fn empty_palettes_are_rejected_before_selecting_a_building() {
        assert!(serde_json::from_str::<Choices<Rgb>>("[]").is_err());
    }

    #[test]
    fn unusable_geometry_and_labels_are_reported_while_loading() {
        for (section, key, value) in [
            ("facade", "historic_bay_m", json!(0)),
            ("facade", "sill_height_ratio", json!(1.1)),
            ("shopfront", "awning_stripe_m", json!(-0.2)),
            ("portal", "width_m", json!(20)),
            ("display", "products_per_row", json!(0)),
        ] {
            let mut input: serde_json::Value = serde_json::from_str(SOURCE).unwrap();
            input[section][key] = value;
            assert!(parse(&input.to_string()).is_err(), "{section}.{key}");
        }
        let mut input: serde_json::Value = serde_json::from_str(SOURCE).unwrap();
        input["shops"][0]["name"] = json!(" ");
        assert!(parse(&input.to_string()).is_err());
    }
}
