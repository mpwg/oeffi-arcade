// SPDX-License-Identifier: AGPL-3.0-or-later
//! Der Gehweg bestimmt die Mittelpunkte, die Fahrbahn die Richtung der Balken.
use super::{Crossing, Models, pose, scale};
use crate::{assets, mesh::Mesh, route::Route};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Survey {
    pub extra: Vec<Crossing>,
    omit: Vec<Vec2>,
    traffic_degrees: Vec<(Vec2, f32)>,
}

fn matches(at: Vec2, (a, b, _): Crossing) -> bool {
    at.distance_squared((a + b) * 0.5) < 0.25 * 0.25
}

impl Survey {
    pub fn load(route: &Route, common: &[Crossing]) -> Result<Self> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum File {
            Survey(Survey),
            Legacy(Vec<Crossing>),
        }
        let data = match assets::load_json("strasse/querungen.json")? {
            File::Survey(s) => s,
            File::Legacy(extra) => Self {
                extra,
                ..Self::default()
            },
        };
        // Bei einem neuen Import keine Korrektur versehentlich auf ein
        // Nachbarstück verschieben. Geteilte Übergänge bleiben getrennt.
        for &at in &data.omit {
            ensure!(
                route.crossings.iter().filter(|&&c| matches(at, c)).count() == 1,
                "Zu ersetzender Schutzweg bei {at} nicht eindeutig"
            );
        }
        for &(at, angle) in &data.traffic_degrees {
            let mut candidates = route
                .crossings
                .iter()
                .chain(common)
                .chain(&data.extra)
                .copied()
                .filter(|&c| matches(at, c));
            let Some((a, b, _)) = candidates.next() else {
                anyhow::bail!("Fahrtrichtung ohne Schutzweg bei {at}");
            };
            ensure!(
                candidates.next().is_none()
                    && (b - a)
                        .normalize_or_zero()
                        .perp_dot(Vec2::from_angle(angle.to_radians()))
                        .abs()
                        > 0.4,
                "Unklare Fahrtrichtung am Schutzweg bei {at}"
            );
        }
        Ok(data)
    }

    pub fn keep(&self, crossing: Crossing) -> bool {
        !self.omit.iter().any(|&at| matches(at, crossing))
    }

    pub fn paint(&self, mesh: &mut Mesh, route: &Route, models: &Models, crossing: Crossing) {
        let (a, b, width) = crossing;
        let walk = b - a;
        let mut across = self
            .traffic_degrees
            .iter()
            .find(|&&(at, _)| matches(at, crossing))
            .map_or_else(
                || walk.normalize(),
                |&(_, degrees)| Vec2::from_angle(degrees.to_radians()).perp(),
            );
        if walk.dot(across) < 0. {
            across = -across;
        }
        let span = walk.dot(across);
        let spacing = models.stripe_spacing;
        let half = models
            .stripe
            .vertices
            .iter()
            .map(|v| v.position[0].abs())
            .fold(0., f32::max)
            * spacing;
        let count = (span / spacing).floor().max(1.) as usize;
        let step = walk * (spacing / span);
        let mid = (a + b) * 0.5;
        let radius = 0.5 * (walk.length() + width + spacing);
        let nearby: Vec<_> = route
            .curbs
            .iter()
            .copied()
            .filter(|&[u, v]| (mid - u.max(v)).max(u.min(v) - mid).max_element() <= radius)
            .collect();
        for i in 0..count {
            let center = mid + step * (i as f32 - 0.5 * (count - 1) as f32);
            let Some((lo, hi)) = limits(&nearby, center, across, half, width) else {
                continue;
            };
            let origin = center + across.perp() * ((lo + hi) * 0.5);
            models
                .stripe
                .place(mesh, pose(origin, across) * scale(spacing, 1., hi - lo));
        }
    }
}

/// Schneidet am Randstein nur das betroffene Ende ab. Ein schräger Randstein
/// kann beide Ecken desselben Balkens unterschiedlich weit begrenzen.
fn limits(curbs: &[[Vec2; 2]], center: Vec2, x: Vec2, half: f32, width: f32) -> Option<(f32, f32)> {
    let (mut lo, mut hi) = (-width * 0.5, width * 0.5);
    for &[a, b] in curbs {
        let local = |v: Vec2| Vec2::new(x.dot(v - center), x.perp_dot(v - center));
        let (a, b) = (local(a), local(b));
        if a.x.min(b.x) > half || a.x.max(b.x) < -half {
            continue;
        }
        let d = b - a;
        let at = |side: f32| a.y + d.y * ((side - a.x) / d.x).clamp(0., 1.);
        let (u, v) = if d.x.abs() < 1e-6 {
            (a.y, b.y)
        } else {
            (at(-half), at(half))
        };
        if u.min(v) > 0. {
            hi = hi.min(u.min(v) - 0.02);
        } else if u.max(v) < 0. {
            lo = lo.max(u.max(v) + 0.02);
        } else {
            return None;
        }
    }
    (hi - lo > 0.1).then_some((lo, hi))
}
